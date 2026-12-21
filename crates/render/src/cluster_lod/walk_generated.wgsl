struct UniformStruct1_ {
    f0_: vec4<f32>,
    f1_: f32,
    f2_: u32,
    f3_: u32,
    f4_: u32,
    f5_: u32,
    f6_: u32,
}

@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct1_;
@group(0) @binding(6)
var<storage, read_write> atomic_storage_0_6_: array<atomic<u32>>;
@group(0) @binding(5)
var<storage, read_write> storage_0_5_: array<u32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(3)
var<storage> storage_0_3_: array<f32>;
@group(0) @binding(4)
var<storage> storage_0_4_: array<u32>;
@group(0) @binding(2)
var<storage> storage_0_2_: array<f32>;
@group(0) @binding(7)
var<storage, read_write> storage_0_7_: array<u32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_dag_walk(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var _54_u002e_sroa_u002e_0_u002e_1_: u32;
    var _54_u002e_sroa_u002e_6_u002e_1_: u32;
    var child_u002e_sroa_u002e_0_u002e_0_: u32;
    var member_u002e_sroa_u002e_0_u002e_0_: u32;

    let _e5 = uniform_struct_0_0_.f0_.x;
    let _e9 = uniform_struct_0_0_.f0_.y;
    let _e13 = uniform_struct_0_0_.f0_.z;
    let _e16 = uniform_struct_0_0_.f1_;
    let _e19 = uniform_struct_0_0_.f2_;
    let _e22 = uniform_struct_0_0_.f3_;
    let _e25 = uniform_struct_0_0_.f4_;
    let _e28 = uniform_struct_0_0_.f5_;
    let _e31 = uniform_struct_0_0_.f6_;
    let _e36 = (((_e25 << 6u) * global_invocation_id.y) + global_invocation_id.x);
    let _e40 = atomicAdd((&atomic_storage_0_6_[_e31]), 0u);
    if (_e36 < _e40) {
    } else {
        return;
    }
    let _e43 = (_e28 << 1u);
    let _e49 = select(0u, _e43, ((_e31 & 1u) != 0u));
    let _e52 = ((_e36 << 1u) + _e49);
    let _e55 = storage_0_5_[_e52];
    let _e60 = storage_0_5_[(_e52 | 1u)];
    let _e62 = (_e55 * 52u);
    let _e65 = storage_0_1_[_e62];
    let _e70 = storage_0_1_[(_e62 | 1u)];
    let _e75 = storage_0_1_[(_e62 | 2u)];
    let _e80 = storage_0_1_[(_e62 + 4u)];
    let _e85 = storage_0_1_[(_e62 + 5u)];
    let _e90 = storage_0_1_[(_e62 + 6u)];
    let _e95 = storage_0_1_[(_e62 + 8u)];
    let _e100 = storage_0_1_[(_e62 + 9u)];
    let _e105 = storage_0_1_[(_e62 + 10u)];
    let _e110 = storage_0_1_[(_e62 + 12u)];
    let _e115 = storage_0_1_[(_e62 + 13u)];
    let _e120 = storage_0_1_[(_e62 + 14u)];
    let _e125 = (_e60 * 12u);
    let _e128 = storage_0_3_[_e125];
    let _e133 = storage_0_3_[(_e125 | 1u)];
    let _e138 = storage_0_3_[(_e125 | 2u)];
    let _e143 = storage_0_3_[(_e125 | 3u)];
    let _e148 = storage_0_3_[(_e125 + 8u)];
    let _e153 = (((_e65 * _e65) + (_e70 * _e70)) + (_e75 * _e75));
    let _e158 = (((_e80 * _e80) + (_e85 * _e85)) + (_e90 * _e90));
    let _e160 = select(_e153, _e158, (_e158 > _e153));
    let _e165 = (((_e95 * _e95) + (_e100 * _e100)) + (_e105 * _e105));
    let _e167 = select(_e160, _e165, (_e165 > _e160));
    let _e168 = sqrt(_e167);
    let _e169 = (_e65 * _e128);
    let _e170 = (_e80 * _e133);
    let _e171 = (_e95 * _e138);
    let _e175 = ((_e110 + ((_e169 + _e170) + _e171)) - _e5);
    let _e185 = (_e70 * _e128);
    let _e186 = (_e85 * _e133);
    let _e187 = (_e100 * _e138);
    let _e191 = ((_e115 + ((_e185 + _e186) + _e187)) - _e9);
    let _e201 = (_e75 * _e128);
    let _e202 = (_e90 * _e133);
    let _e203 = (_e105 * _e138);
    let _e207 = ((_e120 + ((_e201 + _e202) + _e203)) - _e13);
    let _e222 = sqrt(((_e207 * _e207) + ((_e175 * _e175) + (_e191 * _e191))));
    let _e223 = (_e143 * _e168);
    if select(!((((((_e16 * (_e148 * _e168)) * 1.0002441f) - (_e222 - _e223)) + ((((((abs(_e201) + abs(_e202)) + abs(_e203)) + abs(_e120)) + abs(_e13)) + (((((abs(_e185) + abs(_e186)) + abs(_e187)) + abs(_e115)) + abs(_e9)) + (((((abs(_e169) + abs(_e170)) + abs(_e171)) + abs(_e110)) + abs(_e5)) + (_e223 + _e222)))) * 0.00024414063f)) <= 0f)), (_e148 < 0f), !((_e148 > 0f))) {
        let _e247 = (_e60 << 1u);
        let _e250 = storage_0_4_[_e247];
        let _e255 = storage_0_4_[(_e247 | 1u)];
        if (bitcast<i32>(_e255) > bitcast<i32>(4294967295u)) {
            let _e262 = atomicAdd((&atomic_storage_0_6_[(_e31 + 1u)]), _e255);
            if ((_e255 != 0u) & ((_e262 + _e255) <= _e28)) {
                child_u002e_sroa_u002e_0_u002e_0_ = 0u;
                loop {
                    let _e271 = child_u002e_sroa_u002e_0_u002e_0_;
                    let _e275 = (((_e271 + _e262) << 1u) + (_e43 - _e49));
                    storage_0_5_[_e275] = _e55;
                    storage_0_5_[(_e275 | 1u)] = (_e271 + _e250);
                    let _e284 = (_e271 + 1u);
                    if (_e284 == _e255) {
                        _54_u002e_sroa_u002e_6_u002e_1_ = 0u;
                        _54_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        break;
                    } else {
                        child_u002e_sroa_u002e_0_u002e_0_ = _e284;
                        continue;
                    }
                }
            } else {
                _54_u002e_sroa_u002e_6_u002e_1_ = 0u;
                _54_u002e_sroa_u002e_0_u002e_1_ = 0u;
            }
        } else {
            _54_u002e_sroa_u002e_6_u002e_1_ = (_e255 & 2147483647u);
            _54_u002e_sroa_u002e_0_u002e_1_ = _e250;
        }
    } else {
        _54_u002e_sroa_u002e_6_u002e_1_ = 0u;
        _54_u002e_sroa_u002e_0_u002e_1_ = 0u;
    }
    let _e304 = _54_u002e_sroa_u002e_6_u002e_1_;
    let _e306 = _54_u002e_sroa_u002e_0_u002e_1_;
    if (_e304 == 0u) {
        return;
    } else {
        member_u002e_sroa_u002e_0_u002e_0_ = 0u;
    }
    loop {
        let _e313 = member_u002e_sroa_u002e_0_u002e_0_;
        let _e317 = storage_0_4_[(_e313 + _e306)];
        let _e320 = ((_e317 + _e19) * 12u);
        let _e327 = storage_0_2_[_e320];
        let _e332 = storage_0_2_[(_e320 | 1u)];
        let _e337 = storage_0_2_[(_e320 | 2u)];
        let _e340 = storage_0_2_[(_e320 | 3u)];
        let _e343 = storage_0_2_[(_e320 + 8u)];
        let _e352 = storage_0_2_[(_e320 + 4u)];
        let _e357 = storage_0_2_[(_e320 + 5u)];
        let _e362 = storage_0_2_[(_e320 + 6u)];
        let _e365 = storage_0_2_[(_e320 + 7u)];
        let _e368 = storage_0_2_[(_e320 + 9u)];
        let _e369 = sqrt(_e167);
        let _e370 = (_e65 * _e327);
        let _e371 = (_e80 * _e332);
        let _e372 = (_e95 * _e337);
        let _e376 = ((_e110 + ((_e370 + _e371) + _e372)) - _e5);
        let _e386 = (_e70 * _e327);
        let _e387 = (_e85 * _e332);
        let _e388 = (_e100 * _e337);
        let _e392 = ((_e115 + ((_e386 + _e387) + _e388)) - _e9);
        let _e402 = (_e75 * _e327);
        let _e403 = (_e90 * _e332);
        let _e404 = (_e105 * _e337);
        let _e408 = ((_e120 + ((_e402 + _e403) + _e404)) - _e13);
        let _e423 = sqrt(((_e408 * _e408) + ((_e376 * _e376) + (_e392 * _e392))));
        let _e424 = (_e340 * _e369);
        let _e447 = (_e65 * _e352);
        let _e448 = (_e80 * _e357);
        let _e449 = (_e95 * _e362);
        let _e453 = ((_e110 + ((_e447 + _e448) + _e449)) - _e5);
        let _e463 = (_e70 * _e352);
        let _e464 = (_e85 * _e357);
        let _e465 = (_e100 * _e362);
        let _e469 = ((_e115 + ((_e463 + _e464) + _e465)) - _e9);
        let _e479 = (_e75 * _e352);
        let _e480 = (_e90 * _e357);
        let _e481 = (_e105 * _e362);
        let _e485 = ((_e120 + ((_e479 + _e480) + _e481)) - _e13);
        let _e500 = sqrt(((_e485 * _e485) + ((_e453 * _e453) + (_e469 * _e469))));
        let _e501 = (_e365 * _e369);
        if ((select(0f, 1f, select(((((_e16 * (_e343 * _e369)) * 0.9999962f) - (_e423 - _e424)) > ((((((abs(_e402) + abs(_e403)) + abs(_e404)) + abs(_e120)) + abs(_e13)) + (((((abs(_e386) + abs(_e387)) + abs(_e388)) + abs(_e115)) + abs(_e9)) + (((((abs(_e370) + abs(_e371)) + abs(_e372)) + abs(_e110)) + abs(_e5)) + (_e424 + _e423)))) * 0.0000038146973f)), (_e343 < 0f), !((_e343 > 0f)))) + select(1f, 0f, select((((((_e16 * (_e368 * _e369)) * 1.0000038f) - (_e500 - _e501)) + ((((((abs(_e479) + abs(_e480)) + abs(_e481)) + abs(_e120)) + abs(_e13)) + (((((abs(_e463) + abs(_e464)) + abs(_e465)) + abs(_e115)) + abs(_e9)) + (((((abs(_e447) + abs(_e448)) + abs(_e449)) + abs(_e110)) + abs(_e5)) + (_e501 + _e500)))) * 0.0000038146973f)) > 0f), (_e368 < 0f), !((_e368 > 0f))))) > 0f) {
        } else {
            storage_0_7_[(_e317 + (_e55 * _e22))] = 1u;
        }
        let _e534 = (_e313 + 1u);
        if (_e534 == _e304) {
            break;
        } else {
            member_u002e_sroa_u002e_0_u002e_0_ = _e534;
            continue;
        }
    }
    return;
}
