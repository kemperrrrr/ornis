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
var<storage> storage_0_3_: array<u32>;
@group(0) @binding(4)
var<storage, read_write> storage_0_4_: array<u32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_bp_candidates(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var c0_u002e_sroa_u002e_0_u002e_032_: u32;
    var coord_u002e_sroa_u002e_0_u002e_0_: f32;
    var s_u002e_sroa_u002e_0_u002e_030_: u32;

    let _e4 = uniform_struct_0_0_.f0_;
    if (global_invocation_id.x < _e4) {
    } else {
        return;
    }
    let _e10 = atomicAdd((&atomic_storage_0_1_[3u]), 0u);
    let _e15 = atomicAdd((&atomic_storage_0_1_[4u]), 0u);
    let _e16 = bitcast<f32>(_e15);
    let _e21 = atomicAdd((&atomic_storage_0_1_[5u]), 0u);
    let _e22 = bitcast<f32>(_e21);
    let _e27 = atomicAdd((&atomic_storage_0_1_[6u]), 0u);
    let _e30 = uniform_struct_0_0_.f4_;
    let _e33 = uniform_struct_0_0_.f5_;
    let _e35 = (global_invocation_id.x * 24u);
    let _e38 = storage_0_2_[_e35];
    let _e43 = storage_0_2_[(_e35 | 1u)];
    let _e48 = storage_0_2_[(_e35 | 2u)];
    let _e53 = storage_0_2_[(_e35 | 3u)];
    switch _e10 {
        case 0u: {
            coord_u002e_sroa_u002e_0_u002e_0_ = _e38;
        }
        case 1u: {
            coord_u002e_sroa_u002e_0_u002e_0_ = _e43;
        }
        default: {
            coord_u002e_sroa_u002e_0_u002e_0_ = _e48;
        }
    }
    let _e58 = coord_u002e_sroa_u002e_0_u002e_0_;
    let _e71 = (_e27 + 4294967295u);
    let _e72 = min(_e71, u32(floor((((((_e58 - _e53) + -0.025f) - _e22) - _e16) / _e22))));
    let _e77 = u32(floor((((((_e53 + _e58) + 0.025f) + _e22) - _e16) / _e22)));
    let _e78 = min(_e71, _e77);
    if (_e77 < _e72) {
        return;
    } else {
        c0_u002e_sroa_u002e_0_u002e_032_ = _e72;
    }
    loop {
        let _e82 = c0_u002e_sroa_u002e_0_u002e_032_;
        let _e88 = atomicAdd((&atomic_storage_0_1_[(_e82 + 16u)]), 0u);
        let _e89 = min(_e30, _e88);
        if (_e89 == 0u) {
        } else {
            s_u002e_sroa_u002e_0_u002e_030_ = 0u;
            loop {
                let _e96 = s_u002e_sroa_u002e_0_u002e_030_;
                let _e100 = storage_0_3_[(_e96 + (_e82 * _e30))];
                if (_e100 > global_invocation_id.x) {
                    let _e106 = atomicAdd((&atomic_storage_0_1_[1u]), 1u);
                    if (_e106 < _e33) {
                        let _e109 = (_e106 << 1u);
                        storage_0_4_[_e109] = global_invocation_id.x;
                        storage_0_4_[(_e109 | 1u)] = _e100;
                    } else {
                        let _e120 = atomicAdd((&atomic_storage_0_1_[2u]), 1u);
                    }
                }
                let _e122 = (_e96 + 1u);
                if (_e122 == _e89) {
                    break;
                } else {
                    s_u002e_sroa_u002e_0_u002e_030_ = _e122;
                    continue;
                }
            }
        }
        let _e127 = (_e82 + 1u);
        if ((_e82 == _e78) | (_e127 > _e78)) {
            break;
        } else {
            c0_u002e_sroa_u002e_0_u002e_032_ = _e127;
            continue;
        }
    }
    return;
}
