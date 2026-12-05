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
    let _e476 = (_e466 * ((_e468.x * 2f) + -1f));
    let _e481 = (_e466 * ((_e468.y * 2f) + -1f));
    if !((_e468.z <= 0f)) {
        sz_u002e_sroa_u002e_0_u002e_0_ = ((_e468.z * 2f) + -1f);
    } else {
        let _e494 = ((1f - (_e476 * _e476)) - (_e481 * _e481));
        sz_u002e_sroa_u002e_0_u002e_0_ = sqrt(select(0f, _e494, (_e494 > 0f)));
    }
    let _e502 = sz_u002e_sroa_u002e_0_u002e_0_;
    let _e506 = (1f / length(vec3<f32>(_e476, _e481, _e502)));
    let _e507 = (_e476 * _e506);
    let _e508 = (_e481 * _e506);
    let _e509 = (_e502 * _e506);
    let _e522 = ((_e17 * _e509) + ((_e49 * _e507) + (_e65 * _e508)));
    let _e523 = ((_e18 * _e509) + ((_e50 * _e507) + (_e66 * _e508)));
    let _e524 = ((_e19 * _e509) + ((_e51 * _e507) + (_e67 * _e508)));
    let _e528 = (1f / length(vec3<f32>(_e522, _e523, _e524)));
    let _e529 = (_e528 * _e522);
    let _e530 = (_e528 * _e523);
    let _e531 = (_e528 * _e524);
    let _e534 = dot(vec3<f32>(_e529, _e530, _e531), vec3<f32>(_e39, _e40, _e41));
    let _e538 = select(_e534, 0.000001f, (_e534 < 0.000001f));
    let _e539 = (_e448.y * bitcast<f32>(_e156));
    let _e540 = dpdx(_e529);
    let _e541 = dpdx(_e530);
    let _e542 = dpdx(_e531);
    let _e543 = dpdy(_e529);
    let _e544 = dpdy(_e530);
    let _e545 = dpdy(_e531);
    let _e556 = (((dot(vec3<f32>(_e540, _e541, _e542), vec3<f32>(_e540, _e541, _e542)) + dot(vec3<f32>(_e543, _e544, _e545), vec3<f32>(_e543, _e544, _e545))) * 0.15f) * 2f);
    let _e561 = (_e539 * _e539);
    let _e563 = ((_e561 * _e561) + select(0.2f, _e556, (_e556 < 0.2f)));
    let _e567 = select(_e563, 0f, (_e563 < 0f));
    let _e571 = select(_e567, 1f, (_e567 > 1f));
    let _e577 = sqrt(sqrt(select(0f, _e571, (_e571 > 0f))));
    let _e581 = textureSample(tex_0_21_, sampler_0_19_, vec2<f32>(in2_.x, in2_.y));
    let _e586 = uniform_struct_0_22_.f0_.y;
    let _e591 = ((_e586 * (_e581.x + -1f)) + 1f);
    let _e595 = uniform_struct_0_0_.f0_.x;
    let _e599 = uniform_struct_0_0_.f1_.x;
    let _e603 = uniform_struct_0_0_.f2_.x;
    let _e607 = uniform_struct_0_0_.f3_.x;
    let _e617 = uniform_struct_0_0_.f0_.y;
    let _e621 = uniform_struct_0_0_.f1_.y;
    let _e625 = uniform_struct_0_0_.f2_.y;
    let _e629 = uniform_struct_0_0_.f3_.y;
    let _e639 = uniform_struct_0_0_.f0_.w;
    let _e643 = uniform_struct_0_0_.f1_.w;
    let _e647 = uniform_struct_0_0_.f2_.w;
    let _e651 = uniform_struct_0_0_.f3_.w;
    let _e657 = (_e651 + (((in0_.x * _e639) + (in0_.y * _e643)) + (in0_.z * _e647)));
    let _e661 = select(0.5f, _e657, (_e657 > 0.5f));
    let _e702 = ((((min(u32(floor((((((_e629 + (((in0_.x * _e617) + (in0_.y * _e621)) + (in0_.z * _e625))) / _e661) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e607 + (((in0_.x * _e595) + (in0_.y * _e599)) + (in0_.z * _e603))) / _e661) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e661 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
    let _e705 = uniform_struct_0_12_.f2_;
    let _e708 = uniform_struct_0_3_.f2_;
    let _e711 = storage_0_15_[_e702];
    let _e717 = storage_0_15_[(_e702 | 1u)];
    let _e721 = (_e538 * _e538);
    let _e725 = max((1f - _e721), 0f);
    let _e727 = (sqrt(_e725) / _e397);
    let _e738 = ((_e397 + -1f) / (_e397 + 1f));
    let _e740 = (_e738 * _e738);
    let _e744 = (((bitcast<f32>(_e390) * 1000f) * (_e397 * 12.566371f)) * sqrt(max((1f - (_e727 * _e727)), 0f)));
    let _e755 = (_e740 * 2f);
    let _e761 = (1f - (_e740 * _e740));
    let _e773 = clamp(bitcast<f32>(_e384), 0f, 1f);
    let _e778 = ((_e773 * ((((_e755 * cos((_e744 / 650f))) / _e761) + 1f) + -1f)) + 1f);
    let _e783 = ((_e773 * ((((_e755 * cos((_e744 / 550f))) / _e761) + 1f) + -1f)) + 1f);
    let _e788 = ((_e773 * ((((_e755 * cos((_e744 / 450f))) / _e761) + 1f) + -1f)) + 1f);
    let _e793 = ((_e379 + -1f) / (_e379 + 1f));
    let _e796 = (_e456 * _e73);
    let _e797 = (_e457 * _e73);
    let _e798 = (_e458 * _e73);
    let _e801 = !((_e337 <= 0f));
    if _e801 {
        let _e807 = (1f - ((1f - (_e793 * _e793)) / (_e379 * _e379)));
        let _e809 = (1f - _e807);
        let _e810 = (_e798 * _e109);
        let _e823 = (_e797 * _e109);
        let _e836 = (_e796 * _e109);
        let _e849 = (_e337 * bitcast<f32>(_e354));
        coat_darken_u002e_sroa_u002e_0_u002e_0_ = ((_e849 * ((_e809 / max((1f - ((_e836 + (((((_e456 - _e277) * _e253) + _e277) - _e836) * _e459)) * _e807)), 0.000001f)) + -1f)) + 1f);
        coat_darken_u002e_sroa_u002e_5_u002e_0_ = ((_e849 * ((_e809 / max((1f - ((_e823 + (_e459 * ((((_e457 - _e283) * _e253) + _e283) - _e823))) * _e807)), 0.000001f)) + -1f)) + 1f);
        coat_darken_u002e_sroa_u002e_7_u002e_0_ = ((_e849 * ((_e809 / max((1f - ((_e810 + (_e459 * ((((_e458 - _e289) * _e253) + _e289) - _e810))) * _e807)), 0.000001f)) + -1f)) + 1f);
    } else {
        coat_darken_u002e_sroa_u002e_0_u002e_0_ = 1f;
        coat_darken_u002e_sroa_u002e_5_u002e_0_ = 1f;
        coat_darken_u002e_sroa_u002e_7_u002e_0_ = 1f;
    }
    let _e875 = coat_darken_u002e_sroa_u002e_0_u002e_0_;
    let _e877 = coat_darken_u002e_sroa_u002e_5_u002e_0_;
    let _e879 = coat_darken_u002e_sroa_u002e_7_u002e_0_;
    let _e880 = ((_e717 * _e705) + _e708);
    if (_e880 == 0u) {
        lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
        lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = 0f;
        lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = 0f;
    } else {
        let _e897 = ((_e163 + -1f) / (_e163 + 1f));
        let _e898 = (_e897 * _e897);
        let _e899 = (_e577 * _e577);
        let _e901 = (1f - bitcast<f32>(_e168));
        let _e906 = (2f / ((_e901 * _e901) + 1f));
        let _e908 = select(_e577, _e79, (_e577 < _e79));
        let _e912 = (_e39 - (_e538 * _e529));
        let _e913 = (_e40 - (_e538 * _e530));
        let _e914 = (_e41 - (_e538 * _e531));
        let _e917 = (1f - _e459);
        let _e922 = max((_e908 * _e908), 0.000001f);
        let _e923 = (_e922 * _e922);
        let _e938 = (_e793 * _e793);
        let _e941 = (_e343 * _e343);
        let _e943 = (1f - bitcast<f32>(_e348));
        let _e948 = (2f / ((_e943 * _e943) + 1f));
        let _e952 = (_e313 * _e313);
        let _e974 = (1f - _e538);
        k_u002e_sroa_u002e_0_u002e_0_ = 0u;
        lo_u002e_sroa_u002e_9_ = 0f;
        lo_u002e_sroa_u002e_6_ = 0f;
        lo_u002e_sroa_u002e_0_ = 0f;
        loop {
            let _e1002 = k_u002e_sroa_u002e_0_u002e_0_;
            let _e1004 = lo_u002e_sroa_u002e_9_;
            let _e1006 = lo_u002e_sroa_u002e_6_;
            let _e1008 = lo_u002e_sroa_u002e_0_;
            if (_e1002 < _e708) {
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1002;
            } else {
                let _e1014 = storage_0_14_[(((_e711 * _e705) - _e708) + _e1002)];
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1014;
            }
            let _e1017 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e1019 = (_e1017 * 36u);
            let _e1022 = storage_0_13_[_e1019];
            let _e1023 = bitcast<f32>(_e1022);
            let _e1025 = (_e1019 + 8u);
            let _e1028 = storage_0_13_[_e1025];
            let _e1031 = (_e1019 + 9u);
            let _e1034 = storage_0_13_[_e1031];
            let _e1037 = (_e1019 + 10u);
            let _e1040 = storage_0_13_[_e1037];
            let _e1046 = length(vec3<f32>((bitcast<f32>(_e1028) - in0_.x), (bitcast<f32>(_e1034) - in0_.y), (bitcast<f32>(_e1040) - in0_.z)));
            let _e1051 = select(1f, 0f, (_e1023 < 0.5f));
            let _e1053 = (_e1019 + 16u);
            let _e1056 = storage_0_13_[_e1053];
            let _e1057 = bitcast<f32>(_e1056);
            let _e1069 = storage_0_13_[(_e1019 + 12u)];
            let _e1075 = storage_0_13_[(_e1019 + 13u)];
            let _e1081 = storage_0_13_[(_e1019 + 14u)];
            let _e1087 = storage_0_13_[(_e1019 + 15u)];
            let _e1088 = bitcast<f32>(_e1087);
            let _e1091 = storage_0_13_[_e1025];
            let _e1095 = storage_0_13_[_e1031];
            let _e1099 = storage_0_13_[_e1037];
            let _e1101 = (in0_.x - bitcast<f32>(_e1091));
            let _e1102 = (in0_.y - bitcast<f32>(_e1095));
            let _e1103 = (in0_.z - bitcast<f32>(_e1099));
            let _e1107 = (1f / length(vec3<f32>(_e1101, _e1102, _e1103)));
            let _e1112 = (_e1019 + 4u);
            let _e1115 = storage_0_13_[_e1112];
            let _e1116 = bitcast<f32>(_e1115);
            let _e1118 = (_e1019 + 5u);
            let _e1121 = storage_0_13_[_e1118];
            let _e1122 = bitcast<f32>(_e1121);
            let _e1124 = (_e1019 + 6u);
            let _e1127 = storage_0_13_[_e1124];
            let _e1128 = bitcast<f32>(_e1127);
            let _e1132 = (1f / length(vec3<f32>(_e1116, _e1122, _e1128)));
            let _e1143 = storage_0_13_[(_e1019 + 18u)];
            let _e1149 = storage_0_13_[(_e1019 + 17u)];
            let _e1156 = select(1f, 0f, (_e1023 < 1.5f));
            let _e1158 = mix(1f, smoothstep(bitcast<f32>(_e1143), bitcast<f32>(_e1149), dot(vec3<f32>((_e1132 * _e1116), (_e1132 * _e1122), (_e1132 * _e1128)), vec3<f32>((_e1101 * _e1107), (_e1102 * _e1107), (_e1103 * _e1107)))), _e1156);
            let _e1159 = (_e1046 * _e1046);
            let _e1171 = (mix(1f, (1f - smoothstep((_e1057 * 0.99f), _e1057, _e1046)), _e1051) * mix(1f, (1f / select(_e1159, 0.000001f, (_e1159 < 0.000001f))), _e1051));
            let _e1175 = (_e1158 * ((bitcast<f32>(_e1069) * _e1088) * _e1171));
            let _e1176 = (_e1158 * ((bitcast<f32>(_e1075) * _e1088) * _e1171));
            let _e1177 = (_e1158 * ((bitcast<f32>(_e1081) * _e1088) * _e1171));
            let _e1180 = (_e1051 * (1f - _e1156));
            if (((1f - _e1051) * select(1f, 0f, (_e1057 < 0.5f))) > 0.5f) {
                let _e1195 = uniform_struct_0_3_.f6_.f1_.x;
                let _e1200 = uniform_struct_0_3_.f6_.f1_.y;
                let _e1205 = uniform_struct_0_3_.f6_.f1_.z;
                let _e1208 = dot(vec3<f32>((in0_.x - _e23), (in0_.y - _e27), (in0_.z - _e31)), vec3<f32>(_e1195, _e1200, _e1205));
                let _e1213 = uniform_struct_0_3_.f6_.f2_.x;
                let _e1218 = uniform_struct_0_3_.f6_.f2_.y;
                let _e1223 = uniform_struct_0_3_.f6_.f2_.z;
                let _e1228 = uniform_struct_0_3_.f6_.f2_.w;
                let _e1232 = uniform_struct_0_3_.f6_.f3_;
                let _e1236 = select(1f, 0f, (_e1208 < _e1218));
                let _e1240 = select(1f, 0f, (_e1208 < _e1223));
                let _e1244 = select(1f, 0f, (_e1208 < _e1228));
                let _e1247 = u32(((_e1236 + _e1240) + _e1244));
                let _e1250 = mix(mix(mix(_e1218, _e1223, _e1236), _e1228, _e1240), _e1232, _e1244);
                let _e1260 = uniform_struct_0_3_.f6_.f0_[_e1247].f0_.x;
                let _e1267 = uniform_struct_0_3_.f6_.f0_[_e1247].f1_.x;
                let _e1274 = uniform_struct_0_3_.f6_.f0_[_e1247].f2_.x;
                let _e1281 = uniform_struct_0_3_.f6_.f0_[_e1247].f3_.x;
                let _e1294 = uniform_struct_0_3_.f6_.f0_[_e1247].f0_.y;
                let _e1301 = uniform_struct_0_3_.f6_.f0_[_e1247].f1_.y;
                let _e1308 = uniform_struct_0_3_.f6_.f0_[_e1247].f2_.y;
                let _e1315 = uniform_struct_0_3_.f6_.f0_[_e1247].f3_.y;
                let _e1328 = uniform_struct_0_3_.f6_.f0_[_e1247].f0_.z;
                let _e1335 = uniform_struct_0_3_.f6_.f0_[_e1247].f1_.z;
                let _e1342 = uniform_struct_0_3_.f6_.f0_[_e1247].f2_.z;
                let _e1349 = uniform_struct_0_3_.f6_.f0_[_e1247].f3_.z;
                let _e1362 = uniform_struct_0_3_.f6_.f0_[_e1247].f0_.w;
                let _e1369 = uniform_struct_0_3_.f6_.f0_[_e1247].f1_.w;
                let _e1376 = uniform_struct_0_3_.f6_.f0_[_e1247].f2_.w;
                let _e1383 = uniform_struct_0_3_.f6_.f0_[_e1247].f3_.w;
                let _e1389 = (_e1383 + (((in0_.x * _e1362) + (in0_.y * _e1369)) + (in0_.z * _e1376)));
                let _e1406 = textureSampleCompareLevel(tex_0_11_, sampler_0_5_, vec2<f32>(((((_e1281 + (((in0_.x * _e1260) + (in0_.y * _e1267)) + (in0_.z * _e1274))) / _e1389) * 0.5f) + 0.5f), (0.5f - (((_e1315 + (((in0_.x * _e1294) + (in0_.y * _e1301)) + (in0_.z * _e1308))) / _e1389) * 0.5f))), _e1247, (((_e1349 + (((in0_.x * _e1328) + (in0_.y * _e1335)) + (in0_.z * _e1342))) / _e1389) + -0.001f));
                if (_e1247 < 3u) {
                    let _e1411 = ((_e1250 - mix(mix(mix(_e1213, _e1218, _e1236), _e1223, _e1240), _e1228, _e1244)) * 0.08f);
                    let _e1417 = ((_e1250 - _e1208) / select(_e1411, 0.000001f, (_e1411 < 0.000001f)));
                    let _e1421 = select(_e1417, 0f, (_e1417 < 0f));
                    let _e1427 = (_e1247 + 1u);
                    let _e1434 = uniform_struct_0_3_.f6_.f0_[_e1427].f0_.x;
                    let _e1441 = uniform_struct_0_3_.f6_.f0_[_e1427].f1_.x;
                    let _e1448 = uniform_struct_0_3_.f6_.f0_[_e1427].f2_.x;
                    let _e1455 = uniform_struct_0_3_.f6_.f0_[_e1427].f3_.x;
                    let _e1468 = uniform_struct_0_3_.f6_.f0_[_e1427].f0_.y;
                    let _e1475 = uniform_struct_0_3_.f6_.f0_[_e1427].f1_.y;
                    let _e1482 = uniform_struct_0_3_.f6_.f0_[_e1427].f2_.y;
                    let _e1489 = uniform_struct_0_3_.f6_.f0_[_e1427].f3_.y;
                    let _e1502 = uniform_struct_0_3_.f6_.f0_[_e1427].f0_.z;
                    let _e1509 = uniform_struct_0_3_.f6_.f0_[_e1427].f1_.z;
                    let _e1516 = uniform_struct_0_3_.f6_.f0_[_e1427].f2_.z;
                    let _e1523 = uniform_struct_0_3_.f6_.f0_[_e1427].f3_.z;
                    let _e1536 = uniform_struct_0_3_.f6_.f0_[_e1427].f0_.w;
                    let _e1543 = uniform_struct_0_3_.f6_.f0_[_e1427].f1_.w;
                    let _e1550 = uniform_struct_0_3_.f6_.f0_[_e1427].f2_.w;
                    let _e1557 = uniform_struct_0_3_.f6_.f0_[_e1427].f3_.w;
                    let _e1563 = (_e1557 + (((in0_.x * _e1536) + (in0_.y * _e1543)) + (in0_.z * _e1550)));
                    let _e1580 = textureSampleCompareLevel(tex_0_11_, sampler_0_5_, vec2<f32>(((((_e1455 + (((in0_.x * _e1434) + (in0_.y * _e1441)) + (in0_.z * _e1448))) / _e1563) * 0.5f) + 0.5f), (0.5f - (((_e1489 + (((in0_.x * _e1468) + (in0_.y * _e1475)) + (in0_.z * _e1482))) / _e1563) * 0.5f))), _e1427, (((_e1523 + (((in0_.x * _e1502) + (in0_.y * _e1509)) + (in0_.z * _e1516))) / _e1563) + -0.001f));
                    vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1580, _e1406, select(_e1421, 1f, (_e1421 > 1f)));
                } else {
                    vis_u002e_sroa_u002e_0_u002e_0_ = _e1406;
                }
                let _e1585 = vis_u002e_sroa_u002e_0_u002e_0_;
                radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1175 * _e1585);
                radiance_u002e_sroa_u002e_10_u002e_0_ = (_e1176 * _e1585);
                radiance_u002e_sroa_u002e_15_u002e_0_ = (_e1177 * _e1585);
            } else {
                radiance_u002e_sroa_u002e_0_u002e_0_ = _e1175;
                radiance_u002e_sroa_u002e_10_u002e_0_ = _e1176;
                radiance_u002e_sroa_u002e_15_u002e_0_ = _e1177;
            }
            let _e1596 = radiance_u002e_sroa_u002e_0_u002e_0_;
            let _e1598 = radiance_u002e_sroa_u002e_10_u002e_0_;
            let _e1600 = radiance_u002e_sroa_u002e_15_u002e_0_;
            let _e1602 = (_e1019 + 19u);
            let _e1605 = storage_0_13_[_e1602];
            if !((bitcast<f32>(_e1605) >= 0f)) {
                radiance_u002e_sroa_u002e_0_u002e_2_ = _e1596;
                radiance_u002e_sroa_u002e_10_u002e_2_ = _e1598;
                radiance_u002e_sroa_u002e_15_u002e_2_ = _e1600;
            } else {
                if !((_e1180 <= 0.5f)) {
                    radiance_u002e_sroa_u002e_0_u002e_1_ = _e1596;
                    radiance_u002e_sroa_u002e_10_u002e_1_ = _e1598;
                    radiance_u002e_sroa_u002e_15_u002e_1_ = _e1600;
                } else {
                    let _e1623 = storage_0_13_[(_e1019 + 20u)];
                    let _e1629 = storage_0_13_[(_e1019 + 24u)];
                    let _e1635 = storage_0_13_[(_e1019 + 28u)];
                    let _e1641 = storage_0_13_[(_e1019 + 32u)];
                    let _e1653 = storage_0_13_[(_e1019 + 21u)];
                    let _e1659 = storage_0_13_[(_e1019 + 25u)];
                    let _e1665 = storage_0_13_[(_e1019 + 29u)];
                    let _e1671 = storage_0_13_[(_e1019 + 33u)];
                    let _e1683 = storage_0_13_[(_e1019 + 22u)];
                    let _e1689 = storage_0_13_[(_e1019 + 26u)];
                    let _e1695 = storage_0_13_[(_e1019 + 30u)];
                    let _e1701 = storage_0_13_[(_e1019 + 34u)];
                    let _e1713 = storage_0_13_[(_e1019 + 23u)];
                    let _e1719 = storage_0_13_[(_e1019 + 27u)];
                    let _e1725 = storage_0_13_[(_e1019 + 31u)];
                    let _e1731 = storage_0_13_[(_e1019 + 35u)];
                    let _e1738 = ((((in0_.x * bitcast<f32>(_e1713)) + (in0_.y * bitcast<f32>(_e1719))) + (in0_.z * bitcast<f32>(_e1725))) + bitcast<f32>(_e1731));
                    let _e1743 = (((((((in0_.x * bitcast<f32>(_e1623)) + (in0_.y * bitcast<f32>(_e1629))) + (in0_.z * bitcast<f32>(_e1635))) + bitcast<f32>(_e1641)) / _e1738) * 0.5f) + 0.5f);
                    let _e1748 = (0.5f - ((((((in0_.x * bitcast<f32>(_e1653)) + (in0_.y * bitcast<f32>(_e1659))) + (in0_.z * bitcast<f32>(_e1665))) + bitcast<f32>(_e1671)) / _e1738) * 0.5f));
                    let _e1753 = storage_0_13_[(_e1019 | 3u)];
                    let _e1754 = bitcast<f32>(_e1753);
                    let _e1757 = storage_0_13_[_e1602];
                    if (_e1754 > 0f) {
                        let _e1766 = storage_0_13_[(_e1019 | 1u)];
                        let _e1772 = storage_0_13_[(_e1019 | 2u)];
                        let _e1776 = storage_0_13_[_e1602];
                        let _e1781 = (((bitcast<f32>(_e1776) - _e1754) * 0.25f) / _e1754);
                        let _e1783 = (1f - _e1781);
                        let _e1785 = select(_e1743, _e1781, (_e1743 < _e1781));
                        let _e1789 = select(_e1748, _e1781, (_e1748 < _e1781));
                        layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        v_u002e_sroa_u002e_0_u002e_0_ = ((select(_e1789, _e1783, (_e1789 > _e1783)) * _e1754) + bitcast<f32>(_e1772));
                        u_u002e_sroa_u002e_0_u002e_0_ = ((select(_e1785, _e1783, (_e1785 > _e1783)) * _e1754) + bitcast<f32>(_e1766));
                    } else {
                        layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e1757));
                        v_u002e_sroa_u002e_0_u002e_0_ = _e1748;
                        u_u002e_sroa_u002e_0_u002e_0_ = _e1743;
                    }
                    let _e1804 = layer_u002e_sroa_u002e_0_u002e_0_;
                    let _e1806 = v_u002e_sroa_u002e_0_u002e_0_;
                    let _e1808 = u_u002e_sroa_u002e_0_u002e_0_;
                    let _e1815 = textureSampleCompareLevel(tex_0_4_, sampler_0_5_, vec2<f32>(_e1808, _e1806), _e1804, ((((((in0_.x * bitcast<f32>(_e1683)) + (in0_.y * bitcast<f32>(_e1689))) + (in0_.z * bitcast<f32>(_e1695))) + bitcast<f32>(_e1701)) / _e1738) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1596 * _e1815);
                    radiance_u002e_sroa_u002e_10_u002e_1_ = (_e1598 * _e1815);
                    radiance_u002e_sroa_u002e_15_u002e_1_ = (_e1600 * _e1815);
                }
                let _e1823 = radiance_u002e_sroa_u002e_0_u002e_1_;
                let _e1825 = radiance_u002e_sroa_u002e_10_u002e_1_;
                let _e1827 = radiance_u002e_sroa_u002e_15_u002e_1_;
                if (_e1180 > 0.5f) {
                    let _e1832 = storage_0_13_[_e1025];
                    let _e1836 = storage_0_13_[_e1031];
                    let _e1840 = storage_0_13_[_e1037];
                    let _e1842 = (in0_.x - bitcast<f32>(_e1832));
                    let _e1843 = (in0_.y - bitcast<f32>(_e1836));
                    let _e1844 = (in0_.z - bitcast<f32>(_e1840));
                    let _e1845 = abs(_e1842);
                    let _e1846 = abs(_e1843);
                    let _e1848 = select(_e1845, _e1846, (_e1846 > _e1845));
                    let _e1849 = abs(_e1844);
                    let _e1854 = storage_0_13_[_e1053];
                    let _e1855 = bitcast<f32>(_e1854);
                    let _e1859 = select(_e1855, 1f, (_e1855 < 1f));
                    let _e1861 = (_e1859 + -0.1f);
                    let _e1869 = (((_e1859 / _e1861) - ((_e1859 * 0.1f) / (select(_e1848, _e1849, (_e1849 > _e1848)) * _e1861))) + -0.001f);
                    let _e1874 = storage_0_13_[(_e1019 | 3u)];
                    let _e1875 = bitcast<f32>(_e1874);
                    if (_e1875 > 0f) {
                        let _e1878 = abs(_e1842);
                        let _e1879 = abs(_e1843);
                        let _e1880 = abs(_e1844);
                        let _e1882 = select(_e1879, _e1880, (_e1880 > _e1879));
                        let _e1884 = select(_e1878, _e1882, (_e1882 > _e1878));
                        let _e1885 = -(_e1844);
                        let _e1886 = -(_e1843);
                        if ((_e1878 >= _e1879) & (_e1878 >= _e1880)) {
                            if (_e1842 < 0f) {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e1886;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1844;
                                face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            } else {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e1886;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1885;
                                face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        } else {
                            if !((_e1879 >= _e1880)) {
                                if (_e1844 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1886;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = -(_e1842);
                                    face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1886;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1842;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                }
                            } else {
                                if (_e1843 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1885;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1842;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1844;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1842;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                }
                            }
                        }
                        let _e1924 = tc_u002e_sroa_u002e_0_u002e_0_;
                        let _e1926 = sc_u002e_sroa_u002e_0_u002e_0_;
                        let _e1928 = face_u002e_sroa_u002e_0_u002e_0_;
                        let _e1933 = (((_e1926 / _e1884) * 0.5f) + 0.5f);
                        let _e1938 = (((_e1924 / _e1884) * 0.5f) + 0.5f);
                        let _e1943 = storage_0_13_[(_e1019 | 1u)];
                        let _e1949 = storage_0_13_[(_e1019 | 2u)];
                        let _e1953 = storage_0_13_[_e1602];
                        let _e1954 = bitcast<f32>(_e1953);
                        let _e1958 = (((_e1954 - _e1875) * 0.25f) / _e1875);
                        let _e1960 = (1f - _e1958);
                        let _e1962 = select(_e1933, _e1958, (_e1933 < _e1958));
                        let _e1966 = select(_e1938, _e1958, (_e1938 < _e1958));
                        let _e1979 = textureSampleCompareLevel(tex_0_4_, sampler_0_5_, vec2<f32>((((_e1928 * _e1954) + bitcast<f32>(_e1943)) + (select(_e1962, _e1960, (_e1962 > _e1960)) * _e1875)), ((select(_e1966, _e1960, (_e1966 > _e1960)) * _e1875) + bitcast<f32>(_e1949))), 0u, _e1869);
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e1979;
                    } else {
                        let _e1983 = storage_0_13_[_e1602];
                        let _e1989 = textureSampleCompareLevel(tex_0_6_, sampler_0_5_, vec3<f32>(_e1842, _e1843, _e1844), u32(bitcast<f32>(_e1983)), _e1869);
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e1989;
                    }
                    let _e1992 = _0_u002e_sroa_u002e_0_u002e_0_;
                    radiance_u002e_sroa_u002e_0_u002e_2_ = (_e1823 * _e1992);
                    radiance_u002e_sroa_u002e_10_u002e_2_ = (_e1825 * _e1992);
                    radiance_u002e_sroa_u002e_15_u002e_2_ = (_e1827 * _e1992);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1823;
                    radiance_u002e_sroa_u002e_10_u002e_2_ = _e1825;
                    radiance_u002e_sroa_u002e_15_u002e_2_ = _e1827;
                }
            }
            let _e2003 = radiance_u002e_sroa_u002e_0_u002e_2_;
            let _e2005 = radiance_u002e_sroa_u002e_10_u002e_2_;
            let _e2007 = radiance_u002e_sroa_u002e_15_u002e_2_;
            let _e2010 = storage_0_13_[_e1019];
            let _e2014 = storage_0_13_[_e1025];
            let _e2018 = storage_0_13_[_e1031];
            let _e2022 = storage_0_13_[_e1037];
            let _e2024 = (bitcast<f32>(_e2014) - in0_.x);
            let _e2025 = (bitcast<f32>(_e2018) - in0_.y);
            let _e2026 = (bitcast<f32>(_e2022) - in0_.z);
            let _e2028 = length(vec3<f32>(_e2024, _e2025, _e2026));
            let _e2034 = (1f / select(_e2028, 0.000001f, (_e2028 < 0.000001f)));
            let _e2042 = select(1f, 0f, (bitcast<f32>(_e2010) < 0.5f));
            let _e2045 = storage_0_13_[_e1112];
            let _e2046 = bitcast<f32>(_e2045);
            let _e2049 = storage_0_13_[_e1118];
            let _e2050 = bitcast<f32>(_e2049);
            let _e2053 = storage_0_13_[_e1124];
            let _e2054 = bitcast<f32>(_e2053);
            let _e2058 = (1f / length(vec3<f32>(_e2046, _e2050, _e2054)));
            let _e2062 = mix((_e2058 * _e2046), (_e2024 * _e2034), _e2042);
            let _e2063 = mix((_e2058 * _e2050), (_e2025 * _e2034), _e2042);
            let _e2064 = mix((_e2058 * _e2054), (_e2026 * _e2034), _e2042);
            let _e2068 = (1f / length(vec3<f32>(_e2062, _e2063, _e2064)));
            let _e2069 = (_e2062 * _e2068);
            let _e2070 = (_e2063 * _e2068);
            let _e2071 = (_e2064 * _e2068);
            let _e2076 = ((_e39 + _e2069) + 0f);
            let _e2078 = ((_e40 + _e2070) + 0f);
            let _e2080 = ((_e41 + _e2071) + 0.000001f);
            let _e2084 = (1f / length(vec3<f32>(_e2076, _e2078, _e2080)));
            let _e2085 = (_e2084 * _e2076);
            let _e2086 = (_e2084 * _e2078);
            let _e2087 = (_e2084 * _e2080);
            let _e2090 = dot(vec3<f32>(_e529, _e530, _e531), vec3<f32>(_e2069, _e2070, _e2071));
            let _e2094 = select(_e2090, 0.000001f, (_e2090 < 0.000001f));
            let _e2097 = dot(vec3<f32>(_e529, _e530, _e531), vec3<f32>(_e2085, _e2086, _e2087));
            let _e2100 = dot(vec3<f32>(_e39, _e40, _e41), vec3<f32>(_e2085, _e2086, _e2087));
            let _e2104 = select(_e2100, 0.000001f, (_e2100 < 0.000001f));
            if (_e2094 > 0.000001f) {
                let _e2110 = select(_e2097, 0.000001f, (_e2097 < 0.000001f));
                let _e2111 = mix(_e898, _e796, _e459);
                let _e2112 = mix(_e898, _e797, _e459);
                let _e2113 = mix(_e898, _e798, _e459);
                let _e2117 = pow(abs(0.85714287f), 5f);
                let _e2121 = select(_e2117, -(_e2117), (0.85714287f < 0f));
                let _e2123 = (1f - _e2111);
                let _e2125 = (_e2111 + (_e2123 * _e2121));
                let _e2127 = (1f - _e2112);
                let _e2129 = (_e2112 + (_e2127 * _e2121));
                let _e2131 = (1f - _e2113);
                let _e2133 = (_e2113 + (_e2131 * _e2121));
                let _e2138 = (1f - _e2104);
                let _e2149 = ((_e2104 * pow(abs(_e2138), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e2152 = pow(abs(_e2138), 5f);
                let _e2156 = select(_e2152, -(_e2152), (_e2138 < 0f));
                let _e2178 = mix(_e898, _e796, _e459);
                let _e2179 = mix(_e898, _e797, _e459);
                let _e2180 = mix(_e898, _e798, _e459);
                let _e2184 = pow(abs(0.85714287f), 5f);
                let _e2188 = select(_e2184, -(_e2184), (0.85714287f < 0f));
                let _e2190 = (1f - _e2178);
                let _e2192 = (_e2178 + (_e2190 * _e2188));
                let _e2194 = (1f - _e2179);
                let _e2196 = (_e2179 + (_e2194 * _e2188));
                let _e2198 = (1f - _e2180);
                let _e2200 = (_e2180 + (_e2198 * _e2188));
                let _e2214 = ((_e2104 * pow(abs(_e2138), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e2217 = pow(abs(_e2138), 5f);
                let _e2221 = select(_e2217, -(_e2217), (_e2138 < 0f));
                let _e2244 = (_e899 * sqrt(_e906));
                let _e2247 = (_e901 * (_e899 * sqrt(_e906)));
                let _e2250 = dot(vec3<f32>(_e2085, _e2086, _e2087), vec3<f32>(_e49, _e50, _e51));
                let _e2253 = dot(vec3<f32>(_e2085, _e2086, _e2087), vec3<f32>(_e65, _e66, _e67));
                let _e2255 = (_e2244 * _e2244);
                let _e2258 = (_e2247 * _e2247);
                let _e2261 = (_e2110 * _e2110);
                let _e2262 = (_e2261 + (((_e2250 * _e2250) / _e2255) + ((_e2253 * _e2253) / _e2258)));
                let _e2269 = (1f / (_e2262 * (((_e2244 * 3.1415927f) * _e2247) * _e2262)));
                let _e2272 = dot(vec3<f32>(_e39, _e40, _e41), vec3<f32>(_e49, _e50, _e51));
                let _e2275 = dot(vec3<f32>(_e39, _e40, _e41), vec3<f32>(_e65, _e66, _e67));
                let _e2278 = dot(vec3<f32>(_e2069, _e2070, _e2071), vec3<f32>(_e49, _e50, _e51));
                let _e2281 = dot(vec3<f32>(_e2069, _e2070, _e2071), vec3<f32>(_e65, _e66, _e67));
                let _e2287 = (_e2094 * _e2094);
                let _e2307 = (0.5f / max(((_e538 * sqrt(max((_e2287 + ((_e2255 * (_e2278 * _e2278)) + (_e2258 * (_e2281 * _e2281)))), 0.000001f))) + (_e2094 * sqrt(max((_e721 + ((_e2255 * (_e2272 * _e2272)) + (_e2258 * (_e2275 * _e2275)))), 0.000001f)))), 0.000001f));
                let _e2326 = (1f / length(vec3<f32>(_e912, _e913, _e914)));
                let _e2333 = (_e2069 - (_e529 * _e2094));
                let _e2334 = (_e2070 - (_e530 * _e2094));
                let _e2335 = (_e2071 - (_e531 * _e2094));
                let _e2339 = (1f / length(vec3<f32>(_e2333, _e2334, _e2335)));
                let _e2345 = dot(vec3<f32>((_e912 * _e2326), (_e913 * _e2326), (_e914 * _e2326)), vec3<f32>((_e2333 * _e2339), (_e2334 * _e2339), (_e2335 * _e2339)));
                let _e2350 = acos(max(_e538, 0f));
                let _e2353 = acos(max(_e2094, 0f));
                let _e2377 = (max((1f - dot(vec3<f32>((max(((_e2111 + (_e2123 * _e2156)) - ((_e2125 - (_e2125 * _e175)) * _e2149)), 0f) * _e109), (max(((_e2112 + (_e2127 * _e2156)) - ((_e2129 - (_e2129 * _e181)) * _e2149)), 0f) * _e109), (max(((_e2113 + (_e2131 * _e2156)) - ((_e2133 - (_e2133 * _e187)) * _e2149)), 0f) * _e109)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e923 * 0.5f) / (_e923 + 0.57f))) + (tan(min(_e2350, _e2353)) * ((((_e923 * 0.45f) / (_e923 + 0.09f)) * select(0f, _e2345, (_e2345 > 0f))) * sin(max(_e2350, _e2353))))) * 0.31830987f));
                if _e801 {
                    let _e2395 = pow(abs(_e2138), 5f);
                    let _e2403 = (_e941 * sqrt(_e948));
                    let _e2406 = (_e943 * (_e941 * sqrt(_e948)));
                    let _e2409 = dot(vec3<f32>(_e2085, _e2086, _e2087), vec3<f32>(_e49, _e50, _e51));
                    let _e2412 = dot(vec3<f32>(_e2085, _e2086, _e2087), vec3<f32>(_e65, _e66, _e67));
                    let _e2414 = (_e2403 * _e2403);
                    let _e2417 = (_e2406 * _e2406);
                    let _e2420 = (_e2261 + (((_e2409 * _e2409) / _e2414) + ((_e2412 * _e2412) / _e2417)));
                    let _e2430 = dot(vec3<f32>(_e39, _e40, _e41), vec3<f32>(_e49, _e50, _e51));
                    let _e2433 = dot(vec3<f32>(_e39, _e40, _e41), vec3<f32>(_e65, _e66, _e67));
                    let _e2436 = dot(vec3<f32>(_e2069, _e2070, _e2071), vec3<f32>(_e49, _e50, _e51));
                    let _e2439 = dot(vec3<f32>(_e2069, _e2070, _e2071), vec3<f32>(_e65, _e66, _e67));
                    let _e2466 = ((_e938 + ((1f - _e938) * select(_e2395, -(_e2395), (_e2138 < 0f)))) * ((1f / (_e2420 * (((_e2403 * 3.1415927f) * _e2406) * _e2420))) * (0.5f / max(((_e538 * sqrt(max((_e2287 + ((_e2414 * (_e2436 * _e2436)) + (_e2417 * (_e2439 * _e2439)))), 0.000001f))) + (_e2094 * sqrt(max((_e721 + ((_e2414 * (_e2430 * _e2430)) + (_e2417 * (_e2433 * _e2433)))), 0.000001f)))), 0.000001f))));
                    coat_u002e_sroa_u002e_0_u002e_0_ = ((_e2466 * _e361) * _e337);
                    coat_u002e_sroa_u002e_5_u002e_0_ = ((_e2466 * _e367) * _e337);
                    coat_u002e_sroa_u002e_8_u002e_0_ = ((_e2466 * _e373) * _e337);
                } else {
                    coat_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2483 = coat_u002e_sroa_u002e_0_u002e_0_;
                let _e2485 = coat_u002e_sroa_u002e_5_u002e_0_;
                let _e2487 = coat_u002e_sroa_u002e_8_u002e_0_;
                if !((_e307 <= 0f)) {
                    let _e2490 = (((_e952 + -1f) * _e2261) + 1f);
                    let _e2511 = ((_e2104 * ((1f / ((_e952 * (((1f / _e538) + (1f / _e2094)) + -2f)) + 1f)) * (_e952 / ((_e2490 * _e2490) * 3.1415927f)))) / max(((_e538 * 4f) * _e2094), 0.000001f));
                    fuzz_u002e_sroa_u002e_0_u002e_0_ = ((_e2511 * bitcast<f32>(_e318)) * _e307);
                    fuzz_u002e_sroa_u002e_5_u002e_0_ = ((_e2511 * bitcast<f32>(_e324)) * _e307);
                    fuzz_u002e_sroa_u002e_8_u002e_0_ = ((_e2511 * bitcast<f32>(_e330)) * _e307);
                } else {
                    fuzz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2528 = fuzz_u002e_sroa_u002e_0_u002e_0_;
                let _e2530 = fuzz_u002e_sroa_u002e_5_u002e_0_;
                let _e2532 = fuzz_u002e_sroa_u002e_8_u002e_0_;
                if !((_e193 <= 0f)) {
                    let _e2534 = (_e899 * sqrt(_e906));
                    if !((_e199 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(_e215, 0.000001f))) / _e199);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(_e221, 0.000001f))) / _e199);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(_e227, 0.000001f))) / _e199);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e2554 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e2556 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e2558 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e2561 = pow(abs(_e974), 5f);
                    let _e2570 = (_e2534 * _e2534);
                    let _e2575 = ((_e2261 * (_e2570 + -1f)) + 1f);
                    let _e2581 = (1f - _e2570);
                    let _e2600 = ((1f - (_e898 + ((1f - _e898) * select(_e2561, -(_e2561), (_e974 < 0f))))) * ((_e2570 / (_e2575 * (_e2575 * 3.1415927f))) * (0.5f / max(((_e538 * sqrt(max((_e2570 + (_e2287 * _e2581)), 0.000001f))) + (_e2094 * sqrt(max((_e2570 + (_e721 * _e2581)), 0.000001f)))), 0.000001f))));
                    transmission_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e199 * -(_e2554))) * _e2600) * _e215) * _e193);
                    transmission_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e199 * -(_e2556))) * _e2600) * _e221) * _e193);
                    transmission_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e199 * -(_e2558))) * _e2600) * _e227) * _e193);
                } else {
                    transmission_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    transmission_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    transmission_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2629 = transmission_u002e_sroa_u002e_0_u002e_0_;
                let _e2631 = transmission_u002e_sroa_u002e_5_u002e_0_;
                let _e2633 = transmission_u002e_sroa_u002e_8_u002e_0_;
                if !((_e253 <= 0f)) {
                    let _e2638 = length(vec3<f32>((_e912 - _e2333), (_e913 - _e2334), (_e914 - _e2335)));
                    let _e2640 = sqrt(3f);
                    let _e2663 = -(_e2638);
                    let _e2671 = (max(((clamp(((_e538 * _e2094) + (((_e725 + max((1f - _e2287), 0f)) - (_e2638 * _e2638)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e270)) + 1f), 0f) * 0.31830987f);
                    subsurface_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e259 * bitcast<f32>(_e264)), 0.000001f)) * _e2640) * _e2663)) * _e2671) * _e277) * _e253);
                    subsurface_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e259 * bitcast<f32>(_e294)), 0.000001f)) * _e2640) * _e2663)) * _e2671) * _e283) * _e253);
                    subsurface_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e259 * bitcast<f32>(_e300)), 0.000001f)) * _e2640) * _e2663)) * _e2671) * _e289) * _e253);
                } else {
                    subsurface_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    subsurface_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    subsurface_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2691 = subsurface_u002e_sroa_u002e_0_u002e_0_;
                let _e2693 = subsurface_u002e_sroa_u002e_5_u002e_0_;
                let _e2695 = subsurface_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e1008 + (_e2003 * (_e2094 * ((((_e875 * ((_e778 * ((((max(((_e2178 + (_e2190 * _e2221)) - ((_e2192 - (_e2192 * _e175)) * _e2214)), 0f) * _e109) * _e2269) * _e2307) * _e73)) + (_e778 * (((_e456 * _e917) * _e2377) * _e73)))) + _e2483) + (_e2528 + _e2629)) + _e2691))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e1006 + (_e2005 * (_e2094 * ((((_e877 * ((_e783 * ((((max(((_e2179 + (_e2194 * _e2221)) - ((_e2196 - (_e2196 * _e181)) * _e2214)), 0f) * _e109) * _e2269) * _e2307) * _e73)) + (_e783 * (((_e457 * _e917) * _e2377) * _e73)))) + _e2485) + (_e2530 + _e2631)) + _e2693))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e1004 + (_e2007 * (_e2094 * ((((_e879 * ((_e788 * ((((max(((_e2180 + (_e2198 * _e2221)) - ((_e2200 - (_e2200 * _e187)) * _e2214)), 0f) * _e109) * _e2269) * _e2307) * _e73)) + (_e788 * (((_e458 * _e917) * _e2377) * _e73)))) + _e2487) + (_e2532 + _e2633)) + _e2695))));
            } else {
                lo_u002e_sroa_u002e_0_u002e_1_ = _e1008;
                lo_u002e_sroa_u002e_6_u002e_1_ = _e1006;
                lo_u002e_sroa_u002e_9_u002e_1_ = _e1004;
            }
            let _e2724 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e2724;
            let _e2727 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e2727;
            let _e2730 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e2730;
            let _e2733 = (_e1002 + 1u);
            if (_e2733 == _e880) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2724;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e2727;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e2730;
                break;
            } else {
                k_u002e_sroa_u002e_0_u002e_0_ = _e2733;
                lo_u002e_sroa_u002e_9_ = _e2730;
                lo_u002e_sroa_u002e_6_ = _e2727;
                lo_u002e_sroa_u002e_0_ = _e2724;
                continue;
            }
        }
    }
    let _e2749 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e2751 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e2753 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e2763 = uniform_struct_0_3_.f0_.x;
    let _e2767 = uniform_struct_0_3_.f0_.y;
    let _e2771 = uniform_struct_0_3_.f0_.z;
    if !((_e403 <= 0f)) {
        let _e2781 = ((_e452.x * bitcast<f32>(_e408)) * _e403);
        let _e2782 = ((_e452.y * bitcast<f32>(_e414)) * _e403);
        let _e2783 = ((_e452.z * bitcast<f32>(_e420)) * _e403);
        let _e2785 = (1f - _e538);
        let _e2788 = pow(abs(_e2785), 5f);
        let _e2798 = ((1f - _e337) + ((1f - select(_e2788, -(_e2788), (_e2785 < 0f))) * _e337));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e2781 + ((((_e2781 * _e361) * _e2798) - _e2781) * _e337));
        emission_u002e_sroa_u002e_7_u002e_1_ = (_e2782 + ((((_e2782 * _e367) * _e2798) - _e2782) * _e337));
        emission_u002e_sroa_u002e_10_u002e_1_ = (_e2783 + ((((_e2783 * _e373) * _e2798) - _e2783) * _e337));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_7_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_10_u002e_1_ = 0f;
    }
    let _e2824 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e2826 = emission_u002e_sroa_u002e_7_u002e_1_;
    let _e2828 = emission_u002e_sroa_u002e_10_u002e_1_;
    let _e2833 = ((_e163 + -1f) / (_e163 + 1f));
    let _e2834 = (_e2833 * _e2833);
    let _e2842 = (dot(vec3<f32>(_e529, _e530, _e531), vec3<f32>(_e39, _e40, _e41)) * 2f);
    let _e2851 = uniform_struct_0_3_.f4_;
    let _e2856 = textureSampleLevel(tex_0_7_, sampler_0_10_, vec3<f32>(((_e529 * _e2842) - _e39), ((_e530 * _e2842) - _e40), ((_e531 * _e2842) - _e41)), (_e577 * _e2851));
    let _e2862 = textureSample(tex_0_8_, sampler_0_10_, vec3<f32>(_e529, _e530, _e531));
    let _e2868 = textureSample(tex_0_9_, sampler_0_10_, vec2<f32>(_e538, _e577));
    let _e2872 = (1f - _e459);
    let _e2878 = uniform_struct_0_3_.f3_;
    let _e2891 = max((1f - _e2868.y), 0f);
    let _e2918 = !((bitcast<f32>(_e436) >= 0.5f));
    let _e2919 = select(_e2824, (((_e2749 + (_e591 * (mix(_e456, (_e456 * _e109), _e459) * _e2763))) + _e2824) + (_e591 * (_e2878 * ((_e2856.x * ((mix(_e2834, _e796, _e459) * _e2868.x) + _e2868.y)) + (((_e456 * _e2872) * _e2862.x) * _e2891))))), _e2918);
    let _e2920 = select(_e2826, (((_e2751 + (_e591 * (mix(_e457, (_e457 * _e109), _e459) * _e2767))) + _e2826) + (_e591 * (_e2878 * ((_e2856.y * ((mix(_e2834, _e797, _e459) * _e2868.x) + _e2868.y)) + (((_e457 * _e2872) * _e2862.y) * _e2891))))), _e2918);
    let _e2921 = select(_e2828, (((_e2753 + (_e591 * (mix(_e458, (_e458 * _e109), _e459) * _e2771))) + _e2828) + (_e591 * (_e2878 * ((_e2856.z * ((mix(_e2834, _e798, _e459) * _e2868.x) + _e2868.y)) + (((_e458 * _e2872) * _e2862.z) * _e2891))))), _e2918);
    if ((_e2919 <= _e2919) && (0f <= 0f)) {
        if (abs(_e2919) < 100000000000000000000f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e2919;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e2935 = _2_u002e_sroa_u002e_0_u002e_0_;
    if ((_e2920 <= _e2920) && (0f <= 0f)) {
        if (abs(_e2920) < 100000000000000000000f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e2920;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e2949 = _3_u002e_sroa_u002e_0_u002e_0_;
    if ((_e2921 <= _e2921) && (0f <= 0f)) {
        if (abs(_e2921) < 100000000000000000000f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e2921;
            let _e2959 = _4_u002e_sroa_u002e_0_u002e_0_;
            fragment_out = vec4<f32>(_e2935, _e2949, _e2959, bitcast<f32>(_e426));
            let _e2964 = fragment_out;
            return _e2964;
        }
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e2970 = _4_u002e_sroa_u002e_0_u002e_0_;
    fragment_out = vec4<f32>(_e2935, _e2949, _e2970, bitcast<f32>(_e426));
    let _e2975 = fragment_out;
    return _e2975;
}
