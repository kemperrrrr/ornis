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
    if ((global_invocation_id.x >= (arrayLength((&storage_0_1_)) >> 2u)) | (global_invocation_id.x >= _e16)) {
        return;
    }
    let _e21 = (global_invocation_id.x << 2u);
    let _e24 = storage_0_1_[_e21];
    let _e29 = storage_0_1_[(_e21 | 1u)];
    let _e34 = storage_0_1_[(_e21 | 2u)];
    let _e39 = storage_0_1_[(_e21 | 3u)];
    let _e41 = (_e39 >= 0f);
    if _e41 {
        let _e44 = uniform_struct_0_0_.f0_;
        let _e48 = -(_e39);
        if (dot(vec4<f32>(_e24, _e29, _e34, 1f), _e44) < _e48) {
            return;
        }
        let _e52 = uniform_struct_0_0_.f1_;
        if (dot(vec4<f32>(_e24, _e29, _e34, 1f), _e52) < _e48) {
            return;
        }
        let _e59 = uniform_struct_0_0_.f2_;
        if (dot(vec4<f32>(_e24, _e29, _e34, 1f), _e59) < _e48) {
            return;
        }
        let _e66 = uniform_struct_0_0_.f3_;
        if (dot(vec4<f32>(_e24, _e29, _e34, 1f), _e66) < _e48) {
            return;
        }
        let _e73 = uniform_struct_0_0_.f4_;
        if (dot(vec4<f32>(_e24, _e29, _e34, 1f), _e73) < _e48) {
            return;
        }
        let _e80 = uniform_struct_0_0_.f5_;
        if (dot(vec4<f32>(_e24, _e29, _e34, 1f), _e80) < _e48) {
            return;
        }
        let _e88 = uniform_struct_0_0_.f9_.x;
        let _e89 = (_e24 - _e88);
        let _e93 = uniform_struct_0_0_.f9_.y;
        let _e94 = (_e29 - _e93);
        let _e98 = uniform_struct_0_0_.f9_.z;
        let _e99 = (_e34 - _e98);
        let _e104 = (((_e89 * _e89) + (_e94 * _e94)) + (_e99 * _e99));
        let _e108 = uniform_struct_0_0_.f10_.x;
        if (_e108 > 0f) {
            let _e111 = (_e39 + _e108);
            if (_e104 > (_e111 * _e111)) {
                return;
            }
            let _e117 = uniform_struct_0_0_.f10_.y;
            if (_e117 > 0f) {
                let _e120 = (_e39 * _e117);
                if (_e104 > (_e120 * _e120)) {
                    return;
                }
                if (_e10 > 1u) {
                    if (global_invocation_id.x < arrayLength((&storage_0_4_))) {
                        let _e130 = storage_0_4_[global_invocation_id.x];
                        let _e134 = uniform_struct_0_0_.f9_.x;
                        let _e135 = (_e24 - _e134);
                        let _e139 = uniform_struct_0_0_.f9_.y;
                        let _e140 = (_e29 - _e139);
                        let _e144 = uniform_struct_0_0_.f9_.z;
                        let _e145 = (_e34 - _e144);
                        let _e150 = (((_e135 * _e135) + (_e140 * _e140)) + (_e145 * _e145));
                        let _e152 = bitcast<f32>(2139095040u);
                        if (_e41 & ((_e150 < _e152) | (_e150 > _e152))) {
                            let _e160 = uniform_struct_0_0_.f11_.x;
                            let _e164 = uniform_struct_0_0_.f12_.x;
                            let _e168 = (_e39 * select(_e160, _e164, (_e130 == 0u)));
                            let _e170 = (_e150 > (_e168 * _e168));
                            let _e177 = uniform_struct_0_0_.f11_.y;
                            let _e181 = uniform_struct_0_0_.f12_.y;
                            let _e185 = (_e39 * select(_e181, _e177, (_e130 > 1u)));
                            let _e191 = select(select(0u, 1u, _e170), select(1u, 2u, _e170), (_e150 > (_e185 * _e185)));
                            let _e195 = uniform_struct_0_0_.f11_.z;
                            let _e199 = uniform_struct_0_0_.f12_.z;
                            let _e203 = (_e39 * select(_e199, _e195, (_e130 > 2u)));
                            if (_e150 > (_e203 * _e203)) {
                                level_u002e_sroa_u002e_0_u002e_1_ = (_e191 + 1u);
                            } else {
                                level_u002e_sroa_u002e_0_u002e_1_ = _e191;
                            }
                        } else {
                            level_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        }
                        let _e213 = level_u002e_sroa_u002e_0_u002e_1_;
                        let _e217 = select((_e10 + 4294967295u), _e213, (_e213 < _e10));
                        storage_0_4_[global_invocation_id.x] = _e217;
                        level_u002e_sroa_u002e_0_u002e_0_ = _e217;
                    } else {
                        level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    }
                } else {
                    level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                }
                let _e226 = level_u002e_sroa_u002e_0_u002e_0_;
                let _e234 = atomicAdd((&atomic_storage_0_3_[((_e226 << 6u) | 1u)]), 1u);
                if (_e234 < _e13) {
                } else {
                    return;
                }
                let _e237 = ((_e226 * _e13) + _e234);
                if (_e237 < _e7) {
                } else {
                    return;
                }
                storage_0_2_[_e237] = global_invocation_id.x;
            } else {
                if (_e10 > 1u) {
                    if (global_invocation_id.x < arrayLength((&storage_0_4_))) {
                        let _e248 = storage_0_4_[global_invocation_id.x];
                        let _e252 = uniform_struct_0_0_.f9_.x;
                        let _e253 = (_e24 - _e252);
                        let _e257 = uniform_struct_0_0_.f9_.y;
                        let _e258 = (_e29 - _e257);
                        let _e262 = uniform_struct_0_0_.f9_.z;
                        let _e263 = (_e34 - _e262);
                        let _e268 = (((_e253 * _e253) + (_e258 * _e258)) + (_e263 * _e263));
                        let _e270 = bitcast<f32>(2139095040u);
                        if (_e41 & ((_e268 < _e270) | (_e268 > _e270))) {
                            let _e278 = uniform_struct_0_0_.f11_.x;
                            let _e282 = uniform_struct_0_0_.f12_.x;
                            let _e286 = (_e39 * select(_e278, _e282, (_e248 == 0u)));
                            let _e288 = (_e268 > (_e286 * _e286));
                            let _e295 = uniform_struct_0_0_.f11_.y;
                            let _e299 = uniform_struct_0_0_.f12_.y;
                            let _e303 = (_e39 * select(_e299, _e295, (_e248 > 1u)));
                            let _e309 = select(select(0u, 1u, _e288), select(1u, 2u, _e288), (_e268 > (_e303 * _e303)));
                            let _e313 = uniform_struct_0_0_.f11_.z;
                            let _e317 = uniform_struct_0_0_.f12_.z;
                            let _e321 = (_e39 * select(_e317, _e313, (_e248 > 2u)));
                            if (_e268 > (_e321 * _e321)) {
                                level_u002e_sroa_u002e_0_u002e_1_ = (_e309 + 1u);
                            } else {
                                level_u002e_sroa_u002e_0_u002e_1_ = _e309;
                            }
                        } else {
                            level_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        }
                        let _e331 = level_u002e_sroa_u002e_0_u002e_1_;
                        let _e335 = select((_e10 + 4294967295u), _e331, (_e331 < _e10));
                        storage_0_4_[global_invocation_id.x] = _e335;
                        level_u002e_sroa_u002e_0_u002e_0_ = _e335;
                    } else {
                        level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    }
                } else {
                    level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                }
                let _e344 = level_u002e_sroa_u002e_0_u002e_0_;
                let _e352 = atomicAdd((&atomic_storage_0_3_[((_e344 << 6u) | 1u)]), 1u);
                if (_e352 < _e13) {
                } else {
                    return;
                }
                let _e355 = ((_e344 * _e13) + _e352);
                if (_e355 < _e7) {
                } else {
                    return;
                }
                storage_0_2_[_e355] = global_invocation_id.x;
            }
        } else {
            let _e362 = uniform_struct_0_0_.f10_.y;
            if (_e362 > 0f) {
                let _e365 = (_e39 * _e362);
                if (_e104 > (_e365 * _e365)) {
                    return;
                }
                if (_e10 > 1u) {
                    if (global_invocation_id.x < arrayLength((&storage_0_4_))) {
                        let _e375 = storage_0_4_[global_invocation_id.x];
                        let _e379 = uniform_struct_0_0_.f9_.x;
                        let _e380 = (_e24 - _e379);
                        let _e384 = uniform_struct_0_0_.f9_.y;
                        let _e385 = (_e29 - _e384);
                        let _e389 = uniform_struct_0_0_.f9_.z;
                        let _e390 = (_e34 - _e389);
                        let _e395 = (((_e380 * _e380) + (_e385 * _e385)) + (_e390 * _e390));
                        let _e397 = bitcast<f32>(2139095040u);
                        if (_e41 & ((_e395 < _e397) | (_e395 > _e397))) {
                            let _e405 = uniform_struct_0_0_.f11_.x;
                            let _e409 = uniform_struct_0_0_.f12_.x;
                            let _e413 = (_e39 * select(_e405, _e409, (_e375 == 0u)));
                            let _e415 = (_e395 > (_e413 * _e413));
                            let _e422 = uniform_struct_0_0_.f11_.y;
                            let _e426 = uniform_struct_0_0_.f12_.y;
                            let _e430 = (_e39 * select(_e426, _e422, (_e375 > 1u)));
                            let _e436 = select(select(0u, 1u, _e415), select(1u, 2u, _e415), (_e395 > (_e430 * _e430)));
                            let _e440 = uniform_struct_0_0_.f11_.z;
                            let _e444 = uniform_struct_0_0_.f12_.z;
                            let _e448 = (_e39 * select(_e444, _e440, (_e375 > 2u)));
                            if (_e395 > (_e448 * _e448)) {
                                level_u002e_sroa_u002e_0_u002e_1_ = (_e436 + 1u);
                            } else {
                                level_u002e_sroa_u002e_0_u002e_1_ = _e436;
                            }
                        } else {
                            level_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        }
                        let _e458 = level_u002e_sroa_u002e_0_u002e_1_;
                        let _e462 = select((_e10 + 4294967295u), _e458, (_e458 < _e10));
                        storage_0_4_[global_invocation_id.x] = _e462;
                        level_u002e_sroa_u002e_0_u002e_0_ = _e462;
                    } else {
                        level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    }
                } else {
                    level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                }
                let _e471 = level_u002e_sroa_u002e_0_u002e_0_;
                let _e479 = atomicAdd((&atomic_storage_0_3_[((_e471 << 6u) | 1u)]), 1u);
                if (_e479 < _e13) {
                } else {
                    return;
                }
                let _e482 = ((_e471 * _e13) + _e479);
                if (_e482 < _e7) {
                } else {
                    return;
                }
                storage_0_2_[_e482] = global_invocation_id.x;
            } else {
                if (_e10 > 1u) {
                    if (global_invocation_id.x < arrayLength((&storage_0_4_))) {
                        let _e493 = storage_0_4_[global_invocation_id.x];
                        let _e497 = uniform_struct_0_0_.f9_.x;
                        let _e498 = (_e24 - _e497);
                        let _e502 = uniform_struct_0_0_.f9_.y;
                        let _e503 = (_e29 - _e502);
                        let _e507 = uniform_struct_0_0_.f9_.z;
                        let _e508 = (_e34 - _e507);
                        let _e513 = (((_e498 * _e498) + (_e503 * _e503)) + (_e508 * _e508));
                        let _e515 = bitcast<f32>(2139095040u);
                        if (_e41 & ((_e513 < _e515) | (_e513 > _e515))) {
                            let _e523 = uniform_struct_0_0_.f11_.x;
                            let _e527 = uniform_struct_0_0_.f12_.x;
                            let _e531 = (_e39 * select(_e523, _e527, (_e493 == 0u)));
                            let _e533 = (_e513 > (_e531 * _e531));
                            let _e540 = uniform_struct_0_0_.f11_.y;
                            let _e544 = uniform_struct_0_0_.f12_.y;
                            let _e548 = (_e39 * select(_e544, _e540, (_e493 > 1u)));
                            let _e554 = select(select(0u, 1u, _e533), select(1u, 2u, _e533), (_e513 > (_e548 * _e548)));
                            let _e558 = uniform_struct_0_0_.f11_.z;
                            let _e562 = uniform_struct_0_0_.f12_.z;
                            let _e566 = (_e39 * select(_e562, _e558, (_e493 > 2u)));
                            if (_e513 > (_e566 * _e566)) {
                                level_u002e_sroa_u002e_0_u002e_1_ = (_e554 + 1u);
                            } else {
                                level_u002e_sroa_u002e_0_u002e_1_ = _e554;
                            }
                        } else {
                            level_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        }
                        let _e576 = level_u002e_sroa_u002e_0_u002e_1_;
                        let _e580 = select((_e10 + 4294967295u), _e576, (_e576 < _e10));
                        storage_0_4_[global_invocation_id.x] = _e580;
                        level_u002e_sroa_u002e_0_u002e_0_ = _e580;
                    } else {
                        level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    }
                } else {
                    level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                }
                let _e589 = level_u002e_sroa_u002e_0_u002e_0_;
                let _e597 = atomicAdd((&atomic_storage_0_3_[((_e589 << 6u) | 1u)]), 1u);
                if (_e597 < _e13) {
                } else {
                    return;
                }
                let _e600 = ((_e589 * _e13) + _e597);
                if (_e600 < _e7) {
                } else {
                    return;
                }
                storage_0_2_[_e600] = global_invocation_id.x;
            }
        }
    } else {
        if (_e10 > 1u) {
            if (global_invocation_id.x < arrayLength((&storage_0_4_))) {
                let _e611 = storage_0_4_[global_invocation_id.x];
                let _e615 = uniform_struct_0_0_.f9_.x;
                let _e616 = (_e24 - _e615);
                let _e620 = uniform_struct_0_0_.f9_.y;
                let _e621 = (_e29 - _e620);
                let _e625 = uniform_struct_0_0_.f9_.z;
                let _e626 = (_e34 - _e625);
                let _e631 = (((_e616 * _e616) + (_e621 * _e621)) + (_e626 * _e626));
                let _e633 = bitcast<f32>(2139095040u);
                if (_e41 & ((_e631 < _e633) | (_e631 > _e633))) {
                    let _e641 = uniform_struct_0_0_.f11_.x;
                    let _e645 = uniform_struct_0_0_.f12_.x;
                    let _e649 = (_e39 * select(_e641, _e645, (_e611 == 0u)));
                    let _e651 = (_e631 > (_e649 * _e649));
                    let _e658 = uniform_struct_0_0_.f11_.y;
                    let _e662 = uniform_struct_0_0_.f12_.y;
                    let _e666 = (_e39 * select(_e662, _e658, (_e611 > 1u)));
                    let _e672 = select(select(0u, 1u, _e651), select(1u, 2u, _e651), (_e631 > (_e666 * _e666)));
                    let _e676 = uniform_struct_0_0_.f11_.z;
                    let _e680 = uniform_struct_0_0_.f12_.z;
                    let _e684 = (_e39 * select(_e680, _e676, (_e611 > 2u)));
                    if (_e631 > (_e684 * _e684)) {
                        level_u002e_sroa_u002e_0_u002e_1_ = (_e672 + 1u);
                    } else {
                        level_u002e_sroa_u002e_0_u002e_1_ = _e672;
                    }
                } else {
                    level_u002e_sroa_u002e_0_u002e_1_ = 0u;
                }
                let _e694 = level_u002e_sroa_u002e_0_u002e_1_;
                let _e698 = select((_e10 + 4294967295u), _e694, (_e694 < _e10));
                storage_0_4_[global_invocation_id.x] = _e698;
                level_u002e_sroa_u002e_0_u002e_0_ = _e698;
            } else {
                level_u002e_sroa_u002e_0_u002e_0_ = 0u;
            }
        } else {
            level_u002e_sroa_u002e_0_u002e_0_ = 0u;
        }
        let _e707 = level_u002e_sroa_u002e_0_u002e_0_;
        let _e715 = atomicAdd((&atomic_storage_0_3_[((_e707 << 6u) | 1u)]), 1u);
        if (_e715 < _e13) {
        } else {
            return;
        }
        let _e718 = ((_e707 * _e13) + _e715);
        if (_e718 < _e7) {
        } else {
            return;
        }
        storage_0_2_[_e718] = global_invocation_id.x;
    }
    return;
}
