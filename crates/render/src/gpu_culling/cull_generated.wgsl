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
                        let _e152 = opaque_zero;
                        let _e155 = bitcast<f32>((_e152 ^ 2139095040u));
                        if (_e41 & ((_e150 < _e155) | (_e150 > _e155))) {
                            let _e163 = uniform_struct_0_0_.f11_.x;
                            let _e167 = uniform_struct_0_0_.f12_.x;
                            let _e171 = (_e39 * select(_e163, _e167, (_e130 == 0u)));
                            let _e173 = (_e150 > (_e171 * _e171));
                            let _e180 = uniform_struct_0_0_.f11_.y;
                            let _e184 = uniform_struct_0_0_.f12_.y;
                            let _e188 = (_e39 * select(_e184, _e180, (_e130 > 1u)));
                            let _e194 = select(select(0u, 1u, _e173), select(1u, 2u, _e173), (_e150 > (_e188 * _e188)));
                            let _e198 = uniform_struct_0_0_.f11_.z;
                            let _e202 = uniform_struct_0_0_.f12_.z;
                            let _e206 = (_e39 * select(_e202, _e198, (_e130 > 2u)));
                            if (_e150 > (_e206 * _e206)) {
                                level_u002e_sroa_u002e_0_u002e_1_ = (_e194 + 1u);
                            } else {
                                level_u002e_sroa_u002e_0_u002e_1_ = _e194;
                            }
                        } else {
                            level_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        }
                        let _e216 = level_u002e_sroa_u002e_0_u002e_1_;
                        let _e220 = select((_e10 + 4294967295u), _e216, (_e216 < _e10));
                        storage_0_4_[global_invocation_id.x] = _e220;
                        level_u002e_sroa_u002e_0_u002e_0_ = _e220;
                    } else {
                        level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    }
                } else {
                    level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                }
                let _e229 = level_u002e_sroa_u002e_0_u002e_0_;
                let _e237 = atomicAdd((&atomic_storage_0_3_[((_e229 << 6u) | 1u)]), 1u);
                if (_e237 < _e13) {
                } else {
                    return;
                }
                let _e240 = ((_e229 * _e13) + _e237);
                if (_e240 < _e7) {
                } else {
                    return;
                }
                storage_0_2_[_e240] = global_invocation_id.x;
            } else {
                if (_e10 > 1u) {
                    if (global_invocation_id.x < arrayLength((&storage_0_4_))) {
                        let _e251 = storage_0_4_[global_invocation_id.x];
                        let _e255 = uniform_struct_0_0_.f9_.x;
                        let _e256 = (_e24 - _e255);
                        let _e260 = uniform_struct_0_0_.f9_.y;
                        let _e261 = (_e29 - _e260);
                        let _e265 = uniform_struct_0_0_.f9_.z;
                        let _e266 = (_e34 - _e265);
                        let _e271 = (((_e256 * _e256) + (_e261 * _e261)) + (_e266 * _e266));
                        let _e273 = opaque_zero;
                        let _e276 = bitcast<f32>((_e273 ^ 2139095040u));
                        if (_e41 & ((_e271 < _e276) | (_e271 > _e276))) {
                            let _e284 = uniform_struct_0_0_.f11_.x;
                            let _e288 = uniform_struct_0_0_.f12_.x;
                            let _e292 = (_e39 * select(_e284, _e288, (_e251 == 0u)));
                            let _e294 = (_e271 > (_e292 * _e292));
                            let _e301 = uniform_struct_0_0_.f11_.y;
                            let _e305 = uniform_struct_0_0_.f12_.y;
                            let _e309 = (_e39 * select(_e305, _e301, (_e251 > 1u)));
                            let _e315 = select(select(0u, 1u, _e294), select(1u, 2u, _e294), (_e271 > (_e309 * _e309)));
                            let _e319 = uniform_struct_0_0_.f11_.z;
                            let _e323 = uniform_struct_0_0_.f12_.z;
                            let _e327 = (_e39 * select(_e323, _e319, (_e251 > 2u)));
                            if (_e271 > (_e327 * _e327)) {
                                level_u002e_sroa_u002e_0_u002e_1_ = (_e315 + 1u);
                            } else {
                                level_u002e_sroa_u002e_0_u002e_1_ = _e315;
                            }
                        } else {
                            level_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        }
                        let _e337 = level_u002e_sroa_u002e_0_u002e_1_;
                        let _e341 = select((_e10 + 4294967295u), _e337, (_e337 < _e10));
                        storage_0_4_[global_invocation_id.x] = _e341;
                        level_u002e_sroa_u002e_0_u002e_0_ = _e341;
                    } else {
                        level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    }
                } else {
                    level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                }
                let _e350 = level_u002e_sroa_u002e_0_u002e_0_;
                let _e358 = atomicAdd((&atomic_storage_0_3_[((_e350 << 6u) | 1u)]), 1u);
                if (_e358 < _e13) {
                } else {
                    return;
                }
                let _e361 = ((_e350 * _e13) + _e358);
                if (_e361 < _e7) {
                } else {
                    return;
                }
                storage_0_2_[_e361] = global_invocation_id.x;
            }
        } else {
            let _e368 = uniform_struct_0_0_.f10_.y;
            if (_e368 > 0f) {
                let _e371 = (_e39 * _e368);
                if (_e104 > (_e371 * _e371)) {
                    return;
                }
                if (_e10 > 1u) {
                    if (global_invocation_id.x < arrayLength((&storage_0_4_))) {
                        let _e381 = storage_0_4_[global_invocation_id.x];
                        let _e385 = uniform_struct_0_0_.f9_.x;
                        let _e386 = (_e24 - _e385);
                        let _e390 = uniform_struct_0_0_.f9_.y;
                        let _e391 = (_e29 - _e390);
                        let _e395 = uniform_struct_0_0_.f9_.z;
                        let _e396 = (_e34 - _e395);
                        let _e401 = (((_e386 * _e386) + (_e391 * _e391)) + (_e396 * _e396));
                        let _e403 = opaque_zero;
                        let _e406 = bitcast<f32>((_e403 ^ 2139095040u));
                        if (_e41 & ((_e401 < _e406) | (_e401 > _e406))) {
                            let _e414 = uniform_struct_0_0_.f11_.x;
                            let _e418 = uniform_struct_0_0_.f12_.x;
                            let _e422 = (_e39 * select(_e414, _e418, (_e381 == 0u)));
                            let _e424 = (_e401 > (_e422 * _e422));
                            let _e431 = uniform_struct_0_0_.f11_.y;
                            let _e435 = uniform_struct_0_0_.f12_.y;
                            let _e439 = (_e39 * select(_e435, _e431, (_e381 > 1u)));
                            let _e445 = select(select(0u, 1u, _e424), select(1u, 2u, _e424), (_e401 > (_e439 * _e439)));
                            let _e449 = uniform_struct_0_0_.f11_.z;
                            let _e453 = uniform_struct_0_0_.f12_.z;
                            let _e457 = (_e39 * select(_e453, _e449, (_e381 > 2u)));
                            if (_e401 > (_e457 * _e457)) {
                                level_u002e_sroa_u002e_0_u002e_1_ = (_e445 + 1u);
                            } else {
                                level_u002e_sroa_u002e_0_u002e_1_ = _e445;
                            }
                        } else {
                            level_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        }
                        let _e467 = level_u002e_sroa_u002e_0_u002e_1_;
                        let _e471 = select((_e10 + 4294967295u), _e467, (_e467 < _e10));
                        storage_0_4_[global_invocation_id.x] = _e471;
                        level_u002e_sroa_u002e_0_u002e_0_ = _e471;
                    } else {
                        level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    }
                } else {
                    level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                }
                let _e480 = level_u002e_sroa_u002e_0_u002e_0_;
                let _e488 = atomicAdd((&atomic_storage_0_3_[((_e480 << 6u) | 1u)]), 1u);
                if (_e488 < _e13) {
                } else {
                    return;
                }
                let _e491 = ((_e480 * _e13) + _e488);
                if (_e491 < _e7) {
                } else {
                    return;
                }
                storage_0_2_[_e491] = global_invocation_id.x;
            } else {
                if (_e10 > 1u) {
                    if (global_invocation_id.x < arrayLength((&storage_0_4_))) {
                        let _e502 = storage_0_4_[global_invocation_id.x];
                        let _e506 = uniform_struct_0_0_.f9_.x;
                        let _e507 = (_e24 - _e506);
                        let _e511 = uniform_struct_0_0_.f9_.y;
                        let _e512 = (_e29 - _e511);
                        let _e516 = uniform_struct_0_0_.f9_.z;
                        let _e517 = (_e34 - _e516);
                        let _e522 = (((_e507 * _e507) + (_e512 * _e512)) + (_e517 * _e517));
                        let _e524 = opaque_zero;
                        let _e527 = bitcast<f32>((_e524 ^ 2139095040u));
                        if (_e41 & ((_e522 < _e527) | (_e522 > _e527))) {
                            let _e535 = uniform_struct_0_0_.f11_.x;
                            let _e539 = uniform_struct_0_0_.f12_.x;
                            let _e543 = (_e39 * select(_e535, _e539, (_e502 == 0u)));
                            let _e545 = (_e522 > (_e543 * _e543));
                            let _e552 = uniform_struct_0_0_.f11_.y;
                            let _e556 = uniform_struct_0_0_.f12_.y;
                            let _e560 = (_e39 * select(_e556, _e552, (_e502 > 1u)));
                            let _e566 = select(select(0u, 1u, _e545), select(1u, 2u, _e545), (_e522 > (_e560 * _e560)));
                            let _e570 = uniform_struct_0_0_.f11_.z;
                            let _e574 = uniform_struct_0_0_.f12_.z;
                            let _e578 = (_e39 * select(_e574, _e570, (_e502 > 2u)));
                            if (_e522 > (_e578 * _e578)) {
                                level_u002e_sroa_u002e_0_u002e_1_ = (_e566 + 1u);
                            } else {
                                level_u002e_sroa_u002e_0_u002e_1_ = _e566;
                            }
                        } else {
                            level_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        }
                        let _e588 = level_u002e_sroa_u002e_0_u002e_1_;
                        let _e592 = select((_e10 + 4294967295u), _e588, (_e588 < _e10));
                        storage_0_4_[global_invocation_id.x] = _e592;
                        level_u002e_sroa_u002e_0_u002e_0_ = _e592;
                    } else {
                        level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    }
                } else {
                    level_u002e_sroa_u002e_0_u002e_0_ = 0u;
                }
                let _e601 = level_u002e_sroa_u002e_0_u002e_0_;
                let _e609 = atomicAdd((&atomic_storage_0_3_[((_e601 << 6u) | 1u)]), 1u);
                if (_e609 < _e13) {
                } else {
                    return;
                }
                let _e612 = ((_e601 * _e13) + _e609);
                if (_e612 < _e7) {
                } else {
                    return;
                }
                storage_0_2_[_e612] = global_invocation_id.x;
            }
        }
    } else {
        if (_e10 > 1u) {
            if (global_invocation_id.x < arrayLength((&storage_0_4_))) {
                let _e623 = storage_0_4_[global_invocation_id.x];
                let _e627 = uniform_struct_0_0_.f9_.x;
                let _e628 = (_e24 - _e627);
                let _e632 = uniform_struct_0_0_.f9_.y;
                let _e633 = (_e29 - _e632);
                let _e637 = uniform_struct_0_0_.f9_.z;
                let _e638 = (_e34 - _e637);
                let _e643 = (((_e628 * _e628) + (_e633 * _e633)) + (_e638 * _e638));
                let _e645 = opaque_zero;
                let _e648 = bitcast<f32>((_e645 ^ 2139095040u));
                if (_e41 & ((_e643 < _e648) | (_e643 > _e648))) {
                    let _e656 = uniform_struct_0_0_.f11_.x;
                    let _e660 = uniform_struct_0_0_.f12_.x;
                    let _e664 = (_e39 * select(_e656, _e660, (_e623 == 0u)));
                    let _e666 = (_e643 > (_e664 * _e664));
                    let _e673 = uniform_struct_0_0_.f11_.y;
                    let _e677 = uniform_struct_0_0_.f12_.y;
                    let _e681 = (_e39 * select(_e677, _e673, (_e623 > 1u)));
                    let _e687 = select(select(0u, 1u, _e666), select(1u, 2u, _e666), (_e643 > (_e681 * _e681)));
                    let _e691 = uniform_struct_0_0_.f11_.z;
                    let _e695 = uniform_struct_0_0_.f12_.z;
                    let _e699 = (_e39 * select(_e695, _e691, (_e623 > 2u)));
                    if (_e643 > (_e699 * _e699)) {
                        level_u002e_sroa_u002e_0_u002e_1_ = (_e687 + 1u);
                    } else {
                        level_u002e_sroa_u002e_0_u002e_1_ = _e687;
                    }
                } else {
                    level_u002e_sroa_u002e_0_u002e_1_ = 0u;
                }
                let _e709 = level_u002e_sroa_u002e_0_u002e_1_;
                let _e713 = select((_e10 + 4294967295u), _e709, (_e709 < _e10));
                storage_0_4_[global_invocation_id.x] = _e713;
                level_u002e_sroa_u002e_0_u002e_0_ = _e713;
            } else {
                level_u002e_sroa_u002e_0_u002e_0_ = 0u;
            }
        } else {
            level_u002e_sroa_u002e_0_u002e_0_ = 0u;
        }
        let _e722 = level_u002e_sroa_u002e_0_u002e_0_;
        let _e730 = atomicAdd((&atomic_storage_0_3_[((_e722 << 6u) | 1u)]), 1u);
        if (_e730 < _e13) {
        } else {
            return;
        }
        let _e733 = ((_e722 * _e13) + _e730);
        if (_e733 < _e7) {
        } else {
            return;
        }
        storage_0_2_[_e733] = global_invocation_id.x;
    }
    return;
}
