struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: vec4<f32>,
    f5_: vec4<f32>,
    f6_: u32,
    f7_: u32,
    f8_: u32,
    f9_: vec4<f32>,
    f10_: vec4<f32>,
    f11_: vec4<f32>,
    f12_: vec4<f32>,
}

@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<u32>;
@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(4)
var<storage, read_write> storage_0_4_: array<u32>;
var<private> opaque_zero: u32 = 0u;
@group(0) @binding(3)
var<storage, read_write> atomic_storage_0_3_: array<atomic<u32>>;

@compute @workgroup_size(64, 1, 1)
fn cs_main(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var level_u002e_sroa_u002e_0_u002e_0_: u32;
    var level_u002e_sroa_u002e_0_u002e_1_: u32;

    let _e7 = arrayLength((&storage_0_2_));
    let _e10 = uniform_struct_0_0_.f7_;
    let _e13 = uniform_struct_0_0_.f8_;
    let _e16 = uniform_struct_0_0_.f6_;
    if ((global_invocation_id.x >= (arrayLength((&storage_0_1_)) / 52u)) | (global_invocation_id.x >= _e16)) {
        return;
    }
    let _e21 = (global_invocation_id.x * 52u);
    let _e26 = storage_0_1_[(_e21 + 12u)];
    let _e31 = storage_0_1_[(_e21 + 13u)];
    let _e34 = storage_0_1_[_e21];
    let _e40 = storage_0_1_[(_e21 | 1u)];
    let _e47 = storage_0_1_[(_e21 | 2u)];
    let _e54 = storage_0_1_[(_e21 | 3u)];
    let _e57 = sqrt(((((_e34 * _e34) + (_e40 * _e40)) + (_e47 * _e47)) + (_e54 * _e54)));
    let _e62 = storage_0_1_[(_e21 + 4u)];
    let _e68 = storage_0_1_[(_e21 + 5u)];
    let _e75 = storage_0_1_[(_e21 + 6u)];
    let _e82 = storage_0_1_[(_e21 + 7u)];
    let _e85 = sqrt(((((_e62 * _e62) + (_e68 * _e68)) + (_e75 * _e75)) + (_e82 * _e82)));
    let _e89 = select(_e85, _e57, (_e57 > _e85));
    let _e92 = storage_0_1_[(_e21 + 8u)];
    let _e98 = storage_0_1_[(_e21 + 9u)];
    let _e105 = storage_0_1_[(_e21 + 10u)];
    let _e112 = storage_0_1_[(_e21 + 11u)];
    let _e115 = sqrt(((((_e92 * _e92) + (_e98 * _e98)) + (_e105 * _e105)) + (_e112 * _e112)));
    let _e117 = select(_e115, _e89, (_e89 > _e115));
    let _e122 = storage_0_1_[(_e21 + 14u)];
    let _e124 = (_e117 >= 0f);
    if _e124 {
        let _e127 = uniform_struct_0_0_.f0_;
        let _e131 = -(_e117);
        if (dot(vec4<f32>(_e26, _e31, _e122, 1f), _e127) < _e131) {
            return;
        }
        let _e135 = uniform_struct_0_0_.f1_;
        if (dot(vec4<f32>(_e26, _e31, _e122, 1f), _e135) < _e131) {
            return;
        }
        let _e142 = uniform_struct_0_0_.f2_;
        if (dot(vec4<f32>(_e26, _e31, _e122, 1f), _e142) < _e131) {
            return;
        }
        let _e149 = uniform_struct_0_0_.f3_;
        if (dot(vec4<f32>(_e26, _e31, _e122, 1f), _e149) < _e131) {
            return;
        }
        let _e156 = uniform_struct_0_0_.f4_;
        if (dot(vec4<f32>(_e26, _e31, _e122, 1f), _e156) < _e131) {
            return;
        }
        let _e163 = uniform_struct_0_0_.f5_;
        if (dot(vec4<f32>(_e26, _e31, _e122, 1f), _e163) < _e131) {
            return;
        }
        let _e171 = uniform_struct_0_0_.f9_.x;
        let _e172 = (_e26 - _e171);
        let _e176 = uniform_struct_0_0_.f9_.y;
        let _e177 = (_e31 - _e176);
        let _e181 = uniform_struct_0_0_.f9_.z;
        let _e182 = (_e122 - _e181);
        let _e187 = (((_e172 * _e172) + (_e177 * _e177)) + (_e182 * _e182));
        let _e191 = uniform_struct_0_0_.f10_.x;
        if (_e191 > 0f) {
            let _e194 = (_e117 + _e191);
            if (_e187 > (_e194 * _e194)) {
                return;
            }
            let _e200 = uniform_struct_0_0_.f10_.y;
            if (_e200 > 0f) {
                let _e203 = (_e117 * _e200);
                if (_e187 > (_e203 * _e203)) {
                    return;
                }
                if (_e10 > 1u) {
                    if (global_invocation_id.x < arrayLength((&storage_0_4_))) {
                        let _e213 = storage_0_4_[global_invocation_id.x];
                        let _e217 = uniform_struct_0_0_.f9_.x;
                        let _e218 = (_e26 - _e217);
                        let _e222 = uniform_struct_0_0_.f9_.y;
                        let _e223 = (_e31 - _e222);
                        let _e227 = uniform_struct_0_0_.f9_.z;
                        let _e228 = (_e122 - _e227);
                        let _e233 = (((_e218 * _e218) + (_e223 * _e223)) + (_e228 * _e228));
                        let _e235 = opaque_zero;
                        let _e238 = bitcast<f32>((_e235 ^ 2139095040u));
                        if (_e124 & ((_e233 < _e238) | (_e233 > _e238))) {
                            let _e246 = uniform_struct_0_0_.f11_.x;
                            let _e250 = uniform_struct_0_0_.f12_.x;
                            let _e254 = (_e117 * select(_e246, _e250, (_e213 == 0u)));
                            let _e256 = (_e233 > (_e254 * _e254));
                            let _e263 = uniform_struct_0_0_.f11_.y;
                            let _e267 = uniform_struct_0_0_.f12_.y;
                            let _e271 = (_e117 * select(_e267, _e263, (_e213 > 1u)));
                            let _e277 = select(select(0u, 1u, _e256), select(1u, 2u, _e256), (_e233 > (_e271 * _e271)));
                            let _e281 = uniform_struct_0_0_.f11_.z;
                            let _e285 = uniform_struct_0_0_.f12_.z;
                            let _e289 = (_e117 * select(_e285, _e281, (_e213 > 2u)));
                            if (_e233 > (_e289 * _e289)) {
                                level_u002e_sroa_u002e_0_u002e_1_ = (_e277 + 1u);
                            } else {
                                level_u002e_sroa_u002e_0_u002e_1_ = _e277;
                            }
                        } else {
                            level_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        }
                        let _e299 = level_u002e_sroa_u002e_0_u002e_1_;
                        let _e303 = select((_e10 + 4294967295u), _e299, (_e299 < _e10));
                        storage_0_4_[global_invocation_id.x] = _e303;
                        level_u002e_sroa_u002e_0_u002e_0_ = _e303;
                    } else {
                        level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    }
                } else {
                    level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                }
                let _e312 = level_u002e_sroa_u002e_0_u002e_0_;
                let _e320 = atomicAdd((&atomic_storage_0_3_[((_e312 << 6u) | 1u)]), 1u);
                if (_e320 < _e13) {
                } else {
                    return;
                }
                let _e323 = ((_e312 * _e13) + _e320);
                if (_e323 < _e7) {
                } else {
                    return;
                }
                storage_0_2_[_e323] = global_invocation_id.x;
            } else {
                if (_e10 > 1u) {
                    if (global_invocation_id.x < arrayLength((&storage_0_4_))) {
                        let _e334 = storage_0_4_[global_invocation_id.x];
                        let _e338 = uniform_struct_0_0_.f9_.x;
                        let _e339 = (_e26 - _e338);
                        let _e343 = uniform_struct_0_0_.f9_.y;
                        let _e344 = (_e31 - _e343);
                        let _e348 = uniform_struct_0_0_.f9_.z;
                        let _e349 = (_e122 - _e348);
                        let _e354 = (((_e339 * _e339) + (_e344 * _e344)) + (_e349 * _e349));
                        let _e356 = opaque_zero;
                        let _e359 = bitcast<f32>((_e356 ^ 2139095040u));
                        if (_e124 & ((_e354 < _e359) | (_e354 > _e359))) {
                            let _e367 = uniform_struct_0_0_.f11_.x;
                            let _e371 = uniform_struct_0_0_.f12_.x;
                            let _e375 = (_e117 * select(_e367, _e371, (_e334 == 0u)));
                            let _e377 = (_e354 > (_e375 * _e375));
                            let _e384 = uniform_struct_0_0_.f11_.y;
                            let _e388 = uniform_struct_0_0_.f12_.y;
                            let _e392 = (_e117 * select(_e388, _e384, (_e334 > 1u)));
                            let _e398 = select(select(0u, 1u, _e377), select(1u, 2u, _e377), (_e354 > (_e392 * _e392)));
                            let _e402 = uniform_struct_0_0_.f11_.z;
                            let _e406 = uniform_struct_0_0_.f12_.z;
                            let _e410 = (_e117 * select(_e406, _e402, (_e334 > 2u)));
                            if (_e354 > (_e410 * _e410)) {
                                level_u002e_sroa_u002e_0_u002e_1_ = (_e398 + 1u);
                            } else {
                                level_u002e_sroa_u002e_0_u002e_1_ = _e398;
                            }
                        } else {
                            level_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        }
                        let _e420 = level_u002e_sroa_u002e_0_u002e_1_;
                        let _e424 = select((_e10 + 4294967295u), _e420, (_e420 < _e10));
                        storage_0_4_[global_invocation_id.x] = _e424;
                        level_u002e_sroa_u002e_0_u002e_0_ = _e424;
                    } else {
                        level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    }
                } else {
                    level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                }
                let _e433 = level_u002e_sroa_u002e_0_u002e_0_;
                let _e441 = atomicAdd((&atomic_storage_0_3_[((_e433 << 6u) | 1u)]), 1u);
                if (_e441 < _e13) {
                } else {
                    return;
                }
                let _e444 = ((_e433 * _e13) + _e441);
                if (_e444 < _e7) {
                } else {
                    return;
                }
                storage_0_2_[_e444] = global_invocation_id.x;
            }
        } else {
            let _e451 = uniform_struct_0_0_.f10_.y;
            if (_e451 > 0f) {
                let _e454 = (_e117 * _e451);
                if (_e187 > (_e454 * _e454)) {
                    return;
                }
                if (_e10 > 1u) {
                    if (global_invocation_id.x < arrayLength((&storage_0_4_))) {
                        let _e464 = storage_0_4_[global_invocation_id.x];
                        let _e468 = uniform_struct_0_0_.f9_.x;
                        let _e469 = (_e26 - _e468);
                        let _e473 = uniform_struct_0_0_.f9_.y;
                        let _e474 = (_e31 - _e473);
                        let _e478 = uniform_struct_0_0_.f9_.z;
                        let _e479 = (_e122 - _e478);
                        let _e484 = (((_e469 * _e469) + (_e474 * _e474)) + (_e479 * _e479));
                        let _e486 = opaque_zero;
                        let _e489 = bitcast<f32>((_e486 ^ 2139095040u));
                        if (_e124 & ((_e484 < _e489) | (_e484 > _e489))) {
                            let _e497 = uniform_struct_0_0_.f11_.x;
                            let _e501 = uniform_struct_0_0_.f12_.x;
                            let _e505 = (_e117 * select(_e497, _e501, (_e464 == 0u)));
                            let _e507 = (_e484 > (_e505 * _e505));
                            let _e514 = uniform_struct_0_0_.f11_.y;
                            let _e518 = uniform_struct_0_0_.f12_.y;
                            let _e522 = (_e117 * select(_e518, _e514, (_e464 > 1u)));
                            let _e528 = select(select(0u, 1u, _e507), select(1u, 2u, _e507), (_e484 > (_e522 * _e522)));
                            let _e532 = uniform_struct_0_0_.f11_.z;
                            let _e536 = uniform_struct_0_0_.f12_.z;
                            let _e540 = (_e117 * select(_e536, _e532, (_e464 > 2u)));
                            if (_e484 > (_e540 * _e540)) {
                                level_u002e_sroa_u002e_0_u002e_1_ = (_e528 + 1u);
                            } else {
                                level_u002e_sroa_u002e_0_u002e_1_ = _e528;
                            }
                        } else {
                            level_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        }
                        let _e550 = level_u002e_sroa_u002e_0_u002e_1_;
                        let _e554 = select((_e10 + 4294967295u), _e550, (_e550 < _e10));
                        storage_0_4_[global_invocation_id.x] = _e554;
                        level_u002e_sroa_u002e_0_u002e_0_ = _e554;
                    } else {
                        level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    }
                } else {
                    level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                }
                let _e563 = level_u002e_sroa_u002e_0_u002e_0_;
                let _e571 = atomicAdd((&atomic_storage_0_3_[((_e563 << 6u) | 1u)]), 1u);
                if (_e571 < _e13) {
                } else {
                    return;
                }
                let _e574 = ((_e563 * _e13) + _e571);
                if (_e574 < _e7) {
                } else {
                    return;
                }
                storage_0_2_[_e574] = global_invocation_id.x;
            } else {
                if (_e10 > 1u) {
                    if (global_invocation_id.x < arrayLength((&storage_0_4_))) {
                        let _e585 = storage_0_4_[global_invocation_id.x];
                        let _e589 = uniform_struct_0_0_.f9_.x;
                        let _e590 = (_e26 - _e589);
                        let _e594 = uniform_struct_0_0_.f9_.y;
                        let _e595 = (_e31 - _e594);
                        let _e599 = uniform_struct_0_0_.f9_.z;
                        let _e600 = (_e122 - _e599);
                        let _e605 = (((_e590 * _e590) + (_e595 * _e595)) + (_e600 * _e600));
                        let _e607 = opaque_zero;
                        let _e610 = bitcast<f32>((_e607 ^ 2139095040u));
                        if (_e124 & ((_e605 < _e610) | (_e605 > _e610))) {
                            let _e618 = uniform_struct_0_0_.f11_.x;
                            let _e622 = uniform_struct_0_0_.f12_.x;
                            let _e626 = (_e117 * select(_e618, _e622, (_e585 == 0u)));
                            let _e628 = (_e605 > (_e626 * _e626));
                            let _e635 = uniform_struct_0_0_.f11_.y;
                            let _e639 = uniform_struct_0_0_.f12_.y;
                            let _e643 = (_e117 * select(_e639, _e635, (_e585 > 1u)));
                            let _e649 = select(select(0u, 1u, _e628), select(1u, 2u, _e628), (_e605 > (_e643 * _e643)));
                            let _e653 = uniform_struct_0_0_.f11_.z;
                            let _e657 = uniform_struct_0_0_.f12_.z;
                            let _e661 = (_e117 * select(_e657, _e653, (_e585 > 2u)));
                            if (_e605 > (_e661 * _e661)) {
                                level_u002e_sroa_u002e_0_u002e_1_ = (_e649 + 1u);
                            } else {
                                level_u002e_sroa_u002e_0_u002e_1_ = _e649;
                            }
                        } else {
                            level_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        }
                        let _e671 = level_u002e_sroa_u002e_0_u002e_1_;
                        let _e675 = select((_e10 + 4294967295u), _e671, (_e671 < _e10));
                        storage_0_4_[global_invocation_id.x] = _e675;
                        level_u002e_sroa_u002e_0_u002e_0_ = _e675;
                    } else {
                        level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    }
                } else {
                    level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                }
                let _e684 = level_u002e_sroa_u002e_0_u002e_0_;
                let _e692 = atomicAdd((&atomic_storage_0_3_[((_e684 << 6u) | 1u)]), 1u);
                if (_e692 < _e13) {
                } else {
                    return;
                }
                let _e695 = ((_e684 * _e13) + _e692);
                if (_e695 < _e7) {
                } else {
                    return;
                }
                storage_0_2_[_e695] = global_invocation_id.x;
            }
        }
    } else {
        if (_e10 > 1u) {
            if (global_invocation_id.x < arrayLength((&storage_0_4_))) {
                let _e706 = storage_0_4_[global_invocation_id.x];
                let _e710 = uniform_struct_0_0_.f9_.x;
                let _e711 = (_e26 - _e710);
                let _e715 = uniform_struct_0_0_.f9_.y;
                let _e716 = (_e31 - _e715);
                let _e720 = uniform_struct_0_0_.f9_.z;
                let _e721 = (_e122 - _e720);
                let _e726 = (((_e711 * _e711) + (_e716 * _e716)) + (_e721 * _e721));
                let _e728 = opaque_zero;
                let _e731 = bitcast<f32>((_e728 ^ 2139095040u));
                if (_e124 & ((_e726 < _e731) | (_e726 > _e731))) {
                    let _e739 = uniform_struct_0_0_.f11_.x;
                    let _e743 = uniform_struct_0_0_.f12_.x;
                    let _e747 = (_e117 * select(_e739, _e743, (_e706 == 0u)));
                    let _e749 = (_e726 > (_e747 * _e747));
                    let _e756 = uniform_struct_0_0_.f11_.y;
                    let _e760 = uniform_struct_0_0_.f12_.y;
                    let _e764 = (_e117 * select(_e760, _e756, (_e706 > 1u)));
                    let _e770 = select(select(0u, 1u, _e749), select(1u, 2u, _e749), (_e726 > (_e764 * _e764)));
                    let _e774 = uniform_struct_0_0_.f11_.z;
                    let _e778 = uniform_struct_0_0_.f12_.z;
                    let _e782 = (_e117 * select(_e778, _e774, (_e706 > 2u)));
                    if (_e726 > (_e782 * _e782)) {
                        level_u002e_sroa_u002e_0_u002e_1_ = (_e770 + 1u);
                    } else {
                        level_u002e_sroa_u002e_0_u002e_1_ = _e770;
                    }
                } else {
                    level_u002e_sroa_u002e_0_u002e_1_ = 0u;
                }
                let _e792 = level_u002e_sroa_u002e_0_u002e_1_;
                let _e796 = select((_e10 + 4294967295u), _e792, (_e792 < _e10));
                storage_0_4_[global_invocation_id.x] = _e796;
                level_u002e_sroa_u002e_0_u002e_0_ = _e796;
            } else {
                level_u002e_sroa_u002e_0_u002e_0_ = 0u;
            }
        } else {
            level_u002e_sroa_u002e_0_u002e_0_ = 0u;
        }
        let _e805 = level_u002e_sroa_u002e_0_u002e_0_;
        let _e813 = atomicAdd((&atomic_storage_0_3_[((_e805 << 6u) | 1u)]), 1u);
        if (_e813 < _e13) {
        } else {
            return;
        }
        let _e816 = ((_e805 * _e13) + _e813);
        if (_e816 < _e7) {
        } else {
            return;
        }
        storage_0_2_[_e816] = global_invocation_id.x;
    }
    return;
}
