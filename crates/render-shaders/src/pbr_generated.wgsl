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
    var tc_u002e_sroa_u002e_0_u002e_0_: f32;
    var transmission_u002e_sroa_u002e_0_u002e_0_: f32;
    var transmission_u002e_sroa_u002e_5_u002e_0_: f32;
    var transmission_u002e_sroa_u002e_8_u002e_0_: f32;
    var u_u002e_sroa_u002e_0_u002e_0_: f32;
    var v_u002e_sroa_u002e_0_u002e_0_: f32;
    var vis_u002e_sroa_u002e_0_u002e_0_: f32;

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
        let _e746 = (1f - bitcast<f32>(_e168));
        let _e751 = (2f / ((_e746 * _e746) + 1f));
        let _e755 = (_e37 - (_e15 * _e46));
        let _e756 = (_e38 - (_e16 * _e46));
        let _e757 = (_e39 - (_e17 * _e46));
        let _e759 = (1f - _e86);
        let _e765 = (_e638 * _e638);
        let _e768 = (_e343 * _e343);
        let _e770 = (1f - bitcast<f32>(_e348));
        let _e775 = (2f / ((_e770 * _e770) + 1f));
        let _e779 = (_e313 * _e313);
        let _e802 = (1f - _e46);
        k_u002e_sroa_u002e_0_u002e_0_ = 0u;
        lo_u002e_sroa_u002e_9_ = 0f;
        lo_u002e_sroa_u002e_6_ = 0f;
        lo_u002e_sroa_u002e_0_ = 0f;
        loop {
            let _e830 = k_u002e_sroa_u002e_0_u002e_0_;
            let _e832 = lo_u002e_sroa_u002e_9_;
            let _e834 = lo_u002e_sroa_u002e_6_;
            let _e836 = lo_u002e_sroa_u002e_0_;
            if (_e830 < _e553) {
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e830;
            } else {
                let _e842 = storage_0_14_[(((_e556 * _e550) - _e553) + _e830)];
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e842;
            }
            let _e845 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e847 = (_e845 * 36u);
            let _e850 = storage_0_13_[_e847];
            let _e851 = bitcast<f32>(_e850);
            let _e854 = storage_0_13_[_e847];
            let _e855 = bitcast<f32>(_e854);
            let _e857 = (_e847 + 8u);
            let _e860 = storage_0_13_[_e857];
            let _e861 = bitcast<f32>(_e860);
            let _e863 = (_e847 + 9u);
            let _e866 = storage_0_13_[_e863];
            let _e867 = bitcast<f32>(_e866);
            let _e869 = (_e847 + 10u);
            let _e872 = storage_0_13_[_e869];
            let _e873 = bitcast<f32>(_e872);
            if (_e855 < 2.5f) {
                surface_u002e_sroa_u002e_0_u002e_0_ = _e861;
                surface_u002e_sroa_u002e_6_u002e_0_ = _e867;
                surface_u002e_sroa_u002e_9_u002e_0_ = _e873;
            } else {
                let _e883 = storage_0_13_[(_e847 | 1u)];
                let _e884 = bitcast<f32>(_e883);
                let _e889 = storage_0_13_[(_e847 | 2u)];
                let _e890 = bitcast<f32>(_e889);
                let _e895 = storage_0_13_[(_e847 | 3u)];
                let _e896 = bitcast<f32>(_e895);
                if (_e855 < 4f) {
                    let _e903 = storage_0_13_[(_e847 + 4u)];
                    let _e904 = bitcast<f32>(_e903);
                    let _e909 = storage_0_13_[(_e847 + 5u)];
                    let _e910 = bitcast<f32>(_e909);
                    let _e915 = storage_0_13_[(_e847 + 6u)];
                    let _e916 = bitcast<f32>(_e915);
                    let _e920 = (1f / length(vec3<f32>(_e904, _e910, _e916)));
                    let _e921 = (_e920 * _e904);
                    let _e922 = (_e920 * _e910);
                    let _e923 = (_e920 * _e916);
                    let _e928 = storage_0_13_[(_e847 + 17u)];
                    let _e929 = bitcast<f32>(_e928);
                    let _e934 = storage_0_13_[(_e847 + 18u)];
                    let _e935 = bitcast<f32>(_e934);
                    let _e936 = (in0_.x - _e861);
                    let _e937 = (in0_.y - _e867);
                    let _e938 = (in0_.z - _e873);
                    let _e942 = (1f / length(vec3<f32>(_e884, _e890, _e896)));
                    let _e943 = (_e942 * _e884);
                    let _e944 = (_e942 * _e890);
                    let _e945 = (_e942 * _e896);
                    let _e950 = clamp(dot(vec3<f32>(_e936, _e937, _e938), vec3<f32>(_e921, _e922, _e923)), -(_e929), _e929);
                    let _e955 = clamp(dot(vec3<f32>(_e936, _e937, _e938), vec3<f32>(_e943, _e944, _e945)), -(_e935), _e935);
                    surface_u002e_sroa_u002e_0_u002e_0_ = (((_e921 * _e950) + (_e943 * _e955)) + _e861);
                    surface_u002e_sroa_u002e_6_u002e_0_ = (((_e922 * _e950) + (_e944 * _e955)) + _e867);
                    surface_u002e_sroa_u002e_9_u002e_0_ = (((_e923 * _e950) + (_e945 * _e955)) + _e873);
                } else {
                    let _e975 = storage_0_13_[(_e847 + 17u)];
                    let _e979 = (1f / length(vec3<f32>(_e884, _e890, _e896)));
                    let _e980 = (_e979 * _e884);
                    let _e981 = (_e979 * _e890);
                    let _e982 = (_e979 * _e896);
                    let _e983 = (in0_.x - _e861);
                    let _e984 = (in0_.y - _e867);
                    let _e985 = (in0_.z - _e873);
                    let _e988 = dot(vec3<f32>(_e983, _e984, _e985), vec3<f32>(_e980, _e981, _e982));
                    let _e992 = (_e983 - (_e988 * _e980));
                    let _e993 = (_e984 - (_e988 * _e981));
                    let _e994 = (_e985 - (_e988 * _e982));
                    let _e996 = length(vec3<f32>(_e992, _e993, _e994));
                    if (_e996 > 0.000001f) {
                        pull_u002e_sroa_u002e_0_u002e_0_2 = min((bitcast<f32>(_e975) / _e996), 1f);
                    } else {
                        pull_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                    }
                    let _e1007 = pull_u002e_sroa_u002e_0_u002e_0_2;
                    surface_u002e_sroa_u002e_0_u002e_0_ = ((_e992 * _e1007) + _e861);
                    surface_u002e_sroa_u002e_6_u002e_0_ = ((_e993 * _e1007) + _e867);
                    surface_u002e_sroa_u002e_9_u002e_0_ = ((_e994 * _e1007) + _e873);
                }
            }
            let _e1018 = surface_u002e_sroa_u002e_0_u002e_0_;
            let _e1020 = surface_u002e_sroa_u002e_6_u002e_0_;
            let _e1022 = surface_u002e_sroa_u002e_9_u002e_0_;
            let _e1027 = length(vec3<f32>((_e1018 - in0_.x), (_e1020 - in0_.y), (_e1022 - in0_.z)));
            let _e1032 = select(1f, 0f, (_e851 < 0.5f));
            let _e1034 = (_e847 + 16u);
            let _e1037 = storage_0_13_[_e1034];
            let _e1038 = bitcast<f32>(_e1037);
            let _e1050 = storage_0_13_[(_e847 + 12u)];
            let _e1056 = storage_0_13_[(_e847 + 13u)];
            let _e1062 = storage_0_13_[(_e847 + 14u)];
            let _e1068 = storage_0_13_[(_e847 + 15u)];
            let _e1069 = bitcast<f32>(_e1068);
            let _e1072 = storage_0_13_[_e857];
            let _e1076 = storage_0_13_[_e863];
            let _e1080 = storage_0_13_[_e869];
            let _e1082 = (in0_.x - bitcast<f32>(_e1072));
            let _e1083 = (in0_.y - bitcast<f32>(_e1076));
            let _e1084 = (in0_.z - bitcast<f32>(_e1080));
            let _e1088 = (1f / length(vec3<f32>(_e1082, _e1083, _e1084)));
            let _e1093 = (_e847 + 4u);
            let _e1096 = storage_0_13_[_e1093];
            let _e1097 = bitcast<f32>(_e1096);
            let _e1099 = (_e847 + 5u);
            let _e1102 = storage_0_13_[_e1099];
            let _e1103 = bitcast<f32>(_e1102);
            let _e1105 = (_e847 + 6u);
            let _e1108 = storage_0_13_[_e1105];
            let _e1109 = bitcast<f32>(_e1108);
            let _e1113 = (1f / length(vec3<f32>(_e1097, _e1103, _e1109)));
            let _e1124 = select(1f, 0f, (_e851 < 1.5f));
            let _e1130 = (_e847 + 18u);
            let _e1133 = storage_0_13_[_e1130];
            let _e1136 = (_e847 + 17u);
            let _e1139 = storage_0_13_[_e1136];
            let _e1143 = mix(1f, smoothstep(bitcast<f32>(_e1133), bitcast<f32>(_e1139), dot(vec3<f32>((_e1113 * _e1097), (_e1113 * _e1103), (_e1113 * _e1109)), vec3<f32>((_e1082 * _e1088), (_e1083 * _e1088), (_e1084 * _e1088)))), select(0f, _e1124, (_e851 < 2.5f)));
            let _e1144 = (_e1027 * _e1027);
            let _e1156 = (mix(1f, (1f - smoothstep((_e1038 * 0.99f), _e1038, _e1027)), _e1032) * mix(1f, (1f / select(_e1144, 0.000001f, (_e1144 < 0.000001f))), _e1032));
            let _e1160 = (_e1143 * ((bitcast<f32>(_e1050) * _e1069) * _e1156));
            let _e1161 = (_e1143 * ((bitcast<f32>(_e1056) * _e1069) * _e1156));
            let _e1162 = (_e1143 * ((bitcast<f32>(_e1062) * _e1069) * _e1156));
            let _e1165 = (_e1032 * (1f - _e1124));
            if (((1f - _e1032) * select(1f, 0f, (_e1038 < 0.5f))) > 0.5f) {
                let _e1180 = uniform_struct_0_3_.f6_.f1_.x;
                let _e1185 = uniform_struct_0_3_.f6_.f1_.y;
                let _e1190 = uniform_struct_0_3_.f6_.f1_.z;
                let _e1193 = dot(vec3<f32>((in0_.x - _e21), (in0_.y - _e25), (in0_.z - _e29)), vec3<f32>(_e1180, _e1185, _e1190));
                let _e1198 = uniform_struct_0_3_.f6_.f2_.x;
                let _e1203 = uniform_struct_0_3_.f6_.f2_.y;
                let _e1208 = uniform_struct_0_3_.f6_.f2_.z;
                let _e1213 = uniform_struct_0_3_.f6_.f2_.w;
                let _e1217 = uniform_struct_0_3_.f6_.f3_;
                let _e1221 = select(1f, 0f, (_e1193 < _e1203));
                let _e1225 = select(1f, 0f, (_e1193 < _e1208));
                let _e1229 = select(1f, 0f, (_e1193 < _e1213));
                let _e1232 = u32(((_e1221 + _e1225) + _e1229));
                let _e1235 = mix(mix(mix(_e1203, _e1208, _e1221), _e1213, _e1225), _e1217, _e1229);
                let _e1245 = uniform_struct_0_3_.f6_.f0_[_e1232].f0_.x;
                let _e1252 = uniform_struct_0_3_.f6_.f0_[_e1232].f1_.x;
                let _e1259 = uniform_struct_0_3_.f6_.f0_[_e1232].f2_.x;
                let _e1266 = uniform_struct_0_3_.f6_.f0_[_e1232].f3_.x;
                let _e1279 = uniform_struct_0_3_.f6_.f0_[_e1232].f0_.y;
                let _e1286 = uniform_struct_0_3_.f6_.f0_[_e1232].f1_.y;
                let _e1293 = uniform_struct_0_3_.f6_.f0_[_e1232].f2_.y;
                let _e1300 = uniform_struct_0_3_.f6_.f0_[_e1232].f3_.y;
                let _e1313 = uniform_struct_0_3_.f6_.f0_[_e1232].f0_.z;
                let _e1320 = uniform_struct_0_3_.f6_.f0_[_e1232].f1_.z;
                let _e1327 = uniform_struct_0_3_.f6_.f0_[_e1232].f2_.z;
                let _e1334 = uniform_struct_0_3_.f6_.f0_[_e1232].f3_.z;
                let _e1347 = uniform_struct_0_3_.f6_.f0_[_e1232].f0_.w;
                let _e1354 = uniform_struct_0_3_.f6_.f0_[_e1232].f1_.w;
                let _e1361 = uniform_struct_0_3_.f6_.f0_[_e1232].f2_.w;
                let _e1368 = uniform_struct_0_3_.f6_.f0_[_e1232].f3_.w;
                let _e1374 = (_e1368 + (((in0_.x * _e1347) + (in0_.y * _e1354)) + (in0_.z * _e1361)));
                let _e1391 = textureSampleCompareLevel(tex_0_11_, sampler_0_5_, vec2<f32>(((((_e1266 + (((in0_.x * _e1245) + (in0_.y * _e1252)) + (in0_.z * _e1259))) / _e1374) * 0.5f) + 0.5f), (0.5f - (((_e1300 + (((in0_.x * _e1279) + (in0_.y * _e1286)) + (in0_.z * _e1293))) / _e1374) * 0.5f))), _e1232, (((_e1334 + (((in0_.x * _e1313) + (in0_.y * _e1320)) + (in0_.z * _e1327))) / _e1374) + -0.001f));
                if (_e1232 < 3u) {
                    let _e1396 = ((_e1235 - mix(mix(mix(_e1198, _e1203, _e1221), _e1208, _e1225), _e1213, _e1229)) * 0.08f);
                    let _e1402 = ((_e1235 - _e1193) / select(_e1396, 0.000001f, (_e1396 < 0.000001f)));
                    let _e1406 = select(_e1402, 0f, (_e1402 < 0f));
                    let _e1412 = (_e1232 + 1u);
                    let _e1419 = uniform_struct_0_3_.f6_.f0_[_e1412].f0_.x;
                    let _e1426 = uniform_struct_0_3_.f6_.f0_[_e1412].f1_.x;
                    let _e1433 = uniform_struct_0_3_.f6_.f0_[_e1412].f2_.x;
                    let _e1440 = uniform_struct_0_3_.f6_.f0_[_e1412].f3_.x;
                    let _e1453 = uniform_struct_0_3_.f6_.f0_[_e1412].f0_.y;
                    let _e1460 = uniform_struct_0_3_.f6_.f0_[_e1412].f1_.y;
                    let _e1467 = uniform_struct_0_3_.f6_.f0_[_e1412].f2_.y;
                    let _e1474 = uniform_struct_0_3_.f6_.f0_[_e1412].f3_.y;
                    let _e1487 = uniform_struct_0_3_.f6_.f0_[_e1412].f0_.z;
                    let _e1494 = uniform_struct_0_3_.f6_.f0_[_e1412].f1_.z;
                    let _e1501 = uniform_struct_0_3_.f6_.f0_[_e1412].f2_.z;
                    let _e1508 = uniform_struct_0_3_.f6_.f0_[_e1412].f3_.z;
                    let _e1521 = uniform_struct_0_3_.f6_.f0_[_e1412].f0_.w;
                    let _e1528 = uniform_struct_0_3_.f6_.f0_[_e1412].f1_.w;
                    let _e1535 = uniform_struct_0_3_.f6_.f0_[_e1412].f2_.w;
                    let _e1542 = uniform_struct_0_3_.f6_.f0_[_e1412].f3_.w;
                    let _e1548 = (_e1542 + (((in0_.x * _e1521) + (in0_.y * _e1528)) + (in0_.z * _e1535)));
                    let _e1565 = textureSampleCompareLevel(tex_0_11_, sampler_0_5_, vec2<f32>(((((_e1440 + (((in0_.x * _e1419) + (in0_.y * _e1426)) + (in0_.z * _e1433))) / _e1548) * 0.5f) + 0.5f), (0.5f - (((_e1474 + (((in0_.x * _e1453) + (in0_.y * _e1460)) + (in0_.z * _e1467))) / _e1548) * 0.5f))), _e1412, (((_e1508 + (((in0_.x * _e1487) + (in0_.y * _e1494)) + (in0_.z * _e1501))) / _e1548) + -0.001f));
                    vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1565, _e1391, select(_e1406, 1f, (_e1406 > 1f)));
                } else {
                    vis_u002e_sroa_u002e_0_u002e_0_ = _e1391;
                }
                let _e1570 = vis_u002e_sroa_u002e_0_u002e_0_;
                radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1160 * _e1570);
                radiance_u002e_sroa_u002e_10_u002e_0_ = (_e1161 * _e1570);
                radiance_u002e_sroa_u002e_15_u002e_0_ = (_e1162 * _e1570);
            } else {
                radiance_u002e_sroa_u002e_0_u002e_0_ = _e1160;
                radiance_u002e_sroa_u002e_10_u002e_0_ = _e1161;
                radiance_u002e_sroa_u002e_15_u002e_0_ = _e1162;
            }
            let _e1581 = radiance_u002e_sroa_u002e_0_u002e_0_;
            let _e1583 = radiance_u002e_sroa_u002e_10_u002e_0_;
            let _e1585 = radiance_u002e_sroa_u002e_15_u002e_0_;
            let _e1587 = (_e847 + 19u);
            let _e1590 = storage_0_13_[_e1587];
            if !((bitcast<f32>(_e1590) >= 0f)) {
                radiance_u002e_sroa_u002e_0_u002e_2_ = _e1581;
                radiance_u002e_sroa_u002e_10_u002e_2_ = _e1583;
                radiance_u002e_sroa_u002e_15_u002e_2_ = _e1585;
            } else {
                if !((_e1165 <= 0.5f)) {
                    radiance_u002e_sroa_u002e_0_u002e_1_ = _e1581;
                    radiance_u002e_sroa_u002e_10_u002e_1_ = _e1583;
                    radiance_u002e_sroa_u002e_15_u002e_1_ = _e1585;
                } else {
                    let _e1608 = storage_0_13_[(_e847 + 20u)];
                    let _e1614 = storage_0_13_[(_e847 + 24u)];
                    let _e1620 = storage_0_13_[(_e847 + 28u)];
                    let _e1626 = storage_0_13_[(_e847 + 32u)];
                    let _e1638 = storage_0_13_[(_e847 + 21u)];
                    let _e1644 = storage_0_13_[(_e847 + 25u)];
                    let _e1650 = storage_0_13_[(_e847 + 29u)];
                    let _e1656 = storage_0_13_[(_e847 + 33u)];
                    let _e1668 = storage_0_13_[(_e847 + 22u)];
                    let _e1674 = storage_0_13_[(_e847 + 26u)];
                    let _e1680 = storage_0_13_[(_e847 + 30u)];
                    let _e1686 = storage_0_13_[(_e847 + 34u)];
                    let _e1698 = storage_0_13_[(_e847 + 23u)];
                    let _e1704 = storage_0_13_[(_e847 + 27u)];
                    let _e1710 = storage_0_13_[(_e847 + 31u)];
                    let _e1716 = storage_0_13_[(_e847 + 35u)];
                    let _e1723 = ((((in0_.x * bitcast<f32>(_e1698)) + (in0_.y * bitcast<f32>(_e1704))) + (in0_.z * bitcast<f32>(_e1710))) + bitcast<f32>(_e1716));
                    let _e1728 = (((((((in0_.x * bitcast<f32>(_e1608)) + (in0_.y * bitcast<f32>(_e1614))) + (in0_.z * bitcast<f32>(_e1620))) + bitcast<f32>(_e1626)) / _e1723) * 0.5f) + 0.5f);
                    let _e1733 = (0.5f - ((((((in0_.x * bitcast<f32>(_e1638)) + (in0_.y * bitcast<f32>(_e1644))) + (in0_.z * bitcast<f32>(_e1650))) + bitcast<f32>(_e1656)) / _e1723) * 0.5f));
                    let _e1738 = storage_0_13_[(_e847 | 3u)];
                    let _e1739 = bitcast<f32>(_e1738);
                    let _e1742 = storage_0_13_[_e1587];
                    if (_e1739 > 0f) {
                        let _e1751 = storage_0_13_[(_e847 | 1u)];
                        let _e1757 = storage_0_13_[(_e847 | 2u)];
                        let _e1761 = storage_0_13_[_e1587];
                        let _e1766 = (((bitcast<f32>(_e1761) - _e1739) * 0.25f) / _e1739);
                        let _e1768 = (1f - _e1766);
                        let _e1770 = select(_e1728, _e1766, (_e1728 < _e1766));
                        let _e1774 = select(_e1733, _e1766, (_e1733 < _e1766));
                        layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e1774, _e1768, (_e1774 > _e1768)) * _e1739) + bitcast<f32>(_e1757));
                        u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e1770, _e1768, (_e1770 > _e1768)) * _e1739) + bitcast<f32>(_e1751));
                    } else {
                        layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e1742));
                        v_u002e_sroa_u002e_0_u002e_0_ = _e1733;
                        u_u002e_sroa_u002e_0_u002e_0_ = _e1728;
                    }
                    let _e1789 = layer_u002e_sroa_u002e_0_u002e_0_;
                    let _e1791 = v_u002e_sroa_u002e_0_u002e_0_;
                    let _e1793 = u_u002e_sroa_u002e_0_u002e_0_;
                    let _e1800 = textureSampleCompareLevel(tex_0_4_, sampler_0_5_, vec2<f32>(_e1793, _e1791), _e1789, ((((((in0_.x * bitcast<f32>(_e1668)) + (in0_.y * bitcast<f32>(_e1674))) + (in0_.z * bitcast<f32>(_e1680))) + bitcast<f32>(_e1686)) / _e1723) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1581 * _e1800);
                    radiance_u002e_sroa_u002e_10_u002e_1_ = (_e1583 * _e1800);
                    radiance_u002e_sroa_u002e_15_u002e_1_ = (_e1585 * _e1800);
                }
                let _e1808 = radiance_u002e_sroa_u002e_0_u002e_1_;
                let _e1810 = radiance_u002e_sroa_u002e_10_u002e_1_;
                let _e1812 = radiance_u002e_sroa_u002e_15_u002e_1_;
                if (_e1165 > 0.5f) {
                    let _e1817 = storage_0_13_[_e857];
                    let _e1821 = storage_0_13_[_e863];
                    let _e1825 = storage_0_13_[_e869];
                    let _e1827 = (in0_.x - bitcast<f32>(_e1817));
                    let _e1828 = (in0_.y - bitcast<f32>(_e1821));
                    let _e1829 = (in0_.z - bitcast<f32>(_e1825));
                    let _e1830 = abs(_e1827);
                    let _e1831 = abs(_e1828);
                    let _e1833 = select(_e1830, _e1831, (_e1831 > _e1830));
                    let _e1834 = abs(_e1829);
                    let _e1839 = storage_0_13_[_e1034];
                    let _e1840 = bitcast<f32>(_e1839);
                    let _e1844 = select(_e1840, 1f, (_e1840 < 1f));
                    let _e1846 = (_e1844 + -0.1f);
                    let _e1854 = (((_e1844 / _e1846) - ((_e1844 * 0.1f) / (select(_e1833, _e1834, (_e1834 > _e1833)) * _e1846))) + -0.001f);
                    let _e1859 = storage_0_13_[(_e847 | 3u)];
                    let _e1860 = bitcast<f32>(_e1859);
                    if (_e1860 > 0f) {
                        let _e1863 = abs(_e1827);
                        let _e1864 = abs(_e1828);
                        let _e1865 = abs(_e1829);
                        let _e1867 = select(_e1864, _e1865, (_e1865 > _e1864));
                        let _e1869 = select(_e1863, _e1867, (_e1867 > _e1863));
                        let _e1870 = -(_e1829);
                        let _e1871 = -(_e1828);
                        if ((_e1863 >= _e1864) & (_e1863 >= _e1865)) {
                            if (_e1827 < 0f) {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e1871;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1829;
                                face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            } else {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e1871;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1870;
                                face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        } else {
                            if !((_e1864 >= _e1865)) {
                                if (_e1829 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1871;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = -(_e1827);
                                    face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1871;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1827;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                }
                            } else {
                                if (_e1828 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1870;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1827;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1829;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1827;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                }
                            }
                        }
                        let _e1909 = tc_u002e_sroa_u002e_0_u002e_0_;
                        let _e1911 = sc_u002e_sroa_u002e_0_u002e_0_;
                        let _e1913 = face_u002e_sroa_u002e_0_u002e_0_;
                        let _e1918 = (((_e1911 / _e1869) * 0.5f) + 0.5f);
                        let _e1923 = (((_e1909 / _e1869) * 0.5f) + 0.5f);
                        let _e1928 = storage_0_13_[(_e847 | 1u)];
                        let _e1934 = storage_0_13_[(_e847 | 2u)];
                        let _e1938 = storage_0_13_[_e1587];
                        let _e1939 = bitcast<f32>(_e1938);
                        let _e1943 = (((_e1939 - _e1860) * 0.25f) / _e1860);
                        let _e1945 = (1f - _e1943);
                        let _e1947 = select(_e1918, _e1943, (_e1918 < _e1943));
                        let _e1951 = select(_e1923, _e1943, (_e1923 < _e1943));
                        let _e1964 = textureSampleCompareLevel(tex_0_4_, sampler_0_5_, vec2<f32>((((_e1913 * _e1939) + bitcast<f32>(_e1928)) + (select(_e1947, _e1945, (_e1947 > _e1945)) * _e1860)), ((select(_e1951, _e1945, (_e1951 > _e1945)) * _e1860) + bitcast<f32>(_e1934))), 0u, _e1854);
                        _0_u002e_sroa_u002e_0_u002e_0_3 = _e1964;
                    } else {
                        let _e1968 = storage_0_13_[_e1587];
                        let _e1974 = textureSampleCompareLevel(tex_0_6_, sampler_0_5_, vec3<f32>(_e1827, _e1828, _e1829), u32(bitcast<f32>(_e1968)), _e1854);
                        _0_u002e_sroa_u002e_0_u002e_0_3 = _e1974;
                    }
                    let _e1977 = _0_u002e_sroa_u002e_0_u002e_0_3;
                    radiance_u002e_sroa_u002e_0_u002e_2_ = (_e1808 * _e1977);
                    radiance_u002e_sroa_u002e_10_u002e_2_ = (_e1810 * _e1977);
                    radiance_u002e_sroa_u002e_15_u002e_2_ = (_e1812 * _e1977);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1808;
                    radiance_u002e_sroa_u002e_10_u002e_2_ = _e1810;
                    radiance_u002e_sroa_u002e_15_u002e_2_ = _e1812;
                }
            }
            let _e1988 = radiance_u002e_sroa_u002e_0_u002e_2_;
            let _e1990 = radiance_u002e_sroa_u002e_10_u002e_2_;
            let _e1992 = radiance_u002e_sroa_u002e_15_u002e_2_;
            let _e1995 = storage_0_13_[_e847];
            let _e1996 = bitcast<f32>(_e1995);
            let _e1999 = storage_0_13_[_e847];
            let _e2000 = bitcast<f32>(_e1999);
            let _e2003 = storage_0_13_[_e857];
            let _e2004 = bitcast<f32>(_e2003);
            let _e2007 = storage_0_13_[_e863];
            let _e2008 = bitcast<f32>(_e2007);
            let _e2011 = storage_0_13_[_e869];
            let _e2012 = bitcast<f32>(_e2011);
            if (_e2000 < 2.5f) {
                _6_u002e_sroa_u002e_0_u002e_0_ = _e2004;
                _6_u002e_sroa_u002e_6_u002e_0_ = _e2008;
                _6_u002e_sroa_u002e_9_u002e_0_ = _e2012;
            } else {
                let _e2022 = storage_0_13_[(_e847 | 1u)];
                let _e2023 = bitcast<f32>(_e2022);
                let _e2028 = storage_0_13_[(_e847 | 2u)];
                let _e2029 = bitcast<f32>(_e2028);
                let _e2034 = storage_0_13_[(_e847 | 3u)];
                let _e2035 = bitcast<f32>(_e2034);
                if (_e2000 < 4f) {
                    let _e2040 = storage_0_13_[_e1093];
                    let _e2041 = bitcast<f32>(_e2040);
                    let _e2044 = storage_0_13_[_e1099];
                    let _e2045 = bitcast<f32>(_e2044);
                    let _e2048 = storage_0_13_[_e1105];
                    let _e2049 = bitcast<f32>(_e2048);
                    let _e2053 = (1f / length(vec3<f32>(_e2041, _e2045, _e2049)));
                    let _e2054 = (_e2053 * _e2041);
                    let _e2055 = (_e2053 * _e2045);
                    let _e2056 = (_e2053 * _e2049);
                    let _e2059 = storage_0_13_[_e1136];
                    let _e2060 = bitcast<f32>(_e2059);
                    let _e2063 = storage_0_13_[_e1130];
                    let _e2064 = bitcast<f32>(_e2063);
                    let _e2065 = (in0_.x - _e2004);
                    let _e2066 = (in0_.y - _e2008);
                    let _e2067 = (in0_.z - _e2012);
                    let _e2071 = (1f / length(vec3<f32>(_e2023, _e2029, _e2035)));
                    let _e2072 = (_e2071 * _e2023);
                    let _e2073 = (_e2071 * _e2029);
                    let _e2074 = (_e2071 * _e2035);
                    let _e2079 = clamp(dot(vec3<f32>(_e2065, _e2066, _e2067), vec3<f32>(_e2054, _e2055, _e2056)), -(_e2060), _e2060);
                    let _e2084 = clamp(dot(vec3<f32>(_e2065, _e2066, _e2067), vec3<f32>(_e2072, _e2073, _e2074)), -(_e2064), _e2064);
                    _6_u002e_sroa_u002e_0_u002e_0_ = (((_e2054 * _e2079) + (_e2072 * _e2084)) + _e2004);
                    _6_u002e_sroa_u002e_6_u002e_0_ = (((_e2055 * _e2079) + (_e2073 * _e2084)) + _e2008);
                    _6_u002e_sroa_u002e_9_u002e_0_ = (((_e2056 * _e2079) + (_e2074 * _e2084)) + _e2012);
                } else {
                    let _e2102 = storage_0_13_[_e1136];
                    let _e2106 = (1f / length(vec3<f32>(_e2023, _e2029, _e2035)));
                    let _e2107 = (_e2106 * _e2023);
                    let _e2108 = (_e2106 * _e2029);
                    let _e2109 = (_e2106 * _e2035);
                    let _e2110 = (in0_.x - _e2004);
                    let _e2111 = (in0_.y - _e2008);
                    let _e2112 = (in0_.z - _e2012);
                    let _e2115 = dot(vec3<f32>(_e2110, _e2111, _e2112), vec3<f32>(_e2107, _e2108, _e2109));
                    let _e2119 = (_e2110 - (_e2115 * _e2107));
                    let _e2120 = (_e2111 - (_e2115 * _e2108));
                    let _e2121 = (_e2112 - (_e2115 * _e2109));
                    let _e2123 = length(vec3<f32>(_e2119, _e2120, _e2121));
                    if (_e2123 > 0.000001f) {
                        pull_u002e_sroa_u002e_0_u002e_0_1 = min((bitcast<f32>(_e2102) / _e2123), 1f);
                    } else {
                        pull_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                    }
                    let _e2134 = pull_u002e_sroa_u002e_0_u002e_0_1;
                    _6_u002e_sroa_u002e_0_u002e_0_ = ((_e2119 * _e2134) + _e2004);
                    _6_u002e_sroa_u002e_6_u002e_0_ = ((_e2120 * _e2134) + _e2008);
                    _6_u002e_sroa_u002e_9_u002e_0_ = ((_e2121 * _e2134) + _e2012);
                }
            }
            let _e2145 = _6_u002e_sroa_u002e_0_u002e_0_;
            let _e2147 = _6_u002e_sroa_u002e_6_u002e_0_;
            let _e2149 = _6_u002e_sroa_u002e_9_u002e_0_;
            let _e2150 = (_e2145 - in0_.x);
            let _e2151 = (_e2147 - in0_.y);
            let _e2152 = (_e2149 - in0_.z);
            let _e2154 = length(vec3<f32>(_e2150, _e2151, _e2152));
            let _e2160 = (1f / select(_e2154, 0.000001f, (_e2154 < 0.000001f)));
            let _e2168 = select(1f, 0f, (_e1996 < 0.5f));
            let _e2171 = storage_0_13_[_e1093];
            let _e2172 = bitcast<f32>(_e2171);
            let _e2175 = storage_0_13_[_e1099];
            let _e2176 = bitcast<f32>(_e2175);
            let _e2179 = storage_0_13_[_e1105];
            let _e2180 = bitcast<f32>(_e2179);
            let _e2184 = (1f / length(vec3<f32>(_e2172, _e2176, _e2180)));
            let _e2193 = storage_0_13_[_e847];
            let _e2194 = bitcast<f32>(_e2193);
            if (_e2194 < 2.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
            } else {
                let _e2203 = storage_0_13_[_e1136];
                let _e2204 = bitcast<f32>(_e2203);
                if (_e2194 < 4f) {
                    let _e2207 = storage_0_13_[_e1130];
                    let _e2208 = bitcast<f32>(_e2207);
                    _0_u002e_sroa_u002e_0_u002e_0_2 = sqrt(((_e2204 * _e2204) + (_e2208 * _e2208)));
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = _e2204;
                }
            }
            let _e2216 = _0_u002e_sroa_u002e_0_u002e_0_2;
            let _e2219 = (!((_e1996 < 2.5f)) & (_e2216 < 0.000001f));
            let _e2226 = mix(select((_e2184 * _e2172), 0f, _e2219), (_e2150 * _e2160), _e2168);
            let _e2227 = mix(select((_e2184 * _e2176), 0f, _e2219), (_e2151 * _e2160), _e2168);
            let _e2228 = mix(select((_e2184 * _e2180), 1f, _e2219), (_e2152 * _e2160), _e2168);
            let _e2232 = (1f / length(vec3<f32>(_e2226, _e2227, _e2228)));
            let _e2233 = (_e2226 * _e2232);
            let _e2234 = (_e2227 * _e2232);
            let _e2235 = (_e2228 * _e2232);
            let _e2238 = storage_0_13_[_e847];
            let _e2239 = bitcast<f32>(_e2238);
            if (_e2239 < 2.5f) {
                _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            } else {
                let _e2248 = storage_0_13_[_e1136];
                let _e2249 = bitcast<f32>(_e2248);
                if (_e2239 < 4f) {
                    let _e2252 = storage_0_13_[_e1130];
                    let _e2253 = bitcast<f32>(_e2252);
                    _0_u002e_sroa_u002e_0_u002e_0_1 = sqrt(((_e2249 * _e2249) + (_e2253 * _e2253)));
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_1 = _e2249;
                }
            }
            let _e2261 = _0_u002e_sroa_u002e_0_u002e_0_1;
            if !((_e2261 <= 0f)) {
                let _e2267 = storage_0_13_[_e847];
                let _e2268 = bitcast<f32>(_e2267);
                let _e2271 = storage_0_13_[_e857];
                let _e2272 = bitcast<f32>(_e2271);
                let _e2275 = storage_0_13_[_e863];
                let _e2276 = bitcast<f32>(_e2275);
                let _e2279 = storage_0_13_[_e869];
                let _e2280 = bitcast<f32>(_e2279);
                if (_e2268 < 2.5f) {
                    _7_u002e_sroa_u002e_0_u002e_0_ = _e2272;
                    _7_u002e_sroa_u002e_6_u002e_0_ = _e2276;
                    _7_u002e_sroa_u002e_9_u002e_0_ = _e2280;
                } else {
                    let _e2290 = storage_0_13_[(_e847 | 1u)];
                    let _e2291 = bitcast<f32>(_e2290);
                    let _e2296 = storage_0_13_[(_e847 | 2u)];
                    let _e2297 = bitcast<f32>(_e2296);
                    let _e2302 = storage_0_13_[(_e847 | 3u)];
                    let _e2303 = bitcast<f32>(_e2302);
                    if (_e2268 < 4f) {
                        let _e2308 = storage_0_13_[_e1093];
                        let _e2309 = bitcast<f32>(_e2308);
                        let _e2312 = storage_0_13_[_e1099];
                        let _e2313 = bitcast<f32>(_e2312);
                        let _e2316 = storage_0_13_[_e1105];
                        let _e2317 = bitcast<f32>(_e2316);
                        let _e2321 = (1f / length(vec3<f32>(_e2309, _e2313, _e2317)));
                        let _e2322 = (_e2321 * _e2309);
                        let _e2323 = (_e2321 * _e2313);
                        let _e2324 = (_e2321 * _e2317);
                        let _e2327 = storage_0_13_[_e1136];
                        let _e2328 = bitcast<f32>(_e2327);
                        let _e2331 = storage_0_13_[_e1130];
                        let _e2332 = bitcast<f32>(_e2331);
                        let _e2333 = (in0_.x - _e2272);
                        let _e2334 = (in0_.y - _e2276);
                        let _e2335 = (in0_.z - _e2280);
                        let _e2339 = (1f / length(vec3<f32>(_e2291, _e2297, _e2303)));
                        let _e2340 = (_e2339 * _e2291);
                        let _e2341 = (_e2339 * _e2297);
                        let _e2342 = (_e2339 * _e2303);
                        let _e2347 = clamp(dot(vec3<f32>(_e2333, _e2334, _e2335), vec3<f32>(_e2322, _e2323, _e2324)), -(_e2328), _e2328);
                        let _e2352 = clamp(dot(vec3<f32>(_e2333, _e2334, _e2335), vec3<f32>(_e2340, _e2341, _e2342)), -(_e2332), _e2332);
                        _7_u002e_sroa_u002e_0_u002e_0_ = (((_e2322 * _e2347) + (_e2340 * _e2352)) + _e2272);
                        _7_u002e_sroa_u002e_6_u002e_0_ = (((_e2323 * _e2347) + (_e2341 * _e2352)) + _e2276);
                        _7_u002e_sroa_u002e_9_u002e_0_ = (((_e2324 * _e2347) + (_e2342 * _e2352)) + _e2280);
                    } else {
                        let _e2370 = storage_0_13_[_e1136];
                        let _e2374 = (1f / length(vec3<f32>(_e2291, _e2297, _e2303)));
                        let _e2375 = (_e2374 * _e2291);
                        let _e2376 = (_e2374 * _e2297);
                        let _e2377 = (_e2374 * _e2303);
                        let _e2378 = (in0_.x - _e2272);
                        let _e2379 = (in0_.y - _e2276);
                        let _e2380 = (in0_.z - _e2280);
                        let _e2383 = dot(vec3<f32>(_e2378, _e2379, _e2380), vec3<f32>(_e2375, _e2376, _e2377));
                        let _e2387 = (_e2378 - (_e2383 * _e2375));
                        let _e2388 = (_e2379 - (_e2383 * _e2376));
                        let _e2389 = (_e2380 - (_e2383 * _e2377));
                        let _e2391 = length(vec3<f32>(_e2387, _e2388, _e2389));
                        if (_e2391 > 0.000001f) {
                            pull_u002e_sroa_u002e_0_u002e_0_ = min((bitcast<f32>(_e2370) / _e2391), 1f);
                        } else {
                            pull_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        }
                        let _e2402 = pull_u002e_sroa_u002e_0_u002e_0_;
                        _7_u002e_sroa_u002e_0_u002e_0_ = ((_e2387 * _e2402) + _e2272);
                        _7_u002e_sroa_u002e_6_u002e_0_ = ((_e2388 * _e2402) + _e2276);
                        _7_u002e_sroa_u002e_9_u002e_0_ = ((_e2389 * _e2402) + _e2280);
                    }
                }
                let _e2413 = _7_u002e_sroa_u002e_0_u002e_0_;
                let _e2415 = _7_u002e_sroa_u002e_6_u002e_0_;
                let _e2417 = _7_u002e_sroa_u002e_9_u002e_0_;
                let _e2422 = length(vec3<f32>((_e2413 - in0_.x), (_e2415 - in0_.y), (_e2417 - in0_.z)));
                _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e2261 / select(_e2422, 0.000001f, (_e2422 < 0.000001f))), 0f, 1f);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e2435 = _0_u002e_sroa_u002e_0_u002e_0_;
            let _e2440 = ((_e37 + _e2233) + 0f);
            let _e2442 = ((_e38 + _e2234) + 0f);
            let _e2444 = ((_e39 + _e2235) + 0.000001f);
            let _e2448 = (1f / length(vec3<f32>(_e2440, _e2442, _e2444)));
            let _e2449 = (_e2440 * _e2448);
            let _e2450 = (_e2442 * _e2448);
            let _e2451 = (_e2444 * _e2448);
            let _e2454 = dot(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e2233, _e2234, _e2235));
            let _e2458 = select(_e2454, 0.000001f, (_e2454 < 0.000001f));
            let _e2461 = dot(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e2449, _e2450, _e2451));
            let _e2464 = dot(vec3<f32>(_e37, _e38, _e39), vec3<f32>(_e2449, _e2450, _e2451));
            let _e2468 = select(_e2464, 0.000001f, (_e2464 < 0.000001f));
            if (_e2458 > 0.000001f) {
                let _e2474 = select(_e2461, 0.000001f, (_e2461 < 0.000001f));
                let _e2477 = min((_e154 + _e2435), 1f);
                let _e2478 = mix(_e744, _e641, _e86);
                let _e2479 = mix(_e744, _e642, _e86);
                let _e2480 = mix(_e744, _e643, _e86);
                let _e2484 = pow(abs(0.85714287f), 5f);
                let _e2488 = select(_e2484, -(_e2484), (0.85714287f < 0f));
                let _e2490 = (1f - _e2478);
                let _e2492 = (_e2478 + (_e2490 * _e2488));
                let _e2494 = (1f - _e2479);
                let _e2496 = (_e2479 + (_e2494 * _e2488));
                let _e2498 = (1f - _e2480);
                let _e2500 = (_e2480 + (_e2498 * _e2488));
                let _e2505 = (1f - _e2468);
                let _e2516 = ((_e2468 * pow(abs(_e2505), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e2519 = pow(abs(_e2505), 5f);
                let _e2523 = select(_e2519, -(_e2519), (_e2505 < 0f));
                let _e2545 = mix(_e744, _e641, _e86);
                let _e2546 = mix(_e744, _e642, _e86);
                let _e2547 = mix(_e744, _e643, _e86);
                let _e2551 = pow(abs(0.85714287f), 5f);
                let _e2555 = select(_e2551, -(_e2551), (0.85714287f < 0f));
                let _e2557 = (1f - _e2545);
                let _e2559 = (_e2545 + (_e2557 * _e2555));
                let _e2561 = (1f - _e2546);
                let _e2563 = (_e2546 + (_e2561 * _e2555));
                let _e2565 = (1f - _e2547);
                let _e2567 = (_e2547 + (_e2565 * _e2555));
                let _e2581 = ((_e2468 * pow(abs(_e2505), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e2584 = pow(abs(_e2505), 5f);
                let _e2588 = select(_e2584, -(_e2584), (_e2505 < 0f));
                let _e2610 = (_e2477 * _e2477);
                let _e2612 = (_e2610 * sqrt(_e751));
                let _e2615 = (_e746 * (_e2610 * sqrt(_e751)));
                let _e2618 = dot(vec3<f32>(_e2449, _e2450, _e2451), vec3<f32>(_e54, _e55, _e56));
                let _e2621 = dot(vec3<f32>(_e2449, _e2450, _e2451), vec3<f32>(cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).x, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).y, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).z));
                let _e2623 = (_e2612 * _e2612);
                let _e2626 = (_e2615 * _e2615);
                let _e2629 = (_e2474 * _e2474);
                let _e2630 = (_e2629 + (((_e2618 * _e2618) / _e2623) + ((_e2621 * _e2621) / _e2626)));
                let _e2637 = (1f / (_e2630 * (((_e2612 * 3.1415927f) * _e2615) * _e2630)));
                let _e2640 = dot(vec3<f32>(_e37, _e38, _e39), vec3<f32>(_e54, _e55, _e56));
                let _e2643 = dot(vec3<f32>(_e37, _e38, _e39), vec3<f32>(cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).x, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).y, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).z));
                let _e2646 = dot(vec3<f32>(_e2233, _e2234, _e2235), vec3<f32>(_e54, _e55, _e56));
                let _e2649 = dot(vec3<f32>(_e2233, _e2234, _e2235), vec3<f32>(cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).x, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).y, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).z));
                let _e2655 = (_e2458 * _e2458);
                let _e2675 = (0.5f / max(((_e46 * sqrt(max((_e2655 + ((_e2623 * (_e2646 * _e2646)) + (_e2626 * (_e2649 * _e2649)))), 0.000001f))) + (_e2458 * sqrt(max((_e566 + ((_e2623 * (_e2640 * _e2640)) + (_e2626 * (_e2643 * _e2643)))), 0.000001f)))), 0.000001f));
                let _e2692 = select(_e2477, _e80, (_e2477 < _e80));
                let _e2696 = (1f / length(vec3<f32>(_e755, _e756, _e757)));
                let _e2703 = (_e2233 - (_e15 * _e2458));
                let _e2704 = (_e2234 - (_e16 * _e2458));
                let _e2705 = (_e2235 - (_e17 * _e2458));
                let _e2709 = (1f / length(vec3<f32>(_e2703, _e2704, _e2705)));
                let _e2715 = dot(vec3<f32>((_e755 * _e2696), (_e756 * _e2696), (_e757 * _e2696)), vec3<f32>((_e2703 * _e2709), (_e2704 * _e2709), (_e2705 * _e2709)));
                let _e2722 = max((_e2692 * _e2692), 0.000001f);
                let _e2723 = (_e2722 * _e2722);
                let _e2736 = acos(max(_e46, 0f));
                let _e2739 = acos(max(_e2458, 0f));
                let _e2763 = (max((1f - dot(vec3<f32>((max(((_e2478 + (_e2490 * _e2523)) - ((_e2492 - (_e2492 * _e175)) * _e2516)), 0f) * _e110), (max(((_e2479 + (_e2494 * _e2523)) - ((_e2496 - (_e2496 * _e181)) * _e2516)), 0f) * _e110), (max(((_e2480 + (_e2498 * _e2523)) - ((_e2500 - (_e2500 * _e187)) * _e2516)), 0f) * _e110)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e2723 * 0.5f) / (_e2723 + 0.57f))) + (tan(min(_e2736, _e2739)) * ((((_e2723 * 0.45f) / (_e2723 + 0.09f)) * select(0f, _e2715, (_e2715 > 0f))) * sin(max(_e2736, _e2739))))) * 0.31830987f));
                if _e646 {
                    let _e2781 = pow(abs(_e2505), 5f);
                    let _e2789 = (_e768 * sqrt(_e775));
                    let _e2792 = (_e770 * (_e768 * sqrt(_e775)));
                    let _e2795 = dot(vec3<f32>(_e2449, _e2450, _e2451), vec3<f32>(_e54, _e55, _e56));
                    let _e2798 = dot(vec3<f32>(_e2449, _e2450, _e2451), vec3<f32>(cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).x, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).y, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).z));
                    let _e2800 = (_e2789 * _e2789);
                    let _e2803 = (_e2792 * _e2792);
                    let _e2806 = (_e2629 + (((_e2795 * _e2795) / _e2800) + ((_e2798 * _e2798) / _e2803)));
                    let _e2816 = dot(vec3<f32>(_e37, _e38, _e39), vec3<f32>(_e54, _e55, _e56));
                    let _e2819 = dot(vec3<f32>(_e37, _e38, _e39), vec3<f32>(cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).x, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).y, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).z));
                    let _e2822 = dot(vec3<f32>(_e2233, _e2234, _e2235), vec3<f32>(_e54, _e55, _e56));
                    let _e2825 = dot(vec3<f32>(_e2233, _e2234, _e2235), vec3<f32>(cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).x, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).y, cross(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e54, _e55, _e56)).z));
                    let _e2852 = ((_e765 + ((1f - _e765) * select(_e2781, -(_e2781), (_e2505 < 0f)))) * ((1f / (_e2806 * (((_e2789 * 3.1415927f) * _e2792) * _e2806))) * (0.5f / max(((_e46 * sqrt(max((_e2655 + ((_e2800 * (_e2822 * _e2822)) + (_e2803 * (_e2825 * _e2825)))), 0.000001f))) + (_e2458 * sqrt(max((_e566 + ((_e2800 * (_e2816 * _e2816)) + (_e2803 * (_e2819 * _e2819)))), 0.000001f)))), 0.000001f))));
                    coat_u002e_sroa_u002e_0_u002e_0_ = ((_e2852 * _e360) * _e337);
                    coat_u002e_sroa_u002e_5_u002e_0_ = ((_e2852 * _e366) * _e337);
                    coat_u002e_sroa_u002e_8_u002e_0_ = ((_e2852 * _e372) * _e337);
                } else {
                    coat_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2869 = coat_u002e_sroa_u002e_0_u002e_0_;
                let _e2871 = coat_u002e_sroa_u002e_5_u002e_0_;
                let _e2873 = coat_u002e_sroa_u002e_8_u002e_0_;
                if !((_e307 <= 0f)) {
                    let _e2876 = (((_e779 + -1f) * _e2629) + 1f);
                    let _e2897 = ((_e2468 * ((1f / ((_e779 * (((1f / _e46) + (1f / _e2458)) + -2f)) + 1f)) * (_e779 / ((_e2876 * _e2876) * 3.1415927f)))) / max(((_e46 * 4f) * _e2458), 0.000001f));
                    fuzz_u002e_sroa_u002e_0_u002e_0_ = ((_e2897 * bitcast<f32>(_e318)) * _e307);
                    fuzz_u002e_sroa_u002e_5_u002e_0_ = ((_e2897 * bitcast<f32>(_e324)) * _e307);
                    fuzz_u002e_sroa_u002e_8_u002e_0_ = ((_e2897 * bitcast<f32>(_e330)) * _e307);
                } else {
                    fuzz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2914 = fuzz_u002e_sroa_u002e_0_u002e_0_;
                let _e2916 = fuzz_u002e_sroa_u002e_5_u002e_0_;
                let _e2918 = fuzz_u002e_sroa_u002e_8_u002e_0_;
                if !((_e193 <= 0f)) {
                    let _e2920 = ((_e154 * _e154) * sqrt(_e751));
                    if !((_e199 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(_e215, 0.000001f))) / _e199);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(_e221, 0.000001f))) / _e199);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(_e227, 0.000001f))) / _e199);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e2940 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e2942 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e2944 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e2947 = pow(abs(_e802), 5f);
                    let _e2956 = (_e2920 * _e2920);
                    let _e2961 = ((_e2629 * (_e2956 + -1f)) + 1f);
                    let _e2967 = (1f - _e2956);
                    let _e2986 = ((1f - (_e744 + ((1f - _e744) * select(_e2947, -(_e2947), (_e802 < 0f))))) * ((_e2956 / (_e2961 * (_e2961 * 3.1415927f))) * (0.5f / max(((_e46 * sqrt(max((_e2956 + (_e2655 * _e2967)), 0.000001f))) + (_e2458 * sqrt(max((_e2956 + (_e566 * _e2967)), 0.000001f)))), 0.000001f))));
                    transmission_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e199 * -(_e2940))) * _e2986) * _e215) * _e193);
                    transmission_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e199 * -(_e2942))) * _e2986) * _e221) * _e193);
                    transmission_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e199 * -(_e2944))) * _e2986) * _e227) * _e193);
                } else {
                    transmission_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    transmission_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    transmission_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3015 = transmission_u002e_sroa_u002e_0_u002e_0_;
                let _e3017 = transmission_u002e_sroa_u002e_5_u002e_0_;
                let _e3019 = transmission_u002e_sroa_u002e_8_u002e_0_;
                if !((_e253 <= 0f)) {
                    let _e3024 = length(vec3<f32>((_e755 - _e2703), (_e756 - _e2704), (_e757 - _e2705)));
                    let _e3026 = sqrt(3f);
                    let _e3049 = -(_e3024);
                    let _e3057 = (max(((clamp(((_e46 * _e2458) + (((_e570 + max((1f - _e2655), 0f)) - (_e3024 * _e3024)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e270)) + 1f), 0f) * 0.31830987f);
                    subsurface_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e259 * bitcast<f32>(_e264)), 0.000001f)) * _e3026) * _e3049)) * _e3057) * _e277) * _e253);
                    subsurface_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e259 * bitcast<f32>(_e294)), 0.000001f)) * _e3026) * _e3049)) * _e3057) * _e283) * _e253);
                    subsurface_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e259 * bitcast<f32>(_e300)), 0.000001f)) * _e3026) * _e3049)) * _e3057) * _e289) * _e253);
                } else {
                    subsurface_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    subsurface_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    subsurface_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e3077 = subsurface_u002e_sroa_u002e_0_u002e_0_;
                let _e3079 = subsurface_u002e_sroa_u002e_5_u002e_0_;
                let _e3081 = subsurface_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e836 + (_e1988 * (_e2458 * ((((_e721 * ((_e623 * ((((max(((_e2545 + (_e2557 * _e2588)) - ((_e2559 - (_e2559 * _e175)) * _e2581)), 0f) * _e110) * _e2637) * _e2675) * _e74)) + (_e623 * (((_e759 * _e92) * _e2763) * _e74)))) + _e2869) + (_e2914 + _e3015)) + _e3077))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e834 + (_e1990 * (_e2458 * ((((_e723 * ((_e628 * ((((max(((_e2546 + (_e2561 * _e2588)) - ((_e2563 - (_e2563 * _e181)) * _e2581)), 0f) * _e110) * _e2637) * _e2675) * _e74)) + (_e628 * (((_e759 * _e98) * _e2763) * _e74)))) + _e2871) + (_e2916 + _e3017)) + _e3079))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e832 + (_e1992 * (_e2458 * ((((_e725 * ((_e633 * ((((max(((_e2547 + (_e2565 * _e2588)) - ((_e2567 - (_e2567 * _e187)) * _e2581)), 0f) * _e110) * _e2637) * _e2675) * _e74)) + (_e633 * (((_e759 * _e104) * _e2763) * _e74)))) + _e2873) + (_e2918 + _e3019)) + _e3081))));
            } else {
                lo_u002e_sroa_u002e_0_u002e_1_ = _e836;
                lo_u002e_sroa_u002e_6_u002e_1_ = _e834;
                lo_u002e_sroa_u002e_9_u002e_1_ = _e832;
            }
            let _e3110 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e3110;
            let _e3113 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e3113;
            let _e3116 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e3116;
            let _e3119 = (_e830 + 1u);
            if (_e3119 == _e726) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3110;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e3113;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e3116;
                break;
            } else {
                k_u002e_sroa_u002e_0_u002e_0_ = _e3119;
                lo_u002e_sroa_u002e_9_ = _e3116;
                lo_u002e_sroa_u002e_6_ = _e3113;
                lo_u002e_sroa_u002e_0_ = _e3110;
                continue;
            }
        }
    }
    let _e3135 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e3137 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e3139 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e3149 = uniform_struct_0_3_.f0_.x;
    let _e3153 = uniform_struct_0_3_.f0_.y;
    let _e3157 = uniform_struct_0_3_.f0_.z;
    if !((_e402 <= 0f)) {
        let _e3164 = (_e402 * bitcast<f32>(_e407));
        let _e3165 = (_e402 * bitcast<f32>(_e413));
        let _e3166 = (_e402 * bitcast<f32>(_e419));
        let _e3168 = (1f - _e46);
        let _e3171 = pow(abs(_e3168), 5f);
        let _e3181 = ((1f - _e337) + ((1f - select(_e3171, -(_e3171), (_e3168 < 0f))) * _e337));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e3164 + ((((_e3164 * _e360) * _e3181) - _e3164) * _e337));
        emission_u002e_sroa_u002e_7_u002e_1_ = (_e3165 + ((((_e3165 * _e366) * _e3181) - _e3165) * _e337));
        emission_u002e_sroa_u002e_10_u002e_1_ = (_e3166 + ((((_e3166 * _e372) * _e3181) - _e3166) * _e337));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_7_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_10_u002e_1_ = 0f;
    }
    let _e3207 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e3209 = emission_u002e_sroa_u002e_7_u002e_1_;
    let _e3211 = emission_u002e_sroa_u002e_10_u002e_1_;
    let _e3216 = ((_e163 + -1f) / (_e163 + 1f));
    let _e3217 = (_e3216 * _e3216);
    let _e3225 = (dot(vec3<f32>(_e15, _e16, _e17), vec3<f32>(_e37, _e38, _e39)) * 2f);
    let _e3234 = uniform_struct_0_3_.f4_;
    let _e3239 = textureSampleLevel(tex_0_7_, sampler_0_10_, vec3<f32>(((_e15 * _e3225) - _e37), ((_e16 * _e3225) - _e38), ((_e17 * _e3225) - _e39)), (_e154 * _e3234));
    let _e3245 = textureSample(tex_0_8_, sampler_0_10_, vec3<f32>(_e15, _e16, _e17));
    let _e3251 = textureSample(tex_0_9_, sampler_0_10_, vec2<f32>(_e46, _e154));
    let _e3255 = (1f - _e86);
    let _e3261 = uniform_struct_0_3_.f3_;
    let _e3274 = max((1f - _e3251.y), 0f);
    let _e3298 = !((bitcast<f32>(_e435) >= 0.5f));
    let _e3299 = select(_e3207, (((_e3135 + (mix(_e92, (_e92 * _e110), _e86) * _e3149)) + _e3207) + (_e3261 * ((_e3239.x * ((mix(_e3217, _e641, _e86) * _e3251.x) + _e3251.y)) + (((_e3255 * _e92) * _e3245.x) * _e3274)))), _e3298);
    let _e3300 = select(_e3209, (((_e3137 + (mix(_e98, (_e98 * _e110), _e86) * _e3153)) + _e3209) + (_e3261 * ((_e3239.y * ((mix(_e3217, _e642, _e86) * _e3251.x) + _e3251.y)) + (((_e3255 * _e98) * _e3245.y) * _e3274)))), _e3298);
    let _e3301 = select(_e3211, (((_e3139 + (mix(_e104, (_e104 * _e110), _e86) * _e3157)) + _e3211) + (_e3261 * ((_e3239.z * ((mix(_e3217, _e643, _e86) * _e3251.x) + _e3251.y)) + (((_e3255 * _e104) * _e3245.z) * _e3274)))), _e3298);
    if ((_e3299 <= _e3299) && (0f <= 0f)) {
        if (abs(_e3299) < 1e20f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e3299;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e3315 = _2_u002e_sroa_u002e_0_u002e_0_;
    if ((_e3300 <= _e3300) && (0f <= 0f)) {
        if (abs(_e3300) < 1e20f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e3300;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e3329 = _3_u002e_sroa_u002e_0_u002e_0_;
    if ((_e3301 <= _e3301) && (0f <= 0f)) {
        if (abs(_e3301) < 1e20f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e3301;
            let _e3339 = _4_u002e_sroa_u002e_0_u002e_0_;
            fragment_out = vec4<f32>(_e3315, _e3329, _e3339, bitcast<f32>(_e425));
            let _e3344 = fragment_out;
            return _e3344;
        }
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e3350 = _4_u002e_sroa_u002e_0_u002e_0_;
    fragment_out = vec4<f32>(_e3315, _e3329, _e3350, bitcast<f32>(_e425));
    let _e3355 = fragment_out;
    return _e3355;
}
