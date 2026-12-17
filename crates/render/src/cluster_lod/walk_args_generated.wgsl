struct UniformStruct1_ {
    f0_: vec4<f32>,
    f1_: f32,
    f2_: u32,
    f3_: u32,
    f4_: u32,
    f5_: u32,
    f6_: u32,
}

@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct1_;
@group(0) @binding(6)
var<storage> storage_0_6_: array<u32>;
@group(0) @binding(8)
var<storage, read_write> storage_0_8_: array<u32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_dag_walk_args(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    let _e4 = uniform_struct_0_0_.f4_;
    let _e7 = uniform_struct_0_0_.f6_;
    if (global_invocation_id.x == 0u) {
    } else {
        return;
    }
    let _e12 = storage_0_6_[_e7];
    if (_e4 == 0u) {
        return;
    } else {
        let _e24 = ((_e12 >> 6u) + select(0u, 1u, ((_e12 & 63u) != 0u)));
        let _e26 = (_e24 / _e4);
        let _e36 = (_e7 * 3u);
        storage_0_8_[_e36] = min(_e24, _e4);
        storage_0_8_[(_e36 + 1u)] = (_e26 + select(0u, 1u, ((_e24 - (_e26 * _e4)) != 0u)));
        storage_0_8_[(_e36 + 2u)] = 1u;
        return;
    }
}
