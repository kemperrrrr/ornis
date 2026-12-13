struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: u32,
    f5_: u32,
    f6_: u32,
    f7_: u32,
}

@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<u32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<u32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_hiz_args(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var groups_u002e_sroa_u002e_0_u002e_0_: u32;

    let _e4 = uniform_struct_0_0_.f7_;
    let _e6 = (global_invocation_id.x * 3u);
    if ((_e6 + 3u) > arrayLength((&storage_0_2_))) {
        return;
    }
    let _e14 = (_e4 + (global_invocation_id.x << 6u));
    if (_e14 < arrayLength((&storage_0_1_))) {
        let _e20 = storage_0_1_[_e14];
        groups_u002e_sroa_u002e_0_u002e_0_ = min(((_e20 >> 6u) + select(0u, 1u, ((_e20 & 63u) != 0u))), 65535u);
    } else {
        groups_u002e_sroa_u002e_0_u002e_0_ = 0u;
    }
    let _e37 = groups_u002e_sroa_u002e_0_u002e_0_;
    storage_0_2_[_e6] = _e37;
    storage_0_2_[(_e6 + 1u)] = 1u;
    storage_0_2_[(_e6 + 2u)] = 1u;
    return;
}
