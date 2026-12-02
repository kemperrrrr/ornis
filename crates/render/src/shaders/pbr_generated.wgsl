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

@group(0) @binding(0) 
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(2) 
var<storage> storage_0_2_: array<u32>;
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
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) in0_: vec3<f32>, @location(1) in1_: vec3<f32>, @location(3) in3_: vec3<f32>, @location(4) @interpolate(flat) in4_: u32) -> @location(0) vec4<f32> {
    var fragment_out: vec4<f32>;
    var _0_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var radiance_u002e_sroa_u002e_0_u002e_2_: f32;
    var radiance_u002e_sroa_u002e_10_u002e_2_: f32;
    var radiance_u002e_sroa_u002e_15_u002e_2_: f32;
    var vis_u002e_sroa_u002e_0_u002e_0_: f32;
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

    let _e14 = (1f / length(vec3<f32>(in1_.x, in1_.y, in1_.z)));
    let _e15 = (in1_.x * _e14);
    let _e16 = (in1_.y * _e14);
    let _e17 = (in1_.z * _e14);
    let _e21 = uniform_struct_0_0_.f8_.x;
    let _e25 = uniform_struct_0_0_.f8_.y;
    let _e29 = uniform_struct_0_0_.f8_.z;
    let _e30 = (_e21 - in0_.x);
    let _e31 = (_e25 - in0_.y);
    let _e32 = (_e29 - in0_.z);
    let _e36 = (1f / length(vec3<f32>(_e30, _e31, _e32)));
    let _e37 = (_e30 * _e36);
    let _e38 = (_e31 * _e36);
    let _e39 = (_e32 * _e36);
    let _e42 = dot(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e37, _e38, _e39));
    let _e46 = select(_e42, 0.000001f, (_e42 < 0.000001f));
    let _e53 = (1f / length(vec3<f32>(in3_.x, in3_.y, in3_.z)));
    let _e54 = (in3_.x * _e53);
    let _e55 = (in3_.y * _e53);
    let _e56 = (in3_.z * _e53);
    let _e70 = (in4_ * 80u);
    let _e73 = storage_0_2_[_e70];
    let _e74 = bitcast<f32>(_e73);
    let _e79 = storage_0_2_[(_e70 | 1u)];
    let _e80 = bitcast<f32>(_e79);
    let _e85 = storage_0_2_[(_e70 | 2u)];
    let _e86 = bitcast<f32>(_e85);
    let _e91 = storage_0_2_[(_e70 | 4u)];
    let _e92 = bitcast<f32>(_e91);
    let _e97 = storage_0_2_[(_e70 | 5u)];
    let _e98 = bitcast<f32>(_e97);
    let _e103 = storage_0_2_[(_e70 | 6u)];
    let _e104 = bitcast<f32>(_e103);
    let _e109 = storage_0_2_[(_e70 | 8u)];
    let _e110 = bitcast<f32>(_e109);
    let _e112 = (_e70 | 9u);
    let _e115 = storage_0_2_[_e112];
    let _e116 = bitcast<f32>(_e115);
    let _e117 = dpdx(_e15);
    let _e118 = dpdx(_e16);
    let _e119 = dpdx(_e17);
    let _e120 = dpdy(_e15);
    let _e121 = dpdy(_e16);
    let _e122 = dpdy(_e17);
    let _e133 = (((dot(vec3<f32>(_e117, _e118, _e119), vec3<f32>(_e117, _e118, _e119)) + dot(vec3<f32>(_e120, _e121, _e122), vec3<f32>(_e120, _e121, _e122))) * 0.15f) * 2f);
    let _e138 = (_e116 * _e116);
    let _e140 = ((_e138 * _e138) + select(0.2f, _e133, (_e133 < 0.2f)));
    let _e144 = select(_e140, 0f, (_e140 < 0f));
    let _e148 = select(_e144, 1f, (_e144 > 1f));
    let _e154 = sqrt(sqrt(select(0f, _e148, (_e148 > 0f))));
    let _e162 = storage_0_2_[(_e70 | 10u)];
    let _e163 = bitcast<f32>(_e162);
    let _e168 = storage_0_2_[(_e70 | 11u)];
    let _e174 = storage_0_2_[(_e70 | 12u)];
    let _e175 = bitcast<f32>(_e174);
    let _e180 = storage_0_2_[(_e70 | 13u)];
    let _e181 = bitcast<f32>(_e180);
    let _e186 = storage_0_2_[(_e70 | 14u)];
    let _e187 = bitcast<f32>(_e186);
    let _e192 = storage_0_2_[(_e70 + 16u)];
    let _e193 = bitcast<f32>(_e192);
    let _e198 = storage_0_2_[(_e70 + 17u)];
    let _e199 = bitcast<f32>(_e198);
    let _e214 = storage_0_2_[(_e70 + 20u)];
    let _e215 = bitcast<f32>(_e214);
    let _e220 = storage_0_2_[(_e70 + 21u)];
    let _e221 = bitcast<f32>(_e220);
    let _e226 = storage_0_2_[(_e70 + 22u)];
    let _e227 = bitcast<f32>(_e226);
    let _e252 = storage_0_2_[(_e70 + 28u)];
    let _e253 = bitcast<f32>(_e252);
    let _e258 = storage_0_2_[(_e70 + 29u)];
    let _e259 = bitcast<f32>(_e258);
    let _e264 = storage_0_2_[(_e70 + 30u)];
    let _e270 = storage_0_2_[(_e70 + 31u)];
    let _e276 = storage_0_2_[(_e70 + 32u)];
    let _e277 = bitcast<f32>(_e276);
    let _e282 = storage_0_2_[(_e70 + 33u)];
    let _e283 = bitcast<f32>(_e282);
    let _e288 = storage_0_2_[(_e70 + 34u)];
    let _e289 = bitcast<f32>(_e288);
    let _e294 = storage_0_2_[(_e70 + 36u)];
    let _e300 = storage_0_2_[(_e70 + 37u)];
    let _e306 = storage_0_2_[(_e70 + 40u)];
    let _e307 = bitcast<f32>(_e306);
    let _e312 = storage_0_2_[(_e70 + 41u)];
    let _e313 = bitcast<f32>(_e312);
    let _e318 = storage_0_2_[(_e70 + 44u)];
    let _e324 = storage_0_2_[(_e70 + 45u)];
    let _e330 = storage_0_2_[(_e70 + 46u)];
    let _e336 = storage_0_2_[(_e70 + 48u)];
    let _e337 = bitcast<f32>(_e336);
    let _e342 = storage_0_2_[(_e70 + 49u)];
    let _e343 = bitcast<f32>(_e342);
    let _e348 = storage_0_2_[(_e70 + 50u)];
    let _e354 = storage_0_2_[(_e70 + 51u)];
    let _e359 = storage_0_2_[(_e70 + 52u)];
    let _e360 = bitcast<f32>(_e359);
    let _e365 = storage_0_2_[(_e70 + 53u)];
    let _e366 = bitcast<f32>(_e365);
    let _e371 = storage_0_2_[(_e70 + 54u)];
    let _e372 = bitcast<f32>(_e371);
    let _e377 = storage_0_2_[(_e70 + 56u)];
    let _e378 = bitcast<f32>(_e377);
    let _e383 = storage_0_2_[(_e70 + 60u)];
    let _e389 = storage_0_2_[(_e70 + 61u)];
    let _e395 = storage_0_2_[(_e70 + 62u)];
    let _e396 = bitcast<f32>(_e395);
    let _e401 = storage_0_2_[(_e70 + 64u)];
    let _e402 = bitcast<f32>(_e401);
    let _e407 = storage_0_2_[(_e70 + 68u)];
    let _e413 = storage_0_2_[(_e70 + 69u)];
    let _e419 = storage_0_2_[(_e70 + 70u)];
    let _e425 = storage_0_2_[(_e70 + 72u)];
    let _e435 = storage_0_2_[(_e70 + 74u)];
    let _e440 = uniform_struct_0_0_.f0_.x;
    let _e444 = uniform_struct_0_0_.f1_.x;
    let _e448 = uniform_struct_0_0_.f2_.x;
    let _e452 = uniform_struct_0_0_.f3_.x;
    let _e462 = uniform_struct_0_0_.f0_.y;
    let _e466 = uniform_struct_0_0_.f1_.y;
    let _e470 = uniform_struct_0_0_.f2_.y;
    let _e474 = uniform_struct_0_0_.f3_.y;
    let _e484 = uniform_struct_0_0_.f0_.w;
    let _e488 = uniform_struct_0_0_.f1_.w;
    let _e492 = uniform_struct_0_0_.f2_.w;
    let _e496 = uniform_struct_0_0_.f3_.w;
    let _e502 = (_e496 + (((in0_.x * _e484) + (in0_.y * _e488)) + (in0_.z * _e492)));
    let _e506 = select(0.5f, _e502, (_e502 > 0.5f));
    let _e547 = ((((min(u32(floor((((((_e474 + (((in0_.x * _e462) + (in0_.y * _e466)) + (in0_.z * _e470))) / _e506) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e452 + (((in0_.x * _e440) + (in0_.y * _e444)) + (in0_.z * _e448))) / _e506) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e506 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
    let _e550 = uniform_struct_0_12_.f2_;
    let _e553 = uniform_struct_0_3_.f2_;
    let _e556 = storage_0_15_[_e547];
    let _e562 = storage_0_15_[(_e547 | 1u)];
    let _e566 = (_e46 * _e46);
    let _e570 = max((1f - _e566), 0f);
    let _e572 = (sqrt(_e570) / _e396);
    let _e583 = ((_e396 + -1f) / (_e396 + 1f));
    let _e585 = (_e583 * _e583);
    let _e589 = (((bitcast<f32>(_e389) * 1000f) * (_e396 * 12.566371f)) * sqrt(max((1f - (_e572 * _e572)), 0f)));
    let _e600 = (_e585 * 2f);
    let _e606 = (1f - (_e585 * _e585));
    let _e618 = clamp(bitcast<f32>(_e383), 0f, 1f);
    let _e623 = ((_e618 * ((((_e600 * cos((_e589 / 650f))) / _e606) + 1f) + -1f)) + 1f);
    let _e628 = ((_e618 * ((((_e600 * cos((_e589 / 550f))) / _e606) + 1f) + -1f)) + 1f);
    let _e633 = ((_e618 * ((((_e600 * cos((_e589 / 450f))) / _e606) + 1f) + -1f)) + 1f);
    let _e638 = ((_e378 + -1f) / (_e378 + 1f));
    let _e641 = (_e74 * _e92);
    let _e642 = (_e74 * _e98);
    let _e643 = (_e74 * _e104);
    let _e646 = !((_e337 <= 0f));
    if _e646 {
        let _e652 = (1f - ((1f - (_e638 * _e638)) / (_e378 * _e378)));
        let _e654 = (1f - _e652);
        let _e655 = (_e643 * _e110);
        let _e668 = (_e642 * _e110);
        let _e681 = (_e641 * _e110);
        let _e695 = (_e337 * bitcast<f32>(_e354));
        coat_darken_u002e_sroa_u002e_0_u002e_0_ = ((_e695 * ((_e654 / max((1f - ((_e681 + (((((_e92 - _e277) * _e253) + _e277) - _e681) * _e86)) * _e652)), 0.000001f)) + -1f)) + 1f);
        coat_darken_u002e_sroa_u002e_5_u002e_0_ = ((_e695 * ((_e654 / max((1f - ((_e668 + (((((_e98 - _e283) * _e253) + _e283) - _e668) * _e86)) * _e652)), 0.000001f)) + -1f)) + 1f);
        coat_darken_u002e_sroa_u002e_7_u002e_0_ = ((_e695 * ((_e654 / max((1f - ((_e655 + (((((_e104 - _e289) * _e253) + _e289) - _e655) * _e86)) * _e652)), 0.000001f)) + -1f)) + 1f);
    } else {
        coat_darken_u002e_sroa_u002e_0_u002e_0_ = 1f;
        coat_darken_u002e_sroa_u002e_5_u002e_0_ = 1f;
        coat_darken_u002e_sroa_u002e_7_u002e_0_ = 1f;
    }
    let _e721 = coat_darken_u002e_sroa_u002e_0_u002e_0_;
    let _e723 = coat_darken_u002e_sroa_u002e_5_u002e_0_;
    let _e725 = coat_darken_u002e_sroa_u002e_7_u002e_0_;
    let _e726 = ((_e562 * _e550) + _e553);
    if (_e726 == 0u) {
        lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
        lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = 0f;
        lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = 0f;
    } else {
        let _e743 = ((_e163 + -1f) / (_e163 + 1f));
        let _e744 = (_e743 * _e743);
        let _e745 = (_e154 * _e154);
        let _e747 = (1f - bitcast<f32>(_e168));
        let _e752 = (2f / ((_e747 * _e747) + 1f));
        let _e754 = select(_e154, _e80, (_e154 < _e80));
        let _e758 = (_e37 - (_e15 * _e46));
        let _e759 = (_e38 - (_e16 * _e46));
        let _e760 = (_e39 - (_e17 * _e46));
        let _e763 = (1f - _e86);
        let _e768 = max((_e754 * _e754), 0.000001f);
        let _e769 = (_e768 * _e768);
        let _e784 = (_e638 * _e638);
        let _e787 = (_e343 * _e343);
        let _e789 = (1f - bitcast<f32>(_e348));
        let _e794 = (2f / ((_e789 * _e789) + 1f));
        let _e798 = (_e313 * _e313);
        let _e820 = (1f - _e46);
        k_u002e_sroa_u002e_0_u002e_0_ = 0u;
        lo_u002e_sroa_u002e_9_ = 0f;
        lo_u002e_sroa_u002e_6_ = 0f;
        lo_u002e_sroa_u002e_0_ = 0f;
        loop {
            let _e848 = k_u002e_sroa_u002e_0_u002e_0_;
            let _e850 = lo_u002e_sroa_u002e_9_;
            let _e852 = lo_u002e_sroa_u002e_6_;
            let _e854 = lo_u002e_sroa_u002e_0_;
            if (_e848 < _e553) {
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e848;
            } else {
                let _e860 = storage_0_14_[(((_e556 * _e550) - _e553) + _e848)];
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e860;
            }
            let _e863 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e865 = (_e863 * 36u);
            let _e868 = storage_0_13_[_e865];
            let _e869 = bitcast<f32>(_e868);
            let _e871 = (_e865 + 8u);
            let _e874 = storage_0_13_[_e871];
            let _e877 = (_e865 + 9u);
            let _e880 = storage_0_13_[_e877];
            let _e883 = (_e865 + 10u);
            let _e886 = storage_0_13_[_e883];
            let _e892 = length(vec3<f32>((bitcast<f32>(_e874) - in0_.x), (bitcast<f32>(_e880) - in0_.y), (bitcast<f32>(_e886) - in0_.z)));
            let _e897 = select(1f, 0f, (_e869 < 0.5f));
            let _e899 = (_e865 + 16u);
            let _e902 = storage_0_13_[_e899];
            let _e903 = bitcast<f32>(_e902);
            let _e915 = storage_0_13_[(_e865 + 12u)];
            let _e921 = storage_0_13_[(_e865 + 13u)];
            let _e927 = storage_0_13_[(_e865 + 14u)];
            let _e933 = storage_0_13_[(_e865 + 15u)];
            let _e934 = bitcast<f32>(_e933);
            let _e937 = storage_0_13_[_e871];
            let _e941 = storage_0_13_[_e877];
            let _e945 = storage_0_13_[_e883];
            let _e947 = (in0_.x - bitcast<f32>(_e937));
            let _e948 = (in0_.y - bitcast<f32>(_e941));
            let _e949 = (in0_.z - bitcast<f32>(_e945));
            let _e953 = (1f / length(vec3<f32>(_e947, _e948, _e949)));
            let _e958 = (_e865 + 4u);
            let _e961 = storage_0_13_[_e958];
            let _e962 = bitcast<f32>(_e961);
            let _e964 = (_e865 + 5u);
            let _e967 = storage_0_13_[_e964];
            let _e968 = bitcast<f32>(_e967);
            let _e970 = (_e865 + 6u);
            let _e973 = storage_0_13_[_e970];
            let _e974 = bitcast<f32>(_e973);
            let _e978 = (1f / length(vec3<f32>(_e962, _e968, _e974)));
            let _e989 = storage_0_13_[(_e865 + 18u)];
            let _e995 = storage_0_13_[(_e865 + 17u)];
            let _e1002 = select(1f, 0f, (_e869 < 1.5f));
            let _e1004 = mix(1f, smoothstep(bitcast<f32>(_e989), bitcast<f32>(_e995), dot(vec3<f32>((_e978 * _e962), (_e978 * _e968), (_e978 * _e974)), vec3<f32>((_e947 * _e953), (_e948 * _e953), (_e949 * _e953)))), _e1002);
            let _e1005 = (_e892 * _e892);
            let _e1017 = (mix(1f, (1f - smoothstep((_e903 * 0.99f), _e903, _e892)), _e897) * mix(1f, (1f / select(_e1005, 0.000001f, (_e1005 < 0.000001f))), _e897));
            let _e1021 = (_e1004 * ((bitcast<f32>(_e915) * _e934) * _e1017));
            let _e1022 = (_e1004 * ((bitcast<f32>(_e921) * _e934) * _e1017));
            let _e1023 = (_e1004 * ((bitcast<f32>(_e927) * _e934) * _e1017));
            let _e1026 = (_e897 * (1f - _e1002));
            if (((1f - _e897) * select(1f, 0f, (_e903 < 0.5f))) > 0.5f) {
                let _e1041 = uniform_struct_0_3_.f6_.f1_.x;
                let _e1046 = uniform_struct_0_3_.f6_.f1_.y;
                let _e1051 = uniform_struct_0_3_.f6_.f1_.z;
                let _e1054 = dot(vec3<f32>((in0_.x - _e21), (in0_.y - _e25), (in0_.z - _e29)), vec3<f32>(_e1041, _e1046, _e1051));
                let _e1059 = uniform_struct_0_3_.f6_.f2_.x;
                let _e1064 = uniform_struct_0_3_.f6_.f2_.y;
                let _e1069 = uniform_struct_0_3_.f6_.f2_.z;
                let _e1074 = uniform_struct_0_3_.f6_.f2_.w;
                let _e1078 = uniform_struct_0_3_.f6_.f3_;
                let _e1082 = select(1f, 0f, (_e1054 < _e1064));
                let _e1086 = select(1f, 0f, (_e1054 < _e1069));
                let _e1090 = select(1f, 0f, (_e1054 < _e1074));
                let _e1093 = u32(((_e1082 + _e1086) + _e1090));
                let _e1096 = mix(mix(mix(_e1064, _e1069, _e1082), _e1074, _e1086), _e1078, _e1090);
                let _e1106 = uniform_struct_0_3_.f6_.f0_[_e1093].f0_.x;
                let _e1113 = uniform_struct_0_3_.f6_.f0_[_e1093].f1_.x;
                let _e1120 = uniform_struct_0_3_.f6_.f0_[_e1093].f2_.x;
                let _e1127 = uniform_struct_0_3_.f6_.f0_[_e1093].f3_.x;
                let _e1140 = uniform_struct_0_3_.f6_.f0_[_e1093].f0_.y;
                let _e1147 = uniform_struct_0_3_.f6_.f0_[_e1093].f1_.y;
                let _e1154 = uniform_struct_0_3_.f6_.f0_[_e1093].f2_.y;
                let _e1161 = uniform_struct_0_3_.f6_.f0_[_e1093].f3_.y;
                let _e1174 = uniform_struct_0_3_.f6_.f0_[_e1093].f0_.z;
                let _e1181 = uniform_struct_0_3_.f6_.f0_[_e1093].f1_.z;
                let _e1188 = uniform_struct_0_3_.f6_.f0_[_e1093].f2_.z;
                let _e1195 = uniform_struct_0_3_.f6_.f0_[_e1093].f3_.z;
                let _e1208 = uniform_struct_0_3_.f6_.f0_[_e1093].f0_.w;
                let _e1215 = uniform_struct_0_3_.f6_.f0_[_e1093].f1_.w;
                let _e1222 = uniform_struct_0_3_.f6_.f0_[_e1093].f2_.w;
                let _e1229 = uniform_struct_0_3_.f6_.f0_[_e1093].f3_.w;
                let _e1235 = (_e1229 + (((in0_.x * _e1208) + (in0_.y * _e1215)) + (in0_.z * _e1222)));
                let _e1252 = textureSampleCompareLevel(tex_0_11_, sampler_0_5_, vec2<f32>(((((_e1127 + (((in0_.x * _e1106) + (in0_.y * _e1113)) + (in0_.z * _e1120))) / _e1235) * 0.5f) + 0.5f), (0.5f - (((_e1161 + (((in0_.x * _e1140) + (in0_.y * _e1147)) + (in0_.z * _e1154))) / _e1235) * 0.5f))), _e1093, (((_e1195 + (((in0_.x * _e1174) + (in0_.y * _e1181)) + (in0_.z * _e1188))) / _e1235) + -0.001f));
                if (_e1093 < 3u) {
                    let _e1257 = ((_e1096 - mix(mix(mix(_e1059, _e1064, _e1082), _e1069, _e1086), _e1074, _e1090)) * 0.08f);
                    let _e1263 = ((_e1096 - _e1054) / select(_e1257, 0.000001f, (_e1257 < 0.000001f)));
                    let _e1267 = select(_e1263, 0f, (_e1263 < 0f));
                    let _e1273 = (_e1093 + 1u);
                    let _e1280 = uniform_struct_0_3_.f6_.f0_[_e1273].f0_.x;
                    let _e1287 = uniform_struct_0_3_.f6_.f0_[_e1273].f1_.x;
                    let _e1294 = uniform_struct_0_3_.f6_.f0_[_e1273].f2_.x;
                    let _e1301 = uniform_struct_0_3_.f6_.f0_[_e1273].f3_.x;
                    let _e1314 = uniform_struct_0_3_.f6_.f0_[_e1273].f0_.y;
                    let _e1321 = uniform_struct_0_3_.f6_.f0_[_e1273].f1_.y;
                    let _e1328 = uniform_struct_0_3_.f6_.f0_[_e1273].f2_.y;
                    let _e1335 = uniform_struct_0_3_.f6_.f0_[_e1273].f3_.y;
                    let _e1348 = uniform_struct_0_3_.f6_.f0_[_e1273].f0_.z;
                    let _e1355 = uniform_struct_0_3_.f6_.f0_[_e1273].f1_.z;
                    let _e1362 = uniform_struct_0_3_.f6_.f0_[_e1273].f2_.z;
                    let _e1369 = uniform_struct_0_3_.f6_.f0_[_e1273].f3_.z;
                    let _e1382 = uniform_struct_0_3_.f6_.f0_[_e1273].f0_.w;
                    let _e1389 = uniform_struct_0_3_.f6_.f0_[_e1273].f1_.w;
                    let _e1396 = uniform_struct_0_3_.f6_.f0_[_e1273].f2_.w;
                    let _e1403 = uniform_struct_0_3_.f6_.f0_[_e1273].f3_.w;
                    let _e1409 = (_e1403 + (((in0_.x * _e1382) + (in0_.y * _e1389)) + (in0_.z * _e1396)));
                    let _e1426 = textureSampleCompareLevel(tex_0_11_, sampler_0_5_, vec2<f32>(((((_e1301 + (((in0_.x * _e1280) + (in0_.y * _e1287)) + (in0_.z * _e1294))) / _e1409) * 0.5f) + 0.5f), (0.5f - (((_e1335 + (((in0_.x * _e1314) + (in0_.y * _e1321)) + (in0_.z * _e1328))) / _e1409) * 0.5f))), _e1273, (((_e1369 + (((in0_.x * _e1348) + (in0_.y * _e1355)) + (in0_.z * _e1362))) / _e1409) + -0.001f));
                    vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1426, _e1252, select(_e1267, 1f, (_e1267 > 1f)));
                } else {
                    vis_u002e_sroa_u002e_0_u002e_0_ = _e1252;
                }
                let _e1431 = vis_u002e_sroa_u002e_0_u002e_0_;
                radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1021 * _e1431);
                radiance_u002e_sroa_u002e_10_u002e_0_ = (_e1022 * _e1431);
                radiance_u002e_sroa_u002e_15_u002e_0_ = (_e1023 * _e1431);
            } else {
                radiance_u002e_sroa_u002e_0_u002e_0_ = _e1021;
                radiance_u002e_sroa_u002e_10_u002e_0_ = _e1022;
                radiance_u002e_sroa_u002e_15_u002e_0_ = _e1023;
            }
            let _e1442 = radiance_u002e_sroa_u002e_0_u002e_0_;
            let _e1444 = radiance_u002e_sroa_u002e_10_u002e_0_;
            let _e1446 = radiance_u002e_sroa_u002e_15_u002e_0_;
            let _e1448 = (_e865 + 19u);
            let _e1451 = storage_0_13_[_e1448];
            if !((bitcast<f32>(_e1451) >= 0f)) {
                radiance_u002e_sroa_u002e_0_u002e_2_ = _e1442;
                radiance_u002e_sroa_u002e_10_u002e_2_ = _e1444;
                radiance_u002e_sroa_u002e_15_u002e_2_ = _e1446;
            } else {
                if !((_e1026 <= 0.5f)) {
                    radiance_u002e_sroa_u002e_0_u002e_1_ = _e1442;
                    radiance_u002e_sroa_u002e_10_u002e_1_ = _e1444;
                    radiance_u002e_sroa_u002e_15_u002e_1_ = _e1446;
                } else {
                    let _e1469 = storage_0_13_[(_e865 + 20u)];
                    let _e1475 = storage_0_13_[(_e865 + 24u)];
                    let _e1481 = storage_0_13_[(_e865 + 28u)];
                    let _e1487 = storage_0_13_[(_e865 + 32u)];
                    let _e1499 = storage_0_13_[(_e865 + 21u)];
                    let _e1505 = storage_0_13_[(_e865 + 25u)];
                    let _e1511 = storage_0_13_[(_e865 + 29u)];
                    let _e1517 = storage_0_13_[(_e865 + 33u)];
                    let _e1529 = storage_0_13_[(_e865 + 22u)];
                    let _e1535 = storage_0_13_[(_e865 + 26u)];
                    let _e1541 = storage_0_13_[(_e865 + 30u)];
                    let _e1547 = storage_0_13_[(_e865 + 34u)];
                    let _e1559 = storage_0_13_[(_e865 + 23u)];
                    let _e1565 = storage_0_13_[(_e865 + 27u)];
                    let _e1571 = storage_0_13_[(_e865 + 31u)];
                    let _e1577 = storage_0_13_[(_e865 + 35u)];
                    let _e1584 = ((((in0_.x * bitcast<f32>(_e1559)) + (in0_.y * bitcast<f32>(_e1565))) + (in0_.z * bitcast<f32>(_e1571))) + bitcast<f32>(_e1577));
                    let _e1597 = storage_0_13_[_e1448];
                    let _e1606 = textureSampleCompareLevel(tex_0_4_, sampler_0_5_, vec2<f32>((((((((in0_.x * bitcast<f32>(_e1469)) + (in0_.y * bitcast<f32>(_e1475))) + (in0_.z * bitcast<f32>(_e1481))) + bitcast<f32>(_e1487)) / _e1584) * 0.5f) + 0.5f), (0.5f - ((((((in0_.x * bitcast<f32>(_e1499)) + (in0_.y * bitcast<f32>(_e1505))) + (in0_.z * bitcast<f32>(_e1511))) + bitcast<f32>(_e1517)) / _e1584) * 0.5f))), u32(bitcast<f32>(_e1597)), ((((((in0_.x * bitcast<f32>(_e1529)) + (in0_.y * bitcast<f32>(_e1535))) + (in0_.z * bitcast<f32>(_e1541))) + bitcast<f32>(_e1547)) / _e1584) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1442 * _e1606);
                    radiance_u002e_sroa_u002e_10_u002e_1_ = (_e1444 * _e1606);
                    radiance_u002e_sroa_u002e_15_u002e_1_ = (_e1446 * _e1606);
                }
                let _e1614 = radiance_u002e_sroa_u002e_0_u002e_1_;
                let _e1616 = radiance_u002e_sroa_u002e_10_u002e_1_;
                let _e1618 = radiance_u002e_sroa_u002e_15_u002e_1_;
                if (_e1026 > 0.5f) {
                    let _e1623 = storage_0_13_[_e871];
                    let _e1627 = storage_0_13_[_e877];
                    let _e1631 = storage_0_13_[_e883];
                    let _e1633 = (in0_.x - bitcast<f32>(_e1623));
                    let _e1634 = (in0_.y - bitcast<f32>(_e1627));
                    let _e1635 = (in0_.z - bitcast<f32>(_e1631));
                    let _e1636 = abs(_e1633);
                    let _e1637 = abs(_e1634);
                    let _e1639 = select(_e1636, _e1637, (_e1637 > _e1636));
                    let _e1640 = abs(_e1635);
                    let _e1645 = storage_0_13_[_e899];
                    let _e1646 = bitcast<f32>(_e1645);
                    let _e1650 = select(_e1646, 1f, (_e1646 < 1f));
                    let _e1652 = (_e1650 + -0.1f);
                    let _e1663 = storage_0_13_[_e1448];
                    let _e1669 = textureSampleCompareLevel(tex_0_6_, sampler_0_5_, vec3<f32>(_e1633, _e1634, _e1635), u32(bitcast<f32>(_e1663)), (((_e1650 / _e1652) - ((_e1650 * 0.1f) / (select(_e1639, _e1640, (_e1640 > _e1639)) * _e1652))) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_2_ = (_e1614 * _e1669);
                    radiance_u002e_sroa_u002e_10_u002e_2_ = (_e1616 * _e1669);
                    radiance_u002e_sroa_u002e_15_u002e_2_ = (_e1618 * _e1669);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1614;
                    radiance_u002e_sroa_u002e_10_u002e_2_ = _e1616;
                    radiance_u002e_sroa_u002e_15_u002e_2_ = _e1618;
                }
            }
            let _e1680 = radiance_u002e_sroa_u002e_0_u002e_2_;
            let _e1682 = radiance_u002e_sroa_u002e_10_u002e_2_;
            let _e1684 = radiance_u002e_sroa_u002e_15_u002e_2_;
            let _e1687 = storage_0_13_[_e865];
            let _e1691 = storage_0_13_[_e871];
            let _e1695 = storage_0_13_[_e877];
            let _e1699 = storage_0_13_[_e883];
            let _e1701 = (bitcast<f32>(_e1691) - in0_.x);
            let _e1702 = (bitcast<f32>(_e1695) - in0_.y);
            let _e1703 = (bitcast<f32>(_e1699) - in0_.z);
            let _e1705 = length(vec3<f32>(_e1701, _e1702, _e1703));
            let _e1711 = (1f / select(_e1705, 0.000001f, (_e1705 < 0.000001f)));
            let _e1719 = select(1f, 0f, (bitcast<f32>(_e1687) < 0.5f));
            let _e1722 = storage_0_13_[_e958];
            let _e1723 = bitcast<f32>(_e1722);
            let _e1726 = storage_0_13_[_e964];
            let _e1727 = bitcast<f32>(_e1726);
            let _e1730 = storage_0_13_[_e970];
            let _e1731 = bitcast<f32>(_e1730);
            let _e1735 = (1f / length(vec3<f32>(_e1723, _e1727, _e1731)));
            let _e1739 = mix((_e1735 * _e1723), (_e1701 * _e1711), _e1719);
            let _e1740 = mix((_e1735 * _e1727), (_e1702 * _e1711), _e1719);
            let _e1741 = mix((_e1735 * _e1731), (_e1703 * _e1711), _e1719);
            let _e1745 = (1f / length(vec3<f32>(_e1739, _e1740, _e1741)));
            let _e1746 = (_e1739 * _e1745);
            let _e1747 = (_e1740 * _e1745);
            let _e1748 = (_e1741 * _e1745);
            let _e1753 = ((_e37 + _e1746) + 0f);
            let _e1755 = ((_e38 + _e1747) + 0f);
            let _e1757 = ((_e39 + _e1748) + 0.000001f);
            let _e1761 = (1f / length(vec3<f32>(_e1753, _e1755, _e1757)));
            let _e1762 = (_e1761 * _e1753);
            let _e1763 = (_e1761 * _e1755);
            let _e1764 = (_e1761 * _e1757);
            let _e1767 = dot(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e1746, _e1747, _e1748));
            let _e1771 = select(_e1767, 0.000001f, (_e1767 < 0.000001f));
            let _e1774 = dot(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e1762, _e1763, _e1764));
            let _e1777 = dot(vec3<f32>(_e37, _e38, _e39), vec3<f32>(_e1762, _e1763, _e1764));
            let _e1781 = select(_e1777, 0.000001f, (_e1777 < 0.000001f));
            if (_e1771 > 0.000001f) {
                let _e1787 = select(_e1774, 0.000001f, (_e1774 < 0.000001f));
                let _e1788 = mix(_e744, _e641, _e86);
                let _e1789 = mix(_e744, _e642, _e86);
                let _e1790 = mix(_e744, _e643, _e86);
                let _e1794 = pow(abs(0.85714287f), 5f);
                let _e1798 = select(_e1794, -(_e1794), (0.85714287f < 0f));
                let _e1800 = (1f - _e1788);
                let _e1802 = (_e1788 + (_e1800 * _e1798));
                let _e1804 = (1f - _e1789);
                let _e1806 = (_e1789 + (_e1804 * _e1798));
                let _e1808 = (1f - _e1790);
                let _e1810 = (_e1790 + (_e1808 * _e1798));
                let _e1815 = (1f - _e1781);
                let _e1826 = ((_e1781 * pow(abs(_e1815), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e1829 = pow(abs(_e1815), 5f);
                let _e1833 = select(_e1829, -(_e1829), (_e1815 < 0f));
                let _e1855 = mix(_e744, _e641, _e86);
                let _e1856 = mix(_e744, _e642, _e86);
                let _e1857 = mix(_e744, _e643, _e86);
                let _e1861 = pow(abs(0.85714287f), 5f);
                let _e1865 = select(_e1861, -(_e1861), (0.85714287f < 0f));
                let _e1867 = (1f - _e1855);
                let _e1869 = (_e1855 + (_e1867 * _e1865));
                let _e1871 = (1f - _e1856);
                let _e1873 = (_e1856 + (_e1871 * _e1865));
                let _e1875 = (1f - _e1857);
                let _e1877 = (_e1857 + (_e1875 * _e1865));
                let _e1891 = ((_e1781 * pow(abs(_e1815), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e1894 = pow(abs(_e1815), 5f);
                let _e1898 = select(_e1894, -(_e1894), (_e1815 < 0f));
                let _e1921 = (_e745 * sqrt(_e752));
                let _e1924 = (_e747 * (_e745 * sqrt(_e752)));
                let _e1927 = dot(vec3<f32>(_e1762, _e1763, _e1764), vec3<f32>(_e54, _e55, _e56));
                let _e1930 = dot(vec3<f32>(_e1762, _e1763, _e1764), vec3<f32>(cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).x, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).y, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).z));
                let _e1932 = (_e1921 * _e1921);
                let _e1935 = (_e1924 * _e1924);
                let _e1938 = (_e1787 * _e1787);
                let _e1939 = (_e1938 + (((_e1927 * _e1927) / _e1932) + ((_e1930 * _e1930) / _e1935)));
                let _e1946 = (1f / (_e1939 * (((_e1921 * 3.1415927f) * _e1924) * _e1939)));
                let _e1949 = dot(vec3<f32>(_e37, _e38, _e39), vec3<f32>(_e54, _e55, _e56));
                let _e1952 = dot(vec3<f32>(_e37, _e38, _e39), vec3<f32>(cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).x, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).y, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).z));
                let _e1955 = dot(vec3<f32>(_e1746, _e1747, _e1748), vec3<f32>(_e54, _e55, _e56));
                let _e1958 = dot(vec3<f32>(_e1746, _e1747, _e1748), vec3<f32>(cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).x, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).y, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).z));
                let _e1964 = (_e1771 * _e1771);
                let _e1984 = (0.5f / max(((_e46 * sqrt(max((_e1964 + ((_e1932 * (_e1955 * _e1955)) + (_e1935 * (_e1958 * _e1958)))), 0.000001f))) + (_e1771 * sqrt(max((_e566 + ((_e1932 * (_e1949 * _e1949)) + (_e1935 * (_e1952 * _e1952)))), 0.000001f)))), 0.000001f));
                let _e2003 = (1f / length(vec3<f32>(_e758, _e759, _e760)));
                let _e2010 = (_e1746 - (_e15 * _e1771));
                let _e2011 = (_e1747 - (_e16 * _e1771));
                let _e2012 = (_e1748 - (_e17 * _e1771));
                let _e2016 = (1f / length(vec3<f32>(_e2010, _e2011, _e2012)));
                let _e2022 = dot(vec3<f32>((_e758 * _e2003), (_e759 * _e2003), (_e760 * _e2003)), vec3<f32>((_e2010 * _e2016), (_e2011 * _e2016), (_e2012 * _e2016)));
                let _e2027 = acos(max(_e46, 0f));
                let _e2030 = acos(max(_e1771, 0f));
                let _e2054 = (max((1f - dot(vec3<f32>((max(((_e1788 + (_e1800 * _e1833)) - ((_e1802 - (_e1802 * _e175)) * _e1826)), 0f) * _e110), (max(((_e1789 + (_e1804 * _e1833)) - ((_e1806 - (_e1806 * _e181)) * _e1826)), 0f) * _e110), (max(((_e1790 + (_e1808 * _e1833)) - ((_e1810 - (_e1810 * _e187)) * _e1826)), 0f) * _e110)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e769 * 0.5f) / (_e769 + 0.57f))) + (tan(min(_e2027, _e2030)) * ((((_e769 * 0.45f) / (_e769 + 0.09f)) * select(0f, _e2022, (_e2022 > 0f))) * sin(max(_e2027, _e2030))))) * 0.31830987f));
                if _e646 {
                    let _e2072 = pow(abs(_e1815), 5f);
                    let _e2080 = (_e787 * sqrt(_e794));
                    let _e2083 = (_e789 * (_e787 * sqrt(_e794)));
                    let _e2086 = dot(vec3<f32>(_e1762, _e1763, _e1764), vec3<f32>(_e54, _e55, _e56));
                    let _e2089 = dot(vec3<f32>(_e1762, _e1763, _e1764), vec3<f32>(cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).x, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).y, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).z));
                    let _e2091 = (_e2080 * _e2080);
                    let _e2094 = (_e2083 * _e2083);
                    let _e2097 = (_e1938 + (((_e2086 * _e2086) / _e2091) + ((_e2089 * _e2089) / _e2094)));
                    let _e2107 = dot(vec3<f32>(_e37, _e38, _e39), vec3<f32>(_e54, _e55, _e56));
                    let _e2110 = dot(vec3<f32>(_e37, _e38, _e39), vec3<f32>(cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).x, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).y, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).z));
                    let _e2113 = dot(vec3<f32>(_e1746, _e1747, _e1748), vec3<f32>(_e54, _e55, _e56));
                    let _e2116 = dot(vec3<f32>(_e1746, _e1747, _e1748), vec3<f32>(cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).x, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).y, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).z));
                    let _e2143 = ((_e784 + ((1f - _e784) * select(_e2072, -(_e2072), (_e1815 < 0f)))) * ((1f / (_e2097 * (((_e2080 * 3.1415927f) * _e2083) * _e2097))) * (0.5f / max(((_e46 * sqrt(max((_e1964 + ((_e2091 * (_e2113 * _e2113)) + (_e2094 * (_e2116 * _e2116)))), 0.000001f))) + (_e1771 * sqrt(max((_e566 + ((_e2091 * (_e2107 * _e2107)) + (_e2094 * (_e2110 * _e2110)))), 0.000001f)))), 0.000001f))));
                    coat_u002e_sroa_u002e_0_u002e_0_ = ((_e2143 * _e360) * _e337);
                    coat_u002e_sroa_u002e_5_u002e_0_ = ((_e2143 * _e366) * _e337);
                    coat_u002e_sroa_u002e_8_u002e_0_ = ((_e2143 * _e372) * _e337);
                } else {
                    coat_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2160 = coat_u002e_sroa_u002e_0_u002e_0_;
                let _e2162 = coat_u002e_sroa_u002e_5_u002e_0_;
                let _e2164 = coat_u002e_sroa_u002e_8_u002e_0_;
                if !((_e307 <= 0f)) {
                    let _e2167 = (((_e798 + -1f) * _e1938) + 1f);
                    let _e2188 = ((_e1781 * ((1f / ((_e798 * (((1f / _e46) + (1f / _e1771)) + -2f)) + 1f)) * (_e798 / ((_e2167 * _e2167) * 3.1415927f)))) / max(((_e46 * 4f) * _e1771), 0.000001f));
                    fuzz_u002e_sroa_u002e_0_u002e_0_ = ((_e2188 * bitcast<f32>(_e318)) * _e307);
                    fuzz_u002e_sroa_u002e_5_u002e_0_ = ((_e2188 * bitcast<f32>(_e324)) * _e307);
                    fuzz_u002e_sroa_u002e_8_u002e_0_ = ((_e2188 * bitcast<f32>(_e330)) * _e307);
                } else {
                    fuzz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2205 = fuzz_u002e_sroa_u002e_0_u002e_0_;
                let _e2207 = fuzz_u002e_sroa_u002e_5_u002e_0_;
                let _e2209 = fuzz_u002e_sroa_u002e_8_u002e_0_;
                if !((_e193 <= 0f)) {
                    let _e2211 = (_e745 * sqrt(_e752));
                    if !((_e199 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(_e215, 0.000001f))) / _e199);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(_e221, 0.000001f))) / _e199);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(_e227, 0.000001f))) / _e199);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e2231 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e2233 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e2235 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e2238 = pow(abs(_e820), 5f);
                    let _e2247 = (_e2211 * _e2211);
                    let _e2252 = ((_e1938 * (_e2247 + -1f)) + 1f);
                    let _e2258 = (1f - _e2247);
                    let _e2277 = ((1f - (_e744 + ((1f - _e744) * select(_e2238, -(_e2238), (_e820 < 0f))))) * ((_e2247 / (_e2252 * (_e2252 * 3.1415927f))) * (0.5f / max(((_e46 * sqrt(max((_e2247 + (_e1964 * _e2258)), 0.000001f))) + (_e1771 * sqrt(max((_e2247 + (_e566 * _e2258)), 0.000001f)))), 0.000001f))));
                    transmission_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e199 * -(_e2231))) * _e2277) * _e215) * _e193);
                    transmission_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e199 * -(_e2233))) * _e2277) * _e221) * _e193);
                    transmission_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e199 * -(_e2235))) * _e2277) * _e227) * _e193);
                } else {
                    transmission_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    transmission_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    transmission_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2306 = transmission_u002e_sroa_u002e_0_u002e_0_;
                let _e2308 = transmission_u002e_sroa_u002e_5_u002e_0_;
                let _e2310 = transmission_u002e_sroa_u002e_8_u002e_0_;
                if !((_e253 <= 0f)) {
                    let _e2315 = length(vec3<f32>((_e758 - _e2010), (_e759 - _e2011), (_e760 - _e2012)));
                    let _e2317 = sqrt(3f);
                    let _e2340 = -(_e2315);
                    let _e2348 = (max(((clamp(((_e46 * _e1771) + (((_e570 + max((1f - _e1964), 0f)) - (_e2315 * _e2315)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e270)) + 1f), 0f) * 0.31830987f);
                    subsurface_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e259 * bitcast<f32>(_e264)), 0.000001f)) * _e2317) * _e2340)) * _e2348) * _e277) * _e253);
                    subsurface_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e259 * bitcast<f32>(_e294)), 0.000001f)) * _e2317) * _e2340)) * _e2348) * _e283) * _e253);
                    subsurface_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e259 * bitcast<f32>(_e300)), 0.000001f)) * _e2317) * _e2340)) * _e2348) * _e289) * _e253);
                } else {
                    subsurface_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    subsurface_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    subsurface_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2368 = subsurface_u002e_sroa_u002e_0_u002e_0_;
                let _e2370 = subsurface_u002e_sroa_u002e_5_u002e_0_;
                let _e2372 = subsurface_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e854 + (_e1680 * (_e1771 * ((((_e721 * ((_e623 * ((((max(((_e1855 + (_e1867 * _e1898)) - ((_e1869 - (_e1869 * _e175)) * _e1891)), 0f) * _e110) * _e1946) * _e1984) * _e74)) + (_e623 * (((_e763 * _e92) * _e2054) * _e74)))) + _e2160) + (_e2205 + _e2306)) + _e2368))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e852 + (_e1682 * (_e1771 * ((((_e723 * ((_e628 * ((((max(((_e1856 + (_e1871 * _e1898)) - ((_e1873 - (_e1873 * _e181)) * _e1891)), 0f) * _e110) * _e1946) * _e1984) * _e74)) + (_e628 * (((_e763 * _e98) * _e2054) * _e74)))) + _e2162) + (_e2207 + _e2308)) + _e2370))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e850 + (_e1684 * (_e1771 * ((((_e725 * ((_e633 * ((((max(((_e1857 + (_e1875 * _e1898)) - ((_e1877 - (_e1877 * _e187)) * _e1891)), 0f) * _e110) * _e1946) * _e1984) * _e74)) + (_e633 * (((_e763 * _e104) * _e2054) * _e74)))) + _e2164) + (_e2209 + _e2310)) + _e2372))));
            } else {
                lo_u002e_sroa_u002e_0_u002e_1_ = _e854;
                lo_u002e_sroa_u002e_6_u002e_1_ = _e852;
                lo_u002e_sroa_u002e_9_u002e_1_ = _e850;
            }
            let _e2401 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e2401;
            let _e2404 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e2404;
            let _e2407 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e2407;
            let _e2410 = (_e848 + 1u);
            if (_e2410 == _e726) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2401;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e2404;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e2407;
                break;
            } else {
                k_u002e_sroa_u002e_0_u002e_0_ = _e2410;
                lo_u002e_sroa_u002e_9_ = _e2407;
                lo_u002e_sroa_u002e_6_ = _e2404;
                lo_u002e_sroa_u002e_0_ = _e2401;
                continue;
            }
        }
    }
    let _e2426 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e2428 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e2430 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e2440 = uniform_struct_0_3_.f0_.x;
    let _e2444 = uniform_struct_0_3_.f0_.y;
    let _e2448 = uniform_struct_0_3_.f0_.z;
    if !((_e402 <= 0f)) {
        let _e2455 = (_e402 * bitcast<f32>(_e407));
        let _e2456 = (_e402 * bitcast<f32>(_e413));
        let _e2457 = (_e402 * bitcast<f32>(_e419));
        let _e2459 = (1f - _e46);
        let _e2462 = pow(abs(_e2459), 5f);
        let _e2472 = ((1f - _e337) + ((1f - select(_e2462, -(_e2462), (_e2459 < 0f))) * _e337));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e2455 + ((((_e2455 * _e360) * _e2472) - _e2455) * _e337));
        emission_u002e_sroa_u002e_7_u002e_1_ = (_e2456 + ((((_e2456 * _e366) * _e2472) - _e2456) * _e337));
        emission_u002e_sroa_u002e_10_u002e_1_ = (_e2457 + ((((_e2457 * _e372) * _e2472) - _e2457) * _e337));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_7_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_10_u002e_1_ = 0f;
    }
    let _e2498 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e2500 = emission_u002e_sroa_u002e_7_u002e_1_;
    let _e2502 = emission_u002e_sroa_u002e_10_u002e_1_;
    let _e2507 = ((_e163 + -1f) / (_e163 + 1f));
    let _e2508 = (_e2507 * _e2507);
    let _e2516 = (dot(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e37, _e38, _e39)) * 2f);
    let _e2525 = uniform_struct_0_3_.f4_;
    let _e2530 = textureSampleLevel(tex_0_7_, sampler_0_10_, vec3<f32>(((_e15 * _e2516) - _e37), ((_e16 * _e2516) - _e38), ((_e17 * _e2516) - _e39)), (_e154 * _e2525));
    let _e2536 = textureSample(tex_0_8_, sampler_0_10_, vec3<f32>(_e15, _e16, _e17));
    let _e2542 = textureSample(tex_0_9_, sampler_0_10_, vec2<f32>(_e46, _e154));
    let _e2546 = (1f - _e86);
    let _e2552 = uniform_struct_0_3_.f3_;
    let _e2565 = max((1f - _e2542.y), 0f);
    let _e2589 = !((bitcast<f32>(_e435) >= 0.5f));
    let _e2590 = select(_e2498, (((_e2426 + (mix(_e92, (_e92 * _e110), _e86) * _e2440)) + _e2498) + (_e2552 * ((_e2530.x * ((mix(_e2508, _e641, _e86) * _e2542.x) + _e2542.y)) + (((_e2546 * _e92) * _e2536.x) * _e2565)))), _e2589);
    let _e2591 = select(_e2500, (((_e2428 + (mix(_e98, (_e98 * _e110), _e86) * _e2444)) + _e2500) + (_e2552 * ((_e2530.y * ((mix(_e2508, _e642, _e86) * _e2542.x) + _e2542.y)) + (((_e2546 * _e98) * _e2536.y) * _e2565)))), _e2589);
    let _e2592 = select(_e2502, (((_e2430 + (mix(_e104, (_e104 * _e110), _e86) * _e2448)) + _e2502) + (_e2552 * ((_e2530.z * ((mix(_e2508, _e643, _e86) * _e2542.x) + _e2542.y)) + (((_e2546 * _e104) * _e2536.z) * _e2565)))), _e2589);
    if ((_e2590 <= _e2590) && (0f <= 0f)) {
        if (abs(_e2590) < 100000000000000000000f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e2590;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e2606 = _2_u002e_sroa_u002e_0_u002e_0_;
    if ((_e2591 <= _e2591) && (0f <= 0f)) {
        if (abs(_e2591) < 100000000000000000000f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e2591;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e2620 = _3_u002e_sroa_u002e_0_u002e_0_;
    if ((_e2592 <= _e2592) && (0f <= 0f)) {
        if (abs(_e2592) < 100000000000000000000f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e2592;
            let _e2630 = _4_u002e_sroa_u002e_0_u002e_0_;
            fragment_out = vec4<f32>(_e2606, _e2620, _e2630, bitcast<f32>(_e425));
            let _e2635 = fragment_out;
            return _e2635;
        }
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e2641 = _4_u002e_sroa_u002e_0_u002e_0_;
    fragment_out = vec4<f32>(_e2606, _e2620, _e2641, bitcast<f32>(_e425));
    let _e2646 = fragment_out;
    return _e2646;
}
