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
    var previous_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var vertex_out: VertexOut;

    let _e20 = (instance_index * 52u);
    let _e23 = storage_0_1_[_e20];
    let _e27 = (_e20 + 4u);
    let _e30 = storage_0_1_[_e27];
    let _e35 = (_e20 + 8u);
    let _e38 = storage_0_1_[_e35];
    let _e43 = (_e20 + 12u);
    let _e46 = storage_0_1_[_e43];
    let _e50 = (_e20 | 1u);
    let _e53 = storage_0_1_[_e50];
    let _e57 = (_e20 + 5u);
    let _e60 = storage_0_1_[_e57];
    let _e65 = (_e20 + 9u);
    let _e68 = storage_0_1_[_e65];
    let _e73 = (_e20 + 13u);
    let _e76 = storage_0_1_[_e73];
    let _e80 = (_e20 | 2u);
    let _e83 = storage_0_1_[_e80];
    let _e87 = (_e20 + 6u);
    let _e90 = storage_0_1_[_e87];
    let _e95 = (_e20 + 10u);
    let _e98 = storage_0_1_[_e95];
    let _e103 = (_e20 + 14u);
    let _e106 = storage_0_1_[_e103];
    vertex_out.o0_ = vec3<f32>(((((in0_.x * bitcast<f32>(_e23)) + (in0_.y * bitcast<f32>(_e30))) + (in0_.z * bitcast<f32>(_e38))) + bitcast<f32>(_e46)), ((((in0_.x * bitcast<f32>(_e53)) + (in0_.y * bitcast<f32>(_e60))) + (in0_.z * bitcast<f32>(_e68))) + bitcast<f32>(_e76)), ((((in0_.x * bitcast<f32>(_e83)) + (in0_.y * bitcast<f32>(_e90))) + (in0_.z * bitcast<f32>(_e98))) + bitcast<f32>(_e106)));
    let _e116 = storage_0_1_[(_e20 + 16u)];
    let _e123 = storage_0_1_[(_e20 + 20u)];
    let _e131 = storage_0_1_[(_e20 + 24u)];
    let _e139 = storage_0_1_[(_e20 + 28u)];
    let _e143 = ((((in1_.x * bitcast<f32>(_e116)) + (in1_.y * bitcast<f32>(_e123))) + (in1_.z * bitcast<f32>(_e131))) + (bitcast<f32>(_e139) * 0f));
    let _e148 = storage_0_1_[(_e20 + 17u)];
    let _e155 = storage_0_1_[(_e20 + 21u)];
    let _e163 = storage_0_1_[(_e20 + 25u)];
    let _e171 = storage_0_1_[(_e20 + 29u)];
    let _e175 = ((((in1_.x * bitcast<f32>(_e148)) + (in1_.y * bitcast<f32>(_e155))) + (in1_.z * bitcast<f32>(_e163))) + (bitcast<f32>(_e171) * 0f));
    let _e180 = storage_0_1_[(_e20 + 18u)];
    let _e187 = storage_0_1_[(_e20 + 22u)];
    let _e195 = storage_0_1_[(_e20 + 26u)];
    let _e203 = storage_0_1_[(_e20 + 30u)];
    let _e207 = ((((in1_.x * bitcast<f32>(_e180)) + (in1_.y * bitcast<f32>(_e187))) + (in1_.z * bitcast<f32>(_e195))) + (bitcast<f32>(_e203) * 0f));
    vertex_out.o1_ = vec3<f32>(normalize(vec3<f32>(_e143, _e175, _e207)).x, normalize(vec3<f32>(_e143, _e175, _e207)).y, normalize(vec3<f32>(_e143, _e175, _e207)).z);
    vertex_out.o2_ = vec2<f32>(in2_.x, in2_.y);
    let _e225 = storage_0_1_[_e20];
    let _e230 = storage_0_1_[_e27];
    let _e236 = storage_0_1_[_e35];
    let _e242 = storage_0_1_[_e43];
    let _e246 = ((((in3_.x * bitcast<f32>(_e225)) + (in3_.y * bitcast<f32>(_e230))) + (in3_.z * bitcast<f32>(_e236))) + (bitcast<f32>(_e242) * 0f));
    let _e249 = storage_0_1_[_e50];
    let _e254 = storage_0_1_[_e57];
    let _e260 = storage_0_1_[_e65];
    let _e266 = storage_0_1_[_e73];
    let _e270 = ((((in3_.x * bitcast<f32>(_e249)) + (in3_.y * bitcast<f32>(_e254))) + (in3_.z * bitcast<f32>(_e260))) + (bitcast<f32>(_e266) * 0f));
    let _e273 = storage_0_1_[_e80];
    let _e278 = storage_0_1_[_e87];
    let _e284 = storage_0_1_[_e95];
    let _e290 = storage_0_1_[_e103];
    let _e294 = ((((in3_.x * bitcast<f32>(_e273)) + (in3_.y * bitcast<f32>(_e278))) + (in3_.z * bitcast<f32>(_e284))) + (bitcast<f32>(_e290) * 0f));
    vertex_out.o3_ = vec3<f32>(normalize(vec3<f32>(_e246, _e270, _e294)).x, normalize(vec3<f32>(_e246, _e270, _e294)).y, normalize(vec3<f32>(_e246, _e270, _e294)).z);
    vertex_out.o6_ = vec2<f32>(in6_.x, in6_.y);
    let _e314 = storage_0_1_[(_e20 + 48u)];
    vertex_out.o4_ = _e314;
    let _e321 = storage_0_1_[(_e20 + 49u)];
    if (_e321 == 0u) {
        previous_w_u002e_sroa_u002e_0_u002e_0_ = 0f;
        let _e327 = previous_w_u002e_sroa_u002e_0_u002e_0_;
        let _e332 = storage_0_1_[(_e20 + 32u)];
        let _e339 = storage_0_1_[(_e20 + 36u)];
        let _e347 = storage_0_1_[(_e20 + 40u)];
        let _e355 = storage_0_1_[(_e20 + 44u)];
        let _e362 = storage_0_1_[(_e20 + 33u)];
        let _e369 = storage_0_1_[(_e20 + 37u)];
        let _e377 = storage_0_1_[(_e20 + 41u)];
        let _e385 = storage_0_1_[(_e20 + 45u)];
        let _e392 = storage_0_1_[(_e20 + 34u)];
        let _e399 = storage_0_1_[(_e20 + 38u)];
        let _e407 = storage_0_1_[(_e20 + 42u)];
        let _e415 = storage_0_1_[(_e20 + 46u)];
        vertex_out.o5_ = vec4<f32>(((((in0_.x * bitcast<f32>(_e332)) + (in0_.y * bitcast<f32>(_e339))) + (in0_.z * bitcast<f32>(_e347))) + bitcast<f32>(_e355)), ((((in0_.x * bitcast<f32>(_e362)) + (in0_.y * bitcast<f32>(_e369))) + (in0_.z * bitcast<f32>(_e377))) + bitcast<f32>(_e385)), ((((in0_.x * bitcast<f32>(_e392)) + (in0_.y * bitcast<f32>(_e399))) + (in0_.z * bitcast<f32>(_e407))) + bitcast<f32>(_e415)), _e327);
        let _e423 = storage_0_1_[_e20];
        let _e428 = storage_0_1_[_e27];
        let _e434 = storage_0_1_[_e35];
        let _e440 = storage_0_1_[_e43];
        let _e442 = ((((in0_.x * bitcast<f32>(_e423)) + (in0_.y * bitcast<f32>(_e428))) + (in0_.z * bitcast<f32>(_e434))) + bitcast<f32>(_e440));
        let _e445 = storage_0_1_[_e50];
        let _e450 = storage_0_1_[_e57];
        let _e456 = storage_0_1_[_e65];
        let _e462 = storage_0_1_[_e73];
        let _e464 = ((((in0_.x * bitcast<f32>(_e445)) + (in0_.y * bitcast<f32>(_e450))) + (in0_.z * bitcast<f32>(_e456))) + bitcast<f32>(_e462));
        let _e467 = storage_0_1_[_e80];
        let _e472 = storage_0_1_[_e87];
        let _e478 = storage_0_1_[_e95];
        let _e484 = storage_0_1_[_e103];
        let _e486 = ((((in0_.x * bitcast<f32>(_e467)) + (in0_.y * bitcast<f32>(_e472))) + (in0_.z * bitcast<f32>(_e478))) + bitcast<f32>(_e484));
        let _e490 = uniform_struct_0_0_.f0_.x;
        let _e495 = uniform_struct_0_0_.f1_.x;
        let _e501 = uniform_struct_0_0_.f2_.x;
        let _e507 = uniform_struct_0_0_.f3_.x;
        let _e512 = uniform_struct_0_0_.f0_.y;
        let _e517 = uniform_struct_0_0_.f1_.y;
        let _e523 = uniform_struct_0_0_.f2_.y;
        let _e529 = uniform_struct_0_0_.f3_.y;
        let _e534 = uniform_struct_0_0_.f0_.z;
        let _e539 = uniform_struct_0_0_.f1_.z;
        let _e545 = uniform_struct_0_0_.f2_.z;
        let _e551 = uniform_struct_0_0_.f3_.z;
        let _e556 = uniform_struct_0_0_.f0_.w;
        let _e561 = uniform_struct_0_0_.f1_.w;
        let _e567 = uniform_struct_0_0_.f2_.w;
        let _e573 = uniform_struct_0_0_.f3_.w;
        vertex_out.position = vec4<f32>((_e507 + (((_e442 * _e490) + (_e464 * _e495)) + (_e501 * _e486))), (_e529 + (((_e442 * _e512) + (_e464 * _e517)) + (_e486 * _e523))), (_e551 + (((_e442 * _e534) + (_e464 * _e539)) + (_e486 * _e545))), (_e573 + (((_e442 * _e556) + (_e464 * _e561)) + (_e486 * _e567))));
        let _e579 = vertex_out;
        return _e579;
    }
    let _e584 = storage_0_1_[(_e20 + 35u)];
    let _e591 = storage_0_1_[(_e20 + 39u)];
    let _e599 = storage_0_1_[(_e20 + 43u)];
    let _e607 = storage_0_1_[(_e20 + 47u)];
    previous_w_u002e_sroa_u002e_0_u002e_0_ = ((((in0_.x * bitcast<f32>(_e584)) + (in0_.y * bitcast<f32>(_e591))) + (in0_.z * bitcast<f32>(_e599))) + bitcast<f32>(_e607));
    let _e612 = previous_w_u002e_sroa_u002e_0_u002e_0_;
    let _e617 = storage_0_1_[(_e20 + 32u)];
    let _e624 = storage_0_1_[(_e20 + 36u)];
    let _e632 = storage_0_1_[(_e20 + 40u)];
    let _e640 = storage_0_1_[(_e20 + 44u)];
    let _e647 = storage_0_1_[(_e20 + 33u)];
    let _e654 = storage_0_1_[(_e20 + 37u)];
    let _e662 = storage_0_1_[(_e20 + 41u)];
    let _e670 = storage_0_1_[(_e20 + 45u)];
    let _e677 = storage_0_1_[(_e20 + 34u)];
    let _e684 = storage_0_1_[(_e20 + 38u)];
    let _e692 = storage_0_1_[(_e20 + 42u)];
    let _e700 = storage_0_1_[(_e20 + 46u)];
    vertex_out.o5_ = vec4<f32>(((((in0_.x * bitcast<f32>(_e617)) + (in0_.y * bitcast<f32>(_e624))) + (in0_.z * bitcast<f32>(_e632))) + bitcast<f32>(_e640)), ((((in0_.x * bitcast<f32>(_e647)) + (in0_.y * bitcast<f32>(_e654))) + (in0_.z * bitcast<f32>(_e662))) + bitcast<f32>(_e670)), ((((in0_.x * bitcast<f32>(_e677)) + (in0_.y * bitcast<f32>(_e684))) + (in0_.z * bitcast<f32>(_e692))) + bitcast<f32>(_e700)), _e612);
    let _e708 = storage_0_1_[_e20];
    let _e713 = storage_0_1_[_e27];
    let _e719 = storage_0_1_[_e35];
    let _e725 = storage_0_1_[_e43];
    let _e727 = ((((in0_.x * bitcast<f32>(_e708)) + (in0_.y * bitcast<f32>(_e713))) + (in0_.z * bitcast<f32>(_e719))) + bitcast<f32>(_e725));
    let _e730 = storage_0_1_[_e50];
    let _e735 = storage_0_1_[_e57];
    let _e741 = storage_0_1_[_e65];
    let _e747 = storage_0_1_[_e73];
    let _e749 = ((((in0_.x * bitcast<f32>(_e730)) + (in0_.y * bitcast<f32>(_e735))) + (in0_.z * bitcast<f32>(_e741))) + bitcast<f32>(_e747));
    let _e752 = storage_0_1_[_e80];
    let _e757 = storage_0_1_[_e87];
    let _e763 = storage_0_1_[_e95];
    let _e769 = storage_0_1_[_e103];
    let _e771 = ((((in0_.x * bitcast<f32>(_e752)) + (in0_.y * bitcast<f32>(_e757))) + (in0_.z * bitcast<f32>(_e763))) + bitcast<f32>(_e769));
    let _e775 = uniform_struct_0_0_.f0_.x;
    let _e780 = uniform_struct_0_0_.f1_.x;
    let _e786 = uniform_struct_0_0_.f2_.x;
    let _e792 = uniform_struct_0_0_.f3_.x;
    let _e797 = uniform_struct_0_0_.f0_.y;
    let _e802 = uniform_struct_0_0_.f1_.y;
    let _e808 = uniform_struct_0_0_.f2_.y;
    let _e814 = uniform_struct_0_0_.f3_.y;
    let _e819 = uniform_struct_0_0_.f0_.z;
    let _e824 = uniform_struct_0_0_.f1_.z;
    let _e830 = uniform_struct_0_0_.f2_.z;
    let _e836 = uniform_struct_0_0_.f3_.z;
    let _e841 = uniform_struct_0_0_.f0_.w;
    let _e846 = uniform_struct_0_0_.f1_.w;
    let _e852 = uniform_struct_0_0_.f2_.w;
    let _e858 = uniform_struct_0_0_.f3_.w;
    vertex_out.position = vec4<f32>((_e792 + (((_e727 * _e775) + (_e749 * _e780)) + (_e786 * _e771))), (_e814 + (((_e727 * _e797) + (_e749 * _e802)) + (_e771 * _e808))), (_e836 + (((_e727 * _e819) + (_e749 * _e824)) + (_e771 * _e830))), (_e858 + (((_e727 * _e841) + (_e749 * _e846)) + (_e771 * _e852))));
    let _e864 = vertex_out;
    return _e864;
}
