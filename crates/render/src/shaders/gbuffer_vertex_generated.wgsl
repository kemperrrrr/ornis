struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) o0_: vec3<f32>,
    @location(1) o1_: vec3<f32>,
    @location(2) o2_: vec2<f32>,
    @location(3) o3_: vec3<f32>,
    @location(4) @interpolate(flat) o4_: u32,
    @location(5) o5_: vec4<f32>,
    @location(6) o6_: vec2<f32>,
}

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

@group(0) @binding(1) 
var<storage> storage_0_1_: array<u32>;
@group(0) @binding(0) 
var<uniform> uniform_struct_0_0_: UniformStruct0_;

@vertex 
fn vs_main(@builtin(instance_index) instance_index: u32, @location(0) in0_: vec3<f32>, @location(1) in1_: vec3<f32>, @location(2) in2_: vec2<f32>, @location(3) in3_: vec3<f32>, @location(6) in6_: vec2<f32>) -> VertexOut {
    var vertex_out: VertexOut;
    var previous_w_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e7 = (instance_index * 52u);
    let _e13 = storage_0_1_[_e7];
    let _e17 = (_e7 + 4u);
    let _e20 = storage_0_1_[_e17];
    let _e25 = (_e7 + 8u);
    let _e28 = storage_0_1_[_e25];
    let _e33 = (_e7 + 12u);
    let _e36 = storage_0_1_[_e33];
    let _e43 = (_e7 | 1u);
    let _e46 = storage_0_1_[_e43];
    let _e50 = (_e7 + 5u);
    let _e53 = storage_0_1_[_e50];
    let _e58 = (_e7 + 9u);
    let _e61 = storage_0_1_[_e58];
    let _e66 = (_e7 + 13u);
    let _e69 = storage_0_1_[_e66];
    let _e76 = (_e7 | 2u);
    let _e79 = storage_0_1_[_e76];
    let _e83 = (_e7 + 6u);
    let _e86 = storage_0_1_[_e83];
    let _e91 = (_e7 + 10u);
    let _e94 = storage_0_1_[_e91];
    let _e99 = (_e7 + 14u);
    let _e102 = storage_0_1_[_e99];
    vertex_out.o0_ = vec3<f32>(((((in0_.x * bitcast<f32>(_e13)) + (in0_.y * bitcast<f32>(_e20))) + (in0_.z * bitcast<f32>(_e28))) + bitcast<f32>(_e36)), ((((in0_.x * bitcast<f32>(_e46)) + (in0_.y * bitcast<f32>(_e53))) + (in0_.z * bitcast<f32>(_e61))) + bitcast<f32>(_e69)), ((((in0_.x * bitcast<f32>(_e79)) + (in0_.y * bitcast<f32>(_e86))) + (in0_.z * bitcast<f32>(_e94))) + bitcast<f32>(_e102)));
    let _e115 = storage_0_1_[(_e7 + 16u)];
    let _e122 = storage_0_1_[(_e7 + 20u)];
    let _e130 = storage_0_1_[(_e7 + 24u)];
    let _e138 = storage_0_1_[(_e7 + 28u)];
    let _e142 = ((((in1_.x * bitcast<f32>(_e115)) + (in1_.y * bitcast<f32>(_e122))) + (in1_.z * bitcast<f32>(_e130))) + (bitcast<f32>(_e138) * 0f));
    let _e150 = storage_0_1_[(_e7 + 17u)];
    let _e157 = storage_0_1_[(_e7 + 21u)];
    let _e165 = storage_0_1_[(_e7 + 25u)];
    let _e173 = storage_0_1_[(_e7 + 29u)];
    let _e177 = ((((in1_.x * bitcast<f32>(_e150)) + (in1_.y * bitcast<f32>(_e157))) + (in1_.z * bitcast<f32>(_e165))) + (bitcast<f32>(_e173) * 0f));
    let _e185 = storage_0_1_[(_e7 + 18u)];
    let _e192 = storage_0_1_[(_e7 + 22u)];
    let _e200 = storage_0_1_[(_e7 + 26u)];
    let _e208 = storage_0_1_[(_e7 + 30u)];
    let _e212 = ((((in1_.x * bitcast<f32>(_e185)) + (in1_.y * bitcast<f32>(_e192))) + (in1_.z * bitcast<f32>(_e200))) + (bitcast<f32>(_e208) * 0f));
    vertex_out.o1_ = vec3<f32>(normalize(vec3<f32>(_e142, _e177, _e212)).x, normalize(vec3<f32>(_e142, _e177, _e212)).y, normalize(vec3<f32>(_e142, _e177, _e212)).z);
    vertex_out.o2_ = vec2<f32>(in2_.x, in2_.y);
    let _e235 = storage_0_1_[_e7];
    let _e240 = storage_0_1_[_e17];
    let _e246 = storage_0_1_[_e25];
    let _e252 = storage_0_1_[_e33];
    let _e256 = ((((in3_.x * bitcast<f32>(_e235)) + (in3_.y * bitcast<f32>(_e240))) + (in3_.z * bitcast<f32>(_e246))) + (bitcast<f32>(_e252) * 0f));
    let _e262 = storage_0_1_[_e43];
    let _e267 = storage_0_1_[_e50];
    let _e273 = storage_0_1_[_e58];
    let _e279 = storage_0_1_[_e66];
    let _e283 = ((((in3_.x * bitcast<f32>(_e262)) + (in3_.y * bitcast<f32>(_e267))) + (in3_.z * bitcast<f32>(_e273))) + (bitcast<f32>(_e279) * 0f));
    let _e289 = storage_0_1_[_e76];
    let _e294 = storage_0_1_[_e83];
    let _e300 = storage_0_1_[_e91];
    let _e306 = storage_0_1_[_e99];
    let _e310 = ((((in3_.x * bitcast<f32>(_e289)) + (in3_.y * bitcast<f32>(_e294))) + (in3_.z * bitcast<f32>(_e300))) + (bitcast<f32>(_e306) * 0f));
    vertex_out.o3_ = vec3<f32>(normalize(vec3<f32>(_e256, _e283, _e310)).x, normalize(vec3<f32>(_e256, _e283, _e310)).y, normalize(vec3<f32>(_e256, _e283, _e310)).z);
    vertex_out.o6_ = vec2<f32>(in6_.x, in6_.y);
    let _e332 = storage_0_1_[(_e7 + 48u)];
    vertex_out.o4_ = _e332;
    let _e339 = storage_0_1_[(_e7 + 49u)];
    if (_e339 == 0u) {
        previous_w_u002e_sroa_u002e_0_u002e_0_ = 0f;
        let _e345 = previous_w_u002e_sroa_u002e_0_u002e_0_;
        let _e353 = storage_0_1_[(_e7 + 32u)];
        let _e360 = storage_0_1_[(_e7 + 36u)];
        let _e368 = storage_0_1_[(_e7 + 40u)];
        let _e376 = storage_0_1_[(_e7 + 44u)];
        let _e386 = storage_0_1_[(_e7 + 33u)];
        let _e393 = storage_0_1_[(_e7 + 37u)];
        let _e401 = storage_0_1_[(_e7 + 41u)];
        let _e409 = storage_0_1_[(_e7 + 45u)];
        let _e419 = storage_0_1_[(_e7 + 34u)];
        let _e426 = storage_0_1_[(_e7 + 38u)];
        let _e434 = storage_0_1_[(_e7 + 42u)];
        let _e442 = storage_0_1_[(_e7 + 46u)];
        vertex_out.o5_ = vec4<f32>(((((in0_.x * bitcast<f32>(_e353)) + (in0_.y * bitcast<f32>(_e360))) + (in0_.z * bitcast<f32>(_e368))) + bitcast<f32>(_e376)), ((((in0_.x * bitcast<f32>(_e386)) + (in0_.y * bitcast<f32>(_e393))) + (in0_.z * bitcast<f32>(_e401))) + bitcast<f32>(_e409)), ((((in0_.x * bitcast<f32>(_e419)) + (in0_.y * bitcast<f32>(_e426))) + (in0_.z * bitcast<f32>(_e434))) + bitcast<f32>(_e442)), _e345);
        let _e453 = storage_0_1_[_e7];
        let _e458 = storage_0_1_[_e17];
        let _e464 = storage_0_1_[_e25];
        let _e470 = storage_0_1_[_e33];
        let _e472 = ((((in0_.x * bitcast<f32>(_e453)) + (in0_.y * bitcast<f32>(_e458))) + (in0_.z * bitcast<f32>(_e464))) + bitcast<f32>(_e470));
        let _e478 = storage_0_1_[_e43];
        let _e483 = storage_0_1_[_e50];
        let _e489 = storage_0_1_[_e58];
        let _e495 = storage_0_1_[_e66];
        let _e497 = ((((in0_.x * bitcast<f32>(_e478)) + (in0_.y * bitcast<f32>(_e483))) + (in0_.z * bitcast<f32>(_e489))) + bitcast<f32>(_e495));
        let _e503 = storage_0_1_[_e76];
        let _e508 = storage_0_1_[_e83];
        let _e514 = storage_0_1_[_e91];
        let _e520 = storage_0_1_[_e99];
        let _e522 = ((((in0_.x * bitcast<f32>(_e503)) + (in0_.y * bitcast<f32>(_e508))) + (in0_.z * bitcast<f32>(_e514))) + bitcast<f32>(_e520));
        let _e526 = uniform_struct_0_0_.f0_.x;
        let _e531 = uniform_struct_0_0_.f1_.x;
        let _e537 = uniform_struct_0_0_.f2_.x;
        let _e543 = uniform_struct_0_0_.f3_.x;
        let _e548 = uniform_struct_0_0_.f0_.y;
        let _e553 = uniform_struct_0_0_.f1_.y;
        let _e559 = uniform_struct_0_0_.f2_.y;
        let _e565 = uniform_struct_0_0_.f3_.y;
        let _e570 = uniform_struct_0_0_.f0_.z;
        let _e575 = uniform_struct_0_0_.f1_.z;
        let _e581 = uniform_struct_0_0_.f2_.z;
        let _e587 = uniform_struct_0_0_.f3_.z;
        let _e592 = uniform_struct_0_0_.f0_.w;
        let _e597 = uniform_struct_0_0_.f1_.w;
        let _e603 = uniform_struct_0_0_.f2_.w;
        let _e609 = uniform_struct_0_0_.f3_.w;
        vertex_out.position = vec4<f32>((_e543 + (((_e472 * _e526) + (_e497 * _e531)) + (_e537 * _e522))), (_e565 + (((_e472 * _e548) + (_e497 * _e553)) + (_e522 * _e559))), (_e587 + (((_e472 * _e570) + (_e497 * _e575)) + (_e522 * _e581))), (_e609 + (((_e472 * _e592) + (_e497 * _e597)) + (_e522 * _e603))));
        let _e615 = vertex_out;
        return _e615;
    }
    let _e623 = storage_0_1_[(_e7 + 35u)];
    let _e630 = storage_0_1_[(_e7 + 39u)];
    let _e638 = storage_0_1_[(_e7 + 43u)];
    let _e646 = storage_0_1_[(_e7 + 47u)];
    previous_w_u002e_sroa_u002e_0_u002e_0_ = ((((in0_.x * bitcast<f32>(_e623)) + (in0_.y * bitcast<f32>(_e630))) + (in0_.z * bitcast<f32>(_e638))) + bitcast<f32>(_e646));
    let _e651 = previous_w_u002e_sroa_u002e_0_u002e_0_;
    let _e659 = storage_0_1_[(_e7 + 32u)];
    let _e666 = storage_0_1_[(_e7 + 36u)];
    let _e674 = storage_0_1_[(_e7 + 40u)];
    let _e682 = storage_0_1_[(_e7 + 44u)];
    let _e692 = storage_0_1_[(_e7 + 33u)];
    let _e699 = storage_0_1_[(_e7 + 37u)];
    let _e707 = storage_0_1_[(_e7 + 41u)];
    let _e715 = storage_0_1_[(_e7 + 45u)];
    let _e725 = storage_0_1_[(_e7 + 34u)];
    let _e732 = storage_0_1_[(_e7 + 38u)];
    let _e740 = storage_0_1_[(_e7 + 42u)];
    let _e748 = storage_0_1_[(_e7 + 46u)];
    vertex_out.o5_ = vec4<f32>(((((in0_.x * bitcast<f32>(_e659)) + (in0_.y * bitcast<f32>(_e666))) + (in0_.z * bitcast<f32>(_e674))) + bitcast<f32>(_e682)), ((((in0_.x * bitcast<f32>(_e692)) + (in0_.y * bitcast<f32>(_e699))) + (in0_.z * bitcast<f32>(_e707))) + bitcast<f32>(_e715)), ((((in0_.x * bitcast<f32>(_e725)) + (in0_.y * bitcast<f32>(_e732))) + (in0_.z * bitcast<f32>(_e740))) + bitcast<f32>(_e748)), _e651);
    let _e759 = storage_0_1_[_e7];
    let _e764 = storage_0_1_[_e17];
    let _e770 = storage_0_1_[_e25];
    let _e776 = storage_0_1_[_e33];
    let _e778 = ((((in0_.x * bitcast<f32>(_e759)) + (in0_.y * bitcast<f32>(_e764))) + (in0_.z * bitcast<f32>(_e770))) + bitcast<f32>(_e776));
    let _e784 = storage_0_1_[_e43];
    let _e789 = storage_0_1_[_e50];
    let _e795 = storage_0_1_[_e58];
    let _e801 = storage_0_1_[_e66];
    let _e803 = ((((in0_.x * bitcast<f32>(_e784)) + (in0_.y * bitcast<f32>(_e789))) + (in0_.z * bitcast<f32>(_e795))) + bitcast<f32>(_e801));
    let _e809 = storage_0_1_[_e76];
    let _e814 = storage_0_1_[_e83];
    let _e820 = storage_0_1_[_e91];
    let _e826 = storage_0_1_[_e99];
    let _e828 = ((((in0_.x * bitcast<f32>(_e809)) + (in0_.y * bitcast<f32>(_e814))) + (in0_.z * bitcast<f32>(_e820))) + bitcast<f32>(_e826));
    let _e832 = uniform_struct_0_0_.f0_.x;
    let _e837 = uniform_struct_0_0_.f1_.x;
    let _e843 = uniform_struct_0_0_.f2_.x;
    let _e849 = uniform_struct_0_0_.f3_.x;
    let _e854 = uniform_struct_0_0_.f0_.y;
    let _e859 = uniform_struct_0_0_.f1_.y;
    let _e865 = uniform_struct_0_0_.f2_.y;
    let _e871 = uniform_struct_0_0_.f3_.y;
    let _e876 = uniform_struct_0_0_.f0_.z;
    let _e881 = uniform_struct_0_0_.f1_.z;
    let _e887 = uniform_struct_0_0_.f2_.z;
    let _e893 = uniform_struct_0_0_.f3_.z;
    let _e898 = uniform_struct_0_0_.f0_.w;
    let _e903 = uniform_struct_0_0_.f1_.w;
    let _e909 = uniform_struct_0_0_.f2_.w;
    let _e915 = uniform_struct_0_0_.f3_.w;
    vertex_out.position = vec4<f32>((_e849 + (((_e778 * _e832) + (_e803 * _e837)) + (_e843 * _e828))), (_e871 + (((_e778 * _e854) + (_e803 * _e859)) + (_e828 * _e865))), (_e893 + (((_e778 * _e876) + (_e803 * _e881)) + (_e828 * _e887))), (_e915 + (((_e778 * _e898) + (_e803 * _e903)) + (_e828 * _e909))));
    let _e921 = vertex_out;
    return _e921;
}
