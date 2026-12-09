struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: vec4<f32>,
    f5_: vec4<f32>,
    f6_: u32,
    f7_: vec4<f32>,
    f8_: vec4<f32>,
}

@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<u32>;
@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(3)
var<storage, read_write> atomic_storage_0_3_: array<atomic<u32>>;

@compute @workgroup_size(64, 1, 1)
fn cs_main(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    let _e7 = arrayLength((&storage_0_2_));
    let _e10 = uniform_struct_0_0_.f6_;
    if ((global_invocation_id.x >= (arrayLength((&storage_0_1_)) >> 2u)) | (global_invocation_id.x >= _e10)) {
        return;
    }
    let _e15 = (global_invocation_id.x << 2u);
    let _e18 = storage_0_1_[_e15];
    let _e23 = storage_0_1_[(_e15 | 1u)];
    let _e28 = storage_0_1_[(_e15 | 2u)];
    let _e33 = storage_0_1_[(_e15 | 3u)];
    if !((_e33 >= 0f)) {
        let _e41 = atomicAdd((&atomic_storage_0_3_[1u]), 1u);
        if (_e41 < _e7) {
        } else {
            return;
        }
        storage_0_2_[_e41] = global_invocation_id.x;
    } else {
        let _e47 = uniform_struct_0_0_.f0_;
        let _e51 = -(_e33);
        if (dot(vec4<f32>(_e18, _e23, _e28, 1f), _e47) < _e51) {
            return;
        }
        let _e55 = uniform_struct_0_0_.f1_;
        if (dot(vec4<f32>(_e18, _e23, _e28, 1f), _e55) < _e51) {
            return;
        }
        let _e62 = uniform_struct_0_0_.f2_;
        if (dot(vec4<f32>(_e18, _e23, _e28, 1f), _e62) < _e51) {
            return;
        }
        let _e69 = uniform_struct_0_0_.f3_;
        if (dot(vec4<f32>(_e18, _e23, _e28, 1f), _e69) < _e51) {
            return;
        }
        let _e76 = uniform_struct_0_0_.f4_;
        if (dot(vec4<f32>(_e18, _e23, _e28, 1f), _e76) < _e51) {
            return;
        }
        let _e83 = uniform_struct_0_0_.f5_;
        if (dot(vec4<f32>(_e18, _e23, _e28, 1f), _e83) < _e51) {
            return;
        }
        let _e91 = uniform_struct_0_0_.f7_.x;
        let _e92 = (_e18 - _e91);
        let _e96 = uniform_struct_0_0_.f7_.y;
        let _e97 = (_e23 - _e96);
        let _e101 = uniform_struct_0_0_.f7_.z;
        let _e102 = (_e28 - _e101);
        let _e107 = (((_e92 * _e92) + (_e97 * _e97)) + (_e102 * _e102));
        let _e111 = uniform_struct_0_0_.f8_.x;
        if (_e111 > 0f) {
            let _e114 = (_e33 + _e111);
            if (_e107 > (_e114 * _e114)) {
                return;
            }
            let _e120 = uniform_struct_0_0_.f8_.y;
            if (_e120 > 0f) {
                let _e123 = (_e33 * _e120);
                if (_e107 > (_e123 * _e123)) {
                    return;
                }
                let _e130 = atomicAdd((&atomic_storage_0_3_[1u]), 1u);
                if (_e130 < _e7) {
                } else {
                    return;
                }
                storage_0_2_[_e130] = global_invocation_id.x;
            } else {
                let _e138 = atomicAdd((&atomic_storage_0_3_[1u]), 1u);
                if (_e138 < _e7) {
                } else {
                    return;
                }
                storage_0_2_[_e138] = global_invocation_id.x;
            }
        } else {
            let _e145 = uniform_struct_0_0_.f8_.y;
            if (_e145 > 0f) {
                let _e148 = (_e33 * _e145);
                if (_e107 > (_e148 * _e148)) {
                    return;
                }
                let _e155 = atomicAdd((&atomic_storage_0_3_[1u]), 1u);
                if (_e155 < _e7) {
                } else {
                    return;
                }
                storage_0_2_[_e155] = global_invocation_id.x;
            } else {
                let _e163 = atomicAdd((&atomic_storage_0_3_[1u]), 1u);
                if (_e163 < _e7) {
                } else {
                    return;
                }
                storage_0_2_[_e163] = global_invocation_id.x;
            }
        }
    }
    return;
}
