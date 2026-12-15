struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: f32,
    f2_: u32,
    f3_: u32,
    f4_: u32,
}

@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(2)
var<storage> storage_0_2_: array<f32>;
@group(0) @binding(3)
var<storage, read_write> storage_0_3_: array<u32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_cluster_lod(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var u002e_sink: u32;

    let _e5 = uniform_struct_0_0_.f0_.x;
    let _e9 = uniform_struct_0_0_.f0_.y;
    let _e13 = uniform_struct_0_0_.f0_.z;
    let _e16 = uniform_struct_0_0_.f1_;
    let _e19 = uniform_struct_0_0_.f2_;
    let _e22 = uniform_struct_0_0_.f3_;
    let _e25 = uniform_struct_0_0_.f4_;
    if ((global_invocation_id.x >= _e22) | (global_invocation_id.y >= _e25)) {
        return;
    }
    let _e33 = (global_invocation_id.y * 52u);
    let _e36 = storage_0_1_[_e33];
    let _e41 = storage_0_1_[(_e33 | 1u)];
    let _e46 = storage_0_1_[(_e33 | 2u)];
    let _e51 = storage_0_1_[(_e33 + 4u)];
    let _e56 = storage_0_1_[(_e33 + 5u)];
    let _e61 = storage_0_1_[(_e33 + 6u)];
    let _e66 = storage_0_1_[(_e33 + 8u)];
    let _e71 = storage_0_1_[(_e33 + 9u)];
    let _e76 = storage_0_1_[(_e33 + 10u)];
    let _e81 = storage_0_1_[(_e33 + 12u)];
    let _e86 = storage_0_1_[(_e33 + 13u)];
    let _e91 = storage_0_1_[(_e33 + 14u)];
    let _e96 = (((_e36 * _e36) + (_e41 * _e41)) + (_e46 * _e46));
    let _e101 = (((_e51 * _e51) + (_e56 * _e56)) + (_e61 * _e61));
    let _e103 = select(_e96, _e101, (_e101 > _e96));
    let _e108 = (((_e66 * _e66) + (_e71 * _e71)) + (_e76 * _e76));
    let _e111 = sqrt(select(_e103, _e108, (_e108 > _e103)));
    let _e114 = ((_e19 + global_invocation_id.x) * 12u);
    let _e117 = storage_0_2_[_e114];
    let _e122 = storage_0_2_[(_e114 | 1u)];
    let _e127 = storage_0_2_[(_e114 | 2u)];
    let _e132 = storage_0_2_[(_e114 | 3u)];
    let _e137 = storage_0_2_[(_e114 + 8u)];
    let _e142 = storage_0_2_[(_e114 + 4u)];
    let _e147 = storage_0_2_[(_e114 + 5u)];
    let _e152 = storage_0_2_[(_e114 + 6u)];
    let _e157 = storage_0_2_[(_e114 + 7u)];
    let _e162 = storage_0_2_[(_e114 + 9u)];
    if (_e137 < 0f) {
        u002e_sink = 0u;
    } else {
        if (_e137 > 0f) {
            let _e175 = ((_e81 + (((_e36 * _e117) + (_e51 * _e122)) + (_e66 * _e127))) - _e5);
            let _e182 = ((_e86 + (((_e41 * _e117) + (_e56 * _e122)) + (_e71 * _e127))) - _e9);
            let _e189 = ((_e91 + (((_e46 * _e117) + (_e61 * _e122)) + (_e76 * _e127))) - _e13);
            if ((_e16 * (_e111 * _e137)) > (sqrt(((_e189 * _e189) + ((_e175 * _e175) + (_e182 * _e182)))) - (_e111 * _e132))) {
                u002e_sink = 0u;
            } else {
                if (_e162 < 0f) {
                    u002e_sink = 1u;
                } else {
                    if (_e162 > 0f) {
                        let _e215 = ((_e81 + (((_e36 * _e142) + (_e51 * _e147)) + (_e66 * _e152))) - _e5);
                        let _e222 = ((_e86 + (((_e41 * _e142) + (_e56 * _e147)) + (_e71 * _e152))) - _e9);
                        let _e229 = ((_e91 + (((_e46 * _e142) + (_e61 * _e147)) + (_e76 * _e152))) - _e13);
                        if ((_e16 * (_e111 * _e162)) > (sqrt(((_e229 * _e229) + ((_e215 * _e215) + (_e222 * _e222)))) - (_e111 * _e157))) {
                            u002e_sink = 1u;
                        } else {
                            u002e_sink = 0u;
                        }
                    } else {
                        u002e_sink = 0u;
                    }
                }
            }
        } else {
            if (_e162 < 0f) {
                u002e_sink = 1u;
            } else {
                if (_e162 > 0f) {
                    let _e259 = ((_e81 + (((_e36 * _e142) + (_e51 * _e147)) + (_e66 * _e152))) - _e5);
                    let _e266 = ((_e86 + (((_e41 * _e142) + (_e56 * _e147)) + (_e71 * _e152))) - _e9);
                    let _e273 = ((_e91 + (((_e46 * _e142) + (_e61 * _e147)) + (_e76 * _e152))) - _e13);
                    if ((_e16 * (_e111 * _e162)) > (sqrt(((_e273 * _e273) + ((_e259 * _e259) + (_e266 * _e266)))) - (_e111 * _e157))) {
                        u002e_sink = 1u;
                    } else {
                        u002e_sink = 0u;
                    }
                } else {
                    u002e_sink = 0u;
                }
            }
        }
    }
    let _e292 = u002e_sink;
    storage_0_3_[((global_invocation_id.y * _e22) + global_invocation_id.x)] = _e292;
    return;
}
