struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) o0_: vec4<f32>,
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
fn vs_main(@location(0) in0_: vec3<f32>, @location(1) in1_: vec4<f32>, @location(2) in2_: vec4<f32>) -> VertexOut {
    var vertex_out: VertexOut;

    let _e7 = (in1_.x + (in1_.w * in0_.x));
    let _e11 = (in1_.y + (in1_.w * in0_.y));
    let _e15 = (in1_.z + (in1_.w * in0_.z));
    let _e19 = uniform_struct_0_0_.f0_.x;
    let _e24 = uniform_struct_0_0_.f1_.x;
    let _e30 = uniform_struct_0_0_.f2_.x;
    let _e36 = uniform_struct_0_0_.f3_.x;
    let _e41 = uniform_struct_0_0_.f0_.y;
    let _e46 = uniform_struct_0_0_.f1_.y;
    let _e52 = uniform_struct_0_0_.f2_.y;
    let _e58 = uniform_struct_0_0_.f3_.y;
    let _e63 = uniform_struct_0_0_.f0_.z;
    let _e68 = uniform_struct_0_0_.f1_.z;
    let _e74 = uniform_struct_0_0_.f2_.z;
    let _e80 = uniform_struct_0_0_.f3_.z;
    let _e85 = uniform_struct_0_0_.f0_.w;
    let _e90 = uniform_struct_0_0_.f1_.w;
    let _e96 = uniform_struct_0_0_.f2_.w;
    let _e102 = uniform_struct_0_0_.f3_.w;
    vertex_out.position = vec4<f32>((_e36 + (((_e7 * _e19) + (_e11 * _e24)) + (_e15 * _e30))), (_e58 + (((_e7 * _e41) + (_e11 * _e46)) + (_e15 * _e52))), (_e80 + (((_e7 * _e63) + (_e11 * _e68)) + (_e15 * _e74))), (_e102 + (((_e7 * _e85) + (_e11 * _e90)) + (_e15 * _e96))));
    vertex_out.o0_ = vec4<f32>(in2_.x, in2_.y, in2_.z, in2_.w);
    let _e115 = vertex_out;
    return _e115;
}
