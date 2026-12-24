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
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_0_u002e_0_: u32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_10_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_0_: u32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_10_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_5_u002e_0_: u32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_6_u002e_0_: u32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_7_u002e_sroa_u002e_0_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_7_u002e_sroa_u002e_5_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_7_u002e_sroa_u002e_6_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_9_u002e_sroa_u002e_0_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_9_u002e_sroa_u002e_5_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_9_u002e_sroa_u002e_6_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_5_u002e_0_: u32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_6_u002e_0_: u32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_0_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_5_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_6_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_0_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_5_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_6_u002e_0_: f32;
    var gear_u002e_sroa_u002e_4_u002e_0_: f32;
    var lam: array<u32, 3>;
    var lam_1: array<u32, 3>;
    var lam_a: array<u32, 3>;
    var lam_u002e_sroa_u002e_0_u002e_0_2: f32;
    var lam_u002e_sroa_u002e_0_u002e_0_3: f32;
    var lam_u002e_sroa_u002e_10_u002e_0_: f32;
    var lam_u002e_sroa_u002e_6_u002e_0_: f32;
    var lam_u002e_sroa_u002e_6_u002e_0_1: f32;
    var lane2_u002e_sroa_u002e_0_u002e_0_: u32;
    var lane_u002e_sroa_u002e_0_u002e_0_: u32;
    var pen: array<u32, 3>;
    var pen_1: array<u32, 3>;
    var pen_a: array<u32, 3>;
    var pen_u002e_sroa_u002e_0_u002e_0_2: f32;
    var pen_u002e_sroa_u002e_0_u002e_0_3: f32;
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
    var t1_u002e_sroa_u002e_0_u002e_0_2: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_3: f32;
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
    let _e22 = storage_0_7_[(_e14 + 1u)];
    let _e27 = storage_0_7_[(_e14 + 2u)];
    let _e28 = u32(_e27);
    if (_e28 == 10u) {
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
            raw_u002e_sroa_u002e_0_u002e_1_1 = (_e370 + (_e371 - (floor(((_e371 + 3.1415927f) / 6.2831855f)) * 6.2831855f)));
        } else {
            raw_u002e_sroa_u002e_0_u002e_1_1 = _e360;
        }
        let _e384 = raw_u002e_sroa_u002e_0_u002e_1_1;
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
            raw_u002e_sroa_u002e_0_u002e_1_ = (_e724 + (_e725 - (floor(((_e725 + 3.1415927f) / 6.2831855f)) * 6.2831855f)));
        } else {
            raw_u002e_sroa_u002e_0_u002e_1_ = _e714;
        }
        let _e738 = raw_u002e_sroa_u002e_0_u002e_1_;
        let _e743 = storage_0_7_[(_e14 + 82u)];
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_7_u002e_sroa_u002e_0_u002e_0_ = _e585;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_7_u002e_sroa_u002e_5_u002e_0_ = _e587;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_7_u002e_sroa_u002e_6_u002e_0_ = _e589;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_ = _e610;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_ = _e616;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_ = _e622;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_9_u002e_sroa_u002e_0_u002e_0_ = _e643;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_9_u002e_sroa_u002e_5_u002e_0_ = _e649;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_9_u002e_sroa_u002e_6_u002e_0_ = _e655;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_0_u002e_0_ = _e231;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_5_u002e_0_ = _e233;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_6_u002e_0_ = _e235;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_ = _e256;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_ = _e262;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_ = _e268;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_0_u002e_0_ = _e289;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_5_u002e_0_ = _e295;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_6_u002e_0_ = _e301;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_10_u002e_0_ = _e738;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_6_u002e_0_ = select(0u, 1u, _e411);
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_5_u002e_0_ = _e403;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_0_ = _e397;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_10_u002e_0_ = _e384;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_6_u002e_0_ = select(0u, 1u, _e57);
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_5_u002e_0_ = _e49;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_0_u002e_0_ = _e43;
        gear_u002e_sroa_u002e_4_u002e_0_ = _e743;
    } else {
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_7_u002e_sroa_u002e_0_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_7_u002e_sroa_u002e_5_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_7_u002e_sroa_u002e_6_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_9_u002e_sroa_u002e_0_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_9_u002e_sroa_u002e_5_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_9_u002e_sroa_u002e_6_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_0_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_5_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_6_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_0_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_5_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_6_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_10_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_6_u002e_0_ = 0u;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_5_u002e_0_ = 0u;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_0_ = 0u;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_10_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_6_u002e_0_ = 0u;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_5_u002e_0_ = 0u;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_0_u002e_0_ = 0u;
        gear_u002e_sroa_u002e_4_u002e_0_ = 0f;
    }
    let _e826 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_7_u002e_sroa_u002e_0_u002e_0_;
    let _e828 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_7_u002e_sroa_u002e_5_u002e_0_;
    let _e830 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_7_u002e_sroa_u002e_6_u002e_0_;
    let _e832 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_;
    let _e834 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_;
    let _e836 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_;
    let _e838 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_9_u002e_sroa_u002e_0_u002e_0_;
    let _e840 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_9_u002e_sroa_u002e_5_u002e_0_;
    let _e842 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_9_u002e_sroa_u002e_6_u002e_0_;
    let _e844 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_0_u002e_0_;
    let _e846 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_5_u002e_0_;
    let _e848 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_6_u002e_0_;
    let _e850 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_;
    let _e852 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_;
    let _e854 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_;
    let _e856 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_0_u002e_0_;
    let _e858 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_5_u002e_0_;
    let _e860 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_6_u002e_0_;
    let _e862 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_10_u002e_0_;
    let _e864 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_6_u002e_0_;
    let _e866 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_5_u002e_0_;
    let _e868 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_0_;
    let _e870 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_10_u002e_0_;
    let _e872 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_6_u002e_0_;
    let _e874 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_5_u002e_0_;
    let _e876 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_0_u002e_0_;
    let _e878 = gear_u002e_sroa_u002e_4_u002e_0_;
    let _e879 = u32(_e22);
    let _e880 = u32(_e17);
    let _e882 = (_e880 * 40u);
    let _e884 = (_e880 << 3u);
    let _e887 = storage_0_6_[_e884];
    let _e892 = storage_0_6_[(_e884 | 1u)];
    let _e897 = storage_0_6_[(_e884 | 2u)];
    let _e902 = storage_0_0_[(_e882 + 24u)];
    let _e907 = storage_0_0_[(_e882 + 25u)];
    let _e912 = storage_0_0_[(_e882 + 26u)];
    let _e917 = storage_0_6_[(_e884 | 4u)];
    let _e922 = storage_0_6_[(_e884 | 5u)];
    let _e927 = storage_0_6_[(_e884 | 6u)];
    let _e932 = storage_0_6_[(_e884 | 7u)];
    let _e937 = storage_0_0_[(_e882 + 28u)];
    let _e942 = storage_0_0_[(_e882 + 29u)];
    let _e947 = storage_0_0_[(_e882 + 30u)];
    let _e952 = storage_0_0_[(_e882 + 31u)];
    let _e960 = ((_e927 * _e942) + (((_e917 * _e952) - (_e932 * _e937)) - (_e922 * _e947)));
    let _e967 = ((((_e917 * _e947) - (_e932 * _e942)) + (_e922 * _e952)) - (_e927 * _e937));
    let _e974 = ((_e927 * _e952) + ((_e922 * _e937) + ((_e917 * -(_e942)) - (_e932 * _e947))));
    let _e981 = ((_e927 * _e947) + ((_e922 * _e942) + ((_e917 * _e937) + (_e932 * _e952))));
    let _e983 = (_e981 < 0f);
    let _e987 = select(_e974, -(_e974), _e983);
    let _e988 = select(_e967, -(_e967), _e983);
    let _e989 = select(_e960, -(_e960), _e983);
    let _e991 = length(vec3<f32>(_e989, _e988, _e987));
    if (_e991 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_3 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_3 = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_1 = 0f;
    } else {
        let _e1003 = (atan2(_e991, abs(_e981)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_3 = ((_e989 * _e1003) / _e991);
        spin_u002e_sroa_u002e_5_u002e_0_3 = ((_e988 * _e1003) / _e991);
        spin_u002e_sroa_u002e_6_u002e_0_1 = ((_e987 * _e1003) / _e991);
    }
    let _e1014 = spin_u002e_sroa_u002e_0_u002e_0_3;
    let _e1016 = spin_u002e_sroa_u002e_5_u002e_0_3;
    let _e1018 = spin_u002e_sroa_u002e_6_u002e_0_1;
    let _e1020 = (_e879 * 40u);
    let _e1022 = (_e879 << 3u);
    let _e1025 = storage_0_6_[_e1022];
    let _e1030 = storage_0_6_[(_e1022 | 1u)];
    let _e1035 = storage_0_6_[(_e1022 | 2u)];
    let _e1040 = storage_0_0_[(_e1020 + 24u)];
    let _e1045 = storage_0_0_[(_e1020 + 25u)];
    let _e1050 = storage_0_0_[(_e1020 + 26u)];
    let _e1055 = storage_0_6_[(_e1022 | 4u)];
    let _e1060 = storage_0_6_[(_e1022 | 5u)];
    let _e1065 = storage_0_6_[(_e1022 | 6u)];
    let _e1070 = storage_0_6_[(_e1022 | 7u)];
    let _e1075 = storage_0_0_[(_e1020 + 28u)];
    let _e1080 = storage_0_0_[(_e1020 + 29u)];
    let _e1085 = storage_0_0_[(_e1020 + 30u)];
    let _e1090 = storage_0_0_[(_e1020 + 31u)];
    let _e1098 = ((_e1065 * _e1080) + (((_e1055 * _e1090) - (_e1070 * _e1075)) - (_e1060 * _e1085)));
    let _e1105 = ((((_e1055 * _e1085) - (_e1070 * _e1080)) + (_e1060 * _e1090)) - (_e1065 * _e1075));
    let _e1112 = ((_e1065 * _e1090) + ((_e1060 * _e1075) + ((_e1055 * -(_e1080)) - (_e1070 * _e1085))));
    let _e1119 = ((_e1065 * _e1085) + ((_e1060 * _e1080) + ((_e1055 * _e1075) + (_e1070 * _e1090))));
    let _e1121 = (_e1119 < 0f);
    let _e1125 = select(_e1112, -(_e1112), _e1121);
    let _e1126 = select(_e1105, -(_e1105), _e1121);
    let _e1127 = select(_e1098, -(_e1098), _e1121);
    let _e1129 = length(vec3<f32>(_e1127, _e1126, _e1125));
    if (_e1129 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_2 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_2 = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_ = 0f;
    } else {
        let _e1141 = (atan2(_e1129, abs(_e1119)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_2 = ((_e1127 * _e1141) / _e1129);
        spin_u002e_sroa_u002e_5_u002e_0_2 = ((_e1126 * _e1141) / _e1129);
        spin_u002e_sroa_u002e_6_u002e_0_ = ((_e1125 * _e1141) / _e1129);
    }
    let _e1152 = spin_u002e_sroa_u002e_0_u002e_0_2;
    let _e1154 = spin_u002e_sroa_u002e_5_u002e_0_2;
    let _e1156 = spin_u002e_sroa_u002e_6_u002e_0_;
    let _e1161 = storage_0_7_[(_e14 + 4u)];
    let _e1166 = storage_0_7_[(_e14 + 5u)];
    let _e1171 = storage_0_7_[(_e14 + 6u)];
    let _e1176 = storage_0_7_[(_e14 + 7u)];
    let _e1181 = storage_0_7_[(_e14 + 8u)];
    let _e1186 = storage_0_7_[(_e14 + 9u)];
    let _e1191 = storage_0_7_[(_e14 + 10u)];
    let _e1196 = storage_0_7_[(_e14 + 11u)];
    let _e1201 = storage_0_7_[(_e14 + 12u)];
    let _e1206 = storage_0_7_[(_e14 + 13u)];
    let _e1211 = storage_0_7_[(_e14 + 14u)];
    let _e1216 = storage_0_7_[(_e14 + 15u)];
    let _e1221 = storage_0_7_[(_e14 + 16u)];
    let _e1226 = storage_0_7_[(_e14 + 32u)];
    let _e1231 = storage_0_7_[(_e14 + 33u)];
    let _e1236 = storage_0_7_[(_e14 + 34u)];
    let _e1241 = storage_0_7_[(_e14 + 35u)];
    let _e1246 = storage_0_7_[(_e14 + 36u)];
    let _e1251 = storage_0_7_[(_e14 + 37u)];
    let _e1256 = storage_0_7_[(_e14 + 29u)];
    let _e1261 = storage_0_7_[(_e14 + 30u)];
    let _e1266 = storage_0_7_[(_e14 + 31u)];
    let _e1268 = (_e14 + 42u);
    let _e1271 = storage_0_7_[_e1268];
    let _e1276 = storage_0_7_[(_e14 + 44u)];
    let _e1281 = storage_0_7_[(_e14 + 45u)];
    let _e1286 = storage_0_7_[(_e14 + 46u)];
    let _e1292 = storage_0_0_[(_e882 | 3u)];
    let _e1297 = storage_0_0_[(_e1020 | 3u)];
    let _e1302 = storage_0_7_[(_e14 + 47u)];
    let _e1307 = storage_0_7_[(_e14 + 48u)];
    let _e1312 = storage_0_7_[(_e14 + 49u)];
    let _e1317 = storage_0_7_[(_e14 + 50u)];
    let _e1322 = storage_0_7_[(_e14 + 51u)];
    let _e1327 = storage_0_7_[(_e14 + 52u)];
    let _e1332 = storage_0_7_[(_e14 + 53u)];
    let _e1337 = storage_0_7_[(_e14 + 54u)];
    let _e1342 = storage_0_7_[(_e14 + 55u)];
    let _e1348 = storage_0_7_[(_e14 + 56u)];
    let _e1354 = storage_0_7_[(_e14 + 57u)];
    let _e1360 = storage_0_7_[(_e14 + 58u)];
    let _e1365 = storage_0_7_[(_e14 + 59u)];
    let _e1370 = storage_0_7_[(_e14 + 60u)];
    let _e1375 = storage_0_7_[(_e14 + 61u)];
    let _e1380 = storage_0_7_[(_e14 + 62u)];
    let _e1385 = storage_0_7_[(_e14 + 63u)];
    let _e1390 = storage_0_7_[(_e14 + 64u)];
    let _e1396 = storage_0_7_[(_e14 + 65u)];
    let _e1402 = storage_0_7_[(_e14 + 66u)];
    let _e1408 = storage_0_7_[(_e14 + 67u)];
    let _e1413 = storage_0_7_[(_e14 + 68u)];
    let _e1418 = storage_0_7_[(_e14 + 69u)];
    let _e1423 = storage_0_7_[(_e14 + 70u)];
    let _e1428 = storage_0_7_[(_e14 + 71u)];
    let _e1433 = storage_0_7_[(_e14 + 72u)];
    let _e1435 = (_e14 + 73u);
    let _e1438 = storage_0_7_[_e1435];
    let _e1443 = storage_0_7_[(_e14 + 74u)];
    let _e1448 = storage_0_7_[(_e14 + 75u)];
    let _e1450 = (_e14 + 76u);
    let _e1453 = storage_0_7_[_e1450];
    let _e1458 = storage_0_7_[(_e14 + 77u)];
    let _e1463 = storage_0_7_[(_e14 + 78u)];
    let _e1465 = (0u + 28u);
    dual[_e1465] = bitcast<u32>(_e917);
    let _e1470 = (0u + 29u);
    dual[_e1470] = bitcast<u32>(_e922);
    let _e1475 = (0u + 30u);
    dual[_e1475] = bitcast<u32>(_e927);
    let _e1480 = (0u + 31u);
    dual[_e1480] = bitcast<u32>(_e932);
    dual[(0u + 32u)] = bitcast<u32>(_e937);
    dual[(0u + 33u)] = bitcast<u32>(_e942);
    dual[(0u + 34u)] = bitcast<u32>(_e947);
    dual[(0u + 35u)] = bitcast<u32>(_e952);
    dual[(0u + 36u)] = bitcast<u32>(_e887);
    dual[(0u + 37u)] = bitcast<u32>(_e892);
    dual[(0u + 38u)] = bitcast<u32>(_e897);
    dual[(0u + 39u)] = bitcast<u32>(_e902);
    dual[(0u + 40u)] = bitcast<u32>(_e907);
    dual[(0u + 41u)] = bitcast<u32>(_e912);
    dual[(0u + 42u)] = bitcast<u32>(_e1014);
    dual[(0u + 43u)] = bitcast<u32>(_e1016);
    dual[(0u + 44u)] = bitcast<u32>(_e1018);
    let _e1550 = (0u + 45u);
    dual[_e1550] = bitcast<u32>(_e1055);
    let _e1555 = (0u + 46u);
    dual[_e1555] = bitcast<u32>(_e1060);
    let _e1560 = (0u + 47u);
    dual[_e1560] = bitcast<u32>(_e1065);
    let _e1565 = (0u + 48u);
    dual[_e1565] = bitcast<u32>(_e1070);
    dual[(0u + 49u)] = bitcast<u32>(_e1075);
    dual[(0u + 50u)] = bitcast<u32>(_e1080);
    dual[(0u + 51u)] = bitcast<u32>(_e1085);
    dual[(0u + 52u)] = bitcast<u32>(_e1090);
    dual[(0u + 53u)] = bitcast<u32>(_e1025);
    dual[(0u + 54u)] = bitcast<u32>(_e1030);
    dual[(0u + 55u)] = bitcast<u32>(_e1035);
    dual[(0u + 56u)] = bitcast<u32>(_e1040);
    dual[(0u + 57u)] = bitcast<u32>(_e1045);
    dual[(0u + 58u)] = bitcast<u32>(_e1050);
    dual[(0u + 59u)] = bitcast<u32>(_e1152);
    dual[(0u + 60u)] = bitcast<u32>(_e1154);
    dual[(0u + 61u)] = bitcast<u32>(_e1156);
    dual[(0u + 62u)] = _e880;
    dual[(0u + 63u)] = _e879;
    let _e1643 = (0u + 64u);
    dual[_e1643] = bitcast<u32>(_e1161);
    let _e1648 = (0u + 65u);
    dual[_e1648] = bitcast<u32>(_e1166);
    let _e1653 = (0u + 66u);
    dual[_e1653] = bitcast<u32>(_e1171);
    let _e1658 = (0u + 67u);
    dual[_e1658] = bitcast<u32>(_e1176);
    let _e1663 = (0u + 68u);
    dual[_e1663] = bitcast<u32>(_e1181);
    let _e1668 = (0u + 69u);
    dual[_e1668] = bitcast<u32>(_e1186);
    let _e1673 = (0u + 70u);
    dual[_e1673] = bitcast<u32>(_e1191);
    let _e1678 = (0u + 71u);
    dual[_e1678] = bitcast<u32>(_e1196);
    let _e1683 = (0u + 72u);
    dual[_e1683] = bitcast<u32>(_e1201);
    let _e1688 = (0u + 24u);
    dual[_e1688] = bitcast<u32>(_e1206);
    let _e1693 = (0u + 25u);
    dual[_e1693] = bitcast<u32>(_e1211);
    let _e1698 = (0u + 26u);
    dual[_e1698] = bitcast<u32>(_e1216);
    let _e1703 = (0u + 27u);
    dual[_e1703] = bitcast<u32>(_e1221);
    let _e1708 = (0u + 73u);
    dual[_e1708] = _e28;
    let _e1712 = (0u + 74u);
    dual[_e1712] = bitcast<u32>(_e1226);
    let _e1717 = (0u + 75u);
    dual[_e1717] = bitcast<u32>(_e1231);
    let _e1722 = (0u + 76u);
    dual[_e1722] = bitcast<u32>(_e1236);
    let _e1727 = (0u + 77u);
    dual[_e1727] = bitcast<u32>(_e1241);
    let _e1732 = (0u + 78u);
    dual[_e1732] = bitcast<u32>(_e1246);
    let _e1737 = (0u + 79u);
    dual[_e1737] = bitcast<u32>(_e1251);
    let _e1742 = (0u + 80u);
    dual[_e1742] = bitcast<u32>(_e1256);
    let _e1747 = (0u + 81u);
    dual[_e1747] = bitcast<u32>(_e1261);
    let _e1752 = (0u + 82u);
    dual[_e1752] = bitcast<u32>(_e1266);
    let _e1757 = (0u + 83u);
    dual[_e1757] = bitcast<u32>(_e1271);
    dual[(0u + 84u)] = bitcast<u32>(_e1276);
    dual[(0u + 85u)] = bitcast<u32>(_e1281);
    dual[(0u + 86u)] = u32(_e1286);
    dual[(0u + 87u)] = bitcast<u32>(_e1292);
    dual[(0u + 88u)] = bitcast<u32>(_e1297);
    let _e1786 = (0u + 89u);
    dual[_e1786] = bitcast<u32>(_e1302);
    let _e1791 = (0u + 90u);
    dual[_e1791] = bitcast<u32>(_e1307);
    let _e1796 = (0u + 91u);
    dual[_e1796] = bitcast<u32>(_e1312);
    let _e1801 = (0u + 92u);
    dual[_e1801] = bitcast<u32>(_e1317);
    let _e1806 = (0u + 93u);
    dual[_e1806] = bitcast<u32>(_e1322);
    let _e1811 = (0u + 94u);
    dual[_e1811] = bitcast<u32>(_e1327);
    let _e1816 = (0u + 95u);
    dual[_e1816] = bitcast<u32>(_e1332);
    dual[(0u + 96u)] = bitcast<u32>(_e1337);
    dual[0u] = bitcast<u32>(_e1438);
    dual[(0u + 1u)] = bitcast<u32>(_e1443);
    dual[(0u + 2u)] = bitcast<u32>(_e1448);
    dual[(0u + 3u)] = bitcast<u32>(_e1453);
    dual[(0u + 4u)] = bitcast<u32>(_e1458);
    dual[(0u + 5u)] = bitcast<u32>(_e1463);
    let _e1854 = (0u + 6u);
    dual[_e1854] = u32(_e1342);
    dual[(0u + 7u)] = u32(_e1348);
    dual[(0u + 8u)] = u32(_e1354);
    let _e1866 = (0u + 9u);
    dual[_e1866] = bitcast<u32>(_e1360);
    dual[(0u + 10u)] = bitcast<u32>(_e1365);
    dual[(0u + 11u)] = bitcast<u32>(_e1370);
    let _e1881 = (0u + 12u);
    dual[_e1881] = bitcast<u32>(_e1375);
    dual[(0u + 13u)] = bitcast<u32>(_e1380);
    dual[(0u + 14u)] = bitcast<u32>(_e1385);
    let _e1896 = (0u + 15u);
    dual[_e1896] = u32(_e1390);
    dual[(0u + 16u)] = u32(_e1396);
    dual[(0u + 17u)] = u32(_e1402);
    let _e1908 = (0u + 18u);
    dual[_e1908] = bitcast<u32>(_e1408);
    dual[(0u + 19u)] = bitcast<u32>(_e1413);
    dual[(0u + 20u)] = bitcast<u32>(_e1418);
    let _e1923 = (0u + 21u);
    dual[_e1923] = bitcast<u32>(_e1423);
    dual[(0u + 22u)] = bitcast<u32>(_e1428);
    dual[(0u + 23u)] = bitcast<u32>(_e1433);
    dual[(0u + 97u)] = _e876;
    dual[(0u + 98u)] = _e874;
    dual[(0u + 99u)] = _e872;
    dual[(0u + 100u)] = bitcast<u32>(_e844);
    dual[(0u + 101u)] = bitcast<u32>(_e846);
    dual[(0u + 102u)] = bitcast<u32>(_e848);
    dual[(0u + 103u)] = bitcast<u32>(_e850);
    dual[(0u + 104u)] = bitcast<u32>(_e852);
    dual[(0u + 105u)] = bitcast<u32>(_e854);
    dual[(0u + 106u)] = bitcast<u32>(_e856);
    dual[(0u + 107u)] = bitcast<u32>(_e858);
    dual[(0u + 108u)] = bitcast<u32>(_e860);
    dual[(0u + 109u)] = bitcast<u32>(_e870);
    dual[(0u + 110u)] = _e868;
    dual[(0u + 111u)] = _e866;
    dual[(0u + 112u)] = _e864;
    dual[(0u + 113u)] = bitcast<u32>(_e826);
    dual[(0u + 114u)] = bitcast<u32>(_e828);
    dual[(0u + 115u)] = bitcast<u32>(_e830);
    dual[(0u + 116u)] = bitcast<u32>(_e832);
    dual[(0u + 117u)] = bitcast<u32>(_e834);
    dual[(0u + 118u)] = bitcast<u32>(_e836);
    dual[(0u + 119u)] = bitcast<u32>(_e838);
    dual[(0u + 120u)] = bitcast<u32>(_e840);
    dual[(0u + 121u)] = bitcast<u32>(_e842);
    dual[(0u + 122u)] = bitcast<u32>(_e862);
    dual[(0u + 123u)] = bitcast<u32>(_e878);
    let _e2067 = (0u + 32u);
    let _e2069 = (0u + 33u);
    let _e2071 = (0u + 34u);
    let _e2073 = (0u + 35u);
    let _e2075 = (0u + 49u);
    let _e2077 = (0u + 50u);
    let _e2079 = (0u + 51u);
    let _e2081 = (0u + 52u);
    let _e2084 = dual[_e2081];
    let _e2085 = bitcast<f32>(_e2084);
    let _e2088 = dual[_e2079];
    let _e2089 = bitcast<f32>(_e2088);
    let _e2092 = dual[_e2077];
    let _e2093 = bitcast<f32>(_e2092);
    let _e2096 = dual[_e2075];
    let _e2097 = bitcast<f32>(_e2096);
    let _e2100 = dual[_e2073];
    let _e2101 = bitcast<f32>(_e2100);
    let _e2104 = dual[_e2071];
    let _e2105 = bitcast<f32>(_e2104);
    let _e2108 = dual[_e2069];
    let _e2109 = bitcast<f32>(_e2108);
    let _e2112 = dual[_e2067];
    let _e2113 = bitcast<f32>(_e2112);
    let _e2116 = dual[_e1565];
    let _e2117 = bitcast<f32>(_e2116);
    let _e2120 = dual[_e1560];
    let _e2121 = bitcast<f32>(_e2120);
    let _e2124 = dual[_e1555];
    let _e2125 = bitcast<f32>(_e2124);
    let _e2128 = dual[_e1550];
    let _e2129 = bitcast<f32>(_e2128);
    let _e2132 = dual[_e1480];
    let _e2133 = bitcast<f32>(_e2132);
    let _e2136 = dual[_e1475];
    let _e2137 = bitcast<f32>(_e2136);
    let _e2140 = dual[_e1470];
    let _e2141 = bitcast<f32>(_e2140);
    let _e2144 = dual[_e1465];
    let _e2145 = bitcast<f32>(_e2144);
    let _e2150 = (((_e1171 * _e2141) - (_e1166 * _e2137)) + (_e1161 * _e2133));
    let _e2155 = (((_e1161 * _e2137) - (_e1171 * _e2145)) + (_e1166 * _e2133));
    let _e2160 = (((_e1166 * _e2145) - (_e1161 * _e2141)) + (_e1171 * _e2133));
    let _e2166 = (_e1161 + (((_e2141 * _e2160) - (_e2137 * _e2155)) * 2f));
    let _e2172 = (_e1166 + (((_e2137 * _e2150) - (_e2145 * _e2160)) * 2f));
    let _e2178 = (_e1171 + (((_e2145 * _e2155) - (_e2141 * _e2150)) * 2f));
    let _e2183 = (((_e1186 * _e2125) - (_e1181 * _e2121)) + (_e1176 * _e2117));
    let _e2188 = (((_e1176 * _e2121) - (_e1186 * _e2129)) + (_e1181 * _e2117));
    let _e2193 = (((_e1181 * _e2129) - (_e1176 * _e2125)) + (_e1186 * _e2117));
    let _e2199 = (_e1176 + (((_e2125 * _e2193) - (_e2121 * _e2188)) * 2f));
    let _e2205 = (_e1181 + (((_e2121 * _e2183) - (_e2129 * _e2193)) * 2f));
    let _e2211 = (_e1186 + (((_e2129 * _e2188) - (_e2125 * _e2183)) * 2f));
    let _e2216 = (((_e1171 * _e2109) - (_e1166 * _e2105)) + (_e1161 * _e2101));
    let _e2221 = (((_e1161 * _e2105) - (_e1171 * _e2113)) + (_e1166 * _e2101));
    let _e2226 = (((_e1166 * _e2113) - (_e1161 * _e2109)) + (_e1171 * _e2101));
    let _e2232 = (_e1161 + (((_e2109 * _e2226) - (_e2105 * _e2221)) * 2f));
    let _e2238 = (_e1166 + (((_e2105 * _e2216) - (_e2113 * _e2226)) * 2f));
    let _e2244 = (_e1171 + (((_e2113 * _e2221) - (_e2109 * _e2216)) * 2f));
    let _e2249 = (((_e1186 * _e2093) - (_e1181 * _e2089)) + (_e1176 * _e2085));
    let _e2254 = (((_e1176 * _e2089) - (_e1186 * _e2097)) + (_e1181 * _e2085));
    let _e2259 = (((_e1181 * _e2097) - (_e1176 * _e2093)) + (_e1186 * _e2085));
    let _e2265 = (_e1176 + (((_e2093 * _e2259) - (_e2089 * _e2254)) * 2f));
    let _e2271 = (_e1181 + (((_e2089 * _e2249) - (_e2097 * _e2259)) * 2f));
    let _e2277 = (_e1186 + (((_e2097 * _e2254) - (_e2093 * _e2249)) * 2f));
    let _e2282 = (((_e1201 * _e2141) - (_e1196 * _e2137)) + (_e1191 * _e2133));
    let _e2287 = (((_e1191 * _e2137) - (_e1201 * _e2145)) + (_e1196 * _e2133));
    let _e2292 = (((_e1196 * _e2145) - (_e1191 * _e2141)) + (_e1201 * _e2133));
    let _e2298 = (_e1191 + (((_e2141 * _e2292) - (_e2137 * _e2287)) * 2f));
    let _e2304 = (_e1196 + (((_e2137 * _e2282) - (_e2145 * _e2292)) * 2f));
    let _e2310 = (_e1201 + (((_e2145 * _e2287) - (_e2141 * _e2282)) * 2f));
    let _e2315 = (((_e1201 * _e2109) - (_e1196 * _e2105)) + (_e1191 * _e2101));
    let _e2320 = (((_e1191 * _e2105) - (_e1201 * _e2113)) + (_e1196 * _e2101));
    let _e2325 = (((_e1196 * _e2113) - (_e1191 * _e2109)) + (_e1201 * _e2101));
    let _e2331 = (_e1191 + (((_e2109 * _e2325) - (_e2105 * _e2320)) * 2f));
    let _e2337 = (_e1196 + (((_e2105 * _e2315) - (_e2113 * _e2325)) * 2f));
    let _e2343 = (_e1201 + (((_e2113 * _e2320) - (_e2109 * _e2315)) * 2f));
    let _e2345 = (_e28 == 1u);
    frames[0u] = bitcast<u32>(_e2166);
    frames[(0u + 1u)] = bitcast<u32>(_e2172);
    frames[(0u + 2u)] = bitcast<u32>(_e2178);
    let _e2372 = (0u + 3u);
    frames[_e2372] = bitcast<u32>(_e2199);
    frames[(0u + 4u)] = bitcast<u32>(_e2205);
    frames[(0u + 5u)] = bitcast<u32>(_e2211);
    let _e2387 = (0u + 6u);
    frames[_e2387] = bitcast<u32>(_e2232);
    frames[(0u + 7u)] = bitcast<u32>(_e2238);
    frames[(0u + 8u)] = bitcast<u32>(_e2244);
    let _e2402 = (0u + 9u);
    frames[_e2402] = bitcast<u32>(_e2265);
    frames[(0u + 10u)] = bitcast<u32>(_e2271);
    frames[(0u + 11u)] = bitcast<u32>(_e2277);
    let _e2417 = (0u + 12u);
    frames[_e2417] = bitcast<u32>(_e2298);
    frames[(0u + 13u)] = bitcast<u32>(_e2304);
    frames[(0u + 14u)] = bitcast<u32>(_e2310);
    let _e2432 = (0u + 15u);
    frames[_e2432] = bitcast<u32>(_e2331);
    frames[(0u + 16u)] = bitcast<u32>(_e2337);
    frames[(0u + 17u)] = bitcast<u32>(_e2343);
    frames[(0u + 18u)] = bitcast<u32>(select(0f, _e2298, _e2345));
    frames[(0u + 19u)] = bitcast<u32>(select(0f, _e2304, _e2345));
    frames[(0u + 20u)] = bitcast<u32>(select(0f, _e2310, _e2345));
    frames[(0u + 21u)] = bitcast<u32>(select(0f, _e2331, _e2345));
    frames[(0u + 22u)] = bitcast<u32>(select(0f, _e2337, _e2345));
    frames[(0u + 23u)] = bitcast<u32>(select(0f, _e2343, _e2345));
    let _e2478 = dual[_e1708];
    if (_e2478 == 10u) {
        let _e2485 = dual[(0u + 109u)];
        let _e2491 = dual[(0u + 122u)];
        let _e2495 = ((bitcast<f32>(_e2485) + (_e878 * bitcast<f32>(_e2491))) - _e1256);
        if !((abs(_e2495) >= 0.0000001f)) {
            return;
        }
        let _e2501 = (_e14 + 17u);
        let _e2504 = storage_0_7_[_e2501];
        let _e2506 = (_e14 + 20u);
        let _e2509 = storage_0_7_[_e2506];
        storage_0_7_[_e2501] = (_e2504 + (_e2495 * _e2509));
        storage_0_7_[_e2506] = min((_e2509 + (abs(_e2495) * 10000f)), 10000f);
    } else {
        let _e2523 = (_e14 + 17u);
        let _e2526 = storage_0_7_[_e2523];
        let _e2528 = (_e14 + 18u);
        let _e2531 = storage_0_7_[_e2528];
        let _e2533 = (_e14 + 19u);
        let _e2536 = storage_0_7_[_e2533];
        lam_1[0u] = bitcast<u32>(_e2526);
        lam_1[(0u + 1u)] = bitcast<u32>(_e2531);
        let _e2546 = (0u + 2u);
        lam_1[_e2546] = bitcast<u32>(_e2536);
        let _e2551 = (_e14 + 20u);
        let _e2554 = storage_0_7_[_e2551];
        let _e2556 = (_e14 + 21u);
        let _e2559 = storage_0_7_[_e2556];
        let _e2561 = (_e14 + 22u);
        let _e2564 = storage_0_7_[_e2561];
        pen_1[0u] = bitcast<u32>(_e2554);
        pen_1[(0u + 1u)] = bitcast<u32>(_e2559);
        let _e2574 = (0u + 2u);
        pen_1[_e2574] = bitcast<u32>(_e2564);
        let _e2580 = dual[_e1708];
        switch _e2580 {
            case 6u, 7u: {
            }
            case 4u, 5u: {
                let _e2585 = dual[(0u + 36u)];
                let _e2592 = dual[(0u + 53u)];
                let _e2600 = dual[(0u + 37u)];
                let _e2607 = dual[(0u + 54u)];
                let _e2615 = dual[(0u + 38u)];
                let _e2622 = dual[(0u + 55u)];
                let _e2630 = dual[(0u + 39u)];
                let _e2637 = dual[(0u + 56u)];
                let _e2645 = dual[(0u + 40u)];
                let _e2652 = dual[(0u + 57u)];
                let _e2660 = dual[(0u + 41u)];
                let _e2667 = dual[(0u + 58u)];
                let _e2672 = length(vec3<f32>((((_e2166 + bitcast<f32>(_e2585)) - bitcast<f32>(_e2592)) - _e2199), (((_e2172 + bitcast<f32>(_e2600)) - bitcast<f32>(_e2607)) - _e2205), (((_e2178 + bitcast<f32>(_e2615)) - bitcast<f32>(_e2622)) - _e2211)));
                let _e2674 = length(vec3<f32>((((_e2232 + bitcast<f32>(_e2630)) - bitcast<f32>(_e2637)) - _e2265), (((_e2238 + bitcast<f32>(_e2645)) - bitcast<f32>(_e2652)) - _e2271), (((_e2244 + bitcast<f32>(_e2660)) - bitcast<f32>(_e2667)) - _e2277)));
                let _e2679 = dual[_e1742];
                let _e2680 = bitcast<f32>(_e2679);
                if (_e2580 == 5u) {
                    if !((_e2672 <= _e2680)) {
                        let _e2687 = ((_e2672 - _e2680) - ((_e2674 - _e2680) * 0.99f));
                        if !((abs(_e2687) >= 0.0000001f)) {
                        } else {
                            lam_1[0u] = bitcast<u32>(max((_e2526 + (_e2554 * _e2687)), 0f));
                            u002e_sink = min((_e2554 + (abs(_e2687) * 10000f)), 10000f);
                            let _e2707 = u002e_sink;
                            pen_1[0u] = bitcast<u32>(_e2707);
                        }
                        let _e2713 = lam_1[0u];
                        storage_0_7_[_e2523] = bitcast<f32>(_e2713);
                        let _e2719 = pen_1[0u];
                        storage_0_7_[_e2551] = bitcast<f32>(_e2719);
                    } else {
                        storage_0_7_[_e2523] = 0f;
                    }
                } else {
                    let _e2730 = ((_e2672 - _e2680) - ((_e2674 - _e2680) * 0.99f));
                    if !((abs(_e2730) >= 0.0000001f)) {
                    } else {
                        lam_1[0u] = bitcast<u32>((_e2526 + (_e2554 * _e2730)));
                        u002e_sink = min((_e2554 + (abs(_e2730) * 10000f)), 10000000000f);
                        let _e2748 = u002e_sink;
                        pen_1[0u] = bitcast<u32>(_e2748);
                    }
                    let _e2754 = lam_1[0u];
                    storage_0_7_[_e2523] = bitcast<f32>(_e2754);
                    let _e2760 = pen_1[0u];
                    storage_0_7_[_e2551] = bitcast<f32>(_e2760);
                }
            }
            default: {
                switch _e2580 {
                    case 3u, 8u: {
                        let _e2768 = dual[_e1465];
                        let _e2769 = bitcast<f32>(_e2768);
                        let _e2772 = dual[_e1470];
                        let _e2773 = bitcast<f32>(_e2772);
                        let _e2776 = dual[_e1475];
                        let _e2777 = bitcast<f32>(_e2776);
                        let _e2780 = dual[_e1480];
                        let _e2781 = bitcast<f32>(_e2780);
                        let _e2784 = dual[_e1712];
                        let _e2785 = bitcast<f32>(_e2784);
                        let _e2788 = dual[_e1717];
                        let _e2789 = bitcast<f32>(_e2788);
                        let _e2792 = dual[_e1722];
                        let _e2793 = bitcast<f32>(_e2792);
                        let _e2798 = ((_e2781 * _e2785) + ((_e2773 * _e2793) - (_e2777 * _e2789)));
                        let _e2803 = ((_e2781 * _e2789) + ((_e2777 * _e2785) - (_e2769 * _e2793)));
                        let _e2808 = (((_e2769 * _e2789) - (_e2773 * _e2785)) + (_e2781 * _e2793));
                        let _e2814 = (_e2785 + (((_e2773 * _e2808) - (_e2777 * _e2803)) * 2f));
                        let _e2820 = (_e2789 + (((_e2777 * _e2798) - (_e2769 * _e2808)) * 2f));
                        let _e2826 = (_e2793 + (((_e2769 * _e2803) - (_e2773 * _e2798)) * 2f));
                        let _e2828 = length(vec3<f32>(_e2814, _e2820, _e2826));
                        if (_e2828 > 0.000000001f) {
                            wa_u002e_sroa_u002e_0_u002e_0_1 = (_e2814 / _e2828);
                            wa_u002e_sroa_u002e_7_u002e_0_ = (_e2820 / _e2828);
                            wa_u002e_sroa_u002e_9_u002e_0_ = (_e2826 / _e2828);
                        } else {
                            wa_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                            wa_u002e_sroa_u002e_7_u002e_0_ = 0f;
                            wa_u002e_sroa_u002e_9_u002e_0_ = 1f;
                        }
                        let _e2844 = wa_u002e_sroa_u002e_0_u002e_0_1;
                        let _e2846 = wa_u002e_sroa_u002e_7_u002e_0_;
                        let _e2848 = wa_u002e_sroa_u002e_9_u002e_0_;
                        let _e2851 = (abs(_e2844) < 0.9f);
                        let _e2854 = select(0f, 1f, _e2851);
                        let _e2857 = select(1f, 0f, _e2851);
                        let _e2861 = ((_e2846 * 0f) - (_e2848 * _e2857));
                        let _e2865 = ((_e2848 * _e2854) - (_e2844 * 0f));
                        let _e2868 = ((_e2844 * _e2857) - (_e2846 * _e2854));
                        let _e2870 = length(vec3<f32>(_e2861, _e2865, _e2868));
                        if (_e2870 > 0.000000001f) {
                            t1_u002e_sroa_u002e_0_u002e_0_2 = (_e2861 / _e2870);
                            t1_u002e_sroa_u002e_6_u002e_0_ = (_e2865 / _e2870);
                            t1_u002e_sroa_u002e_9_u002e_0_ = (_e2868 / _e2870);
                        } else {
                            t1_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                            t1_u002e_sroa_u002e_6_u002e_0_ = 0f;
                            t1_u002e_sroa_u002e_9_u002e_0_ = 1f;
                        }
                        let _e2886 = t1_u002e_sroa_u002e_0_u002e_0_2;
                        let _e2888 = t1_u002e_sroa_u002e_6_u002e_0_;
                        let _e2890 = t1_u002e_sroa_u002e_9_u002e_0_;
                        lane_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        loop {
                            let _e2927 = lane_u002e_sroa_u002e_0_u002e_0_;
                            let _e2929 = (_e2927 == 0u);
                            let _e2935 = dual[(0u + 36u)];
                            let _e2940 = dual[(0u + 53u)];
                            let _e2946 = dual[(0u + 39u)];
                            let _e2951 = dual[(0u + 56u)];
                            let _e2960 = dual[(0u + 37u)];
                            let _e2965 = dual[(0u + 54u)];
                            let _e2971 = dual[(0u + 40u)];
                            let _e2976 = dual[(0u + 57u)];
                            let _e2985 = dual[(0u + 38u)];
                            let _e2990 = dual[(0u + 55u)];
                            let _e2996 = dual[(0u + 41u)];
                            let _e3001 = dual[(0u + 58u)];
                            let _e3010 = dot(vec3<f32>(select(((_e2848 * _e2888) - (_e2846 * _e2890)), _e2886, _e2929), select(((_e2844 * _e2890) - (_e2848 * _e2886)), _e2888, _e2929), select(((_e2846 * _e2886) - (_e2844 * _e2888)), _e2890, _e2929)), vec3<f32>(((((_e2166 + bitcast<f32>(_e2935)) - bitcast<f32>(_e2940)) - _e2199) - ((((_e2232 + bitcast<f32>(_e2946)) - bitcast<f32>(_e2951)) - _e2265) * 0.99f)), ((((_e2172 + bitcast<f32>(_e2960)) - bitcast<f32>(_e2965)) - _e2205) - ((((_e2238 + bitcast<f32>(_e2971)) - bitcast<f32>(_e2976)) - _e2271) * 0.99f)), ((((_e2178 + bitcast<f32>(_e2985)) - bitcast<f32>(_e2990)) - _e2211) - ((((_e2244 + bitcast<f32>(_e2996)) - bitcast<f32>(_e3001)) - _e2277) * 0.99f))));
                            if !((abs(_e3010) >= 0.0000001f)) {
                            } else {
                                let _e3015 = (0u + _e2927);
                                let _e3018 = pen_1[_e3015];
                                let _e3019 = bitcast<f32>(_e3018);
                                let _e3021 = (0u + _e2927);
                                let _e3024 = lam_1[_e3021];
                                lam_1[_e3021] = bitcast<u32>((bitcast<f32>(_e3024) + (_e3010 * _e3019)));
                                pen_1[_e3015] = bitcast<u32>(min((_e3019 + (abs(_e3010) * 10000f)), 10000000000f));
                            }
                            let _e3043 = lam_1[(0u + _e2927)];
                            storage_0_7_[(_e2927 + _e2523)] = bitcast<f32>(_e3043);
                            let _e3051 = pen_1[(0u + _e2927)];
                            storage_0_7_[(_e2927 + _e2551)] = bitcast<f32>(_e3051);
                            if (_e2927 == 0u) {
                                lane_u002e_sroa_u002e_0_u002e_0_ = (_e2927 + 1u);
                                continue;
                            } else {
                                break;
                            }
                        }
                        let _e3062 = dual[_e1816];
                        if select(false, (bitcast<f32>(_e3062) <= 0f), (_e2580 != 3u)) {
                            let _e3070 = dual[_e1465];
                            let _e3071 = bitcast<f32>(_e3070);
                            let _e3074 = dual[_e1470];
                            let _e3075 = bitcast<f32>(_e3074);
                            let _e3078 = dual[_e1475];
                            let _e3079 = bitcast<f32>(_e3078);
                            let _e3082 = dual[_e1480];
                            let _e3083 = bitcast<f32>(_e3082);
                            let _e3086 = dual[_e1712];
                            let _e3087 = bitcast<f32>(_e3086);
                            let _e3090 = dual[_e1717];
                            let _e3091 = bitcast<f32>(_e3090);
                            let _e3094 = dual[_e1722];
                            let _e3095 = bitcast<f32>(_e3094);
                            let _e3100 = ((_e3083 * _e3087) + ((_e3075 * _e3095) - (_e3079 * _e3091)));
                            let _e3105 = ((_e3083 * _e3091) + ((_e3079 * _e3087) - (_e3071 * _e3095)));
                            let _e3110 = (((_e3071 * _e3091) - (_e3075 * _e3087)) + (_e3083 * _e3095));
                            let _e3116 = (_e3087 + (((_e3075 * _e3110) - (_e3079 * _e3105)) * 2f));
                            let _e3122 = (_e3091 + (((_e3079 * _e3100) - (_e3071 * _e3110)) * 2f));
                            let _e3128 = (_e3095 + (((_e3071 * _e3105) - (_e3075 * _e3100)) * 2f));
                            let _e3130 = length(vec3<f32>(_e3116, _e3122, _e3128));
                            if (_e3130 > 0.000000001f) {
                                wa1_u002e_sroa_u002e_0_u002e_0_ = (_e3116 / _e3130);
                                wa1_u002e_sroa_u002e_5_u002e_0_ = (_e3122 / _e3130);
                                wa1_u002e_sroa_u002e_7_u002e_0_ = (_e3128 / _e3130);
                            } else {
                                wa1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                wa1_u002e_sroa_u002e_5_u002e_0_ = 0f;
                                wa1_u002e_sroa_u002e_7_u002e_0_ = 1f;
                            }
                            let _e3146 = wa1_u002e_sroa_u002e_0_u002e_0_;
                            let _e3148 = wa1_u002e_sroa_u002e_5_u002e_0_;
                            let _e3150 = wa1_u002e_sroa_u002e_7_u002e_0_;
                            let _e3153 = dual[_e1465];
                            let _e3154 = bitcast<f32>(_e3153);
                            let _e3157 = dual[_e1470];
                            let _e3158 = bitcast<f32>(_e3157);
                            let _e3161 = dual[_e1475];
                            let _e3162 = bitcast<f32>(_e3161);
                            let _e3165 = dual[_e1480];
                            let _e3166 = bitcast<f32>(_e3165);
                            let _e3169 = dual[_e1643];
                            let _e3170 = bitcast<f32>(_e3169);
                            let _e3173 = dual[_e1648];
                            let _e3174 = bitcast<f32>(_e3173);
                            let _e3177 = dual[_e1653];
                            let _e3178 = bitcast<f32>(_e3177);
                            let _e3183 = ((_e3166 * _e3170) + ((_e3158 * _e3178) - (_e3162 * _e3174)));
                            let _e3188 = ((_e3166 * _e3174) + ((_e3162 * _e3170) - (_e3154 * _e3178)));
                            let _e3193 = (((_e3154 * _e3174) - (_e3158 * _e3170)) + (_e3166 * _e3178));
                            let _e3214 = dual[_e1550];
                            let _e3215 = bitcast<f32>(_e3214);
                            let _e3218 = dual[_e1555];
                            let _e3219 = bitcast<f32>(_e3218);
                            let _e3222 = dual[_e1560];
                            let _e3223 = bitcast<f32>(_e3222);
                            let _e3226 = dual[_e1565];
                            let _e3227 = bitcast<f32>(_e3226);
                            let _e3230 = dual[_e1658];
                            let _e3231 = bitcast<f32>(_e3230);
                            let _e3234 = dual[_e1663];
                            let _e3235 = bitcast<f32>(_e3234);
                            let _e3238 = dual[_e1668];
                            let _e3239 = bitcast<f32>(_e3238);
                            let _e3244 = ((_e3227 * _e3231) + ((_e3219 * _e3239) - (_e3223 * _e3235)));
                            let _e3249 = ((_e3227 * _e3235) + ((_e3223 * _e3231) - (_e3215 * _e3239)));
                            let _e3254 = (((_e3215 * _e3235) - (_e3219 * _e3231)) + (_e3227 * _e3239));
                            let _e3277 = dual[(0u + 53u)];
                            let _e3284 = dual[(0u + 36u)];
                            let _e3292 = dual[(0u + 54u)];
                            let _e3299 = dual[(0u + 37u)];
                            let _e3307 = dual[(0u + 55u)];
                            let _e3314 = dual[(0u + 38u)];
                            let _e3323 = dual[_e1742];
                            let _e3324 = bitcast<f32>(_e3323);
                            let _e3328 = dual[_e2067];
                            let _e3329 = bitcast<f32>(_e3328);
                            let _e3332 = dual[_e2069];
                            let _e3333 = bitcast<f32>(_e3332);
                            let _e3336 = dual[_e2071];
                            let _e3337 = bitcast<f32>(_e3336);
                            let _e3340 = dual[_e2073];
                            let _e3341 = bitcast<f32>(_e3340);
                            let _e3344 = dual[_e1712];
                            let _e3345 = bitcast<f32>(_e3344);
                            let _e3348 = dual[_e1717];
                            let _e3349 = bitcast<f32>(_e3348);
                            let _e3352 = dual[_e1722];
                            let _e3353 = bitcast<f32>(_e3352);
                            let _e3358 = ((_e3341 * _e3345) + ((_e3333 * _e3353) - (_e3337 * _e3349)));
                            let _e3363 = ((_e3341 * _e3349) + ((_e3337 * _e3345) - (_e3329 * _e3353)));
                            let _e3368 = (((_e3329 * _e3349) - (_e3333 * _e3345)) + (_e3341 * _e3353));
                            let _e3374 = (_e3345 + (((_e3333 * _e3368) - (_e3337 * _e3363)) * 2f));
                            let _e3380 = (_e3349 + (((_e3337 * _e3358) - (_e3329 * _e3368)) * 2f));
                            let _e3386 = (_e3353 + (((_e3329 * _e3363) - (_e3333 * _e3358)) * 2f));
                            let _e3388 = length(vec3<f32>(_e3374, _e3380, _e3386));
                            if (_e3388 > 0.000000001f) {
                                wa0_u002e_sroa_u002e_0_u002e_0_ = (_e3374 / _e3388);
                                wa0_u002e_sroa_u002e_5_u002e_0_ = (_e3380 / _e3388);
                                wa0_u002e_sroa_u002e_7_u002e_0_ = (_e3386 / _e3388);
                            } else {
                                wa0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                wa0_u002e_sroa_u002e_5_u002e_0_ = 0f;
                                wa0_u002e_sroa_u002e_7_u002e_0_ = 1f;
                            }
                            let _e3404 = wa0_u002e_sroa_u002e_0_u002e_0_;
                            let _e3406 = wa0_u002e_sroa_u002e_5_u002e_0_;
                            let _e3408 = wa0_u002e_sroa_u002e_7_u002e_0_;
                            let _e3411 = dual[_e2067];
                            let _e3412 = bitcast<f32>(_e3411);
                            let _e3415 = dual[_e2069];
                            let _e3416 = bitcast<f32>(_e3415);
                            let _e3419 = dual[_e2071];
                            let _e3420 = bitcast<f32>(_e3419);
                            let _e3423 = dual[_e2073];
                            let _e3424 = bitcast<f32>(_e3423);
                            let _e3429 = (((_e3178 * _e3416) - (_e3174 * _e3420)) + (_e3170 * _e3424));
                            let _e3434 = (((_e3170 * _e3420) - (_e3178 * _e3412)) + (_e3174 * _e3424));
                            let _e3439 = (((_e3174 * _e3412) - (_e3170 * _e3416)) + (_e3178 * _e3424));
                            let _e3460 = dual[_e2075];
                            let _e3461 = bitcast<f32>(_e3460);
                            let _e3464 = dual[_e2077];
                            let _e3465 = bitcast<f32>(_e3464);
                            let _e3468 = dual[_e2079];
                            let _e3469 = bitcast<f32>(_e3468);
                            let _e3472 = dual[_e2081];
                            let _e3473 = bitcast<f32>(_e3472);
                            let _e3478 = (((_e3239 * _e3465) - (_e3235 * _e3469)) + (_e3231 * _e3473));
                            let _e3483 = (((_e3231 * _e3469) - (_e3239 * _e3461)) + (_e3235 * _e3473));
                            let _e3488 = (((_e3235 * _e3461) - (_e3231 * _e3465)) + (_e3239 * _e3473));
                            let _e3511 = dual[(0u + 56u)];
                            let _e3518 = dual[(0u + 39u)];
                            let _e3526 = dual[(0u + 57u)];
                            let _e3533 = dual[(0u + 40u)];
                            let _e3541 = dual[(0u + 58u)];
                            let _e3548 = dual[(0u + 41u)];
                            let _e3558 = ((dot(vec3<f32>(_e3146, _e3148, _e3150), vec3<f32>((((bitcast<f32>(_e3277) + (_e3231 + (((_e3219 * _e3254) - (_e3223 * _e3249)) * 2f))) - bitcast<f32>(_e3284)) - (_e3170 + (((_e3158 * _e3193) - (_e3162 * _e3188)) * 2f))), (((bitcast<f32>(_e3292) + (_e3235 + (((_e3223 * _e3244) - (_e3215 * _e3254)) * 2f))) - bitcast<f32>(_e3299)) - (_e3174 + (((_e3162 * _e3183) - (_e3154 * _e3193)) * 2f))), (((bitcast<f32>(_e3307) + (_e3239 + (((_e3215 * _e3249) - (_e3219 * _e3244)) * 2f))) - bitcast<f32>(_e3314)) - (_e3178 + (((_e3154 * _e3188) - (_e3158 * _e3183)) * 2f))))) - _e3324) - ((dot(vec3<f32>(_e3404, _e3406, _e3408), vec3<f32>((((bitcast<f32>(_e3511) + (_e3231 + (((_e3465 * _e3488) - (_e3469 * _e3483)) * 2f))) - bitcast<f32>(_e3518)) - (_e3170 + (((_e3416 * _e3439) - (_e3420 * _e3434)) * 2f))), (((bitcast<f32>(_e3526) + (_e3235 + (((_e3469 * _e3478) - (_e3461 * _e3488)) * 2f))) - bitcast<f32>(_e3533)) - (_e3174 + (((_e3420 * _e3429) - (_e3412 * _e3439)) * 2f))), (((bitcast<f32>(_e3541) + (_e3239 + (((_e3461 * _e3483) - (_e3465 * _e3478)) * 2f))) - bitcast<f32>(_e3548)) - (_e3178 + (((_e3412 * _e3434) - (_e3416 * _e3429)) * 2f))))) - _e3324) * 0.99f));
                            if !((abs(_e3558) >= 0.0000001f)) {
                            } else {
                                let _e3565 = pen_1[_e2574];
                                let _e3566 = bitcast<f32>(_e3565);
                                let _e3570 = lam_1[_e2546];
                                lam_1[_e2546] = bitcast<u32>((bitcast<f32>(_e3570) + (_e3558 * _e3566)));
                                pen_1[_e2574] = bitcast<u32>(min((_e3566 + (abs(_e3558) * 10000f)), 10000f));
                            }
                            let _e3589 = lam_1[_e2546];
                            storage_0_7_[(_e14 + 19u)] = bitcast<f32>(_e3589);
                            let _e3597 = pen_1[_e2574];
                            storage_0_7_[(_e14 + 22u)] = bitcast<f32>(_e3597);
                        }
                    }
                    case 9u: {
                    }
                    default: {
                        lane2_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        loop {
                            let _e3612 = lane2_u002e_sroa_u002e_0_u002e_0_;
                            let _e3616 = dual[((0u + 36u) + _e3612)];
                            let _e3621 = frames[(0u + _e3612)];
                            let _e3627 = dual[((0u + 53u) + _e3612)];
                            let _e3633 = frames[(_e2372 + _e3612)];
                            let _e3635 = (((bitcast<f32>(_e3616) + bitcast<f32>(_e3621)) - bitcast<f32>(_e3627)) - bitcast<f32>(_e3633));
                            let _e3639 = dual[((0u + 39u) + _e3612)];
                            let _e3644 = frames[(_e2387 + _e3612)];
                            let _e3650 = dual[((0u + 56u) + _e3612)];
                            let _e3656 = frames[(_e2402 + _e3612)];
                            let _e3658 = (((bitcast<f32>(_e3639) + bitcast<f32>(_e3644)) - bitcast<f32>(_e3650)) - bitcast<f32>(_e3656));
                            let _e3661 = dual[_e1708];
                            if (_e3661 == 1u) {
                                let _e3667 = frames[(_e2417 + _e3612)];
                                let _e3673 = frames[(_e2432 + _e3612)];
                                _277_u002e_sink = (_e3658 + bitcast<f32>(_e3673));
                                _274_u002e_sink = (_e3635 + bitcast<f32>(_e3667));
                            } else {
                                _277_u002e_sink = _e3658;
                                _274_u002e_sink = _e3635;
                            }
                            let _e3681 = _277_u002e_sink;
                            let _e3683 = _274_u002e_sink;
                            let _e3686 = (_e3683 - (_e3681 * 0.99f));
                            if !((abs(_e3686) >= 0.0000001f)) {
                            } else {
                                let _e3691 = (0u + _e3612);
                                let _e3694 = pen_1[_e3691];
                                let _e3695 = bitcast<f32>(_e3694);
                                let _e3697 = (0u + _e3612);
                                let _e3700 = lam_1[_e3697];
                                lam_1[_e3697] = bitcast<u32>((bitcast<f32>(_e3700) + (_e3686 * _e3695)));
                                pen_1[_e3691] = bitcast<u32>(min((_e3695 + (abs(_e3686) * 10000f)), 10000000000f));
                            }
                            let _e3719 = lam_1[(0u + _e3612)];
                            storage_0_7_[(_e3612 + _e2523)] = bitcast<f32>(_e3719);
                            let _e3727 = pen_1[(0u + _e3612)];
                            storage_0_7_[(_e3612 + _e2551)] = bitcast<f32>(_e3727);
                            let _e3732 = (_e3612 + 1u);
                            if (_e3732 == 3u) {
                                break;
                            } else {
                                lane2_u002e_sroa_u002e_0_u002e_0_ = _e3732;
                                continue;
                            }
                        }
                    }
                }
            }
        }
        let _e3738 = dual[_e1708];
        if (_e3738 == 1u) {
            let _e3743 = dual[_e1465];
            let _e3744 = bitcast<f32>(_e3743);
            let _e3749 = dual[(0u + 29u)];
            let _e3750 = bitcast<f32>(_e3749);
            let _e3755 = dual[(0u + 30u)];
            let _e3756 = bitcast<f32>(_e3755);
            let _e3761 = dual[(0u + 31u)];
            let _e3762 = bitcast<f32>(_e3761);
            let _e3765 = dual[_e2067];
            let _e3766 = bitcast<f32>(_e3765);
            let _e3771 = dual[(0u + 33u)];
            let _e3772 = bitcast<f32>(_e3771);
            let _e3777 = dual[(0u + 34u)];
            let _e3778 = bitcast<f32>(_e3777);
            let _e3783 = dual[(0u + 35u)];
            let _e3784 = bitcast<f32>(_e3783);
            let _e3787 = dual[_e1550];
            let _e3788 = bitcast<f32>(_e3787);
            let _e3791 = dual[_e1555];
            let _e3792 = bitcast<f32>(_e3791);
            let _e3795 = dual[_e1560];
            let _e3796 = bitcast<f32>(_e3795);
            let _e3799 = dual[_e1565];
            let _e3800 = bitcast<f32>(_e3799);
            let _e3807 = ((_e3756 * _e3792) + (((_e3762 * _e3788) - (_e3744 * _e3800)) - (_e3750 * _e3796)));
            let _e3814 = ((((_e3762 * _e3792) + (_e3744 * _e3796)) - (_e3750 * _e3800)) - (_e3756 * _e3788));
            let _e3821 = (((_e3750 * _e3788) + ((_e3762 * _e3796) - (_e3744 * _e3792))) - (_e3756 * _e3800));
            let _e3828 = ((_e3756 * _e3796) + ((_e3750 * _e3792) + ((_e3744 * _e3788) + (_e3762 * _e3800))));
            let _e3831 = dual[_e2075];
            let _e3832 = bitcast<f32>(_e3831);
            let _e3835 = dual[_e2077];
            let _e3836 = bitcast<f32>(_e3835);
            let _e3839 = dual[_e2079];
            let _e3840 = bitcast<f32>(_e3839);
            let _e3843 = dual[_e2081];
            let _e3844 = bitcast<f32>(_e3843);
            let _e3851 = ((_e3778 * _e3836) + (((_e3784 * _e3832) - (_e3766 * _e3844)) - (_e3772 * _e3840)));
            let _e3858 = ((((_e3784 * _e3836) + (_e3766 * _e3840)) - (_e3772 * _e3844)) - (_e3778 * _e3832));
            let _e3865 = (((_e3772 * _e3832) + ((_e3784 * _e3840) - (_e3766 * _e3836))) - (_e3778 * _e3844));
            let _e3872 = ((_e3778 * _e3840) + ((_e3772 * _e3836) + ((_e3766 * _e3832) + (_e3784 * _e3844))));
            let _e3875 = dual[_e1688];
            let _e3876 = bitcast<f32>(_e3875);
            let _e3879 = dual[_e1693];
            let _e3880 = bitcast<f32>(_e3879);
            let _e3883 = dual[_e1698];
            let _e3884 = bitcast<f32>(_e3883);
            let _e3887 = dual[_e1703];
            let _e3888 = bitcast<f32>(_e3887);
            let _e3889 = -(_e3880);
            let _e3896 = ((_e3821 * _e3880) + (((_e3807 * _e3888) - (_e3828 * _e3876)) - (_e3814 * _e3884)));
            let _e3903 = ((((_e3807 * _e3884) - (_e3828 * _e3880)) + (_e3814 * _e3888)) - (_e3821 * _e3876));
            let _e3910 = ((_e3821 * _e3888) + ((_e3814 * _e3876) + ((_e3807 * _e3889) - (_e3828 * _e3884))));
            let _e3917 = ((_e3821 * _e3884) + ((_e3814 * _e3880) + ((_e3807 * _e3876) + (_e3828 * _e3888))));
            let _e3919 = (_e3917 < 0f);
            let _e3923 = select(_e3910, -(_e3910), _e3919);
            let _e3924 = select(_e3903, -(_e3903), _e3919);
            let _e3925 = select(_e3896, -(_e3896), _e3919);
            let _e3927 = length(vec3<f32>(_e3925, _e3924, _e3923));
            if (_e3927 < 0.000000001f) {
                diff_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                diff_u002e_sroa_u002e_5_u002e_0_1 = 0f;
                diff_u002e_sroa_u002e_7_u002e_0_1 = 0f;
            } else {
                let _e3939 = (atan2(_e3927, abs(_e3917)) * 2f);
                diff_u002e_sroa_u002e_0_u002e_0_1 = ((_e3925 * _e3939) / _e3927);
                diff_u002e_sroa_u002e_5_u002e_0_1 = ((_e3924 * _e3939) / _e3927);
                diff_u002e_sroa_u002e_7_u002e_0_1 = ((_e3923 * _e3939) / _e3927);
            }
            let _e3950 = diff_u002e_sroa_u002e_0_u002e_0_1;
            let _e3952 = diff_u002e_sroa_u002e_5_u002e_0_1;
            let _e3954 = diff_u002e_sroa_u002e_7_u002e_0_1;
            let _e3961 = ((_e3880 * _e3865) + (((_e3851 * _e3888) - (_e3876 * _e3872)) - (_e3858 * _e3884)));
            let _e3968 = ((((_e3884 * _e3851) - (_e3880 * _e3872)) + (_e3858 * _e3888)) - (_e3876 * _e3865));
            let _e3975 = ((_e3865 * _e3888) + ((_e3876 * _e3858) + ((_e3851 * _e3889) - (_e3884 * _e3872))));
            let _e3982 = ((_e3865 * _e3884) + ((_e3880 * _e3858) + ((_e3876 * _e3851) + (_e3872 * _e3888))));
            let _e3984 = (_e3982 < 0f);
            let _e3988 = select(_e3975, -(_e3975), _e3984);
            let _e3989 = select(_e3968, -(_e3968), _e3984);
            let _e3990 = select(_e3961, -(_e3961), _e3984);
            let _e3992 = length(vec3<f32>(_e3990, _e3989, _e3988));
            if (_e3992 < 0.000000001f) {
                diff0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                diff0_u002e_sroa_u002e_5_u002e_0_ = 0f;
                diff0_u002e_sroa_u002e_7_u002e_0_ = 0f;
            } else {
                let _e4004 = (atan2(_e3992, abs(_e3982)) * 2f);
                diff0_u002e_sroa_u002e_0_u002e_0_ = (((_e3990 * _e4004) / _e3992) * 0.99f);
                diff0_u002e_sroa_u002e_5_u002e_0_ = (((_e3989 * _e4004) / _e3992) * 0.99f);
                diff0_u002e_sroa_u002e_7_u002e_0_ = (((_e3988 * _e4004) / _e3992) * 0.99f);
            }
            let _e4021 = diff0_u002e_sroa_u002e_0_u002e_0_;
            let _e4023 = diff0_u002e_sroa_u002e_5_u002e_0_;
            let _e4025 = diff0_u002e_sroa_u002e_7_u002e_0_;
            let _e4027 = (_e14 + 23u);
            let _e4030 = storage_0_7_[_e4027];
            let _e4035 = storage_0_7_[(_e14 + 24u)];
            let _e4040 = storage_0_7_[(_e14 + 25u)];
            let _e4042 = (_e14 + 26u);
            let _e4045 = storage_0_7_[_e4042];
            let _e4050 = storage_0_7_[(_e14 + 27u)];
            let _e4055 = storage_0_7_[(_e14 + 28u)];
            let _e4056 = (_e3950 - _e4021);
            if !((abs(_e4056) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_0_u002e_0_2 = _e4030;
                pen_u002e_sroa_u002e_0_u002e_0_2 = _e4045;
            } else {
                lam_u002e_sroa_u002e_0_u002e_0_2 = (_e4030 + (_e4056 * _e4045));
                pen_u002e_sroa_u002e_0_u002e_0_2 = min((_e4045 + (abs(_e4056) * 100f)), 10000000000f);
            }
            let _e4074 = lam_u002e_sroa_u002e_0_u002e_0_2;
            let _e4076 = pen_u002e_sroa_u002e_0_u002e_0_2;
            storage_0_7_[_e4027] = _e4074;
            storage_0_7_[_e4042] = _e4076;
            let _e4081 = (_e3952 - _e4023);
            if !((abs(_e4081) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_6_u002e_0_ = _e4035;
                pen_u002e_sroa_u002e_6_u002e_0_ = _e4050;
            } else {
                lam_u002e_sroa_u002e_6_u002e_0_ = (_e4035 + (_e4081 * _e4050));
                pen_u002e_sroa_u002e_6_u002e_0_ = min((_e4050 + (abs(_e4081) * 100f)), 10000000000f);
            }
            let _e4099 = lam_u002e_sroa_u002e_6_u002e_0_;
            let _e4101 = pen_u002e_sroa_u002e_6_u002e_0_;
            storage_0_7_[(_e14 + 24u)] = _e4099;
            storage_0_7_[(_e14 + 27u)] = _e4101;
            let _e4110 = (_e3954 - _e4025);
            if !((abs(_e4110) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_10_u002e_0_ = _e4040;
                pen_u002e_sroa_u002e_10_u002e_0_ = _e4055;
            } else {
                lam_u002e_sroa_u002e_10_u002e_0_ = (_e4040 + (_e4110 * _e4055));
                pen_u002e_sroa_u002e_10_u002e_0_ = min((_e4055 + (abs(_e4110) * 100f)), 10000000000f);
            }
            let _e4128 = lam_u002e_sroa_u002e_10_u002e_0_;
            let _e4130 = pen_u002e_sroa_u002e_10_u002e_0_;
            storage_0_7_[(_e14 + 25u)] = _e4128;
            storage_0_7_[(_e14 + 28u)] = _e4130;
        }
        let _e4141 = dual[_e1708];
        switch _e4141 {
            case 2u, 3u: {
                let _e4144 = dual[_e1712];
                let _e4148 = dual[_e1717];
                let _e4152 = dual[_e1722];
                let _e4156 = dual[_e1727];
                let _e4160 = dual[_e1732];
                let _e4164 = dual[_e1737];
                axis_a_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4144);
                axis_a_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e4148);
                axis_a_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e4152);
                axis_b_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4156);
                axis_b_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e4160);
                axis_b_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e4164);
                let _e4173 = axis_a_u002e_sroa_u002e_0_u002e_0_;
                let _e4175 = axis_a_u002e_sroa_u002e_6_u002e_0_;
                let _e4177 = axis_a_u002e_sroa_u002e_7_u002e_0_;
                let _e4179 = axis_b_u002e_sroa_u002e_0_u002e_0_;
                let _e4181 = axis_b_u002e_sroa_u002e_6_u002e_0_;
                let _e4183 = axis_b_u002e_sroa_u002e_7_u002e_0_;
                let _e4186 = dual[_e1465];
                let _e4187 = bitcast<f32>(_e4186);
                let _e4190 = dual[_e1470];
                let _e4191 = bitcast<f32>(_e4190);
                let _e4194 = dual[_e1475];
                let _e4195 = bitcast<f32>(_e4194);
                let _e4198 = dual[_e1480];
                let _e4199 = bitcast<f32>(_e4198);
                let _e4204 = (((_e4177 * _e4191) - (_e4175 * _e4195)) + (_e4173 * _e4199));
                let _e4209 = (((_e4173 * _e4195) - (_e4177 * _e4187)) + (_e4175 * _e4199));
                let _e4214 = (((_e4175 * _e4187) - (_e4173 * _e4191)) + (_e4177 * _e4199));
                let _e4235 = dual[_e1550];
                let _e4236 = bitcast<f32>(_e4235);
                let _e4239 = dual[_e1555];
                let _e4240 = bitcast<f32>(_e4239);
                let _e4243 = dual[_e1560];
                let _e4244 = bitcast<f32>(_e4243);
                let _e4247 = dual[_e1565];
                let _e4248 = bitcast<f32>(_e4247);
                let _e4253 = (((_e4183 * _e4240) - (_e4181 * _e4244)) + (_e4179 * _e4248));
                let _e4258 = (((_e4179 * _e4244) - (_e4183 * _e4236)) + (_e4181 * _e4248));
                let _e4263 = (((_e4181 * _e4236) - (_e4179 * _e4240)) + (_e4183 * _e4248));
                let _e4284 = dual[_e2067];
                let _e4285 = bitcast<f32>(_e4284);
                let _e4288 = dual[_e2069];
                let _e4289 = bitcast<f32>(_e4288);
                let _e4292 = dual[_e2071];
                let _e4293 = bitcast<f32>(_e4292);
                let _e4296 = dual[_e2073];
                let _e4297 = bitcast<f32>(_e4296);
                let _e4302 = (((_e4177 * _e4289) - (_e4175 * _e4293)) + (_e4173 * _e4297));
                let _e4307 = (((_e4173 * _e4293) - (_e4177 * _e4285)) + (_e4175 * _e4297));
                let _e4312 = (((_e4175 * _e4285) - (_e4173 * _e4289)) + (_e4177 * _e4297));
                let _e4318 = (_e4173 + (((_e4289 * _e4312) - (_e4293 * _e4307)) * 2f));
                let _e4324 = (_e4175 + (((_e4293 * _e4302) - (_e4285 * _e4312)) * 2f));
                let _e4330 = (_e4177 + (((_e4285 * _e4307) - (_e4289 * _e4302)) * 2f));
                let _e4333 = dual[_e2075];
                let _e4334 = bitcast<f32>(_e4333);
                let _e4337 = dual[_e2077];
                let _e4338 = bitcast<f32>(_e4337);
                let _e4341 = dual[_e2079];
                let _e4342 = bitcast<f32>(_e4341);
                let _e4345 = dual[_e2081];
                let _e4346 = bitcast<f32>(_e4345);
                let _e4351 = (((_e4183 * _e4338) - (_e4181 * _e4342)) + (_e4179 * _e4346));
                let _e4356 = (((_e4179 * _e4342) - (_e4183 * _e4334)) + (_e4181 * _e4346));
                let _e4361 = (((_e4181 * _e4334) - (_e4179 * _e4338)) + (_e4183 * _e4346));
                let _e4382 = (abs(_e4318) < 0.9f);
                let _e4385 = select(0f, 1f, _e4382);
                let _e4388 = select(1f, 0f, _e4382);
                let _e4392 = ((_e4324 * 0f) - (_e4330 * _e4388));
                let _e4396 = ((_e4330 * _e4385) - (_e4318 * 0f));
                let _e4399 = ((_e4318 * _e4388) - (_e4324 * _e4385));
                let _e4401 = length(vec3<f32>(_e4392, _e4396, _e4399));
                if (_e4401 > 0.000000001f) {
                    t1_u002e_sroa_u002e_0_u002e_0_3 = (_e4392 / _e4401);
                    t1_u002e_sroa_u002e_6_u002e_0_1 = (_e4396 / _e4401);
                    t1_u002e_sroa_u002e_9_u002e_0_1 = (_e4399 / _e4401);
                } else {
                    t1_u002e_sroa_u002e_0_u002e_0_3 = 0f;
                    t1_u002e_sroa_u002e_6_u002e_0_1 = 0f;
                    t1_u002e_sroa_u002e_9_u002e_0_1 = 1f;
                }
                let _e4417 = t1_u002e_sroa_u002e_0_u002e_0_3;
                let _e4419 = t1_u002e_sroa_u002e_6_u002e_0_1;
                let _e4421 = t1_u002e_sroa_u002e_9_u002e_0_1;
                let _e4424 = ((_e4330 * _e4419) - (_e4324 * _e4421));
                let _e4427 = ((_e4318 * _e4421) - (_e4330 * _e4417));
                let _e4430 = ((_e4324 * _e4417) - (_e4318 * _e4419));
                let _e4432 = (_e14 + 23u);
                let _e4435 = storage_0_7_[_e4432];
                let _e4440 = storage_0_7_[(_e14 + 24u)];
                let _e4447 = (_e14 + 26u);
                let _e4450 = storage_0_7_[_e4447];
                let _e4455 = storage_0_7_[(_e14 + 27u)];
                let _e4461 = ((_e4173 + (((_e4191 * _e4214) - (_e4195 * _e4209)) * 2f)) - (_e4179 + (((_e4240 * _e4263) - (_e4244 * _e4258)) * 2f)));
                let _e4462 = ((_e4175 + (((_e4195 * _e4204) - (_e4187 * _e4214)) * 2f)) - (_e4181 + (((_e4244 * _e4253) - (_e4236 * _e4263)) * 2f)));
                let _e4463 = ((_e4177 + (((_e4187 * _e4209) - (_e4191 * _e4204)) * 2f)) - (_e4183 + (((_e4236 * _e4258) - (_e4240 * _e4253)) * 2f)));
                let _e4464 = (_e4318 - (_e4179 + (((_e4338 * _e4361) - (_e4342 * _e4356)) * 2f)));
                let _e4465 = (_e4324 - (_e4181 + (((_e4342 * _e4351) - (_e4334 * _e4361)) * 2f)));
                let _e4466 = (_e4330 - (_e4183 + (((_e4334 * _e4356) - (_e4338 * _e4351)) * 2f)));
                let _e4475 = (dot(vec3<f32>(_e4417, _e4419, _e4421), vec3<f32>(_e4461, _e4462, _e4463)) - (dot(vec3<f32>(_e4417, _e4419, _e4421), vec3<f32>(_e4464, _e4465, _e4466)) * 0.99f));
                if !((abs(_e4475) >= 0.0000001f)) {
                    lam_u002e_sroa_u002e_0_u002e_0_3 = _e4435;
                    pen_u002e_sroa_u002e_0_u002e_0_3 = _e4450;
                } else {
                    lam_u002e_sroa_u002e_0_u002e_0_3 = ((_e4475 * _e4450) + _e4435);
                    pen_u002e_sroa_u002e_0_u002e_0_3 = min((_e4450 + (abs(_e4475) * 100f)), 10000000000f);
                }
                let _e4493 = lam_u002e_sroa_u002e_0_u002e_0_3;
                let _e4495 = pen_u002e_sroa_u002e_0_u002e_0_3;
                storage_0_7_[_e4432] = _e4493;
                storage_0_7_[_e4447] = _e4495;
                let _e4508 = (dot(vec3<f32>(_e4424, _e4427, _e4430), vec3<f32>(_e4461, _e4462, _e4463)) - (dot(vec3<f32>(_e4424, _e4427, _e4430), vec3<f32>(_e4464, _e4465, _e4466)) * 0.99f));
                if !((abs(_e4508) >= 0.0000001f)) {
                    lam_u002e_sroa_u002e_6_u002e_0_1 = _e4440;
                    pen_u002e_sroa_u002e_6_u002e_0_1 = _e4455;
                } else {
                    lam_u002e_sroa_u002e_6_u002e_0_1 = ((_e4508 * _e4455) + _e4440);
                    pen_u002e_sroa_u002e_6_u002e_0_1 = min((_e4455 + (abs(_e4508) * 100f)), 10000000000f);
                }
                let _e4526 = lam_u002e_sroa_u002e_6_u002e_0_1;
                let _e4528 = pen_u002e_sroa_u002e_6_u002e_0_1;
                storage_0_7_[(_e14 + 24u)] = _e4526;
                storage_0_7_[(_e14 + 27u)] = _e4528;
            }
            case 8u: {
                let _e4539 = dual[_e1786];
                let _e4543 = dual[_e1791];
                let _e4547 = dual[_e1796];
                let _e4551 = dual[_e1801];
                let _e4555 = dual[_e1806];
                let _e4559 = dual[_e1811];
                axis_a_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4539);
                axis_a_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e4543);
                axis_a_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e4547);
                axis_b_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4551);
                axis_b_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e4555);
                axis_b_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e4559);
                let _e4568 = axis_a_u002e_sroa_u002e_0_u002e_0_;
                let _e4570 = axis_a_u002e_sroa_u002e_6_u002e_0_;
                let _e4572 = axis_a_u002e_sroa_u002e_7_u002e_0_;
                let _e4574 = axis_b_u002e_sroa_u002e_0_u002e_0_;
                let _e4576 = axis_b_u002e_sroa_u002e_6_u002e_0_;
                let _e4578 = axis_b_u002e_sroa_u002e_7_u002e_0_;
                let _e4581 = dual[_e1465];
                let _e4582 = bitcast<f32>(_e4581);
                let _e4585 = dual[_e1470];
                let _e4586 = bitcast<f32>(_e4585);
                let _e4589 = dual[_e1475];
                let _e4590 = bitcast<f32>(_e4589);
                let _e4593 = dual[_e1480];
                let _e4594 = bitcast<f32>(_e4593);
                let _e4599 = (((_e4572 * _e4586) - (_e4570 * _e4590)) + (_e4568 * _e4594));
                let _e4604 = (((_e4568 * _e4590) - (_e4572 * _e4582)) + (_e4570 * _e4594));
                let _e4609 = (((_e4570 * _e4582) - (_e4568 * _e4586)) + (_e4572 * _e4594));
                let _e4630 = dual[_e1550];
                let _e4631 = bitcast<f32>(_e4630);
                let _e4634 = dual[_e1555];
                let _e4635 = bitcast<f32>(_e4634);
                let _e4638 = dual[_e1560];
                let _e4639 = bitcast<f32>(_e4638);
                let _e4642 = dual[_e1565];
                let _e4643 = bitcast<f32>(_e4642);
                let _e4648 = (((_e4578 * _e4635) - (_e4576 * _e4639)) + (_e4574 * _e4643));
                let _e4653 = (((_e4574 * _e4639) - (_e4578 * _e4631)) + (_e4576 * _e4643));
                let _e4658 = (((_e4576 * _e4631) - (_e4574 * _e4635)) + (_e4578 * _e4643));
                let _e4679 = dual[_e2067];
                let _e4680 = bitcast<f32>(_e4679);
                let _e4683 = dual[_e2069];
                let _e4684 = bitcast<f32>(_e4683);
                let _e4687 = dual[_e2071];
                let _e4688 = bitcast<f32>(_e4687);
                let _e4691 = dual[_e2073];
                let _e4692 = bitcast<f32>(_e4691);
                let _e4697 = (((_e4572 * _e4684) - (_e4570 * _e4688)) + (_e4568 * _e4692));
                let _e4702 = (((_e4568 * _e4688) - (_e4572 * _e4680)) + (_e4570 * _e4692));
                let _e4707 = (((_e4570 * _e4680) - (_e4568 * _e4684)) + (_e4572 * _e4692));
                let _e4713 = (_e4568 + (((_e4684 * _e4707) - (_e4688 * _e4702)) * 2f));
                let _e4719 = (_e4570 + (((_e4688 * _e4697) - (_e4680 * _e4707)) * 2f));
                let _e4725 = (_e4572 + (((_e4680 * _e4702) - (_e4684 * _e4697)) * 2f));
                let _e4728 = dual[_e2075];
                let _e4729 = bitcast<f32>(_e4728);
                let _e4732 = dual[_e2077];
                let _e4733 = bitcast<f32>(_e4732);
                let _e4736 = dual[_e2079];
                let _e4737 = bitcast<f32>(_e4736);
                let _e4740 = dual[_e2081];
                let _e4741 = bitcast<f32>(_e4740);
                let _e4746 = (((_e4578 * _e4733) - (_e4576 * _e4737)) + (_e4574 * _e4741));
                let _e4751 = (((_e4574 * _e4737) - (_e4578 * _e4729)) + (_e4576 * _e4741));
                let _e4756 = (((_e4576 * _e4729) - (_e4574 * _e4733)) + (_e4578 * _e4741));
                let _e4777 = (abs(_e4713) < 0.9f);
                let _e4780 = select(0f, 1f, _e4777);
                let _e4783 = select(1f, 0f, _e4777);
                let _e4787 = ((_e4719 * 0f) - (_e4725 * _e4783));
                let _e4791 = ((_e4725 * _e4780) - (_e4713 * 0f));
                let _e4794 = ((_e4713 * _e4783) - (_e4719 * _e4780));
                let _e4796 = length(vec3<f32>(_e4787, _e4791, _e4794));
                if (_e4796 > 0.000000001f) {
                    t1_u002e_sroa_u002e_0_u002e_0_3 = (_e4787 / _e4796);
                    t1_u002e_sroa_u002e_6_u002e_0_1 = (_e4791 / _e4796);
                    t1_u002e_sroa_u002e_9_u002e_0_1 = (_e4794 / _e4796);
                } else {
                    t1_u002e_sroa_u002e_0_u002e_0_3 = 0f;
                    t1_u002e_sroa_u002e_6_u002e_0_1 = 0f;
                    t1_u002e_sroa_u002e_9_u002e_0_1 = 1f;
                }
                let _e4812 = t1_u002e_sroa_u002e_0_u002e_0_3;
                let _e4814 = t1_u002e_sroa_u002e_6_u002e_0_1;
                let _e4816 = t1_u002e_sroa_u002e_9_u002e_0_1;
                let _e4819 = ((_e4725 * _e4814) - (_e4719 * _e4816));
                let _e4822 = ((_e4713 * _e4816) - (_e4725 * _e4812));
                let _e4825 = ((_e4719 * _e4812) - (_e4713 * _e4814));
                let _e4827 = (_e14 + 23u);
                let _e4830 = storage_0_7_[_e4827];
                let _e4835 = storage_0_7_[(_e14 + 24u)];
                let _e4842 = (_e14 + 26u);
                let _e4845 = storage_0_7_[_e4842];
                let _e4850 = storage_0_7_[(_e14 + 27u)];
                let _e4856 = ((_e4568 + (((_e4586 * _e4609) - (_e4590 * _e4604)) * 2f)) - (_e4574 + (((_e4635 * _e4658) - (_e4639 * _e4653)) * 2f)));
                let _e4857 = ((_e4570 + (((_e4590 * _e4599) - (_e4582 * _e4609)) * 2f)) - (_e4576 + (((_e4639 * _e4648) - (_e4631 * _e4658)) * 2f)));
                let _e4858 = ((_e4572 + (((_e4582 * _e4604) - (_e4586 * _e4599)) * 2f)) - (_e4578 + (((_e4631 * _e4653) - (_e4635 * _e4648)) * 2f)));
                let _e4859 = (_e4713 - (_e4574 + (((_e4733 * _e4756) - (_e4737 * _e4751)) * 2f)));
                let _e4860 = (_e4719 - (_e4576 + (((_e4737 * _e4746) - (_e4729 * _e4756)) * 2f)));
                let _e4861 = (_e4725 - (_e4578 + (((_e4729 * _e4751) - (_e4733 * _e4746)) * 2f)));
                let _e4870 = (dot(vec3<f32>(_e4812, _e4814, _e4816), vec3<f32>(_e4856, _e4857, _e4858)) - (dot(vec3<f32>(_e4812, _e4814, _e4816), vec3<f32>(_e4859, _e4860, _e4861)) * 0.99f));
                if !((abs(_e4870) >= 0.0000001f)) {
                    lam_u002e_sroa_u002e_0_u002e_0_3 = _e4830;
                    pen_u002e_sroa_u002e_0_u002e_0_3 = _e4845;
                } else {
                    lam_u002e_sroa_u002e_0_u002e_0_3 = ((_e4870 * _e4845) + _e4830);
                    pen_u002e_sroa_u002e_0_u002e_0_3 = min((_e4845 + (abs(_e4870) * 100f)), 10000000000f);
                }
                let _e4888 = lam_u002e_sroa_u002e_0_u002e_0_3;
                let _e4890 = pen_u002e_sroa_u002e_0_u002e_0_3;
                storage_0_7_[_e4827] = _e4888;
                storage_0_7_[_e4842] = _e4890;
                let _e4903 = (dot(vec3<f32>(_e4819, _e4822, _e4825), vec3<f32>(_e4856, _e4857, _e4858)) - (dot(vec3<f32>(_e4819, _e4822, _e4825), vec3<f32>(_e4859, _e4860, _e4861)) * 0.99f));
                if !((abs(_e4903) >= 0.0000001f)) {
                    lam_u002e_sroa_u002e_6_u002e_0_1 = _e4835;
                    pen_u002e_sroa_u002e_6_u002e_0_1 = _e4850;
                } else {
                    lam_u002e_sroa_u002e_6_u002e_0_1 = ((_e4903 * _e4850) + _e4835);
                    pen_u002e_sroa_u002e_6_u002e_0_1 = min((_e4850 + (abs(_e4903) * 100f)), 10000000000f);
                }
                let _e4921 = lam_u002e_sroa_u002e_6_u002e_0_1;
                let _e4923 = pen_u002e_sroa_u002e_6_u002e_0_1;
                storage_0_7_[(_e14 + 24u)] = _e4921;
                storage_0_7_[(_e14 + 27u)] = _e4923;
            }
            default: {
            }
        }
        let _e4934 = dual[_e1747];
        let _e4938 = dual[_e1752];
        if !((bitcast<f32>(_e4934) <= bitcast<f32>(_e4938))) {
        } else {
            let _e4944 = dual[_e1708];
            switch _e4944 {
                case 2u: {
                    let _e4947 = dual[_e1465];
                    let _e4948 = bitcast<f32>(_e4947);
                    let _e4951 = dual[_e1470];
                    let _e4952 = bitcast<f32>(_e4951);
                    let _e4955 = dual[_e1475];
                    let _e4956 = bitcast<f32>(_e4955);
                    let _e4959 = dual[_e1480];
                    let _e4960 = bitcast<f32>(_e4959);
                    let _e4963 = dual[_e1550];
                    let _e4964 = bitcast<f32>(_e4963);
                    let _e4967 = dual[_e1555];
                    let _e4968 = bitcast<f32>(_e4967);
                    let _e4971 = dual[_e1560];
                    let _e4972 = bitcast<f32>(_e4971);
                    let _e4975 = dual[_e1565];
                    let _e4976 = bitcast<f32>(_e4975);
                    let _e4979 = dual[_e1712];
                    let _e4980 = bitcast<f32>(_e4979);
                    let _e4983 = dual[_e1717];
                    let _e4984 = bitcast<f32>(_e4983);
                    let _e4987 = dual[_e1722];
                    let _e4988 = bitcast<f32>(_e4987);
                    let _e5022 = (atan2(dot(vec3<f32>(((_e4956 * _e4968) + (((_e4960 * _e4964) - (_e4948 * _e4976)) - (_e4952 * _e4972))), ((((_e4960 * _e4968) + (_e4948 * _e4972)) - (_e4952 * _e4976)) - (_e4956 * _e4964)), (((_e4952 * _e4964) + ((_e4960 * _e4972) - (_e4948 * _e4968))) - (_e4956 * _e4976))), vec3<f32>(_e4980, _e4984, _e4988)), ((_e4956 * _e4972) + ((_e4952 * _e4968) + ((_e4948 * _e4964) + (_e4960 * _e4976))))) * 2f);
                    let _e5033 = dual[_e1742];
                    let _e5034 = bitcast<f32>(_e5033);
                    let _e5035 = ((_e5022 - (floor(((_e5022 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e5034);
                    let _e5043 = (_e5035 - (floor(((_e5035 + 3.1415927f) / 6.2831855f)) * 6.2831855f));
                    let _e5046 = dual[_e1747];
                    let _e5047 = bitcast<f32>(_e5046);
                    let _e5050 = dual[_e1752];
                    let _e5051 = bitcast<f32>(_e5050);
                    let _e5054 = dual[_e1757];
                    let _e5055 = bitcast<f32>(_e5054);
                    let _e5059 = !((_e5043 <= (_e5047 + 0.005f)));
                    let _e5063 = !((_e5043 >= (_e5051 + -0.005f)));
                    if (_e5059 & _e5063) {
                        if (_e5055 < 0f) {
                            state_u002e_sroa_u002e_0_u002e_0_2 = 1u;
                        } else {
                            state_u002e_sroa_u002e_0_u002e_0_2 = select(0u, 2u, (_e5055 > 0f));
                        }
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_2 = select(1u, select(2u, 0u, _e5063), _e5059);
                    }
                    let _e5082 = state_u002e_sroa_u002e_0_u002e_0_2;
                    if (_e5082 == 0u) {
                        storage_0_7_[_e1268] = 0f;
                    } else {
                        let _e5089 = (_e5082 == 1u);
                        let _e5092 = dual[_e2067];
                        let _e5093 = bitcast<f32>(_e5092);
                        let _e5096 = dual[_e2069];
                        let _e5097 = bitcast<f32>(_e5096);
                        let _e5100 = dual[_e2071];
                        let _e5101 = bitcast<f32>(_e5100);
                        let _e5104 = dual[_e2073];
                        let _e5105 = bitcast<f32>(_e5104);
                        let _e5108 = dual[_e2075];
                        let _e5109 = bitcast<f32>(_e5108);
                        let _e5112 = dual[_e2077];
                        let _e5113 = bitcast<f32>(_e5112);
                        let _e5116 = dual[_e2079];
                        let _e5117 = bitcast<f32>(_e5116);
                        let _e5120 = dual[_e2081];
                        let _e5121 = bitcast<f32>(_e5120);
                        let _e5155 = (atan2(dot(vec3<f32>(((_e5101 * _e5113) + (((_e5105 * _e5109) - (_e5093 * _e5121)) - (_e5097 * _e5117))), ((((_e5105 * _e5113) + (_e5093 * _e5117)) - (_e5097 * _e5121)) - (_e5101 * _e5109)), (((_e5097 * _e5109) + ((_e5105 * _e5117) - (_e5093 * _e5113))) - (_e5101 * _e5121))), vec3<f32>(_e4980, _e4984, _e4988)), ((_e5101 * _e5117) + ((_e5097 * _e5113) + ((_e5093 * _e5109) + (_e5105 * _e5121))))) * 2f);
                        let _e5164 = ((_e5155 - (floor(((_e5155 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e5034);
                        let _e5173 = select(_e5051, _e5047, _e5089);
                        let _e5174 = ((_e5164 - (floor(((_e5164 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e5173);
                        if _e5089 {
                            violation_u002e_sroa_u002e_0_u002e_0_2 = min(_e5174, 0f);
                        } else {
                            violation_u002e_sroa_u002e_0_u002e_0_2 = max(_e5174, 0f);
                        }
                        let _e5182 = violation_u002e_sroa_u002e_0_u002e_0_2;
                        let _e5186 = ((_e5043 - _e5173) - (_e5182 * 0.99f));
                        if !((abs(_e5186) >= 0.0000001f)) {
                        } else {
                            let _e5192 = (_e14 + 28u);
                            let _e5195 = storage_0_7_[_e5192];
                            let _e5197 = (_e5055 + (_e5186 * _e5195));
                            if _e5089 {
                                dual_u002e_sroa_u002e_0_u002e_0_ = min(_e5197, 0f);
                            } else {
                                dual_u002e_sroa_u002e_0_u002e_0_ = max(_e5197, 0f);
                            }
                            let _e5205 = dual_u002e_sroa_u002e_0_u002e_0_;
                            storage_0_7_[_e1268] = _e5205;
                            storage_0_7_[_e5192] = min((_e5195 + (abs(_e5186) * 100f)), 10000f);
                        }
                    }
                }
                case 3u: {
                    let _e5218 = dual[_e1465];
                    let _e5219 = bitcast<f32>(_e5218);
                    let _e5222 = dual[_e1470];
                    let _e5223 = bitcast<f32>(_e5222);
                    let _e5226 = dual[_e1475];
                    let _e5227 = bitcast<f32>(_e5226);
                    let _e5230 = dual[_e1480];
                    let _e5231 = bitcast<f32>(_e5230);
                    let _e5234 = dual[_e1712];
                    let _e5235 = bitcast<f32>(_e5234);
                    let _e5238 = dual[_e1717];
                    let _e5239 = bitcast<f32>(_e5238);
                    let _e5242 = dual[_e1722];
                    let _e5243 = bitcast<f32>(_e5242);
                    let _e5248 = ((_e5231 * _e5235) + ((_e5223 * _e5243) - (_e5227 * _e5239)));
                    let _e5253 = ((_e5231 * _e5239) + ((_e5227 * _e5235) - (_e5219 * _e5243)));
                    let _e5258 = (((_e5219 * _e5239) - (_e5223 * _e5235)) + (_e5231 * _e5243));
                    let _e5264 = (_e5235 + (((_e5223 * _e5258) - (_e5227 * _e5253)) * 2f));
                    let _e5270 = (_e5239 + (((_e5227 * _e5248) - (_e5219 * _e5258)) * 2f));
                    let _e5276 = (_e5243 + (((_e5219 * _e5253) - (_e5223 * _e5248)) * 2f));
                    let _e5278 = length(vec3<f32>(_e5264, _e5270, _e5276));
                    if (_e5278 > 0.000000001f) {
                        wa_u002e_sroa_u002e_0_u002e_0_ = (_e5264 / _e5278);
                        wa_u002e_sroa_u002e_6_u002e_0_ = (_e5270 / _e5278);
                        wa_u002e_sroa_u002e_8_u002e_0_ = (_e5276 / _e5278);
                    } else {
                        wa_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        wa_u002e_sroa_u002e_6_u002e_0_ = 0f;
                        wa_u002e_sroa_u002e_8_u002e_0_ = 1f;
                    }
                    let _e5294 = wa_u002e_sroa_u002e_0_u002e_0_;
                    let _e5296 = wa_u002e_sroa_u002e_6_u002e_0_;
                    let _e5298 = wa_u002e_sroa_u002e_8_u002e_0_;
                    let _e5301 = dual[_e1465];
                    let _e5302 = bitcast<f32>(_e5301);
                    let _e5305 = dual[_e1470];
                    let _e5306 = bitcast<f32>(_e5305);
                    let _e5309 = dual[_e1475];
                    let _e5310 = bitcast<f32>(_e5309);
                    let _e5313 = dual[_e1480];
                    let _e5314 = bitcast<f32>(_e5313);
                    let _e5317 = dual[_e1643];
                    let _e5318 = bitcast<f32>(_e5317);
                    let _e5321 = dual[_e1648];
                    let _e5322 = bitcast<f32>(_e5321);
                    let _e5325 = dual[_e1653];
                    let _e5326 = bitcast<f32>(_e5325);
                    let _e5331 = ((_e5314 * _e5318) + ((_e5306 * _e5326) - (_e5310 * _e5322)));
                    let _e5336 = ((_e5314 * _e5322) + ((_e5310 * _e5318) - (_e5302 * _e5326)));
                    let _e5341 = (((_e5302 * _e5322) - (_e5306 * _e5318)) + (_e5314 * _e5326));
                    let _e5362 = dual[_e1550];
                    let _e5363 = bitcast<f32>(_e5362);
                    let _e5366 = dual[_e1555];
                    let _e5367 = bitcast<f32>(_e5366);
                    let _e5370 = dual[_e1560];
                    let _e5371 = bitcast<f32>(_e5370);
                    let _e5374 = dual[_e1565];
                    let _e5375 = bitcast<f32>(_e5374);
                    let _e5378 = dual[_e1658];
                    let _e5379 = bitcast<f32>(_e5378);
                    let _e5382 = dual[_e1663];
                    let _e5383 = bitcast<f32>(_e5382);
                    let _e5386 = dual[_e1668];
                    let _e5387 = bitcast<f32>(_e5386);
                    let _e5392 = ((_e5375 * _e5379) + ((_e5367 * _e5387) - (_e5371 * _e5383)));
                    let _e5397 = ((_e5375 * _e5383) + ((_e5371 * _e5379) - (_e5363 * _e5387)));
                    let _e5402 = (((_e5363 * _e5383) - (_e5367 * _e5379)) + (_e5375 * _e5387));
                    let _e5425 = dual[(0u + 53u)];
                    let _e5432 = dual[(0u + 36u)];
                    let _e5440 = dual[(0u + 54u)];
                    let _e5447 = dual[(0u + 37u)];
                    let _e5455 = dual[(0u + 55u)];
                    let _e5462 = dual[(0u + 38u)];
                    let _e5471 = dual[_e1742];
                    let _e5472 = bitcast<f32>(_e5471);
                    let _e5473 = (dot(vec3<f32>(_e5294, _e5296, _e5298), vec3<f32>((((bitcast<f32>(_e5425) + (_e5379 + (((_e5367 * _e5402) - (_e5371 * _e5397)) * 2f))) - bitcast<f32>(_e5432)) - (_e5318 + (((_e5306 * _e5341) - (_e5310 * _e5336)) * 2f))), (((bitcast<f32>(_e5440) + (_e5383 + (((_e5371 * _e5392) - (_e5363 * _e5402)) * 2f))) - bitcast<f32>(_e5447)) - (_e5322 + (((_e5310 * _e5331) - (_e5302 * _e5341)) * 2f))), (((bitcast<f32>(_e5455) + (_e5387 + (((_e5363 * _e5397) - (_e5367 * _e5392)) * 2f))) - bitcast<f32>(_e5462)) - (_e5326 + (((_e5302 * _e5336) - (_e5306 * _e5331)) * 2f))))) - _e5472);
                    let _e5476 = dual[_e1747];
                    let _e5477 = bitcast<f32>(_e5476);
                    let _e5480 = dual[_e1752];
                    let _e5481 = bitcast<f32>(_e5480);
                    let _e5484 = dual[_e1757];
                    let _e5485 = bitcast<f32>(_e5484);
                    let _e5489 = !((_e5473 <= (_e5477 + 0.002f)));
                    let _e5493 = !((_e5473 >= (_e5481 + -0.002f)));
                    if (_e5489 & _e5493) {
                        if (_e5485 < 0f) {
                            state_u002e_sroa_u002e_0_u002e_0_ = 1u;
                        } else {
                            state_u002e_sroa_u002e_0_u002e_0_ = select(0u, 2u, (_e5485 > 0f));
                        }
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_ = select(1u, select(2u, 0u, _e5493), _e5489);
                    }
                    let _e5512 = state_u002e_sroa_u002e_0_u002e_0_;
                    if (_e5512 == 0u) {
                        storage_0_7_[_e1268] = 0f;
                    } else {
                        let _e5519 = (_e5512 == 1u);
                        let _e5522 = dual[_e2067];
                        let _e5523 = bitcast<f32>(_e5522);
                        let _e5526 = dual[_e2069];
                        let _e5527 = bitcast<f32>(_e5526);
                        let _e5530 = dual[_e2071];
                        let _e5531 = bitcast<f32>(_e5530);
                        let _e5534 = dual[_e2073];
                        let _e5535 = bitcast<f32>(_e5534);
                        let _e5538 = dual[_e1712];
                        let _e5539 = bitcast<f32>(_e5538);
                        let _e5542 = dual[_e1717];
                        let _e5543 = bitcast<f32>(_e5542);
                        let _e5546 = dual[_e1722];
                        let _e5547 = bitcast<f32>(_e5546);
                        let _e5552 = ((_e5535 * _e5539) + ((_e5527 * _e5547) - (_e5531 * _e5543)));
                        let _e5557 = ((_e5535 * _e5543) + ((_e5531 * _e5539) - (_e5523 * _e5547)));
                        let _e5562 = (((_e5523 * _e5543) - (_e5527 * _e5539)) + (_e5535 * _e5547));
                        let _e5568 = (_e5539 + (((_e5527 * _e5562) - (_e5531 * _e5557)) * 2f));
                        let _e5574 = (_e5543 + (((_e5531 * _e5552) - (_e5523 * _e5562)) * 2f));
                        let _e5580 = (_e5547 + (((_e5523 * _e5557) - (_e5527 * _e5552)) * 2f));
                        let _e5582 = length(vec3<f32>(_e5568, _e5574, _e5580));
                        if (_e5582 > 0.000000001f) {
                            axis0_u002e_sroa_u002e_0_u002e_0_1 = (_e5568 / _e5582);
                            axis0_u002e_sroa_u002e_5_u002e_0_1 = (_e5574 / _e5582);
                            axis0_u002e_sroa_u002e_7_u002e_0_1 = (_e5580 / _e5582);
                        } else {
                            axis0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                            axis0_u002e_sroa_u002e_5_u002e_0_1 = 0f;
                            axis0_u002e_sroa_u002e_7_u002e_0_1 = 1f;
                        }
                        let _e5598 = axis0_u002e_sroa_u002e_0_u002e_0_1;
                        let _e5600 = axis0_u002e_sroa_u002e_5_u002e_0_1;
                        let _e5602 = axis0_u002e_sroa_u002e_7_u002e_0_1;
                        let _e5605 = dual[_e2067];
                        let _e5606 = bitcast<f32>(_e5605);
                        let _e5609 = dual[_e2069];
                        let _e5610 = bitcast<f32>(_e5609);
                        let _e5613 = dual[_e2071];
                        let _e5614 = bitcast<f32>(_e5613);
                        let _e5617 = dual[_e2073];
                        let _e5618 = bitcast<f32>(_e5617);
                        let _e5623 = (((_e5326 * _e5610) - (_e5322 * _e5614)) + (_e5318 * _e5618));
                        let _e5628 = (((_e5318 * _e5614) - (_e5326 * _e5606)) + (_e5322 * _e5618));
                        let _e5633 = (((_e5322 * _e5606) - (_e5318 * _e5610)) + (_e5326 * _e5618));
                        let _e5654 = dual[_e2075];
                        let _e5655 = bitcast<f32>(_e5654);
                        let _e5658 = dual[_e2077];
                        let _e5659 = bitcast<f32>(_e5658);
                        let _e5662 = dual[_e2079];
                        let _e5663 = bitcast<f32>(_e5662);
                        let _e5666 = dual[_e2081];
                        let _e5667 = bitcast<f32>(_e5666);
                        let _e5672 = (((_e5387 * _e5659) - (_e5383 * _e5663)) + (_e5379 * _e5667));
                        let _e5677 = (((_e5379 * _e5663) - (_e5387 * _e5655)) + (_e5383 * _e5667));
                        let _e5682 = (((_e5383 * _e5655) - (_e5379 * _e5659)) + (_e5387 * _e5667));
                        let _e5705 = dual[(0u + 56u)];
                        let _e5712 = dual[(0u + 39u)];
                        let _e5720 = dual[(0u + 57u)];
                        let _e5727 = dual[(0u + 40u)];
                        let _e5735 = dual[(0u + 58u)];
                        let _e5742 = dual[(0u + 41u)];
                        let _e5750 = select(_e5481, _e5477, _e5519);
                        let _e5751 = ((dot(vec3<f32>(_e5598, _e5600, _e5602), vec3<f32>((((bitcast<f32>(_e5705) + (_e5379 + (((_e5659 * _e5682) - (_e5663 * _e5677)) * 2f))) - bitcast<f32>(_e5712)) - (_e5318 + (((_e5610 * _e5633) - (_e5614 * _e5628)) * 2f))), (((bitcast<f32>(_e5720) + (_e5383 + (((_e5663 * _e5672) - (_e5655 * _e5682)) * 2f))) - bitcast<f32>(_e5727)) - (_e5322 + (((_e5614 * _e5623) - (_e5606 * _e5633)) * 2f))), (((bitcast<f32>(_e5735) + (_e5387 + (((_e5655 * _e5677) - (_e5659 * _e5672)) * 2f))) - bitcast<f32>(_e5742)) - (_e5326 + (((_e5606 * _e5628) - (_e5610 * _e5623)) * 2f))))) - _e5472) - _e5750);
                        if _e5519 {
                            violation_u002e_sroa_u002e_0_u002e_0_ = min(_e5751, 0f);
                        } else {
                            violation_u002e_sroa_u002e_0_u002e_0_ = max(_e5751, 0f);
                        }
                        let _e5759 = violation_u002e_sroa_u002e_0_u002e_0_;
                        let _e5763 = ((_e5473 - _e5750) - (_e5759 * 0.99f));
                        if !((abs(_e5763) >= 0.0000001f)) {
                        } else {
                            let _e5769 = (_e14 + 22u);
                            let _e5772 = storage_0_7_[_e5769];
                            let _e5774 = (_e5485 + (_e5763 * _e5772));
                            if _e5519 {
                                dual2_u002e_sroa_u002e_0_u002e_0_ = min(_e5774, 0f);
                            } else {
                                dual2_u002e_sroa_u002e_0_u002e_0_ = max(_e5774, 0f);
                            }
                            let _e5782 = dual2_u002e_sroa_u002e_0_u002e_0_;
                            storage_0_7_[_e1268] = _e5782;
                            storage_0_7_[_e5769] = min((_e5772 + (abs(_e5763) * 10000f)), 10000f);
                        }
                    }
                }
                default: {
                }
            }
        }
        let _e5795 = dual[_e1708];
        if (_e5795 == 9u) {
        } else {
            return;
        }
        let _e5800 = storage_0_7_[_e2523];
        let _e5803 = storage_0_7_[_e2528];
        let _e5806 = storage_0_7_[_e2533];
        lam[0u] = bitcast<u32>(_e5800);
        lam[(0u + 1u)] = bitcast<u32>(_e5803);
        lam[(0u + 2u)] = bitcast<u32>(_e5806);
        let _e5822 = storage_0_7_[_e2551];
        let _e5825 = storage_0_7_[_e2556];
        let _e5828 = storage_0_7_[_e2561];
        pen[0u] = bitcast<u32>(_e5822);
        pen[(0u + 1u)] = bitcast<u32>(_e5825);
        pen[(0u + 2u)] = bitcast<u32>(_e5828);
        let _e5850 = dual[(0u + 53u)];
        let _e5856 = dual[(0u + 36u)];
        let _e5862 = dual[(0u + 54u)];
        let _e5868 = dual[(0u + 37u)];
        let _e5874 = dual[(0u + 55u)];
        let _e5880 = dual[(0u + 38u)];
        let _e5886 = dual[(0u + 56u)];
        let _e5892 = dual[(0u + 39u)];
        let _e5898 = dual[(0u + 57u)];
        let _e5904 = dual[(0u + 40u)];
        let _e5910 = dual[(0u + 58u)];
        let _e5916 = dual[(0u + 41u)];
        sroa_u002e_0_u002e_0_ = 0u;
        loop {
            let _e5921 = sroa_u002e_0_u002e_0_;
            e[0u] = 0u;
            e[(0u + 1u)] = 0u;
            e[(0u + 2u)] = 0u;
            e[(0u + _e5921)] = bitcast<u32>(1f);
            let _e5940 = dual[_e1465];
            let _e5941 = bitcast<f32>(_e5940);
            let _e5944 = dual[_e1470];
            let _e5945 = bitcast<f32>(_e5944);
            let _e5948 = dual[_e1475];
            let _e5949 = bitcast<f32>(_e5948);
            let _e5952 = dual[_e1480];
            let _e5953 = bitcast<f32>(_e5952);
            let _e5956 = e[0u];
            let _e5957 = bitcast<f32>(_e5956);
            let _e5960 = e[(0u + 1u)];
            let _e5961 = bitcast<f32>(_e5960);
            let _e5964 = e[(0u + 2u)];
            let _e5965 = bitcast<f32>(_e5964);
            let _e5970 = ((_e5953 * _e5957) + ((_e5945 * _e5965) - (_e5949 * _e5961)));
            let _e5975 = ((_e5953 * _e5961) + ((_e5949 * _e5957) - (_e5941 * _e5965)));
            let _e5980 = (((_e5941 * _e5961) - (_e5945 * _e5957)) + (_e5953 * _e5965));
            let _e5986 = (_e5957 + (((_e5945 * _e5980) - (_e5949 * _e5975)) * 2f));
            let _e5992 = (_e5961 + (((_e5949 * _e5970) - (_e5941 * _e5980)) * 2f));
            let _e5998 = (_e5965 + (((_e5941 * _e5975) - (_e5945 * _e5970)) * 2f));
            let _e6000 = length(vec3<f32>(_e5986, _e5992, _e5998));
            if (_e6000 > 0.000000001f) {
                dir_u002e_sroa_u002e_0_u002e_0_ = (_e5986 / _e6000);
                dir_u002e_sroa_u002e_5_u002e_0_ = (_e5992 / _e6000);
                dir_u002e_sroa_u002e_7_u002e_0_ = (_e5998 / _e6000);
            } else {
                dir_u002e_sroa_u002e_0_u002e_0_ = _e5957;
                dir_u002e_sroa_u002e_5_u002e_0_ = _e5961;
                dir_u002e_sroa_u002e_7_u002e_0_ = _e5965;
            }
            let _e6013 = dir_u002e_sroa_u002e_0_u002e_0_;
            let _e6015 = dir_u002e_sroa_u002e_5_u002e_0_;
            let _e6017 = dir_u002e_sroa_u002e_7_u002e_0_;
            let _e6020 = dual[_e1643];
            let _e6021 = bitcast<f32>(_e6020);
            let _e6024 = dual[_e1648];
            let _e6025 = bitcast<f32>(_e6024);
            let _e6028 = dual[_e1653];
            let _e6029 = bitcast<f32>(_e6028);
            let _e6034 = ((_e5953 * _e6021) + ((_e5945 * _e6029) - (_e5949 * _e6025)));
            let _e6039 = ((_e5953 * _e6025) + ((_e5949 * _e6021) - (_e5941 * _e6029)));
            let _e6044 = (((_e5941 * _e6025) - (_e5945 * _e6021)) + (_e5953 * _e6029));
            let _e6065 = dual[_e1550];
            let _e6066 = bitcast<f32>(_e6065);
            let _e6069 = dual[_e1555];
            let _e6070 = bitcast<f32>(_e6069);
            let _e6073 = dual[_e1560];
            let _e6074 = bitcast<f32>(_e6073);
            let _e6077 = dual[_e1565];
            let _e6078 = bitcast<f32>(_e6077);
            let _e6081 = dual[_e1658];
            let _e6082 = bitcast<f32>(_e6081);
            let _e6085 = dual[_e1663];
            let _e6086 = bitcast<f32>(_e6085);
            let _e6089 = dual[_e1668];
            let _e6090 = bitcast<f32>(_e6089);
            let _e6095 = ((_e6078 * _e6082) + ((_e6070 * _e6090) - (_e6074 * _e6086)));
            let _e6100 = ((_e6078 * _e6086) + ((_e6074 * _e6082) - (_e6066 * _e6090)));
            let _e6105 = (((_e6066 * _e6086) - (_e6070 * _e6082)) + (_e6078 * _e6090));
            let _e6126 = dual[_e1673];
            let _e6127 = bitcast<f32>(_e6126);
            let _e6130 = dual[_e1678];
            let _e6131 = bitcast<f32>(_e6130);
            let _e6134 = dual[_e1683];
            let _e6135 = bitcast<f32>(_e6134);
            let _e6140 = ((_e5953 * _e6127) + ((_e5945 * _e6135) - (_e5949 * _e6131)));
            let _e6145 = ((_e5953 * _e6131) + ((_e5949 * _e6127) - (_e5941 * _e6135)));
            let _e6150 = (((_e5941 * _e6131) - (_e5945 * _e6127)) + (_e5953 * _e6135));
            let _e6183 = dot(vec3<f32>(_e6013, _e6015, _e6017), vec3<f32>(((((bitcast<f32>(_e5850) + (_e6082 + (((_e6070 * _e6105) - (_e6074 * _e6100)) * 2f))) - bitcast<f32>(_e5856)) - (_e6021 + (((_e5945 * _e6044) - (_e5949 * _e6039)) * 2f))) - (_e6127 + (((_e5945 * _e6150) - (_e5949 * _e6145)) * 2f))), ((((bitcast<f32>(_e5862) + (_e6086 + (((_e6074 * _e6095) - (_e6066 * _e6105)) * 2f))) - bitcast<f32>(_e5868)) - (_e6025 + (((_e5949 * _e6034) - (_e5941 * _e6044)) * 2f))) - (_e6131 + (((_e5949 * _e6140) - (_e5941 * _e6150)) * 2f))), (((((_e6090 + (((_e6066 * _e6100) - (_e6070 * _e6095)) * 2f)) + bitcast<f32>(_e5874)) - bitcast<f32>(_e5880)) - (_e6029 + (((_e5941 * _e6039) - (_e5945 * _e6034)) * 2f))) - (_e6135 + (((_e5941 * _e6145) - (_e5945 * _e6140)) * 2f)))));
            let _e6187 = dual[(_e1854 + _e5921)];
            switch _e6187 {
                case 1u: {
                    if !((abs(_e6183) >= 0.0000001f)) {
                    } else {
                        let _e6192 = (0u + _e5921);
                        let _e6195 = pen[_e6192];
                        let _e6196 = bitcast<f32>(_e6195);
                        let _e6198 = (0u + _e5921);
                        let _e6201 = lam[_e6198];
                        let _e6203 = (bitcast<f32>(_e6201) + (_e6183 * _e6196));
                        lam[_e6198] = bitcast<u32>(_e6203);
                        let _e6212 = min((_e6196 + (abs(_e6183) * 10000f)), 10000000000f);
                        pen[_e6192] = bitcast<u32>(_e6212);
                        storage_0_7_[(_e5921 + _e2523)] = _e6203;
                        _8_u002e_sink = _e2551;
                        u002e_sink2_ = _e6212;
                        let _e6222 = _8_u002e_sink;
                        let _e6224 = u002e_sink2_;
                        storage_0_7_[(_e5921 + _e6222)] = _e6224;
                    }
                }
                case 2u: {
                    let _e6228 = (_e1866 + _e5921);
                    let _e6231 = dual[_e6228];
                    let _e6233 = (_e1881 + _e5921);
                    let _e6236 = dual[_e6233];
                    let _e6241 = dual[(0u + _e5921)];
                    let _e6242 = bitcast<f32>(_e6241);
                    let _e6246 = !((_e6183 <= (bitcast<f32>(_e6231) + 0.002f)));
                    let _e6250 = !((_e6183 >= (bitcast<f32>(_e6236) + -0.002f)));
                    if (_e6246 & _e6250) {
                        if (_e6242 < 0f) {
                            state_u002e_sroa_u002e_0_u002e_0_1 = 1u;
                        } else {
                            state_u002e_sroa_u002e_0_u002e_0_1 = select(0u, 2u, (_e6242 > 0f));
                        }
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_1 = select(1u, select(2u, 0u, _e6250), _e6246);
                    }
                    let _e6269 = state_u002e_sroa_u002e_0_u002e_0_1;
                    if (_e6269 == 0u) {
                        _8_u002e_sink = _e1435;
                        u002e_sink2_ = 0f;
                        let _e6276 = _8_u002e_sink;
                        let _e6278 = u002e_sink2_;
                        storage_0_7_[(_e5921 + _e6276)] = _e6278;
                    } else {
                        let _e6283 = (_e6269 == 1u);
                        let _e6286 = dual[_e2067];
                        let _e6287 = bitcast<f32>(_e6286);
                        let _e6290 = dual[_e2069];
                        let _e6291 = bitcast<f32>(_e6290);
                        let _e6294 = dual[_e2071];
                        let _e6295 = bitcast<f32>(_e6294);
                        let _e6298 = dual[_e2073];
                        let _e6299 = bitcast<f32>(_e6298);
                        let _e6304 = (((_e5965 * _e6291) - (_e5961 * _e6295)) + (_e5957 * _e6299));
                        let _e6309 = (((_e5957 * _e6295) - (_e5965 * _e6287)) + (_e5961 * _e6299));
                        let _e6314 = (((_e5961 * _e6287) - (_e5957 * _e6291)) + (_e5965 * _e6299));
                        let _e6320 = (_e5957 + (((_e6291 * _e6314) - (_e6295 * _e6309)) * 2f));
                        let _e6326 = (_e5961 + (((_e6295 * _e6304) - (_e6287 * _e6314)) * 2f));
                        let _e6332 = (_e5965 + (((_e6287 * _e6309) - (_e6291 * _e6304)) * 2f));
                        let _e6334 = length(vec3<f32>(_e6320, _e6326, _e6332));
                        if (_e6334 > 0.000000001f) {
                            axis0_u002e_sroa_u002e_0_u002e_0_ = (_e6320 / _e6334);
                            axis0_u002e_sroa_u002e_5_u002e_0_ = (_e6326 / _e6334);
                            axis0_u002e_sroa_u002e_7_u002e_0_ = (_e6332 / _e6334);
                        } else {
                            axis0_u002e_sroa_u002e_0_u002e_0_ = _e5957;
                            axis0_u002e_sroa_u002e_5_u002e_0_ = _e5961;
                            axis0_u002e_sroa_u002e_7_u002e_0_ = _e5965;
                        }
                        let _e6347 = axis0_u002e_sroa_u002e_0_u002e_0_;
                        let _e6349 = axis0_u002e_sroa_u002e_5_u002e_0_;
                        let _e6351 = axis0_u002e_sroa_u002e_7_u002e_0_;
                        let _e6356 = (((_e6029 * _e6291) - (_e6025 * _e6295)) + (_e6021 * _e6299));
                        let _e6361 = (((_e6021 * _e6295) - (_e6029 * _e6287)) + (_e6025 * _e6299));
                        let _e6366 = (((_e6025 * _e6287) - (_e6021 * _e6291)) + (_e6029 * _e6299));
                        let _e6387 = dual[_e2075];
                        let _e6388 = bitcast<f32>(_e6387);
                        let _e6391 = dual[_e2077];
                        let _e6392 = bitcast<f32>(_e6391);
                        let _e6395 = dual[_e2079];
                        let _e6396 = bitcast<f32>(_e6395);
                        let _e6399 = dual[_e2081];
                        let _e6400 = bitcast<f32>(_e6399);
                        let _e6405 = (((_e6090 * _e6392) - (_e6086 * _e6396)) + (_e6082 * _e6400));
                        let _e6410 = (((_e6082 * _e6396) - (_e6090 * _e6388)) + (_e6086 * _e6400));
                        let _e6415 = (((_e6086 * _e6388) - (_e6082 * _e6392)) + (_e6090 * _e6400));
                        let _e6438 = (((_e6135 * _e6291) - (_e6131 * _e6295)) + (_e6127 * _e6299));
                        let _e6443 = (((_e6127 * _e6295) - (_e6135 * _e6287)) + (_e6131 * _e6299));
                        let _e6448 = (((_e6131 * _e6287) - (_e6127 * _e6291)) + (_e6135 * _e6299));
                        let _e6485 = dual[select(_e6233, _e6228, _e6283)];
                        let _e6486 = bitcast<f32>(_e6485);
                        let _e6487 = (dot(vec3<f32>(_e6347, _e6349, _e6351), vec3<f32>(((((bitcast<f32>(_e5886) + (_e6082 + (((_e6392 * _e6415) - (_e6396 * _e6410)) * 2f))) - bitcast<f32>(_e5892)) - (_e6021 + (((_e6291 * _e6366) - (_e6295 * _e6361)) * 2f))) - (_e6127 + (((_e6291 * _e6448) - (_e6295 * _e6443)) * 2f))), ((((bitcast<f32>(_e5898) + (_e6086 + (((_e6396 * _e6405) - (_e6388 * _e6415)) * 2f))) - bitcast<f32>(_e5904)) - (_e6025 + (((_e6295 * _e6356) - (_e6287 * _e6366)) * 2f))) - (_e6131 + (((_e6295 * _e6438) - (_e6287 * _e6448)) * 2f))), ((((bitcast<f32>(_e5910) + (_e6090 + (((_e6388 * _e6410) - (_e6392 * _e6405)) * 2f))) - bitcast<f32>(_e5916)) - (_e6029 + (((_e6287 * _e6361) - (_e6291 * _e6356)) * 2f))) - (_e6135 + (((_e6287 * _e6443) - (_e6291 * _e6438)) * 2f))))) - _e6486);
                        if _e6283 {
                            violation_u002e_sroa_u002e_0_u002e_0_1 = min(_e6487, 0f);
                        } else {
                            violation_u002e_sroa_u002e_0_u002e_0_1 = max(_e6487, 0f);
                        }
                        let _e6495 = violation_u002e_sroa_u002e_0_u002e_0_1;
                        let _e6499 = ((_e6183 - _e6486) - (_e6495 * 0.99f));
                        if !((abs(_e6499) >= 0.0000001f)) {
                        } else {
                            let _e6504 = (0u + _e5921);
                            let _e6507 = pen[_e6504];
                            let _e6508 = bitcast<f32>(_e6507);
                            let _e6510 = (_e6242 + (_e6499 * _e6508));
                            if _e6283 {
                                dual_u002e_sroa_u002e_0_u002e_0_1 = min(_e6510, 0f);
                            } else {
                                dual_u002e_sroa_u002e_0_u002e_0_1 = max(_e6510, 0f);
                            }
                            let _e6518 = dual_u002e_sroa_u002e_0_u002e_0_1;
                            storage_0_7_[(_e5921 + _e1435)] = _e6518;
                            let _e6527 = min((_e6508 + (abs(_e6499) * 10000f)), 10000f);
                            pen[_e6504] = bitcast<u32>(_e6527);
                            _8_u002e_sink = _e2551;
                            u002e_sink2_ = _e6527;
                            let _e6534 = _8_u002e_sink;
                            let _e6536 = u002e_sink2_;
                            storage_0_7_[(_e5921 + _e6534)] = _e6536;
                        }
                    }
                }
                default: {
                }
            }
            let _e6541 = (_e5921 + 1u);
            if (_e6541 == 3u) {
                break;
            } else {
                sroa_u002e_0_u002e_0_ = _e6541;
                continue;
            }
        }
        let _e6546 = (_e14 + 23u);
        let _e6549 = storage_0_7_[_e6546];
        let _e6554 = storage_0_7_[(_e14 + 24u)];
        let _e6559 = storage_0_7_[(_e14 + 25u)];
        lam_a[0u] = bitcast<u32>(_e6549);
        lam_a[(0u + 1u)] = bitcast<u32>(_e6554);
        lam_a[(0u + 2u)] = bitcast<u32>(_e6559);
        let _e6574 = (_e14 + 26u);
        let _e6577 = storage_0_7_[_e6574];
        let _e6582 = storage_0_7_[(_e14 + 27u)];
        let _e6587 = storage_0_7_[(_e14 + 28u)];
        pen_a[0u] = bitcast<u32>(_e6577);
        pen_a[(0u + 1u)] = bitcast<u32>(_e6582);
        pen_a[(0u + 2u)] = bitcast<u32>(_e6587);
        let _e6603 = dual[_e1465];
        let _e6604 = bitcast<f32>(_e6603);
        let _e6609 = dual[(0u + 29u)];
        let _e6610 = bitcast<f32>(_e6609);
        let _e6615 = dual[(0u + 30u)];
        let _e6616 = bitcast<f32>(_e6615);
        let _e6621 = dual[(0u + 31u)];
        let _e6622 = bitcast<f32>(_e6621);
        let _e6625 = dual[_e1550];
        let _e6626 = bitcast<f32>(_e6625);
        let _e6629 = dual[_e1555];
        let _e6630 = bitcast<f32>(_e6629);
        let _e6633 = dual[_e1560];
        let _e6634 = bitcast<f32>(_e6633);
        let _e6637 = dual[_e1565];
        let _e6638 = bitcast<f32>(_e6637);
        let _e6645 = ((_e6616 * _e6630) + (((_e6622 * _e6626) - (_e6604 * _e6638)) - (_e6610 * _e6634)));
        let _e6652 = ((((_e6622 * _e6630) + (_e6604 * _e6634)) - (_e6610 * _e6638)) - (_e6616 * _e6626));
        let _e6659 = (((_e6610 * _e6626) + ((_e6622 * _e6634) - (_e6604 * _e6630))) - (_e6616 * _e6638));
        let _e6666 = ((_e6616 * _e6634) + ((_e6610 * _e6630) + ((_e6604 * _e6626) + (_e6622 * _e6638))));
        let _e6669 = dual[_e1688];
        let _e6670 = bitcast<f32>(_e6669);
        let _e6673 = dual[_e1693];
        let _e6674 = bitcast<f32>(_e6673);
        let _e6677 = dual[_e1698];
        let _e6678 = bitcast<f32>(_e6677);
        let _e6681 = dual[_e1703];
        let _e6682 = bitcast<f32>(_e6681);
        let _e6690 = ((_e6674 * _e6659) + (((_e6645 * _e6682) - (_e6670 * _e6666)) - (_e6678 * _e6652)));
        let _e6697 = (((_e6652 * _e6682) + ((_e6678 * _e6645) - (_e6674 * _e6666))) - (_e6670 * _e6659));
        let _e6704 = ((_e6659 * _e6682) + ((_e6670 * _e6652) + ((_e6645 * -(_e6674)) - (_e6678 * _e6666))));
        let _e6711 = ((_e6678 * _e6659) + ((_e6674 * _e6652) + ((_e6666 * _e6682) + (_e6670 * _e6645))));
        let _e6713 = (_e6711 < 0f);
        let _e6717 = select(_e6704, -(_e6704), _e6713);
        let _e6718 = select(_e6697, -(_e6697), _e6713);
        let _e6719 = select(_e6690, -(_e6690), _e6713);
        let _e6721 = length(vec3<f32>(_e6719, _e6718, _e6717));
        if (_e6721 < 0.000000001f) {
            diff_u002e_sroa_u002e_0_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_7_u002e_0_ = 0f;
        } else {
            let _e6733 = (atan2(_e6721, abs(_e6711)) * 2f);
            diff_u002e_sroa_u002e_0_u002e_0_ = ((_e6719 * _e6733) / _e6721);
            diff_u002e_sroa_u002e_5_u002e_0_ = ((_e6718 * _e6733) / _e6721);
            diff_u002e_sroa_u002e_7_u002e_0_ = ((_e6717 * _e6733) / _e6721);
        }
        let _e6744 = diff_u002e_sroa_u002e_0_u002e_0_;
        let _e6746 = diff_u002e_sroa_u002e_5_u002e_0_;
        let _e6748 = diff_u002e_sroa_u002e_7_u002e_0_;
        sroa_u002e_0_u002e_0_1 = 0u;
        loop {
            let _e6760 = sroa_u002e_0_u002e_0_1;
            e2_[0u] = 0u;
            e2_[(0u + 1u)] = 0u;
            e2_[(0u + 2u)] = 0u;
            e2_[(0u + _e6760)] = bitcast<u32>(1f);
            let _e6780 = dual[(_e1896 + _e6760)];
            switch _e6780 {
                case 1u: {
                    let _e6783 = e2_[0u];
                    let _e6787 = e2_[(0u + 1u)];
                    let _e6791 = e2_[(0u + 2u)];
                    let _e6795 = dot(vec3<f32>(_e6744, _e6746, _e6748), vec3<f32>(bitcast<f32>(_e6783), bitcast<f32>(_e6787), bitcast<f32>(_e6791)));
                    if !((abs(_e6795) >= 0.0000001f)) {
                    } else {
                        let _e6800 = (0u + _e6760);
                        let _e6803 = pen_a[_e6800];
                        let _e6804 = bitcast<f32>(_e6803);
                        let _e6806 = (0u + _e6760);
                        let _e6809 = lam_a[_e6806];
                        let _e6811 = (bitcast<f32>(_e6809) + (_e6795 * _e6804));
                        lam_a[_e6806] = bitcast<u32>(_e6811);
                        let _e6820 = min((_e6804 + (abs(_e6795) * 100f)), 10000000000f);
                        pen_a[_e6800] = bitcast<u32>(_e6820);
                        storage_0_7_[(_e6760 + _e6546)] = _e6811;
                        _188_u002e_sink = _e6574;
                        u002e_sink1_ = _e6820;
                        let _e6830 = _188_u002e_sink;
                        let _e6832 = u002e_sink1_;
                        storage_0_7_[(_e6760 + _e6830)] = _e6832;
                    }
                }
                case 2u: {
                    let _e6838 = dual[_e1465];
                    let _e6839 = bitcast<f32>(_e6838);
                    let _e6842 = dual[_e1470];
                    let _e6843 = bitcast<f32>(_e6842);
                    let _e6846 = dual[_e1475];
                    let _e6847 = bitcast<f32>(_e6846);
                    let _e6850 = dual[_e1480];
                    let _e6851 = bitcast<f32>(_e6850);
                    let _e6854 = e2_[0u];
                    let _e6855 = bitcast<f32>(_e6854);
                    let _e6858 = e2_[(0u + 1u)];
                    let _e6859 = bitcast<f32>(_e6858);
                    let _e6862 = e2_[(0u + 2u)];
                    let _e6863 = bitcast<f32>(_e6862);
                    let _e6897 = (atan2(dot(vec3<f32>(((_e6630 * _e6847) + (((_e6626 * _e6851) - (_e6638 * _e6839)) - (_e6634 * _e6843))), ((((_e6634 * _e6839) + (_e6630 * _e6851)) - (_e6638 * _e6843)) - (_e6626 * _e6847)), (((_e6626 * _e6843) + ((_e6634 * _e6851) - (_e6630 * _e6839))) - (_e6638 * _e6847))), vec3<f32>(_e6855, _e6859, _e6863)), ((_e6634 * _e6847) + ((_e6630 * _e6843) + ((_e6626 * _e6839) + (_e6638 * _e6851))))) * 2f);
                    let _e6911 = (atan2(dot(vec3<f32>(_e6670, _e6674, _e6678), vec3<f32>(_e6855, _e6859, _e6863)), _e6682) * 2f);
                    let _e6920 = ((_e6897 - (floor(((_e6897 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - (_e6911 - (floor(((_e6911 + 3.1415927f) / 6.2831855f)) * 6.2831855f)));
                    let _e6921 = (_e1908 + _e6760);
                    let _e6924 = dual[_e6921];
                    let _e6926 = (_e1923 + _e6760);
                    let _e6929 = dual[_e6926];
                    let _e6936 = dual[((0u + _e6760) + 3u)];
                    let _e6937 = bitcast<f32>(_e6936);
                    let _e6941 = !((_e6920 <= (bitcast<f32>(_e6924) + 0.005f)));
                    let _e6945 = !((_e6920 >= (bitcast<f32>(_e6929) + -0.005f)));
                    if (_e6941 & _e6945) {
                        if (_e6937 < 0f) {
                            state_u002e_sroa_u002e_0_u002e_0_3 = 1u;
                        } else {
                            state_u002e_sroa_u002e_0_u002e_0_3 = select(0u, 2u, (_e6937 > 0f));
                        }
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_3 = select(1u, select(2u, 0u, _e6945), _e6941);
                    }
                    let _e6964 = state_u002e_sroa_u002e_0_u002e_0_3;
                    if (_e6964 == 0u) {
                        _188_u002e_sink = _e1450;
                        u002e_sink1_ = 0f;
                        let _e6971 = _188_u002e_sink;
                        let _e6973 = u002e_sink1_;
                        storage_0_7_[(_e6760 + _e6971)] = _e6973;
                    } else {
                        let _e6978 = (_e6964 == 1u);
                        let _e6981 = dual[_e2067];
                        let _e6982 = bitcast<f32>(_e6981);
                        let _e6985 = dual[_e2069];
                        let _e6986 = bitcast<f32>(_e6985);
                        let _e6989 = dual[_e2071];
                        let _e6990 = bitcast<f32>(_e6989);
                        let _e6993 = dual[_e2073];
                        let _e6994 = bitcast<f32>(_e6993);
                        let _e6997 = dual[_e2075];
                        let _e6998 = bitcast<f32>(_e6997);
                        let _e7001 = dual[_e2077];
                        let _e7002 = bitcast<f32>(_e7001);
                        let _e7005 = dual[_e2079];
                        let _e7006 = bitcast<f32>(_e7005);
                        let _e7009 = dual[_e2081];
                        let _e7010 = bitcast<f32>(_e7009);
                        let _e7044 = (atan2(dot(vec3<f32>(((_e6990 * _e7002) + (((_e6994 * _e6998) - (_e6982 * _e7010)) - (_e6986 * _e7006))), ((((_e6994 * _e7002) + (_e6982 * _e7006)) - (_e6986 * _e7010)) - (_e6990 * _e6998)), (((_e6986 * _e6998) + ((_e6994 * _e7006) - (_e6982 * _e7002))) - (_e6990 * _e7010))), vec3<f32>(_e6855, _e6859, _e6863)), ((_e6990 * _e7006) + ((_e6986 * _e7002) + ((_e6982 * _e6998) + (_e6994 * _e7010))))) * 2f);
                        let _e7058 = (atan2(dot(vec3<f32>(_e6670, _e6674, _e6678), vec3<f32>(_e6855, _e6859, _e6863)), _e6682) * 2f);
                        let _e7071 = dual[select(_e6926, _e6921, _e6978)];
                        let _e7072 = bitcast<f32>(_e7071);
                        let _e7073 = (((_e7044 - (floor(((_e7044 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - (_e7058 - (floor(((_e7058 + 3.1415927f) / 6.2831855f)) * 6.2831855f))) - _e7072);
                        if _e6978 {
                            violation_u002e_sroa_u002e_0_u002e_0_3 = min(_e7073, 0f);
                        } else {
                            violation_u002e_sroa_u002e_0_u002e_0_3 = max(_e7073, 0f);
                        }
                        let _e7081 = violation_u002e_sroa_u002e_0_u002e_0_3;
                        let _e7085 = ((_e6920 - _e7072) - (_e7081 * 0.99f));
                        if !((abs(_e7085) >= 0.0000001f)) {
                        } else {
                            let _e7090 = (0u + _e6760);
                            let _e7093 = pen_a[_e7090];
                            let _e7094 = bitcast<f32>(_e7093);
                            let _e7096 = (_e6937 + (_e7085 * _e7094));
                            if _e6978 {
                                dual4_u002e_sroa_u002e_0_u002e_0_ = min(_e7096, 0f);
                            } else {
                                dual4_u002e_sroa_u002e_0_u002e_0_ = max(_e7096, 0f);
                            }
                            let _e7104 = dual4_u002e_sroa_u002e_0_u002e_0_;
                            storage_0_7_[(_e6760 + _e1450)] = _e7104;
                            let _e7113 = min((_e7094 + (abs(_e7085) * 100f)), 10000f);
                            pen_a[_e7090] = bitcast<u32>(_e7113);
                            _188_u002e_sink = _e6574;
                            u002e_sink1_ = _e7113;
                            let _e7120 = _188_u002e_sink;
                            let _e7122 = u002e_sink1_;
                            storage_0_7_[(_e6760 + _e7120)] = _e7122;
                        }
                    }
                }
                default: {
                }
            }
            let _e7127 = (_e6760 + 1u);
            if (_e7127 == 3u) {
                break;
            } else {
                sroa_u002e_0_u002e_0_1 = _e7127;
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
    var _37_u002e_sroa_u002e_0_u002e_0_: f32;
    var _37_u002e_sroa_u002e_0_u002e_0_1: f32;
    var delta_u002e_sroa_u002e_0_u002e_0_: f32;
    var delta_u002e_sroa_u002e_0_u002e_0_1: f32;
    var delta_u002e_sroa_u002e_0_u002e_0_2: f32;
    var delta_u002e_sroa_u002e_0_u002e_0_3: f32;
    var delta_u002e_sroa_u002e_0_u002e_0_4: f32;
    var delta_u002e_sroa_u002e_0_u002e_0_5: f32;
    var delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1: f32;
    var delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_2: f32;
    var delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_3: f32;
    var delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_4: f32;
    var delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_5: f32;
    var entry_u002e_sroa_u002e_0_u002e_0_: u32;
    var entry_u002e_sroa_u002e_0_u002e_0_1: u32;
    var entry_u002e_sroa_u002e_0_u002e_0_2: u32;
    var entry_u002e_sroa_u002e_0_u002e_0_3: u32;
    var entry_u002e_sroa_u002e_0_u002e_0_4: u32;
    var entry_u002e_sroa_u002e_0_u002e_0_5: u32;
    var f_u002e_sroa_u002e_5_u002e_0_: f32;
    var f_u002e_sroa_u002e_5_u002e_0_1: f32;
    var f_u002e_sroa_u002e_9_u002e_0_: f32;
    var f_u002e_sroa_u002e_9_u002e_0_1: f32;
    var k_u002e_sroa_u002e_0_u002e_0_: f32;
    var k_u002e_sroa_u002e_0_u002e_0_1: f32;
    var lam_u002e_sroa_u002e_0_u002e_0_: f32;
    var lam_u002e_sroa_u002e_0_u002e_0_1: f32;
    var lam_u002e_sroa_u002e_5_u002e_0_: f32;
    var lam_u002e_sroa_u002e_5_u002e_0_1: f32;
    var lam_u002e_sroa_u002e_9_u002e_0_: f32;
    var lam_u002e_sroa_u002e_9_u002e_0_1: f32;
    var out_u002e_43_: f32;
    var out_u002e_45_: f32;
    var out_u002e_48_: f32;
    var out_u002e_50_: f32;
    var out_u002e_52_: f32;
    var out_u002e_54_: f32;
    var pen_u002e_sroa_u002e_0_u002e_0_: f32;
    var pen_u002e_sroa_u002e_0_u002e_0_1: f32;
    var pen_u002e_sroa_u002e_5_u002e_0_: f32;
    var pen_u002e_sroa_u002e_5_u002e_0_1: f32;
    var pen_u002e_sroa_u002e_5_u002e_1_: f32;
    var pen_u002e_sroa_u002e_5_u002e_1_1: f32;
    var pen_u002e_sroa_u002e_8_u002e_0_: f32;
    var pen_u002e_sroa_u002e_8_u002e_0_1: f32;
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
    var t1_u002e_sroa_u002e_0_u002e_0_1: f32;

    let _e5 = uniform_struct_0_4_.f0_;
    if (global_invocation_id.x < _e5) {
        let _e9 = uniform_struct_0_4_.f2_;
        let _e12 = uniform_struct_0_4_.f6_;
        let _e14 = (global_invocation_id.x * 20u);
        let _e19 = storage_0_7_[(_e14 + 10u)];
        if !((_e19 <= 0.5f)) {
            let _e25 = storage_0_7_[_e14];
            let _e26 = u32(_e25);
            let _e31 = storage_0_7_[(_e14 | 1u)];
            let _e32 = u32(_e31);
            let _e37 = storage_0_7_[(_e14 | 2u)];
            let _e42 = storage_0_7_[(_e14 | 3u)];
            let _e47 = storage_0_7_[(_e14 + 4u)];
            let _e52 = storage_0_7_[(_e14 + 11u)];
            let _e57 = storage_0_7_[(_e14 + 12u)];
            let _e62 = storage_0_7_[(_e14 + 13u)];
            let _e67 = storage_0_7_[(_e14 + 5u)];
            let _e72 = storage_0_7_[(_e14 + 6u)];
            let _e74 = (_e26 * 40u);
            let _e76 = (_e26 << 3u);
            let _e79 = storage_0_6_[_e76];
            let _e84 = storage_0_6_[(_e76 | 1u)];
            let _e89 = storage_0_6_[(_e76 | 2u)];
            let _e94 = storage_0_0_[(_e74 + 24u)];
            let _e99 = storage_0_0_[(_e74 + 25u)];
            let _e104 = storage_0_0_[(_e74 + 26u)];
            let _e109 = storage_0_6_[(_e76 | 4u)];
            let _e114 = storage_0_6_[(_e76 | 5u)];
            let _e119 = storage_0_6_[(_e76 | 6u)];
            let _e124 = storage_0_6_[(_e76 | 7u)];
            let _e129 = storage_0_0_[(_e74 + 28u)];
            let _e134 = storage_0_0_[(_e74 + 29u)];
            let _e139 = storage_0_0_[(_e74 + 30u)];
            let _e144 = storage_0_0_[(_e74 + 31u)];
            let _e152 = ((_e119 * _e134) + (((_e109 * _e144) - (_e124 * _e129)) - (_e114 * _e139)));
            let _e159 = ((((_e109 * _e139) - (_e124 * _e134)) + (_e114 * _e144)) - (_e119 * _e129));
            let _e166 = ((_e119 * _e144) + ((_e114 * _e129) + ((_e109 * -(_e134)) - (_e124 * _e139))));
            let _e173 = ((_e119 * _e139) + ((_e114 * _e134) + ((_e109 * _e129) + (_e124 * _e144))));
            let _e175 = (_e173 < 0f);
            let _e179 = select(_e166, -(_e166), _e175);
            let _e180 = select(_e159, -(_e159), _e175);
            let _e181 = select(_e152, -(_e152), _e175);
            let _e183 = length(vec3<f32>(_e181, _e180, _e179));
            if (_e183 < 0.000000001f) {
                spin_u002e_sroa_u002e_0_u002e_0_ = 0f;
                spin_u002e_sroa_u002e_5_u002e_0_ = 0f;
                spin_u002e_sroa_u002e_7_u002e_0_ = 0f;
            } else {
                let _e195 = (atan2(_e183, abs(_e173)) * 2f);
                spin_u002e_sroa_u002e_0_u002e_0_ = ((_e181 * _e195) / _e183);
                spin_u002e_sroa_u002e_5_u002e_0_ = ((_e180 * _e195) / _e183);
                spin_u002e_sroa_u002e_7_u002e_0_ = ((_e179 * _e195) / _e183);
            }
            let _e206 = spin_u002e_sroa_u002e_0_u002e_0_;
            let _e208 = spin_u002e_sroa_u002e_5_u002e_0_;
            let _e210 = spin_u002e_sroa_u002e_7_u002e_0_;
            let _e215 = storage_0_0_[(_e74 + 14u)];
            let _e217 = (_e215 > 0.5f);
            let _e222 = storage_0_0_[(_e74 + 15u)];
            let _e224 = (_e32 * 40u);
            let _e226 = (_e32 << 3u);
            let _e229 = storage_0_6_[_e226];
            let _e234 = storage_0_6_[(_e226 | 1u)];
            let _e239 = storage_0_6_[(_e226 | 2u)];
            let _e244 = storage_0_0_[(_e224 + 24u)];
            let _e249 = storage_0_0_[(_e224 + 25u)];
            let _e254 = storage_0_0_[(_e224 + 26u)];
            let _e259 = storage_0_6_[(_e226 | 4u)];
            let _e264 = storage_0_6_[(_e226 | 5u)];
            let _e269 = storage_0_6_[(_e226 | 6u)];
            let _e274 = storage_0_6_[(_e226 | 7u)];
            let _e279 = storage_0_0_[(_e224 + 28u)];
            let _e284 = storage_0_0_[(_e224 + 29u)];
            let _e289 = storage_0_0_[(_e224 + 30u)];
            let _e294 = storage_0_0_[(_e224 + 31u)];
            let _e302 = ((_e269 * _e284) + (((_e259 * _e294) - (_e274 * _e279)) - (_e264 * _e289)));
            let _e309 = ((((_e259 * _e289) - (_e274 * _e284)) + (_e264 * _e294)) - (_e269 * _e279));
            let _e316 = ((_e269 * _e294) + ((_e264 * _e279) + ((_e259 * -(_e284)) - (_e274 * _e289))));
            let _e323 = ((_e269 * _e289) + ((_e264 * _e284) + ((_e259 * _e279) + (_e274 * _e294))));
            let _e325 = (_e323 < 0f);
            let _e329 = select(_e316, -(_e316), _e325);
            let _e330 = select(_e309, -(_e309), _e325);
            let _e331 = select(_e302, -(_e302), _e325);
            let _e333 = length(vec3<f32>(_e331, _e330, _e329));
            if (_e333 < 0.000000001f) {
                spin_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                spin_u002e_sroa_u002e_5_u002e_0_1 = 0f;
                spin_u002e_sroa_u002e_7_u002e_0_1 = 0f;
            } else {
                let _e345 = (atan2(_e333, abs(_e323)) * 2f);
                spin_u002e_sroa_u002e_0_u002e_0_1 = ((_e331 * _e345) / _e333);
                spin_u002e_sroa_u002e_5_u002e_0_1 = ((_e330 * _e345) / _e333);
                spin_u002e_sroa_u002e_7_u002e_0_1 = ((_e329 * _e345) / _e333);
            }
            let _e356 = spin_u002e_sroa_u002e_0_u002e_0_1;
            let _e358 = spin_u002e_sroa_u002e_5_u002e_0_1;
            let _e360 = spin_u002e_sroa_u002e_7_u002e_0_1;
            let _e365 = storage_0_0_[(_e224 + 14u)];
            let _e367 = (_e365 > 0.5f);
            let _e372 = storage_0_0_[(_e224 + 15u)];
            let _e377 = storage_0_7_[(_e14 + 14u)];
            let _e382 = storage_0_7_[(_e14 + 15u)];
            let _e387 = storage_0_7_[(_e14 + 7u)];
            let _e390 = ((_e47 * _e57) - (_e42 * _e62));
            let _e393 = ((_e37 * _e62) - (_e47 * _e52));
            let _e396 = ((_e42 * _e52) - (_e37 * _e57));
            let _e401 = storage_0_7_[(_e14 + 8u)];
            let _e407 = storage_0_7_[(_e14 + 9u)];
            let _e408 = u32(_e407);
            let _e413 = storage_0_7_[(_e14 + 16u)];
            let _e414 = u32(_e413);
            let _e419 = storage_0_7_[(_e14 + 17u)];
            let _e420 = u32(_e419);
            let _e425 = storage_0_7_[(_e14 + 18u)];
            let _e426 = u32(_e425);
            let _e431 = storage_0_7_[(_e14 + 19u)];
            let _e432 = u32(_e431);
            if (_e408 == 0u) {
            } else {
                let _e439 = (_e420 == 0u);
                let _e441 = (_e432 == 0u);
                let _e443 = (_e387 <= 0f);
                let _e446 = max(_e67, _e72);
                let _e447 = -(_e222);
                let _e455 = (_e387 > 0f);
                let _e459 = (_e79 - _e94);
                let _e460 = (_e84 - _e99);
                let _e461 = (_e89 - _e104);
                let _e462 = (_e229 - _e244);
                let _e463 = (_e234 - _e249);
                let _e464 = (_e239 - _e254);
                let _e467 = !((_e387 <= 0f));
                let _e475 = (_e206 - _e356);
                let _e476 = (_e208 - _e358);
                let _e477 = (_e210 - _e360);
                point_index_u002e_sroa_u002e_0_ = 0u;
                loop {
                    let _e491 = point_index_u002e_sroa_u002e_0_;
                    let _e495 = (((_e491 + u32(_e401)) << 4u) + _e9);
                    if (_e420 == (0u - _e432)) {
                        let _e498 = storage_0_7_[_e495];
                        let _e503 = storage_0_7_[(_e495 + 1u)];
                        let _e508 = storage_0_7_[(_e495 + 2u)];
                        let _e513 = storage_0_7_[(_e495 + 3u)];
                        let _e518 = storage_0_7_[(_e495 + 4u)];
                        let _e523 = storage_0_7_[(_e495 + 5u)];
                        let _e525 = (_e495 + 6u);
                        let _e528 = storage_0_7_[_e525];
                        let _e530 = (_e495 + 7u);
                        let _e533 = storage_0_7_[_e530];
                        let _e535 = (_e495 + 8u);
                        let _e538 = storage_0_7_[_e535];
                        let _e540 = (_e495 + 9u);
                        let _e543 = storage_0_7_[_e540];
                        let _e545 = (_e495 + 10u);
                        let _e548 = storage_0_7_[_e545];
                        let _e550 = (_e495 + 11u);
                        let _e553 = storage_0_7_[_e550];
                        if _e217 {
                            ra_w_u002e_sroa_u002e_0_u002e_0_ = (_e37 * _e447);
                            ra_w_u002e_sroa_u002e_6_u002e_0_ = (_e42 * _e447);
                            ra_w_u002e_sroa_u002e_9_u002e_0_ = (_e47 * _e447);
                        } else {
                            let _e561 = ((_e124 * _e498) + ((_e114 * _e508) - (_e119 * _e503)));
                            let _e566 = ((_e124 * _e503) + ((_e119 * _e498) - (_e109 * _e508)));
                            let _e571 = (((_e109 * _e503) - (_e114 * _e498)) + (_e124 * _e508));
                            ra_w_u002e_sroa_u002e_0_u002e_0_ = (_e498 + (((_e114 * _e571) - (_e119 * _e566)) * 2f));
                            ra_w_u002e_sroa_u002e_6_u002e_0_ = (_e503 + (((_e119 * _e561) - (_e109 * _e571)) * 2f));
                            ra_w_u002e_sroa_u002e_9_u002e_0_ = (_e508 + (((_e109 * _e566) - (_e114 * _e561)) * 2f));
                        }
                        let _e594 = ra_w_u002e_sroa_u002e_0_u002e_0_;
                        let _e596 = ra_w_u002e_sroa_u002e_6_u002e_0_;
                        let _e598 = ra_w_u002e_sroa_u002e_9_u002e_0_;
                        if _e367 {
                            rb_w_u002e_sroa_u002e_0_u002e_0_ = (_e37 * _e372);
                            rb_w_u002e_sroa_u002e_6_u002e_0_ = (_e42 * _e372);
                            rb_w_u002e_sroa_u002e_9_u002e_0_ = (_e47 * _e372);
                        } else {
                            let _e606 = ((_e274 * _e513) + ((_e264 * _e523) - (_e269 * _e518)));
                            let _e611 = ((_e274 * _e518) + ((_e269 * _e513) - (_e259 * _e523)));
                            let _e616 = (((_e259 * _e518) - (_e264 * _e513)) + (_e274 * _e523));
                            rb_w_u002e_sroa_u002e_0_u002e_0_ = (_e513 + (((_e264 * _e616) - (_e269 * _e611)) * 2f));
                            rb_w_u002e_sroa_u002e_6_u002e_0_ = (_e518 + (((_e269 * _e606) - (_e259 * _e616)) * 2f));
                            rb_w_u002e_sroa_u002e_9_u002e_0_ = (_e523 + (((_e259 * _e611) - (_e264 * _e606)) * 2f));
                        }
                        let _e639 = rb_w_u002e_sroa_u002e_0_u002e_0_;
                        let _e641 = rb_w_u002e_sroa_u002e_6_u002e_0_;
                        let _e643 = rb_w_u002e_sroa_u002e_9_u002e_0_;
                        if ((_e217 | _e367) | _e455) {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = select((_e387 + 0.01f), 0f, _e455);
                        } else {
                            let _e649 = ((_e144 * _e498) + ((_e134 * _e508) - (_e139 * _e503)));
                            let _e654 = ((_e144 * _e503) + ((_e139 * _e498) - (_e129 * _e508)));
                            let _e659 = (((_e129 * _e503) - (_e134 * _e498)) + (_e144 * _e508));
                            let _e682 = ((_e294 * _e513) + ((_e284 * _e523) - (_e289 * _e518)));
                            let _e687 = ((_e294 * _e518) + ((_e289 * _e513) - (_e279 * _e523)));
                            let _e692 = (((_e279 * _e518) - (_e284 * _e513)) + (_e294 * _e523));
                            _0_u002e_sroa_u002e_0_u002e_0_1 = (dot(vec3<f32>(_e37, _e42, _e47), vec3<f32>((((_e94 + (_e498 + (((_e134 * _e659) - (_e139 * _e654)) * 2f))) - _e244) - (_e513 + (((_e284 * _e692) - (_e289 * _e687)) * 2f))), (((_e99 + (_e503 + (((_e139 * _e649) - (_e129 * _e659)) * 2f))) - _e249) - (_e518 + (((_e289 * _e682) - (_e279 * _e692)) * 2f))), (((_e104 + (_e508 + (((_e129 * _e654) - (_e134 * _e649)) * 2f))) - _e254) - (_e523 + (((_e279 * _e687) - (_e284 * _e682)) * 2f))))) + 0.01f);
                        }
                        let _e727 = _0_u002e_sroa_u002e_0_u002e_0_1;
                        let _e748 = dot(vec3<f32>(((_e47 * _e596) - (_e42 * _e598)), ((_e37 * _e598) - (_e47 * _e594)), ((_e42 * _e594) - (_e37 * _e596))), vec3<f32>(_e206, _e208, _e210));
                        let _e751 = dot(vec3<f32>(((_e47 * _e641) - (_e42 * _e643)), ((_e37 * _e643) - (_e47 * _e639)), ((_e42 * _e639) - (_e37 * _e641))), vec3<f32>(_e356, _e358, _e360));
                        let _e772 = ((_e727 * 0.00999999f) + dot(vec3<f32>(_e37, _e42, _e47), vec3<f32>(((_e459 + (_e37 * _e748)) - (_e462 + (_e37 * _e751))), ((_e460 + (_e42 * _e748)) - (_e463 + (_e42 * _e751))), ((_e461 + (_e47 * _e748)) - (_e464 + (_e47 * _e751))))));
                        let _e786 = (dot(vec3<f32>(((_e79 + _e594) - (_e229 + _e639)), ((_e84 + _e596) - (_e234 + _e641)), ((_e89 + _e598) - (_e239 + _e643))), vec3<f32>(_e37, _e42, _e47)) * 0.5f);
                        let _e787 = (_e37 * _e786);
                        let _e788 = (_e594 - _e787);
                        let _e789 = (_e42 * _e786);
                        let _e790 = (_e596 - _e789);
                        let _e791 = (_e47 * _e786);
                        let _e792 = (_e598 - _e791);
                        let _e793 = (_e639 + _e787);
                        let _e794 = (_e641 + _e789);
                        let _e795 = (_e643 + _e791);
                        let _e816 = dot(vec3<f32>(((_e62 * _e790) - (_e57 * _e792)), ((_e52 * _e792) - (_e62 * _e788)), ((_e57 * _e788) - (_e52 * _e790))), vec3<f32>(_e206, _e208, _e210));
                        let _e819 = dot(vec3<f32>(((_e62 * _e794) - (_e57 * _e795)), ((_e52 * _e795) - (_e62 * _e793)), ((_e57 * _e793) - (_e52 * _e794))), vec3<f32>(_e356, _e358, _e360));
                        let _e839 = (dot(vec3<f32>(_e52, _e57, _e62), vec3<f32>(((_e459 + (_e52 * _e816)) - (_e462 + (_e52 * _e819))), ((_e460 + (_e57 * _e816)) - (_e463 + (_e57 * _e819))), ((_e461 + (_e62 * _e816)) - (_e464 + (_e62 * _e819))))) + 0f);
                        let _e860 = dot(vec3<f32>(((_e396 * _e790) - (_e393 * _e792)), ((_e390 * _e792) - (_e396 * _e788)), ((_e393 * _e788) - (_e390 * _e790))), vec3<f32>(_e206, _e208, _e210));
                        let _e863 = dot(vec3<f32>(((_e396 * _e794) - (_e393 * _e795)), ((_e390 * _e795) - (_e396 * _e793)), ((_e393 * _e793) - (_e390 * _e794))), vec3<f32>(_e356, _e358, _e360));
                        let _e883 = (dot(vec3<f32>(_e390, _e393, _e396), vec3<f32>(((_e459 + (_e390 * _e860)) - (_e462 + (_e390 * _e863))), ((_e460 + (_e393 * _e860)) - (_e463 + (_e393 * _e863))), ((_e461 + (_e396 * _e860)) - (_e464 + (_e396 * _e863))))) + 0f);
                        let _e885 = (_e528 + (_e543 * _e772));
                        let _e889 = select(_e885, 0f, (_e885 > 0f));
                        let _e891 = (_e533 + (_e548 * _e839));
                        let _e893 = (_e538 + (_e553 * _e883));
                        let _e895 = (_e67 * abs(_e889));
                        let _e897 = (_e72 * abs(_e889));
                        if ((_e895 <= 0f) | (_e897 <= 0f)) {
                            if (_e895 > 0f) {
                                t1_u002e_sroa_u002e_0_u002e_0_1 = min(max(_e891, -(_e895)), _e895);
                            } else {
                                t1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                            }
                            let _e912 = t1_u002e_sroa_u002e_0_u002e_0_1;
                            if (_e897 > 0f) {
                                f_u002e_sroa_u002e_5_u002e_0_1 = _e912;
                                f_u002e_sroa_u002e_9_u002e_0_1 = min(max(_e893, -(_e897)), _e897);
                            } else {
                                f_u002e_sroa_u002e_5_u002e_0_1 = _e912;
                                f_u002e_sroa_u002e_9_u002e_0_1 = 0f;
                            }
                        } else {
                            let _e923 = (_e891 / _e895);
                            let _e924 = (_e893 / _e897);
                            let _e927 = ((_e923 * _e923) + (_e924 * _e924));
                            if (_e927 > 1f) {
                                k_u002e_sroa_u002e_0_u002e_0_1 = (1f / sqrt(_e927));
                            } else {
                                k_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                            }
                            let _e937 = k_u002e_sroa_u002e_0_u002e_0_1;
                            f_u002e_sroa_u002e_5_u002e_0_1 = (_e891 * _e937);
                            f_u002e_sroa_u002e_9_u002e_0_1 = (_e893 * _e937);
                        }
                        let _e943 = f_u002e_sroa_u002e_5_u002e_0_1;
                        let _e945 = f_u002e_sroa_u002e_9_u002e_0_1;
                        if !((sqrt(dot(vec2<f32>(_e891, _e893), vec2<f32>(_e891, _e893))) <= (_e446 * abs(_e889)))) {
                            _37_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        } else {
                            if (sqrt(dot(vec2<f32>(_e839, _e883), vec2<f32>(_e839, _e883))) < 0.00001f) {
                                _37_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                            } else {
                                _37_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                            }
                        }
                        let _e967 = _37_u002e_sroa_u002e_0_u002e_0_1;
                        storage_0_7_[(_e495 + 12u)] = _e967;
                        if _e467 {
                            pen_u002e_sroa_u002e_0_u002e_0_1 = _e543;
                            lam_u002e_sroa_u002e_0_u002e_0_1 = _e528;
                        } else {
                            if !((abs(_e772) >= 0.0000001f)) {
                                pen_u002e_sroa_u002e_0_u002e_0_1 = _e543;
                                lam_u002e_sroa_u002e_0_u002e_0_1 = _e528;
                            } else {
                                if (_e889 < 0f) {
                                    pen_u002e_sroa_u002e_0_u002e_0_1 = min((_e543 + (abs(_e772) * 10000f)), 10000000000f);
                                    lam_u002e_sroa_u002e_0_u002e_0_1 = _e889;
                                } else {
                                    pen_u002e_sroa_u002e_0_u002e_0_1 = _e543;
                                    lam_u002e_sroa_u002e_0_u002e_0_1 = _e889;
                                }
                            }
                        }
                        let _e993 = pen_u002e_sroa_u002e_0_u002e_0_1;
                        let _e995 = lam_u002e_sroa_u002e_0_u002e_0_1;
                        let _e997 = (_e67 * abs(_e889));
                        let _e999 = (_e72 * abs(_e889));
                        if ((_e997 > 0f) & (_e999 > 0f)) {
                            let _e1005 = (_e891 / _e997);
                            let _e1006 = (_e893 / _e999);
                            if _e467 {
                                pen_u002e_sroa_u002e_8_u002e_0_1 = _e553;
                                pen_u002e_sroa_u002e_5_u002e_0_1 = _e548;
                                lam_u002e_sroa_u002e_9_u002e_0_1 = _e538;
                                lam_u002e_sroa_u002e_5_u002e_0_1 = _e533;
                            } else {
                                if !((dot(vec2<f32>(_e1005, _e1006), vec2<f32>(_e1005, _e1006)) <= 1f)) {
                                    pen_u002e_sroa_u002e_8_u002e_0_1 = _e553;
                                    pen_u002e_sroa_u002e_5_u002e_0_1 = _e548;
                                    lam_u002e_sroa_u002e_9_u002e_0_1 = _e945;
                                    lam_u002e_sroa_u002e_5_u002e_0_1 = _e943;
                                } else {
                                    if !((abs(_e839) >= 0.0000001f)) {
                                        pen_u002e_sroa_u002e_5_u002e_1_1 = _e548;
                                    } else {
                                        pen_u002e_sroa_u002e_5_u002e_1_1 = min((_e548 + (abs(_e839) * 10000f)), 10000000000f);
                                    }
                                    let _e1034 = pen_u002e_sroa_u002e_5_u002e_1_1;
                                    if !((abs(_e883) >= 0.0000001f)) {
                                        pen_u002e_sroa_u002e_8_u002e_0_1 = _e553;
                                        pen_u002e_sroa_u002e_5_u002e_0_1 = _e1034;
                                        lam_u002e_sroa_u002e_9_u002e_0_1 = _e945;
                                        lam_u002e_sroa_u002e_5_u002e_0_1 = _e943;
                                    } else {
                                        pen_u002e_sroa_u002e_8_u002e_0_1 = min((_e553 + (abs(_e883) * 10000f)), 10000000000f);
                                        pen_u002e_sroa_u002e_5_u002e_0_1 = _e1034;
                                        lam_u002e_sroa_u002e_9_u002e_0_1 = _e945;
                                        lam_u002e_sroa_u002e_5_u002e_0_1 = _e943;
                                    }
                                }
                            }
                        } else {
                            if _e467 {
                                pen_u002e_sroa_u002e_8_u002e_0_1 = _e553;
                                pen_u002e_sroa_u002e_5_u002e_0_1 = _e548;
                                lam_u002e_sroa_u002e_9_u002e_0_1 = _e538;
                                lam_u002e_sroa_u002e_5_u002e_0_1 = _e533;
                            } else {
                                pen_u002e_sroa_u002e_8_u002e_0_1 = _e553;
                                pen_u002e_sroa_u002e_5_u002e_0_1 = _e548;
                                lam_u002e_sroa_u002e_9_u002e_0_1 = _e945;
                                lam_u002e_sroa_u002e_5_u002e_0_1 = _e943;
                            }
                        }
                        let _e1062 = pen_u002e_sroa_u002e_8_u002e_0_1;
                        let _e1064 = pen_u002e_sroa_u002e_5_u002e_0_1;
                        let _e1066 = lam_u002e_sroa_u002e_9_u002e_0_1;
                        let _e1068 = lam_u002e_sroa_u002e_5_u002e_0_1;
                        storage_0_7_[_e525] = _e995;
                        storage_0_7_[_e540] = _e993;
                        storage_0_7_[_e530] = _e1068;
                        storage_0_7_[_e545] = _e1064;
                        storage_0_7_[_e535] = _e1066;
                        storage_0_7_[_e550] = _e1062;
                        if (_e467 | (!((_e377 > 0f)) & !((_e382 > 0f)))) {
                        } else {
                            let _e1082 = (_e495 + 13u);
                            let _e1085 = storage_0_7_[_e1082];
                            let _e1087 = (_e495 + 14u);
                            let _e1090 = storage_0_7_[_e1087];
                            let _e1092 = (_e495 + 15u);
                            let _e1095 = storage_0_7_[_e1092];
                            let _e1096 = abs(_e995);
                            if !((_e377 <= 0f)) {
                                let _e1100 = (_e377 * _e1096);
                                let _e1104 = -(_e1100);
                                roll_u002e_sroa_u002e_0_u002e_0_ = min(max((_e1085 + (dot(vec3<f32>(_e475, _e476, _e477), vec3<f32>(_e52, _e57, _e62)) * 100f)), _e1104), _e1100);
                                _0_u002e_sroa_u002e_0_u002e_0_ = min(max((_e1090 + (dot(vec3<f32>(_e475, _e476, _e477), vec3<f32>(_e390, _e393, _e396)) * 100f)), _e1104), _e1100);
                            } else {
                                roll_u002e_sroa_u002e_0_u002e_0_ = _e1085;
                                _0_u002e_sroa_u002e_0_u002e_0_ = _e1090;
                            }
                            let _e1120 = roll_u002e_sroa_u002e_0_u002e_0_;
                            let _e1122 = _0_u002e_sroa_u002e_0_u002e_0_;
                            if !((_e382 <= 0f)) {
                                let _e1126 = (_e382 * _e1096);
                                _0_u002e_sroa_u002e_0_u002e_0_2 = min(max((_e1095 + (dot(vec3<f32>(_e475, _e476, _e477), vec3<f32>(_e37, _e42, _e47)) * 100f)), -(_e1126)), _e1126);
                            } else {
                                _0_u002e_sroa_u002e_0_u002e_0_2 = _e1095;
                            }
                            let _e1136 = _0_u002e_sroa_u002e_0_u002e_0_2;
                            storage_0_7_[_e1082] = _e1120;
                            storage_0_7_[_e1087] = _e1122;
                            storage_0_7_[_e1092] = _e1136;
                        }
                    } else {
                        let _e1144 = (_e495 + 6u);
                        let _e1147 = storage_0_7_[_e1144];
                        let _e1149 = (_e495 + 7u);
                        let _e1152 = storage_0_7_[_e1149];
                        let _e1154 = (_e495 + 8u);
                        let _e1157 = storage_0_7_[_e1154];
                        let _e1159 = (_e495 + 9u);
                        let _e1162 = storage_0_7_[_e1159];
                        let _e1164 = (_e495 + 10u);
                        let _e1167 = storage_0_7_[_e1164];
                        let _e1169 = (_e495 + 11u);
                        let _e1172 = storage_0_7_[_e1169];
                        if _e439 {
                            delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_5 = 0f;
                        } else {
                            delta_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                            entry_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                            loop {
                                let _e1180 = delta_u002e_sroa_u002e_0_u002e_0_2;
                                let _e1182 = entry_u002e_sroa_u002e_0_u002e_0_2;
                                let _e1186 = (((_e1182 + _e414) << 1u) + _e12);
                                let _e1189 = storage_0_7_[_e1186];
                                let _e1190 = u32(_e1189);
                                let _e1195 = storage_0_7_[(_e1186 + 1u)];
                                let _e1197 = (_e1190 << 3u);
                                let _e1200 = storage_0_6_[_e1197];
                                let _e1205 = storage_0_6_[(_e1197 | 1u)];
                                let _e1210 = storage_0_6_[(_e1197 | 2u)];
                                let _e1212 = (_e1190 * 40u);
                                let _e1217 = storage_0_0_[(_e1212 + 24u)];
                                let _e1222 = storage_0_0_[(_e1212 + 25u)];
                                let _e1227 = storage_0_0_[(_e1212 + 26u)];
                                let _e1235 = (_e1180 + (_e1195 * dot(vec3<f32>(_e37, _e42, _e47), vec3<f32>((_e1200 - _e1217), (_e1205 - _e1222), (_e1210 - _e1227)))));
                                out_u002e_43_ = _e1235;
                                let _e1238 = (_e1182 + 1u);
                                if (_e1238 == _e420) {
                                    delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_5 = _e1235;
                                    break;
                                } else {
                                    delta_u002e_sroa_u002e_0_u002e_0_2 = _e1235;
                                    entry_u002e_sroa_u002e_0_u002e_0_2 = _e1238;
                                    continue;
                                }
                            }
                        }
                        let _e1246 = delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_5;
                        if _e441 {
                            delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                        } else {
                            delta_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                            entry_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                            loop {
                                let _e1254 = delta_u002e_sroa_u002e_0_u002e_0_1;
                                let _e1256 = entry_u002e_sroa_u002e_0_u002e_0_1;
                                let _e1260 = (((_e1256 + _e426) << 1u) + _e12);
                                let _e1263 = storage_0_7_[_e1260];
                                let _e1264 = u32(_e1263);
                                let _e1269 = storage_0_7_[(_e1260 + 1u)];
                                let _e1271 = (_e1264 << 3u);
                                let _e1274 = storage_0_6_[_e1271];
                                let _e1279 = storage_0_6_[(_e1271 | 1u)];
                                let _e1284 = storage_0_6_[(_e1271 | 2u)];
                                let _e1286 = (_e1264 * 40u);
                                let _e1291 = storage_0_0_[(_e1286 + 24u)];
                                let _e1296 = storage_0_0_[(_e1286 + 25u)];
                                let _e1301 = storage_0_0_[(_e1286 + 26u)];
                                let _e1309 = (_e1254 + (_e1269 * dot(vec3<f32>(_e37, _e42, _e47), vec3<f32>((_e1274 - _e1291), (_e1279 - _e1296), (_e1284 - _e1301)))));
                                out_u002e_45_ = _e1309;
                                let _e1312 = (_e1256 + 1u);
                                if (_e1312 == _e432) {
                                    delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1309;
                                    break;
                                } else {
                                    delta_u002e_sroa_u002e_0_u002e_0_1 = _e1309;
                                    entry_u002e_sroa_u002e_0_u002e_0_1 = _e1312;
                                    continue;
                                }
                            }
                        }
                        let _e1322 = delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                        let _e1323 = (_e1246 - _e1322);
                        let _e1325 = select(_e1323, ((_e387 * 0.00999999f) + _e1323), _e443);
                        if _e439 {
                            delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_4 = 0f;
                        } else {
                            delta_u002e_sroa_u002e_0_u002e_0_5 = 0f;
                            entry_u002e_sroa_u002e_0_u002e_0_5 = 0u;
                            loop {
                                let _e1333 = delta_u002e_sroa_u002e_0_u002e_0_5;
                                let _e1335 = entry_u002e_sroa_u002e_0_u002e_0_5;
                                let _e1339 = (((_e1335 + _e414) << 1u) + _e12);
                                let _e1342 = storage_0_7_[_e1339];
                                let _e1343 = u32(_e1342);
                                let _e1348 = storage_0_7_[(_e1339 + 1u)];
                                let _e1350 = (_e1343 << 3u);
                                let _e1353 = storage_0_6_[_e1350];
                                let _e1358 = storage_0_6_[(_e1350 | 1u)];
                                let _e1363 = storage_0_6_[(_e1350 | 2u)];
                                let _e1365 = (_e1343 * 40u);
                                let _e1370 = storage_0_0_[(_e1365 + 24u)];
                                let _e1375 = storage_0_0_[(_e1365 + 25u)];
                                let _e1380 = storage_0_0_[(_e1365 + 26u)];
                                let _e1388 = (_e1333 + (_e1348 * dot(vec3<f32>(_e52, _e57, _e62), vec3<f32>((_e1353 - _e1370), (_e1358 - _e1375), (_e1363 - _e1380)))));
                                out_u002e_48_ = _e1388;
                                let _e1391 = (_e1335 + 1u);
                                if (_e1391 == _e420) {
                                    delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_4 = _e1388;
                                    break;
                                } else {
                                    delta_u002e_sroa_u002e_0_u002e_0_5 = _e1388;
                                    entry_u002e_sroa_u002e_0_u002e_0_5 = _e1391;
                                    continue;
                                }
                            }
                        }
                        let _e1403 = delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_4;
                        if _e441 {
                            delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = 0f;
                        } else {
                            delta_u002e_sroa_u002e_0_u002e_0_3 = 0f;
                            entry_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                            loop {
                                let _e1411 = delta_u002e_sroa_u002e_0_u002e_0_3;
                                let _e1413 = entry_u002e_sroa_u002e_0_u002e_0_3;
                                let _e1417 = (((_e1413 + _e426) << 1u) + _e12);
                                let _e1420 = storage_0_7_[_e1417];
                                let _e1421 = u32(_e1420);
                                let _e1426 = storage_0_7_[(_e1417 + 1u)];
                                let _e1428 = (_e1421 << 3u);
                                let _e1431 = storage_0_6_[_e1428];
                                let _e1436 = storage_0_6_[(_e1428 | 1u)];
                                let _e1441 = storage_0_6_[(_e1428 | 2u)];
                                let _e1443 = (_e1421 * 40u);
                                let _e1448 = storage_0_0_[(_e1443 + 24u)];
                                let _e1453 = storage_0_0_[(_e1443 + 25u)];
                                let _e1458 = storage_0_0_[(_e1443 + 26u)];
                                let _e1466 = (_e1411 + (_e1426 * dot(vec3<f32>(_e52, _e57, _e62), vec3<f32>((_e1431 - _e1448), (_e1436 - _e1453), (_e1441 - _e1458)))));
                                out_u002e_50_ = _e1466;
                                let _e1469 = (_e1413 + 1u);
                                if (_e1469 == _e432) {
                                    delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e1466;
                                    break;
                                } else {
                                    delta_u002e_sroa_u002e_0_u002e_0_3 = _e1466;
                                    entry_u002e_sroa_u002e_0_u002e_0_3 = _e1469;
                                    continue;
                                }
                            }
                        }
                        let _e1483 = delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1;
                        let _e1484 = (_e1403 - _e1483);
                        if _e439 {
                            delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_3 = 0f;
                        } else {
                            delta_u002e_sroa_u002e_0_u002e_0_4 = 0f;
                            entry_u002e_sroa_u002e_0_u002e_0_4 = 0u;
                            loop {
                                let _e1492 = delta_u002e_sroa_u002e_0_u002e_0_4;
                                let _e1494 = entry_u002e_sroa_u002e_0_u002e_0_4;
                                let _e1498 = (((_e1494 + _e414) << 1u) + _e12);
                                let _e1501 = storage_0_7_[_e1498];
                                let _e1502 = u32(_e1501);
                                let _e1507 = storage_0_7_[(_e1498 + 1u)];
                                let _e1509 = (_e1502 << 3u);
                                let _e1512 = storage_0_6_[_e1509];
                                let _e1517 = storage_0_6_[(_e1509 | 1u)];
                                let _e1522 = storage_0_6_[(_e1509 | 2u)];
                                let _e1524 = (_e1502 * 40u);
                                let _e1529 = storage_0_0_[(_e1524 + 24u)];
                                let _e1534 = storage_0_0_[(_e1524 + 25u)];
                                let _e1539 = storage_0_0_[(_e1524 + 26u)];
                                let _e1547 = (_e1492 + (_e1507 * dot(vec3<f32>(_e390, _e393, _e396), vec3<f32>((_e1512 - _e1529), (_e1517 - _e1534), (_e1522 - _e1539)))));
                                out_u002e_52_ = _e1547;
                                let _e1550 = (_e1494 + 1u);
                                if (_e1550 == _e420) {
                                    delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_3 = _e1547;
                                    break;
                                } else {
                                    delta_u002e_sroa_u002e_0_u002e_0_4 = _e1547;
                                    entry_u002e_sroa_u002e_0_u002e_0_4 = _e1550;
                                    continue;
                                }
                            }
                        }
                        let _e1566 = delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_3;
                        if _e441 {
                            delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_2 = 0f;
                        } else {
                            delta_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            entry_u002e_sroa_u002e_0_u002e_0_ = 0u;
                            loop {
                                let _e1574 = delta_u002e_sroa_u002e_0_u002e_0_;
                                let _e1576 = entry_u002e_sroa_u002e_0_u002e_0_;
                                let _e1580 = (((_e1576 + _e426) << 1u) + _e12);
                                let _e1583 = storage_0_7_[_e1580];
                                let _e1584 = u32(_e1583);
                                let _e1589 = storage_0_7_[(_e1580 + 1u)];
                                let _e1591 = (_e1584 << 3u);
                                let _e1594 = storage_0_6_[_e1591];
                                let _e1599 = storage_0_6_[(_e1591 | 1u)];
                                let _e1604 = storage_0_6_[(_e1591 | 2u)];
                                let _e1606 = (_e1584 * 40u);
                                let _e1611 = storage_0_0_[(_e1606 + 24u)];
                                let _e1616 = storage_0_0_[(_e1606 + 25u)];
                                let _e1621 = storage_0_0_[(_e1606 + 26u)];
                                let _e1629 = (_e1574 + (_e1589 * dot(vec3<f32>(_e390, _e393, _e396), vec3<f32>((_e1594 - _e1611), (_e1599 - _e1616), (_e1604 - _e1621)))));
                                out_u002e_54_ = _e1629;
                                let _e1632 = (_e1576 + 1u);
                                if (_e1632 == _e432) {
                                    delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_2 = _e1629;
                                    break;
                                } else {
                                    delta_u002e_sroa_u002e_0_u002e_0_ = _e1629;
                                    entry_u002e_sroa_u002e_0_u002e_0_ = _e1632;
                                    continue;
                                }
                            }
                        }
                        let _e1650 = delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_2;
                        let _e1651 = (_e1566 - _e1650);
                        let _e1653 = (_e1147 + (_e1162 * _e1325));
                        let _e1657 = select(_e1653, 0f, (_e1653 > 0f));
                        let _e1659 = (_e1152 + (_e1167 * _e1484));
                        let _e1661 = (_e1157 + (_e1172 * _e1651));
                        let _e1663 = (_e67 * abs(_e1657));
                        let _e1665 = (_e72 * abs(_e1657));
                        if ((_e1663 <= 0f) | (_e1665 <= 0f)) {
                            if (_e1663 > 0f) {
                                t1_u002e_sroa_u002e_0_u002e_0_ = min(max(_e1659, -(_e1663)), _e1663);
                            } else {
                                t1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                            let _e1680 = t1_u002e_sroa_u002e_0_u002e_0_;
                            if (_e1665 > 0f) {
                                f_u002e_sroa_u002e_5_u002e_0_ = _e1680;
                                f_u002e_sroa_u002e_9_u002e_0_ = min(max(_e1661, -(_e1665)), _e1665);
                            } else {
                                f_u002e_sroa_u002e_5_u002e_0_ = _e1680;
                                f_u002e_sroa_u002e_9_u002e_0_ = 0f;
                            }
                        } else {
                            let _e1691 = (_e1659 / _e1663);
                            let _e1692 = (_e1661 / _e1665);
                            let _e1695 = ((_e1691 * _e1691) + (_e1692 * _e1692));
                            if (_e1695 > 1f) {
                                k_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e1695));
                            } else {
                                k_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            }
                            let _e1705 = k_u002e_sroa_u002e_0_u002e_0_;
                            f_u002e_sroa_u002e_5_u002e_0_ = (_e1659 * _e1705);
                            f_u002e_sroa_u002e_9_u002e_0_ = (_e1661 * _e1705);
                        }
                        let _e1711 = f_u002e_sroa_u002e_5_u002e_0_;
                        let _e1713 = f_u002e_sroa_u002e_9_u002e_0_;
                        if !((sqrt(dot(vec2<f32>(_e1659, _e1661), vec2<f32>(_e1659, _e1661))) <= (_e446 * abs(_e1657)))) {
                            _37_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        } else {
                            if (sqrt(dot(vec2<f32>(_e1484, _e1651), vec2<f32>(_e1484, _e1651))) < 0.00001f) {
                                _37_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            } else {
                                _37_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        }
                        let _e1735 = _37_u002e_sroa_u002e_0_u002e_0_;
                        storage_0_7_[(_e495 + 12u)] = _e1735;
                        if _e443 {
                            if !((abs(_e1325) >= 0.0000001f)) {
                                pen_u002e_sroa_u002e_0_u002e_0_ = _e1162;
                                lam_u002e_sroa_u002e_0_u002e_0_ = _e1147;
                            } else {
                                if (_e1657 < 0f) {
                                    pen_u002e_sroa_u002e_0_u002e_0_ = min((_e1162 + (abs(_e1325) * 10000f)), 10000000000f);
                                    lam_u002e_sroa_u002e_0_u002e_0_ = _e1657;
                                } else {
                                    pen_u002e_sroa_u002e_0_u002e_0_ = _e1162;
                                    lam_u002e_sroa_u002e_0_u002e_0_ = _e1657;
                                }
                            }
                        } else {
                            pen_u002e_sroa_u002e_0_u002e_0_ = _e1162;
                            lam_u002e_sroa_u002e_0_u002e_0_ = _e1147;
                        }
                        let _e1761 = pen_u002e_sroa_u002e_0_u002e_0_;
                        let _e1763 = lam_u002e_sroa_u002e_0_u002e_0_;
                        let _e1765 = (_e67 * abs(_e1657));
                        let _e1767 = (_e72 * abs(_e1657));
                        if ((_e1765 > 0f) & (_e1767 > 0f)) {
                            let _e1773 = (_e1659 / _e1765);
                            let _e1774 = (_e1661 / _e1767);
                            if _e443 {
                                if !((dot(vec2<f32>(_e1773, _e1774), vec2<f32>(_e1773, _e1774)) <= 1f)) {
                                    pen_u002e_sroa_u002e_8_u002e_0_ = _e1172;
                                    pen_u002e_sroa_u002e_5_u002e_0_ = _e1167;
                                    lam_u002e_sroa_u002e_9_u002e_0_ = _e1713;
                                    lam_u002e_sroa_u002e_5_u002e_0_ = _e1711;
                                } else {
                                    if !((abs(_e1484) >= 0.0000001f)) {
                                        pen_u002e_sroa_u002e_5_u002e_1_ = _e1167;
                                    } else {
                                        pen_u002e_sroa_u002e_5_u002e_1_ = min((_e1167 + (abs(_e1484) * 10000f)), 10000000000f);
                                    }
                                    let _e1798 = pen_u002e_sroa_u002e_5_u002e_1_;
                                    if !((abs(_e1651) >= 0.0000001f)) {
                                        pen_u002e_sroa_u002e_8_u002e_0_ = _e1172;
                                        pen_u002e_sroa_u002e_5_u002e_0_ = _e1798;
                                        lam_u002e_sroa_u002e_9_u002e_0_ = _e1713;
                                        lam_u002e_sroa_u002e_5_u002e_0_ = _e1711;
                                    } else {
                                        pen_u002e_sroa_u002e_8_u002e_0_ = min((_e1172 + (abs(_e1651) * 10000f)), 10000000000f);
                                        pen_u002e_sroa_u002e_5_u002e_0_ = _e1798;
                                        lam_u002e_sroa_u002e_9_u002e_0_ = _e1713;
                                        lam_u002e_sroa_u002e_5_u002e_0_ = _e1711;
                                    }
                                }
                            } else {
                                pen_u002e_sroa_u002e_8_u002e_0_ = _e1172;
                                pen_u002e_sroa_u002e_5_u002e_0_ = _e1167;
                                lam_u002e_sroa_u002e_9_u002e_0_ = _e1157;
                                lam_u002e_sroa_u002e_5_u002e_0_ = _e1152;
                            }
                        } else {
                            if _e443 {
                                pen_u002e_sroa_u002e_8_u002e_0_ = _e1172;
                                pen_u002e_sroa_u002e_5_u002e_0_ = _e1167;
                                lam_u002e_sroa_u002e_9_u002e_0_ = _e1713;
                                lam_u002e_sroa_u002e_5_u002e_0_ = _e1711;
                            } else {
                                pen_u002e_sroa_u002e_8_u002e_0_ = _e1172;
                                pen_u002e_sroa_u002e_5_u002e_0_ = _e1167;
                                lam_u002e_sroa_u002e_9_u002e_0_ = _e1157;
                                lam_u002e_sroa_u002e_5_u002e_0_ = _e1152;
                            }
                        }
                        let _e1830 = pen_u002e_sroa_u002e_8_u002e_0_;
                        let _e1832 = pen_u002e_sroa_u002e_5_u002e_0_;
                        let _e1834 = lam_u002e_sroa_u002e_9_u002e_0_;
                        let _e1836 = lam_u002e_sroa_u002e_5_u002e_0_;
                        storage_0_7_[_e1144] = _e1763;
                        storage_0_7_[_e1159] = _e1761;
                        storage_0_7_[_e1149] = _e1836;
                        storage_0_7_[_e1164] = _e1832;
                        storage_0_7_[_e1154] = _e1834;
                        storage_0_7_[_e1169] = _e1830;
                    }
                    let _e1850 = (_e491 + 1u);
                    if (_e1850 == _e408) {
                        break;
                    } else {
                        point_index_u002e_sroa_u002e_0_ = _e1850;
                        continue;
                    }
                }
            }
        }
    }
    let _e1855 = uniform_struct_0_4_.f1_;
    if (global_invocation_id.x < _e1855) {
    } else {
        return;
    }
    let _e1859 = uniform_struct_0_4_.f3_;
    _RINvCs_14ornis_gpu_avbd15joint_dual_laneNtNtCs_16ornis_gpu_shader6access9ReadWriteEB2_(global_invocation_id.x, _e1859);
    return;
}
