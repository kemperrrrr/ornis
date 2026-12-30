struct UniformStruct3_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
    f4_: u32,
    f5_: u32,
    f6_: u32,
    f7_: u32,
    f8_: u32,
    f9_: u32,
    f10_: u32,
    f11_: u32,
    f12_: u32,
    f13_: u32,
    f14_: u32,
    f15_: u32,
}

@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct3_;
@group(0) @binding(2)
var<storage> storage_0_2_: array<f32>;
@group(0) @binding(7)
var<storage, read_write> atomic_storage_0_7_: array<atomic<u32>>;
@group(0) @binding(3)
var<storage, read_write> storage_0_3_: array<u32>;
@group(0) @binding(1)
var<storage, read_write> atomic_storage_0_1_: array<atomic<u32>>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_bp_insert(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    let _e4 = uniform_struct_0_0_.f0_;
    if (global_invocation_id.x < _e4) {
    } else {
        return;
    }
    let _e8 = uniform_struct_0_0_.f3_;
    let _e12 = uniform_struct_0_0_.f4_;
    let _e16 = uniform_struct_0_0_.f5_;
    let _e20 = uniform_struct_0_0_.f10_;
    let _e21 = bitcast<f32>(_e20);
    let _e24 = uniform_struct_0_0_.f11_;
    let _e27 = uniform_struct_0_0_.f12_;
    let _e30 = uniform_struct_0_0_.f13_;
    let _e33 = uniform_struct_0_0_.f7_;
    let _e35 = (global_invocation_id.x * 24u);
    let _e38 = storage_0_2_[_e35];
    let _e43 = storage_0_2_[(_e35 | 1u)];
    let _e48 = storage_0_2_[(_e35 | 2u)];
    let _e79 = ((((u32(clamp(floor(((_e48 - bitcast<f32>(_e16)) / _e21)), 0f, f32((_e30 + 4294967295u)))) * _e27) + u32(clamp(floor(((_e43 - bitcast<f32>(_e12)) / _e21)), 0f, f32((_e27 + 4294967295u))))) * _e24) + u32(clamp(floor(((_e38 - bitcast<f32>(_e8)) / _e21)), 0f, f32((_e24 + 4294967295u)))));
    let _e83 = atomicAdd((&atomic_storage_0_7_[_e79]), 1u);
    if (_e83 < _e33) {
        storage_0_3_[((_e79 * _e33) + _e83)] = global_invocation_id.x;
    } else {
        let _e93 = atomicAdd((&atomic_storage_0_1_[2u]), 1u);
    }
    return;
}
