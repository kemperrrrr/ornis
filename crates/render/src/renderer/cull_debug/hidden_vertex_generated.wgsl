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

@group(0) @binding(2)
var<storage> storage_0_2_: array<u32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;

@vertex
fn vs_main_hidden(@builtin(instance_index) instance_index: u32, @location(0) in0_: vec3<f32>) -> VertexOut {
    var vertex_out: VertexOut;

    let _e4 = storage_0_2_[instance_index];
    let _e6 = (_e4 * 52u);
    let _e9 = storage_0_1_[_e6];
    let _e14 = storage_0_1_[(_e6 | 1u)];
    let _e19 = storage_0_1_[(_e6 | 2u)];
    let _e21 = length(vec3<f32>(_e9, _e14, _e19));
    let _e26 = storage_0_1_[(_e6 + 4u)];
    let _e31 = storage_0_1_[(_e6 + 5u)];
    let _e36 = storage_0_1_[(_e6 + 6u)];
    let _e38 = length(vec3<f32>(_e26, _e31, _e36));
    let _e40 = select(_e21, _e38, (_e38 > _e21));
    let _e45 = storage_0_1_[(_e6 + 8u)];
    let _e50 = storage_0_1_[(_e6 + 9u)];
    let _e55 = storage_0_1_[(_e6 + 10u)];
    let _e57 = length(vec3<f32>(_e45, _e50, _e55));
    let _e59 = select(_e40, _e57, (_e57 > _e40));
    let _e64 = storage_0_1_[(_e6 + 12u)];
    let _e67 = (_e64 + (in0_.x * _e59));
    let _e72 = storage_0_1_[(_e6 + 13u)];
    let _e75 = (_e72 + (_e59 * in0_.y));
    let _e80 = storage_0_1_[(_e6 + 14u)];
    let _e83 = (_e80 + (_e59 * in0_.z));
    let _e87 = uniform_struct_0_0_.f0_.x;
    let _e92 = uniform_struct_0_0_.f1_.x;
    let _e98 = uniform_struct_0_0_.f2_.x;
    let _e104 = uniform_struct_0_0_.f3_.x;
    let _e109 = uniform_struct_0_0_.f0_.y;
    let _e114 = uniform_struct_0_0_.f1_.y;
    let _e120 = uniform_struct_0_0_.f2_.y;
    let _e126 = uniform_struct_0_0_.f3_.y;
    let _e131 = uniform_struct_0_0_.f0_.z;
    let _e136 = uniform_struct_0_0_.f1_.z;
    let _e142 = uniform_struct_0_0_.f2_.z;
    let _e148 = uniform_struct_0_0_.f3_.z;
    let _e153 = uniform_struct_0_0_.f0_.w;
    let _e158 = uniform_struct_0_0_.f1_.w;
    let _e164 = uniform_struct_0_0_.f2_.w;
    let _e170 = uniform_struct_0_0_.f3_.w;
    vertex_out.position = vec4<f32>((_e104 + (((_e67 * _e87) + (_e75 * _e92)) + (_e83 * _e98))), (_e126 + (((_e67 * _e109) + (_e75 * _e114)) + (_e83 * _e120))), (_e148 + (((_e67 * _e131) + (_e75 * _e136)) + (_e83 * _e142))), (_e170 + (((_e67 * _e153) + (_e75 * _e158)) + (_e83 * _e164))));
    vertex_out.o0_ = vec4<f32>(1f, 0.2f, 1f, 1f);
    let _e183 = vertex_out;
    return _e183;
}
