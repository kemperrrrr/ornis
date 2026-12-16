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
fn vs_main(@location(0) in0_: vec3<f32>, @location(1) in1_: vec4<f32>) -> VertexOut {
    var vertex_out: VertexOut;

    let _e8 = uniform_struct_0_0_.f0_.x;
    let _e13 = uniform_struct_0_0_.f1_.x;
    let _e19 = uniform_struct_0_0_.f2_.x;
    let _e25 = uniform_struct_0_0_.f3_.x;
    let _e30 = uniform_struct_0_0_.f0_.y;
    let _e35 = uniform_struct_0_0_.f1_.y;
    let _e41 = uniform_struct_0_0_.f2_.y;
    let _e47 = uniform_struct_0_0_.f3_.y;
    let _e52 = uniform_struct_0_0_.f0_.z;
    let _e57 = uniform_struct_0_0_.f1_.z;
    let _e63 = uniform_struct_0_0_.f2_.z;
    let _e69 = uniform_struct_0_0_.f3_.z;
    let _e74 = uniform_struct_0_0_.f0_.w;
    let _e79 = uniform_struct_0_0_.f1_.w;
    let _e85 = uniform_struct_0_0_.f2_.w;
    let _e91 = uniform_struct_0_0_.f3_.w;
    vertex_out.position = vec4<f32>((_e25 + (((in0_.x * _e8) + (in0_.y * _e13)) + (in0_.z * _e19))), (_e47 + (((in0_.x * _e30) + (in0_.y * _e35)) + (in0_.z * _e41))), (_e69 + (((in0_.x * _e52) + (in0_.y * _e57)) + (in0_.z * _e63))), (_e91 + (((in0_.x * _e74) + (in0_.y * _e79)) + (in0_.z * _e85))));
    vertex_out.o0_ = vec4<f32>(in1_.x, in1_.y, in1_.z, in1_.w);
    let _e104 = vertex_out;
    return _e104;
}
