struct UniformStruct3_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
    f4_: u32,
    f5_: u32,
    f6_: u32,
    f7_: u32,
}

@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct3_;
@group(0) @binding(1)
var<storage, read_write> atomic_storage_0_1_: array<atomic<u32>>;
@group(0) @binding(7)
var<storage> storage_0_7_: array<f32>;
@group(0) @binding(4)
var<storage, read_write> storage_0_4_: array<u32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_bp_sort_init(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var key_u002e_sroa_u002e_0_u002e_0_: u32;

    let _e4 = uniform_struct_0_0_.f6_;
    let _e9 = atomicAdd((&atomic_storage_0_1_[0u]), 0u);
    if (global_invocation_id.x < _e4) {
    } else {
        return;
    }
    if (global_invocation_id.x < _e9) {
        let _e13 = (global_invocation_id.x << 6u);
        let _e16 = storage_0_7_[_e13];
        let _e22 = storage_0_7_[(_e13 | 1u)];
        key_u002e_sroa_u002e_0_u002e_0_ = ((u32(_e16) << 16u) + u32(_e22));
    } else {
        key_u002e_sroa_u002e_0_u002e_0_ = 4294967295u;
    }
    let _e31 = key_u002e_sroa_u002e_0_u002e_0_;
    let _e33 = (global_invocation_id.x << 1u);
    storage_0_4_[_e33] = _e31;
    storage_0_4_[(_e33 | 1u)] = global_invocation_id.x;
    return;
}
