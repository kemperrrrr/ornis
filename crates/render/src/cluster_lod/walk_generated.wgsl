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
    var child_u002e_sroa_u002e_0_u002e_0_: u32;
    var expanded_u002e_sroa_u002e_0_u002e_0_: u32;
    var expanded_u002e_sroa_u002e_10_u002e_0_: u32;
    var expanded_u002e_sroa_u002e_14_u002e_0_: u32;
    var expanded_u002e_sroa_u002e_6_u002e_0_: u32;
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
            expanded_u002e_sroa_u002e_0_u002e_0_ = _e250;
            expanded_u002e_sroa_u002e_6_u002e_0_ = _e255;
            expanded_u002e_sroa_u002e_10_u002e_0_ = 0u;
            expanded_u002e_sroa_u002e_14_u002e_0_ = 0u;
        } else {
            expanded_u002e_sroa_u002e_0_u002e_0_ = 0u;
            expanded_u002e_sroa_u002e_6_u002e_0_ = 0u;
            expanded_u002e_sroa_u002e_10_u002e_0_ = _e250;
            expanded_u002e_sroa_u002e_14_u002e_0_ = (_e255 & 2147483647u);
        }
    } else {
        expanded_u002e_sroa_u002e_0_u002e_0_ = 0u;
        expanded_u002e_sroa_u002e_6_u002e_0_ = 0u;
        expanded_u002e_sroa_u002e_10_u002e_0_ = 0u;
        expanded_u002e_sroa_u002e_14_u002e_0_ = 0u;
    }
    let _e283 = expanded_u002e_sroa_u002e_0_u002e_0_;
    let _e285 = expanded_u002e_sroa_u002e_6_u002e_0_;
    let _e287 = expanded_u002e_sroa_u002e_10_u002e_0_;
    let _e289 = expanded_u002e_sroa_u002e_14_u002e_0_;
    if (_e285 == 0u) {
    } else {
        let _e294 = atomicAdd((&atomic_storage_0_6_[(_e31 + 1u)]), _e285);
        if ((_e294 + _e285) > _e28) {
        } else {
            child_u002e_sroa_u002e_0_u002e_0_ = 0u;
            loop {
                let _e300 = child_u002e_sroa_u002e_0_u002e_0_;
                let _e304 = (((_e300 + _e294) << 1u) + (_e43 - _e49));
                storage_0_5_[_e304] = _e55;
                storage_0_5_[(_e304 | 1u)] = (_e300 + _e283);
                let _e313 = (_e300 + 1u);
                if (_e313 == _e285) {
                    break;
                } else {
                    child_u002e_sroa_u002e_0_u002e_0_ = _e313;
                    continue;
                }
            }
        }
    }
    if (_e289 == 0u) {
        return;
    } else {
        member_u002e_sroa_u002e_0_u002e_0_ = 0u;
    }
    loop {
        let _e322 = member_u002e_sroa_u002e_0_u002e_0_;
        let _e326 = storage_0_4_[(_e322 + _e287)];
        let _e329 = ((_e326 + _e19) * 12u);
        let _e336 = storage_0_2_[_e329];
        let _e341 = storage_0_2_[(_e329 | 1u)];
        let _e346 = storage_0_2_[(_e329 | 2u)];
        let _e349 = storage_0_2_[(_e329 | 3u)];
        let _e352 = storage_0_2_[(_e329 + 8u)];
        let _e361 = storage_0_2_[(_e329 + 4u)];
        let _e366 = storage_0_2_[(_e329 + 5u)];
        let _e371 = storage_0_2_[(_e329 + 6u)];
        let _e374 = storage_0_2_[(_e329 + 7u)];
        let _e377 = storage_0_2_[(_e329 + 9u)];
        let _e378 = sqrt(_e167);
        let _e379 = (_e65 * _e336);
        let _e380 = (_e80 * _e341);
        let _e381 = (_e95 * _e346);
        let _e385 = ((_e110 + ((_e379 + _e380) + _e381)) - _e5);
        let _e395 = (_e70 * _e336);
        let _e396 = (_e85 * _e341);
        let _e397 = (_e100 * _e346);
        let _e401 = ((_e115 + ((_e395 + _e396) + _e397)) - _e9);
        let _e411 = (_e75 * _e336);
        let _e412 = (_e90 * _e341);
        let _e413 = (_e105 * _e346);
        let _e417 = ((_e120 + ((_e411 + _e412) + _e413)) - _e13);
        let _e432 = sqrt(((_e417 * _e417) + ((_e385 * _e385) + (_e401 * _e401))));
        let _e433 = (_e349 * _e378);
        let _e456 = (_e65 * _e361);
        let _e457 = (_e80 * _e366);
        let _e458 = (_e95 * _e371);
        let _e462 = ((_e110 + ((_e456 + _e457) + _e458)) - _e5);
        let _e472 = (_e70 * _e361);
        let _e473 = (_e85 * _e366);
        let _e474 = (_e100 * _e371);
        let _e478 = ((_e115 + ((_e472 + _e473) + _e474)) - _e9);
        let _e488 = (_e75 * _e361);
        let _e489 = (_e90 * _e366);
        let _e490 = (_e105 * _e371);
        let _e494 = ((_e120 + ((_e488 + _e489) + _e490)) - _e13);
        let _e509 = sqrt(((_e494 * _e494) + ((_e462 * _e462) + (_e478 * _e478))));
        let _e510 = (_e374 * _e378);
        if ((select(0f, 1f, select(((((_e16 * (_e352 * _e378)) * 0.9999962f) - (_e432 - _e433)) > ((((((abs(_e411) + abs(_e412)) + abs(_e413)) + abs(_e120)) + abs(_e13)) + (((((abs(_e395) + abs(_e396)) + abs(_e397)) + abs(_e115)) + abs(_e9)) + (((((abs(_e379) + abs(_e380)) + abs(_e381)) + abs(_e110)) + abs(_e5)) + (_e433 + _e432)))) * 0.0000038146973f)), (_e352 < 0f), !((_e352 > 0f)))) + select(1f, 0f, select((((((_e16 * (_e377 * _e378)) * 1.0000038f) - (_e509 - _e510)) + ((((((abs(_e488) + abs(_e489)) + abs(_e490)) + abs(_e120)) + abs(_e13)) + (((((abs(_e472) + abs(_e473)) + abs(_e474)) + abs(_e115)) + abs(_e9)) + (((((abs(_e456) + abs(_e457)) + abs(_e458)) + abs(_e110)) + abs(_e5)) + (_e510 + _e509)))) * 0.0000038146973f)) > 0f), (_e377 < 0f), !((_e377 > 0f))))) > 0f) {
        } else {
            storage_0_7_[(_e326 + (_e55 * _e22))] = 1u;
        }
        let _e543 = (_e322 + 1u);
        if (_e543 == _e289) {
            break;
        } else {
            member_u002e_sroa_u002e_0_u002e_0_ = _e543;
            continue;
        }
    }
    return;
}
