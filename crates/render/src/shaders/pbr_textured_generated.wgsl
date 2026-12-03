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
                    let _e1766 = storage_0_13_[_e1514];
                    let _e1772 = textureSampleCompareLevel(tex_0_6_, sampler_0_5_, vec3<f32>(_e1736, _e1737, _e1738), u32(bitcast<f32>(_e1766)), (((_e1753 / _e1755) - ((_e1753 * 0.1f) / (select(_e1742, _e1743, (_e1743 > _e1742)) * _e1755))) + -0.001f));
                    radiance_u002e_sroa_u002e_0_u002e_2_ = (_e1717 * _e1772);
                    radiance_u002e_sroa_u002e_10_u002e_2_ = (_e1719 * _e1772);
                    radiance_u002e_sroa_u002e_15_u002e_2_ = (_e1721 * _e1772);
                } else {
                    radiance_u002e_sroa_u002e_0_u002e_2_ = _e1717;
                    radiance_u002e_sroa_u002e_10_u002e_2_ = _e1719;
                    radiance_u002e_sroa_u002e_15_u002e_2_ = _e1721;
                }
            }
            let _e1783 = radiance_u002e_sroa_u002e_0_u002e_2_;
            let _e1785 = radiance_u002e_sroa_u002e_10_u002e_2_;
            let _e1787 = radiance_u002e_sroa_u002e_15_u002e_2_;
            let _e1790 = storage_0_13_[_e931];
            let _e1794 = storage_0_13_[_e937];
            let _e1798 = storage_0_13_[_e943];
            let _e1802 = storage_0_13_[_e949];
            let _e1804 = (bitcast<f32>(_e1794) - in0_.x);
            let _e1805 = (bitcast<f32>(_e1798) - in0_.y);
            let _e1806 = (bitcast<f32>(_e1802) - in0_.z);
            let _e1808 = length(vec3<f32>(_e1804, _e1805, _e1806));
            let _e1814 = (1f / select(_e1808, 0.000001f, (_e1808 < 0.000001f)));
            let _e1822 = select(1f, 0f, (bitcast<f32>(_e1790) < 0.5f));
            let _e1825 = storage_0_13_[_e1024];
            let _e1826 = bitcast<f32>(_e1825);
            let _e1829 = storage_0_13_[_e1030];
            let _e1830 = bitcast<f32>(_e1829);
            let _e1833 = storage_0_13_[_e1036];
            let _e1834 = bitcast<f32>(_e1833);
            let _e1838 = (1f / length(vec3<f32>(_e1826, _e1830, _e1834)));
            let _e1842 = mix((_e1838 * _e1826), (_e1804 * _e1814), _e1822);
            let _e1843 = mix((_e1838 * _e1830), (_e1805 * _e1814), _e1822);
            let _e1844 = mix((_e1838 * _e1834), (_e1806 * _e1814), _e1822);
            let _e1848 = (1f / length(vec3<f32>(_e1842, _e1843, _e1844)));
            let _e1849 = (_e1842 * _e1848);
            let _e1850 = (_e1843 * _e1848);
            let _e1851 = (_e1844 * _e1848);
            let _e1856 = ((_e38 + _e1849) + 0f);
            let _e1858 = ((_e39 + _e1850) + 0f);
            let _e1860 = ((_e40 + _e1851) + 0.000001f);
            let _e1864 = (1f / length(vec3<f32>(_e1856, _e1858, _e1860)));
            let _e1865 = (_e1864 * _e1856);
            let _e1866 = (_e1864 * _e1858);
            let _e1867 = (_e1864 * _e1860);
            let _e1870 = dot(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e1849, _e1850, _e1851));
            let _e1874 = select(_e1870, 0.000001f, (_e1870 < 0.000001f));
            let _e1877 = dot(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e1865, _e1866, _e1867));
            let _e1880 = dot(vec3<f32>(_e38, _e39, _e40), vec3<f32>(_e1865, _e1866, _e1867));
            let _e1884 = select(_e1880, 0.000001f, (_e1880 < 0.000001f));
            if (_e1874 > 0.000001f) {
                let _e1890 = select(_e1877, 0.000001f, (_e1877 < 0.000001f));
                let _e1891 = mix(_e810, _e707, _e460);
                let _e1892 = mix(_e810, _e708, _e460);
                let _e1893 = mix(_e810, _e709, _e460);
                let _e1897 = pow(abs(0.85714287f), 5f);
                let _e1901 = select(_e1897, -(_e1897), (0.85714287f < 0f));
                let _e1903 = (1f - _e1891);
                let _e1905 = (_e1891 + (_e1903 * _e1901));
                let _e1907 = (1f - _e1892);
                let _e1909 = (_e1892 + (_e1907 * _e1901));
                let _e1911 = (1f - _e1893);
                let _e1913 = (_e1893 + (_e1911 * _e1901));
                let _e1918 = (1f - _e1884);
                let _e1929 = ((_e1884 * pow(abs(_e1918), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e1932 = pow(abs(_e1918), 5f);
                let _e1936 = select(_e1932, -(_e1932), (_e1918 < 0f));
                let _e1958 = mix(_e810, _e707, _e460);
                let _e1959 = mix(_e810, _e708, _e460);
                let _e1960 = mix(_e810, _e709, _e460);
                let _e1964 = pow(abs(0.85714287f), 5f);
                let _e1968 = select(_e1964, -(_e1964), (0.85714287f < 0f));
                let _e1970 = (1f - _e1958);
                let _e1972 = (_e1958 + (_e1970 * _e1968));
                let _e1974 = (1f - _e1959);
                let _e1976 = (_e1959 + (_e1974 * _e1968));
                let _e1978 = (1f - _e1960);
                let _e1980 = (_e1960 + (_e1978 * _e1968));
                let _e1994 = ((_e1884 * pow(abs(_e1918), 6f)) / (pow(abs(0.85714287f), 6f) * 0.14285715f));
                let _e1997 = pow(abs(_e1918), 5f);
                let _e2001 = select(_e1997, -(_e1997), (_e1918 < 0f));
                let _e2024 = (_e811 * sqrt(_e818));
                let _e2027 = (_e813 * (_e811 * sqrt(_e818)));
                let _e2030 = dot(vec3<f32>(_e1865, _e1866, _e1867), vec3<f32>(_e55, _e56, _e57));
                let _e2033 = dot(vec3<f32>(_e1865, _e1866, _e1867), vec3<f32>(cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).x, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).y, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).z));
                let _e2035 = (_e2024 * _e2024);
                let _e2038 = (_e2027 * _e2027);
                let _e2041 = (_e1890 * _e1890);
                let _e2042 = (_e2041 + (((_e2030 * _e2030) / _e2035) + ((_e2033 * _e2033) / _e2038)));
                let _e2049 = (1f / (_e2042 * (((_e2024 * 3.1415927f) * _e2027) * _e2042)));
                let _e2052 = dot(vec3<f32>(_e38, _e39, _e40), vec3<f32>(_e55, _e56, _e57));
                let _e2055 = dot(vec3<f32>(_e38, _e39, _e40), vec3<f32>(cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).x, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).y, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).z));
                let _e2058 = dot(vec3<f32>(_e1849, _e1850, _e1851), vec3<f32>(_e55, _e56, _e57));
                let _e2061 = dot(vec3<f32>(_e1849, _e1850, _e1851), vec3<f32>(cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).x, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).y, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).z));
                let _e2067 = (_e1874 * _e1874);
                let _e2087 = (0.5f / max(((_e47 * sqrt(max((_e2067 + ((_e2035 * (_e2058 * _e2058)) + (_e2038 * (_e2061 * _e2061)))), 0.000001f))) + (_e1874 * sqrt(max((_e632 + ((_e2035 * (_e2052 * _e2052)) + (_e2038 * (_e2055 * _e2055)))), 0.000001f)))), 0.000001f));
                let _e2106 = (1f / length(vec3<f32>(_e824, _e825, _e826)));
                let _e2113 = (_e1849 - (_e16 * _e1874));
                let _e2114 = (_e1850 - (_e17 * _e1874));
                let _e2115 = (_e1851 - (_e18 * _e1874));
                let _e2119 = (1f / length(vec3<f32>(_e2113, _e2114, _e2115)));
                let _e2125 = dot(vec3<f32>((_e824 * _e2106), (_e825 * _e2106), (_e826 * _e2106)), vec3<f32>((_e2113 * _e2119), (_e2114 * _e2119), (_e2115 * _e2119)));
                let _e2130 = acos(max(_e47, 0f));
                let _e2133 = acos(max(_e1874, 0f));
                let _e2157 = (max((1f - dot(vec3<f32>((max(((_e1891 + (_e1903 * _e1936)) - ((_e1905 - (_e1905 * _e177)) * _e1929)), 0f) * _e111), (max(((_e1892 + (_e1907 * _e1936)) - ((_e1909 - (_e1909 * _e183)) * _e1929)), 0f) * _e111), (max(((_e1893 + (_e1911 * _e1936)) - ((_e1913 - (_e1913 * _e189)) * _e1929)), 0f) * _e111)), vec3<f32>(0.2126f, 0.7152f, 0.0722f))), 0f) * (((1f - ((_e835 * 0.5f) / (_e835 + 0.57f))) + (tan(min(_e2130, _e2133)) * ((((_e835 * 0.45f) / (_e835 + 0.09f)) * select(0f, _e2125, (_e2125 > 0f))) * sin(max(_e2130, _e2133))))) * 0.31830987f));
                if _e712 {
                    let _e2175 = pow(abs(_e1918), 5f);
                    let _e2183 = (_e853 * sqrt(_e860));
                    let _e2186 = (_e855 * (_e853 * sqrt(_e860)));
                    let _e2189 = dot(vec3<f32>(_e1865, _e1866, _e1867), vec3<f32>(_e55, _e56, _e57));
                    let _e2192 = dot(vec3<f32>(_e1865, _e1866, _e1867), vec3<f32>(cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).x, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).y, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).z));
                    let _e2194 = (_e2183 * _e2183);
                    let _e2197 = (_e2186 * _e2186);
                    let _e2200 = (_e2041 + (((_e2189 * _e2189) / _e2194) + ((_e2192 * _e2192) / _e2197)));
                    let _e2210 = dot(vec3<f32>(_e38, _e39, _e40), vec3<f32>(_e55, _e56, _e57));
                    let _e2213 = dot(vec3<f32>(_e38, _e39, _e40), vec3<f32>(cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).x, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).y, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).z));
                    let _e2216 = dot(vec3<f32>(_e1849, _e1850, _e1851), vec3<f32>(_e55, _e56, _e57));
                    let _e2219 = dot(vec3<f32>(_e1849, _e1850, _e1851), vec3<f32>(cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).x, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).y, cross(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e55, _e56, _e57)).z));
                    let _e2246 = ((_e850 + ((1f - _e850) * select(_e2175, -(_e2175), (_e1918 < 0f)))) * ((1f / (_e2200 * (((_e2183 * 3.1415927f) * _e2186) * _e2200))) * (0.5f / max(((_e47 * sqrt(max((_e2067 + ((_e2194 * (_e2216 * _e2216)) + (_e2197 * (_e2219 * _e2219)))), 0.000001f))) + (_e1874 * sqrt(max((_e632 + ((_e2194 * (_e2210 * _e2210)) + (_e2197 * (_e2213 * _e2213)))), 0.000001f)))), 0.000001f))));
                    coat_u002e_sroa_u002e_0_u002e_0_ = ((_e2246 * _e362) * _e339);
                    coat_u002e_sroa_u002e_5_u002e_0_ = ((_e2246 * _e368) * _e339);
                    coat_u002e_sroa_u002e_8_u002e_0_ = ((_e2246 * _e374) * _e339);
                } else {
                    coat_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    coat_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    coat_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2263 = coat_u002e_sroa_u002e_0_u002e_0_;
                let _e2265 = coat_u002e_sroa_u002e_5_u002e_0_;
                let _e2267 = coat_u002e_sroa_u002e_8_u002e_0_;
                if !((_e309 <= 0f)) {
                    let _e2270 = (((_e864 + -1f) * _e2041) + 1f);
                    let _e2291 = ((_e1884 * ((1f / ((_e864 * (((1f / _e47) + (1f / _e1874)) + -2f)) + 1f)) * (_e864 / ((_e2270 * _e2270) * 3.1415927f)))) / max(((_e47 * 4f) * _e1874), 0.000001f));
                    fuzz_u002e_sroa_u002e_0_u002e_0_ = ((_e2291 * bitcast<f32>(_e320)) * _e309);
                    fuzz_u002e_sroa_u002e_5_u002e_0_ = ((_e2291 * bitcast<f32>(_e326)) * _e309);
                    fuzz_u002e_sroa_u002e_8_u002e_0_ = ((_e2291 * bitcast<f32>(_e332)) * _e309);
                } else {
                    fuzz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    fuzz_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    fuzz_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2308 = fuzz_u002e_sroa_u002e_0_u002e_0_;
                let _e2310 = fuzz_u002e_sroa_u002e_5_u002e_0_;
                let _e2312 = fuzz_u002e_sroa_u002e_8_u002e_0_;
                if !((_e195 <= 0f)) {
                    let _e2314 = (_e811 * sqrt(_e818));
                    if !((_e201 <= 0f)) {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = (-(log(max(_e217, 0.000001f))) / _e201);
                        extinction_u002e_sroa_u002e_5_u002e_0_ = (-(log(max(_e223, 0.000001f))) / _e201);
                        extinction_u002e_sroa_u002e_8_u002e_0_ = (-(log(max(_e229, 0.000001f))) / _e201);
                    } else {
                        extinction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        extinction_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    }
                    let _e2334 = extinction_u002e_sroa_u002e_0_u002e_0_;
                    let _e2336 = extinction_u002e_sroa_u002e_5_u002e_0_;
                    let _e2338 = extinction_u002e_sroa_u002e_8_u002e_0_;
                    let _e2341 = pow(abs(_e886), 5f);
                    let _e2350 = (_e2314 * _e2314);
                    let _e2355 = ((_e2041 * (_e2350 + -1f)) + 1f);
                    let _e2361 = (1f - _e2350);
                    let _e2380 = ((1f - (_e810 + ((1f - _e810) * select(_e2341, -(_e2341), (_e886 < 0f))))) * ((_e2350 / (_e2355 * (_e2355 * 3.1415927f))) * (0.5f / max(((_e47 * sqrt(max((_e2350 + (_e2067 * _e2361)), 0.000001f))) + (_e1874 * sqrt(max((_e2350 + (_e632 * _e2361)), 0.000001f)))), 0.000001f))));
                    transmission_u002e_sroa_u002e_0_u002e_0_ = (((exp((_e201 * -(_e2334))) * _e2380) * _e217) * _e195);
                    transmission_u002e_sroa_u002e_5_u002e_0_ = (((exp((_e201 * -(_e2336))) * _e2380) * _e223) * _e195);
                    transmission_u002e_sroa_u002e_8_u002e_0_ = (((exp((_e201 * -(_e2338))) * _e2380) * _e229) * _e195);
                } else {
                    transmission_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    transmission_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    transmission_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2409 = transmission_u002e_sroa_u002e_0_u002e_0_;
                let _e2411 = transmission_u002e_sroa_u002e_5_u002e_0_;
                let _e2413 = transmission_u002e_sroa_u002e_8_u002e_0_;
                if !((_e255 <= 0f)) {
                    let _e2418 = length(vec3<f32>((_e824 - _e2113), (_e825 - _e2114), (_e826 - _e2115)));
                    let _e2420 = sqrt(3f);
                    let _e2443 = -(_e2418);
                    let _e2451 = (max(((clamp(((_e47 * _e1874) + (((_e636 + max((1f - _e2067), 0f)) - (_e2418 * _e2418)) * 0.5f)), -1f, 1f) * bitcast<f32>(_e272)) + 1f), 0f) * 0.31830987f);
                    subsurface_u002e_sroa_u002e_0_u002e_0_ = (((exp((((1f / max((_e261 * bitcast<f32>(_e266)), 0.000001f)) * _e2420) * _e2443)) * _e2451) * _e279) * _e255);
                    subsurface_u002e_sroa_u002e_5_u002e_0_ = (((exp((((1f / max((_e261 * bitcast<f32>(_e296)), 0.000001f)) * _e2420) * _e2443)) * _e2451) * _e285) * _e255);
                    subsurface_u002e_sroa_u002e_8_u002e_0_ = (((exp((((1f / max((_e261 * bitcast<f32>(_e302)), 0.000001f)) * _e2420) * _e2443)) * _e2451) * _e291) * _e255);
                } else {
                    subsurface_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    subsurface_u002e_sroa_u002e_5_u002e_0_ = 0f;
                    subsurface_u002e_sroa_u002e_8_u002e_0_ = 0f;
                }
                let _e2471 = subsurface_u002e_sroa_u002e_0_u002e_0_;
                let _e2473 = subsurface_u002e_sroa_u002e_5_u002e_0_;
                let _e2475 = subsurface_u002e_sroa_u002e_8_u002e_0_;
                lo_u002e_sroa_u002e_0_u002e_1_ = (_e920 + (_e1783 * (_e1874 * ((((_e787 * ((_e689 * ((((max(((_e1958 + (_e1970 * _e2001)) - ((_e1972 - (_e1972 * _e177)) * _e1994)), 0f) * _e111) * _e2049) * _e2087) * _e75)) + (_e689 * (((_e457 * _e829) * _e2157) * _e75)))) + _e2263) + (_e2308 + _e2409)) + _e2471))));
                lo_u002e_sroa_u002e_6_u002e_1_ = (_e918 + (_e1785 * (_e1874 * ((((_e789 * ((_e694 * ((((max(((_e1959 + (_e1974 * _e2001)) - ((_e1976 - (_e1976 * _e183)) * _e1994)), 0f) * _e111) * _e2049) * _e2087) * _e75)) + (_e694 * (((_e458 * _e829) * _e2157) * _e75)))) + _e2265) + (_e2310 + _e2411)) + _e2473))));
                lo_u002e_sroa_u002e_9_u002e_1_ = (_e916 + (_e1787 * (_e1874 * ((((_e791 * ((_e699 * ((((max(((_e1960 + (_e1978 * _e2001)) - ((_e1980 - (_e1980 * _e189)) * _e1994)), 0f) * _e111) * _e2049) * _e2087) * _e75)) + (_e699 * (((_e459 * _e829) * _e2157) * _e75)))) + _e2267) + (_e2312 + _e2413)) + _e2475))));
            } else {
                lo_u002e_sroa_u002e_0_u002e_1_ = _e920;
                lo_u002e_sroa_u002e_6_u002e_1_ = _e918;
                lo_u002e_sroa_u002e_9_u002e_1_ = _e916;
            }
            let _e2504 = lo_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_0_u002e_1_ = _e2504;
            let _e2507 = lo_u002e_sroa_u002e_6_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_6_u002e_1_ = _e2507;
            let _e2510 = lo_u002e_sroa_u002e_9_u002e_1_;
            out_u002e_lo_u002e_sroa_u002e_9_u002e_1_ = _e2510;
            let _e2513 = (_e914 + 1u);
            if (_e2513 == _e792) {
                lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2504;
                lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e2507;
                lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa = _e2510;
                break;
            } else {
                k_u002e_sroa_u002e_0_u002e_0_ = _e2513;
                lo_u002e_sroa_u002e_9_ = _e2510;
                lo_u002e_sroa_u002e_6_ = _e2507;
                lo_u002e_sroa_u002e_0_ = _e2504;
                continue;
            }
        }
    }
    let _e2529 = lo_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e2531 = lo_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
    let _e2533 = lo_u002e_sroa_u002e_9_u002e_0_u002e_lcssa;
    let _e2543 = uniform_struct_0_3_.f0_.x;
    let _e2547 = uniform_struct_0_3_.f0_.y;
    let _e2551 = uniform_struct_0_3_.f0_.z;
    if !((_e404 <= 0f)) {
        let _e2558 = ((_e453.x * bitcast<f32>(_e409)) * _e404);
        let _e2559 = ((_e453.y * bitcast<f32>(_e415)) * _e404);
        let _e2560 = ((_e453.z * bitcast<f32>(_e421)) * _e404);
        let _e2562 = (1f - _e47);
        let _e2565 = pow(abs(_e2562), 5f);
        let _e2575 = ((1f - _e339) + ((1f - select(_e2565, -(_e2565), (_e2562 < 0f))) * _e339));
        emission_u002e_sroa_u002e_0_u002e_1_ = (_e2558 + ((((_e2558 * _e362) * _e2575) - _e2558) * _e339));
        emission_u002e_sroa_u002e_7_u002e_1_ = (_e2559 + ((((_e2559 * _e368) * _e2575) - _e2559) * _e339));
        emission_u002e_sroa_u002e_10_u002e_1_ = (_e2560 + ((((_e2560 * _e374) * _e2575) - _e2560) * _e339));
    } else {
        emission_u002e_sroa_u002e_0_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_7_u002e_1_ = 0f;
        emission_u002e_sroa_u002e_10_u002e_1_ = 0f;
    }
    let _e2601 = emission_u002e_sroa_u002e_0_u002e_1_;
    let _e2603 = emission_u002e_sroa_u002e_7_u002e_1_;
    let _e2605 = emission_u002e_sroa_u002e_10_u002e_1_;
    let _e2610 = ((_e165 + -1f) / (_e165 + 1f));
    let _e2611 = (_e2610 * _e2610);
    let _e2619 = (dot(vec3<f32>(_e16, _e17, _e18), vec3<f32>(_e38, _e39, _e40)) * 2f);
    let _e2628 = uniform_struct_0_3_.f4_;
    let _e2633 = textureSampleLevel(tex_0_7_, sampler_0_10_, vec3<f32>(((_e16 * _e2619) - _e38), ((_e17 * _e2619) - _e39), ((_e18 * _e2619) - _e40)), (_e499 * _e2628));
    let _e2639 = textureSample(tex_0_8_, sampler_0_10_, vec3<f32>(_e16, _e17, _e18));
    let _e2645 = textureSample(tex_0_9_, sampler_0_10_, vec2<f32>(_e47, _e499));
    let _e2649 = (1f - _e460);
    let _e2655 = uniform_struct_0_3_.f3_;
    let _e2668 = max((1f - _e2645.y), 0f);
    let _e2692 = !((bitcast<f32>(_e437) >= 0.5f));
    let _e2693 = select(_e2601, (((_e2529 + (mix(_e457, (_e457 * _e111), _e460) * _e2543)) + _e2601) + (_e2655 * ((_e2633.x * ((mix(_e2611, _e707, _e460) * _e2645.x) + _e2645.y)) + (((_e457 * _e2649) * _e2639.x) * _e2668)))), _e2692);
    let _e2694 = select(_e2603, (((_e2531 + (mix(_e458, (_e458 * _e111), _e460) * _e2547)) + _e2603) + (_e2655 * ((_e2633.y * ((mix(_e2611, _e708, _e460) * _e2645.x) + _e2645.y)) + (((_e458 * _e2649) * _e2639.y) * _e2668)))), _e2692);
    let _e2695 = select(_e2605, (((_e2533 + (mix(_e459, (_e459 * _e111), _e460) * _e2551)) + _e2605) + (_e2655 * ((_e2633.z * ((mix(_e2611, _e709, _e460) * _e2645.x) + _e2645.y)) + (((_e459 * _e2649) * _e2639.z) * _e2668)))), _e2692);
    if ((_e2693 <= _e2693) && (0f <= 0f)) {
        if (abs(_e2693) < 100000000000000000000f) {
            _2_u002e_sroa_u002e_0_u002e_0_ = _e2693;
        } else {
            _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _2_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e2709 = _2_u002e_sroa_u002e_0_u002e_0_;
    if ((_e2694 <= _e2694) && (0f <= 0f)) {
        if (abs(_e2694) < 100000000000000000000f) {
            _3_u002e_sroa_u002e_0_u002e_0_ = _e2694;
        } else {
            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e2723 = _3_u002e_sroa_u002e_0_u002e_0_;
    if ((_e2695 <= _e2695) && (0f <= 0f)) {
        if (abs(_e2695) < 100000000000000000000f) {
            _4_u002e_sroa_u002e_0_u002e_0_ = _e2695;
            let _e2733 = _4_u002e_sroa_u002e_0_u002e_0_;
            fragment_out = vec4<f32>(_e2709, _e2723, _e2733, bitcast<f32>(_e427));
            let _e2738 = fragment_out;
            return _e2738;
        }
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    } else {
        _4_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e2744 = _4_u002e_sroa_u002e_0_u002e_0_;
    fragment_out = vec4<f32>(_e2709, _e2723, _e2744, bitcast<f32>(_e427));
    let _e2749 = fragment_out;
    return _e2749;
}
