struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) o0_: vec2<f32>,
    @location(1) o1_: vec4<f32>,
}

struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
}

@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;

@vertex
fn vs_main(@location(0) in0_: vec2<f32>, @location(1) in1_: vec2<f32>, @location(2) in2_: vec4<f32>) -> VertexOut {
    var vertex_out: VertexOut;

    let _e8 = uniform_struct_0_0_.f0_.x;
    let _e13 = uniform_struct_0_0_.f1_.x;
    let _e19 = uniform_struct_0_0_.f3_.x;
    let _e24 = uniform_struct_0_0_.f0_.y;
    let _e29 = uniform_struct_0_0_.f1_.y;
    let _e35 = uniform_struct_0_0_.f3_.y;
    let _e40 = uniform_struct_0_0_.f0_.z;
    let _e45 = uniform_struct_0_0_.f1_.z;
    let _e51 = uniform_struct_0_0_.f3_.z;
    let _e56 = uniform_struct_0_0_.f0_.w;
    let _e61 = uniform_struct_0_0_.f1_.w;
    let _e67 = uniform_struct_0_0_.f3_.w;
    vertex_out.position = vec4<f32>((_e19 + ((in0_.x * _e8) + (in0_.y * _e13))), (_e35 + ((in0_.x * _e24) + (in0_.y * _e29))), (_e51 + ((in0_.x * _e40) + (in0_.y * _e45))), (_e67 + ((in0_.x * _e56) + (in0_.y * _e61))));
    vertex_out.o0_ = vec2<f32>(in1_.x, in1_.y);
    vertex_out.o1_ = vec4<f32>(in2_.x, in2_.y, in2_.z, in2_.w);
    let _e85 = vertex_out;
    return _e85;
}
