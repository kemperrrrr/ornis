struct UniformStruct0_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
    f4_: u32,
    f5_: u32,
    f6_: u32,
    f7_: u32,
}

@group(0) @binding(4)
var<uniform> uniform_struct_0_4_: UniformStruct0_;
@group(0) @binding(7)
var<storage, read_write> storage_0_7_: array<f32>;
@group(0) @binding(6)
var<storage> storage_0_6_: array<f32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_scene_gear_phase(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _45_u002e_pn: f32;
    var _45_u002e_pn_1: f32;
    var axis_u002e_sroa_u002e_0_u002e_0_: f32;
    var axis_u002e_sroa_u002e_0_u002e_0_1: f32;
    var axis_u002e_sroa_u002e_6_u002e_0_: f32;
    var axis_u002e_sroa_u002e_6_u002e_0_1: f32;
    var axis_u002e_sroa_u002e_8_u002e_0_: f32;
    var axis_u002e_sroa_u002e_8_u002e_0_1: f32;

    let _e5 = uniform_struct_0_4_.f1_;
    if (global_invocation_id.x < _e5) {
    } else {
        return;
    }
    let _e9 = uniform_struct_0_4_.f3_;
    let _e12 = (_e9 + (global_invocation_id.x * 88u));
    let _e17 = storage_0_7_[(_e12 + 2u)];
    if (u32(_e17) == 10u) {
    } else {
        return;
    }
    let _e25 = storage_0_7_[(_e12 + 80u)];
    let _e29 = ((u32(_e25) * 88u) + _e9);
    let _e32 = storage_0_7_[_e29];
    let _e38 = storage_0_7_[(_e29 + 1u)];
    let _e44 = storage_0_7_[(_e29 + 2u)];
    let _e47 = (u32(_e44) == 2u);
    let _e52 = storage_0_7_[(_e29 + 32u)];
    let _e57 = storage_0_7_[(_e29 + 33u)];
    let _e62 = storage_0_7_[(_e29 + 34u)];
    let _e67 = storage_0_7_[(_e29 + 4u)];
    let _e72 = storage_0_7_[(_e29 + 5u)];
    let _e77 = storage_0_7_[(_e29 + 6u)];
    let _e82 = storage_0_7_[(_e29 + 7u)];
    let _e87 = storage_0_7_[(_e29 + 8u)];
    let _e92 = storage_0_7_[(_e29 + 9u)];
    let _e97 = storage_0_7_[(_e29 + 29u)];
    let _e99 = (u32(_e32) << 3u);
    let _e104 = storage_0_6_[(_e99 | 4u)];
    let _e109 = storage_0_6_[(_e99 | 5u)];
    let _e114 = storage_0_6_[(_e99 | 6u)];
    let _e119 = storage_0_6_[(_e99 | 7u)];
    let _e121 = (u32(_e38) << 3u);
    let _e126 = storage_0_6_[(_e121 | 4u)];
    let _e131 = storage_0_6_[(_e121 | 5u)];
    let _e136 = storage_0_6_[(_e121 | 6u)];
    let _e141 = storage_0_6_[(_e121 | 7u)];
    let _e144 = storage_0_6_[_e99];
    let _e149 = storage_0_6_[(_e99 | 1u)];
    let _e154 = storage_0_6_[(_e99 | 2u)];
    let _e157 = storage_0_6_[_e121];
    let _e162 = storage_0_6_[(_e121 | 1u)];
    let _e167 = storage_0_6_[(_e121 | 2u)];
    let _e172 = (((_e62 * _e109) - (_e57 * _e114)) + (_e52 * _e119));
    let _e177 = (((_e52 * _e114) - (_e62 * _e104)) + (_e57 * _e119));
    let _e182 = (((_e57 * _e104) - (_e52 * _e109)) + (_e62 * _e119));
    let _e188 = (_e52 + (((_e109 * _e182) - (_e114 * _e177)) * 2f));
    let _e194 = (_e57 + (((_e114 * _e172) - (_e104 * _e182)) * 2f));
    let _e200 = (_e62 + (((_e104 * _e177) - (_e109 * _e172)) * 2f));
    let _e202 = length(vec3<f32>(_e188, _e194, _e200));
    if (_e202 > 0.000000001f) {
        axis_u002e_sroa_u002e_0_u002e_0_ = (_e188 / _e202);
        axis_u002e_sroa_u002e_6_u002e_0_ = (_e194 / _e202);
        axis_u002e_sroa_u002e_8_u002e_0_ = (_e200 / _e202);
    } else {
        axis_u002e_sroa_u002e_0_u002e_0_ = 0f;
        axis_u002e_sroa_u002e_6_u002e_0_ = 0f;
        axis_u002e_sroa_u002e_8_u002e_0_ = 1f;
    }
    let _e218 = axis_u002e_sroa_u002e_0_u002e_0_;
    let _e220 = axis_u002e_sroa_u002e_6_u002e_0_;
    let _e222 = axis_u002e_sroa_u002e_8_u002e_0_;
    if _e47 {
        let _e256 = (atan2(dot(vec3<f32>(((_e114 * _e131) + (((_e119 * _e126) - (_e104 * _e141)) - (_e109 * _e136))), ((((_e119 * _e131) + (_e104 * _e136)) - (_e109 * _e141)) - (_e114 * _e126)), (((_e109 * _e126) + ((_e119 * _e136) - (_e104 * _e131))) - (_e114 * _e141))), vec3<f32>(_e52, _e57, _e62)), ((_e114 * _e136) + ((_e109 * _e131) + ((_e104 * _e126) + (_e119 * _e141))))) * 2f);
        _45_u002e_pn_1 = (_e256 - (floor(((_e256 + 3.1415927f) / 6.2831855f)) * 6.2831855f));
    } else {
        let _e270 = (((_e82 * _e136) - (_e92 * _e126)) + (_e87 * _e141));
        let _e276 = (((_e92 * _e131) - (_e87 * _e136)) + (_e82 * _e141));
        let _e287 = (((_e87 * _e126) - (_e82 * _e131)) + (_e92 * _e141));
        let _e303 = (((_e67 * _e114) - (_e77 * _e104)) + (_e72 * _e119));
        let _e309 = (((_e77 * _e109) - (_e72 * _e114)) + (_e67 * _e119));
        let _e320 = (((_e72 * _e104) - (_e67 * _e109)) + (_e77 * _e119));
        _45_u002e_pn_1 = dot(vec3<f32>(_e218, _e220, _e222), vec3<f32>((((_e157 + (_e82 + (((_e131 * _e287) - (_e136 * _e270)) * 2f))) - _e144) - (_e67 + (((_e109 * _e320) - (_e114 * _e303)) * 2f))), (((_e162 + (_e87 + (((_e136 * _e276) - (_e126 * _e287)) * 2f))) - _e149) - (_e72 + (((_e114 * _e309) - (_e104 * _e320)) * 2f))), (((_e167 + (_e92 + (((_e126 * _e270) - (_e131 * _e276)) * 2f))) - _e154) - (_e77 + (((_e104 * _e303) - (_e109 * _e309)) * 2f)))));
    }
    let _e346 = _45_u002e_pn_1;
    let _e347 = (_e346 - _e97);
    let _e349 = (_e12 + 83u);
    let _e352 = storage_0_7_[_e349];
    let _e354 = (_e12 + 85u);
    if _e47 {
    }
    let _e368 = storage_0_7_[(_e12 + 81u)];
    let _e372 = ((u32(_e368) * 88u) + _e9);
    let _e375 = storage_0_7_[_e372];
    let _e381 = storage_0_7_[(_e372 + 1u)];
    let _e387 = storage_0_7_[(_e372 + 2u)];
    let _e390 = (u32(_e387) == 2u);
    let _e395 = storage_0_7_[(_e372 + 32u)];
    let _e400 = storage_0_7_[(_e372 + 33u)];
    let _e405 = storage_0_7_[(_e372 + 34u)];
    let _e410 = storage_0_7_[(_e372 + 4u)];
    let _e415 = storage_0_7_[(_e372 + 5u)];
    let _e420 = storage_0_7_[(_e372 + 6u)];
    let _e425 = storage_0_7_[(_e372 + 7u)];
    let _e430 = storage_0_7_[(_e372 + 8u)];
    let _e435 = storage_0_7_[(_e372 + 9u)];
    let _e440 = storage_0_7_[(_e372 + 29u)];
    let _e442 = (u32(_e375) << 3u);
    let _e447 = storage_0_6_[(_e442 | 4u)];
    let _e452 = storage_0_6_[(_e442 | 5u)];
    let _e457 = storage_0_6_[(_e442 | 6u)];
    let _e462 = storage_0_6_[(_e442 | 7u)];
    let _e464 = (u32(_e381) << 3u);
    let _e469 = storage_0_6_[(_e464 | 4u)];
    let _e474 = storage_0_6_[(_e464 | 5u)];
    let _e479 = storage_0_6_[(_e464 | 6u)];
    let _e484 = storage_0_6_[(_e464 | 7u)];
    let _e487 = storage_0_6_[_e442];
    let _e492 = storage_0_6_[(_e442 | 1u)];
    let _e497 = storage_0_6_[(_e442 | 2u)];
    let _e500 = storage_0_6_[_e464];
    let _e505 = storage_0_6_[(_e464 | 1u)];
    let _e510 = storage_0_6_[(_e464 | 2u)];
    let _e515 = (((_e405 * _e452) - (_e400 * _e457)) + (_e395 * _e462));
    let _e520 = (((_e395 * _e457) - (_e405 * _e447)) + (_e400 * _e462));
    let _e525 = (((_e400 * _e447) - (_e395 * _e452)) + (_e405 * _e462));
    let _e531 = (_e395 + (((_e452 * _e525) - (_e457 * _e520)) * 2f));
    let _e537 = (_e400 + (((_e457 * _e515) - (_e447 * _e525)) * 2f));
    let _e543 = (_e405 + (((_e447 * _e520) - (_e452 * _e515)) * 2f));
    let _e545 = length(vec3<f32>(_e531, _e537, _e543));
    if (_e545 > 0.000000001f) {
        axis_u002e_sroa_u002e_0_u002e_0_1 = (_e531 / _e545);
        axis_u002e_sroa_u002e_6_u002e_0_1 = (_e537 / _e545);
        axis_u002e_sroa_u002e_8_u002e_0_1 = (_e543 / _e545);
    } else {
        axis_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        axis_u002e_sroa_u002e_6_u002e_0_1 = 0f;
        axis_u002e_sroa_u002e_8_u002e_0_1 = 1f;
    }
    let _e561 = axis_u002e_sroa_u002e_0_u002e_0_1;
    let _e563 = axis_u002e_sroa_u002e_6_u002e_0_1;
    let _e565 = axis_u002e_sroa_u002e_8_u002e_0_1;
    if _e390 {
        let _e599 = (atan2(dot(vec3<f32>(((_e457 * _e474) + (((_e462 * _e469) - (_e447 * _e484)) - (_e452 * _e479))), ((((_e462 * _e474) + (_e447 * _e479)) - (_e452 * _e484)) - (_e457 * _e469)), (((_e452 * _e469) + ((_e462 * _e479) - (_e447 * _e474))) - (_e457 * _e484))), vec3<f32>(_e395, _e400, _e405)), ((_e457 * _e479) + ((_e452 * _e474) + ((_e447 * _e469) + (_e462 * _e484))))) * 2f);
        _45_u002e_pn = (_e599 - (floor(((_e599 + 3.1415927f) / 6.2831855f)) * 6.2831855f));
    } else {
        let _e613 = (((_e425 * _e479) - (_e435 * _e469)) + (_e430 * _e484));
        let _e619 = (((_e435 * _e474) - (_e430 * _e479)) + (_e425 * _e484));
        let _e630 = (((_e430 * _e469) - (_e425 * _e474)) + (_e435 * _e484));
        let _e646 = (((_e410 * _e457) - (_e420 * _e447)) + (_e415 * _e462));
        let _e652 = (((_e420 * _e452) - (_e415 * _e457)) + (_e410 * _e462));
        let _e663 = (((_e415 * _e447) - (_e410 * _e452)) + (_e420 * _e462));
        _45_u002e_pn = dot(vec3<f32>(_e561, _e563, _e565), vec3<f32>((((_e500 + (_e425 + (((_e474 * _e630) - (_e479 * _e613)) * 2f))) - _e487) - (_e410 + (((_e452 * _e663) - (_e457 * _e646)) * 2f))), (((_e505 + (_e430 + (((_e479 * _e619) - (_e469 * _e630)) * 2f))) - _e492) - (_e415 + (((_e457 * _e652) - (_e447 * _e663)) * 2f))), (((_e510 + (_e435 + (((_e469 * _e613) - (_e474 * _e619)) * 2f))) - _e497) - (_e420 + (((_e447 * _e646) - (_e452 * _e652)) * 2f)))));
    }
    let _e689 = _45_u002e_pn;
    let _e690 = (_e689 - _e440);
    let _e695 = storage_0_7_[(_e12 + 84u)];
    if _e390 {
    }
    let _e709 = storage_0_7_[_e349];
    let _e711 = (_e12 + 84u);
    let _e714 = storage_0_7_[_e711];
    let _e717 = storage_0_7_[_e354];
    let _e719 = (_e12 + 86u);
    let _e722 = storage_0_7_[_e719];
    storage_0_7_[_e349] = _e347;
    storage_0_7_[_e711] = _e690;
    if _e47 {
        let _e727 = (_e347 - _e709);
        _0_u002e_sroa_u002e_0_u002e_0_1 = (_e717 + (_e727 - (floor(((_e727 + 3.1415927f) / 6.2831855f)) * 6.2831855f)));
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_1 = _e347;
    }
    let _e740 = _0_u002e_sroa_u002e_0_u002e_0_1;
    storage_0_7_[_e354] = _e740;
    if _e390 {
        let _e743 = (_e690 - _e714);
        _0_u002e_sroa_u002e_0_u002e_0_ = (_e722 + (_e743 - (floor(((_e743 + 3.1415927f) / 6.2831855f)) * 6.2831855f)));
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_ = _e690;
    }
    let _e756 = _0_u002e_sroa_u002e_0_u002e_0_;
    storage_0_7_[_e719] = _e756;
    return;
}
