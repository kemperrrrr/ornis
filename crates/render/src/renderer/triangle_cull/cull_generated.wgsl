struct UniformStruct1_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
    f4_: u32,
    f5_: u32,
    f6_: u32,
    f7_: u32,
    f8_: u32,
    f9_: u32,
    f10_: u32,
    f11_: u32,
}

struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
}

@group(0) @binding(3)
var<uniform> uniform_struct_0_3_: UniformStruct1_;
@group(1) @binding(1)
var<storage> storage_1_1_: array<u32>;
@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<u32>;
@group(1) @binding(0)
var<storage> storage_1_0_: array<f32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;

@compute @workgroup_size(64, 1, 1)
fn cs_main(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    let _e4 = uniform_struct_0_3_.f0_;
    let _e7 = uniform_struct_0_3_.f1_;
    let _e10 = uniform_struct_0_3_.f2_;
    let _e13 = uniform_struct_0_3_.f3_;
    let _e15 = (_e13 * 52u);
    let _e18 = uniform_struct_0_3_.f4_;
    let _e21 = uniform_struct_0_3_.f5_;
    let _e24 = uniform_struct_0_3_.f6_;
    let _e25 = f32(_e24);
    let _e28 = uniform_struct_0_3_.f7_;
    let _e29 = f32(_e28);
    let _e32 = uniform_struct_0_3_.f8_;
    if (global_invocation_id.x < _e7) {
    } else {
        return;
    }
    let _e35 = (global_invocation_id.x * 3u);
    let _e36 = (_e4 + _e35);
    let _e37 = (_e10 + _e35);
    let _e40 = storage_1_1_[_e4];
    storage_0_2_[_e37] = _e40;
    let _e44 = (_e37 + 1u);
    storage_0_2_[_e44] = _e40;
    let _e48 = (_e37 + 2u);
    storage_0_2_[_e48] = _e40;
    let _e53 = storage_1_1_[_e36];
    let _e58 = storage_1_1_[(_e36 + 1u)];
    let _e63 = storage_1_1_[(_e36 + 2u)];
    if ((_e53 == _e63) | ((_e53 == _e58) | (_e58 == _e63))) {
        return;
    }
    let _e70 = ((_e53 + _e21) * _e18);
    let _e73 = storage_1_0_[_e70];
    let _e78 = storage_1_0_[(_e70 + 1u)];
    let _e83 = storage_1_0_[(_e70 + 2u)];
    let _e86 = storage_0_1_[_e15];
    let _e89 = (_e15 + 4u);
    let _e92 = storage_0_1_[_e89];
    let _e96 = (_e15 + 8u);
    let _e99 = storage_0_1_[_e96];
    let _e103 = (_e15 + 12u);
    let _e106 = storage_0_1_[_e103];
    let _e107 = (_e106 + (((_e73 * _e86) + (_e78 * _e92)) + (_e83 * _e99)));
    let _e109 = (_e15 | 1u);
    let _e112 = storage_0_1_[_e109];
    let _e115 = (_e15 + 5u);
    let _e118 = storage_0_1_[_e115];
    let _e122 = (_e15 + 9u);
    let _e125 = storage_0_1_[_e122];
    let _e129 = (_e15 + 13u);
    let _e132 = storage_0_1_[_e129];
    let _e133 = (_e132 + (((_e73 * _e112) + (_e78 * _e118)) + (_e83 * _e125)));
    let _e135 = (_e15 | 2u);
    let _e138 = storage_0_1_[_e135];
    let _e141 = (_e15 + 6u);
    let _e144 = storage_0_1_[_e141];
    let _e148 = (_e15 + 10u);
    let _e151 = storage_0_1_[_e148];
    let _e155 = (_e15 + 14u);
    let _e158 = storage_0_1_[_e155];
    let _e159 = (_e158 + (((_e73 * _e138) + (_e78 * _e144)) + (_e83 * _e151)));
    let _e163 = uniform_struct_0_0_.f0_.x;
    let _e168 = uniform_struct_0_0_.f1_.x;
    let _e174 = uniform_struct_0_0_.f2_.x;
    let _e180 = uniform_struct_0_0_.f3_.x;
    let _e181 = (_e180 + (((_e107 * _e163) + (_e133 * _e168)) + (_e159 * _e174)));
    let _e185 = uniform_struct_0_0_.f0_.y;
    let _e190 = uniform_struct_0_0_.f1_.y;
    let _e196 = uniform_struct_0_0_.f2_.y;
    let _e202 = uniform_struct_0_0_.f3_.y;
    let _e203 = (_e202 + (((_e107 * _e185) + (_e133 * _e190)) + (_e159 * _e196)));
    let _e207 = uniform_struct_0_0_.f0_.z;
    let _e212 = uniform_struct_0_0_.f1_.z;
    let _e218 = uniform_struct_0_0_.f2_.z;
    let _e224 = uniform_struct_0_0_.f3_.z;
    let _e229 = uniform_struct_0_0_.f0_.w;
    let _e234 = uniform_struct_0_0_.f1_.w;
    let _e240 = uniform_struct_0_0_.f2_.w;
    let _e246 = uniform_struct_0_0_.f3_.w;
    let _e247 = (_e246 + (((_e107 * _e229) + (_e133 * _e234)) + (_e159 * _e240)));
    let _e249 = ((_e58 + _e21) * _e18);
    let _e252 = storage_1_0_[_e249];
    let _e257 = storage_1_0_[(_e249 + 1u)];
    let _e262 = storage_1_0_[(_e249 + 2u)];
    let _e265 = storage_0_1_[_e15];
    let _e269 = storage_0_1_[_e89];
    let _e274 = storage_0_1_[_e96];
    let _e279 = storage_0_1_[_e103];
    let _e280 = (_e279 + (((_e252 * _e265) + (_e257 * _e269)) + (_e262 * _e274)));
    let _e283 = storage_0_1_[_e109];
    let _e287 = storage_0_1_[_e115];
    let _e292 = storage_0_1_[_e122];
    let _e297 = storage_0_1_[_e129];
    let _e298 = (_e297 + (((_e252 * _e283) + (_e257 * _e287)) + (_e262 * _e292)));
    let _e301 = storage_0_1_[_e135];
    let _e305 = storage_0_1_[_e141];
    let _e310 = storage_0_1_[_e148];
    let _e315 = storage_0_1_[_e155];
    let _e316 = (_e315 + (((_e252 * _e301) + (_e257 * _e305)) + (_e262 * _e310)));
    let _e320 = uniform_struct_0_0_.f0_.x;
    let _e325 = uniform_struct_0_0_.f1_.x;
    let _e331 = uniform_struct_0_0_.f2_.x;
    let _e337 = uniform_struct_0_0_.f3_.x;
    let _e338 = (_e337 + (((_e280 * _e320) + (_e298 * _e325)) + (_e316 * _e331)));
    let _e342 = uniform_struct_0_0_.f0_.y;
    let _e347 = uniform_struct_0_0_.f1_.y;
    let _e353 = uniform_struct_0_0_.f2_.y;
    let _e359 = uniform_struct_0_0_.f3_.y;
    let _e360 = (_e359 + (((_e280 * _e342) + (_e298 * _e347)) + (_e316 * _e353)));
    let _e364 = uniform_struct_0_0_.f0_.z;
    let _e369 = uniform_struct_0_0_.f1_.z;
    let _e375 = uniform_struct_0_0_.f2_.z;
    let _e381 = uniform_struct_0_0_.f3_.z;
    let _e386 = uniform_struct_0_0_.f0_.w;
    let _e391 = uniform_struct_0_0_.f1_.w;
    let _e397 = uniform_struct_0_0_.f2_.w;
    let _e403 = uniform_struct_0_0_.f3_.w;
    let _e404 = (_e403 + (((_e280 * _e386) + (_e298 * _e391)) + (_e316 * _e397)));
    let _e406 = ((_e63 + _e21) * _e18);
    let _e409 = storage_1_0_[_e406];
    let _e414 = storage_1_0_[(_e406 + 1u)];
    let _e419 = storage_1_0_[(_e406 + 2u)];
    let _e422 = storage_0_1_[_e15];
    let _e426 = storage_0_1_[_e89];
    let _e431 = storage_0_1_[_e96];
    let _e436 = storage_0_1_[_e103];
    let _e437 = (_e436 + (((_e409 * _e422) + (_e414 * _e426)) + (_e419 * _e431)));
    let _e440 = storage_0_1_[_e109];
    let _e444 = storage_0_1_[_e115];
    let _e449 = storage_0_1_[_e122];
    let _e454 = storage_0_1_[_e129];
    let _e455 = (_e454 + (((_e409 * _e440) + (_e414 * _e444)) + (_e419 * _e449)));
    let _e458 = storage_0_1_[_e135];
    let _e462 = storage_0_1_[_e141];
    let _e467 = storage_0_1_[_e148];
    let _e472 = storage_0_1_[_e155];
    let _e473 = (_e472 + (((_e409 * _e458) + (_e414 * _e462)) + (_e419 * _e467)));
    let _e477 = uniform_struct_0_0_.f0_.x;
    let _e482 = uniform_struct_0_0_.f1_.x;
    let _e488 = uniform_struct_0_0_.f2_.x;
    let _e494 = uniform_struct_0_0_.f3_.x;
    let _e495 = (_e494 + (((_e437 * _e477) + (_e455 * _e482)) + (_e473 * _e488)));
    let _e499 = uniform_struct_0_0_.f0_.y;
    let _e504 = uniform_struct_0_0_.f1_.y;
    let _e510 = uniform_struct_0_0_.f2_.y;
    let _e516 = uniform_struct_0_0_.f3_.y;
    let _e517 = (_e516 + (((_e437 * _e499) + (_e455 * _e504)) + (_e473 * _e510)));
    let _e521 = uniform_struct_0_0_.f0_.z;
    let _e526 = uniform_struct_0_0_.f1_.z;
    let _e532 = uniform_struct_0_0_.f2_.z;
    let _e538 = uniform_struct_0_0_.f3_.z;
    let _e543 = uniform_struct_0_0_.f0_.w;
    let _e548 = uniform_struct_0_0_.f1_.w;
    let _e554 = uniform_struct_0_0_.f2_.w;
    let _e560 = uniform_struct_0_0_.f3_.w;
    let _e561 = (_e560 + (((_e437 * _e543) + (_e455 * _e548)) + (_e473 * _e554)));
    let _e565 = ((0.125f / _e25) + 1f);
    let _e569 = ((0.125f / _e29) + 1f);
    let _e570 = (_e565 * _e247);
    let _e571 = (_e181 + _e570);
    let _e572 = (_e565 * _e404);
    let _e573 = (_e338 + _e572);
    let _e575 = select(_e571, _e573, (_e573 > _e571));
    let _e576 = (_e565 * _e561);
    let _e577 = (_e495 + _e576);
    let _e579 = select(_e575, _e577, (_e577 > _e575));
    let _e580 = (_e570 - _e181);
    let _e581 = (_e572 - _e338);
    let _e583 = select(_e580, _e581, (_e581 > _e580));
    let _e584 = (_e576 - _e495);
    let _e586 = select(_e583, _e584, (_e584 > _e583));
    let _e587 = (_e569 * _e247);
    let _e588 = (_e203 + _e587);
    let _e589 = (_e569 * _e404);
    let _e590 = (_e360 + _e589);
    let _e592 = select(_e588, _e590, (_e590 > _e588));
    let _e593 = (_e569 * _e561);
    let _e594 = (_e517 + _e593);
    let _e596 = select(_e592, _e594, (_e594 > _e592));
    let _e597 = (_e587 - _e203);
    let _e598 = (_e589 - _e360);
    let _e600 = select(_e597, _e598, (_e598 > _e597));
    let _e601 = (_e593 - _e517);
    let _e603 = select(_e600, _e601, (_e601 > _e600));
    let _e607 = ((_e224 + (((_e107 * _e207) + (_e133 * _e212)) + (_e159 * _e218))) + (abs(_e247) * 0.0009765625f));
    let _e611 = ((_e381 + (((_e280 * _e364) + (_e298 * _e369)) + (_e316 * _e375))) + (abs(_e404) * 0.0009765625f));
    let _e613 = select(_e607, _e611, (_e611 > _e607));
    let _e617 = ((_e538 + (((_e437 * _e521) + (_e455 * _e526)) + (_e473 * _e532))) + (abs(_e561) * 0.0009765625f));
    let _e619 = select(_e613, _e617, (_e617 > _e613));
    let _e621 = select(_e579, _e586, (_e586 < _e579));
    let _e623 = select(_e596, _e603, (_e603 < _e596));
    let _e625 = select(_e623, _e619, (_e619 < _e623));
    if (select(_e621, _e625, (_e625 < _e621)) < 0f) {
        return;
    }
    let _e631 = select(_e247, _e404, (_e404 < _e247));
    if (select(_e631, _e561, (_e561 < _e631)) > 0.000001f) {
        let _e637 = (_e25 * 0.5f);
        let _e639 = (_e29 * 0.5f);
        let _e642 = (_e637 + (_e637 * (_e181 / _e247)));
        let _e645 = (_e639 + (_e639 * (_e203 / _e247)));
        let _e648 = (_e637 + (_e637 * (_e338 / _e404)));
        let _e651 = (_e639 + (_e639 * (_e360 / _e404)));
        let _e654 = (_e637 + (_e637 * (_e495 / _e561)));
        let _e657 = (_e639 + (_e639 * (_e517 / _e561)));
        let _e658 = (_e648 - _e642);
        let _e659 = (_e651 - _e645);
        let _e660 = (_e654 - _e642);
        let _e661 = (_e657 - _e645);
        if (((((_e658 * _e661) - (_e659 * _e660)) + ((((abs(_e658) + abs(_e659)) + abs(_e660)) + abs(_e661)) * 0.125f)) + 0.015625f) < 0f) {
            return;
        }
        if (_e32 == 0u) {
            storage_0_2_[_e37] = _e53;
            storage_0_2_[_e44] = _e58;
            storage_0_2_[_e48] = _e63;
        } else {
            let _e688 = select(_e642, _e648, (_e648 < _e642));
            let _e692 = select(_e642, _e648, (_e648 > _e642));
            if (ceil(((select(_e688, _e654, (_e654 < _e688)) + -0.0625f) + -0.5f)) > floor(((select(_e692, _e654, (_e654 > _e692)) + 0.0625f) + -0.5f))) {
                return;
            }
            let _e707 = select(_e645, _e651, (_e651 < _e645));
            let _e711 = select(_e645, _e651, (_e651 > _e645));
            if (ceil(((select(_e707, _e657, (_e657 < _e707)) + -0.0625f) + -0.5f)) > floor(((select(_e711, _e657, (_e657 > _e711)) + 0.0625f) + -0.5f))) {
                return;
            }
            storage_0_2_[_e37] = _e53;
            storage_0_2_[_e44] = _e58;
            storage_0_2_[_e48] = _e63;
        }
    } else {
        storage_0_2_[_e37] = _e53;
        storage_0_2_[_e44] = _e58;
        storage_0_2_[_e48] = _e63;
    }
    return;
}
