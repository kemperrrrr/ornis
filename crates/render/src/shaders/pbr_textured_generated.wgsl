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
@group(0) @binding(16) 
var tex_0_16_: texture_2d<f32>;
@group(0) @binding(19) 
var sampler_0_19_: sampler;
@group(0) @binding(17) 
var tex_0_17_: texture_2d<f32>;
@group(0) @binding(18) 
var tex_0_18_: texture_2d<f32>;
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
fn fs_main_textured(@builtin(position) position: vec4<f32>, @location(0) in0_: vec3<f32>, @location(1) in1_: vec3<f32>, @location(2) in2_: vec2<f32>, @location(3) in3_: vec3<f32>, @location(4) @interpolate(flat) in4_: u32) -> @location(0) vec4<f32> {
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

    let _e15 = (1f / length(vec3<f32>(in1_.x, in1_.y, in1_.z)));
    let _e16 = (in1_.x * _e15);
    let _e17 = (in1_.y * _e15);
    let _e18 = (in1_.z * _e15);
    let _e22 = uniform_struct_0_0_.f8_.x;
    let _e26 = uniform_struct_0_0_.f8_.y;
    let _e30 = uniform_struct_0_0_.f8_.z;
    let _e31 = (_e22 - in0_.x);
    let _e32 = (_e26 - in0_.y);
    let _e33 = (_e30 - in0_.z);
    let _e37 = (1f / length(vec3<f32>(_e31, _e32, _e33)));
    let _e38 = (_e31 * _e37);
    let _e39 = (_e32 * _e37);
    let _e40 = (_e33 * _e37);
    let _e43 = dot(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e38, _e39, _e40));
    let _e47 = select(_e43, 0.000001f, (_e43 < 0.000001f));
    let _e54 = (1f / length(vec3<f32>(in3_.x, in3_.y, in3_.z)));
    let _e55 = (in3_.x * _e54);
    let _e56 = (in3_.y * _e54);
    let _e57 = (in3_.z * _e54);
    let _e71 = (in4_ * 80u);
    let _e74 = storage_0_2_[_e71];
    let _e75 = bitcast<f32>(_e74);
    let _e80 = storage_0_2_[(_e71 | 1u)];
    let _e81 = bitcast<f32>(_e80);
    let _e86 = storage_0_2_[(_e71 | 2u)];
    let _e92 = storage_0_2_[(_e71 | 4u)];
    let _e98 = storage_0_2_[(_e71 | 5u)];
    let _e104 = storage_0_2_[(_e71 | 6u)];
    let _e110 = storage_0_2_[(_e71 | 8u)];
    let _e111 = bitcast<f32>(_e110);
    let _e113 = (_e71 | 9u);
    let _e116 = storage_0_2_[_e113];
    let _e117 = bitcast<f32>(_e116);
    let _e118 = dpdx(_e16);
    let _e119 = dpdx(_e17);
    let _e120 = dpdx(_e18);
    let _e121 = dpdy(_e16);
    let _e122 = dpdy(_e17);
    let _e123 = dpdy(_e18);
    let _e134 = (((dot(vec3<f32>(_e118, _e119, _e120), vec3<f32>(_e118, _e119, _e120)) + dot(vec3<f32>(_e121, _e122, _e123), vec3<f32>(_e121, _e122, _e123))) * 0.15f) * 2f);
    let _e139 = (_e117 * _e117);
    let _e141 = ((_e139 * _e139) + select(0.2f, _e134, (_e134 < 0.2f)));
    let _e145 = select(_e141, 0f, (_e141 < 0f));
    let _e149 = select(_e145, 1f, (_e145 > 1f));
    let _e158 = storage_0_2_[_e113];
    let _e164 = storage_0_2_[(_e71 | 10u)];
    let _e165 = bitcast<f32>(_e164);
    let _e170 = storage_0_2_[(_e71 | 11u)];
    let _e176 = storage_0_2_[(_e71 | 12u)];
    let _e177 = bitcast<f32>(_e176);
    let _e182 = storage_0_2_[(_e71 | 13u)];
    let _e183 = bitcast<f32>(_e182);
    let _e188 = storage_0_2_[(_e71 | 14u)];
    let _e189 = bitcast<f32>(_e188);
    let _e194 = storage_0_2_[(_e71 + 16u)];
    let _e195 = bitcast<f32>(_e194);
    let _e200 = storage_0_2_[(_e71 + 17u)];
    let _e201 = bitcast<f32>(_e200);
    let _e216 = storage_0_2_[(_e71 + 20u)];
    let _e217 = bitcast<f32>(_e216);
    let _e222 = storage_0_2_[(_e71 + 21u)];
    let _e223 = bitcast<f32>(_e222);
    let _e228 = storage_0_2_[(_e71 + 22u)];
    let _e229 = bitcast<f32>(_e228);
    let _e254 = storage_0_2_[(_e71 + 28u)];
    let _e255 = bitcast<f32>(_e254);
    let _e260 = storage_0_2_[(_e71 + 29u)];
    let _e261 = bitcast<f32>(_e260);
    let _e266 = storage_0_2_[(_e71 + 30u)];
    let _e272 = storage_0_2_[(_e71 + 31u)];
    let _e278 = storage_0_2_[(_e71 + 32u)];
    let _e279 = bitcast<f32>(_e278);
    let _e284 = storage_0_2_[(_e71 + 33u)];
    let _e285 = bitcast<f32>(_e284);
    let _e290 = storage_0_2_[(_e71 + 34u)];
    let _e291 = bitcast<f32>(_e290);
    let _e296 = storage_0_2_[(_e71 + 36u)];
    let _e302 = storage_0_2_[(_e71 + 37u)];
    let _e308 = storage_0_2_[(_e71 + 40u)];
    let _e309 = bitcast<f32>(_e308);
    let _e314 = storage_0_2_[(_e71 + 41u)];
    let _e315 = bitcast<f32>(_e314);
    let _e320 = storage_0_2_[(_e71 + 44u)];
    let _e326 = storage_0_2_[(_e71 + 45u)];
    let _e332 = storage_0_2_[(_e71 + 46u)];
    let _e338 = storage_0_2_[(_e71 + 48u)];
    let _e339 = bitcast<f32>(_e338);
    let _e344 = storage_0_2_[(_e71 + 49u)];
    let _e345 = bitcast<f32>(_e344);
    let _e350 = storage_0_2_[(_e71 + 50u)];
    let _e356 = storage_0_2_[(_e71 + 51u)];
    let _e361 = storage_0_2_[(_e71 + 52u)];
    let _e362 = bitcast<f32>(_e361);
    let _e367 = storage_0_2_[(_e71 + 53u)];
    let _e368 = bitcast<f32>(_e367);
    let _e373 = storage_0_2_[(_e71 + 54u)];
    let _e374 = bitcast<f32>(_e373);
    let _e379 = storage_0_2_[(_e71 + 56u)];
    let _e380 = bitcast<f32>(_e379);
    let _e385 = storage_0_2_[(_e71 + 60u)];
    let _e391 = storage_0_2_[(_e71 + 61u)];
    let _e397 = storage_0_2_[(_e71 + 62u)];
    let _e398 = bitcast<f32>(_e397);
    let _e403 = storage_0_2_[(_e71 + 64u)];
    let _e404 = bitcast<f32>(_e403);
    let _e409 = storage_0_2_[(_e71 + 68u)];
    let _e415 = storage_0_2_[(_e71 + 69u)];
    let _e421 = storage_0_2_[(_e71 + 70u)];
    let _e427 = storage_0_2_[(_e71 + 72u)];
    let _e437 = storage_0_2_[(_e71 + 74u)];
    let _e441 = vec2<f32>(in2_.x, in2_.y);
    let _e444 = textureSample(tex_0_16_, sampler_0_19_, _e441);
    let _e449 = textureSample(tex_0_17_, sampler_0_19_, _e441);
    let _e453 = textureSample(tex_0_18_, sampler_0_19_, _e441);
    let _e457 = (_e444.x * bitcast<f32>(_e92));
    let _e458 = (_e444.y * bitcast<f32>(_e98));
    let _e459 = (_e444.z * bitcast<f32>(_e104));
    let _e460 = (_e449.z * bitcast<f32>(_e86));
    let _e461 = (_e449.y * bitcast<f32>(_e158));
    let _e462 = dpdx(_e16);
    let _e463 = dpdx(_e17);
    let _e464 = dpdx(_e18);
    let _e465 = dpdy(_e16);
    let _e466 = dpdy(_e17);
    let _e467 = dpdy(_e18);
    let _e478 = (((dot(vec3<f32>(_e462, _e463, _e464), vec3<f32>(_e462, _e463, _e464)) + dot(vec3<f32>(_e465, _e466, _e467), vec3<f32>(_e465, _e466, _e467))) * 0.15f) * 2f);
    let _e483 = (_e461 * _e461);
    let _e485 = ((_e483 * _e483) + select(0.2f, _e478, (_e478 < 0.2f)));
    let _e489 = select(_e485, 0f, (_e485 < 0f));
    let _e493 = select(_e489, 1f, (_e489 > 1f));
    let _e499 = sqrt(sqrt(select(0f, _e493, (_e493 > 0f))));
    let _e506 = uniform_struct_0_0_.f0_.x;
    let _e510 = uniform_struct_0_0_.f1_.x;
    let _e514 = uniform_struct_0_0_.f2_.x;
    let _e518 = uniform_struct_0_0_.f3_.x;
    let _e528 = uniform_struct_0_0_.f0_.y;
    let _e532 = uniform_struct_0_0_.f1_.y;
    let _e536 = uniform_struct_0_0_.f2_.y;
    let _e540 = uniform_struct_0_0_.f3_.y;
    let _e550 = uniform_struct_0_0_.f0_.w;
    let _e554 = uniform_struct_0_0_.f1_.w;
    let _e558 = uniform_struct_0_0_.f2_.w;
    let _e562 = uniform_struct_0_0_.f3_.w;
    let _e568 = (_e562 + (((in0_.x * _e550) + (in0_.y * _e554)) + (in0_.z * _e558)));
    let _e572 = select(0.5f, _e568, (_e568 > 0.5f));
    let _e613 = ((((min(u32(floor((((((_e540 + (((in0_.x * _e528) + (in0_.y * _e532)) + (in0_.z * _e536))) / _e572) * 0.5f) + 0.5f) * 9f))), 8u) << 4u) | min(u32(floor((((((_e518 + (((in0_.x * _e506) + (in0_.y * _e510)) + (in0_.z * _e514))) / _e572) * 0.5f) + 0.5f) * 16f))), 15u)) + (min(u32(ceil(((log((_e572 * 2f)) * 3.4407384f) + -0.0001f))), 23u) * 144u)) << 1u);
    let _e616 = uniform_struct_0_12_.f2_;
    let _e619 = uniform_struct_0_3_.f2_;
    let _e622 = storage_0_15_[_e613];
    let _e628 = storage_0_15_[(_e613 | 1u)];
    let _e632 = (_e47 * _e47);
    let _e636 = max((1f - _e632), 0f);
    let _e638 = (sqrt(_e636) / _e398);
    let _e649 = ((_e398 + -1f) / (_e398 + 1f));
    let _e651 = (_e649 * _e649);
    let _e655 = (((bitcast<f32>(_e391) * 1000f) * (_e398 * 12.566371f)) * sqrt(max((1f - (_e638 * _e638)), 0f)));
    let _e666 = (_e651 * 2f);
    let _e672 = (1f - (_e651 * _e651));
    let _e684 = clamp(bitcast<f32>(_e385), 0f, 1f);
    let _e689 = ((_e684 * ((((_e666 * cos((_e655 / 650f))) / _e672) + 1f) + -1f)) + 1f);
    let _e694 = ((_e684 * ((((_e666 * cos((_e655 / 550f))) / _e672) + 1f) + -1f)) + 1f);
    let _e699 = ((_e684 * ((((_e666 * cos((_e655 / 450f))) / _e672) + 1f) + -1f)) + 1f);
    let _e704 = ((_e380 + -1f) / (_e380 + 1f));
    let _e707 = (_e457 * _e75);
    let _e708 = (_e458 * _e75);
    let _e709 = (_e459 * _e75);
    let _e712 = !((_e339 <= 0f));
    if _e712 {
        let _e718 = (1f - ((1f - (_e704 * _e704)) / (_e380 * _e380)));
        let _e720 = (1f - _e718);
        let _e721 = (_e709 * _e111);
        let _e734 = (_e708 * _e111);
        let _e747 = (_e707 * _e111);
        let _e761 = (_e339 * bitcast<f32>(_e356));
        coat_darken_u002e_sroa_u002e_0_u002e_0_ = ((_e761 * ((_e720 / max((1f - ((_e747 + (((((_e457 - _e279) * _e255) + _e279) - _e747) * _e460)) * _e718)), 0.000001f)) + -1f)) + 1f);
        coat_darken_u002e_sroa_u002e_5_u002e_0_ = ((_e761 * ((_e720 / max((1f - ((_e734 + (_e460 * ((((_e458 - _e285) * _e255) + _e285) - _e734))) * _e718)), 0.000001f)) + -1f)) + 1f);
        coat_darken_u002e_sroa_u002e_7_u002e_0_ = ((_e761 * ((_e720 / max((1f - ((_e721 + (_e460 * ((((_e459 - _e291) * _e255) + _e291) - _e721))) * _e718)), 0.000001f)) + -1f)) + 1f);
    } else {
        coat_darken_u002e_sroa_u002e_0_u002e_0_ = 1f;
        coat_darken_u002e_sroa_u002e_5_u002e_0_ = 1f;
        coat_darken_u002e_sroa_u002e_7_u002e_0_ = 1f;
    }
    let _e787 = coat_darken_u002e_sroa_u002e_0_u002e_0_;
    let _e789 = coat_darken_u002e_sroa_u002e_5_u002e_0_;
    let _e791 = coat_darken_u002e_sroa_u002e_7_u002e_0_;
    let _e792 = ((_e628 * _e616) + _e619);
    if (_e792 == 0u) {
        lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
        lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = 0f;
        lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = 0f;
    } else {
        let _e809 = ((_e165 + -1f) / (_e165 + 1f));
        let _e810 = (_e809 * _e809);
        let _e811 = (_e499 * _e499);
        let _e813 = (1f - bitcast<f32>(_e170));
        let _e818 = (2f / ((_e813 * _e813) + 1f));
        let _e820 = select(_e499, _e81, (_e499 < _e81));
        let _e824 = (_e38 - (_e16 * _e47));
        let _e825 = (_e39 - (_e17 * _e47));
        let _e826 = (_e40 - (_e18 * _e47));
        let _e829 = (1f - _e460);
        let _e834 = max((_e820 * _e820), 0.000001f);
        let _e835 = (_e834 * _e834);
        let _e850 = (_e704 * _e704);
        let _e853 = (_e345 * _e345);
        let _e855 = (1f - bitcast<f32>(_e350));
        let _e860 = (2f / ((_e855 * _e855) + 1f));
        let _e864 = (_e315 * _e315);
        let _e886 = (1f - _e47);
        k_u002e_sroa_u002e_0_u002e_0_ = 0u;
        lo_u002e_sroa_u002e_9_ = 0f;
        lo_u002e_sroa_u002e_6_ = 0f;
        lo_u002e_sroa_u002e_0_ = 0f;
        loop {
            let _e914 = k_u002e_sroa_u002e_0_u002e_0_;
            let _e916 = lo_u002e_sroa_u002e_9_;
            let _e918 = lo_u002e_sroa_u002e_6_;
            let _e920 = lo_u002e_sroa_u002e_0_;
            if (_e914 < _e619) {
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e914;
            } else {
                let _e926 = storage_0_14_[(((_e622 * _e616) - _e619) + _e914)];
                _0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e926;
            }
            let _e929 = _0_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e931 = (_e929 * 36u);
            let _e934 = storage_0_13_[_e931];
            let _e935 = bitcast<f32>(_e934);
            let _e937 = (_e931 + 8u);
            let _e940 = storage_0_13_[_e937];
            let _e943 = (_e931 + 9u);
            let _e946 = storage_0_13_[_e943];
            let _e949 = (_e931 + 10u);
            let _e952 = storage_0_13_[_e949];
            let _e958 = length(vec3<f32>((bitcast<f32>(_e940) - in0_.x), (bitcast<f32>(_e946) - in0_.y), (bitcast<f32>(_e952) - in0_.z)));
            let _e963 = select(1f, 0f, (_e935 < 0.5f));
            let _e965 = (_e931 + 16u);
            let _e968 = storage_0_13_[_e965];
            let _e969 = bitcast<f32>(_e968);
            let _e981 = storage_0_13_[(_e931 + 12u)];
            let _e987 = storage_0_13_[(_e931 + 13u)];
            let _e993 = storage_0_13_[(_e931 + 14u)];
            let _e999 = storage_0_13_[(_e931 + 15u)];
            let _e1000 = bitcast<f32>(_e999);
            let _e1003 = storage_0_13_[_e937];
            let _e1007 = storage_0_13_[_e943];
            let _e1011 = storage_0_13_[_e949];
            let _e1013 = (in0_.x - bitcast<f32>(_e1003));
            let _e1014 = (in0_.y - bitcast<f32>(_e1007));
            let _e1015 = (in0_.z - bitcast<f32>(_e1011));
            let _e1019 = (1f / length(vec3<f32>(_e1013, _e1014, _e1015)));
            let _e1024 = (_e931 + 4u);
            let _e1027 = storage_0_13_[_e1024];
            let _e1028 = bitcast<f32>(_e1027);
            let _e1030 = (_e931 + 5u);
            let _e1033 = storage_0_13_[_e1030];
            let _e1034 = bitcast<f32>(_e1033);
            let _e1036 = (_e931 + 6u);
            let _e1039 = storage_0_13_[_e1036];
            let _e1040 = bitcast<f32>(_e1039);
            let _e1044 = (1f / length(vec3<f32>(_e1028, _e1034, _e1040)));
            let _e1055 = storage_0_13_[(_e931 + 18u)];
            let _e1061 = storage_0_13_[(_e931 + 17u)];
            let _e1068 = select(1f, 0f, (_e935 < 1.5f));
            let _e1070 = mix(1f, smoothstep(bitcast<f32>(_e1055), bitcast<f32>(_e1061), dot(vec3<f32>((_e1044 * _e1028), (_e1044 * _e1034), (_e1044 * _e1040)), vec3<f32>((_e1013 * _e1019), (_e1014 * _e1019), (_e1015 * _e1019)))), _e1068);
            let _e1071 = (_e958 * _e958);
            let _e1083 = (mix(1f, (1f - smoothstep((_e969 * 0.99f), _e969, _e958)), _e963) * mix(1f, (1f / select(_e1071, 0.000001f, (_e1071 < 0.000001f))), _e963));
            let _e1087 = (_e1070 * ((bitcast<f32>(_e981) * _e1000) * _e1083));
            let _e1088 = (_e1070 * ((bitcast<f32>(_e987) * _e1000) * _e1083));
            let _e1089 = (_e1070 * ((bitcast<f32>(_e993) * _e1000) * _e1083));
            let _e1092 = (_e963 * (1f - _e1068));
            if (((1f - _e963) * select(1f, 0f, (_e969 < 0.5f))) > 0.5f) {
                let _e1107 = uniform_struct_0_3_.f6_.f1_.x;
                let _e1112 = uniform_struct_0_3_.f6_.f1_.y;
                let _e1117 = uniform_struct_0_3_.f6_.f1_.z;
                let _e1120 = dot(vec3<f32>((in0_.x - _e22), (in0_.y - _e26), (in0_.z - _e30)), vec3<f32>(_e1107, _e1112, _e1117));
                let _e1125 = uniform_struct_0_3_.f6_.f2_.x;
                let _e1130 = uniform_struct_0_3_.f6_.f2_.y;
                let _e1135 = uniform_struct_0_3_.f6_.f2_.z;
                let _e1140 = uniform_struct_0_3_.f6_.f2_.w;
                let _e1144 = uniform_struct_0_3_.f6_.f3_;
                let _e1148 = select(1f, 0f, (_e1120 < _e1130));
                let _e1152 = select(1f, 0f, (_e1120 < _e1135));
                let _e1156 = select(1f, 0f, (_e1120 < _e1140));
                let _e1159 = u32(((_e1148 + _e1152) + _e1156));
                let _e1162 = mix(mix(mix(_e1130, _e1135, _e1148), _e1140, _e1152), _e1144, _e1156);
                let _e1172 = uniform_struct_0_3_.f6_.f0_[_e1159].f0_.x;
                let _e1179 = uniform_struct_0_3_.f6_.f0_[_e1159].f1_.x;
                let _e1186 = uniform_struct_0_3_.f6_.f0_[_e1159].f2_.x;
                let _e1193 = uniform_struct_0_3_.f6_.f0_[_e1159].f3_.x;
                let _e1206 = uniform_struct_0_3_.f6_.f0_[_e1159].f0_.y;
                let _e1213 = uniform_struct_0_3_.f6_.f0_[_e1159].f1_.y;
                let _e1220 = uniform_struct_0_3_.f6_.f0_[_e1159].f2_.y;
                let _e1227 = uniform_struct_0_3_.f6_.f0_[_e1159].f3_.y;
                let _e1240 = uniform_struct_0_3_.f6_.f0_[_e1159].f0_.z;
                let _e1247 = uniform_struct_0_3_.f6_.f0_[_e1159].f1_.z;
                let _e1254 = uniform_struct_0_3_.f6_.f0_[_e1159].f2_.z;
                let _e1261 = uniform_struct_0_3_.f6_.f0_[_e1159].f3_.z;
                let _e1274 = uniform_struct_0_3_.f6_.f0_[_e1159].f0_.w;
                let _e1281 = uniform_struct_0_3_.f6_.f0_[_e1159].f1_.w;
                let _e1288 = uniform_struct_0_3_.f6_.f0_[_e1159].f2_.w;
                let _e1295 = uniform_struct_0_3_.f6_.f0_[_e1159].f3_.w;
                let _e1301 = (_e1295 + (((in0_.x * _e1274) + (in0_.y * _e1281)) + (in0_.z * _e1288)));
                let _e1318 = textureSampleCompareLevel(tex_0_11_, sampler_0_5_, vec2<f32>(((((_e1193 + (((in0_.x * _e1172) + (in0_.y * _e1179)) + (in0_.z * _e1186))) / _e1301) * 0.5f) + 0.5f), (0.5f - (((_e1227 + (((in0_.x * _e1206) + (in0_.y * _e1213)) + (in0_.z * _e1220))) / _e1301) * 0.5f))), _e1159, (((_e1261 + (((in0_.x * _e1240) + (in0_.y * _e1247)) + (in0_.z * _e1254))) / _e1301) + -0.001f));
                if (_e1159 < 3u) {
                    let _e1323 = ((_e1162 - mix(mix(mix(_e1125, _e1130, _e1148), _e1135, _e1152), _e1140, _e1156)) * 0.08f);
                    let _e1329 = ((_e1162 - _e1120) / select(_e1323, 0.000001f, (_e1323 < 0.000001f)));
                    let _e1333 = select(_e1329, 0f, (_e1329 < 0f));
                    let _e1339 = (_e1159 + 1u);
                    let _e1346 = uniform_struct_0_3_.f6_.f0_[_e1339].f0_.x;
                    let _e1353 = uniform_struct_0_3_.f6_.f0_[_e1339].f1_.x;
                    let _e1360 = uniform_struct_0_3_.f6_.f0_[_e1339].f2_.x;
                    let _e1367 = uniform_struct_0_3_.f6_.f0_[_e1339].f3_.x;
                    let _e1380 = uniform_struct_0_3_.f6_.f0_[_e1339].f0_.y;
                    let _e1387 = uniform_struct_0_3_.f6_.f0_[_e1339].f1_.y;
                    let _e1394 = uniform_struct_0_3_.f6_.f0_[_e1339].f2_.y;
                    let _e1401 = uniform_struct_0_3_.f6_.f0_[_e1339].f3_.y;
                    let _e1414 = uniform_struct_0_3_.f6_.f0_[_e1339].f0_.z;
                    let _e1421 = uniform_struct_0_3_.f6_.f0_[_e1339].f1_.z;
                    let _e1428 = uniform_struct_0_3_.f6_.f0_[_e1339].f2_.z;
                    let _e1435 = uniform_struct_0_3_.f6_.f0_[_e1339].f3_.z;
                    let _e1448 = uniform_struct_0_3_.f6_.f0_[_e1339].f0_.w;
                    let _e1455 = uniform_struct_0_3_.f6_.f0_[_e1339].f1_.w;
                    let _e1462 = uniform_struct_0_3_.f6_.f0_[_e1339].f2_.w;
                    let _e1469 = uniform_struct_0_3_.f6_.f0_[_e1339].f3_.w;
                    let _e1475 = (_e1469 + (((in0_.x * _e1448) + (in0_.y * _e1455)) + (in0_.z * _e1462)));
                    let _e1492 = textureSampleCompareLevel(tex_0_11_, sampler_0_5_, vec2<f32>(((((_e1367 + (((in0_.x * _e1346) + (in0_.y * _e1353)) + (in0_.z * _e1360))) / _e1475) * 0.5f) + 0.5f), (0.5f - (((_e1401 + (((in0_.x * _e1380) + (in0_.y * _e1387)) + (in0_.z * _e1394))) / _e1475) * 0.5f))), _e1339, (((_e1435 + (((in0_.x * _e1414) + (in0_.y * _e1421)) + (in0_.z * _e1428))) / _e1475) + -0.001f));
                    vis_u002e_sroa_u002e_0_u002e_0_ = mix(_e1492, _e1318, select(_e1333, 1f, (_e1333 > 1f)));
                } else {
                    vis_u002e_sroa_u002e_0_u002e_0_ = _e1318;
                }
                let _e1497 = vis_u002e_sroa_u002e_0_u002e_0_;
                radiance_u002e_sroa_u002e_0_u002e_0_ = (_e1087 * _e1497);
                radiance_u002e_sroa_u002e_10_u002e_0_ = (_e1088 * _e1497);
                radiance_u002e_sroa_u002e_15_u002e_0_ = (_e1089 * _e1497);
            } else {
                radiance_u002e_sroa_u002e_0_u002e_0_ = _e1087;
                radiance_u002e_sroa_u002e_10_u002e_0_ = _e1088;
                radiance_u002e_sroa_u002e_15_u002e_0_ = _e1089;
            }
            let _e1508 = radiance_u002e_sroa_u002e_0_u002e_0_;
            let _e1510 = radiance_u002e_sroa_u002e_10_u002e_0_;
            let _e1512 = radiance_u002e_sroa_u002e_15_u002e_0_;
            let _e1514 = (_e931 + 19u);
            let _e1517 = storage_0_13_[_e1514];
            if !((bitcast<f32>(_e1517) >= 0f)) {
                radiance_u002e_sroa_u002e_0_u002e_2_ = _e1508;
                radiance_u002e_sroa_u002e_10_u002e_2_ = _e1510;
                radiance_u002e_sroa_u002e_15_u002e_2_ = _e1512;
            } else {
                if !((_e1092 <= 0.5f)) {
                    radiance_u002e_sroa_u002e_0_u002e_1_ = _e1508;
                    radiance_u002e_sroa_u002e_10_u002e_1_ = _e1510;
                    radiance_u002e_sroa_u002e_15_u002e_1_ = _e1512;
                } else {
                    let _e1535 = storage_0_13_[(_e931 + 20u)];
                    let _e1541 = storage_0_13_[(_e931 + 24u)];
                    let _e1547 = storage_0_13_[(_e931 + 28u)];
                    let _e1553 = storage_0_13_[(_e931 + 32u)];
                    let _e1565 = storage_0_13_[(_e931 + 21u)];
                    let _e1571 = storage_0_13_[(_e931 + 25u)];
                    let _e1577 = storage_0_13_[(_e931 + 29u)];
                    let _e1583 = storage_0_13_[(_e931 + 33u)];
                    let _e1595 = storage_0_13_[(_e931 + 22u)];
                    let _e1601 = storage_0_13_[(_e931 + 26u)];
                    let _e1607 = storage_0_13_[(_e931 + 30u)];
                    let _e1613 = storage_0_13_[(_e931 + 34u)];
                    let _e1625 = storage_0_13_[(_e931 + 23u)];
                    let _e1631 = storage_0_13_[(_e931 + 27u)];
                    let _e1637 = storage_0_13_[(_e931 + 31u)];
                    let _e1643 = storage_0_13_[(_e931 + 35u)];
                    let _e1650 = ((((in0_.x * bitcast<f32>(_e1625)) + (in0_.y * bitcast<f32>(_e1631))) + (in0_.z * bitcast<f32>(_e1637))) + bitcast<f32>(_e1643));
                    let _e1655 = (((((((in0_.x * bitcast<f32>(_e1535)) + (in0_.y * bitcast<f32>(_e1541))) + (in0_.z * bitcast<f32>(_e1547))) + bitcast<f32>(_e1553)) / _e1650) * 0.5f) + 0.5f);
                    let _e1660 = (0.5f - ((((((in0_.x * bitcast<f32>(_e1565)) + (in0_.y * bitcast<f32>(_e1571))) + (in0_.z * bitcast<f32>(_e1577))) + bitcast<f32>(_e1583)) / _e1650) * 0.5f));
                    let _e1665 = storage_0_13_[(_e931 | 3u)];
                    let _e1666 = bitcast<f32>(_e1665);
                    let _e1669 = storage_0_13_[_e1514];
                    if (_e1666 > 0f) {
                        let _e1678 = storage_0_13_[(_e931 | 1u)];
                        let _e1684 = storage_0_13_[(_e931 | 2u)];
                        layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        v_u002e_sroa_u002e_0_u002e_0_ = ((_e1660 * _e1666) + bitcast<f32>(_e1684));
                        u_u002e_sroa_u002e_0_u002e_0_ = ((_e1655 * _e1666) + bitcast<f32>(_e1678));
                    } else {
                        layer_u002e_sroa_u002e_0_u002e_0_ = u32(bitcast<f32>(_e1669));
                        v_u002e_sroa_u002e_0_u002e_0_ = _e1660;
                        u_u002e_sroa_u002e_0_u002e_0_ = _e1655;
                    }
                    let _e1698 = layer_u002e_sroa_u002e_0_u002e_0_;
                    let _e1700 = v_u002e_sroa_u002e_0_u002e_0_;
                    let _e1702 = u_u002e_sroa_u002e_0_u002e_0_;
                    let _e1709 = textureSampleCompareLevel(tex_0_4_, sampler_0_5_, vec2<f32>(_e1702, _e1700), _e1698, ((((((in0_.x * bitcast<f32>(_e1595)) + (in0_.y * bitcast<f32>(_e1601))) + (in0_.z * bitcast<f32>(_e1607))) + bitcast<f32>(_e1613)) / _e1650) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_1_ = (_e1508 * _e1709);
                    radiance_u002e_sroa_u002e_10_u002e_1_ = (_e1510 * _e1709);
                    radiance_u002e_sroa_u002e_15_u002e_1_ = (_e1512 * _e1709);
                }
                let _e1717 = radiance_u002e_sroa_u002e_0_u002e_1_;
                let _e1719 = radiance_u002e_sroa_u002e_10_u002e_1_;
                let _e1721 = radiance_u002e_sroa_u002e_15_u002e_1_;
                if (_e1092 > 0.5f) {
                    let _e1726 = storage_0_13_[_e937];
                    let _e1730 = storage_0_13_[_e943];
                    let _e1734 = storage_0_13_[_e949];
                    let _e1736 = (in0_.x - bitcast<f32>(_e1726));
                    let _e1737 = (in0_.y - bitcast<f32>(_e1730));
                    let _e1738 = (in0_.z - bitcast<f32>(_e1734));
                    let _e1739 = abs(_e1736);
                    let _e1740 = abs(_e1737);
                    let _e1742 = select(_e1739, _e1740, (_e1740 > _e1739));
                    let _e1743 = abs(_e1738);
                    let _e1748 = storage_0_13_[_e965];
                    let _e1749 = bitcast<f32>(_e1748);
                    let _e1753 = select(_e1749, 1f, (_e1749 < 1f));
                    let _e1755 = (_e1753 + -0.1f);
                    let _e1763 = (((_e1753 / _e1755) - ((_e1753 * 0.1f) / (select(_e1742, _e1743, (_e1743 > _e1742)) * _e1755))) + -0.001f);
                    let _e1768 = storage_0_13_[(_e931 | 3u)];
                    let _e1769 = bitcast<f32>(_e1768);
                    if (_e1769 > 0f) {
                        let _e1772 = abs(_e1736);
                        let _e1773 = abs(_e1737);
                        let _e1774 = abs(_e1738);
                        let _e1776 = select(_e1773, _e1774, (_e1774 > _e1773));
                        let _e1778 = select(_e1772, _e1776, (_e1776 > _e1772));
                        let _e1779 = -(_e1738);
                        let _e1780 = -(_e1737);
                        if ((_e1772 >= _e1773) & (_e1772 >= _e1774)) {
                            if (_e1736 < 0f) {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e1780;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1738;
                                face_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            } else {
                                tc_u002e_sroa_u002e_0_u002e_0_ = _e1780;
                                sc_u002e_sroa_u002e_0_u002e_0_ = _e1779;
                                face_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        } else {
                            if !((_e1773 >= _e1774)) {
                                if (_e1738 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1780;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = -(_e1736);
                                    face_u002e_sroa_u002e_0_u002e_0_ = 5f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1780;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1736;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 4f;
                                }
                            } else {
                                if (_e1737 < 0f) {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1779;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1736;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 3f;
                                } else {
                                    tc_u002e_sroa_u002e_0_u002e_0_ = _e1738;
                                    sc_u002e_sroa_u002e_0_u002e_0_ = _e1736;
                                    face_u002e_sroa_u002e_0_u002e_0_ = 2f;
                                }
                            }
                        }
                        let _e1818 = tc_u002e_sroa_u002e_0_u002e_0_;
                        let _e1820 = sc_u002e_sroa_u002e_0_u002e_0_;
                        let _e1822 = face_u002e_sroa_u002e_0_u002e_0_;
                        let _e1837 = storage_0_13_[(_e931 | 1u)];
                        let _e1843 = storage_0_13_[(_e931 | 2u)];
                        let _e1854 = textureSampleCompareLevel(tex_0_4_, sampler_0_5_, vec2<f32>((((_e1822 + (((_e1820 / _e1778) * 0.5f) + 0.5f)) * _e1769) + bitcast<f32>(_e1837)), (((((_e1818 / _e1778) * 0.5f) + 0.5f) * _e1769) + bitcast<f32>(_e1843))), 0u, _e1763);
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e1854;
                    } else {
                        let _e1858 = storage_0_13_[_e1514];
                        let _e1864 = textureSampleCompareLevel(tex_0_6_, sampler_0_5_, vec3<f32>(_e1736, _e1737, _e1738), u32(bitcast<f32>(_e1858)), _e1763);
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e1864;
                    }
                    let _e1867 = _0_u002e_sroa_u002e_0_u002e_0_;
                    radiance_u002e_sroa_u002e_0_u002e_2_ = (_e1717 * _e1867);
                    radiance_u002e_sroa_u002e_10_u002e_2_ = (_e1719 * _e1867);
                    radiance_u002e_sroa_u002e_15_u002e_2_ = (_e1721 * _e1867);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1717;
                    radiance_u002e_sroa_u002e_10_u002e_2_ = _e1719;
                    radiance_u002e_sroa_u002e_15_u002e_2_ = _e1721;
                }
            }
            let _e1878 = radiance_u002e_sroa_u002e_0_u002e_2_;
            let _e1880 = radiance_u002e_sroa_u002e_10_u002e_2_;
            let _e1882 = radiance_u002e_sroa_u002e_15_u002e_2_;
            let _e1885 = storage_0_13_[_e931];
            let _e1889 = storage_0_13_[_e937];
            let _e1893 = storage_0_13_[_e943];
            let _e1897 = storage_0_13_[_e949];
            let _e1899 = (bitcast<f32>(_e1889) - in0_.x);
            let _e1900 = (bitcast<f32>(_e1893) - in0_.y);
            let _e1901 = (bitcast<f32>(_e1897) - in0_.z);
            let _e1903 = length(vec3<f32>(_e1899, _e1900, _e1901));
            let _e1909 = (1f / select(_e1903, 0.000001f, (_e1903 < 0.000001f)));
            let _e1917 = select(1f, 0f, (bitcast<f32>(_e1885) < 0.5f));
            let _e1920 = storage_0_13_[_e1024];
            let _e1921 = bitcast<f32>(_e1920);
            let _e1924 = storage_0_13_[_e1030];
            let _e1925 = bitcast<f32>(_e1924);
            let _e1928 = storage_0_13_[_e1036];
            let _e1929 = bitcast<f32>(_e1928);
            let _e1933 = (1f / length(vec3<f32>(_e1921, _e1925, _e1929)));
            let _e1937 = mix((_e1933 * _e1921), (_e1899 * _e1909), _e1917);
            let _e1938 = mix((_e1933 * _e1925), (_e1900 * _e1909), _e1917);
            let _e1939 = mix((_e1933 * _e1929), (_e1901 * _e1909), _e1917);
            let _e1943 = (1f / length(vec3<f32>(_e1937, _e1938, _e1939)));
            let _e1944 = (_e1937 * _e1943);
            let _e1945 = (_e1938 * _e1943);
            let _e1946 = (_e1939 * _e1943);
            let _e1951 = ((_e38 + _e1944) + 0f);
            let _e1953 = ((_e39 + _e1945) + 0f);
            let _e1955 = ((_e40 + _e1946) + 0.000001f);
            let _e1959 = (1f / length(vec3<f32>(_e1951, _e1953, _e1955)));
            let _e1960 = (_e1959 * _e1951);
            let _e1961 = (_e1959 * _e1953);
            let _e1962 = (_e1959 * _e1955);
            let _e1965 = dot(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e1944, _e1945, _e1946));
            let _e1969 = select(_e1965, 0.000001f, (_e1965 < 0.000001f));
            let _e1972 = dot(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e1960, _e1961, _e1962));
            let _e1975 = dot(vec3<f32>(_e38, _e39, _e40), vec3<f32>(_e1960, _e1961, _e1962));
            let _e1979 = select(_e1975, 0.000001f, (_e1975 < 0.000001f));
            if (_e1969 > 0.000001f) {
                let _e1985 = select(_e1972, 0.000001f, (_e1972 < 0.000001f));
                let _e1986 = mix(_e810, _e707, _e460);
                let _e1987 = mix(_e810, _e708, _e460);
                let _e1988 = mix(_e810, _e709, _e460);
                let _e1992 = pow(abs(0.85714287f), 5f);
                let _e1996 = select(_e1992, -(_e1992), (0.85714287f < 0f));
                let _e1998 = (1f - _e1986);
                let _e2000 = (_e1986 + (_e1998 * _e1996));
                let _e2002 = (1f - _e1987);
                let _e2004 = (_e1987 + (_e2002 * _e1996));
                let _e2006 = (1f - _e1988);
                let _e2008 = (_e1988 + (_e2006 * _e1996));
                let _e2013 = (1f - _e1979);
                let _e2024 = ((_e1979 * pow(abs(_e2013), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e2027 = pow(abs(_e2013), 5f);
                let _e2031 = select(_e2027, -(_e2027), (_e2013 < 0f));
                let _e2053 = mix(_e810, _e707, _e460);
                let _e2054 = mix(_e810, _e708, _e460);
                let _e2055 = mix(_e810, _e709, _e460);
                let _e2059 = pow(abs(0.85714287f), 5f);
                let _e2063 = select(_e2059, -(_e2059), (0.85714287f < 0f));
                let _e2065 = (1f - _e2053);
                let _e2067 = (_e2053 + (_e2065 * _e2063));
                let _e2069 = (1f - _e2054);
                let _e2071 = (_e2054 + (_e2069 * _e2063));
                let _e2073 = (1f - _e2055);
                let _e2075 = (_e2055 + (_e2073 * _e2063));
                let _e2089 = ((_e1979 * pow(abs(_e2013), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e2092 = pow(abs(_e2013), 5f);
                let _e2096 = select(_e2092, -(_e2092), (_e2013 < 0f));
                let _e2119 = (_e811 * sqrt(_e818));
                let _e2122 = (_e813 * (_e811 * sqrt(_e818)));
                let _e2125 = dot(vec3<f32>(_e1960, _e1961, _e1962), vec3<f32>(_e55, _e56, _e57));
                let _e2128 = dot(vec3<f32>(_e1960, _e1961, _e1962), vec3<f32>(cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).x, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).y, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).z));
                let _e2130 = (_e2119 * _e2119);
                let _e2133 = (_e2122 * _e2122);
                let _e2136 = (_e1985 * _e1985);
                let _e2137 = (_e2136 + (((_e2125 * _e2125) / _e2130) + ((_e2128 * _e2128) / _e2133)));
                let _e2144 = (1f / (_e2137 * (((_e2119 * 3.1415927f) * _e2122) * _e2137)));
                let _e2147 = dot(vec3<f32>(_e38, _e39, _e40), vec3<f32>(_e55, _e56, _e57));
                let _e2150 = dot(vec3<f32>(_e38, _e39, _e40), vec3<f32>(cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).x, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).y, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).z));
                let _e2153 = dot(vec3<f32>(_e1944, _e1945, _e1946), vec3<f32>(_e55, _e56, _e57));
                let _e2156 = dot(vec3<f32>(_e1944, _e1945, _e1946), vec3<f32>(cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).x, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).y, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).z));
                let _e2162 = (_e1969 * _e1969);
                let _e2182 = (0.5f / max(((_e47 * sqrt(max((_e2162 + ((_e2130 * (_e2153 * _e2153)) + (_e2133 * (_e2156 * _e2156)))), 0.000001f))) + (_e1969 * sqrt(max((_e632 + ((_e2130 * (_e2147 * _e2147)) + (_e2133 * (_e2150 * _e2150)))), 0.000001f)))), 0.000001f));
                let _e2201 = (1f / length(vec3<f32>(_e824, _e825, _e826)));
                let _e2208 = (_e1944 - (_e16 * _e1969));
                let _e2209 = (_e1945 - (_e17 * _e1969));
                let _e2210 = (_e1946 - (_e18 * _e1969));
                let _e2214 = (1f / length(vec3<f32>(_e2208, _e2209, _e2210)));
                let _e2220 = dot(vec3<f32>((_e824 * _e2201), (_e825 * _e2201), (_e826 * _e2201)), vec3<f32>((_e2208 * _e2214), (_e2209 * _e2214), (_e2210 * _e2214)));
                let _e2225 = acos(max(_e47, 0f));
                let _e2228 = acos(max(_e1969, 0f));
                let _e2252 = (max((1f - dot(vec3<f32>((max(((_e1986 + (_e1998 * _e2031)) - ((_e2000 - (_e2000 * _e177)) * _e2024)), 0f) * _e111), (max(((_e1987 + (_e2002 * _e2031)) - ((_e2004 - (_e2004 * _e183)) * _e2024)), 0f) * _e111), (max(((_e1988 + (_e2006 * _e2031)) - ((_e2008 - (_e2008 * _e189)) * _e2024)), 0f) * _e111)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e835 * 0.5f) / (_e835 + 0.57f))) + (tan(min(_e2225, _e2228)) * ((((_e835 * 0.45f) / (_e835 + 0.09f)) * select(0f, _e2220, (_e2220 > 0f))) * sin(max(_e2225, _e2228))))) * 0.31830987f));
                if _e712 {
                    let _e2270 = pow(abs(_e2013), 5f);
                    let _e2278 = (_e853 * sqrt(_e860));
                    let _e2281 = (_e855 * (_e853 * sqrt(_e860)));
                    let _e2284 = dot(vec3<f32>(_e1960, _e1961, _e1962), vec3<f32>(_e55, _e56, _e57));
                    let _e2287 = dot(vec3<f32>(_e1960, _e1961, _e1962), vec3<f32>(cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).x, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).y, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).z));
                    let _e2289 = (_e2278 * _e2278);
                    let _e2292 = (_e2281 * _e2281);
                    let _e2295 = (_e2136 + (((_e2284 * _e2284) / _e2289) + ((_e2287 * _e2287) / _e2292)));
                    let _e2305 = dot(vec3<f32>(_e38, _e39, _e40), vec3<f32>(_e55, _e56, _e57));
                    let _e2308 = dot(vec3<f32>(_e38, _e39, _e40), vec3<f32>(cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).x, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).y, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).z));
                    let _e2311 = dot(vec3<f32>(_e1944, _e1945, _e1946), vec3<f32>(_e55, _e56, _e57));
                    let _e2314 = dot(vec3<f32>(_e1944, _e1945, _e1946), vec3<f32>(cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).x, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).y, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).z));
                    let _e2341 = ((_e850 + ((1f - _e850) * select(_e2270, -(_e2270), (_e2013 < 0f)))) * ((1f / (_e2295 * (((_e2278 * 3.1415927f) * _e2281) * _e2295))) * (0.5f / max(((_e47 * sqrt(max((_e2162 + ((_e2289 * (_e2311 * _e2311)) + (_e2292 * (_e2314 * _e2314)))), 0.000001f))) + (_e1969 * sqrt(max((_e632 + ((_e2289 * (_e2305 * _e2305)) + (_e2292 * (_e2308 * _e2308)))), 0.000001f)))), 0.000001f))));
                    coat_u002e_sroa_u002e_0_u002e_0_ = ((_e2341 * _e362) * _e339);
                    coat_u002e_sroa_u002e_5_u002e_0_ = ((_e2341 * _e368) * _e339);
                    coat_u002e_sroa_u002e_8_u002e_0_ = ((_e2341 * _e374) * _e339);
                } else {
                    coat_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2358 = coat_u002e_sroa_u002e_0_u002e_0_;
                let _e2360 = coat_u002e_sroa_u002e_5_u002e_0_;
                let _e2362 = coat_u002e_sroa_u002e_8_u002e_0_;
                if !((_e309 <= 0f)) {
                    let _e2365 = (((_e864 + -1f) * _e2136) + 1f);
                    let _e2386 = ((_e1979 * ((1f / ((_e864 * (((1f / _e47) + (1f / _e1969)) + -2f)) + 1f)) * (_e864 / ((_e2365 * _e2365) * 3.1415927f)))) / max(((_e47 * 4f) * _e1969), 0.000001f));
                    fuzz_u002e_sroa_u002e_0_u002e_0_ = ((_e2386 * bitcast<f32>(_e320)) * _e309);
                    fuzz_u002e_sroa_u002e_5_u002e_0_ = ((_e2386 * bitcast<f32>(_e326)) * _e309);
                    fuzz_u002e_sroa_u002e_8_u002e_0_ = ((_e2386 * bitcast<f32>(_e332)) * _e309);
                } else {
                    fuzz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2403 = fuzz_u002e_sroa_u002e_0_u002e_0_;
                let _e2405 = fuzz_u002e_sroa_u002e_5_u002e_0_;
                let _e2407 = fuzz_u002e_sroa_u002e_8_u002e_0_;
                if !((_e195 <= 0f)) {
                    let _e2409 = (_e811 * sqrt(_e818));
                    if !((_e201 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(_e217, 0.000001f))) / _e201);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(_e223, 0.000001f))) / _e201);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(_e229, 0.000001f))) / _e201);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e2429 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e2431 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e2433 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e2436 = pow(abs(_e886), 5f);
                    let _e2445 = (_e2409 * _e2409);
                    let _e2450 = ((_e2136 * (_e2445 + -1f)) + 1f);
                    let _e2456 = (1f - _e2445);
                    let _e2475 = ((1f - (_e810 + ((1f - _e810) * select(_e2436, -(_e2436), (_e886 < 0f))))) * ((_e2445 / (_e2450 * (_e2450 * 3.1415927f))) * (0.5f / max(((_e47 * sqrt(max((_e2445 + (_e2162 * _e2456)), 0.000001f))) + (_e1969 * sqrt(max((_e2445 + (_e632 * _e2456)), 0.000001f)))), 0.000001f))));
                    transmission_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e201 * -(_e2429))) * _e2475) * _e217) * _e195);
                    transmission_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e201 * -(_e2431))) * _e2475) * _e223) * _e195);
                    transmission_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e201 * -(_e2433))) * _e2475) * _e229) * _e195);
                } else {
                    transmission_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    transmission_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    transmission_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2504 = transmission_u002e_sroa_u002e_0_u002e_0_;
                let _e2506 = transmission_u002e_sroa_u002e_5_u002e_0_;
                let _e2508 = transmission_u002e_sroa_u002e_8_u002e_0_;
                if !((_e255 <= 0f)) {
                    let _e2513 = length(vec3<f32>((_e824 - _e2208), (_e825 - _e2209), (_e826 - _e2210)));
                    let _e2515 = sqrt(3f);
                    let _e2538 = -(_e2513);
                    let _e2546 = (max(((clamp(((_e47 * _e1969) + (((_e636 + max((1f - _e2162), 0f)) - (_e2513 * _e2513)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e272)) + 1f), 0f) * 0.31830987f);
                    subsurface_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e261 * bitcast<f32>(_e266)), 0.000001f)) * _e2515) * _e2538)) * _e2546) * _e279) * _e255);
                    subsurface_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e261 * bitcast<f32>(_e296)), 0.000001f)) * _e2515) * _e2538)) * _e2546) * _e285) * _e255);
                    subsurface_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e261 * bitcast<f32>(_e302)), 0.000001f)) * _e2515) * _e2538)) * _e2546) * _e291) * _e255);
                } else {
                    subsurface_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    subsurface_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    subsurface_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2566 = subsurface_u002e_sroa_u002e_0_u002e_0_;
                let _e2568 = subsurface_u002e_sroa_u002e_5_u002e_0_;
                let _e2570 = subsurface_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e920 + (_e1878 * (_e1969 * ((((_e787 * ((_e689 * ((((max(((_e2053 + (_e2065 * _e2096)) - ((_e2067 - (_e2067 * _e177)) * _e2089)), 0f) * _e111) * _e2144) * _e2182) * _e75)) + (_e689 * (((_e457 * _e829) * _e2252) * _e75)))) + _e2358) + (_e2403 + _e2504)) + _e2566))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e918 + (_e1880 * (_e1969 * ((((_e789 * ((_e694 * ((((max(((_e2054 + (_e2069 * _e2096)) - ((_e2071 - (_e2071 * _e183)) * _e2089)), 0f) * _e111) * _e2144) * _e2182) * _e75)) + (_e694 * (((_e458 * _e829) * _e2252) * _e75)))) + _e2360) + (_e2405 + _e2506)) + _e2568))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e916 + (_e1882 * (_e1969 * ((((_e791 * ((_e699 * ((((max(((_e2055 + (_e2073 * _e2096)) - ((_e2075 - (_e2075 * _e189)) * _e2089)), 0f) * _e111) * _e2144) * _e2182) * _e75)) + (_e699 * (((_e459 * _e829) * _e2252) * _e75)))) + _e2362) + (_e2407 + _e2508)) + _e2570))));
            } else {
                lo_u002e_sroa_u002e_0_u002e_1_ = _e920;
                lo_u002e_sroa_u002e_6_u002e_1_ = _e918;
                lo_u002e_sroa_u002e_9_u002e_1_ = _e916;
            }
            let _e2599 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e2599;
            let _e2602 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e2602;
            let _e2605 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e2605;
            let _e2608 = (_e914 + 1u);
            if (_e2608 == _e792) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2599;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e2602;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e2605;
                break;
            } else {
                k_u002e_sroa_u002e_0_u002e_0_ = _e2608;
                lo_u002e_sroa_u002e_9_ = _e2605;
                lo_u002e_sroa_u002e_6_ = _e2602;
                lo_u002e_sroa_u002e_0_ = _e2599;
                continue;
            }
        }
    }
    let _e2624 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e2626 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e2628 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e2638 = uniform_struct_0_3_.f0_.x;
    let _e2642 = uniform_struct_0_3_.f0_.y;
    let _e2646 = uniform_struct_0_3_.f0_.z;
    if !((_e404 <= 0f)) {
        let _e2653 = ((_e453.x * bitcast<f32>(_e409)) * _e404);
        let _e2654 = ((_e453.y * bitcast<f32>(_e415)) * _e404);
        let _e2655 = ((_e453.z * bitcast<f32>(_e421)) * _e404);
        let _e2657 = (1f - _e47);
        let _e2660 = pow(abs(_e2657), 5f);
        let _e2670 = ((1f - _e339) + ((1f - select(_e2660, -(_e2660), (_e2657 < 0f))) * _e339));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e2653 + ((((_e2653 * _e362) * _e2670) - _e2653) * _e339));
        emission_u002e_sroa_u002e_7_u002e_1_ = (_e2654 + ((((_e2654 * _e368) * _e2670) - _e2654) * _e339));
        emission_u002e_sroa_u002e_10_u002e_1_ = (_e2655 + ((((_e2655 * _e374) * _e2670) - _e2655) * _e339));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_7_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_10_u002e_1_ = 0f;
    }
    let _e2696 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e2698 = emission_u002e_sroa_u002e_7_u002e_1_;
    let _e2700 = emission_u002e_sroa_u002e_10_u002e_1_;
    let _e2705 = ((_e165 + -1f) / (_e165 + 1f));
    let _e2706 = (_e2705 * _e2705);
    let _e2714 = (dot(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e38, _e39, _e40)) * 2f);
    let _e2723 = uniform_struct_0_3_.f4_;
    let _e2728 = textureSampleLevel(tex_0_7_, sampler_0_10_, vec3<f32>(((_e16 * _e2714) - _e38), ((_e17 * _e2714) - _e39), ((_e18 * _e2714) - _e40)), (_e499 * _e2723));
    let _e2734 = textureSample(tex_0_8_, sampler_0_10_, vec3<f32>(_e16, _e17, _e18));
    let _e2740 = textureSample(tex_0_9_, sampler_0_10_, vec2<f32>(_e47, _e499));
    let _e2744 = (1f - _e460);
    let _e2750 = uniform_struct_0_3_.f3_;
    let _e2763 = max((1f - _e2740.y), 0f);
    let _e2787 = !((bitcast<f32>(_e437) >= 0.5f));
    let _e2788 = select(_e2696, (((_e2624 + (mix(_e457, (_e457 * _e111), _e460) * _e2638)) + _e2696) + (_e2750 * ((_e2728.x * ((mix(_e2706, _e707, _e460) * _e2740.x) + _e2740.y)) + (((_e457 * _e2744) * _e2734.x) * _e2763)))), _e2787);
    let _e2789 = select(_e2698, (((_e2626 + (mix(_e458, (_e458 * _e111), _e460) * _e2642)) + _e2698) + (_e2750 * ((_e2728.y * ((mix(_e2706, _e708, _e460) * _e2740.x) + _e2740.y)) + (((_e458 * _e2744) * _e2734.y) * _e2763)))), _e2787);
    let _e2790 = select(_e2700, (((_e2628 + (mix(_e459, (_e459 * _e111), _e460) * _e2646)) + _e2700) + (_e2750 * ((_e2728.z * ((mix(_e2706, _e709, _e460) * _e2740.x) + _e2740.y)) + (((_e459 * _e2744) * _e2734.z) * _e2763)))), _e2787);
    if ((_e2788 <= _e2788) && (0f <= 0f)) {
        if (abs(_e2788) < 100000000000000000000f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e2788;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e2804 = _2_u002e_sroa_u002e_0_u002e_0_;
    if ((_e2789 <= _e2789) && (0f <= 0f)) {
        if (abs(_e2789) < 100000000000000000000f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e2789;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e2818 = _3_u002e_sroa_u002e_0_u002e_0_;
    if ((_e2790 <= _e2790) && (0f <= 0f)) {
        if (abs(_e2790) < 100000000000000000000f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e2790;
            let _e2828 = _4_u002e_sroa_u002e_0_u002e_0_;
            fragment_out = vec4<f32>(_e2804, _e2818, _e2828, bitcast<f32>(_e427));
            let _e2833 = fragment_out;
            return _e2833;
        }
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e2839 = _4_u002e_sroa_u002e_0_u002e_0_;
    fragment_out = vec4<f32>(_e2804, _e2818, _e2839, bitcast<f32>(_e427));
    let _e2844 = fragment_out;
    return _e2844;
}
