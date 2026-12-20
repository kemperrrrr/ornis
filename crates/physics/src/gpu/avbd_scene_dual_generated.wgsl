struct UniformStruct0_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
}

@group(0) @binding(7)
var<storage, read_write> storage_0_7_: array<f32>;
@group(0) @binding(6)
var<storage> storage_0_6_: array<f32>;
@group(0) @binding(0)
var<storage> storage_0_0_: array<f32>;
@group(0) @binding(4)
var<uniform> uniform_struct_0_4_: UniformStruct0_;

fn _RINvCs_14ornis_gpu_avbd15joint_dual_laneNtNtCs_16ornis_gpu_shader6access9ReadWriteEB2_(index: u32, joints_off: u32) {
    var _188_u002e_sink: u32;
    var _274_u002e_sink: f32;
    var _277_u002e_sink: f32;
    var _45_u002e_pn: f32;
    var _45_u002e_pn_1: f32;
    var _8_u002e_sink: u32;
    var axis0_u002e_sroa_u002e_0_u002e_0_: f32;
    var axis0_u002e_sroa_u002e_0_u002e_0_1: f32;
    var axis0_u002e_sroa_u002e_5_u002e_0_: f32;
    var axis0_u002e_sroa_u002e_5_u002e_0_1: f32;
    var axis0_u002e_sroa_u002e_7_u002e_0_: f32;
    var axis0_u002e_sroa_u002e_7_u002e_0_1: f32;
    var axis_a_u002e_sroa_u002e_0_u002e_0_: f32;
    var axis_a_u002e_sroa_u002e_6_u002e_0_: f32;
    var axis_a_u002e_sroa_u002e_7_u002e_0_: f32;
    var axis_b_u002e_sroa_u002e_0_u002e_0_: f32;
    var axis_b_u002e_sroa_u002e_6_u002e_0_: f32;
    var axis_b_u002e_sroa_u002e_7_u002e_0_: f32;
    var axis_u002e_sroa_u002e_0_u002e_0_: f32;
    var axis_u002e_sroa_u002e_0_u002e_0_1: f32;
    var axis_u002e_sroa_u002e_6_u002e_0_: f32;
    var axis_u002e_sroa_u002e_6_u002e_0_1: f32;
    var axis_u002e_sroa_u002e_8_u002e_0_: f32;
    var axis_u002e_sroa_u002e_8_u002e_0_1: f32;
    var diff0_u002e_sroa_u002e_0_u002e_0_: f32;
    var diff0_u002e_sroa_u002e_5_u002e_0_: f32;
    var diff0_u002e_sroa_u002e_7_u002e_0_: f32;
    var diff_u002e_sroa_u002e_0_u002e_0_: f32;
    var diff_u002e_sroa_u002e_0_u002e_0_1: f32;
    var diff_u002e_sroa_u002e_5_u002e_0_: f32;
    var diff_u002e_sroa_u002e_5_u002e_0_1: f32;
    var diff_u002e_sroa_u002e_7_u002e_0_: f32;
    var diff_u002e_sroa_u002e_7_u002e_0_1: f32;
    var dir_u002e_sroa_u002e_0_u002e_0_: f32;
    var dir_u002e_sroa_u002e_5_u002e_0_: f32;
    var dir_u002e_sroa_u002e_7_u002e_0_: f32;
    var dual: array<u32, 124>;
    var dual2_u002e_sroa_u002e_0_u002e_0_: f32;
    var dual4_u002e_sroa_u002e_0_u002e_0_: f32;
    var dual_u002e_sroa_u002e_0_u002e_0_: f32;
    var dual_u002e_sroa_u002e_0_u002e_0_1: f32;
    var e: array<u32, 3>;
    var e2_: array<u32, 3>;
    var frames: array<u32, 24>;
    var lam: array<u32, 3>;
    var lam_1: array<u32, 3>;
    var lam_a: array<u32, 3>;
    var lam_u002e_sroa_u002e_0_u002e_0_1: f32;
    var lam_u002e_sroa_u002e_0_u002e_0_2: f32;
    var lam_u002e_sroa_u002e_10_u002e_0_: f32;
    var lam_u002e_sroa_u002e_6_u002e_0_: f32;
    var lam_u002e_sroa_u002e_6_u002e_0_1: f32;
    var lane2_u002e_sroa_u002e_0_u002e_0_: u32;
    var lane_u002e_sroa_u002e_0_u002e_0_: u32;
    var pen: array<u32, 3>;
    var pen_1: array<u32, 3>;
    var pen_a: array<u32, 3>;
    var pen_u002e_sroa_u002e_0_u002e_0_1: f32;
    var pen_u002e_sroa_u002e_0_u002e_0_2: f32;
    var pen_u002e_sroa_u002e_10_u002e_0_: f32;
    var pen_u002e_sroa_u002e_6_u002e_0_: f32;
    var pen_u002e_sroa_u002e_6_u002e_0_1: f32;
    var raw_u002e_sroa_u002e_0_u002e_1_: f32;
    var raw_u002e_sroa_u002e_0_u002e_1_1: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_2: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_3: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_2: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_3: f32;
    var spin_u002e_sroa_u002e_6_u002e_0_: f32;
    var spin_u002e_sroa_u002e_6_u002e_0_1: f32;
    var sroa_u002e_0_u002e_0_: u32;
    var sroa_u002e_0_u002e_0_1: u32;
    var state_u002e_sroa_u002e_0_u002e_0_: u32;
    var state_u002e_sroa_u002e_0_u002e_0_1: u32;
    var state_u002e_sroa_u002e_0_u002e_0_2: u32;
    var state_u002e_sroa_u002e_0_u002e_0_3: u32;
    var t1_u002e_sroa_u002e_0_u002e_0_1: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_2: f32;
    var t1_u002e_sroa_u002e_6_u002e_0_: f32;
    var t1_u002e_sroa_u002e_6_u002e_0_1: f32;
    var t1_u002e_sroa_u002e_9_u002e_0_: f32;
    var t1_u002e_sroa_u002e_9_u002e_0_1: f32;
    var u002e_sink: f32;
    var u002e_sink1_: f32;
    var u002e_sink2_: f32;
    var violation_u002e_sroa_u002e_0_u002e_0_: f32;
    var violation_u002e_sroa_u002e_0_u002e_0_1: f32;
    var violation_u002e_sroa_u002e_0_u002e_0_2: f32;
    var violation_u002e_sroa_u002e_0_u002e_0_3: f32;
    var wa0_u002e_sroa_u002e_0_u002e_0_: f32;
    var wa0_u002e_sroa_u002e_5_u002e_0_: f32;
    var wa0_u002e_sroa_u002e_7_u002e_0_: f32;
    var wa1_u002e_sroa_u002e_0_u002e_0_: f32;
    var wa1_u002e_sroa_u002e_5_u002e_0_: f32;
    var wa1_u002e_sroa_u002e_7_u002e_0_: f32;
    var wa_u002e_sroa_u002e_0_u002e_0_: f32;
    var wa_u002e_sroa_u002e_0_u002e_0_1: f32;
    var wa_u002e_sroa_u002e_6_u002e_0_: f32;
    var wa_u002e_sroa_u002e_7_u002e_0_: f32;
    var wa_u002e_sroa_u002e_8_u002e_0_: f32;
    var wa_u002e_sroa_u002e_9_u002e_0_: f32;

    let _e14 = (joints_off + (index * 88u));
    let _e17 = storage_0_7_[_e14];
    let _e18 = u32(_e17);
    let _e23 = storage_0_7_[(_e14 + 1u)];
    let _e24 = u32(_e23);
    let _e29 = storage_0_7_[(_e14 + 2u)];
    let _e30 = u32(_e29);
    let _e35 = storage_0_7_[(_e14 + 80u)];
    let _e39 = ((u32(_e35) * 88u) + joints_off);
    let _e42 = storage_0_7_[_e39];
    let _e43 = u32(_e42);
    let _e48 = storage_0_7_[(_e39 + 1u)];
    let _e49 = u32(_e48);
    let _e54 = storage_0_7_[(_e39 + 2u)];
    let _e57 = (u32(_e54) == 2u);
    let _e65 = storage_0_7_[(_e39 + 32u)];
    let _e70 = storage_0_7_[(_e39 + 33u)];
    let _e75 = storage_0_7_[(_e39 + 34u)];
    let _e80 = storage_0_7_[(_e39 + 4u)];
    let _e85 = storage_0_7_[(_e39 + 5u)];
    let _e90 = storage_0_7_[(_e39 + 6u)];
    let _e95 = storage_0_7_[(_e39 + 7u)];
    let _e100 = storage_0_7_[(_e39 + 8u)];
    let _e105 = storage_0_7_[(_e39 + 9u)];
    let _e110 = storage_0_7_[(_e39 + 29u)];
    let _e112 = (_e43 << 3u);
    let _e117 = storage_0_6_[(_e112 | 4u)];
    let _e122 = storage_0_6_[(_e112 | 5u)];
    let _e127 = storage_0_6_[(_e112 | 6u)];
    let _e132 = storage_0_6_[(_e112 | 7u)];
    let _e134 = (_e49 << 3u);
    let _e139 = storage_0_6_[(_e134 | 4u)];
    let _e144 = storage_0_6_[(_e134 | 5u)];
    let _e149 = storage_0_6_[(_e134 | 6u)];
    let _e154 = storage_0_6_[(_e134 | 7u)];
    let _e157 = storage_0_6_[_e112];
    let _e162 = storage_0_6_[(_e112 | 1u)];
    let _e167 = storage_0_6_[(_e112 | 2u)];
    let _e170 = storage_0_6_[_e134];
    let _e175 = storage_0_6_[(_e134 | 1u)];
    let _e180 = storage_0_6_[(_e134 | 2u)];
    let _e185 = (((_e75 * _e122) - (_e70 * _e127)) + (_e65 * _e132));
    let _e190 = (((_e65 * _e127) - (_e75 * _e117)) + (_e70 * _e132));
    let _e195 = (((_e70 * _e117) - (_e65 * _e122)) + (_e75 * _e132));
    let _e201 = (_e65 + (((_e122 * _e195) - (_e127 * _e190)) * 2f));
    let _e207 = (_e70 + (((_e127 * _e185) - (_e117 * _e195)) * 2f));
    let _e213 = (_e75 + (((_e117 * _e190) - (_e122 * _e185)) * 2f));
    let _e215 = length(vec3<f32>(_e201, _e207, _e213));
    if (_e215 > 0.000000001f) {
        axis_u002e_sroa_u002e_0_u002e_0_1 = (_e201 / _e215);
        axis_u002e_sroa_u002e_6_u002e_0_1 = (_e207 / _e215);
        axis_u002e_sroa_u002e_8_u002e_0_1 = (_e213 / _e215);
    } else {
        axis_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        axis_u002e_sroa_u002e_6_u002e_0_1 = 0f;
        axis_u002e_sroa_u002e_8_u002e_0_1 = 1f;
    }
    let _e231 = axis_u002e_sroa_u002e_0_u002e_0_1;
    let _e233 = axis_u002e_sroa_u002e_6_u002e_0_1;
    let _e235 = axis_u002e_sroa_u002e_8_u002e_0_1;
    let _e240 = (((_e90 * _e122) - (_e85 * _e127)) + (_e80 * _e132));
    let _e245 = (((_e80 * _e127) - (_e90 * _e117)) + (_e85 * _e132));
    let _e250 = (((_e85 * _e117) - (_e80 * _e122)) + (_e90 * _e132));
    let _e256 = (_e80 + (((_e122 * _e250) - (_e127 * _e245)) * 2f));
    let _e262 = (_e85 + (((_e127 * _e240) - (_e117 * _e250)) * 2f));
    let _e268 = (_e90 + (((_e117 * _e245) - (_e122 * _e240)) * 2f));
    let _e273 = (((_e105 * _e144) - (_e100 * _e149)) + (_e95 * _e154));
    let _e278 = (((_e95 * _e149) - (_e105 * _e139)) + (_e100 * _e154));
    let _e283 = (((_e100 * _e139) - (_e95 * _e144)) + (_e105 * _e154));
    let _e289 = (_e95 + (((_e144 * _e283) - (_e149 * _e278)) * 2f));
    let _e295 = (_e100 + (((_e149 * _e273) - (_e139 * _e283)) * 2f));
    let _e301 = (_e105 + (((_e139 * _e278) - (_e144 * _e273)) * 2f));
    if _e57 {
        let _e335 = (atan2(dot(vec3<f32>(((_e127 * _e144) + (((_e132 * _e139) - (_e117 * _e154)) - (_e122 * _e149))), ((((_e132 * _e144) + (_e117 * _e149)) - (_e122 * _e154)) - (_e127 * _e139)), (((_e122 * _e139) + ((_e132 * _e149) - (_e117 * _e144))) - (_e127 * _e154))), vec3<f32>(_e65, _e70, _e75)), ((_e127 * _e149) + ((_e122 * _e144) + ((_e117 * _e139) + (_e132 * _e154))))) * 2f);
        _45_u002e_pn_1 = (_e335 - (floor(((_e335 + 3.1415927f) / 6.2831855f)) * 6.2831855f));
    } else {
        _45_u002e_pn_1 = dot(vec3<f32>(_e231, _e233, _e235), vec3<f32>((((_e170 + _e289) - _e157) - _e256), (((_e175 + _e295) - _e162) - _e262), (((_e180 + _e301) - _e167) - _e268)));
    }
    let _e359 = _45_u002e_pn_1;
    let _e360 = (_e359 - _e110);
    let _e365 = storage_0_7_[(_e14 + 83u)];
    let _e370 = storage_0_7_[(_e14 + 85u)];
    if _e57 {
        let _e371 = (_e360 - _e365);
        raw_u002e_sroa_u002e_0_u002e_1_ = (_e370 + (_e371 - (floor(((_e371 + 3.1415927f) / 6.2831855f)) * 6.2831855f)));
    } else {
        raw_u002e_sroa_u002e_0_u002e_1_ = _e360;
    }
    let _e384 = raw_u002e_sroa_u002e_0_u002e_1_;
    let _e389 = storage_0_7_[(_e14 + 81u)];
    let _e393 = ((u32(_e389) * 88u) + joints_off);
    let _e396 = storage_0_7_[_e393];
    let _e397 = u32(_e396);
    let _e402 = storage_0_7_[(_e393 + 1u)];
    let _e403 = u32(_e402);
    let _e408 = storage_0_7_[(_e393 + 2u)];
    let _e411 = (u32(_e408) == 2u);
    let _e419 = storage_0_7_[(_e393 + 32u)];
    let _e424 = storage_0_7_[(_e393 + 33u)];
    let _e429 = storage_0_7_[(_e393 + 34u)];
    let _e434 = storage_0_7_[(_e393 + 4u)];
    let _e439 = storage_0_7_[(_e393 + 5u)];
    let _e444 = storage_0_7_[(_e393 + 6u)];
    let _e449 = storage_0_7_[(_e393 + 7u)];
    let _e454 = storage_0_7_[(_e393 + 8u)];
    let _e459 = storage_0_7_[(_e393 + 9u)];
    let _e464 = storage_0_7_[(_e393 + 29u)];
    let _e466 = (_e397 << 3u);
    let _e471 = storage_0_6_[(_e466 | 4u)];
    let _e476 = storage_0_6_[(_e466 | 5u)];
    let _e481 = storage_0_6_[(_e466 | 6u)];
    let _e486 = storage_0_6_[(_e466 | 7u)];
    let _e488 = (_e403 << 3u);
    let _e493 = storage_0_6_[(_e488 | 4u)];
    let _e498 = storage_0_6_[(_e488 | 5u)];
    let _e503 = storage_0_6_[(_e488 | 6u)];
    let _e508 = storage_0_6_[(_e488 | 7u)];
    let _e511 = storage_0_6_[_e466];
    let _e516 = storage_0_6_[(_e466 | 1u)];
    let _e521 = storage_0_6_[(_e466 | 2u)];
    let _e524 = storage_0_6_[_e488];
    let _e529 = storage_0_6_[(_e488 | 1u)];
    let _e534 = storage_0_6_[(_e488 | 2u)];
    let _e539 = (((_e429 * _e476) - (_e424 * _e481)) + (_e419 * _e486));
    let _e544 = (((_e419 * _e481) - (_e429 * _e471)) + (_e424 * _e486));
    let _e549 = (((_e424 * _e471) - (_e419 * _e476)) + (_e429 * _e486));
    let _e555 = (_e419 + (((_e476 * _e549) - (_e481 * _e544)) * 2f));
    let _e561 = (_e424 + (((_e481 * _e539) - (_e471 * _e549)) * 2f));
    let _e567 = (_e429 + (((_e471 * _e544) - (_e476 * _e539)) * 2f));
    let _e569 = length(vec3<f32>(_e555, _e561, _e567));
    if (_e569 > 0.000000001f) {
        axis_u002e_sroa_u002e_0_u002e_0_ = (_e555 / _e569);
        axis_u002e_sroa_u002e_6_u002e_0_ = (_e561 / _e569);
        axis_u002e_sroa_u002e_8_u002e_0_ = (_e567 / _e569);
    } else {
        axis_u002e_sroa_u002e_0_u002e_0_ = 0f;
        axis_u002e_sroa_u002e_6_u002e_0_ = 0f;
        axis_u002e_sroa_u002e_8_u002e_0_ = 1f;
    }
    let _e585 = axis_u002e_sroa_u002e_0_u002e_0_;
    let _e587 = axis_u002e_sroa_u002e_6_u002e_0_;
    let _e589 = axis_u002e_sroa_u002e_8_u002e_0_;
    let _e594 = (((_e444 * _e476) - (_e439 * _e481)) + (_e434 * _e486));
    let _e599 = (((_e434 * _e481) - (_e444 * _e471)) + (_e439 * _e486));
    let _e604 = (((_e439 * _e471) - (_e434 * _e476)) + (_e444 * _e486));
    let _e610 = (_e434 + (((_e476 * _e604) - (_e481 * _e599)) * 2f));
    let _e616 = (_e439 + (((_e481 * _e594) - (_e471 * _e604)) * 2f));
    let _e622 = (_e444 + (((_e471 * _e599) - (_e476 * _e594)) * 2f));
    let _e627 = (((_e459 * _e498) - (_e454 * _e503)) + (_e449 * _e508));
    let _e632 = (((_e449 * _e503) - (_e459 * _e493)) + (_e454 * _e508));
    let _e637 = (((_e454 * _e493) - (_e449 * _e498)) + (_e459 * _e508));
    let _e643 = (_e449 + (((_e498 * _e637) - (_e503 * _e632)) * 2f));
    let _e649 = (_e454 + (((_e503 * _e627) - (_e493 * _e637)) * 2f));
    let _e655 = (_e459 + (((_e493 * _e632) - (_e498 * _e627)) * 2f));
    if _e411 {
        let _e689 = (atan2(dot(vec3<f32>(((_e481 * _e498) + (((_e486 * _e493) - (_e471 * _e508)) - (_e476 * _e503))), ((((_e486 * _e498) + (_e471 * _e503)) - (_e476 * _e508)) - (_e481 * _e493)), (((_e476 * _e493) + ((_e486 * _e503) - (_e471 * _e498))) - (_e481 * _e508))), vec3<f32>(_e419, _e424, _e429)), ((_e481 * _e503) + ((_e476 * _e498) + ((_e471 * _e493) + (_e486 * _e508))))) * 2f);
        _45_u002e_pn = (_e689 - (floor(((_e689 + 3.1415927f) / 6.2831855f)) * 6.2831855f));
    } else {
        _45_u002e_pn = dot(vec3<f32>(_e585, _e587, _e589), vec3<f32>((((_e524 + _e643) - _e511) - _e610), (((_e529 + _e649) - _e516) - _e616), (((_e534 + _e655) - _e521) - _e622)));
    }
    let _e713 = _45_u002e_pn;
    let _e714 = (_e713 - _e464);
    let _e719 = storage_0_7_[(_e14 + 84u)];
    let _e724 = storage_0_7_[(_e14 + 86u)];
    if _e411 {
        let _e725 = (_e714 - _e719);
        raw_u002e_sroa_u002e_0_u002e_1_1 = (_e724 + (_e725 - (floor(((_e725 + 3.1415927f) / 6.2831855f)) * 6.2831855f)));
    } else {
        raw_u002e_sroa_u002e_0_u002e_1_1 = _e714;
    }
    let _e738 = raw_u002e_sroa_u002e_0_u002e_1_1;
    let _e743 = storage_0_7_[(_e14 + 82u)];
    let _e745 = (_e18 * 40u);
    let _e747 = (_e18 << 3u);
    let _e750 = storage_0_6_[_e747];
    let _e755 = storage_0_6_[(_e747 | 1u)];
    let _e760 = storage_0_6_[(_e747 | 2u)];
    let _e765 = storage_0_0_[(_e745 + 24u)];
    let _e770 = storage_0_0_[(_e745 + 25u)];
    let _e775 = storage_0_0_[(_e745 + 26u)];
    let _e780 = storage_0_6_[(_e747 | 4u)];
    let _e785 = storage_0_6_[(_e747 | 5u)];
    let _e790 = storage_0_6_[(_e747 | 6u)];
    let _e795 = storage_0_6_[(_e747 | 7u)];
    let _e800 = storage_0_0_[(_e745 + 28u)];
    let _e805 = storage_0_0_[(_e745 + 29u)];
    let _e810 = storage_0_0_[(_e745 + 30u)];
    let _e815 = storage_0_0_[(_e745 + 31u)];
    let _e823 = ((_e790 * _e805) + (((_e780 * _e815) - (_e795 * _e800)) - (_e785 * _e810)));
    let _e830 = ((((_e780 * _e810) - (_e795 * _e805)) + (_e785 * _e815)) - (_e790 * _e800));
    let _e837 = ((_e790 * _e815) + ((_e785 * _e800) + ((_e780 * -(_e805)) - (_e795 * _e810))));
    let _e844 = ((_e790 * _e810) + ((_e785 * _e805) + ((_e780 * _e800) + (_e795 * _e815))));
    let _e846 = (_e844 < 0f);
    let _e850 = select(_e837, -(_e837), _e846);
    let _e851 = select(_e830, -(_e830), _e846);
    let _e852 = select(_e823, -(_e823), _e846);
    let _e854 = length(vec3<f32>(_e852, _e851, _e850));
    if (_e854 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_3 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_3 = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_1 = 0f;
    } else {
        let _e866 = (atan2(_e854, abs(_e844)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_3 = ((_e852 * _e866) / _e854);
        spin_u002e_sroa_u002e_5_u002e_0_3 = ((_e851 * _e866) / _e854);
        spin_u002e_sroa_u002e_6_u002e_0_1 = ((_e850 * _e866) / _e854);
    }
    let _e877 = spin_u002e_sroa_u002e_0_u002e_0_3;
    let _e879 = spin_u002e_sroa_u002e_5_u002e_0_3;
    let _e881 = spin_u002e_sroa_u002e_6_u002e_0_1;
    let _e883 = (_e24 * 40u);
    let _e885 = (_e24 << 3u);
    let _e888 = storage_0_6_[_e885];
    let _e893 = storage_0_6_[(_e885 | 1u)];
    let _e898 = storage_0_6_[(_e885 | 2u)];
    let _e903 = storage_0_0_[(_e883 + 24u)];
    let _e908 = storage_0_0_[(_e883 + 25u)];
    let _e913 = storage_0_0_[(_e883 + 26u)];
    let _e918 = storage_0_6_[(_e885 | 4u)];
    let _e923 = storage_0_6_[(_e885 | 5u)];
    let _e928 = storage_0_6_[(_e885 | 6u)];
    let _e933 = storage_0_6_[(_e885 | 7u)];
    let _e938 = storage_0_0_[(_e883 + 28u)];
    let _e943 = storage_0_0_[(_e883 + 29u)];
    let _e948 = storage_0_0_[(_e883 + 30u)];
    let _e953 = storage_0_0_[(_e883 + 31u)];
    let _e961 = ((_e928 * _e943) + (((_e918 * _e953) - (_e933 * _e938)) - (_e923 * _e948)));
    let _e968 = ((((_e918 * _e948) - (_e933 * _e943)) + (_e923 * _e953)) - (_e928 * _e938));
    let _e975 = ((_e928 * _e953) + ((_e923 * _e938) + ((_e918 * -(_e943)) - (_e933 * _e948))));
    let _e982 = ((_e928 * _e948) + ((_e923 * _e943) + ((_e918 * _e938) + (_e933 * _e953))));
    let _e984 = (_e982 < 0f);
    let _e988 = select(_e975, -(_e975), _e984);
    let _e989 = select(_e968, -(_e968), _e984);
    let _e990 = select(_e961, -(_e961), _e984);
    let _e992 = length(vec3<f32>(_e990, _e989, _e988));
    if (_e992 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_2 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_2 = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_ = 0f;
    } else {
        let _e1004 = (atan2(_e992, abs(_e982)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_2 = ((_e990 * _e1004) / _e992);
        spin_u002e_sroa_u002e_5_u002e_0_2 = ((_e989 * _e1004) / _e992);
        spin_u002e_sroa_u002e_6_u002e_0_ = ((_e988 * _e1004) / _e992);
    }
    let _e1015 = spin_u002e_sroa_u002e_0_u002e_0_2;
    let _e1017 = spin_u002e_sroa_u002e_5_u002e_0_2;
    let _e1019 = spin_u002e_sroa_u002e_6_u002e_0_;
    let _e1024 = storage_0_7_[(_e14 + 4u)];
    let _e1029 = storage_0_7_[(_e14 + 5u)];
    let _e1034 = storage_0_7_[(_e14 + 6u)];
    let _e1039 = storage_0_7_[(_e14 + 7u)];
    let _e1044 = storage_0_7_[(_e14 + 8u)];
    let _e1049 = storage_0_7_[(_e14 + 9u)];
    let _e1054 = storage_0_7_[(_e14 + 10u)];
    let _e1059 = storage_0_7_[(_e14 + 11u)];
    let _e1064 = storage_0_7_[(_e14 + 12u)];
    let _e1069 = storage_0_7_[(_e14 + 13u)];
    let _e1074 = storage_0_7_[(_e14 + 14u)];
    let _e1079 = storage_0_7_[(_e14 + 15u)];
    let _e1084 = storage_0_7_[(_e14 + 16u)];
    let _e1089 = storage_0_7_[(_e14 + 32u)];
    let _e1094 = storage_0_7_[(_e14 + 33u)];
    let _e1099 = storage_0_7_[(_e14 + 34u)];
    let _e1104 = storage_0_7_[(_e14 + 35u)];
    let _e1109 = storage_0_7_[(_e14 + 36u)];
    let _e1114 = storage_0_7_[(_e14 + 37u)];
    let _e1119 = storage_0_7_[(_e14 + 29u)];
    let _e1124 = storage_0_7_[(_e14 + 30u)];
    let _e1129 = storage_0_7_[(_e14 + 31u)];
    let _e1131 = (_e14 + 42u);
    let _e1134 = storage_0_7_[_e1131];
    let _e1139 = storage_0_7_[(_e14 + 44u)];
    let _e1144 = storage_0_7_[(_e14 + 45u)];
    let _e1149 = storage_0_7_[(_e14 + 46u)];
    let _e1155 = storage_0_0_[(_e745 | 3u)];
    let _e1160 = storage_0_0_[(_e883 | 3u)];
    let _e1165 = storage_0_7_[(_e14 + 47u)];
    let _e1170 = storage_0_7_[(_e14 + 48u)];
    let _e1175 = storage_0_7_[(_e14 + 49u)];
    let _e1180 = storage_0_7_[(_e14 + 50u)];
    let _e1185 = storage_0_7_[(_e14 + 51u)];
    let _e1190 = storage_0_7_[(_e14 + 52u)];
    let _e1195 = storage_0_7_[(_e14 + 53u)];
    let _e1200 = storage_0_7_[(_e14 + 54u)];
    let _e1205 = storage_0_7_[(_e14 + 55u)];
    let _e1211 = storage_0_7_[(_e14 + 56u)];
    let _e1217 = storage_0_7_[(_e14 + 57u)];
    let _e1223 = storage_0_7_[(_e14 + 58u)];
    let _e1228 = storage_0_7_[(_e14 + 59u)];
    let _e1233 = storage_0_7_[(_e14 + 60u)];
    let _e1238 = storage_0_7_[(_e14 + 61u)];
    let _e1243 = storage_0_7_[(_e14 + 62u)];
    let _e1248 = storage_0_7_[(_e14 + 63u)];
    let _e1253 = storage_0_7_[(_e14 + 64u)];
    let _e1259 = storage_0_7_[(_e14 + 65u)];
    let _e1265 = storage_0_7_[(_e14 + 66u)];
    let _e1271 = storage_0_7_[(_e14 + 67u)];
    let _e1276 = storage_0_7_[(_e14 + 68u)];
    let _e1281 = storage_0_7_[(_e14 + 69u)];
    let _e1286 = storage_0_7_[(_e14 + 70u)];
    let _e1291 = storage_0_7_[(_e14 + 71u)];
    let _e1296 = storage_0_7_[(_e14 + 72u)];
    let _e1298 = (_e14 + 73u);
    let _e1301 = storage_0_7_[_e1298];
    let _e1306 = storage_0_7_[(_e14 + 74u)];
    let _e1311 = storage_0_7_[(_e14 + 75u)];
    let _e1313 = (_e14 + 76u);
    let _e1316 = storage_0_7_[_e1313];
    let _e1321 = storage_0_7_[(_e14 + 77u)];
    let _e1326 = storage_0_7_[(_e14 + 78u)];
    let _e1328 = (0u + 28u);
    dual[_e1328] = bitcast<u32>(_e780);
    let _e1333 = (0u + 29u);
    dual[_e1333] = bitcast<u32>(_e785);
    let _e1338 = (0u + 30u);
    dual[_e1338] = bitcast<u32>(_e790);
    let _e1343 = (0u + 31u);
    dual[_e1343] = bitcast<u32>(_e795);
    dual[(0u + 32u)] = bitcast<u32>(_e800);
    dual[(0u + 33u)] = bitcast<u32>(_e805);
    dual[(0u + 34u)] = bitcast<u32>(_e810);
    dual[(0u + 35u)] = bitcast<u32>(_e815);
    dual[(0u + 36u)] = bitcast<u32>(_e750);
    dual[(0u + 37u)] = bitcast<u32>(_e755);
    dual[(0u + 38u)] = bitcast<u32>(_e760);
    dual[(0u + 39u)] = bitcast<u32>(_e765);
    dual[(0u + 40u)] = bitcast<u32>(_e770);
    dual[(0u + 41u)] = bitcast<u32>(_e775);
    dual[(0u + 42u)] = bitcast<u32>(_e877);
    dual[(0u + 43u)] = bitcast<u32>(_e879);
    dual[(0u + 44u)] = bitcast<u32>(_e881);
    let _e1413 = (0u + 45u);
    dual[_e1413] = bitcast<u32>(_e918);
    let _e1418 = (0u + 46u);
    dual[_e1418] = bitcast<u32>(_e923);
    let _e1423 = (0u + 47u);
    dual[_e1423] = bitcast<u32>(_e928);
    let _e1428 = (0u + 48u);
    dual[_e1428] = bitcast<u32>(_e933);
    dual[(0u + 49u)] = bitcast<u32>(_e938);
    dual[(0u + 50u)] = bitcast<u32>(_e943);
    dual[(0u + 51u)] = bitcast<u32>(_e948);
    dual[(0u + 52u)] = bitcast<u32>(_e953);
    dual[(0u + 53u)] = bitcast<u32>(_e888);
    dual[(0u + 54u)] = bitcast<u32>(_e893);
    dual[(0u + 55u)] = bitcast<u32>(_e898);
    dual[(0u + 56u)] = bitcast<u32>(_e903);
    dual[(0u + 57u)] = bitcast<u32>(_e908);
    dual[(0u + 58u)] = bitcast<u32>(_e913);
    dual[(0u + 59u)] = bitcast<u32>(_e1015);
    dual[(0u + 60u)] = bitcast<u32>(_e1017);
    dual[(0u + 61u)] = bitcast<u32>(_e1019);
    dual[(0u + 62u)] = _e18;
    dual[(0u + 63u)] = _e24;
    let _e1506 = (0u + 64u);
    dual[_e1506] = bitcast<u32>(_e1024);
    let _e1511 = (0u + 65u);
    dual[_e1511] = bitcast<u32>(_e1029);
    let _e1516 = (0u + 66u);
    dual[_e1516] = bitcast<u32>(_e1034);
    let _e1521 = (0u + 67u);
    dual[_e1521] = bitcast<u32>(_e1039);
    let _e1526 = (0u + 68u);
    dual[_e1526] = bitcast<u32>(_e1044);
    let _e1531 = (0u + 69u);
    dual[_e1531] = bitcast<u32>(_e1049);
    let _e1536 = (0u + 70u);
    dual[_e1536] = bitcast<u32>(_e1054);
    let _e1541 = (0u + 71u);
    dual[_e1541] = bitcast<u32>(_e1059);
    let _e1546 = (0u + 72u);
    dual[_e1546] = bitcast<u32>(_e1064);
    let _e1551 = (0u + 24u);
    dual[_e1551] = bitcast<u32>(_e1069);
    let _e1556 = (0u + 25u);
    dual[_e1556] = bitcast<u32>(_e1074);
    let _e1561 = (0u + 26u);
    dual[_e1561] = bitcast<u32>(_e1079);
    let _e1566 = (0u + 27u);
    dual[_e1566] = bitcast<u32>(_e1084);
    let _e1571 = (0u + 73u);
    dual[_e1571] = _e30;
    let _e1575 = (0u + 74u);
    dual[_e1575] = bitcast<u32>(_e1089);
    let _e1580 = (0u + 75u);
    dual[_e1580] = bitcast<u32>(_e1094);
    let _e1585 = (0u + 76u);
    dual[_e1585] = bitcast<u32>(_e1099);
    let _e1590 = (0u + 77u);
    dual[_e1590] = bitcast<u32>(_e1104);
    let _e1595 = (0u + 78u);
    dual[_e1595] = bitcast<u32>(_e1109);
    let _e1600 = (0u + 79u);
    dual[_e1600] = bitcast<u32>(_e1114);
    let _e1605 = (0u + 80u);
    dual[_e1605] = bitcast<u32>(_e1119);
    let _e1610 = (0u + 81u);
    dual[_e1610] = bitcast<u32>(_e1124);
    let _e1615 = (0u + 82u);
    dual[_e1615] = bitcast<u32>(_e1129);
    let _e1620 = (0u + 83u);
    dual[_e1620] = bitcast<u32>(_e1134);
    dual[(0u + 84u)] = bitcast<u32>(_e1139);
    dual[(0u + 85u)] = bitcast<u32>(_e1144);
    dual[(0u + 86u)] = u32(_e1149);
    dual[(0u + 87u)] = bitcast<u32>(_e1155);
    dual[(0u + 88u)] = bitcast<u32>(_e1160);
    let _e1649 = (0u + 89u);
    dual[_e1649] = bitcast<u32>(_e1165);
    let _e1654 = (0u + 90u);
    dual[_e1654] = bitcast<u32>(_e1170);
    let _e1659 = (0u + 91u);
    dual[_e1659] = bitcast<u32>(_e1175);
    let _e1664 = (0u + 92u);
    dual[_e1664] = bitcast<u32>(_e1180);
    let _e1669 = (0u + 93u);
    dual[_e1669] = bitcast<u32>(_e1185);
    let _e1674 = (0u + 94u);
    dual[_e1674] = bitcast<u32>(_e1190);
    let _e1679 = (0u + 95u);
    dual[_e1679] = bitcast<u32>(_e1195);
    dual[(0u + 96u)] = bitcast<u32>(_e1200);
    dual[0u] = bitcast<u32>(_e1301);
    dual[(0u + 1u)] = bitcast<u32>(_e1306);
    dual[(0u + 2u)] = bitcast<u32>(_e1311);
    dual[(0u + 3u)] = bitcast<u32>(_e1316);
    dual[(0u + 4u)] = bitcast<u32>(_e1321);
    dual[(0u + 5u)] = bitcast<u32>(_e1326);
    let _e1717 = (0u + 6u);
    dual[_e1717] = u32(_e1205);
    dual[(0u + 7u)] = u32(_e1211);
    dual[(0u + 8u)] = u32(_e1217);
    let _e1729 = (0u + 9u);
    dual[_e1729] = bitcast<u32>(_e1223);
    dual[(0u + 10u)] = bitcast<u32>(_e1228);
    dual[(0u + 11u)] = bitcast<u32>(_e1233);
    let _e1744 = (0u + 12u);
    dual[_e1744] = bitcast<u32>(_e1238);
    dual[(0u + 13u)] = bitcast<u32>(_e1243);
    dual[(0u + 14u)] = bitcast<u32>(_e1248);
    let _e1759 = (0u + 15u);
    dual[_e1759] = u32(_e1253);
    dual[(0u + 16u)] = u32(_e1259);
    dual[(0u + 17u)] = u32(_e1265);
    let _e1771 = (0u + 18u);
    dual[_e1771] = bitcast<u32>(_e1271);
    dual[(0u + 19u)] = bitcast<u32>(_e1276);
    dual[(0u + 20u)] = bitcast<u32>(_e1281);
    let _e1786 = (0u + 21u);
    dual[_e1786] = bitcast<u32>(_e1286);
    dual[(0u + 22u)] = bitcast<u32>(_e1291);
    dual[(0u + 23u)] = bitcast<u32>(_e1296);
    dual[(0u + 97u)] = _e43;
    dual[(0u + 98u)] = _e49;
    dual[(0u + 99u)] = select(0u, 1u, _e57);
    dual[(0u + 100u)] = bitcast<u32>(_e231);
    dual[(0u + 101u)] = bitcast<u32>(_e233);
    dual[(0u + 102u)] = bitcast<u32>(_e235);
    dual[(0u + 103u)] = bitcast<u32>(_e256);
    dual[(0u + 104u)] = bitcast<u32>(_e262);
    dual[(0u + 105u)] = bitcast<u32>(_e268);
    dual[(0u + 106u)] = bitcast<u32>(_e289);
    dual[(0u + 107u)] = bitcast<u32>(_e295);
    dual[(0u + 108u)] = bitcast<u32>(_e301);
    dual[(0u + 109u)] = bitcast<u32>(_e384);
    dual[(0u + 110u)] = _e397;
    dual[(0u + 111u)] = _e403;
    dual[(0u + 112u)] = select(0u, 1u, _e411);
    dual[(0u + 113u)] = bitcast<u32>(_e585);
    dual[(0u + 114u)] = bitcast<u32>(_e587);
    dual[(0u + 115u)] = bitcast<u32>(_e589);
    dual[(0u + 116u)] = bitcast<u32>(_e610);
    dual[(0u + 117u)] = bitcast<u32>(_e616);
    dual[(0u + 118u)] = bitcast<u32>(_e622);
    dual[(0u + 119u)] = bitcast<u32>(_e643);
    dual[(0u + 120u)] = bitcast<u32>(_e649);
    dual[(0u + 121u)] = bitcast<u32>(_e655);
    dual[(0u + 122u)] = bitcast<u32>(_e738);
    dual[(0u + 123u)] = bitcast<u32>(_e743);
    let _e1930 = (0u + 32u);
    let _e1932 = (0u + 33u);
    let _e1934 = (0u + 34u);
    let _e1936 = (0u + 35u);
    let _e1938 = (0u + 49u);
    let _e1940 = (0u + 50u);
    let _e1942 = (0u + 51u);
    let _e1944 = (0u + 52u);
    let _e1947 = dual[_e1944];
    let _e1948 = bitcast<f32>(_e1947);
    let _e1951 = dual[_e1942];
    let _e1952 = bitcast<f32>(_e1951);
    let _e1955 = dual[_e1940];
    let _e1956 = bitcast<f32>(_e1955);
    let _e1959 = dual[_e1938];
    let _e1960 = bitcast<f32>(_e1959);
    let _e1963 = dual[_e1936];
    let _e1964 = bitcast<f32>(_e1963);
    let _e1967 = dual[_e1934];
    let _e1968 = bitcast<f32>(_e1967);
    let _e1971 = dual[_e1932];
    let _e1972 = bitcast<f32>(_e1971);
    let _e1975 = dual[_e1930];
    let _e1976 = bitcast<f32>(_e1975);
    let _e1979 = dual[_e1428];
    let _e1980 = bitcast<f32>(_e1979);
    let _e1983 = dual[_e1423];
    let _e1984 = bitcast<f32>(_e1983);
    let _e1987 = dual[_e1418];
    let _e1988 = bitcast<f32>(_e1987);
    let _e1991 = dual[_e1413];
    let _e1992 = bitcast<f32>(_e1991);
    let _e1995 = dual[_e1343];
    let _e1996 = bitcast<f32>(_e1995);
    let _e1999 = dual[_e1338];
    let _e2000 = bitcast<f32>(_e1999);
    let _e2003 = dual[_e1333];
    let _e2004 = bitcast<f32>(_e2003);
    let _e2007 = dual[_e1328];
    let _e2008 = bitcast<f32>(_e2007);
    let _e2013 = (((_e1034 * _e2004) - (_e1029 * _e2000)) + (_e1024 * _e1996));
    let _e2018 = (((_e1024 * _e2000) - (_e1034 * _e2008)) + (_e1029 * _e1996));
    let _e2023 = (((_e1029 * _e2008) - (_e1024 * _e2004)) + (_e1034 * _e1996));
    let _e2029 = (_e1024 + (((_e2004 * _e2023) - (_e2000 * _e2018)) * 2f));
    let _e2035 = (_e1029 + (((_e2000 * _e2013) - (_e2008 * _e2023)) * 2f));
    let _e2041 = (_e1034 + (((_e2008 * _e2018) - (_e2004 * _e2013)) * 2f));
    let _e2046 = (((_e1049 * _e1988) - (_e1044 * _e1984)) + (_e1039 * _e1980));
    let _e2051 = (((_e1039 * _e1984) - (_e1049 * _e1992)) + (_e1044 * _e1980));
    let _e2056 = (((_e1044 * _e1992) - (_e1039 * _e1988)) + (_e1049 * _e1980));
    let _e2062 = (_e1039 + (((_e1988 * _e2056) - (_e1984 * _e2051)) * 2f));
    let _e2068 = (_e1044 + (((_e1984 * _e2046) - (_e1992 * _e2056)) * 2f));
    let _e2074 = (_e1049 + (((_e1992 * _e2051) - (_e1988 * _e2046)) * 2f));
    let _e2079 = (((_e1034 * _e1972) - (_e1029 * _e1968)) + (_e1024 * _e1964));
    let _e2084 = (((_e1024 * _e1968) - (_e1034 * _e1976)) + (_e1029 * _e1964));
    let _e2089 = (((_e1029 * _e1976) - (_e1024 * _e1972)) + (_e1034 * _e1964));
    let _e2095 = (_e1024 + (((_e1972 * _e2089) - (_e1968 * _e2084)) * 2f));
    let _e2101 = (_e1029 + (((_e1968 * _e2079) - (_e1976 * _e2089)) * 2f));
    let _e2107 = (_e1034 + (((_e1976 * _e2084) - (_e1972 * _e2079)) * 2f));
    let _e2112 = (((_e1049 * _e1956) - (_e1044 * _e1952)) + (_e1039 * _e1948));
    let _e2117 = (((_e1039 * _e1952) - (_e1049 * _e1960)) + (_e1044 * _e1948));
    let _e2122 = (((_e1044 * _e1960) - (_e1039 * _e1956)) + (_e1049 * _e1948));
    let _e2128 = (_e1039 + (((_e1956 * _e2122) - (_e1952 * _e2117)) * 2f));
    let _e2134 = (_e1044 + (((_e1952 * _e2112) - (_e1960 * _e2122)) * 2f));
    let _e2140 = (_e1049 + (((_e1960 * _e2117) - (_e1956 * _e2112)) * 2f));
    let _e2145 = (((_e1064 * _e2004) - (_e1059 * _e2000)) + (_e1054 * _e1996));
    let _e2150 = (((_e1054 * _e2000) - (_e1064 * _e2008)) + (_e1059 * _e1996));
    let _e2155 = (((_e1059 * _e2008) - (_e1054 * _e2004)) + (_e1064 * _e1996));
    let _e2161 = (_e1054 + (((_e2004 * _e2155) - (_e2000 * _e2150)) * 2f));
    let _e2167 = (_e1059 + (((_e2000 * _e2145) - (_e2008 * _e2155)) * 2f));
    let _e2173 = (_e1064 + (((_e2008 * _e2150) - (_e2004 * _e2145)) * 2f));
    let _e2178 = (((_e1064 * _e1972) - (_e1059 * _e1968)) + (_e1054 * _e1964));
    let _e2183 = (((_e1054 * _e1968) - (_e1064 * _e1976)) + (_e1059 * _e1964));
    let _e2188 = (((_e1059 * _e1976) - (_e1054 * _e1972)) + (_e1064 * _e1964));
    let _e2194 = (_e1054 + (((_e1972 * _e2188) - (_e1968 * _e2183)) * 2f));
    let _e2200 = (_e1059 + (((_e1968 * _e2178) - (_e1976 * _e2188)) * 2f));
    let _e2206 = (_e1064 + (((_e1976 * _e2183) - (_e1972 * _e2178)) * 2f));
    let _e2208 = (_e30 == 1u);
    frames[0u] = bitcast<u32>(_e2029);
    frames[(0u + 1u)] = bitcast<u32>(_e2035);
    frames[(0u + 2u)] = bitcast<u32>(_e2041);
    let _e2235 = (0u + 3u);
    frames[_e2235] = bitcast<u32>(_e2062);
    frames[(0u + 4u)] = bitcast<u32>(_e2068);
    frames[(0u + 5u)] = bitcast<u32>(_e2074);
    let _e2250 = (0u + 6u);
    frames[_e2250] = bitcast<u32>(_e2095);
    frames[(0u + 7u)] = bitcast<u32>(_e2101);
    frames[(0u + 8u)] = bitcast<u32>(_e2107);
    let _e2265 = (0u + 9u);
    frames[_e2265] = bitcast<u32>(_e2128);
    frames[(0u + 10u)] = bitcast<u32>(_e2134);
    frames[(0u + 11u)] = bitcast<u32>(_e2140);
    let _e2280 = (0u + 12u);
    frames[_e2280] = bitcast<u32>(_e2161);
    frames[(0u + 13u)] = bitcast<u32>(_e2167);
    frames[(0u + 14u)] = bitcast<u32>(_e2173);
    let _e2295 = (0u + 15u);
    frames[_e2295] = bitcast<u32>(_e2194);
    frames[(0u + 16u)] = bitcast<u32>(_e2200);
    frames[(0u + 17u)] = bitcast<u32>(_e2206);
    frames[(0u + 18u)] = bitcast<u32>(select(0f, _e2161, _e2208));
    frames[(0u + 19u)] = bitcast<u32>(select(0f, _e2167, _e2208));
    frames[(0u + 20u)] = bitcast<u32>(select(0f, _e2173, _e2208));
    frames[(0u + 21u)] = bitcast<u32>(select(0f, _e2194, _e2208));
    frames[(0u + 22u)] = bitcast<u32>(select(0f, _e2200, _e2208));
    frames[(0u + 23u)] = bitcast<u32>(select(0f, _e2206, _e2208));
    let _e2341 = dual[_e1571];
    if (_e2341 == 10u) {
        let _e2348 = dual[(0u + 109u)];
        let _e2354 = dual[(0u + 122u)];
        let _e2358 = ((bitcast<f32>(_e2348) + (_e743 * bitcast<f32>(_e2354))) - _e1119);
        if !((abs(_e2358) >= 0.0000001f)) {
            return;
        }
        let _e2364 = (_e14 + 17u);
        let _e2367 = storage_0_7_[_e2364];
        let _e2369 = (_e14 + 20u);
        let _e2372 = storage_0_7_[_e2369];
        storage_0_7_[_e2364] = (_e2367 + (_e2358 * _e2372));
        storage_0_7_[_e2369] = min((_e2372 + (abs(_e2358) * 10000f)), 10000f);
    } else {
        let _e2386 = (_e14 + 17u);
        let _e2389 = storage_0_7_[_e2386];
        let _e2391 = (_e14 + 18u);
        let _e2394 = storage_0_7_[_e2391];
        let _e2396 = (_e14 + 19u);
        let _e2399 = storage_0_7_[_e2396];
        lam_1[0u] = bitcast<u32>(_e2389);
        lam_1[(0u + 1u)] = bitcast<u32>(_e2394);
        let _e2409 = (0u + 2u);
        lam_1[_e2409] = bitcast<u32>(_e2399);
        let _e2414 = (_e14 + 20u);
        let _e2417 = storage_0_7_[_e2414];
        let _e2419 = (_e14 + 21u);
        let _e2422 = storage_0_7_[_e2419];
        let _e2424 = (_e14 + 22u);
        let _e2427 = storage_0_7_[_e2424];
        pen_1[0u] = bitcast<u32>(_e2417);
        pen_1[(0u + 1u)] = bitcast<u32>(_e2422);
        let _e2437 = (0u + 2u);
        pen_1[_e2437] = bitcast<u32>(_e2427);
        let _e2443 = dual[_e1571];
        switch _e2443 {
            case 6u, 7u: {
            }
            case 4u, 5u: {
                let _e2448 = dual[(0u + 36u)];
                let _e2455 = dual[(0u + 53u)];
                let _e2463 = dual[(0u + 37u)];
                let _e2470 = dual[(0u + 54u)];
                let _e2478 = dual[(0u + 38u)];
                let _e2485 = dual[(0u + 55u)];
                let _e2493 = dual[(0u + 39u)];
                let _e2500 = dual[(0u + 56u)];
                let _e2508 = dual[(0u + 40u)];
                let _e2515 = dual[(0u + 57u)];
                let _e2523 = dual[(0u + 41u)];
                let _e2530 = dual[(0u + 58u)];
                let _e2535 = length(vec3<f32>((((_e2029 + bitcast<f32>(_e2448)) - bitcast<f32>(_e2455)) - _e2062), (((_e2035 + bitcast<f32>(_e2463)) - bitcast<f32>(_e2470)) - _e2068), (((_e2041 + bitcast<f32>(_e2478)) - bitcast<f32>(_e2485)) - _e2074)));
                let _e2537 = length(vec3<f32>((((_e2095 + bitcast<f32>(_e2493)) - bitcast<f32>(_e2500)) - _e2128), (((_e2101 + bitcast<f32>(_e2508)) - bitcast<f32>(_e2515)) - _e2134), (((_e2107 + bitcast<f32>(_e2523)) - bitcast<f32>(_e2530)) - _e2140)));
                let _e2542 = dual[_e1605];
                let _e2543 = bitcast<f32>(_e2542);
                if (_e2443 == 5u) {
                    if !((_e2535 <= _e2543)) {
                        let _e2550 = ((_e2535 - _e2543) - ((_e2537 - _e2543) * 0.99f));
                        if !((abs(_e2550) >= 0.0000001f)) {
                        } else {
                            lam_1[0u] = bitcast<u32>(max((_e2389 + (_e2417 * _e2550)), 0f));
                            u002e_sink = min((_e2417 + (abs(_e2550) * 10000f)), 10000f);
                            let _e2570 = u002e_sink;
                            pen_1[0u] = bitcast<u32>(_e2570);
                        }
                        let _e2576 = lam_1[0u];
                        storage_0_7_[_e2386] = bitcast<f32>(_e2576);
                        let _e2582 = pen_1[0u];
                        storage_0_7_[_e2414] = bitcast<f32>(_e2582);
                    } else {
                        storage_0_7_[_e2386] = 0f;
                    }
                } else {
                    let _e2593 = ((_e2535 - _e2543) - ((_e2537 - _e2543) * 0.99f));
                    if !((abs(_e2593) >= 0.0000001f)) {
                    } else {
                        lam_1[0u] = bitcast<u32>((_e2389 + (_e2417 * _e2593)));
                        u002e_sink = min((_e2417 + (abs(_e2593) * 10000f)), 10000000000f);
                        let _e2611 = u002e_sink;
                        pen_1[0u] = bitcast<u32>(_e2611);
                    }
                    let _e2617 = lam_1[0u];
                    storage_0_7_[_e2386] = bitcast<f32>(_e2617);
                    let _e2623 = pen_1[0u];
                    storage_0_7_[_e2414] = bitcast<f32>(_e2623);
                }
            }
            default: {
                switch _e2443 {
                    case 3u, 8u: {
                        let _e2631 = dual[_e1328];
                        let _e2632 = bitcast<f32>(_e2631);
                        let _e2635 = dual[_e1333];
                        let _e2636 = bitcast<f32>(_e2635);
                        let _e2639 = dual[_e1338];
                        let _e2640 = bitcast<f32>(_e2639);
                        let _e2643 = dual[_e1343];
                        let _e2644 = bitcast<f32>(_e2643);
                        let _e2647 = dual[_e1575];
                        let _e2648 = bitcast<f32>(_e2647);
                        let _e2651 = dual[_e1580];
                        let _e2652 = bitcast<f32>(_e2651);
                        let _e2655 = dual[_e1585];
                        let _e2656 = bitcast<f32>(_e2655);
                        let _e2661 = ((_e2644 * _e2648) + ((_e2636 * _e2656) - (_e2640 * _e2652)));
                        let _e2666 = ((_e2644 * _e2652) + ((_e2640 * _e2648) - (_e2632 * _e2656)));
                        let _e2671 = (((_e2632 * _e2652) - (_e2636 * _e2648)) + (_e2644 * _e2656));
                        let _e2677 = (_e2648 + (((_e2636 * _e2671) - (_e2640 * _e2666)) * 2f));
                        let _e2683 = (_e2652 + (((_e2640 * _e2661) - (_e2632 * _e2671)) * 2f));
                        let _e2689 = (_e2656 + (((_e2632 * _e2666) - (_e2636 * _e2661)) * 2f));
                        let _e2691 = length(vec3<f32>(_e2677, _e2683, _e2689));
                        if (_e2691 > 0.000000001f) {
                            wa_u002e_sroa_u002e_0_u002e_0_1 = (_e2677 / _e2691);
                            wa_u002e_sroa_u002e_7_u002e_0_ = (_e2683 / _e2691);
                            wa_u002e_sroa_u002e_9_u002e_0_ = (_e2689 / _e2691);
                        } else {
                            wa_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                            wa_u002e_sroa_u002e_7_u002e_0_ = 0f;
                            wa_u002e_sroa_u002e_9_u002e_0_ = 1f;
                        }
                        let _e2707 = wa_u002e_sroa_u002e_0_u002e_0_1;
                        let _e2709 = wa_u002e_sroa_u002e_7_u002e_0_;
                        let _e2711 = wa_u002e_sroa_u002e_9_u002e_0_;
                        let _e2714 = (abs(_e2707) < 0.9f);
                        let _e2717 = select(0f, 1f, _e2714);
                        let _e2720 = select(1f, 0f, _e2714);
                        let _e2724 = ((_e2709 * 0f) - (_e2711 * _e2720));
                        let _e2728 = ((_e2711 * _e2717) - (_e2707 * 0f));
                        let _e2731 = ((_e2707 * _e2720) - (_e2709 * _e2717));
                        let _e2733 = length(vec3<f32>(_e2724, _e2728, _e2731));
                        if (_e2733 > 0.000000001f) {
                            t1_u002e_sroa_u002e_0_u002e_0_1 = (_e2724 / _e2733);
                            t1_u002e_sroa_u002e_6_u002e_0_ = (_e2728 / _e2733);
                            t1_u002e_sroa_u002e_9_u002e_0_ = (_e2731 / _e2733);
                        } else {
                            t1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                            t1_u002e_sroa_u002e_6_u002e_0_ = 0f;
                            t1_u002e_sroa_u002e_9_u002e_0_ = 1f;
                        }
                        let _e2749 = t1_u002e_sroa_u002e_0_u002e_0_1;
                        let _e2751 = t1_u002e_sroa_u002e_6_u002e_0_;
                        let _e2753 = t1_u002e_sroa_u002e_9_u002e_0_;
                        lane_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        loop {
                            let _e2790 = lane_u002e_sroa_u002e_0_u002e_0_;
                            let _e2792 = (_e2790 == 0u);
                            let _e2798 = dual[(0u + 36u)];
                            let _e2803 = dual[(0u + 53u)];
                            let _e2809 = dual[(0u + 39u)];
                            let _e2814 = dual[(0u + 56u)];
                            let _e2823 = dual[(0u + 37u)];
                            let _e2828 = dual[(0u + 54u)];
                            let _e2834 = dual[(0u + 40u)];
                            let _e2839 = dual[(0u + 57u)];
                            let _e2848 = dual[(0u + 38u)];
                            let _e2853 = dual[(0u + 55u)];
                            let _e2859 = dual[(0u + 41u)];
                            let _e2864 = dual[(0u + 58u)];
                            let _e2873 = dot(vec3<f32>(select(((_e2711 * _e2751) - (_e2709 * _e2753)), _e2749, _e2792), select(((_e2707 * _e2753) - (_e2711 * _e2749)), _e2751, _e2792), select(((_e2709 * _e2749) - (_e2707 * _e2751)), _e2753, _e2792)), vec3<f32>(((((_e2029 + bitcast<f32>(_e2798)) - bitcast<f32>(_e2803)) - _e2062) - ((((_e2095 + bitcast<f32>(_e2809)) - bitcast<f32>(_e2814)) - _e2128) * 0.99f)), ((((_e2035 + bitcast<f32>(_e2823)) - bitcast<f32>(_e2828)) - _e2068) - ((((_e2101 + bitcast<f32>(_e2834)) - bitcast<f32>(_e2839)) - _e2134) * 0.99f)), ((((_e2041 + bitcast<f32>(_e2848)) - bitcast<f32>(_e2853)) - _e2074) - ((((_e2107 + bitcast<f32>(_e2859)) - bitcast<f32>(_e2864)) - _e2140) * 0.99f))));
                            if !((abs(_e2873) >= 0.0000001f)) {
                            } else {
                                let _e2878 = (0u + _e2790);
                                let _e2881 = pen_1[_e2878];
                                let _e2882 = bitcast<f32>(_e2881);
                                let _e2884 = (0u + _e2790);
                                let _e2887 = lam_1[_e2884];
                                lam_1[_e2884] = bitcast<u32>((bitcast<f32>(_e2887) + (_e2873 * _e2882)));
                                pen_1[_e2878] = bitcast<u32>(min((_e2882 + (abs(_e2873) * 10000f)), 10000000000f));
                            }
                            let _e2906 = lam_1[(0u + _e2790)];
                            storage_0_7_[(_e2790 + _e2386)] = bitcast<f32>(_e2906);
                            let _e2914 = pen_1[(0u + _e2790)];
                            storage_0_7_[(_e2790 + _e2414)] = bitcast<f32>(_e2914);
                            if (_e2790 == 0u) {
                                lane_u002e_sroa_u002e_0_u002e_0_ = (_e2790 + 1u);
                                continue;
                            } else {
                                break;
                            }
                        }
                        let _e2925 = dual[_e1679];
                        if select(false, (bitcast<f32>(_e2925) <= 0f), (_e2443 != 3u)) {
                            let _e2933 = dual[_e1328];
                            let _e2934 = bitcast<f32>(_e2933);
                            let _e2937 = dual[_e1333];
                            let _e2938 = bitcast<f32>(_e2937);
                            let _e2941 = dual[_e1338];
                            let _e2942 = bitcast<f32>(_e2941);
                            let _e2945 = dual[_e1343];
                            let _e2946 = bitcast<f32>(_e2945);
                            let _e2949 = dual[_e1575];
                            let _e2950 = bitcast<f32>(_e2949);
                            let _e2953 = dual[_e1580];
                            let _e2954 = bitcast<f32>(_e2953);
                            let _e2957 = dual[_e1585];
                            let _e2958 = bitcast<f32>(_e2957);
                            let _e2963 = ((_e2946 * _e2950) + ((_e2938 * _e2958) - (_e2942 * _e2954)));
                            let _e2968 = ((_e2946 * _e2954) + ((_e2942 * _e2950) - (_e2934 * _e2958)));
                            let _e2973 = (((_e2934 * _e2954) - (_e2938 * _e2950)) + (_e2946 * _e2958));
                            let _e2979 = (_e2950 + (((_e2938 * _e2973) - (_e2942 * _e2968)) * 2f));
                            let _e2985 = (_e2954 + (((_e2942 * _e2963) - (_e2934 * _e2973)) * 2f));
                            let _e2991 = (_e2958 + (((_e2934 * _e2968) - (_e2938 * _e2963)) * 2f));
                            let _e2993 = length(vec3<f32>(_e2979, _e2985, _e2991));
                            if (_e2993 > 0.000000001f) {
                                wa1_u002e_sroa_u002e_0_u002e_0_ = (_e2979 / _e2993);
                                wa1_u002e_sroa_u002e_5_u002e_0_ = (_e2985 / _e2993);
                                wa1_u002e_sroa_u002e_7_u002e_0_ = (_e2991 / _e2993);
                            } else {
                                wa1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                wa1_u002e_sroa_u002e_5_u002e_0_ = 0f;
                                wa1_u002e_sroa_u002e_7_u002e_0_ = 1f;
                            }
                            let _e3009 = wa1_u002e_sroa_u002e_0_u002e_0_;
                            let _e3011 = wa1_u002e_sroa_u002e_5_u002e_0_;
                            let _e3013 = wa1_u002e_sroa_u002e_7_u002e_0_;
                            let _e3016 = dual[_e1328];
                            let _e3017 = bitcast<f32>(_e3016);
                            let _e3020 = dual[_e1333];
                            let _e3021 = bitcast<f32>(_e3020);
                            let _e3024 = dual[_e1338];
                            let _e3025 = bitcast<f32>(_e3024);
                            let _e3028 = dual[_e1343];
                            let _e3029 = bitcast<f32>(_e3028);
                            let _e3032 = dual[_e1506];
                            let _e3033 = bitcast<f32>(_e3032);
                            let _e3036 = dual[_e1511];
                            let _e3037 = bitcast<f32>(_e3036);
                            let _e3040 = dual[_e1516];
                            let _e3041 = bitcast<f32>(_e3040);
                            let _e3046 = ((_e3029 * _e3033) + ((_e3021 * _e3041) - (_e3025 * _e3037)));
                            let _e3051 = ((_e3029 * _e3037) + ((_e3025 * _e3033) - (_e3017 * _e3041)));
                            let _e3056 = (((_e3017 * _e3037) - (_e3021 * _e3033)) + (_e3029 * _e3041));
                            let _e3077 = dual[_e1413];
                            let _e3078 = bitcast<f32>(_e3077);
                            let _e3081 = dual[_e1418];
                            let _e3082 = bitcast<f32>(_e3081);
                            let _e3085 = dual[_e1423];
                            let _e3086 = bitcast<f32>(_e3085);
                            let _e3089 = dual[_e1428];
                            let _e3090 = bitcast<f32>(_e3089);
                            let _e3093 = dual[_e1521];
                            let _e3094 = bitcast<f32>(_e3093);
                            let _e3097 = dual[_e1526];
                            let _e3098 = bitcast<f32>(_e3097);
                            let _e3101 = dual[_e1531];
                            let _e3102 = bitcast<f32>(_e3101);
                            let _e3107 = ((_e3090 * _e3094) + ((_e3082 * _e3102) - (_e3086 * _e3098)));
                            let _e3112 = ((_e3090 * _e3098) + ((_e3086 * _e3094) - (_e3078 * _e3102)));
                            let _e3117 = (((_e3078 * _e3098) - (_e3082 * _e3094)) + (_e3090 * _e3102));
                            let _e3140 = dual[(0u + 53u)];
                            let _e3147 = dual[(0u + 36u)];
                            let _e3155 = dual[(0u + 54u)];
                            let _e3162 = dual[(0u + 37u)];
                            let _e3170 = dual[(0u + 55u)];
                            let _e3177 = dual[(0u + 38u)];
                            let _e3186 = dual[_e1605];
                            let _e3187 = bitcast<f32>(_e3186);
                            let _e3191 = dual[_e1930];
                            let _e3192 = bitcast<f32>(_e3191);
                            let _e3195 = dual[_e1932];
                            let _e3196 = bitcast<f32>(_e3195);
                            let _e3199 = dual[_e1934];
                            let _e3200 = bitcast<f32>(_e3199);
                            let _e3203 = dual[_e1936];
                            let _e3204 = bitcast<f32>(_e3203);
                            let _e3207 = dual[_e1575];
                            let _e3208 = bitcast<f32>(_e3207);
                            let _e3211 = dual[_e1580];
                            let _e3212 = bitcast<f32>(_e3211);
                            let _e3215 = dual[_e1585];
                            let _e3216 = bitcast<f32>(_e3215);
                            let _e3221 = ((_e3204 * _e3208) + ((_e3196 * _e3216) - (_e3200 * _e3212)));
                            let _e3226 = ((_e3204 * _e3212) + ((_e3200 * _e3208) - (_e3192 * _e3216)));
                            let _e3231 = (((_e3192 * _e3212) - (_e3196 * _e3208)) + (_e3204 * _e3216));
                            let _e3237 = (_e3208 + (((_e3196 * _e3231) - (_e3200 * _e3226)) * 2f));
                            let _e3243 = (_e3212 + (((_e3200 * _e3221) - (_e3192 * _e3231)) * 2f));
                            let _e3249 = (_e3216 + (((_e3192 * _e3226) - (_e3196 * _e3221)) * 2f));
                            let _e3251 = length(vec3<f32>(_e3237, _e3243, _e3249));
                            if (_e3251 > 0.000000001f) {
                                wa0_u002e_sroa_u002e_0_u002e_0_ = (_e3237 / _e3251);
                                wa0_u002e_sroa_u002e_5_u002e_0_ = (_e3243 / _e3251);
                                wa0_u002e_sroa_u002e_7_u002e_0_ = (_e3249 / _e3251);
                            } else {
                                wa0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                wa0_u002e_sroa_u002e_5_u002e_0_ = 0f;
                                wa0_u002e_sroa_u002e_7_u002e_0_ = 1f;
                            }
                            let _e3267 = wa0_u002e_sroa_u002e_0_u002e_0_;
                            let _e3269 = wa0_u002e_sroa_u002e_5_u002e_0_;
                            let _e3271 = wa0_u002e_sroa_u002e_7_u002e_0_;
                            let _e3274 = dual[_e1930];
                            let _e3275 = bitcast<f32>(_e3274);
                            let _e3278 = dual[_e1932];
                            let _e3279 = bitcast<f32>(_e3278);
                            let _e3282 = dual[_e1934];
                            let _e3283 = bitcast<f32>(_e3282);
                            let _e3286 = dual[_e1936];
                            let _e3287 = bitcast<f32>(_e3286);
                            let _e3292 = (((_e3041 * _e3279) - (_e3037 * _e3283)) + (_e3033 * _e3287));
                            let _e3297 = (((_e3033 * _e3283) - (_e3041 * _e3275)) + (_e3037 * _e3287));
                            let _e3302 = (((_e3037 * _e3275) - (_e3033 * _e3279)) + (_e3041 * _e3287));
                            let _e3323 = dual[_e1938];
                            let _e3324 = bitcast<f32>(_e3323);
                            let _e3327 = dual[_e1940];
                            let _e3328 = bitcast<f32>(_e3327);
                            let _e3331 = dual[_e1942];
                            let _e3332 = bitcast<f32>(_e3331);
                            let _e3335 = dual[_e1944];
                            let _e3336 = bitcast<f32>(_e3335);
                            let _e3341 = (((_e3102 * _e3328) - (_e3098 * _e3332)) + (_e3094 * _e3336));
                            let _e3346 = (((_e3094 * _e3332) - (_e3102 * _e3324)) + (_e3098 * _e3336));
                            let _e3351 = (((_e3098 * _e3324) - (_e3094 * _e3328)) + (_e3102 * _e3336));
                            let _e3374 = dual[(0u + 56u)];
                            let _e3381 = dual[(0u + 39u)];
                            let _e3389 = dual[(0u + 57u)];
                            let _e3396 = dual[(0u + 40u)];
                            let _e3404 = dual[(0u + 58u)];
                            let _e3411 = dual[(0u + 41u)];
                            let _e3421 = ((dot(vec3<f32>(_e3009, _e3011, _e3013), vec3<f32>((((bitcast<f32>(_e3140) + (_e3094 + (((_e3082 * _e3117) - (_e3086 * _e3112)) * 2f))) - bitcast<f32>(_e3147)) - (_e3033 + (((_e3021 * _e3056) - (_e3025 * _e3051)) * 2f))), (((bitcast<f32>(_e3155) + (_e3098 + (((_e3086 * _e3107) - (_e3078 * _e3117)) * 2f))) - bitcast<f32>(_e3162)) - (_e3037 + (((_e3025 * _e3046) - (_e3017 * _e3056)) * 2f))), (((bitcast<f32>(_e3170) + (_e3102 + (((_e3078 * _e3112) - (_e3082 * _e3107)) * 2f))) - bitcast<f32>(_e3177)) - (_e3041 + (((_e3017 * _e3051) - (_e3021 * _e3046)) * 2f))))) - _e3187) - ((dot(vec3<f32>(_e3267, _e3269, _e3271), vec3<f32>((((bitcast<f32>(_e3374) + (_e3094 + (((_e3328 * _e3351) - (_e3332 * _e3346)) * 2f))) - bitcast<f32>(_e3381)) - (_e3033 + (((_e3279 * _e3302) - (_e3283 * _e3297)) * 2f))), (((bitcast<f32>(_e3389) + (_e3098 + (((_e3332 * _e3341) - (_e3324 * _e3351)) * 2f))) - bitcast<f32>(_e3396)) - (_e3037 + (((_e3283 * _e3292) - (_e3275 * _e3302)) * 2f))), (((bitcast<f32>(_e3404) + (_e3102 + (((_e3324 * _e3346) - (_e3328 * _e3341)) * 2f))) - bitcast<f32>(_e3411)) - (_e3041 + (((_e3275 * _e3297) - (_e3279 * _e3292)) * 2f))))) - _e3187) * 0.99f));
                            if !((abs(_e3421) >= 0.0000001f)) {
                            } else {
                                let _e3428 = pen_1[_e2437];
                                let _e3429 = bitcast<f32>(_e3428);
                                let _e3433 = lam_1[_e2409];
                                lam_1[_e2409] = bitcast<u32>((bitcast<f32>(_e3433) + (_e3421 * _e3429)));
                                pen_1[_e2437] = bitcast<u32>(min((_e3429 + (abs(_e3421) * 10000f)), 10000f));
                            }
                            let _e3452 = lam_1[_e2409];
                            storage_0_7_[(_e14 + 19u)] = bitcast<f32>(_e3452);
                            let _e3460 = pen_1[_e2437];
                            storage_0_7_[(_e14 + 22u)] = bitcast<f32>(_e3460);
                        }
                    }
                    case 9u: {
                    }
                    default: {
                        lane2_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        loop {
                            let _e3475 = lane2_u002e_sroa_u002e_0_u002e_0_;
                            let _e3479 = dual[((0u + 36u) + _e3475)];
                            let _e3484 = frames[(0u + _e3475)];
                            let _e3490 = dual[((0u + 53u) + _e3475)];
                            let _e3496 = frames[(_e2235 + _e3475)];
                            let _e3498 = (((bitcast<f32>(_e3479) + bitcast<f32>(_e3484)) - bitcast<f32>(_e3490)) - bitcast<f32>(_e3496));
                            let _e3502 = dual[((0u + 39u) + _e3475)];
                            let _e3507 = frames[(_e2250 + _e3475)];
                            let _e3513 = dual[((0u + 56u) + _e3475)];
                            let _e3519 = frames[(_e2265 + _e3475)];
                            let _e3521 = (((bitcast<f32>(_e3502) + bitcast<f32>(_e3507)) - bitcast<f32>(_e3513)) - bitcast<f32>(_e3519));
                            let _e3524 = dual[_e1571];
                            if (_e3524 == 1u) {
                                let _e3530 = frames[(_e2280 + _e3475)];
                                let _e3536 = frames[(_e2295 + _e3475)];
                                _277_u002e_sink = (_e3521 + bitcast<f32>(_e3536));
                                _274_u002e_sink = (_e3498 + bitcast<f32>(_e3530));
                            } else {
                                _277_u002e_sink = _e3521;
                                _274_u002e_sink = _e3498;
                            }
                            let _e3544 = _277_u002e_sink;
                            let _e3546 = _274_u002e_sink;
                            let _e3549 = (_e3546 - (_e3544 * 0.99f));
                            if !((abs(_e3549) >= 0.0000001f)) {
                            } else {
                                let _e3554 = (0u + _e3475);
                                let _e3557 = pen_1[_e3554];
                                let _e3558 = bitcast<f32>(_e3557);
                                let _e3560 = (0u + _e3475);
                                let _e3563 = lam_1[_e3560];
                                lam_1[_e3560] = bitcast<u32>((bitcast<f32>(_e3563) + (_e3549 * _e3558)));
                                pen_1[_e3554] = bitcast<u32>(min((_e3558 + (abs(_e3549) * 10000f)), 10000000000f));
                            }
                            let _e3582 = lam_1[(0u + _e3475)];
                            storage_0_7_[(_e3475 + _e2386)] = bitcast<f32>(_e3582);
                            let _e3590 = pen_1[(0u + _e3475)];
                            storage_0_7_[(_e3475 + _e2414)] = bitcast<f32>(_e3590);
                            let _e3595 = (_e3475 + 1u);
                            if (_e3595 == 3u) {
                                break;
                            } else {
                                lane2_u002e_sroa_u002e_0_u002e_0_ = _e3595;
                                continue;
                            }
                        }
                    }
                }
            }
        }
        let _e3601 = dual[_e1571];
        if (_e3601 == 1u) {
            let _e3606 = dual[_e1328];
            let _e3607 = bitcast<f32>(_e3606);
            let _e3612 = dual[(0u + 29u)];
            let _e3613 = bitcast<f32>(_e3612);
            let _e3618 = dual[(0u + 30u)];
            let _e3619 = bitcast<f32>(_e3618);
            let _e3624 = dual[(0u + 31u)];
            let _e3625 = bitcast<f32>(_e3624);
            let _e3628 = dual[_e1930];
            let _e3629 = bitcast<f32>(_e3628);
            let _e3634 = dual[(0u + 33u)];
            let _e3635 = bitcast<f32>(_e3634);
            let _e3640 = dual[(0u + 34u)];
            let _e3641 = bitcast<f32>(_e3640);
            let _e3646 = dual[(0u + 35u)];
            let _e3647 = bitcast<f32>(_e3646);
            let _e3650 = dual[_e1413];
            let _e3651 = bitcast<f32>(_e3650);
            let _e3654 = dual[_e1418];
            let _e3655 = bitcast<f32>(_e3654);
            let _e3658 = dual[_e1423];
            let _e3659 = bitcast<f32>(_e3658);
            let _e3662 = dual[_e1428];
            let _e3663 = bitcast<f32>(_e3662);
            let _e3670 = ((_e3619 * _e3655) + (((_e3625 * _e3651) - (_e3607 * _e3663)) - (_e3613 * _e3659)));
            let _e3677 = ((((_e3625 * _e3655) + (_e3607 * _e3659)) - (_e3613 * _e3663)) - (_e3619 * _e3651));
            let _e3684 = (((_e3613 * _e3651) + ((_e3625 * _e3659) - (_e3607 * _e3655))) - (_e3619 * _e3663));
            let _e3691 = ((_e3619 * _e3659) + ((_e3613 * _e3655) + ((_e3607 * _e3651) + (_e3625 * _e3663))));
            let _e3694 = dual[_e1938];
            let _e3695 = bitcast<f32>(_e3694);
            let _e3698 = dual[_e1940];
            let _e3699 = bitcast<f32>(_e3698);
            let _e3702 = dual[_e1942];
            let _e3703 = bitcast<f32>(_e3702);
            let _e3706 = dual[_e1944];
            let _e3707 = bitcast<f32>(_e3706);
            let _e3714 = ((_e3641 * _e3699) + (((_e3647 * _e3695) - (_e3629 * _e3707)) - (_e3635 * _e3703)));
            let _e3721 = ((((_e3647 * _e3699) + (_e3629 * _e3703)) - (_e3635 * _e3707)) - (_e3641 * _e3695));
            let _e3728 = (((_e3635 * _e3695) + ((_e3647 * _e3703) - (_e3629 * _e3699))) - (_e3641 * _e3707));
            let _e3735 = ((_e3641 * _e3703) + ((_e3635 * _e3699) + ((_e3629 * _e3695) + (_e3647 * _e3707))));
            let _e3738 = dual[_e1551];
            let _e3739 = bitcast<f32>(_e3738);
            let _e3742 = dual[_e1556];
            let _e3743 = bitcast<f32>(_e3742);
            let _e3746 = dual[_e1561];
            let _e3747 = bitcast<f32>(_e3746);
            let _e3750 = dual[_e1566];
            let _e3751 = bitcast<f32>(_e3750);
            let _e3752 = -(_e3743);
            let _e3759 = ((_e3684 * _e3743) + (((_e3670 * _e3751) - (_e3691 * _e3739)) - (_e3677 * _e3747)));
            let _e3766 = ((((_e3670 * _e3747) - (_e3691 * _e3743)) + (_e3677 * _e3751)) - (_e3684 * _e3739));
            let _e3773 = ((_e3684 * _e3751) + ((_e3677 * _e3739) + ((_e3670 * _e3752) - (_e3691 * _e3747))));
            let _e3780 = ((_e3684 * _e3747) + ((_e3677 * _e3743) + ((_e3670 * _e3739) + (_e3691 * _e3751))));
            let _e3782 = (_e3780 < 0f);
            let _e3786 = select(_e3773, -(_e3773), _e3782);
            let _e3787 = select(_e3766, -(_e3766), _e3782);
            let _e3788 = select(_e3759, -(_e3759), _e3782);
            let _e3790 = length(vec3<f32>(_e3788, _e3787, _e3786));
            if (_e3790 < 0.000000001f) {
                diff_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                diff_u002e_sroa_u002e_5_u002e_0_1 = 0f;
                diff_u002e_sroa_u002e_7_u002e_0_1 = 0f;
            } else {
                let _e3802 = (atan2(_e3790, abs(_e3780)) * 2f);
                diff_u002e_sroa_u002e_0_u002e_0_1 = ((_e3788 * _e3802) / _e3790);
                diff_u002e_sroa_u002e_5_u002e_0_1 = ((_e3787 * _e3802) / _e3790);
                diff_u002e_sroa_u002e_7_u002e_0_1 = ((_e3786 * _e3802) / _e3790);
            }
            let _e3813 = diff_u002e_sroa_u002e_0_u002e_0_1;
            let _e3815 = diff_u002e_sroa_u002e_5_u002e_0_1;
            let _e3817 = diff_u002e_sroa_u002e_7_u002e_0_1;
            let _e3824 = ((_e3743 * _e3728) + (((_e3714 * _e3751) - (_e3739 * _e3735)) - (_e3721 * _e3747)));
            let _e3831 = ((((_e3747 * _e3714) - (_e3743 * _e3735)) + (_e3721 * _e3751)) - (_e3739 * _e3728));
            let _e3838 = ((_e3728 * _e3751) + ((_e3739 * _e3721) + ((_e3714 * _e3752) - (_e3747 * _e3735))));
            let _e3845 = ((_e3728 * _e3747) + ((_e3743 * _e3721) + ((_e3739 * _e3714) + (_e3735 * _e3751))));
            let _e3847 = (_e3845 < 0f);
            let _e3851 = select(_e3838, -(_e3838), _e3847);
            let _e3852 = select(_e3831, -(_e3831), _e3847);
            let _e3853 = select(_e3824, -(_e3824), _e3847);
            let _e3855 = length(vec3<f32>(_e3853, _e3852, _e3851));
            if (_e3855 < 0.000000001f) {
                diff0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                diff0_u002e_sroa_u002e_5_u002e_0_ = 0f;
                diff0_u002e_sroa_u002e_7_u002e_0_ = 0f;
            } else {
                let _e3867 = (atan2(_e3855, abs(_e3845)) * 2f);
                diff0_u002e_sroa_u002e_0_u002e_0_ = (((_e3853 * _e3867) / _e3855) * 0.99f);
                diff0_u002e_sroa_u002e_5_u002e_0_ = (((_e3852 * _e3867) / _e3855) * 0.99f);
                diff0_u002e_sroa_u002e_7_u002e_0_ = (((_e3851 * _e3867) / _e3855) * 0.99f);
            }
            let _e3884 = diff0_u002e_sroa_u002e_0_u002e_0_;
            let _e3886 = diff0_u002e_sroa_u002e_5_u002e_0_;
            let _e3888 = diff0_u002e_sroa_u002e_7_u002e_0_;
            let _e3890 = (_e14 + 23u);
            let _e3893 = storage_0_7_[_e3890];
            let _e3898 = storage_0_7_[(_e14 + 24u)];
            let _e3903 = storage_0_7_[(_e14 + 25u)];
            let _e3905 = (_e14 + 26u);
            let _e3908 = storage_0_7_[_e3905];
            let _e3913 = storage_0_7_[(_e14 + 27u)];
            let _e3918 = storage_0_7_[(_e14 + 28u)];
            let _e3919 = (_e3813 - _e3884);
            if !((abs(_e3919) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_0_u002e_0_1 = _e3893;
                pen_u002e_sroa_u002e_0_u002e_0_1 = _e3908;
            } else {
                lam_u002e_sroa_u002e_0_u002e_0_1 = (_e3893 + (_e3919 * _e3908));
                pen_u002e_sroa_u002e_0_u002e_0_1 = min((_e3908 + (abs(_e3919) * 100f)), 10000000000f);
            }
            let _e3937 = lam_u002e_sroa_u002e_0_u002e_0_1;
            let _e3939 = pen_u002e_sroa_u002e_0_u002e_0_1;
            storage_0_7_[_e3890] = _e3937;
            storage_0_7_[_e3905] = _e3939;
            let _e3944 = (_e3815 - _e3886);
            if !((abs(_e3944) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_6_u002e_0_ = _e3898;
                pen_u002e_sroa_u002e_6_u002e_0_ = _e3913;
            } else {
                lam_u002e_sroa_u002e_6_u002e_0_ = (_e3898 + (_e3944 * _e3913));
                pen_u002e_sroa_u002e_6_u002e_0_ = min((_e3913 + (abs(_e3944) * 100f)), 10000000000f);
            }
            let _e3962 = lam_u002e_sroa_u002e_6_u002e_0_;
            let _e3964 = pen_u002e_sroa_u002e_6_u002e_0_;
            storage_0_7_[(_e14 + 24u)] = _e3962;
            storage_0_7_[(_e14 + 27u)] = _e3964;
            let _e3973 = (_e3817 - _e3888);
            if !((abs(_e3973) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_10_u002e_0_ = _e3903;
                pen_u002e_sroa_u002e_10_u002e_0_ = _e3918;
            } else {
                lam_u002e_sroa_u002e_10_u002e_0_ = (_e3903 + (_e3973 * _e3918));
                pen_u002e_sroa_u002e_10_u002e_0_ = min((_e3918 + (abs(_e3973) * 100f)), 10000000000f);
            }
            let _e3991 = lam_u002e_sroa_u002e_10_u002e_0_;
            let _e3993 = pen_u002e_sroa_u002e_10_u002e_0_;
            storage_0_7_[(_e14 + 25u)] = _e3991;
            storage_0_7_[(_e14 + 28u)] = _e3993;
        }
        let _e4004 = dual[_e1571];
        switch _e4004 {
            case 2u, 3u: {
                let _e4007 = dual[_e1575];
                let _e4011 = dual[_e1580];
                let _e4015 = dual[_e1585];
                let _e4019 = dual[_e1590];
                let _e4023 = dual[_e1595];
                let _e4027 = dual[_e1600];
                axis_a_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4007);
                axis_a_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e4011);
                axis_a_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e4015);
                axis_b_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4019);
                axis_b_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e4023);
                axis_b_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e4027);
                let _e4036 = axis_a_u002e_sroa_u002e_0_u002e_0_;
                let _e4038 = axis_a_u002e_sroa_u002e_6_u002e_0_;
                let _e4040 = axis_a_u002e_sroa_u002e_7_u002e_0_;
                let _e4042 = axis_b_u002e_sroa_u002e_0_u002e_0_;
                let _e4044 = axis_b_u002e_sroa_u002e_6_u002e_0_;
                let _e4046 = axis_b_u002e_sroa_u002e_7_u002e_0_;
                let _e4049 = dual[_e1328];
                let _e4050 = bitcast<f32>(_e4049);
                let _e4053 = dual[_e1333];
                let _e4054 = bitcast<f32>(_e4053);
                let _e4057 = dual[_e1338];
                let _e4058 = bitcast<f32>(_e4057);
                let _e4061 = dual[_e1343];
                let _e4062 = bitcast<f32>(_e4061);
                let _e4067 = (((_e4040 * _e4054) - (_e4038 * _e4058)) + (_e4036 * _e4062));
                let _e4072 = (((_e4036 * _e4058) - (_e4040 * _e4050)) + (_e4038 * _e4062));
                let _e4077 = (((_e4038 * _e4050) - (_e4036 * _e4054)) + (_e4040 * _e4062));
                let _e4098 = dual[_e1413];
                let _e4099 = bitcast<f32>(_e4098);
                let _e4102 = dual[_e1418];
                let _e4103 = bitcast<f32>(_e4102);
                let _e4106 = dual[_e1423];
                let _e4107 = bitcast<f32>(_e4106);
                let _e4110 = dual[_e1428];
                let _e4111 = bitcast<f32>(_e4110);
                let _e4116 = (((_e4046 * _e4103) - (_e4044 * _e4107)) + (_e4042 * _e4111));
                let _e4121 = (((_e4042 * _e4107) - (_e4046 * _e4099)) + (_e4044 * _e4111));
                let _e4126 = (((_e4044 * _e4099) - (_e4042 * _e4103)) + (_e4046 * _e4111));
                let _e4147 = dual[_e1930];
                let _e4148 = bitcast<f32>(_e4147);
                let _e4151 = dual[_e1932];
                let _e4152 = bitcast<f32>(_e4151);
                let _e4155 = dual[_e1934];
                let _e4156 = bitcast<f32>(_e4155);
                let _e4159 = dual[_e1936];
                let _e4160 = bitcast<f32>(_e4159);
                let _e4165 = (((_e4040 * _e4152) - (_e4038 * _e4156)) + (_e4036 * _e4160));
                let _e4170 = (((_e4036 * _e4156) - (_e4040 * _e4148)) + (_e4038 * _e4160));
                let _e4175 = (((_e4038 * _e4148) - (_e4036 * _e4152)) + (_e4040 * _e4160));
                let _e4181 = (_e4036 + (((_e4152 * _e4175) - (_e4156 * _e4170)) * 2f));
                let _e4187 = (_e4038 + (((_e4156 * _e4165) - (_e4148 * _e4175)) * 2f));
                let _e4193 = (_e4040 + (((_e4148 * _e4170) - (_e4152 * _e4165)) * 2f));
                let _e4196 = dual[_e1938];
                let _e4197 = bitcast<f32>(_e4196);
                let _e4200 = dual[_e1940];
                let _e4201 = bitcast<f32>(_e4200);
                let _e4204 = dual[_e1942];
                let _e4205 = bitcast<f32>(_e4204);
                let _e4208 = dual[_e1944];
                let _e4209 = bitcast<f32>(_e4208);
                let _e4214 = (((_e4046 * _e4201) - (_e4044 * _e4205)) + (_e4042 * _e4209));
                let _e4219 = (((_e4042 * _e4205) - (_e4046 * _e4197)) + (_e4044 * _e4209));
                let _e4224 = (((_e4044 * _e4197) - (_e4042 * _e4201)) + (_e4046 * _e4209));
                let _e4245 = (abs(_e4181) < 0.9f);
                let _e4248 = select(0f, 1f, _e4245);
                let _e4251 = select(1f, 0f, _e4245);
                let _e4255 = ((_e4187 * 0f) - (_e4193 * _e4251));
                let _e4259 = ((_e4193 * _e4248) - (_e4181 * 0f));
                let _e4262 = ((_e4181 * _e4251) - (_e4187 * _e4248));
                let _e4264 = length(vec3<f32>(_e4255, _e4259, _e4262));
                if (_e4264 > 0.000000001f) {
                    t1_u002e_sroa_u002e_0_u002e_0_2 = (_e4255 / _e4264);
                    t1_u002e_sroa_u002e_6_u002e_0_1 = (_e4259 / _e4264);
                    t1_u002e_sroa_u002e_9_u002e_0_1 = (_e4262 / _e4264);
                } else {
                    t1_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                    t1_u002e_sroa_u002e_6_u002e_0_1 = 0f;
                    t1_u002e_sroa_u002e_9_u002e_0_1 = 1f;
                }
                let _e4280 = t1_u002e_sroa_u002e_0_u002e_0_2;
                let _e4282 = t1_u002e_sroa_u002e_6_u002e_0_1;
                let _e4284 = t1_u002e_sroa_u002e_9_u002e_0_1;
                let _e4287 = ((_e4193 * _e4282) - (_e4187 * _e4284));
                let _e4290 = ((_e4181 * _e4284) - (_e4193 * _e4280));
                let _e4293 = ((_e4187 * _e4280) - (_e4181 * _e4282));
                let _e4295 = (_e14 + 23u);
                let _e4298 = storage_0_7_[_e4295];
                let _e4303 = storage_0_7_[(_e14 + 24u)];
                let _e4310 = (_e14 + 26u);
                let _e4313 = storage_0_7_[_e4310];
                let _e4318 = storage_0_7_[(_e14 + 27u)];
                let _e4324 = ((_e4036 + (((_e4054 * _e4077) - (_e4058 * _e4072)) * 2f)) - (_e4042 + (((_e4103 * _e4126) - (_e4107 * _e4121)) * 2f)));
                let _e4325 = ((_e4038 + (((_e4058 * _e4067) - (_e4050 * _e4077)) * 2f)) - (_e4044 + (((_e4107 * _e4116) - (_e4099 * _e4126)) * 2f)));
                let _e4326 = ((_e4040 + (((_e4050 * _e4072) - (_e4054 * _e4067)) * 2f)) - (_e4046 + (((_e4099 * _e4121) - (_e4103 * _e4116)) * 2f)));
                let _e4327 = (_e4181 - (_e4042 + (((_e4201 * _e4224) - (_e4205 * _e4219)) * 2f)));
                let _e4328 = (_e4187 - (_e4044 + (((_e4205 * _e4214) - (_e4197 * _e4224)) * 2f)));
                let _e4329 = (_e4193 - (_e4046 + (((_e4197 * _e4219) - (_e4201 * _e4214)) * 2f)));
                let _e4338 = (dot(vec3<f32>(_e4280, _e4282, _e4284), vec3<f32>(_e4324, _e4325, _e4326)) - (dot(vec3<f32>(_e4280, _e4282, _e4284), vec3<f32>(_e4327, _e4328, _e4329)) * 0.99f));
                if !((abs(_e4338) >= 0.0000001f)) {
                    lam_u002e_sroa_u002e_0_u002e_0_2 = _e4298;
                    pen_u002e_sroa_u002e_0_u002e_0_2 = _e4313;
                } else {
                    lam_u002e_sroa_u002e_0_u002e_0_2 = ((_e4338 * _e4313) + _e4298);
                    pen_u002e_sroa_u002e_0_u002e_0_2 = min((_e4313 + (abs(_e4338) * 100f)), 10000000000f);
                }
                let _e4356 = lam_u002e_sroa_u002e_0_u002e_0_2;
                let _e4358 = pen_u002e_sroa_u002e_0_u002e_0_2;
                storage_0_7_[_e4295] = _e4356;
                storage_0_7_[_e4310] = _e4358;
                let _e4371 = (dot(vec3<f32>(_e4287, _e4290, _e4293), vec3<f32>(_e4324, _e4325, _e4326)) - (dot(vec3<f32>(_e4287, _e4290, _e4293), vec3<f32>(_e4327, _e4328, _e4329)) * 0.99f));
                if !((abs(_e4371) >= 0.0000001f)) {
                    lam_u002e_sroa_u002e_6_u002e_0_1 = _e4303;
                    pen_u002e_sroa_u002e_6_u002e_0_1 = _e4318;
                } else {
                    lam_u002e_sroa_u002e_6_u002e_0_1 = ((_e4371 * _e4318) + _e4303);
                    pen_u002e_sroa_u002e_6_u002e_0_1 = min((_e4318 + (abs(_e4371) * 100f)), 10000000000f);
                }
                let _e4389 = lam_u002e_sroa_u002e_6_u002e_0_1;
                let _e4391 = pen_u002e_sroa_u002e_6_u002e_0_1;
                storage_0_7_[(_e14 + 24u)] = _e4389;
                storage_0_7_[(_e14 + 27u)] = _e4391;
            }
            case 8u: {
                let _e4402 = dual[_e1649];
                let _e4406 = dual[_e1654];
                let _e4410 = dual[_e1659];
                let _e4414 = dual[_e1664];
                let _e4418 = dual[_e1669];
                let _e4422 = dual[_e1674];
                axis_a_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4402);
                axis_a_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e4406);
                axis_a_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e4410);
                axis_b_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4414);
                axis_b_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e4418);
                axis_b_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e4422);
                let _e4431 = axis_a_u002e_sroa_u002e_0_u002e_0_;
                let _e4433 = axis_a_u002e_sroa_u002e_6_u002e_0_;
                let _e4435 = axis_a_u002e_sroa_u002e_7_u002e_0_;
                let _e4437 = axis_b_u002e_sroa_u002e_0_u002e_0_;
                let _e4439 = axis_b_u002e_sroa_u002e_6_u002e_0_;
                let _e4441 = axis_b_u002e_sroa_u002e_7_u002e_0_;
                let _e4444 = dual[_e1328];
                let _e4445 = bitcast<f32>(_e4444);
                let _e4448 = dual[_e1333];
                let _e4449 = bitcast<f32>(_e4448);
                let _e4452 = dual[_e1338];
                let _e4453 = bitcast<f32>(_e4452);
                let _e4456 = dual[_e1343];
                let _e4457 = bitcast<f32>(_e4456);
                let _e4462 = (((_e4435 * _e4449) - (_e4433 * _e4453)) + (_e4431 * _e4457));
                let _e4467 = (((_e4431 * _e4453) - (_e4435 * _e4445)) + (_e4433 * _e4457));
                let _e4472 = (((_e4433 * _e4445) - (_e4431 * _e4449)) + (_e4435 * _e4457));
                let _e4493 = dual[_e1413];
                let _e4494 = bitcast<f32>(_e4493);
                let _e4497 = dual[_e1418];
                let _e4498 = bitcast<f32>(_e4497);
                let _e4501 = dual[_e1423];
                let _e4502 = bitcast<f32>(_e4501);
                let _e4505 = dual[_e1428];
                let _e4506 = bitcast<f32>(_e4505);
                let _e4511 = (((_e4441 * _e4498) - (_e4439 * _e4502)) + (_e4437 * _e4506));
                let _e4516 = (((_e4437 * _e4502) - (_e4441 * _e4494)) + (_e4439 * _e4506));
                let _e4521 = (((_e4439 * _e4494) - (_e4437 * _e4498)) + (_e4441 * _e4506));
                let _e4542 = dual[_e1930];
                let _e4543 = bitcast<f32>(_e4542);
                let _e4546 = dual[_e1932];
                let _e4547 = bitcast<f32>(_e4546);
                let _e4550 = dual[_e1934];
                let _e4551 = bitcast<f32>(_e4550);
                let _e4554 = dual[_e1936];
                let _e4555 = bitcast<f32>(_e4554);
                let _e4560 = (((_e4435 * _e4547) - (_e4433 * _e4551)) + (_e4431 * _e4555));
                let _e4565 = (((_e4431 * _e4551) - (_e4435 * _e4543)) + (_e4433 * _e4555));
                let _e4570 = (((_e4433 * _e4543) - (_e4431 * _e4547)) + (_e4435 * _e4555));
                let _e4576 = (_e4431 + (((_e4547 * _e4570) - (_e4551 * _e4565)) * 2f));
                let _e4582 = (_e4433 + (((_e4551 * _e4560) - (_e4543 * _e4570)) * 2f));
                let _e4588 = (_e4435 + (((_e4543 * _e4565) - (_e4547 * _e4560)) * 2f));
                let _e4591 = dual[_e1938];
                let _e4592 = bitcast<f32>(_e4591);
                let _e4595 = dual[_e1940];
                let _e4596 = bitcast<f32>(_e4595);
                let _e4599 = dual[_e1942];
                let _e4600 = bitcast<f32>(_e4599);
                let _e4603 = dual[_e1944];
                let _e4604 = bitcast<f32>(_e4603);
                let _e4609 = (((_e4441 * _e4596) - (_e4439 * _e4600)) + (_e4437 * _e4604));
                let _e4614 = (((_e4437 * _e4600) - (_e4441 * _e4592)) + (_e4439 * _e4604));
                let _e4619 = (((_e4439 * _e4592) - (_e4437 * _e4596)) + (_e4441 * _e4604));
                let _e4640 = (abs(_e4576) < 0.9f);
                let _e4643 = select(0f, 1f, _e4640);
                let _e4646 = select(1f, 0f, _e4640);
                let _e4650 = ((_e4582 * 0f) - (_e4588 * _e4646));
                let _e4654 = ((_e4588 * _e4643) - (_e4576 * 0f));
                let _e4657 = ((_e4576 * _e4646) - (_e4582 * _e4643));
                let _e4659 = length(vec3<f32>(_e4650, _e4654, _e4657));
                if (_e4659 > 0.000000001f) {
                    t1_u002e_sroa_u002e_0_u002e_0_2 = (_e4650 / _e4659);
                    t1_u002e_sroa_u002e_6_u002e_0_1 = (_e4654 / _e4659);
                    t1_u002e_sroa_u002e_9_u002e_0_1 = (_e4657 / _e4659);
                } else {
                    t1_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                    t1_u002e_sroa_u002e_6_u002e_0_1 = 0f;
                    t1_u002e_sroa_u002e_9_u002e_0_1 = 1f;
                }
                let _e4675 = t1_u002e_sroa_u002e_0_u002e_0_2;
                let _e4677 = t1_u002e_sroa_u002e_6_u002e_0_1;
                let _e4679 = t1_u002e_sroa_u002e_9_u002e_0_1;
                let _e4682 = ((_e4588 * _e4677) - (_e4582 * _e4679));
                let _e4685 = ((_e4576 * _e4679) - (_e4588 * _e4675));
                let _e4688 = ((_e4582 * _e4675) - (_e4576 * _e4677));
                let _e4690 = (_e14 + 23u);
                let _e4693 = storage_0_7_[_e4690];
                let _e4698 = storage_0_7_[(_e14 + 24u)];
                let _e4705 = (_e14 + 26u);
                let _e4708 = storage_0_7_[_e4705];
                let _e4713 = storage_0_7_[(_e14 + 27u)];
                let _e4719 = ((_e4431 + (((_e4449 * _e4472) - (_e4453 * _e4467)) * 2f)) - (_e4437 + (((_e4498 * _e4521) - (_e4502 * _e4516)) * 2f)));
                let _e4720 = ((_e4433 + (((_e4453 * _e4462) - (_e4445 * _e4472)) * 2f)) - (_e4439 + (((_e4502 * _e4511) - (_e4494 * _e4521)) * 2f)));
                let _e4721 = ((_e4435 + (((_e4445 * _e4467) - (_e4449 * _e4462)) * 2f)) - (_e4441 + (((_e4494 * _e4516) - (_e4498 * _e4511)) * 2f)));
                let _e4722 = (_e4576 - (_e4437 + (((_e4596 * _e4619) - (_e4600 * _e4614)) * 2f)));
                let _e4723 = (_e4582 - (_e4439 + (((_e4600 * _e4609) - (_e4592 * _e4619)) * 2f)));
                let _e4724 = (_e4588 - (_e4441 + (((_e4592 * _e4614) - (_e4596 * _e4609)) * 2f)));
                let _e4733 = (dot(vec3<f32>(_e4675, _e4677, _e4679), vec3<f32>(_e4719, _e4720, _e4721)) - (dot(vec3<f32>(_e4675, _e4677, _e4679), vec3<f32>(_e4722, _e4723, _e4724)) * 0.99f));
                if !((abs(_e4733) >= 0.0000001f)) {
                    lam_u002e_sroa_u002e_0_u002e_0_2 = _e4693;
                    pen_u002e_sroa_u002e_0_u002e_0_2 = _e4708;
                } else {
                    lam_u002e_sroa_u002e_0_u002e_0_2 = ((_e4733 * _e4708) + _e4693);
                    pen_u002e_sroa_u002e_0_u002e_0_2 = min((_e4708 + (abs(_e4733) * 100f)), 10000000000f);
                }
                let _e4751 = lam_u002e_sroa_u002e_0_u002e_0_2;
                let _e4753 = pen_u002e_sroa_u002e_0_u002e_0_2;
                storage_0_7_[_e4690] = _e4751;
                storage_0_7_[_e4705] = _e4753;
                let _e4766 = (dot(vec3<f32>(_e4682, _e4685, _e4688), vec3<f32>(_e4719, _e4720, _e4721)) - (dot(vec3<f32>(_e4682, _e4685, _e4688), vec3<f32>(_e4722, _e4723, _e4724)) * 0.99f));
                if !((abs(_e4766) >= 0.0000001f)) {
                    lam_u002e_sroa_u002e_6_u002e_0_1 = _e4698;
                    pen_u002e_sroa_u002e_6_u002e_0_1 = _e4713;
                } else {
                    lam_u002e_sroa_u002e_6_u002e_0_1 = ((_e4766 * _e4713) + _e4698);
                    pen_u002e_sroa_u002e_6_u002e_0_1 = min((_e4713 + (abs(_e4766) * 100f)), 10000000000f);
                }
                let _e4784 = lam_u002e_sroa_u002e_6_u002e_0_1;
                let _e4786 = pen_u002e_sroa_u002e_6_u002e_0_1;
                storage_0_7_[(_e14 + 24u)] = _e4784;
                storage_0_7_[(_e14 + 27u)] = _e4786;
            }
            default: {
            }
        }
        let _e4797 = dual[_e1610];
        let _e4801 = dual[_e1615];
        if !((bitcast<f32>(_e4797) <= bitcast<f32>(_e4801))) {
        } else {
            let _e4807 = dual[_e1571];
            switch _e4807 {
                case 2u: {
                    let _e4810 = dual[_e1328];
                    let _e4811 = bitcast<f32>(_e4810);
                    let _e4814 = dual[_e1333];
                    let _e4815 = bitcast<f32>(_e4814);
                    let _e4818 = dual[_e1338];
                    let _e4819 = bitcast<f32>(_e4818);
                    let _e4822 = dual[_e1343];
                    let _e4823 = bitcast<f32>(_e4822);
                    let _e4826 = dual[_e1413];
                    let _e4827 = bitcast<f32>(_e4826);
                    let _e4830 = dual[_e1418];
                    let _e4831 = bitcast<f32>(_e4830);
                    let _e4834 = dual[_e1423];
                    let _e4835 = bitcast<f32>(_e4834);
                    let _e4838 = dual[_e1428];
                    let _e4839 = bitcast<f32>(_e4838);
                    let _e4842 = dual[_e1575];
                    let _e4843 = bitcast<f32>(_e4842);
                    let _e4846 = dual[_e1580];
                    let _e4847 = bitcast<f32>(_e4846);
                    let _e4850 = dual[_e1585];
                    let _e4851 = bitcast<f32>(_e4850);
                    let _e4885 = (atan2(dot(vec3<f32>(((_e4819 * _e4831) + (((_e4823 * _e4827) - (_e4811 * _e4839)) - (_e4815 * _e4835))), ((((_e4823 * _e4831) + (_e4811 * _e4835)) - (_e4815 * _e4839)) - (_e4819 * _e4827)), (((_e4815 * _e4827) + ((_e4823 * _e4835) - (_e4811 * _e4831))) - (_e4819 * _e4839))), vec3<f32>(_e4843, _e4847, _e4851)), ((_e4819 * _e4835) + ((_e4815 * _e4831) + ((_e4811 * _e4827) + (_e4823 * _e4839))))) * 2f);
                    let _e4896 = dual[_e1605];
                    let _e4897 = bitcast<f32>(_e4896);
                    let _e4898 = ((_e4885 - (floor(((_e4885 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e4897);
                    let _e4906 = (_e4898 - (floor(((_e4898 + 3.1415927f) / 6.2831855f)) * 6.2831855f));
                    let _e4909 = dual[_e1610];
                    let _e4910 = bitcast<f32>(_e4909);
                    let _e4913 = dual[_e1615];
                    let _e4914 = bitcast<f32>(_e4913);
                    let _e4917 = dual[_e1620];
                    let _e4918 = bitcast<f32>(_e4917);
                    let _e4922 = !((_e4906 <= (_e4910 + 0.005f)));
                    let _e4926 = !((_e4906 >= (_e4914 + -0.005f)));
                    if (_e4922 & _e4926) {
                        if (_e4918 < 0f) {
                            state_u002e_sroa_u002e_0_u002e_0_2 = 1u;
                        } else {
                            state_u002e_sroa_u002e_0_u002e_0_2 = select(0u, 2u, (_e4918 > 0f));
                        }
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_2 = select(1u, select(2u, 0u, _e4926), _e4922);
                    }
                    let _e4945 = state_u002e_sroa_u002e_0_u002e_0_2;
                    if (_e4945 == 0u) {
                        storage_0_7_[_e1131] = 0f;
                    } else {
                        let _e4952 = (_e4945 == 1u);
                        let _e4955 = dual[_e1930];
                        let _e4956 = bitcast<f32>(_e4955);
                        let _e4959 = dual[_e1932];
                        let _e4960 = bitcast<f32>(_e4959);
                        let _e4963 = dual[_e1934];
                        let _e4964 = bitcast<f32>(_e4963);
                        let _e4967 = dual[_e1936];
                        let _e4968 = bitcast<f32>(_e4967);
                        let _e4971 = dual[_e1938];
                        let _e4972 = bitcast<f32>(_e4971);
                        let _e4975 = dual[_e1940];
                        let _e4976 = bitcast<f32>(_e4975);
                        let _e4979 = dual[_e1942];
                        let _e4980 = bitcast<f32>(_e4979);
                        let _e4983 = dual[_e1944];
                        let _e4984 = bitcast<f32>(_e4983);
                        let _e5018 = (atan2(dot(vec3<f32>(((_e4964 * _e4976) + (((_e4968 * _e4972) - (_e4956 * _e4984)) - (_e4960 * _e4980))), ((((_e4968 * _e4976) + (_e4956 * _e4980)) - (_e4960 * _e4984)) - (_e4964 * _e4972)), (((_e4960 * _e4972) + ((_e4968 * _e4980) - (_e4956 * _e4976))) - (_e4964 * _e4984))), vec3<f32>(_e4843, _e4847, _e4851)), ((_e4964 * _e4980) + ((_e4960 * _e4976) + ((_e4956 * _e4972) + (_e4968 * _e4984))))) * 2f);
                        let _e5027 = ((_e5018 - (floor(((_e5018 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e4897);
                        let _e5036 = select(_e4914, _e4910, _e4952);
                        let _e5037 = ((_e5027 - (floor(((_e5027 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e5036);
                        if _e4952 {
                            violation_u002e_sroa_u002e_0_u002e_0_2 = min(_e5037, 0f);
                        } else {
                            violation_u002e_sroa_u002e_0_u002e_0_2 = max(_e5037, 0f);
                        }
                        let _e5045 = violation_u002e_sroa_u002e_0_u002e_0_2;
                        let _e5049 = ((_e4906 - _e5036) - (_e5045 * 0.99f));
                        if !((abs(_e5049) >= 0.0000001f)) {
                        } else {
                            let _e5055 = (_e14 + 28u);
                            let _e5058 = storage_0_7_[_e5055];
                            let _e5060 = (_e4918 + (_e5049 * _e5058));
                            if _e4952 {
                                dual_u002e_sroa_u002e_0_u002e_0_ = min(_e5060, 0f);
                            } else {
                                dual_u002e_sroa_u002e_0_u002e_0_ = max(_e5060, 0f);
                            }
                            let _e5068 = dual_u002e_sroa_u002e_0_u002e_0_;
                            storage_0_7_[_e1131] = _e5068;
                            storage_0_7_[_e5055] = min((_e5058 + (abs(_e5049) * 100f)), 10000f);
                        }
                    }
                }
                case 3u: {
                    let _e5081 = dual[_e1328];
                    let _e5082 = bitcast<f32>(_e5081);
                    let _e5085 = dual[_e1333];
                    let _e5086 = bitcast<f32>(_e5085);
                    let _e5089 = dual[_e1338];
                    let _e5090 = bitcast<f32>(_e5089);
                    let _e5093 = dual[_e1343];
                    let _e5094 = bitcast<f32>(_e5093);
                    let _e5097 = dual[_e1575];
                    let _e5098 = bitcast<f32>(_e5097);
                    let _e5101 = dual[_e1580];
                    let _e5102 = bitcast<f32>(_e5101);
                    let _e5105 = dual[_e1585];
                    let _e5106 = bitcast<f32>(_e5105);
                    let _e5111 = ((_e5094 * _e5098) + ((_e5086 * _e5106) - (_e5090 * _e5102)));
                    let _e5116 = ((_e5094 * _e5102) + ((_e5090 * _e5098) - (_e5082 * _e5106)));
                    let _e5121 = (((_e5082 * _e5102) - (_e5086 * _e5098)) + (_e5094 * _e5106));
                    let _e5127 = (_e5098 + (((_e5086 * _e5121) - (_e5090 * _e5116)) * 2f));
                    let _e5133 = (_e5102 + (((_e5090 * _e5111) - (_e5082 * _e5121)) * 2f));
                    let _e5139 = (_e5106 + (((_e5082 * _e5116) - (_e5086 * _e5111)) * 2f));
                    let _e5141 = length(vec3<f32>(_e5127, _e5133, _e5139));
                    if (_e5141 > 0.000000001f) {
                        wa_u002e_sroa_u002e_0_u002e_0_ = (_e5127 / _e5141);
                        wa_u002e_sroa_u002e_6_u002e_0_ = (_e5133 / _e5141);
                        wa_u002e_sroa_u002e_8_u002e_0_ = (_e5139 / _e5141);
                    } else {
                        wa_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        wa_u002e_sroa_u002e_6_u002e_0_ = 0f;
                        wa_u002e_sroa_u002e_8_u002e_0_ = 1f;
                    }
                    let _e5157 = wa_u002e_sroa_u002e_0_u002e_0_;
                    let _e5159 = wa_u002e_sroa_u002e_6_u002e_0_;
                    let _e5161 = wa_u002e_sroa_u002e_8_u002e_0_;
                    let _e5164 = dual[_e1328];
                    let _e5165 = bitcast<f32>(_e5164);
                    let _e5168 = dual[_e1333];
                    let _e5169 = bitcast<f32>(_e5168);
                    let _e5172 = dual[_e1338];
                    let _e5173 = bitcast<f32>(_e5172);
                    let _e5176 = dual[_e1343];
                    let _e5177 = bitcast<f32>(_e5176);
                    let _e5180 = dual[_e1506];
                    let _e5181 = bitcast<f32>(_e5180);
                    let _e5184 = dual[_e1511];
                    let _e5185 = bitcast<f32>(_e5184);
                    let _e5188 = dual[_e1516];
                    let _e5189 = bitcast<f32>(_e5188);
                    let _e5194 = ((_e5177 * _e5181) + ((_e5169 * _e5189) - (_e5173 * _e5185)));
                    let _e5199 = ((_e5177 * _e5185) + ((_e5173 * _e5181) - (_e5165 * _e5189)));
                    let _e5204 = (((_e5165 * _e5185) - (_e5169 * _e5181)) + (_e5177 * _e5189));
                    let _e5225 = dual[_e1413];
                    let _e5226 = bitcast<f32>(_e5225);
                    let _e5229 = dual[_e1418];
                    let _e5230 = bitcast<f32>(_e5229);
                    let _e5233 = dual[_e1423];
                    let _e5234 = bitcast<f32>(_e5233);
                    let _e5237 = dual[_e1428];
                    let _e5238 = bitcast<f32>(_e5237);
                    let _e5241 = dual[_e1521];
                    let _e5242 = bitcast<f32>(_e5241);
                    let _e5245 = dual[_e1526];
                    let _e5246 = bitcast<f32>(_e5245);
                    let _e5249 = dual[_e1531];
                    let _e5250 = bitcast<f32>(_e5249);
                    let _e5255 = ((_e5238 * _e5242) + ((_e5230 * _e5250) - (_e5234 * _e5246)));
                    let _e5260 = ((_e5238 * _e5246) + ((_e5234 * _e5242) - (_e5226 * _e5250)));
                    let _e5265 = (((_e5226 * _e5246) - (_e5230 * _e5242)) + (_e5238 * _e5250));
                    let _e5288 = dual[(0u + 53u)];
                    let _e5295 = dual[(0u + 36u)];
                    let _e5303 = dual[(0u + 54u)];
                    let _e5310 = dual[(0u + 37u)];
                    let _e5318 = dual[(0u + 55u)];
                    let _e5325 = dual[(0u + 38u)];
                    let _e5334 = dual[_e1605];
                    let _e5335 = bitcast<f32>(_e5334);
                    let _e5336 = (dot(vec3<f32>(_e5157, _e5159, _e5161), vec3<f32>((((bitcast<f32>(_e5288) + (_e5242 + (((_e5230 * _e5265) - (_e5234 * _e5260)) * 2f))) - bitcast<f32>(_e5295)) - (_e5181 + (((_e5169 * _e5204) - (_e5173 * _e5199)) * 2f))), (((bitcast<f32>(_e5303) + (_e5246 + (((_e5234 * _e5255) - (_e5226 * _e5265)) * 2f))) - bitcast<f32>(_e5310)) - (_e5185 + (((_e5173 * _e5194) - (_e5165 * _e5204)) * 2f))), (((bitcast<f32>(_e5318) + (_e5250 + (((_e5226 * _e5260) - (_e5230 * _e5255)) * 2f))) - bitcast<f32>(_e5325)) - (_e5189 + (((_e5165 * _e5199) - (_e5169 * _e5194)) * 2f))))) - _e5335);
                    let _e5339 = dual[_e1610];
                    let _e5340 = bitcast<f32>(_e5339);
                    let _e5343 = dual[_e1615];
                    let _e5344 = bitcast<f32>(_e5343);
                    let _e5347 = dual[_e1620];
                    let _e5348 = bitcast<f32>(_e5347);
                    let _e5352 = !((_e5336 <= (_e5340 + 0.002f)));
                    let _e5356 = !((_e5336 >= (_e5344 + -0.002f)));
                    if (_e5352 & _e5356) {
                        if (_e5348 < 0f) {
                            state_u002e_sroa_u002e_0_u002e_0_ = 1u;
                        } else {
                            state_u002e_sroa_u002e_0_u002e_0_ = select(0u, 2u, (_e5348 > 0f));
                        }
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_ = select(1u, select(2u, 0u, _e5356), _e5352);
                    }
                    let _e5375 = state_u002e_sroa_u002e_0_u002e_0_;
                    if (_e5375 == 0u) {
                        storage_0_7_[_e1131] = 0f;
                    } else {
                        let _e5382 = (_e5375 == 1u);
                        let _e5385 = dual[_e1930];
                        let _e5386 = bitcast<f32>(_e5385);
                        let _e5389 = dual[_e1932];
                        let _e5390 = bitcast<f32>(_e5389);
                        let _e5393 = dual[_e1934];
                        let _e5394 = bitcast<f32>(_e5393);
                        let _e5397 = dual[_e1936];
                        let _e5398 = bitcast<f32>(_e5397);
                        let _e5401 = dual[_e1575];
                        let _e5402 = bitcast<f32>(_e5401);
                        let _e5405 = dual[_e1580];
                        let _e5406 = bitcast<f32>(_e5405);
                        let _e5409 = dual[_e1585];
                        let _e5410 = bitcast<f32>(_e5409);
                        let _e5415 = ((_e5398 * _e5402) + ((_e5390 * _e5410) - (_e5394 * _e5406)));
                        let _e5420 = ((_e5398 * _e5406) + ((_e5394 * _e5402) - (_e5386 * _e5410)));
                        let _e5425 = (((_e5386 * _e5406) - (_e5390 * _e5402)) + (_e5398 * _e5410));
                        let _e5431 = (_e5402 + (((_e5390 * _e5425) - (_e5394 * _e5420)) * 2f));
                        let _e5437 = (_e5406 + (((_e5394 * _e5415) - (_e5386 * _e5425)) * 2f));
                        let _e5443 = (_e5410 + (((_e5386 * _e5420) - (_e5390 * _e5415)) * 2f));
                        let _e5445 = length(vec3<f32>(_e5431, _e5437, _e5443));
                        if (_e5445 > 0.000000001f) {
                            axis0_u002e_sroa_u002e_0_u002e_0_1 = (_e5431 / _e5445);
                            axis0_u002e_sroa_u002e_5_u002e_0_1 = (_e5437 / _e5445);
                            axis0_u002e_sroa_u002e_7_u002e_0_1 = (_e5443 / _e5445);
                        } else {
                            axis0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                            axis0_u002e_sroa_u002e_5_u002e_0_1 = 0f;
                            axis0_u002e_sroa_u002e_7_u002e_0_1 = 1f;
                        }
                        let _e5461 = axis0_u002e_sroa_u002e_0_u002e_0_1;
                        let _e5463 = axis0_u002e_sroa_u002e_5_u002e_0_1;
                        let _e5465 = axis0_u002e_sroa_u002e_7_u002e_0_1;
                        let _e5468 = dual[_e1930];
                        let _e5469 = bitcast<f32>(_e5468);
                        let _e5472 = dual[_e1932];
                        let _e5473 = bitcast<f32>(_e5472);
                        let _e5476 = dual[_e1934];
                        let _e5477 = bitcast<f32>(_e5476);
                        let _e5480 = dual[_e1936];
                        let _e5481 = bitcast<f32>(_e5480);
                        let _e5486 = (((_e5189 * _e5473) - (_e5185 * _e5477)) + (_e5181 * _e5481));
                        let _e5491 = (((_e5181 * _e5477) - (_e5189 * _e5469)) + (_e5185 * _e5481));
                        let _e5496 = (((_e5185 * _e5469) - (_e5181 * _e5473)) + (_e5189 * _e5481));
                        let _e5517 = dual[_e1938];
                        let _e5518 = bitcast<f32>(_e5517);
                        let _e5521 = dual[_e1940];
                        let _e5522 = bitcast<f32>(_e5521);
                        let _e5525 = dual[_e1942];
                        let _e5526 = bitcast<f32>(_e5525);
                        let _e5529 = dual[_e1944];
                        let _e5530 = bitcast<f32>(_e5529);
                        let _e5535 = (((_e5250 * _e5522) - (_e5246 * _e5526)) + (_e5242 * _e5530));
                        let _e5540 = (((_e5242 * _e5526) - (_e5250 * _e5518)) + (_e5246 * _e5530));
                        let _e5545 = (((_e5246 * _e5518) - (_e5242 * _e5522)) + (_e5250 * _e5530));
                        let _e5568 = dual[(0u + 56u)];
                        let _e5575 = dual[(0u + 39u)];
                        let _e5583 = dual[(0u + 57u)];
                        let _e5590 = dual[(0u + 40u)];
                        let _e5598 = dual[(0u + 58u)];
                        let _e5605 = dual[(0u + 41u)];
                        let _e5613 = select(_e5344, _e5340, _e5382);
                        let _e5614 = ((dot(vec3<f32>(_e5461, _e5463, _e5465), vec3<f32>((((bitcast<f32>(_e5568) + (_e5242 + (((_e5522 * _e5545) - (_e5526 * _e5540)) * 2f))) - bitcast<f32>(_e5575)) - (_e5181 + (((_e5473 * _e5496) - (_e5477 * _e5491)) * 2f))), (((bitcast<f32>(_e5583) + (_e5246 + (((_e5526 * _e5535) - (_e5518 * _e5545)) * 2f))) - bitcast<f32>(_e5590)) - (_e5185 + (((_e5477 * _e5486) - (_e5469 * _e5496)) * 2f))), (((bitcast<f32>(_e5598) + (_e5250 + (((_e5518 * _e5540) - (_e5522 * _e5535)) * 2f))) - bitcast<f32>(_e5605)) - (_e5189 + (((_e5469 * _e5491) - (_e5473 * _e5486)) * 2f))))) - _e5335) - _e5613);
                        if _e5382 {
                            violation_u002e_sroa_u002e_0_u002e_0_ = min(_e5614, 0f);
                        } else {
                            violation_u002e_sroa_u002e_0_u002e_0_ = max(_e5614, 0f);
                        }
                        let _e5622 = violation_u002e_sroa_u002e_0_u002e_0_;
                        let _e5626 = ((_e5336 - _e5613) - (_e5622 * 0.99f));
                        if !((abs(_e5626) >= 0.0000001f)) {
                        } else {
                            let _e5632 = (_e14 + 22u);
                            let _e5635 = storage_0_7_[_e5632];
                            let _e5637 = (_e5348 + (_e5626 * _e5635));
                            if _e5382 {
                                dual2_u002e_sroa_u002e_0_u002e_0_ = min(_e5637, 0f);
                            } else {
                                dual2_u002e_sroa_u002e_0_u002e_0_ = max(_e5637, 0f);
                            }
                            let _e5645 = dual2_u002e_sroa_u002e_0_u002e_0_;
                            storage_0_7_[_e1131] = _e5645;
                            storage_0_7_[_e5632] = min((_e5635 + (abs(_e5626) * 10000f)), 10000f);
                        }
                    }
                }
                default: {
                }
            }
        }
        let _e5658 = dual[_e1571];
        if (_e5658 == 9u) {
        } else {
            return;
        }
        let _e5663 = storage_0_7_[_e2386];
        let _e5666 = storage_0_7_[_e2391];
        let _e5669 = storage_0_7_[_e2396];
        lam[0u] = bitcast<u32>(_e5663);
        lam[(0u + 1u)] = bitcast<u32>(_e5666);
        lam[(0u + 2u)] = bitcast<u32>(_e5669);
        let _e5685 = storage_0_7_[_e2414];
        let _e5688 = storage_0_7_[_e2419];
        let _e5691 = storage_0_7_[_e2424];
        pen[0u] = bitcast<u32>(_e5685);
        pen[(0u + 1u)] = bitcast<u32>(_e5688);
        pen[(0u + 2u)] = bitcast<u32>(_e5691);
        let _e5713 = dual[(0u + 53u)];
        let _e5719 = dual[(0u + 36u)];
        let _e5725 = dual[(0u + 54u)];
        let _e5731 = dual[(0u + 37u)];
        let _e5737 = dual[(0u + 55u)];
        let _e5743 = dual[(0u + 38u)];
        let _e5749 = dual[(0u + 56u)];
        let _e5755 = dual[(0u + 39u)];
        let _e5761 = dual[(0u + 57u)];
        let _e5767 = dual[(0u + 40u)];
        let _e5773 = dual[(0u + 58u)];
        let _e5779 = dual[(0u + 41u)];
        sroa_u002e_0_u002e_0_ = 0u;
        loop {
            let _e5784 = sroa_u002e_0_u002e_0_;
            e[0u] = 0u;
            e[(0u + 1u)] = 0u;
            e[(0u + 2u)] = 0u;
            e[(0u + _e5784)] = bitcast<u32>(1f);
            let _e5803 = dual[_e1328];
            let _e5804 = bitcast<f32>(_e5803);
            let _e5807 = dual[_e1333];
            let _e5808 = bitcast<f32>(_e5807);
            let _e5811 = dual[_e1338];
            let _e5812 = bitcast<f32>(_e5811);
            let _e5815 = dual[_e1343];
            let _e5816 = bitcast<f32>(_e5815);
            let _e5819 = e[0u];
            let _e5820 = bitcast<f32>(_e5819);
            let _e5823 = e[(0u + 1u)];
            let _e5824 = bitcast<f32>(_e5823);
            let _e5827 = e[(0u + 2u)];
            let _e5828 = bitcast<f32>(_e5827);
            let _e5833 = ((_e5816 * _e5820) + ((_e5808 * _e5828) - (_e5812 * _e5824)));
            let _e5838 = ((_e5816 * _e5824) + ((_e5812 * _e5820) - (_e5804 * _e5828)));
            let _e5843 = (((_e5804 * _e5824) - (_e5808 * _e5820)) + (_e5816 * _e5828));
            let _e5849 = (_e5820 + (((_e5808 * _e5843) - (_e5812 * _e5838)) * 2f));
            let _e5855 = (_e5824 + (((_e5812 * _e5833) - (_e5804 * _e5843)) * 2f));
            let _e5861 = (_e5828 + (((_e5804 * _e5838) - (_e5808 * _e5833)) * 2f));
            let _e5863 = length(vec3<f32>(_e5849, _e5855, _e5861));
            if (_e5863 > 0.000000001f) {
                dir_u002e_sroa_u002e_0_u002e_0_ = (_e5849 / _e5863);
                dir_u002e_sroa_u002e_5_u002e_0_ = (_e5855 / _e5863);
                dir_u002e_sroa_u002e_7_u002e_0_ = (_e5861 / _e5863);
            } else {
                dir_u002e_sroa_u002e_0_u002e_0_ = _e5820;
                dir_u002e_sroa_u002e_5_u002e_0_ = _e5824;
                dir_u002e_sroa_u002e_7_u002e_0_ = _e5828;
            }
            let _e5876 = dir_u002e_sroa_u002e_0_u002e_0_;
            let _e5878 = dir_u002e_sroa_u002e_5_u002e_0_;
            let _e5880 = dir_u002e_sroa_u002e_7_u002e_0_;
            let _e5883 = dual[_e1506];
            let _e5884 = bitcast<f32>(_e5883);
            let _e5887 = dual[_e1511];
            let _e5888 = bitcast<f32>(_e5887);
            let _e5891 = dual[_e1516];
            let _e5892 = bitcast<f32>(_e5891);
            let _e5897 = ((_e5816 * _e5884) + ((_e5808 * _e5892) - (_e5812 * _e5888)));
            let _e5902 = ((_e5816 * _e5888) + ((_e5812 * _e5884) - (_e5804 * _e5892)));
            let _e5907 = (((_e5804 * _e5888) - (_e5808 * _e5884)) + (_e5816 * _e5892));
            let _e5928 = dual[_e1413];
            let _e5929 = bitcast<f32>(_e5928);
            let _e5932 = dual[_e1418];
            let _e5933 = bitcast<f32>(_e5932);
            let _e5936 = dual[_e1423];
            let _e5937 = bitcast<f32>(_e5936);
            let _e5940 = dual[_e1428];
            let _e5941 = bitcast<f32>(_e5940);
            let _e5944 = dual[_e1521];
            let _e5945 = bitcast<f32>(_e5944);
            let _e5948 = dual[_e1526];
            let _e5949 = bitcast<f32>(_e5948);
            let _e5952 = dual[_e1531];
            let _e5953 = bitcast<f32>(_e5952);
            let _e5958 = ((_e5941 * _e5945) + ((_e5933 * _e5953) - (_e5937 * _e5949)));
            let _e5963 = ((_e5941 * _e5949) + ((_e5937 * _e5945) - (_e5929 * _e5953)));
            let _e5968 = (((_e5929 * _e5949) - (_e5933 * _e5945)) + (_e5941 * _e5953));
            let _e5989 = dual[_e1536];
            let _e5990 = bitcast<f32>(_e5989);
            let _e5993 = dual[_e1541];
            let _e5994 = bitcast<f32>(_e5993);
            let _e5997 = dual[_e1546];
            let _e5998 = bitcast<f32>(_e5997);
            let _e6003 = ((_e5816 * _e5990) + ((_e5808 * _e5998) - (_e5812 * _e5994)));
            let _e6008 = ((_e5816 * _e5994) + ((_e5812 * _e5990) - (_e5804 * _e5998)));
            let _e6013 = (((_e5804 * _e5994) - (_e5808 * _e5990)) + (_e5816 * _e5998));
            let _e6046 = dot(vec3<f32>(_e5876, _e5878, _e5880), vec3<f32>(((((bitcast<f32>(_e5713) + (_e5945 + (((_e5933 * _e5968) - (_e5937 * _e5963)) * 2f))) - bitcast<f32>(_e5719)) - (_e5884 + (((_e5808 * _e5907) - (_e5812 * _e5902)) * 2f))) - (_e5990 + (((_e5808 * _e6013) - (_e5812 * _e6008)) * 2f))), ((((bitcast<f32>(_e5725) + (_e5949 + (((_e5937 * _e5958) - (_e5929 * _e5968)) * 2f))) - bitcast<f32>(_e5731)) - (_e5888 + (((_e5812 * _e5897) - (_e5804 * _e5907)) * 2f))) - (_e5994 + (((_e5812 * _e6003) - (_e5804 * _e6013)) * 2f))), (((((_e5953 + (((_e5929 * _e5963) - (_e5933 * _e5958)) * 2f)) + bitcast<f32>(_e5737)) - bitcast<f32>(_e5743)) - (_e5892 + (((_e5804 * _e5902) - (_e5808 * _e5897)) * 2f))) - (_e5998 + (((_e5804 * _e6008) - (_e5808 * _e6003)) * 2f)))));
            let _e6050 = dual[(_e1717 + _e5784)];
            switch _e6050 {
                case 1u: {
                    if !((abs(_e6046) >= 0.0000001f)) {
                    } else {
                        let _e6055 = (0u + _e5784);
                        let _e6058 = pen[_e6055];
                        let _e6059 = bitcast<f32>(_e6058);
                        let _e6061 = (0u + _e5784);
                        let _e6064 = lam[_e6061];
                        let _e6066 = (bitcast<f32>(_e6064) + (_e6046 * _e6059));
                        lam[_e6061] = bitcast<u32>(_e6066);
                        let _e6075 = min((_e6059 + (abs(_e6046) * 10000f)), 10000000000f);
                        pen[_e6055] = bitcast<u32>(_e6075);
                        storage_0_7_[(_e5784 + _e2386)] = _e6066;
                        _8_u002e_sink = _e2414;
                        u002e_sink2_ = _e6075;
                        let _e6085 = _8_u002e_sink;
                        let _e6087 = u002e_sink2_;
                        storage_0_7_[(_e5784 + _e6085)] = _e6087;
                    }
                }
                case 2u: {
                    let _e6091 = (_e1729 + _e5784);
                    let _e6094 = dual[_e6091];
                    let _e6096 = (_e1744 + _e5784);
                    let _e6099 = dual[_e6096];
                    let _e6104 = dual[(0u + _e5784)];
                    let _e6105 = bitcast<f32>(_e6104);
                    let _e6109 = !((_e6046 <= (bitcast<f32>(_e6094) + 0.002f)));
                    let _e6113 = !((_e6046 >= (bitcast<f32>(_e6099) + -0.002f)));
                    if (_e6109 & _e6113) {
                        if (_e6105 < 0f) {
                            state_u002e_sroa_u002e_0_u002e_0_1 = 1u;
                        } else {
                            state_u002e_sroa_u002e_0_u002e_0_1 = select(0u, 2u, (_e6105 > 0f));
                        }
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_1 = select(1u, select(2u, 0u, _e6113), _e6109);
                    }
                    let _e6132 = state_u002e_sroa_u002e_0_u002e_0_1;
                    if (_e6132 == 0u) {
                        _8_u002e_sink = _e1298;
                        u002e_sink2_ = 0f;
                        let _e6139 = _8_u002e_sink;
                        let _e6141 = u002e_sink2_;
                        storage_0_7_[(_e5784 + _e6139)] = _e6141;
                    } else {
                        let _e6146 = (_e6132 == 1u);
                        let _e6149 = dual[_e1930];
                        let _e6150 = bitcast<f32>(_e6149);
                        let _e6153 = dual[_e1932];
                        let _e6154 = bitcast<f32>(_e6153);
                        let _e6157 = dual[_e1934];
                        let _e6158 = bitcast<f32>(_e6157);
                        let _e6161 = dual[_e1936];
                        let _e6162 = bitcast<f32>(_e6161);
                        let _e6167 = (((_e5828 * _e6154) - (_e5824 * _e6158)) + (_e5820 * _e6162));
                        let _e6172 = (((_e5820 * _e6158) - (_e5828 * _e6150)) + (_e5824 * _e6162));
                        let _e6177 = (((_e5824 * _e6150) - (_e5820 * _e6154)) + (_e5828 * _e6162));
                        let _e6183 = (_e5820 + (((_e6154 * _e6177) - (_e6158 * _e6172)) * 2f));
                        let _e6189 = (_e5824 + (((_e6158 * _e6167) - (_e6150 * _e6177)) * 2f));
                        let _e6195 = (_e5828 + (((_e6150 * _e6172) - (_e6154 * _e6167)) * 2f));
                        let _e6197 = length(vec3<f32>(_e6183, _e6189, _e6195));
                        if (_e6197 > 0.000000001f) {
                            axis0_u002e_sroa_u002e_0_u002e_0_ = (_e6183 / _e6197);
                            axis0_u002e_sroa_u002e_5_u002e_0_ = (_e6189 / _e6197);
                            axis0_u002e_sroa_u002e_7_u002e_0_ = (_e6195 / _e6197);
                        } else {
                            axis0_u002e_sroa_u002e_0_u002e_0_ = _e5820;
                            axis0_u002e_sroa_u002e_5_u002e_0_ = _e5824;
                            axis0_u002e_sroa_u002e_7_u002e_0_ = _e5828;
                        }
                        let _e6210 = axis0_u002e_sroa_u002e_0_u002e_0_;
                        let _e6212 = axis0_u002e_sroa_u002e_5_u002e_0_;
                        let _e6214 = axis0_u002e_sroa_u002e_7_u002e_0_;
                        let _e6219 = (((_e5892 * _e6154) - (_e5888 * _e6158)) + (_e5884 * _e6162));
                        let _e6224 = (((_e5884 * _e6158) - (_e5892 * _e6150)) + (_e5888 * _e6162));
                        let _e6229 = (((_e5888 * _e6150) - (_e5884 * _e6154)) + (_e5892 * _e6162));
                        let _e6250 = dual[_e1938];
                        let _e6251 = bitcast<f32>(_e6250);
                        let _e6254 = dual[_e1940];
                        let _e6255 = bitcast<f32>(_e6254);
                        let _e6258 = dual[_e1942];
                        let _e6259 = bitcast<f32>(_e6258);
                        let _e6262 = dual[_e1944];
                        let _e6263 = bitcast<f32>(_e6262);
                        let _e6268 = (((_e5953 * _e6255) - (_e5949 * _e6259)) + (_e5945 * _e6263));
                        let _e6273 = (((_e5945 * _e6259) - (_e5953 * _e6251)) + (_e5949 * _e6263));
                        let _e6278 = (((_e5949 * _e6251) - (_e5945 * _e6255)) + (_e5953 * _e6263));
                        let _e6301 = (((_e5998 * _e6154) - (_e5994 * _e6158)) + (_e5990 * _e6162));
                        let _e6306 = (((_e5990 * _e6158) - (_e5998 * _e6150)) + (_e5994 * _e6162));
                        let _e6311 = (((_e5994 * _e6150) - (_e5990 * _e6154)) + (_e5998 * _e6162));
                        let _e6348 = dual[select(_e6096, _e6091, _e6146)];
                        let _e6349 = bitcast<f32>(_e6348);
                        let _e6350 = (dot(vec3<f32>(_e6210, _e6212, _e6214), vec3<f32>(((((bitcast<f32>(_e5749) + (_e5945 + (((_e6255 * _e6278) - (_e6259 * _e6273)) * 2f))) - bitcast<f32>(_e5755)) - (_e5884 + (((_e6154 * _e6229) - (_e6158 * _e6224)) * 2f))) - (_e5990 + (((_e6154 * _e6311) - (_e6158 * _e6306)) * 2f))), ((((bitcast<f32>(_e5761) + (_e5949 + (((_e6259 * _e6268) - (_e6251 * _e6278)) * 2f))) - bitcast<f32>(_e5767)) - (_e5888 + (((_e6158 * _e6219) - (_e6150 * _e6229)) * 2f))) - (_e5994 + (((_e6158 * _e6301) - (_e6150 * _e6311)) * 2f))), ((((bitcast<f32>(_e5773) + (_e5953 + (((_e6251 * _e6273) - (_e6255 * _e6268)) * 2f))) - bitcast<f32>(_e5779)) - (_e5892 + (((_e6150 * _e6224) - (_e6154 * _e6219)) * 2f))) - (_e5998 + (((_e6150 * _e6306) - (_e6154 * _e6301)) * 2f))))) - _e6349);
                        if _e6146 {
                            violation_u002e_sroa_u002e_0_u002e_0_1 = min(_e6350, 0f);
                        } else {
                            violation_u002e_sroa_u002e_0_u002e_0_1 = max(_e6350, 0f);
                        }
                        let _e6358 = violation_u002e_sroa_u002e_0_u002e_0_1;
                        let _e6362 = ((_e6046 - _e6349) - (_e6358 * 0.99f));
                        if !((abs(_e6362) >= 0.0000001f)) {
                        } else {
                            let _e6367 = (0u + _e5784);
                            let _e6370 = pen[_e6367];
                            let _e6371 = bitcast<f32>(_e6370);
                            let _e6373 = (_e6105 + (_e6362 * _e6371));
                            if _e6146 {
                                dual_u002e_sroa_u002e_0_u002e_0_1 = min(_e6373, 0f);
                            } else {
                                dual_u002e_sroa_u002e_0_u002e_0_1 = max(_e6373, 0f);
                            }
                            let _e6381 = dual_u002e_sroa_u002e_0_u002e_0_1;
                            storage_0_7_[(_e5784 + _e1298)] = _e6381;
                            let _e6390 = min((_e6371 + (abs(_e6362) * 10000f)), 10000f);
                            pen[_e6367] = bitcast<u32>(_e6390);
                            _8_u002e_sink = _e2414;
                            u002e_sink2_ = _e6390;
                            let _e6397 = _8_u002e_sink;
                            let _e6399 = u002e_sink2_;
                            storage_0_7_[(_e5784 + _e6397)] = _e6399;
                        }
                    }
                }
                default: {
                }
            }
            let _e6404 = (_e5784 + 1u);
            if (_e6404 == 3u) {
                break;
            } else {
                sroa_u002e_0_u002e_0_ = _e6404;
                continue;
            }
        }
        let _e6409 = (_e14 + 23u);
        let _e6412 = storage_0_7_[_e6409];
        let _e6417 = storage_0_7_[(_e14 + 24u)];
        let _e6422 = storage_0_7_[(_e14 + 25u)];
        lam_a[0u] = bitcast<u32>(_e6412);
        lam_a[(0u + 1u)] = bitcast<u32>(_e6417);
        lam_a[(0u + 2u)] = bitcast<u32>(_e6422);
        let _e6437 = (_e14 + 26u);
        let _e6440 = storage_0_7_[_e6437];
        let _e6445 = storage_0_7_[(_e14 + 27u)];
        let _e6450 = storage_0_7_[(_e14 + 28u)];
        pen_a[0u] = bitcast<u32>(_e6440);
        pen_a[(0u + 1u)] = bitcast<u32>(_e6445);
        pen_a[(0u + 2u)] = bitcast<u32>(_e6450);
        let _e6466 = dual[_e1328];
        let _e6467 = bitcast<f32>(_e6466);
        let _e6472 = dual[(0u + 29u)];
        let _e6473 = bitcast<f32>(_e6472);
        let _e6478 = dual[(0u + 30u)];
        let _e6479 = bitcast<f32>(_e6478);
        let _e6484 = dual[(0u + 31u)];
        let _e6485 = bitcast<f32>(_e6484);
        let _e6488 = dual[_e1413];
        let _e6489 = bitcast<f32>(_e6488);
        let _e6492 = dual[_e1418];
        let _e6493 = bitcast<f32>(_e6492);
        let _e6496 = dual[_e1423];
        let _e6497 = bitcast<f32>(_e6496);
        let _e6500 = dual[_e1428];
        let _e6501 = bitcast<f32>(_e6500);
        let _e6508 = ((_e6479 * _e6493) + (((_e6485 * _e6489) - (_e6467 * _e6501)) - (_e6473 * _e6497)));
        let _e6515 = ((((_e6485 * _e6493) + (_e6467 * _e6497)) - (_e6473 * _e6501)) - (_e6479 * _e6489));
        let _e6522 = (((_e6473 * _e6489) + ((_e6485 * _e6497) - (_e6467 * _e6493))) - (_e6479 * _e6501));
        let _e6529 = ((_e6479 * _e6497) + ((_e6473 * _e6493) + ((_e6467 * _e6489) + (_e6485 * _e6501))));
        let _e6532 = dual[_e1551];
        let _e6533 = bitcast<f32>(_e6532);
        let _e6536 = dual[_e1556];
        let _e6537 = bitcast<f32>(_e6536);
        let _e6540 = dual[_e1561];
        let _e6541 = bitcast<f32>(_e6540);
        let _e6544 = dual[_e1566];
        let _e6545 = bitcast<f32>(_e6544);
        let _e6553 = ((_e6537 * _e6522) + (((_e6508 * _e6545) - (_e6533 * _e6529)) - (_e6541 * _e6515)));
        let _e6560 = (((_e6515 * _e6545) + ((_e6541 * _e6508) - (_e6537 * _e6529))) - (_e6533 * _e6522));
        let _e6567 = ((_e6522 * _e6545) + ((_e6533 * _e6515) + ((_e6508 * -(_e6537)) - (_e6541 * _e6529))));
        let _e6574 = ((_e6541 * _e6522) + ((_e6537 * _e6515) + ((_e6529 * _e6545) + (_e6533 * _e6508))));
        let _e6576 = (_e6574 < 0f);
        let _e6580 = select(_e6567, -(_e6567), _e6576);
        let _e6581 = select(_e6560, -(_e6560), _e6576);
        let _e6582 = select(_e6553, -(_e6553), _e6576);
        let _e6584 = length(vec3<f32>(_e6582, _e6581, _e6580));
        if (_e6584 < 0.000000001f) {
            diff_u002e_sroa_u002e_0_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_7_u002e_0_ = 0f;
        } else {
            let _e6596 = (atan2(_e6584, abs(_e6574)) * 2f);
            diff_u002e_sroa_u002e_0_u002e_0_ = ((_e6582 * _e6596) / _e6584);
            diff_u002e_sroa_u002e_5_u002e_0_ = ((_e6581 * _e6596) / _e6584);
            diff_u002e_sroa_u002e_7_u002e_0_ = ((_e6580 * _e6596) / _e6584);
        }
        let _e6607 = diff_u002e_sroa_u002e_0_u002e_0_;
        let _e6609 = diff_u002e_sroa_u002e_5_u002e_0_;
        let _e6611 = diff_u002e_sroa_u002e_7_u002e_0_;
        sroa_u002e_0_u002e_0_1 = 0u;
        loop {
            let _e6623 = sroa_u002e_0_u002e_0_1;
            e2_[0u] = 0u;
            e2_[(0u + 1u)] = 0u;
            e2_[(0u + 2u)] = 0u;
            e2_[(0u + _e6623)] = bitcast<u32>(1f);
            let _e6643 = dual[(_e1759 + _e6623)];
            switch _e6643 {
                case 1u: {
                    let _e6646 = e2_[0u];
                    let _e6650 = e2_[(0u + 1u)];
                    let _e6654 = e2_[(0u + 2u)];
                    let _e6658 = dot(vec3<f32>(_e6607, _e6609, _e6611), vec3<f32>(bitcast<f32>(_e6646), bitcast<f32>(_e6650), bitcast<f32>(_e6654)));
                    if !((abs(_e6658) >= 0.0000001f)) {
                    } else {
                        let _e6663 = (0u + _e6623);
                        let _e6666 = pen_a[_e6663];
                        let _e6667 = bitcast<f32>(_e6666);
                        let _e6669 = (0u + _e6623);
                        let _e6672 = lam_a[_e6669];
                        let _e6674 = (bitcast<f32>(_e6672) + (_e6658 * _e6667));
                        lam_a[_e6669] = bitcast<u32>(_e6674);
                        let _e6683 = min((_e6667 + (abs(_e6658) * 100f)), 10000000000f);
                        pen_a[_e6663] = bitcast<u32>(_e6683);
                        storage_0_7_[(_e6623 + _e6409)] = _e6674;
                        _188_u002e_sink = _e6437;
                        u002e_sink1_ = _e6683;
                        let _e6693 = _188_u002e_sink;
                        let _e6695 = u002e_sink1_;
                        storage_0_7_[(_e6623 + _e6693)] = _e6695;
                    }
                }
                case 2u: {
                    let _e6701 = dual[_e1328];
                    let _e6702 = bitcast<f32>(_e6701);
                    let _e6705 = dual[_e1333];
                    let _e6706 = bitcast<f32>(_e6705);
                    let _e6709 = dual[_e1338];
                    let _e6710 = bitcast<f32>(_e6709);
                    let _e6713 = dual[_e1343];
                    let _e6714 = bitcast<f32>(_e6713);
                    let _e6717 = e2_[0u];
                    let _e6718 = bitcast<f32>(_e6717);
                    let _e6721 = e2_[(0u + 1u)];
                    let _e6722 = bitcast<f32>(_e6721);
                    let _e6725 = e2_[(0u + 2u)];
                    let _e6726 = bitcast<f32>(_e6725);
                    let _e6760 = (atan2(dot(vec3<f32>(((_e6493 * _e6710) + (((_e6489 * _e6714) - (_e6501 * _e6702)) - (_e6497 * _e6706))), ((((_e6497 * _e6702) + (_e6493 * _e6714)) - (_e6501 * _e6706)) - (_e6489 * _e6710)), (((_e6489 * _e6706) + ((_e6497 * _e6714) - (_e6493 * _e6702))) - (_e6501 * _e6710))), vec3<f32>(_e6718, _e6722, _e6726)), ((_e6497 * _e6710) + ((_e6493 * _e6706) + ((_e6489 * _e6702) + (_e6501 * _e6714))))) * 2f);
                    let _e6774 = (atan2(dot(vec3<f32>(_e6533, _e6537, _e6541), vec3<f32>(_e6718, _e6722, _e6726)), _e6545) * 2f);
                    let _e6783 = ((_e6760 - (floor(((_e6760 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - (_e6774 - (floor(((_e6774 + 3.1415927f) / 6.2831855f)) * 6.2831855f)));
                    let _e6784 = (_e1771 + _e6623);
                    let _e6787 = dual[_e6784];
                    let _e6789 = (_e1786 + _e6623);
                    let _e6792 = dual[_e6789];
                    let _e6799 = dual[((0u + _e6623) + 3u)];
                    let _e6800 = bitcast<f32>(_e6799);
                    let _e6804 = !((_e6783 <= (bitcast<f32>(_e6787) + 0.005f)));
                    let _e6808 = !((_e6783 >= (bitcast<f32>(_e6792) + -0.005f)));
                    if (_e6804 & _e6808) {
                        if (_e6800 < 0f) {
                            state_u002e_sroa_u002e_0_u002e_0_3 = 1u;
                        } else {
                            state_u002e_sroa_u002e_0_u002e_0_3 = select(0u, 2u, (_e6800 > 0f));
                        }
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_3 = select(1u, select(2u, 0u, _e6808), _e6804);
                    }
                    let _e6827 = state_u002e_sroa_u002e_0_u002e_0_3;
                    if (_e6827 == 0u) {
                        _188_u002e_sink = _e1313;
                        u002e_sink1_ = 0f;
                        let _e6834 = _188_u002e_sink;
                        let _e6836 = u002e_sink1_;
                        storage_0_7_[(_e6623 + _e6834)] = _e6836;
                    } else {
                        let _e6841 = (_e6827 == 1u);
                        let _e6844 = dual[_e1930];
                        let _e6845 = bitcast<f32>(_e6844);
                        let _e6848 = dual[_e1932];
                        let _e6849 = bitcast<f32>(_e6848);
                        let _e6852 = dual[_e1934];
                        let _e6853 = bitcast<f32>(_e6852);
                        let _e6856 = dual[_e1936];
                        let _e6857 = bitcast<f32>(_e6856);
                        let _e6860 = dual[_e1938];
                        let _e6861 = bitcast<f32>(_e6860);
                        let _e6864 = dual[_e1940];
                        let _e6865 = bitcast<f32>(_e6864);
                        let _e6868 = dual[_e1942];
                        let _e6869 = bitcast<f32>(_e6868);
                        let _e6872 = dual[_e1944];
                        let _e6873 = bitcast<f32>(_e6872);
                        let _e6907 = (atan2(dot(vec3<f32>(((_e6853 * _e6865) + (((_e6857 * _e6861) - (_e6845 * _e6873)) - (_e6849 * _e6869))), ((((_e6857 * _e6865) + (_e6845 * _e6869)) - (_e6849 * _e6873)) - (_e6853 * _e6861)), (((_e6849 * _e6861) + ((_e6857 * _e6869) - (_e6845 * _e6865))) - (_e6853 * _e6873))), vec3<f32>(_e6718, _e6722, _e6726)), ((_e6853 * _e6869) + ((_e6849 * _e6865) + ((_e6845 * _e6861) + (_e6857 * _e6873))))) * 2f);
                        let _e6921 = (atan2(dot(vec3<f32>(_e6533, _e6537, _e6541), vec3<f32>(_e6718, _e6722, _e6726)), _e6545) * 2f);
                        let _e6934 = dual[select(_e6789, _e6784, _e6841)];
                        let _e6935 = bitcast<f32>(_e6934);
                        let _e6936 = (((_e6907 - (floor(((_e6907 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - (_e6921 - (floor(((_e6921 + 3.1415927f) / 6.2831855f)) * 6.2831855f))) - _e6935);
                        if _e6841 {
                            violation_u002e_sroa_u002e_0_u002e_0_3 = min(_e6936, 0f);
                        } else {
                            violation_u002e_sroa_u002e_0_u002e_0_3 = max(_e6936, 0f);
                        }
                        let _e6944 = violation_u002e_sroa_u002e_0_u002e_0_3;
                        let _e6948 = ((_e6783 - _e6935) - (_e6944 * 0.99f));
                        if !((abs(_e6948) >= 0.0000001f)) {
                        } else {
                            let _e6953 = (0u + _e6623);
                            let _e6956 = pen_a[_e6953];
                            let _e6957 = bitcast<f32>(_e6956);
                            let _e6959 = (_e6800 + (_e6948 * _e6957));
                            if _e6841 {
                                dual4_u002e_sroa_u002e_0_u002e_0_ = min(_e6959, 0f);
                            } else {
                                dual4_u002e_sroa_u002e_0_u002e_0_ = max(_e6959, 0f);
                            }
                            let _e6967 = dual4_u002e_sroa_u002e_0_u002e_0_;
                            storage_0_7_[(_e6623 + _e1313)] = _e6967;
                            let _e6976 = min((_e6957 + (abs(_e6948) * 100f)), 10000f);
                            pen_a[_e6953] = bitcast<u32>(_e6976);
                            _188_u002e_sink = _e6437;
                            u002e_sink1_ = _e6976;
                            let _e6983 = _188_u002e_sink;
                            let _e6985 = u002e_sink1_;
                            storage_0_7_[(_e6623 + _e6983)] = _e6985;
                        }
                    }
                }
                default: {
                }
            }
            let _e6990 = (_e6623 + 1u);
            if (_e6990 == 3u) {
                break;
            } else {
                sroa_u002e_0_u002e_0_1 = _e6990;
                continue;
            }
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_scene_dual(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_2: f32;
    var _57_u002e_sroa_u002e_0_u002e_0_: f32;
    var f_u002e_sroa_u002e_5_u002e_0_: f32;
    var f_u002e_sroa_u002e_9_u002e_0_: f32;
    var k_u002e_sroa_u002e_0_u002e_0_: f32;
    var lam_u002e_sroa_u002e_0_u002e_0_: f32;
    var lam_u002e_sroa_u002e_5_u002e_0_: f32;
    var lam_u002e_sroa_u002e_9_u002e_0_: f32;
    var pen_u002e_sroa_u002e_0_u002e_0_: f32;
    var pen_u002e_sroa_u002e_5_u002e_0_: f32;
    var pen_u002e_sroa_u002e_5_u002e_1_: f32;
    var pen_u002e_sroa_u002e_8_u002e_0_: f32;
    var point_index_u002e_sroa_u002e_0_: u32;
    var ra_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var ra_w_u002e_sroa_u002e_6_u002e_0_: f32;
    var ra_w_u002e_sroa_u002e_9_u002e_0_: f32;
    var rb_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var rb_w_u002e_sroa_u002e_6_u002e_0_: f32;
    var rb_w_u002e_sroa_u002e_9_u002e_0_: f32;
    var roll_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_1: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_1: f32;
    var spin_u002e_sroa_u002e_7_u002e_0_: f32;
    var spin_u002e_sroa_u002e_7_u002e_0_1: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e5 = uniform_struct_0_4_.f0_;
    if (global_invocation_id.x < _e5) {
        let _e9 = uniform_struct_0_4_.f2_;
        let _e11 = (global_invocation_id.x << 4u);
        let _e16 = storage_0_7_[(_e11 | 10u)];
        if !((_e16 <= 0.5f)) {
            let _e22 = storage_0_7_[_e11];
            let _e23 = u32(_e22);
            let _e28 = storage_0_7_[(_e11 | 1u)];
            let _e29 = u32(_e28);
            let _e34 = storage_0_7_[(_e11 | 2u)];
            let _e39 = storage_0_7_[(_e11 | 3u)];
            let _e44 = storage_0_7_[(_e11 | 4u)];
            let _e49 = storage_0_7_[(_e11 | 11u)];
            let _e54 = storage_0_7_[(_e11 | 12u)];
            let _e59 = storage_0_7_[(_e11 | 13u)];
            let _e61 = (_e23 * 40u);
            let _e63 = (_e23 << 3u);
            let _e66 = storage_0_6_[_e63];
            let _e71 = storage_0_6_[(_e63 | 1u)];
            let _e76 = storage_0_6_[(_e63 | 2u)];
            let _e81 = storage_0_0_[(_e61 + 24u)];
            let _e86 = storage_0_0_[(_e61 + 25u)];
            let _e91 = storage_0_0_[(_e61 + 26u)];
            let _e96 = storage_0_6_[(_e63 | 4u)];
            let _e101 = storage_0_6_[(_e63 | 5u)];
            let _e106 = storage_0_6_[(_e63 | 6u)];
            let _e111 = storage_0_6_[(_e63 | 7u)];
            let _e116 = storage_0_0_[(_e61 + 28u)];
            let _e121 = storage_0_0_[(_e61 + 29u)];
            let _e126 = storage_0_0_[(_e61 + 30u)];
            let _e131 = storage_0_0_[(_e61 + 31u)];
            let _e139 = ((_e106 * _e121) + (((_e96 * _e131) - (_e111 * _e116)) - (_e101 * _e126)));
            let _e146 = ((((_e96 * _e126) - (_e111 * _e121)) + (_e101 * _e131)) - (_e106 * _e116));
            let _e153 = ((_e106 * _e131) + ((_e101 * _e116) + ((_e96 * -(_e121)) - (_e111 * _e126))));
            let _e160 = ((_e106 * _e126) + ((_e101 * _e121) + ((_e96 * _e116) + (_e111 * _e131))));
            let _e162 = (_e160 < 0f);
            let _e166 = select(_e153, -(_e153), _e162);
            let _e167 = select(_e146, -(_e146), _e162);
            let _e168 = select(_e139, -(_e139), _e162);
            let _e170 = length(vec3<f32>(_e168, _e167, _e166));
            if (_e170 < 0.000000001f) {
                spin_u002e_sroa_u002e_0_u002e_0_ = 0f;
                spin_u002e_sroa_u002e_5_u002e_0_ = 0f;
                spin_u002e_sroa_u002e_7_u002e_0_ = 0f;
            } else {
                let _e182 = (atan2(_e170, abs(_e160)) * 2f);
                spin_u002e_sroa_u002e_0_u002e_0_ = ((_e168 * _e182) / _e170);
                spin_u002e_sroa_u002e_5_u002e_0_ = ((_e167 * _e182) / _e170);
                spin_u002e_sroa_u002e_7_u002e_0_ = ((_e166 * _e182) / _e170);
            }
            let _e193 = spin_u002e_sroa_u002e_0_u002e_0_;
            let _e195 = spin_u002e_sroa_u002e_5_u002e_0_;
            let _e197 = spin_u002e_sroa_u002e_7_u002e_0_;
            let _e202 = storage_0_0_[(_e61 + 14u)];
            let _e204 = (_e202 > 0.5f);
            let _e209 = storage_0_0_[(_e61 + 15u)];
            let _e211 = (_e29 * 40u);
            let _e213 = (_e29 << 3u);
            let _e216 = storage_0_6_[_e213];
            let _e221 = storage_0_6_[(_e213 | 1u)];
            let _e226 = storage_0_6_[(_e213 | 2u)];
            let _e231 = storage_0_0_[(_e211 + 24u)];
            let _e236 = storage_0_0_[(_e211 + 25u)];
            let _e241 = storage_0_0_[(_e211 + 26u)];
            let _e246 = storage_0_6_[(_e213 | 4u)];
            let _e251 = storage_0_6_[(_e213 | 5u)];
            let _e256 = storage_0_6_[(_e213 | 6u)];
            let _e261 = storage_0_6_[(_e213 | 7u)];
            let _e266 = storage_0_0_[(_e211 + 28u)];
            let _e271 = storage_0_0_[(_e211 + 29u)];
            let _e276 = storage_0_0_[(_e211 + 30u)];
            let _e281 = storage_0_0_[(_e211 + 31u)];
            let _e289 = ((_e256 * _e271) + (((_e246 * _e281) - (_e261 * _e266)) - (_e251 * _e276)));
            let _e296 = ((((_e246 * _e276) - (_e261 * _e271)) + (_e251 * _e281)) - (_e256 * _e266));
            let _e303 = ((_e256 * _e281) + ((_e251 * _e266) + ((_e246 * -(_e271)) - (_e261 * _e276))));
            let _e310 = ((_e256 * _e276) + ((_e251 * _e271) + ((_e246 * _e266) + (_e261 * _e281))));
            let _e312 = (_e310 < 0f);
            let _e316 = select(_e303, -(_e303), _e312);
            let _e317 = select(_e296, -(_e296), _e312);
            let _e318 = select(_e289, -(_e289), _e312);
            let _e320 = length(vec3<f32>(_e318, _e317, _e316));
            if (_e320 < 0.000000001f) {
                spin_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                spin_u002e_sroa_u002e_5_u002e_0_1 = 0f;
                spin_u002e_sroa_u002e_7_u002e_0_1 = 0f;
            } else {
                let _e332 = (atan2(_e320, abs(_e310)) * 2f);
                spin_u002e_sroa_u002e_0_u002e_0_1 = ((_e318 * _e332) / _e320);
                spin_u002e_sroa_u002e_5_u002e_0_1 = ((_e317 * _e332) / _e320);
                spin_u002e_sroa_u002e_7_u002e_0_1 = ((_e316 * _e332) / _e320);
            }
            let _e343 = spin_u002e_sroa_u002e_0_u002e_0_1;
            let _e345 = spin_u002e_sroa_u002e_5_u002e_0_1;
            let _e347 = spin_u002e_sroa_u002e_7_u002e_0_1;
            let _e352 = storage_0_0_[(_e211 + 14u)];
            let _e354 = (_e352 > 0.5f);
            let _e359 = storage_0_0_[(_e211 + 15u)];
            let _e364 = storage_0_7_[(_e11 | 5u)];
            let _e369 = storage_0_7_[(_e11 | 6u)];
            let _e374 = storage_0_7_[(_e11 | 14u)];
            let _e379 = storage_0_7_[(_e11 | 15u)];
            let _e384 = storage_0_7_[(_e11 | 7u)];
            let _e387 = ((_e44 * _e54) - (_e39 * _e59));
            let _e390 = ((_e34 * _e59) - (_e44 * _e49));
            let _e393 = ((_e39 * _e49) - (_e34 * _e54));
            let _e398 = storage_0_7_[(_e11 | 8u)];
            let _e404 = storage_0_7_[(_e11 | 9u)];
            let _e405 = u32(_e404);
            if (_e405 == 0u) {
            } else {
                let _e408 = -(_e209);
                let _e416 = (_e384 > 0f);
                let _e420 = (_e66 - _e81);
                let _e421 = (_e71 - _e86);
                let _e422 = (_e76 - _e91);
                let _e423 = (_e216 - _e231);
                let _e424 = (_e221 - _e236);
                let _e425 = (_e226 - _e241);
                let _e429 = !((_e384 <= 0f));
                let _e437 = (_e193 - _e343);
                let _e438 = (_e195 - _e345);
                let _e439 = (_e197 - _e347);
                point_index_u002e_sroa_u002e_0_ = 0u;
                loop {
                    let _e453 = point_index_u002e_sroa_u002e_0_;
                    let _e457 = (((_e453 + u32(_e398)) << 4u) + _e9);
                    let _e460 = storage_0_7_[_e457];
                    let _e465 = storage_0_7_[(_e457 + 1u)];
                    let _e470 = storage_0_7_[(_e457 + 2u)];
                    let _e475 = storage_0_7_[(_e457 + 3u)];
                    let _e480 = storage_0_7_[(_e457 + 4u)];
                    let _e485 = storage_0_7_[(_e457 + 5u)];
                    let _e487 = (_e457 + 6u);
                    let _e490 = storage_0_7_[_e487];
                    let _e492 = (_e457 + 7u);
                    let _e495 = storage_0_7_[_e492];
                    let _e497 = (_e457 + 8u);
                    let _e500 = storage_0_7_[_e497];
                    let _e502 = (_e457 + 9u);
                    let _e505 = storage_0_7_[_e502];
                    let _e507 = (_e457 + 10u);
                    let _e510 = storage_0_7_[_e507];
                    let _e512 = (_e457 + 11u);
                    let _e515 = storage_0_7_[_e512];
                    if _e204 {
                        ra_w_u002e_sroa_u002e_0_u002e_0_ = (_e34 * _e408);
                        ra_w_u002e_sroa_u002e_6_u002e_0_ = (_e39 * _e408);
                        ra_w_u002e_sroa_u002e_9_u002e_0_ = (_e44 * _e408);
                    } else {
                        let _e523 = ((_e111 * _e460) + ((_e101 * _e470) - (_e106 * _e465)));
                        let _e528 = ((_e111 * _e465) + ((_e106 * _e460) - (_e96 * _e470)));
                        let _e533 = (((_e96 * _e465) - (_e101 * _e460)) + (_e111 * _e470));
                        ra_w_u002e_sroa_u002e_0_u002e_0_ = (_e460 + (((_e101 * _e533) - (_e106 * _e528)) * 2f));
                        ra_w_u002e_sroa_u002e_6_u002e_0_ = (_e465 + (((_e106 * _e523) - (_e96 * _e533)) * 2f));
                        ra_w_u002e_sroa_u002e_9_u002e_0_ = (_e470 + (((_e96 * _e528) - (_e101 * _e523)) * 2f));
                    }
                    let _e556 = ra_w_u002e_sroa_u002e_0_u002e_0_;
                    let _e558 = ra_w_u002e_sroa_u002e_6_u002e_0_;
                    let _e560 = ra_w_u002e_sroa_u002e_9_u002e_0_;
                    if _e354 {
                        rb_w_u002e_sroa_u002e_0_u002e_0_ = (_e34 * _e359);
                        rb_w_u002e_sroa_u002e_6_u002e_0_ = (_e39 * _e359);
                        rb_w_u002e_sroa_u002e_9_u002e_0_ = (_e44 * _e359);
                    } else {
                        let _e568 = ((_e261 * _e475) + ((_e251 * _e485) - (_e256 * _e480)));
                        let _e573 = ((_e261 * _e480) + ((_e256 * _e475) - (_e246 * _e485)));
                        let _e578 = (((_e246 * _e480) - (_e251 * _e475)) + (_e261 * _e485));
                        rb_w_u002e_sroa_u002e_0_u002e_0_ = (_e475 + (((_e251 * _e578) - (_e256 * _e573)) * 2f));
                        rb_w_u002e_sroa_u002e_6_u002e_0_ = (_e480 + (((_e256 * _e568) - (_e246 * _e578)) * 2f));
                        rb_w_u002e_sroa_u002e_9_u002e_0_ = (_e485 + (((_e246 * _e573) - (_e251 * _e568)) * 2f));
                    }
                    let _e601 = rb_w_u002e_sroa_u002e_0_u002e_0_;
                    let _e603 = rb_w_u002e_sroa_u002e_6_u002e_0_;
                    let _e605 = rb_w_u002e_sroa_u002e_9_u002e_0_;
                    if ((_e204 | _e354) | _e416) {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = select((_e384 + 0.01f), 0f, _e416);
                    } else {
                        let _e611 = ((_e131 * _e460) + ((_e121 * _e470) - (_e126 * _e465)));
                        let _e616 = ((_e131 * _e465) + ((_e126 * _e460) - (_e116 * _e470)));
                        let _e621 = (((_e116 * _e465) - (_e121 * _e460)) + (_e131 * _e470));
                        let _e644 = ((_e281 * _e475) + ((_e271 * _e485) - (_e276 * _e480)));
                        let _e649 = ((_e281 * _e480) + ((_e276 * _e475) - (_e266 * _e485)));
                        let _e654 = (((_e266 * _e480) - (_e271 * _e475)) + (_e281 * _e485));
                        _0_u002e_sroa_u002e_0_u002e_0_1 = (dot(vec3<f32>(_e34, _e39, _e44), vec3<f32>((((_e81 + (_e460 + (((_e121 * _e621) - (_e126 * _e616)) * 2f))) - _e231) - (_e475 + (((_e271 * _e654) - (_e276 * _e649)) * 2f))), (((_e86 + (_e465 + (((_e126 * _e611) - (_e116 * _e621)) * 2f))) - _e236) - (_e480 + (((_e276 * _e644) - (_e266 * _e654)) * 2f))), (((_e91 + (_e470 + (((_e116 * _e616) - (_e121 * _e611)) * 2f))) - _e241) - (_e485 + (((_e266 * _e649) - (_e271 * _e644)) * 2f))))) + 0.01f);
                    }
                    let _e689 = _0_u002e_sroa_u002e_0_u002e_0_1;
                    let _e710 = dot(vec3<f32>(((_e44 * _e558) - (_e39 * _e560)), ((_e34 * _e560) - (_e44 * _e556)), ((_e39 * _e556) - (_e34 * _e558))), vec3<f32>(_e193, _e195, _e197));
                    let _e713 = dot(vec3<f32>(((_e44 * _e603) - (_e39 * _e605)), ((_e34 * _e605) - (_e44 * _e601)), ((_e39 * _e601) - (_e34 * _e603))), vec3<f32>(_e343, _e345, _e347));
                    let _e734 = ((_e689 * 0.00999999f) + dot(vec3<f32>(_e34, _e39, _e44), vec3<f32>(((_e420 + (_e34 * _e710)) - (_e423 + (_e34 * _e713))), ((_e421 + (_e39 * _e710)) - (_e424 + (_e39 * _e713))), ((_e422 + (_e44 * _e710)) - (_e425 + (_e44 * _e713))))));
                    let _e748 = (dot(vec3<f32>(((_e66 + _e556) - (_e216 + _e601)), ((_e71 + _e558) - (_e221 + _e603)), ((_e76 + _e560) - (_e226 + _e605))), vec3<f32>(_e34, _e39, _e44)) * 0.5f);
                    let _e749 = (_e34 * _e748);
                    let _e750 = (_e556 - _e749);
                    let _e751 = (_e39 * _e748);
                    let _e752 = (_e558 - _e751);
                    let _e753 = (_e44 * _e748);
                    let _e754 = (_e560 - _e753);
                    let _e755 = (_e601 + _e749);
                    let _e756 = (_e603 + _e751);
                    let _e757 = (_e605 + _e753);
                    let _e778 = dot(vec3<f32>(((_e59 * _e752) - (_e54 * _e754)), ((_e49 * _e754) - (_e59 * _e750)), ((_e54 * _e750) - (_e49 * _e752))), vec3<f32>(_e193, _e195, _e197));
                    let _e781 = dot(vec3<f32>(((_e59 * _e756) - (_e54 * _e757)), ((_e49 * _e757) - (_e59 * _e755)), ((_e54 * _e755) - (_e49 * _e756))), vec3<f32>(_e343, _e345, _e347));
                    let _e801 = (dot(vec3<f32>(_e49, _e54, _e59), vec3<f32>(((_e420 + (_e49 * _e778)) - (_e423 + (_e49 * _e781))), ((_e421 + (_e54 * _e778)) - (_e424 + (_e54 * _e781))), ((_e422 + (_e59 * _e778)) - (_e425 + (_e59 * _e781))))) + 0f);
                    let _e822 = dot(vec3<f32>(((_e393 * _e752) - (_e390 * _e754)), ((_e387 * _e754) - (_e393 * _e750)), ((_e390 * _e750) - (_e387 * _e752))), vec3<f32>(_e193, _e195, _e197));
                    let _e825 = dot(vec3<f32>(((_e393 * _e756) - (_e390 * _e757)), ((_e387 * _e757) - (_e393 * _e755)), ((_e390 * _e755) - (_e387 * _e756))), vec3<f32>(_e343, _e345, _e347));
                    let _e845 = (dot(vec3<f32>(_e387, _e390, _e393), vec3<f32>(((_e420 + (_e387 * _e822)) - (_e423 + (_e387 * _e825))), ((_e421 + (_e390 * _e822)) - (_e424 + (_e390 * _e825))), ((_e422 + (_e393 * _e822)) - (_e425 + (_e393 * _e825))))) + 0f);
                    let _e847 = (_e490 + (_e505 * _e734));
                    let _e851 = select(_e847, 0f, (_e847 > 0f));
                    let _e853 = (_e495 + (_e510 * _e801));
                    let _e855 = (_e500 + (_e515 * _e845));
                    let _e857 = (_e364 * abs(_e851));
                    let _e859 = (_e369 * abs(_e851));
                    if ((_e857 <= 0f) | (_e859 <= 0f)) {
                        if (_e857 > 0f) {
                            t1_u002e_sroa_u002e_0_u002e_0_ = min(max(_e853, -(_e857)), _e857);
                        } else {
                            t1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        }
                        let _e874 = t1_u002e_sroa_u002e_0_u002e_0_;
                        if (_e859 > 0f) {
                            f_u002e_sroa_u002e_5_u002e_0_ = _e874;
                            f_u002e_sroa_u002e_9_u002e_0_ = min(max(_e855, -(_e859)), _e859);
                        } else {
                            f_u002e_sroa_u002e_5_u002e_0_ = _e874;
                            f_u002e_sroa_u002e_9_u002e_0_ = 0f;
                        }
                    } else {
                        let _e885 = (_e853 / _e857);
                        let _e886 = (_e855 / _e859);
                        let _e889 = ((_e885 * _e885) + (_e886 * _e886));
                        if (_e889 > 1f) {
                            k_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e889));
                        } else {
                            k_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        }
                        let _e899 = k_u002e_sroa_u002e_0_u002e_0_;
                        f_u002e_sroa_u002e_5_u002e_0_ = (_e853 * _e899);
                        f_u002e_sroa_u002e_9_u002e_0_ = (_e855 * _e899);
                    }
                    let _e905 = f_u002e_sroa_u002e_5_u002e_0_;
                    let _e907 = f_u002e_sroa_u002e_9_u002e_0_;
                    if !((sqrt(dot(vec2<f32>(_e853, _e855), vec2<f32>(_e853, _e855))) <= (max(_e364, _e369) * abs(_e851)))) {
                        _57_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    } else {
                        if (sqrt(dot(vec2<f32>(_e801, _e845), vec2<f32>(_e801, _e845))) < 0.00001f) {
                            _57_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        } else {
                            _57_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        }
                    }
                    let _e929 = _57_u002e_sroa_u002e_0_u002e_0_;
                    storage_0_7_[(_e457 + 12u)] = _e929;
                    if _e429 {
                        pen_u002e_sroa_u002e_0_u002e_0_ = _e505;
                        lam_u002e_sroa_u002e_0_u002e_0_ = _e490;
                    } else {
                        if !((abs(_e734) >= 0.0000001f)) {
                            pen_u002e_sroa_u002e_0_u002e_0_ = _e505;
                            lam_u002e_sroa_u002e_0_u002e_0_ = _e490;
                        } else {
                            if (_e851 < 0f) {
                                pen_u002e_sroa_u002e_0_u002e_0_ = min((_e505 + (abs(_e734) * 10000f)), 10000000000f);
                                lam_u002e_sroa_u002e_0_u002e_0_ = _e851;
                            } else {
                                pen_u002e_sroa_u002e_0_u002e_0_ = _e505;
                                lam_u002e_sroa_u002e_0_u002e_0_ = _e851;
                            }
                        }
                    }
                    let _e955 = pen_u002e_sroa_u002e_0_u002e_0_;
                    let _e957 = lam_u002e_sroa_u002e_0_u002e_0_;
                    let _e959 = (_e364 * abs(_e851));
                    let _e961 = (_e369 * abs(_e851));
                    if ((_e959 > 0f) & (_e961 > 0f)) {
                        let _e967 = (_e853 / _e959);
                        let _e968 = (_e855 / _e961);
                        if _e429 {
                            pen_u002e_sroa_u002e_8_u002e_0_ = _e515;
                            pen_u002e_sroa_u002e_5_u002e_0_ = _e510;
                            lam_u002e_sroa_u002e_9_u002e_0_ = _e500;
                            lam_u002e_sroa_u002e_5_u002e_0_ = _e495;
                        } else {
                            if !((dot(vec2<f32>(_e967, _e968), vec2<f32>(_e967, _e968)) <= 1f)) {
                                pen_u002e_sroa_u002e_8_u002e_0_ = _e515;
                                pen_u002e_sroa_u002e_5_u002e_0_ = _e510;
                                lam_u002e_sroa_u002e_9_u002e_0_ = _e907;
                                lam_u002e_sroa_u002e_5_u002e_0_ = _e905;
                            } else {
                                if !((abs(_e801) >= 0.0000001f)) {
                                    pen_u002e_sroa_u002e_5_u002e_1_ = _e510;
                                } else {
                                    pen_u002e_sroa_u002e_5_u002e_1_ = min((_e510 + (abs(_e801) * 10000f)), 10000000000f);
                                }
                                let _e996 = pen_u002e_sroa_u002e_5_u002e_1_;
                                if !((abs(_e845) >= 0.0000001f)) {
                                    pen_u002e_sroa_u002e_8_u002e_0_ = _e515;
                                    pen_u002e_sroa_u002e_5_u002e_0_ = _e996;
                                    lam_u002e_sroa_u002e_9_u002e_0_ = _e907;
                                    lam_u002e_sroa_u002e_5_u002e_0_ = _e905;
                                } else {
                                    pen_u002e_sroa_u002e_8_u002e_0_ = min((_e515 + (abs(_e845) * 10000f)), 10000000000f);
                                    pen_u002e_sroa_u002e_5_u002e_0_ = _e996;
                                    lam_u002e_sroa_u002e_9_u002e_0_ = _e907;
                                    lam_u002e_sroa_u002e_5_u002e_0_ = _e905;
                                }
                            }
                        }
                    } else {
                        if _e429 {
                            pen_u002e_sroa_u002e_8_u002e_0_ = _e515;
                            pen_u002e_sroa_u002e_5_u002e_0_ = _e510;
                            lam_u002e_sroa_u002e_9_u002e_0_ = _e500;
                            lam_u002e_sroa_u002e_5_u002e_0_ = _e495;
                        } else {
                            pen_u002e_sroa_u002e_8_u002e_0_ = _e515;
                            pen_u002e_sroa_u002e_5_u002e_0_ = _e510;
                            lam_u002e_sroa_u002e_9_u002e_0_ = _e907;
                            lam_u002e_sroa_u002e_5_u002e_0_ = _e905;
                        }
                    }
                    let _e1024 = pen_u002e_sroa_u002e_8_u002e_0_;
                    let _e1026 = pen_u002e_sroa_u002e_5_u002e_0_;
                    let _e1028 = lam_u002e_sroa_u002e_9_u002e_0_;
                    let _e1030 = lam_u002e_sroa_u002e_5_u002e_0_;
                    storage_0_7_[_e487] = _e957;
                    storage_0_7_[_e502] = _e955;
                    storage_0_7_[_e492] = _e1030;
                    storage_0_7_[_e507] = _e1026;
                    storage_0_7_[_e497] = _e1028;
                    storage_0_7_[_e512] = _e1024;
                    if (_e429 | (!((_e374 > 0f)) & !((_e379 > 0f)))) {
                    } else {
                        let _e1044 = (_e457 + 13u);
                        let _e1047 = storage_0_7_[_e1044];
                        let _e1049 = (_e457 + 14u);
                        let _e1052 = storage_0_7_[_e1049];
                        let _e1054 = (_e457 + 15u);
                        let _e1057 = storage_0_7_[_e1054];
                        let _e1058 = abs(_e957);
                        if !((_e374 <= 0f)) {
                            let _e1062 = (_e374 * _e1058);
                            let _e1066 = -(_e1062);
                            roll_u002e_sroa_u002e_0_u002e_0_ = min(max((_e1047 + (dot(vec3<f32>(_e437, _e438, _e439), vec3<f32>(_e49, _e54, _e59)) * 100f)), _e1066), _e1062);
                            _0_u002e_sroa_u002e_0_u002e_0_ = min(max((_e1052 + (dot(vec3<f32>(_e437, _e438, _e439), vec3<f32>(_e387, _e390, _e393)) * 100f)), _e1066), _e1062);
                        } else {
                            roll_u002e_sroa_u002e_0_u002e_0_ = _e1047;
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e1052;
                        }
                        let _e1082 = roll_u002e_sroa_u002e_0_u002e_0_;
                        let _e1084 = _0_u002e_sroa_u002e_0_u002e_0_;
                        if !((_e379 <= 0f)) {
                            let _e1088 = (_e379 * _e1058);
                            _0_u002e_sroa_u002e_0_u002e_0_2 = min(max((_e1057 + (dot(vec3<f32>(_e437, _e438, _e439), vec3<f32>(_e34, _e39, _e44)) * 100f)), -(_e1088)), _e1088);
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_2 = _e1057;
                        }
                        let _e1098 = _0_u002e_sroa_u002e_0_u002e_0_2;
                        storage_0_7_[_e1044] = _e1082;
                        storage_0_7_[_e1049] = _e1084;
                        storage_0_7_[_e1054] = _e1098;
                    }
                    let _e1106 = (_e453 + 1u);
                    if (_e1106 == _e405) {
                        break;
                    } else {
                        point_index_u002e_sroa_u002e_0_ = _e1106;
                        continue;
                    }
                }
            }
        }
    }
    let _e1111 = uniform_struct_0_4_.f1_;
    if (global_invocation_id.x < _e1111) {
    } else {
        return;
    }
    let _e1115 = uniform_struct_0_4_.f3_;
    _RINvCs_14ornis_gpu_avbd15joint_dual_laneNtNtCs_16ornis_gpu_shader6access9ReadWriteEB2_(global_invocation_id.x, _e1115);
    return;
}
