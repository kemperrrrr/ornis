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
@group(0) @binding(2)
var<storage> storage_0_2_: array<f32>;
@group(0) @binding(3)
var<storage, read_write> storage_0_3_: array<u32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_bp_insert(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var coord_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e4 = uniform_struct_0_0_.f0_;
    if (global_invocation_id.x < _e4) {
    } else {
        return;
    }
    let _e10 = atomicAdd((&atomic_storage_0_1_[3u]), 0u);
    let _e15 = atomicAdd((&atomic_storage_0_1_[4u]), 0u);
    let _e21 = atomicAdd((&atomic_storage_0_1_[5u]), 0u);
    let _e27 = atomicAdd((&atomic_storage_0_1_[6u]), 0u);
    let _e30 = uniform_struct_0_0_.f4_;
    let _e32 = (global_invocation_id.x * 24u);
    let _e35 = storage_0_2_[_e32];
    let _e40 = storage_0_2_[(_e32 | 1u)];
    let _e45 = storage_0_2_[(_e32 | 2u)];
    switch _e10 {
        case 0u: {
            coord_u002e_sroa_u002e_0_u002e_0_ = _e35;
        }
        case 1u: {
            coord_u002e_sroa_u002e_0_u002e_0_ = _e40;
        }
        default: {
            coord_u002e_sroa_u002e_0_u002e_0_ = _e45;
        }
    }
    let _e50 = coord_u002e_sroa_u002e_0_u002e_0_;
    let _e57 = min((_e27 + 4294967295u), u32(floor(((_e50 - bitcast<f32>(_e15)) / bitcast<f32>(_e21)))));
    let _e63 = atomicAdd((&atomic_storage_0_1_[(_e57 + 16u)]), 1u);
    if (_e63 < _e30) {
        storage_0_3_[((_e57 * _e30) + _e63)] = global_invocation_id.x;
    } else {
        let _e73 = atomicAdd((&atomic_storage_0_1_[2u]), 1u);
    }
    return;
}
