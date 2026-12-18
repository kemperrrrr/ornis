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
    let _e122 = (_e60 * 12u);
    let _e125 = storage_0_3_[_e122];
    let _e130 = storage_0_3_[(_e122 | 1u)];
    let _e135 = storage_0_3_[(_e122 | 2u)];
    let _e140 = storage_0_3_[(_e122 | 3u)];
    let _e145 = storage_0_3_[(_e122 + 8u)];
    let _e150 = (((_e65 * _e65) + (_e70 * _e70)) + (_e75 * _e75));
    let _e155 = (((_e80 * _e80) + (_e85 * _e85)) + (_e90 * _e90));
    let _e157 = select(_e150, _e155, (_e155 > _e150));
    let _e162 = (((_e95 * _e95) + (_e100 * _e100)) + (_e105 * _e105));
    let _e164 = select(_e157, _e162, (_e162 > _e157));
    let _e165 = sqrt(_e164);
    let _e166 = (_e65 * _e125);
    let _e167 = (_e80 * _e130);
    let _e168 = (_e95 * _e135);
    let _e172 = ((_e110 + ((_e166 + _e167) + _e168)) - _e5);
    let _e182 = (_e70 * _e125);
    let _e183 = (_e85 * _e130);
    let _e184 = (_e100 * _e135);
    let _e188 = ((_e115 + ((_e182 + _e183) + _e184)) - _e9);
    let _e198 = (_e75 * _e125);
    let _e199 = (_e90 * _e130);
    let _e200 = (_e105 * _e135);
    let _e204 = ((_e120 + ((_e198 + _e199) + _e200)) - _e13);
    let _e219 = sqrt(((_e204 * _e204) + ((_e172 * _e172) + (_e188 * _e188))));
    let _e220 = (_e140 * _e165);
    if select(!((((((_e16 * (_e145 * _e165)) * 1.0002441f) - (_e219 - _e220)) + ((((((abs(_e198) + abs(_e199)) + abs(_e200)) + abs(_e120)) + abs(_e13)) + (((((abs(_e182) + abs(_e183)) + abs(_e184)) + abs(_e115)) + abs(_e9)) + (((((abs(_e166) + abs(_e167)) + abs(_e168)) + abs(_e110)) + abs(_e5)) + (_e220 + _e219)))) * 0.00024414063f)) <= 0f)), (_e145 < 0f), !((_e145 > 0f))) {
    } else {
        return;
    }
    let _e244 = (_e60 << 1u);
    let _e247 = storage_0_4_[_e244];
    let _e252 = storage_0_4_[(_e244 | 1u)];
    if (bitcast<i32>(_e252) > bitcast<i32>(4294967295u)) {
        let _e262 = atomicAdd((&atomic_storage_0_6_[(_e31 + 1u)]), _e252);
        if (((_e262 + _e252) <= _e28) & (_e252 != 0u)) {
            child_u002e_sroa_u002e_0_u002e_0_ = 0u;
        } else {
            return;
        }
        loop {
            let _e271 = child_u002e_sroa_u002e_0_u002e_0_;
            let _e275 = (((_e271 + _e262) << 1u) + (_e43 - _e49));
            storage_0_5_[_e275] = _e55;
            storage_0_5_[(_e275 | 1u)] = (_e271 + _e247);
            let _e284 = (_e271 + 1u);
            if (_e284 == _e252) {
                break;
            } else {
                child_u002e_sroa_u002e_0_u002e_0_ = _e284;
                continue;
            }
        }
    } else {
        let _e288 = (_e252 & 2147483647u);
        if (_e288 == 0u) {
            return;
        } else {
            member_u002e_sroa_u002e_0_u002e_0_ = 0u;
        }
        loop {
            let _e295 = member_u002e_sroa_u002e_0_u002e_0_;
            let _e299 = storage_0_4_[(_e295 + _e247)];
            let _e302 = ((_e299 + _e19) * 12u);
            let _e309 = storage_0_2_[_e302];
            let _e314 = storage_0_2_[(_e302 | 1u)];
            let _e319 = storage_0_2_[(_e302 | 2u)];
            let _e322 = storage_0_2_[(_e302 | 3u)];
            let _e325 = storage_0_2_[(_e302 + 8u)];
            let _e334 = storage_0_2_[(_e302 + 4u)];
            let _e339 = storage_0_2_[(_e302 + 5u)];
            let _e344 = storage_0_2_[(_e302 + 6u)];
            let _e347 = storage_0_2_[(_e302 + 7u)];
            let _e350 = storage_0_2_[(_e302 + 9u)];
            let _e351 = sqrt(_e164);
            let _e352 = (_e65 * _e309);
            let _e353 = (_e80 * _e314);
            let _e354 = (_e95 * _e319);
            let _e358 = ((_e110 + ((_e352 + _e353) + _e354)) - _e5);
            let _e368 = (_e70 * _e309);
            let _e369 = (_e85 * _e314);
            let _e370 = (_e100 * _e319);
            let _e374 = ((_e115 + ((_e368 + _e369) + _e370)) - _e9);
            let _e384 = (_e75 * _e309);
            let _e385 = (_e90 * _e314);
            let _e386 = (_e105 * _e319);
            let _e390 = ((_e120 + ((_e384 + _e385) + _e386)) - _e13);
            let _e405 = sqrt(((_e390 * _e390) + ((_e358 * _e358) + (_e374 * _e374))));
            let _e406 = (_e322 * _e351);
            let _e429 = (_e65 * _e334);
            let _e430 = (_e80 * _e339);
            let _e431 = (_e95 * _e344);
            let _e435 = ((_e110 + ((_e429 + _e430) + _e431)) - _e5);
            let _e445 = (_e70 * _e334);
            let _e446 = (_e85 * _e339);
            let _e447 = (_e100 * _e344);
            let _e451 = ((_e115 + ((_e445 + _e446) + _e447)) - _e9);
            let _e461 = (_e75 * _e334);
            let _e462 = (_e90 * _e339);
            let _e463 = (_e105 * _e344);
            let _e467 = ((_e120 + ((_e461 + _e462) + _e463)) - _e13);
            let _e482 = sqrt(((_e467 * _e467) + ((_e435 * _e435) + (_e451 * _e451))));
            let _e483 = (_e347 * _e351);
            if ((select(0f, 1f, select(((((_e16 * (_e325 * _e351)) * 0.9999962f) - (_e405 - _e406)) > ((((((abs(_e384) + abs(_e385)) + abs(_e386)) + abs(_e120)) + abs(_e13)) + (((((abs(_e368) + abs(_e369)) + abs(_e370)) + abs(_e115)) + abs(_e9)) + (((((abs(_e352) + abs(_e353)) + abs(_e354)) + abs(_e110)) + abs(_e5)) + (_e406 + _e405)))) * 0.0000038146973f)), (_e325 < 0f), !((_e325 > 0f)))) + select(1f, 0f, select((((((_e16 * (_e350 * _e351)) * 1.0000038f) - (_e482 - _e483)) + ((((((abs(_e461) + abs(_e462)) + abs(_e463)) + abs(_e120)) + abs(_e13)) + (((((abs(_e445) + abs(_e446)) + abs(_e447)) + abs(_e115)) + abs(_e9)) + (((((abs(_e429) + abs(_e430)) + abs(_e431)) + abs(_e110)) + abs(_e5)) + (_e483 + _e482)))) * 0.0000038146973f)) > 0f), (_e350 < 0f), !((_e350 > 0f))))) > 0f) {
            } else {
                storage_0_7_[(_e299 + (_e55 * _e22))] = 1u;
            }
            let _e516 = (_e295 + 1u);
            if (_e516 == _e288) {
                break;
            } else {
                member_u002e_sroa_u002e_0_u002e_0_ = _e516;
                continue;
            }
        }
    }
    return;
}
