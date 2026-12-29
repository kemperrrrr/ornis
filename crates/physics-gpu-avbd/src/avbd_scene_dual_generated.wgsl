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
    var coord_u002e_sroa_u002e_0_u002e_0_: f32;
    var coord_u002e_sroa_u002e_0_u002e_0_1: f32;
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
    var dual: array<u32, 126>;
    var dual2_u002e_sroa_u002e_0_u002e_0_: f32;
    var dual4_u002e_sroa_u002e_0_u002e_0_: f32;
    var dual_u002e_sroa_u002e_0_u002e_0_: f32;
    var dual_u002e_sroa_u002e_0_u002e_0_1: f32;
    var e: array<u32, 3>;
    var e2_: array<u32, 3>;
    var frames: array<u32, 24>;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_0_u002e_0_: u32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_10_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_0_u002e_0_: u32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_10_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_11_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_5_u002e_0_: u32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_6_u002e_0_: u32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_7_u002e_sroa_u002e_0_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_7_u002e_sroa_u002e_5_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_7_u002e_sroa_u002e_6_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_9_u002e_sroa_u002e_0_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_9_u002e_sroa_u002e_5_u002e_0_: f32;
    var gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_9_u002e_sroa_u002e_6_u002e_0_: f32;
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
    var lam_u002e_sroa_u002e_0_u002e_0_: f32;
    var lam_u002e_sroa_u002e_0_u002e_0_1: f32;
    var lam_u002e_sroa_u002e_10_u002e_0_: f32;
    var lam_u002e_sroa_u002e_6_u002e_0_: f32;
    var lam_u002e_sroa_u002e_6_u002e_0_1: f32;
    var lane2_u002e_sroa_u002e_0_u002e_0_: u32;
    var lane_u002e_sroa_u002e_0_u002e_0_: u32;
    var pen: array<u32, 3>;
    var pen_1: array<u32, 3>;
    var pen_a: array<u32, 3>;
    var pen_u002e_sroa_u002e_0_u002e_0_: f32;
    var pen_u002e_sroa_u002e_0_u002e_0_1: f32;
    var pen_u002e_sroa_u002e_10_u002e_0_: f32;
    var pen_u002e_sroa_u002e_6_u002e_0_: f32;
    var pen_u002e_sroa_u002e_6_u002e_0_1: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_1: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_1: f32;
    var spin_u002e_sroa_u002e_6_u002e_0_: f32;
    var spin_u002e_sroa_u002e_6_u002e_0_1: f32;
    var sroa_u002e_0_u002e_0_: u32;
    var sroa_u002e_0_u002e_0_1: u32;
    var state_u002e_sroa_u002e_0_u002e_0_: u32;
    var state_u002e_sroa_u002e_0_u002e_0_1: u32;
    var state_u002e_sroa_u002e_0_u002e_0_2: u32;
    var state_u002e_sroa_u002e_0_u002e_0_3: u32;
    var t1_u002e_sroa_u002e_0_u002e_0_: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_1: f32;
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
            coord_u002e_sroa_u002e_0_u002e_0_1 = (_e370 + (_e371 - (floor(((_e371 + 3.1415927f) / 6.2831855f)) * 6.2831855f)));
        } else {
            coord_u002e_sroa_u002e_0_u002e_0_1 = _e360;
        }
        let _e384 = coord_u002e_sroa_u002e_0_u002e_0_1;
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
            coord_u002e_sroa_u002e_0_u002e_0_ = (_e724 + (_e725 - (floor(((_e725 + 3.1415927f) / 6.2831855f)) * 6.2831855f)));
        } else {
            coord_u002e_sroa_u002e_0_u002e_0_ = _e714;
        }
        let _e738 = coord_u002e_sroa_u002e_0_u002e_0_;
        let _e743 = storage_0_7_[(_e14 + 82u)];
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_7_u002e_sroa_u002e_0_u002e_0_ = _e585;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_7_u002e_sroa_u002e_5_u002e_0_ = _e587;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_7_u002e_sroa_u002e_6_u002e_0_ = _e589;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_ = _e610;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_ = _e616;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_ = _e622;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_9_u002e_sroa_u002e_0_u002e_0_ = _e643;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_9_u002e_sroa_u002e_5_u002e_0_ = _e649;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_9_u002e_sroa_u002e_6_u002e_0_ = _e655;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_0_u002e_0_ = _e231;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_5_u002e_0_ = _e233;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_6_u002e_0_ = _e235;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_ = _e256;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_ = _e262;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_ = _e268;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_0_u002e_0_ = _e289;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_5_u002e_0_ = _e295;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_6_u002e_0_ = _e301;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_11_u002e_0_ = _e738;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_10_u002e_0_ = _e714;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_6_u002e_0_ = select(0u, 1u, _e411);
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_5_u002e_0_ = _e403;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_0_u002e_0_ = _e397;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_0_ = _e384;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_10_u002e_0_ = _e360;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_6_u002e_0_ = select(0u, 1u, _e57);
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_5_u002e_0_ = _e49;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_0_u002e_0_ = _e43;
        gear_u002e_sroa_u002e_4_u002e_0_ = _e743;
    } else {
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_7_u002e_sroa_u002e_0_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_7_u002e_sroa_u002e_5_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_7_u002e_sroa_u002e_6_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_9_u002e_sroa_u002e_0_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_9_u002e_sroa_u002e_5_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_9_u002e_sroa_u002e_6_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_0_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_5_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_6_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_0_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_5_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_6_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_11_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_10_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_6_u002e_0_ = 0u;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_5_u002e_0_ = 0u;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_0_u002e_0_ = 0u;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_10_u002e_0_ = 0f;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_6_u002e_0_ = 0u;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_5_u002e_0_ = 0u;
        gear_u002e_sroa_u002e_0_u002e_sroa_u002e_0_u002e_0_ = 0u;
        gear_u002e_sroa_u002e_4_u002e_0_ = 0f;
    }
    let _e832 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_7_u002e_sroa_u002e_0_u002e_0_;
    let _e834 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_7_u002e_sroa_u002e_5_u002e_0_;
    let _e836 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_7_u002e_sroa_u002e_6_u002e_0_;
    let _e838 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_;
    let _e840 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_;
    let _e842 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_;
    let _e844 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_9_u002e_sroa_u002e_0_u002e_0_;
    let _e846 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_9_u002e_sroa_u002e_5_u002e_0_;
    let _e848 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_9_u002e_sroa_u002e_6_u002e_0_;
    let _e850 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_0_u002e_0_;
    let _e852 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_5_u002e_0_;
    let _e854 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_sroa_u002e_6_u002e_0_;
    let _e856 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_;
    let _e858 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_;
    let _e860 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_;
    let _e862 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_0_u002e_0_;
    let _e864 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_5_u002e_0_;
    let _e866 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_sroa_u002e_6_u002e_0_;
    let _e868 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_11_u002e_0_;
    let _e870 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_10_u002e_0_;
    let _e872 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_6_u002e_0_;
    let _e874 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_5_u002e_0_;
    let _e876 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_sroa_u002e_0_u002e_0_;
    let _e878 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_0_;
    let _e880 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_10_u002e_0_;
    let _e882 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_6_u002e_0_;
    let _e884 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_5_u002e_0_;
    let _e886 = gear_u002e_sroa_u002e_0_u002e_sroa_u002e_0_u002e_0_;
    let _e888 = gear_u002e_sroa_u002e_4_u002e_0_;
    let _e889 = u32(_e22);
    let _e890 = u32(_e17);
    let _e892 = (_e890 * 40u);
    let _e894 = (_e890 << 3u);
    let _e897 = storage_0_6_[_e894];
    let _e902 = storage_0_6_[(_e894 | 1u)];
    let _e907 = storage_0_6_[(_e894 | 2u)];
    let _e912 = storage_0_0_[(_e892 + 24u)];
    let _e917 = storage_0_0_[(_e892 + 25u)];
    let _e922 = storage_0_0_[(_e892 + 26u)];
    let _e927 = storage_0_6_[(_e894 | 4u)];
    let _e932 = storage_0_6_[(_e894 | 5u)];
    let _e937 = storage_0_6_[(_e894 | 6u)];
    let _e942 = storage_0_6_[(_e894 | 7u)];
    let _e947 = storage_0_0_[(_e892 + 28u)];
    let _e952 = storage_0_0_[(_e892 + 29u)];
    let _e957 = storage_0_0_[(_e892 + 30u)];
    let _e962 = storage_0_0_[(_e892 + 31u)];
    let _e970 = ((_e937 * _e952) + (((_e927 * _e962) - (_e942 * _e947)) - (_e932 * _e957)));
    let _e977 = ((((_e927 * _e957) - (_e942 * _e952)) + (_e932 * _e962)) - (_e937 * _e947));
    let _e984 = ((_e937 * _e962) + ((_e932 * _e947) + ((_e927 * -(_e952)) - (_e942 * _e957))));
    let _e991 = ((_e937 * _e957) + ((_e932 * _e952) + ((_e927 * _e947) + (_e942 * _e962))));
    let _e993 = (_e991 < 0f);
    let _e997 = select(_e984, -(_e984), _e993);
    let _e998 = select(_e977, -(_e977), _e993);
    let _e999 = select(_e970, -(_e970), _e993);
    let _e1001 = length(vec3<f32>(_e999, _e998, _e997));
    if (_e1001 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_1 = 0f;
    } else {
        let _e1013 = (atan2(_e1001, abs(_e991)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_1 = ((_e999 * _e1013) / _e1001);
        spin_u002e_sroa_u002e_5_u002e_0_1 = ((_e998 * _e1013) / _e1001);
        spin_u002e_sroa_u002e_6_u002e_0_1 = ((_e997 * _e1013) / _e1001);
    }
    let _e1024 = spin_u002e_sroa_u002e_0_u002e_0_1;
    let _e1026 = spin_u002e_sroa_u002e_5_u002e_0_1;
    let _e1028 = spin_u002e_sroa_u002e_6_u002e_0_1;
    let _e1030 = (_e889 * 40u);
    let _e1032 = (_e889 << 3u);
    let _e1035 = storage_0_6_[_e1032];
    let _e1040 = storage_0_6_[(_e1032 | 1u)];
    let _e1045 = storage_0_6_[(_e1032 | 2u)];
    let _e1050 = storage_0_0_[(_e1030 + 24u)];
    let _e1055 = storage_0_0_[(_e1030 + 25u)];
    let _e1060 = storage_0_0_[(_e1030 + 26u)];
    let _e1065 = storage_0_6_[(_e1032 | 4u)];
    let _e1070 = storage_0_6_[(_e1032 | 5u)];
    let _e1075 = storage_0_6_[(_e1032 | 6u)];
    let _e1080 = storage_0_6_[(_e1032 | 7u)];
    let _e1085 = storage_0_0_[(_e1030 + 28u)];
    let _e1090 = storage_0_0_[(_e1030 + 29u)];
    let _e1095 = storage_0_0_[(_e1030 + 30u)];
    let _e1100 = storage_0_0_[(_e1030 + 31u)];
    let _e1108 = ((_e1075 * _e1090) + (((_e1065 * _e1100) - (_e1080 * _e1085)) - (_e1070 * _e1095)));
    let _e1115 = ((((_e1065 * _e1095) - (_e1080 * _e1090)) + (_e1070 * _e1100)) - (_e1075 * _e1085));
    let _e1122 = ((_e1075 * _e1100) + ((_e1070 * _e1085) + ((_e1065 * -(_e1090)) - (_e1080 * _e1095))));
    let _e1129 = ((_e1075 * _e1095) + ((_e1070 * _e1090) + ((_e1065 * _e1085) + (_e1080 * _e1100))));
    let _e1131 = (_e1129 < 0f);
    let _e1135 = select(_e1122, -(_e1122), _e1131);
    let _e1136 = select(_e1115, -(_e1115), _e1131);
    let _e1137 = select(_e1108, -(_e1108), _e1131);
    let _e1139 = length(vec3<f32>(_e1137, _e1136, _e1135));
    if (_e1139 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_ = 0f;
    } else {
        let _e1151 = (atan2(_e1139, abs(_e1129)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_ = ((_e1137 * _e1151) / _e1139);
        spin_u002e_sroa_u002e_5_u002e_0_ = ((_e1136 * _e1151) / _e1139);
        spin_u002e_sroa_u002e_6_u002e_0_ = ((_e1135 * _e1151) / _e1139);
    }
    let _e1162 = spin_u002e_sroa_u002e_0_u002e_0_;
    let _e1164 = spin_u002e_sroa_u002e_5_u002e_0_;
    let _e1166 = spin_u002e_sroa_u002e_6_u002e_0_;
    let _e1171 = storage_0_7_[(_e14 + 4u)];
    let _e1176 = storage_0_7_[(_e14 + 5u)];
    let _e1181 = storage_0_7_[(_e14 + 6u)];
    let _e1186 = storage_0_7_[(_e14 + 7u)];
    let _e1191 = storage_0_7_[(_e14 + 8u)];
    let _e1196 = storage_0_7_[(_e14 + 9u)];
    let _e1201 = storage_0_7_[(_e14 + 10u)];
    let _e1206 = storage_0_7_[(_e14 + 11u)];
    let _e1211 = storage_0_7_[(_e14 + 12u)];
    let _e1216 = storage_0_7_[(_e14 + 13u)];
    let _e1221 = storage_0_7_[(_e14 + 14u)];
    let _e1226 = storage_0_7_[(_e14 + 15u)];
    let _e1231 = storage_0_7_[(_e14 + 16u)];
    let _e1236 = storage_0_7_[(_e14 + 32u)];
    let _e1241 = storage_0_7_[(_e14 + 33u)];
    let _e1246 = storage_0_7_[(_e14 + 34u)];
    let _e1251 = storage_0_7_[(_e14 + 35u)];
    let _e1256 = storage_0_7_[(_e14 + 36u)];
    let _e1261 = storage_0_7_[(_e14 + 37u)];
    let _e1266 = storage_0_7_[(_e14 + 29u)];
    let _e1271 = storage_0_7_[(_e14 + 30u)];
    let _e1276 = storage_0_7_[(_e14 + 31u)];
    let _e1278 = (_e14 + 42u);
    let _e1281 = storage_0_7_[_e1278];
    let _e1286 = storage_0_7_[(_e14 + 44u)];
    let _e1291 = storage_0_7_[(_e14 + 45u)];
    let _e1296 = storage_0_7_[(_e14 + 46u)];
    let _e1302 = storage_0_0_[(_e892 | 3u)];
    let _e1307 = storage_0_0_[(_e1030 | 3u)];
    let _e1312 = storage_0_7_[(_e14 + 47u)];
    let _e1317 = storage_0_7_[(_e14 + 48u)];
    let _e1322 = storage_0_7_[(_e14 + 49u)];
    let _e1327 = storage_0_7_[(_e14 + 50u)];
    let _e1332 = storage_0_7_[(_e14 + 51u)];
    let _e1337 = storage_0_7_[(_e14 + 52u)];
    let _e1342 = storage_0_7_[(_e14 + 53u)];
    let _e1347 = storage_0_7_[(_e14 + 54u)];
    let _e1352 = storage_0_7_[(_e14 + 55u)];
    let _e1358 = storage_0_7_[(_e14 + 56u)];
    let _e1364 = storage_0_7_[(_e14 + 57u)];
    let _e1370 = storage_0_7_[(_e14 + 58u)];
    let _e1375 = storage_0_7_[(_e14 + 59u)];
    let _e1380 = storage_0_7_[(_e14 + 60u)];
    let _e1385 = storage_0_7_[(_e14 + 61u)];
    let _e1390 = storage_0_7_[(_e14 + 62u)];
    let _e1395 = storage_0_7_[(_e14 + 63u)];
    let _e1400 = storage_0_7_[(_e14 + 64u)];
    let _e1406 = storage_0_7_[(_e14 + 65u)];
    let _e1412 = storage_0_7_[(_e14 + 66u)];
    let _e1418 = storage_0_7_[(_e14 + 67u)];
    let _e1423 = storage_0_7_[(_e14 + 68u)];
    let _e1428 = storage_0_7_[(_e14 + 69u)];
    let _e1433 = storage_0_7_[(_e14 + 70u)];
    let _e1438 = storage_0_7_[(_e14 + 71u)];
    let _e1443 = storage_0_7_[(_e14 + 72u)];
    let _e1445 = (_e14 + 73u);
    let _e1448 = storage_0_7_[_e1445];
    let _e1453 = storage_0_7_[(_e14 + 74u)];
    let _e1458 = storage_0_7_[(_e14 + 75u)];
    let _e1460 = (_e14 + 76u);
    let _e1463 = storage_0_7_[_e1460];
    let _e1468 = storage_0_7_[(_e14 + 77u)];
    let _e1473 = storage_0_7_[(_e14 + 78u)];
    let _e1475 = (0u + 28u);
    dual[_e1475] = bitcast<u32>(_e927);
    let _e1480 = (0u + 29u);
    dual[_e1480] = bitcast<u32>(_e932);
    let _e1485 = (0u + 30u);
    dual[_e1485] = bitcast<u32>(_e937);
    let _e1490 = (0u + 31u);
    dual[_e1490] = bitcast<u32>(_e942);
    dual[(0u + 32u)] = bitcast<u32>(_e947);
    dual[(0u + 33u)] = bitcast<u32>(_e952);
    dual[(0u + 34u)] = bitcast<u32>(_e957);
    dual[(0u + 35u)] = bitcast<u32>(_e962);
    dual[(0u + 36u)] = bitcast<u32>(_e897);
    dual[(0u + 37u)] = bitcast<u32>(_e902);
    dual[(0u + 38u)] = bitcast<u32>(_e907);
    dual[(0u + 39u)] = bitcast<u32>(_e912);
    dual[(0u + 40u)] = bitcast<u32>(_e917);
    dual[(0u + 41u)] = bitcast<u32>(_e922);
    dual[(0u + 42u)] = bitcast<u32>(_e1024);
    dual[(0u + 43u)] = bitcast<u32>(_e1026);
    dual[(0u + 44u)] = bitcast<u32>(_e1028);
    let _e1560 = (0u + 45u);
    dual[_e1560] = bitcast<u32>(_e1065);
    let _e1565 = (0u + 46u);
    dual[_e1565] = bitcast<u32>(_e1070);
    let _e1570 = (0u + 47u);
    dual[_e1570] = bitcast<u32>(_e1075);
    let _e1575 = (0u + 48u);
    dual[_e1575] = bitcast<u32>(_e1080);
    dual[(0u + 49u)] = bitcast<u32>(_e1085);
    dual[(0u + 50u)] = bitcast<u32>(_e1090);
    dual[(0u + 51u)] = bitcast<u32>(_e1095);
    dual[(0u + 52u)] = bitcast<u32>(_e1100);
    dual[(0u + 53u)] = bitcast<u32>(_e1035);
    dual[(0u + 54u)] = bitcast<u32>(_e1040);
    dual[(0u + 55u)] = bitcast<u32>(_e1045);
    dual[(0u + 56u)] = bitcast<u32>(_e1050);
    dual[(0u + 57u)] = bitcast<u32>(_e1055);
    dual[(0u + 58u)] = bitcast<u32>(_e1060);
    dual[(0u + 59u)] = bitcast<u32>(_e1162);
    dual[(0u + 60u)] = bitcast<u32>(_e1164);
    dual[(0u + 61u)] = bitcast<u32>(_e1166);
    dual[(0u + 62u)] = _e890;
    dual[(0u + 63u)] = _e889;
    let _e1653 = (0u + 64u);
    dual[_e1653] = bitcast<u32>(_e1171);
    let _e1658 = (0u + 65u);
    dual[_e1658] = bitcast<u32>(_e1176);
    let _e1663 = (0u + 66u);
    dual[_e1663] = bitcast<u32>(_e1181);
    let _e1668 = (0u + 67u);
    dual[_e1668] = bitcast<u32>(_e1186);
    let _e1673 = (0u + 68u);
    dual[_e1673] = bitcast<u32>(_e1191);
    let _e1678 = (0u + 69u);
    dual[_e1678] = bitcast<u32>(_e1196);
    let _e1683 = (0u + 70u);
    dual[_e1683] = bitcast<u32>(_e1201);
    let _e1688 = (0u + 71u);
    dual[_e1688] = bitcast<u32>(_e1206);
    let _e1693 = (0u + 72u);
    dual[_e1693] = bitcast<u32>(_e1211);
    let _e1698 = (0u + 24u);
    dual[_e1698] = bitcast<u32>(_e1216);
    let _e1703 = (0u + 25u);
    dual[_e1703] = bitcast<u32>(_e1221);
    let _e1708 = (0u + 26u);
    dual[_e1708] = bitcast<u32>(_e1226);
    let _e1713 = (0u + 27u);
    dual[_e1713] = bitcast<u32>(_e1231);
    let _e1718 = (0u + 73u);
    dual[_e1718] = _e28;
    let _e1722 = (0u + 74u);
    dual[_e1722] = bitcast<u32>(_e1236);
    let _e1727 = (0u + 75u);
    dual[_e1727] = bitcast<u32>(_e1241);
    let _e1732 = (0u + 76u);
    dual[_e1732] = bitcast<u32>(_e1246);
    let _e1737 = (0u + 77u);
    dual[_e1737] = bitcast<u32>(_e1251);
    let _e1742 = (0u + 78u);
    dual[_e1742] = bitcast<u32>(_e1256);
    let _e1747 = (0u + 79u);
    dual[_e1747] = bitcast<u32>(_e1261);
    let _e1752 = (0u + 80u);
    dual[_e1752] = bitcast<u32>(_e1266);
    let _e1757 = (0u + 81u);
    dual[_e1757] = bitcast<u32>(_e1271);
    let _e1762 = (0u + 82u);
    dual[_e1762] = bitcast<u32>(_e1276);
    let _e1767 = (0u + 83u);
    dual[_e1767] = bitcast<u32>(_e1281);
    dual[(0u + 84u)] = bitcast<u32>(_e1286);
    dual[(0u + 85u)] = bitcast<u32>(_e1291);
    dual[(0u + 86u)] = u32(_e1296);
    dual[(0u + 87u)] = bitcast<u32>(_e1302);
    dual[(0u + 88u)] = bitcast<u32>(_e1307);
    let _e1796 = (0u + 89u);
    dual[_e1796] = bitcast<u32>(_e1312);
    let _e1801 = (0u + 90u);
    dual[_e1801] = bitcast<u32>(_e1317);
    let _e1806 = (0u + 91u);
    dual[_e1806] = bitcast<u32>(_e1322);
    let _e1811 = (0u + 92u);
    dual[_e1811] = bitcast<u32>(_e1327);
    let _e1816 = (0u + 93u);
    dual[_e1816] = bitcast<u32>(_e1332);
    let _e1821 = (0u + 94u);
    dual[_e1821] = bitcast<u32>(_e1337);
    let _e1826 = (0u + 95u);
    dual[_e1826] = bitcast<u32>(_e1342);
    dual[(0u + 96u)] = bitcast<u32>(_e1347);
    dual[0u] = bitcast<u32>(_e1448);
    dual[(0u + 1u)] = bitcast<u32>(_e1453);
    dual[(0u + 2u)] = bitcast<u32>(_e1458);
    dual[(0u + 3u)] = bitcast<u32>(_e1463);
    dual[(0u + 4u)] = bitcast<u32>(_e1468);
    dual[(0u + 5u)] = bitcast<u32>(_e1473);
    let _e1864 = (0u + 6u);
    dual[_e1864] = u32(_e1352);
    dual[(0u + 7u)] = u32(_e1358);
    dual[(0u + 8u)] = u32(_e1364);
    let _e1876 = (0u + 9u);
    dual[_e1876] = bitcast<u32>(_e1370);
    dual[(0u + 10u)] = bitcast<u32>(_e1375);
    dual[(0u + 11u)] = bitcast<u32>(_e1380);
    let _e1891 = (0u + 12u);
    dual[_e1891] = bitcast<u32>(_e1385);
    dual[(0u + 13u)] = bitcast<u32>(_e1390);
    dual[(0u + 14u)] = bitcast<u32>(_e1395);
    let _e1906 = (0u + 15u);
    dual[_e1906] = u32(_e1400);
    dual[(0u + 16u)] = u32(_e1406);
    dual[(0u + 17u)] = u32(_e1412);
    let _e1918 = (0u + 18u);
    dual[_e1918] = bitcast<u32>(_e1418);
    dual[(0u + 19u)] = bitcast<u32>(_e1423);
    dual[(0u + 20u)] = bitcast<u32>(_e1428);
    let _e1933 = (0u + 21u);
    dual[_e1933] = bitcast<u32>(_e1433);
    dual[(0u + 22u)] = bitcast<u32>(_e1438);
    dual[(0u + 23u)] = bitcast<u32>(_e1443);
    dual[(0u + 97u)] = _e886;
    dual[(0u + 98u)] = _e884;
    dual[(0u + 99u)] = _e882;
    dual[(0u + 100u)] = bitcast<u32>(_e850);
    dual[(0u + 101u)] = bitcast<u32>(_e852);
    dual[(0u + 102u)] = bitcast<u32>(_e854);
    dual[(0u + 103u)] = bitcast<u32>(_e856);
    dual[(0u + 104u)] = bitcast<u32>(_e858);
    dual[(0u + 105u)] = bitcast<u32>(_e860);
    dual[(0u + 106u)] = bitcast<u32>(_e862);
    dual[(0u + 107u)] = bitcast<u32>(_e864);
    dual[(0u + 108u)] = bitcast<u32>(_e866);
    dual[(0u + 109u)] = bitcast<u32>(_e880);
    dual[(0u + 110u)] = bitcast<u32>(_e878);
    dual[(0u + 111u)] = _e876;
    dual[(0u + 112u)] = _e874;
    dual[(0u + 113u)] = _e872;
    dual[(0u + 114u)] = bitcast<u32>(_e832);
    dual[(0u + 115u)] = bitcast<u32>(_e834);
    dual[(0u + 116u)] = bitcast<u32>(_e836);
    dual[(0u + 117u)] = bitcast<u32>(_e838);
    dual[(0u + 118u)] = bitcast<u32>(_e840);
    dual[(0u + 119u)] = bitcast<u32>(_e842);
    dual[(0u + 120u)] = bitcast<u32>(_e844);
    dual[(0u + 121u)] = bitcast<u32>(_e846);
    dual[(0u + 122u)] = bitcast<u32>(_e848);
    dual[(0u + 123u)] = bitcast<u32>(_e870);
    dual[(0u + 124u)] = bitcast<u32>(_e868);
    dual[(0u + 125u)] = bitcast<u32>(_e888);
    let _e2087 = (0u + 32u);
    let _e2089 = (0u + 33u);
    let _e2091 = (0u + 34u);
    let _e2093 = (0u + 35u);
    let _e2095 = (0u + 49u);
    let _e2097 = (0u + 50u);
    let _e2099 = (0u + 51u);
    let _e2101 = (0u + 52u);
    let _e2104 = dual[_e2101];
    let _e2105 = bitcast<f32>(_e2104);
    let _e2108 = dual[_e2099];
    let _e2109 = bitcast<f32>(_e2108);
    let _e2112 = dual[_e2097];
    let _e2113 = bitcast<f32>(_e2112);
    let _e2116 = dual[_e2095];
    let _e2117 = bitcast<f32>(_e2116);
    let _e2120 = dual[_e2093];
    let _e2121 = bitcast<f32>(_e2120);
    let _e2124 = dual[_e2091];
    let _e2125 = bitcast<f32>(_e2124);
    let _e2128 = dual[_e2089];
    let _e2129 = bitcast<f32>(_e2128);
    let _e2132 = dual[_e2087];
    let _e2133 = bitcast<f32>(_e2132);
    let _e2136 = dual[_e1575];
    let _e2137 = bitcast<f32>(_e2136);
    let _e2140 = dual[_e1570];
    let _e2141 = bitcast<f32>(_e2140);
    let _e2144 = dual[_e1565];
    let _e2145 = bitcast<f32>(_e2144);
    let _e2148 = dual[_e1560];
    let _e2149 = bitcast<f32>(_e2148);
    let _e2152 = dual[_e1490];
    let _e2153 = bitcast<f32>(_e2152);
    let _e2156 = dual[_e1485];
    let _e2157 = bitcast<f32>(_e2156);
    let _e2160 = dual[_e1480];
    let _e2161 = bitcast<f32>(_e2160);
    let _e2164 = dual[_e1475];
    let _e2165 = bitcast<f32>(_e2164);
    let _e2170 = (((_e1181 * _e2161) - (_e1176 * _e2157)) + (_e1171 * _e2153));
    let _e2175 = (((_e1171 * _e2157) - (_e1181 * _e2165)) + (_e1176 * _e2153));
    let _e2180 = (((_e1176 * _e2165) - (_e1171 * _e2161)) + (_e1181 * _e2153));
    let _e2186 = (_e1171 + (((_e2161 * _e2180) - (_e2157 * _e2175)) * 2f));
    let _e2192 = (_e1176 + (((_e2157 * _e2170) - (_e2165 * _e2180)) * 2f));
    let _e2198 = (_e1181 + (((_e2165 * _e2175) - (_e2161 * _e2170)) * 2f));
    let _e2203 = (((_e1196 * _e2145) - (_e1191 * _e2141)) + (_e1186 * _e2137));
    let _e2208 = (((_e1186 * _e2141) - (_e1196 * _e2149)) + (_e1191 * _e2137));
    let _e2213 = (((_e1191 * _e2149) - (_e1186 * _e2145)) + (_e1196 * _e2137));
    let _e2219 = (_e1186 + (((_e2145 * _e2213) - (_e2141 * _e2208)) * 2f));
    let _e2225 = (_e1191 + (((_e2141 * _e2203) - (_e2149 * _e2213)) * 2f));
    let _e2231 = (_e1196 + (((_e2149 * _e2208) - (_e2145 * _e2203)) * 2f));
    let _e2236 = (((_e1181 * _e2129) - (_e1176 * _e2125)) + (_e1171 * _e2121));
    let _e2241 = (((_e1171 * _e2125) - (_e1181 * _e2133)) + (_e1176 * _e2121));
    let _e2246 = (((_e1176 * _e2133) - (_e1171 * _e2129)) + (_e1181 * _e2121));
    let _e2252 = (_e1171 + (((_e2129 * _e2246) - (_e2125 * _e2241)) * 2f));
    let _e2258 = (_e1176 + (((_e2125 * _e2236) - (_e2133 * _e2246)) * 2f));
    let _e2264 = (_e1181 + (((_e2133 * _e2241) - (_e2129 * _e2236)) * 2f));
    let _e2269 = (((_e1196 * _e2113) - (_e1191 * _e2109)) + (_e1186 * _e2105));
    let _e2274 = (((_e1186 * _e2109) - (_e1196 * _e2117)) + (_e1191 * _e2105));
    let _e2279 = (((_e1191 * _e2117) - (_e1186 * _e2113)) + (_e1196 * _e2105));
    let _e2285 = (_e1186 + (((_e2113 * _e2279) - (_e2109 * _e2274)) * 2f));
    let _e2291 = (_e1191 + (((_e2109 * _e2269) - (_e2117 * _e2279)) * 2f));
    let _e2297 = (_e1196 + (((_e2117 * _e2274) - (_e2113 * _e2269)) * 2f));
    let _e2302 = (((_e1211 * _e2161) - (_e1206 * _e2157)) + (_e1201 * _e2153));
    let _e2307 = (((_e1201 * _e2157) - (_e1211 * _e2165)) + (_e1206 * _e2153));
    let _e2312 = (((_e1206 * _e2165) - (_e1201 * _e2161)) + (_e1211 * _e2153));
    let _e2318 = (_e1201 + (((_e2161 * _e2312) - (_e2157 * _e2307)) * 2f));
    let _e2324 = (_e1206 + (((_e2157 * _e2302) - (_e2165 * _e2312)) * 2f));
    let _e2330 = (_e1211 + (((_e2165 * _e2307) - (_e2161 * _e2302)) * 2f));
    let _e2335 = (((_e1211 * _e2129) - (_e1206 * _e2125)) + (_e1201 * _e2121));
    let _e2340 = (((_e1201 * _e2125) - (_e1211 * _e2133)) + (_e1206 * _e2121));
    let _e2345 = (((_e1206 * _e2133) - (_e1201 * _e2129)) + (_e1211 * _e2121));
    let _e2351 = (_e1201 + (((_e2129 * _e2345) - (_e2125 * _e2340)) * 2f));
    let _e2357 = (_e1206 + (((_e2125 * _e2335) - (_e2133 * _e2345)) * 2f));
    let _e2363 = (_e1211 + (((_e2133 * _e2340) - (_e2129 * _e2335)) * 2f));
    let _e2365 = (_e28 == 1u);
    frames[0u] = bitcast<u32>(_e2186);
    frames[(0u + 1u)] = bitcast<u32>(_e2192);
    frames[(0u + 2u)] = bitcast<u32>(_e2198);
    let _e2392 = (0u + 3u);
    frames[_e2392] = bitcast<u32>(_e2219);
    frames[(0u + 4u)] = bitcast<u32>(_e2225);
    frames[(0u + 5u)] = bitcast<u32>(_e2231);
    let _e2407 = (0u + 6u);
    frames[_e2407] = bitcast<u32>(_e2252);
    frames[(0u + 7u)] = bitcast<u32>(_e2258);
    frames[(0u + 8u)] = bitcast<u32>(_e2264);
    let _e2422 = (0u + 9u);
    frames[_e2422] = bitcast<u32>(_e2285);
    frames[(0u + 10u)] = bitcast<u32>(_e2291);
    frames[(0u + 11u)] = bitcast<u32>(_e2297);
    let _e2437 = (0u + 12u);
    frames[_e2437] = bitcast<u32>(_e2318);
    frames[(0u + 13u)] = bitcast<u32>(_e2324);
    frames[(0u + 14u)] = bitcast<u32>(_e2330);
    let _e2452 = (0u + 15u);
    frames[_e2452] = bitcast<u32>(_e2351);
    frames[(0u + 16u)] = bitcast<u32>(_e2357);
    frames[(0u + 17u)] = bitcast<u32>(_e2363);
    frames[(0u + 18u)] = bitcast<u32>(select(0f, _e2318, _e2365));
    frames[(0u + 19u)] = bitcast<u32>(select(0f, _e2324, _e2365));
    frames[(0u + 20u)] = bitcast<u32>(select(0f, _e2330, _e2365));
    frames[(0u + 21u)] = bitcast<u32>(select(0f, _e2351, _e2365));
    frames[(0u + 22u)] = bitcast<u32>(select(0f, _e2357, _e2365));
    frames[(0u + 23u)] = bitcast<u32>(select(0f, _e2363, _e2365));
    let _e2498 = dual[_e1718];
    if (_e2498 == 10u) {
        let _e2505 = dual[(0u + 110u)];
        let _e2511 = dual[(0u + 124u)];
        let _e2517 = dual[_e1752];
        let _e2519 = ((bitcast<f32>(_e2505) + (_e888 * bitcast<f32>(_e2511))) - bitcast<f32>(_e2517));
        if !((abs(_e2519) >= 0.0000001f)) {
            return;
        }
        let _e2525 = (_e14 + 17u);
        let _e2528 = storage_0_7_[_e2525];
        let _e2530 = (_e14 + 20u);
        let _e2533 = storage_0_7_[_e2530];
        storage_0_7_[_e2525] = (_e2528 + (_e2519 * _e2533));
        storage_0_7_[_e2530] = min((_e2533 + (abs(_e2519) * 10000f)), 10000f);
    } else {
        let _e2547 = (_e14 + 17u);
        let _e2550 = storage_0_7_[_e2547];
        let _e2552 = (_e14 + 18u);
        let _e2555 = storage_0_7_[_e2552];
        let _e2557 = (_e14 + 19u);
        let _e2560 = storage_0_7_[_e2557];
        lam_1[0u] = bitcast<u32>(_e2550);
        lam_1[(0u + 1u)] = bitcast<u32>(_e2555);
        let _e2570 = (0u + 2u);
        lam_1[_e2570] = bitcast<u32>(_e2560);
        let _e2575 = (_e14 + 20u);
        let _e2578 = storage_0_7_[_e2575];
        let _e2580 = (_e14 + 21u);
        let _e2583 = storage_0_7_[_e2580];
        let _e2585 = (_e14 + 22u);
        let _e2588 = storage_0_7_[_e2585];
        pen_1[0u] = bitcast<u32>(_e2578);
        pen_1[(0u + 1u)] = bitcast<u32>(_e2583);
        let _e2598 = (0u + 2u);
        pen_1[_e2598] = bitcast<u32>(_e2588);
        let _e2604 = dual[_e1718];
        switch _e2604 {
            case 6u, 7u: {
            }
            case 4u, 5u: {
                let _e2609 = dual[(0u + 36u)];
                let _e2616 = dual[(0u + 53u)];
                let _e2624 = dual[(0u + 37u)];
                let _e2631 = dual[(0u + 54u)];
                let _e2639 = dual[(0u + 38u)];
                let _e2646 = dual[(0u + 55u)];
                let _e2654 = dual[(0u + 39u)];
                let _e2661 = dual[(0u + 56u)];
                let _e2669 = dual[(0u + 40u)];
                let _e2676 = dual[(0u + 57u)];
                let _e2684 = dual[(0u + 41u)];
                let _e2691 = dual[(0u + 58u)];
                let _e2696 = length(vec3<f32>((((_e2186 + bitcast<f32>(_e2609)) - bitcast<f32>(_e2616)) - _e2219), (((_e2192 + bitcast<f32>(_e2624)) - bitcast<f32>(_e2631)) - _e2225), (((_e2198 + bitcast<f32>(_e2639)) - bitcast<f32>(_e2646)) - _e2231)));
                let _e2698 = length(vec3<f32>((((_e2252 + bitcast<f32>(_e2654)) - bitcast<f32>(_e2661)) - _e2285), (((_e2258 + bitcast<f32>(_e2669)) - bitcast<f32>(_e2676)) - _e2291), (((_e2264 + bitcast<f32>(_e2684)) - bitcast<f32>(_e2691)) - _e2297)));
                let _e2703 = dual[_e1752];
                let _e2704 = bitcast<f32>(_e2703);
                if (_e2604 == 5u) {
                    if !((_e2696 <= _e2704)) {
                        let _e2711 = ((_e2696 - _e2704) - ((_e2698 - _e2704) * 0.99f));
                        if !((abs(_e2711) >= 0.0000001f)) {
                        } else {
                            lam_1[0u] = bitcast<u32>(max((_e2550 + (_e2578 * _e2711)), 0f));
                            u002e_sink = min((_e2578 + (abs(_e2711) * 10000f)), 10000f);
                            let _e2731 = u002e_sink;
                            pen_1[0u] = bitcast<u32>(_e2731);
                        }
                        let _e2737 = lam_1[0u];
                        storage_0_7_[_e2547] = bitcast<f32>(_e2737);
                        let _e2743 = pen_1[0u];
                        storage_0_7_[_e2575] = bitcast<f32>(_e2743);
                    } else {
                        storage_0_7_[_e2547] = 0f;
                    }
                } else {
                    let _e2754 = ((_e2696 - _e2704) - ((_e2698 - _e2704) * 0.99f));
                    if !((abs(_e2754) >= 0.0000001f)) {
                    } else {
                        lam_1[0u] = bitcast<u32>((_e2550 + (_e2578 * _e2754)));
                        u002e_sink = min((_e2578 + (abs(_e2754) * 10000f)), 10000000000f);
                        let _e2772 = u002e_sink;
                        pen_1[0u] = bitcast<u32>(_e2772);
                    }
                    let _e2778 = lam_1[0u];
                    storage_0_7_[_e2547] = bitcast<f32>(_e2778);
                    let _e2784 = pen_1[0u];
                    storage_0_7_[_e2575] = bitcast<f32>(_e2784);
                }
            }
            default: {
                switch _e2604 {
                    case 3u, 8u: {
                        let _e2792 = dual[_e1475];
                        let _e2793 = bitcast<f32>(_e2792);
                        let _e2796 = dual[_e1480];
                        let _e2797 = bitcast<f32>(_e2796);
                        let _e2800 = dual[_e1485];
                        let _e2801 = bitcast<f32>(_e2800);
                        let _e2804 = dual[_e1490];
                        let _e2805 = bitcast<f32>(_e2804);
                        let _e2808 = dual[_e1722];
                        let _e2809 = bitcast<f32>(_e2808);
                        let _e2812 = dual[_e1727];
                        let _e2813 = bitcast<f32>(_e2812);
                        let _e2816 = dual[_e1732];
                        let _e2817 = bitcast<f32>(_e2816);
                        let _e2822 = ((_e2805 * _e2809) + ((_e2797 * _e2817) - (_e2801 * _e2813)));
                        let _e2827 = ((_e2805 * _e2813) + ((_e2801 * _e2809) - (_e2793 * _e2817)));
                        let _e2832 = (((_e2793 * _e2813) - (_e2797 * _e2809)) + (_e2805 * _e2817));
                        let _e2838 = (_e2809 + (((_e2797 * _e2832) - (_e2801 * _e2827)) * 2f));
                        let _e2844 = (_e2813 + (((_e2801 * _e2822) - (_e2793 * _e2832)) * 2f));
                        let _e2850 = (_e2817 + (((_e2793 * _e2827) - (_e2797 * _e2822)) * 2f));
                        let _e2852 = length(vec3<f32>(_e2838, _e2844, _e2850));
                        if (_e2852 > 0.000000001f) {
                            wa_u002e_sroa_u002e_0_u002e_0_1 = (_e2838 / _e2852);
                            wa_u002e_sroa_u002e_7_u002e_0_ = (_e2844 / _e2852);
                            wa_u002e_sroa_u002e_9_u002e_0_ = (_e2850 / _e2852);
                        } else {
                            wa_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                            wa_u002e_sroa_u002e_7_u002e_0_ = 0f;
                            wa_u002e_sroa_u002e_9_u002e_0_ = 1f;
                        }
                        let _e2868 = wa_u002e_sroa_u002e_0_u002e_0_1;
                        let _e2870 = wa_u002e_sroa_u002e_7_u002e_0_;
                        let _e2872 = wa_u002e_sroa_u002e_9_u002e_0_;
                        let _e2875 = (abs(_e2868) < 0.9f);
                        let _e2878 = select(0f, 1f, _e2875);
                        let _e2881 = select(1f, 0f, _e2875);
                        let _e2885 = ((_e2870 * 0f) - (_e2872 * _e2881));
                        let _e2889 = ((_e2872 * _e2878) - (_e2868 * 0f));
                        let _e2892 = ((_e2868 * _e2881) - (_e2870 * _e2878));
                        let _e2894 = length(vec3<f32>(_e2885, _e2889, _e2892));
                        if (_e2894 > 0.000000001f) {
                            t1_u002e_sroa_u002e_0_u002e_0_ = (_e2885 / _e2894);
                            t1_u002e_sroa_u002e_6_u002e_0_ = (_e2889 / _e2894);
                            t1_u002e_sroa_u002e_9_u002e_0_ = (_e2892 / _e2894);
                        } else {
                            t1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            t1_u002e_sroa_u002e_6_u002e_0_ = 0f;
                            t1_u002e_sroa_u002e_9_u002e_0_ = 1f;
                        }
                        let _e2910 = t1_u002e_sroa_u002e_0_u002e_0_;
                        let _e2912 = t1_u002e_sroa_u002e_6_u002e_0_;
                        let _e2914 = t1_u002e_sroa_u002e_9_u002e_0_;
                        lane_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        loop {
                            let _e2951 = lane_u002e_sroa_u002e_0_u002e_0_;
                            let _e2953 = (_e2951 == 0u);
                            let _e2959 = dual[(0u + 36u)];
                            let _e2964 = dual[(0u + 53u)];
                            let _e2970 = dual[(0u + 39u)];
                            let _e2975 = dual[(0u + 56u)];
                            let _e2984 = dual[(0u + 37u)];
                            let _e2989 = dual[(0u + 54u)];
                            let _e2995 = dual[(0u + 40u)];
                            let _e3000 = dual[(0u + 57u)];
                            let _e3009 = dual[(0u + 38u)];
                            let _e3014 = dual[(0u + 55u)];
                            let _e3020 = dual[(0u + 41u)];
                            let _e3025 = dual[(0u + 58u)];
                            let _e3034 = dot(vec3<f32>(select(((_e2872 * _e2912) - (_e2870 * _e2914)), _e2910, _e2953), select(((_e2868 * _e2914) - (_e2872 * _e2910)), _e2912, _e2953), select(((_e2870 * _e2910) - (_e2868 * _e2912)), _e2914, _e2953)), vec3<f32>(((((_e2186 + bitcast<f32>(_e2959)) - bitcast<f32>(_e2964)) - _e2219) - ((((_e2252 + bitcast<f32>(_e2970)) - bitcast<f32>(_e2975)) - _e2285) * 0.99f)), ((((_e2192 + bitcast<f32>(_e2984)) - bitcast<f32>(_e2989)) - _e2225) - ((((_e2258 + bitcast<f32>(_e2995)) - bitcast<f32>(_e3000)) - _e2291) * 0.99f)), ((((_e2198 + bitcast<f32>(_e3009)) - bitcast<f32>(_e3014)) - _e2231) - ((((_e2264 + bitcast<f32>(_e3020)) - bitcast<f32>(_e3025)) - _e2297) * 0.99f))));
                            if !((abs(_e3034) >= 0.0000001f)) {
                            } else {
                                let _e3039 = (0u + _e2951);
                                let _e3042 = pen_1[_e3039];
                                let _e3043 = bitcast<f32>(_e3042);
                                let _e3045 = (0u + _e2951);
                                let _e3048 = lam_1[_e3045];
                                lam_1[_e3045] = bitcast<u32>((bitcast<f32>(_e3048) + (_e3034 * _e3043)));
                                pen_1[_e3039] = bitcast<u32>(min((_e3043 + (abs(_e3034) * 10000f)), 10000000000f));
                            }
                            let _e3067 = lam_1[(0u + _e2951)];
                            storage_0_7_[(_e2951 + _e2547)] = bitcast<f32>(_e3067);
                            let _e3075 = pen_1[(0u + _e2951)];
                            storage_0_7_[(_e2951 + _e2575)] = bitcast<f32>(_e3075);
                            if (_e2951 == 0u) {
                                lane_u002e_sroa_u002e_0_u002e_0_ = (_e2951 + 1u);
                                continue;
                            } else {
                                break;
                            }
                        }
                        let _e3086 = dual[_e1826];
                        if select(false, (bitcast<f32>(_e3086) <= 0f), (_e2604 != 3u)) {
                            let _e3094 = dual[_e1475];
                            let _e3095 = bitcast<f32>(_e3094);
                            let _e3098 = dual[_e1480];
                            let _e3099 = bitcast<f32>(_e3098);
                            let _e3102 = dual[_e1485];
                            let _e3103 = bitcast<f32>(_e3102);
                            let _e3106 = dual[_e1490];
                            let _e3107 = bitcast<f32>(_e3106);
                            let _e3110 = dual[_e1722];
                            let _e3111 = bitcast<f32>(_e3110);
                            let _e3114 = dual[_e1727];
                            let _e3115 = bitcast<f32>(_e3114);
                            let _e3118 = dual[_e1732];
                            let _e3119 = bitcast<f32>(_e3118);
                            let _e3124 = ((_e3107 * _e3111) + ((_e3099 * _e3119) - (_e3103 * _e3115)));
                            let _e3129 = ((_e3107 * _e3115) + ((_e3103 * _e3111) - (_e3095 * _e3119)));
                            let _e3134 = (((_e3095 * _e3115) - (_e3099 * _e3111)) + (_e3107 * _e3119));
                            let _e3140 = (_e3111 + (((_e3099 * _e3134) - (_e3103 * _e3129)) * 2f));
                            let _e3146 = (_e3115 + (((_e3103 * _e3124) - (_e3095 * _e3134)) * 2f));
                            let _e3152 = (_e3119 + (((_e3095 * _e3129) - (_e3099 * _e3124)) * 2f));
                            let _e3154 = length(vec3<f32>(_e3140, _e3146, _e3152));
                            if (_e3154 > 0.000000001f) {
                                wa1_u002e_sroa_u002e_0_u002e_0_ = (_e3140 / _e3154);
                                wa1_u002e_sroa_u002e_5_u002e_0_ = (_e3146 / _e3154);
                                wa1_u002e_sroa_u002e_7_u002e_0_ = (_e3152 / _e3154);
                            } else {
                                wa1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                wa1_u002e_sroa_u002e_5_u002e_0_ = 0f;
                                wa1_u002e_sroa_u002e_7_u002e_0_ = 1f;
                            }
                            let _e3170 = wa1_u002e_sroa_u002e_0_u002e_0_;
                            let _e3172 = wa1_u002e_sroa_u002e_5_u002e_0_;
                            let _e3174 = wa1_u002e_sroa_u002e_7_u002e_0_;
                            let _e3177 = dual[_e1475];
                            let _e3178 = bitcast<f32>(_e3177);
                            let _e3181 = dual[_e1480];
                            let _e3182 = bitcast<f32>(_e3181);
                            let _e3185 = dual[_e1485];
                            let _e3186 = bitcast<f32>(_e3185);
                            let _e3189 = dual[_e1490];
                            let _e3190 = bitcast<f32>(_e3189);
                            let _e3193 = dual[_e1653];
                            let _e3194 = bitcast<f32>(_e3193);
                            let _e3197 = dual[_e1658];
                            let _e3198 = bitcast<f32>(_e3197);
                            let _e3201 = dual[_e1663];
                            let _e3202 = bitcast<f32>(_e3201);
                            let _e3207 = ((_e3190 * _e3194) + ((_e3182 * _e3202) - (_e3186 * _e3198)));
                            let _e3212 = ((_e3190 * _e3198) + ((_e3186 * _e3194) - (_e3178 * _e3202)));
                            let _e3217 = (((_e3178 * _e3198) - (_e3182 * _e3194)) + (_e3190 * _e3202));
                            let _e3238 = dual[_e1560];
                            let _e3239 = bitcast<f32>(_e3238);
                            let _e3242 = dual[_e1565];
                            let _e3243 = bitcast<f32>(_e3242);
                            let _e3246 = dual[_e1570];
                            let _e3247 = bitcast<f32>(_e3246);
                            let _e3250 = dual[_e1575];
                            let _e3251 = bitcast<f32>(_e3250);
                            let _e3254 = dual[_e1668];
                            let _e3255 = bitcast<f32>(_e3254);
                            let _e3258 = dual[_e1673];
                            let _e3259 = bitcast<f32>(_e3258);
                            let _e3262 = dual[_e1678];
                            let _e3263 = bitcast<f32>(_e3262);
                            let _e3268 = ((_e3251 * _e3255) + ((_e3243 * _e3263) - (_e3247 * _e3259)));
                            let _e3273 = ((_e3251 * _e3259) + ((_e3247 * _e3255) - (_e3239 * _e3263)));
                            let _e3278 = (((_e3239 * _e3259) - (_e3243 * _e3255)) + (_e3251 * _e3263));
                            let _e3301 = dual[(0u + 53u)];
                            let _e3308 = dual[(0u + 36u)];
                            let _e3316 = dual[(0u + 54u)];
                            let _e3323 = dual[(0u + 37u)];
                            let _e3331 = dual[(0u + 55u)];
                            let _e3338 = dual[(0u + 38u)];
                            let _e3347 = dual[_e1752];
                            let _e3348 = bitcast<f32>(_e3347);
                            let _e3352 = dual[_e2087];
                            let _e3353 = bitcast<f32>(_e3352);
                            let _e3356 = dual[_e2089];
                            let _e3357 = bitcast<f32>(_e3356);
                            let _e3360 = dual[_e2091];
                            let _e3361 = bitcast<f32>(_e3360);
                            let _e3364 = dual[_e2093];
                            let _e3365 = bitcast<f32>(_e3364);
                            let _e3368 = dual[_e1722];
                            let _e3369 = bitcast<f32>(_e3368);
                            let _e3372 = dual[_e1727];
                            let _e3373 = bitcast<f32>(_e3372);
                            let _e3376 = dual[_e1732];
                            let _e3377 = bitcast<f32>(_e3376);
                            let _e3382 = ((_e3365 * _e3369) + ((_e3357 * _e3377) - (_e3361 * _e3373)));
                            let _e3387 = ((_e3365 * _e3373) + ((_e3361 * _e3369) - (_e3353 * _e3377)));
                            let _e3392 = (((_e3353 * _e3373) - (_e3357 * _e3369)) + (_e3365 * _e3377));
                            let _e3398 = (_e3369 + (((_e3357 * _e3392) - (_e3361 * _e3387)) * 2f));
                            let _e3404 = (_e3373 + (((_e3361 * _e3382) - (_e3353 * _e3392)) * 2f));
                            let _e3410 = (_e3377 + (((_e3353 * _e3387) - (_e3357 * _e3382)) * 2f));
                            let _e3412 = length(vec3<f32>(_e3398, _e3404, _e3410));
                            if (_e3412 > 0.000000001f) {
                                wa0_u002e_sroa_u002e_0_u002e_0_ = (_e3398 / _e3412);
                                wa0_u002e_sroa_u002e_5_u002e_0_ = (_e3404 / _e3412);
                                wa0_u002e_sroa_u002e_7_u002e_0_ = (_e3410 / _e3412);
                            } else {
                                wa0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                wa0_u002e_sroa_u002e_5_u002e_0_ = 0f;
                                wa0_u002e_sroa_u002e_7_u002e_0_ = 1f;
                            }
                            let _e3428 = wa0_u002e_sroa_u002e_0_u002e_0_;
                            let _e3430 = wa0_u002e_sroa_u002e_5_u002e_0_;
                            let _e3432 = wa0_u002e_sroa_u002e_7_u002e_0_;
                            let _e3435 = dual[_e2087];
                            let _e3436 = bitcast<f32>(_e3435);
                            let _e3439 = dual[_e2089];
                            let _e3440 = bitcast<f32>(_e3439);
                            let _e3443 = dual[_e2091];
                            let _e3444 = bitcast<f32>(_e3443);
                            let _e3447 = dual[_e2093];
                            let _e3448 = bitcast<f32>(_e3447);
                            let _e3453 = (((_e3202 * _e3440) - (_e3198 * _e3444)) + (_e3194 * _e3448));
                            let _e3458 = (((_e3194 * _e3444) - (_e3202 * _e3436)) + (_e3198 * _e3448));
                            let _e3463 = (((_e3198 * _e3436) - (_e3194 * _e3440)) + (_e3202 * _e3448));
                            let _e3484 = dual[_e2095];
                            let _e3485 = bitcast<f32>(_e3484);
                            let _e3488 = dual[_e2097];
                            let _e3489 = bitcast<f32>(_e3488);
                            let _e3492 = dual[_e2099];
                            let _e3493 = bitcast<f32>(_e3492);
                            let _e3496 = dual[_e2101];
                            let _e3497 = bitcast<f32>(_e3496);
                            let _e3502 = (((_e3263 * _e3489) - (_e3259 * _e3493)) + (_e3255 * _e3497));
                            let _e3507 = (((_e3255 * _e3493) - (_e3263 * _e3485)) + (_e3259 * _e3497));
                            let _e3512 = (((_e3259 * _e3485) - (_e3255 * _e3489)) + (_e3263 * _e3497));
                            let _e3535 = dual[(0u + 56u)];
                            let _e3542 = dual[(0u + 39u)];
                            let _e3550 = dual[(0u + 57u)];
                            let _e3557 = dual[(0u + 40u)];
                            let _e3565 = dual[(0u + 58u)];
                            let _e3572 = dual[(0u + 41u)];
                            let _e3582 = ((dot(vec3<f32>(_e3170, _e3172, _e3174), vec3<f32>((((bitcast<f32>(_e3301) + (_e3255 + (((_e3243 * _e3278) - (_e3247 * _e3273)) * 2f))) - bitcast<f32>(_e3308)) - (_e3194 + (((_e3182 * _e3217) - (_e3186 * _e3212)) * 2f))), (((bitcast<f32>(_e3316) + (_e3259 + (((_e3247 * _e3268) - (_e3239 * _e3278)) * 2f))) - bitcast<f32>(_e3323)) - (_e3198 + (((_e3186 * _e3207) - (_e3178 * _e3217)) * 2f))), (((bitcast<f32>(_e3331) + (_e3263 + (((_e3239 * _e3273) - (_e3243 * _e3268)) * 2f))) - bitcast<f32>(_e3338)) - (_e3202 + (((_e3178 * _e3212) - (_e3182 * _e3207)) * 2f))))) - _e3348) - ((dot(vec3<f32>(_e3428, _e3430, _e3432), vec3<f32>((((bitcast<f32>(_e3535) + (_e3255 + (((_e3489 * _e3512) - (_e3493 * _e3507)) * 2f))) - bitcast<f32>(_e3542)) - (_e3194 + (((_e3440 * _e3463) - (_e3444 * _e3458)) * 2f))), (((bitcast<f32>(_e3550) + (_e3259 + (((_e3493 * _e3502) - (_e3485 * _e3512)) * 2f))) - bitcast<f32>(_e3557)) - (_e3198 + (((_e3444 * _e3453) - (_e3436 * _e3463)) * 2f))), (((bitcast<f32>(_e3565) + (_e3263 + (((_e3485 * _e3507) - (_e3489 * _e3502)) * 2f))) - bitcast<f32>(_e3572)) - (_e3202 + (((_e3436 * _e3458) - (_e3440 * _e3453)) * 2f))))) - _e3348) * 0.99f));
                            if !((abs(_e3582) >= 0.0000001f)) {
                            } else {
                                let _e3589 = pen_1[_e2598];
                                let _e3590 = bitcast<f32>(_e3589);
                                let _e3594 = lam_1[_e2570];
                                lam_1[_e2570] = bitcast<u32>((bitcast<f32>(_e3594) + (_e3582 * _e3590)));
                                pen_1[_e2598] = bitcast<u32>(min((_e3590 + (abs(_e3582) * 10000f)), 10000f));
                            }
                            let _e3613 = lam_1[_e2570];
                            storage_0_7_[(_e14 + 19u)] = bitcast<f32>(_e3613);
                            let _e3621 = pen_1[_e2598];
                            storage_0_7_[(_e14 + 22u)] = bitcast<f32>(_e3621);
                        }
                    }
                    case 9u: {
                    }
                    default: {
                        lane2_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        loop {
                            let _e3636 = lane2_u002e_sroa_u002e_0_u002e_0_;
                            let _e3640 = dual[((0u + 36u) + _e3636)];
                            let _e3645 = frames[(0u + _e3636)];
                            let _e3651 = dual[((0u + 53u) + _e3636)];
                            let _e3657 = frames[(_e2392 + _e3636)];
                            let _e3659 = (((bitcast<f32>(_e3640) + bitcast<f32>(_e3645)) - bitcast<f32>(_e3651)) - bitcast<f32>(_e3657));
                            let _e3663 = dual[((0u + 39u) + _e3636)];
                            let _e3668 = frames[(_e2407 + _e3636)];
                            let _e3674 = dual[((0u + 56u) + _e3636)];
                            let _e3680 = frames[(_e2422 + _e3636)];
                            let _e3682 = (((bitcast<f32>(_e3663) + bitcast<f32>(_e3668)) - bitcast<f32>(_e3674)) - bitcast<f32>(_e3680));
                            let _e3685 = dual[_e1718];
                            if (_e3685 == 1u) {
                                let _e3691 = frames[(_e2437 + _e3636)];
                                let _e3697 = frames[(_e2452 + _e3636)];
                                _277_u002e_sink = (_e3682 + bitcast<f32>(_e3697));
                                _274_u002e_sink = (_e3659 + bitcast<f32>(_e3691));
                            } else {
                                _277_u002e_sink = _e3682;
                                _274_u002e_sink = _e3659;
                            }
                            let _e3705 = _277_u002e_sink;
                            let _e3707 = _274_u002e_sink;
                            let _e3710 = (_e3707 - (_e3705 * 0.99f));
                            if !((abs(_e3710) >= 0.0000001f)) {
                            } else {
                                let _e3715 = (0u + _e3636);
                                let _e3718 = pen_1[_e3715];
                                let _e3719 = bitcast<f32>(_e3718);
                                let _e3721 = (0u + _e3636);
                                let _e3724 = lam_1[_e3721];
                                lam_1[_e3721] = bitcast<u32>((bitcast<f32>(_e3724) + (_e3710 * _e3719)));
                                pen_1[_e3715] = bitcast<u32>(min((_e3719 + (abs(_e3710) * 10000f)), 10000000000f));
                            }
                            let _e3743 = lam_1[(0u + _e3636)];
                            storage_0_7_[(_e3636 + _e2547)] = bitcast<f32>(_e3743);
                            let _e3751 = pen_1[(0u + _e3636)];
                            storage_0_7_[(_e3636 + _e2575)] = bitcast<f32>(_e3751);
                            let _e3756 = (_e3636 + 1u);
                            if (_e3756 == 3u) {
                                break;
                            } else {
                                lane2_u002e_sroa_u002e_0_u002e_0_ = _e3756;
                                continue;
                            }
                        }
                    }
                }
            }
        }
        let _e3762 = dual[_e1718];
        if (_e3762 == 1u) {
            let _e3767 = dual[_e1475];
            let _e3768 = bitcast<f32>(_e3767);
            let _e3773 = dual[(0u + 29u)];
            let _e3774 = bitcast<f32>(_e3773);
            let _e3779 = dual[(0u + 30u)];
            let _e3780 = bitcast<f32>(_e3779);
            let _e3785 = dual[(0u + 31u)];
            let _e3786 = bitcast<f32>(_e3785);
            let _e3789 = dual[_e2087];
            let _e3790 = bitcast<f32>(_e3789);
            let _e3795 = dual[(0u + 33u)];
            let _e3796 = bitcast<f32>(_e3795);
            let _e3801 = dual[(0u + 34u)];
            let _e3802 = bitcast<f32>(_e3801);
            let _e3807 = dual[(0u + 35u)];
            let _e3808 = bitcast<f32>(_e3807);
            let _e3811 = dual[_e1560];
            let _e3812 = bitcast<f32>(_e3811);
            let _e3815 = dual[_e1565];
            let _e3816 = bitcast<f32>(_e3815);
            let _e3819 = dual[_e1570];
            let _e3820 = bitcast<f32>(_e3819);
            let _e3823 = dual[_e1575];
            let _e3824 = bitcast<f32>(_e3823);
            let _e3831 = ((_e3780 * _e3816) + (((_e3786 * _e3812) - (_e3768 * _e3824)) - (_e3774 * _e3820)));
            let _e3838 = ((((_e3786 * _e3816) + (_e3768 * _e3820)) - (_e3774 * _e3824)) - (_e3780 * _e3812));
            let _e3845 = (((_e3774 * _e3812) + ((_e3786 * _e3820) - (_e3768 * _e3816))) - (_e3780 * _e3824));
            let _e3852 = ((_e3780 * _e3820) + ((_e3774 * _e3816) + ((_e3768 * _e3812) + (_e3786 * _e3824))));
            let _e3855 = dual[_e2095];
            let _e3856 = bitcast<f32>(_e3855);
            let _e3859 = dual[_e2097];
            let _e3860 = bitcast<f32>(_e3859);
            let _e3863 = dual[_e2099];
            let _e3864 = bitcast<f32>(_e3863);
            let _e3867 = dual[_e2101];
            let _e3868 = bitcast<f32>(_e3867);
            let _e3875 = ((_e3802 * _e3860) + (((_e3808 * _e3856) - (_e3790 * _e3868)) - (_e3796 * _e3864)));
            let _e3882 = ((((_e3808 * _e3860) + (_e3790 * _e3864)) - (_e3796 * _e3868)) - (_e3802 * _e3856));
            let _e3889 = (((_e3796 * _e3856) + ((_e3808 * _e3864) - (_e3790 * _e3860))) - (_e3802 * _e3868));
            let _e3896 = ((_e3802 * _e3864) + ((_e3796 * _e3860) + ((_e3790 * _e3856) + (_e3808 * _e3868))));
            let _e3899 = dual[_e1698];
            let _e3900 = bitcast<f32>(_e3899);
            let _e3903 = dual[_e1703];
            let _e3904 = bitcast<f32>(_e3903);
            let _e3907 = dual[_e1708];
            let _e3908 = bitcast<f32>(_e3907);
            let _e3911 = dual[_e1713];
            let _e3912 = bitcast<f32>(_e3911);
            let _e3913 = -(_e3904);
            let _e3920 = ((_e3845 * _e3904) + (((_e3831 * _e3912) - (_e3852 * _e3900)) - (_e3838 * _e3908)));
            let _e3927 = ((((_e3831 * _e3908) - (_e3852 * _e3904)) + (_e3838 * _e3912)) - (_e3845 * _e3900));
            let _e3934 = ((_e3845 * _e3912) + ((_e3838 * _e3900) + ((_e3831 * _e3913) - (_e3852 * _e3908))));
            let _e3941 = ((_e3845 * _e3908) + ((_e3838 * _e3904) + ((_e3831 * _e3900) + (_e3852 * _e3912))));
            let _e3943 = (_e3941 < 0f);
            let _e3947 = select(_e3934, -(_e3934), _e3943);
            let _e3948 = select(_e3927, -(_e3927), _e3943);
            let _e3949 = select(_e3920, -(_e3920), _e3943);
            let _e3951 = length(vec3<f32>(_e3949, _e3948, _e3947));
            if (_e3951 < 0.000000001f) {
                diff_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                diff_u002e_sroa_u002e_5_u002e_0_1 = 0f;
                diff_u002e_sroa_u002e_7_u002e_0_1 = 0f;
            } else {
                let _e3963 = (atan2(_e3951, abs(_e3941)) * 2f);
                diff_u002e_sroa_u002e_0_u002e_0_1 = ((_e3949 * _e3963) / _e3951);
                diff_u002e_sroa_u002e_5_u002e_0_1 = ((_e3948 * _e3963) / _e3951);
                diff_u002e_sroa_u002e_7_u002e_0_1 = ((_e3947 * _e3963) / _e3951);
            }
            let _e3974 = diff_u002e_sroa_u002e_0_u002e_0_1;
            let _e3976 = diff_u002e_sroa_u002e_5_u002e_0_1;
            let _e3978 = diff_u002e_sroa_u002e_7_u002e_0_1;
            let _e3985 = ((_e3904 * _e3889) + (((_e3875 * _e3912) - (_e3900 * _e3896)) - (_e3882 * _e3908)));
            let _e3992 = ((((_e3908 * _e3875) - (_e3904 * _e3896)) + (_e3882 * _e3912)) - (_e3900 * _e3889));
            let _e3999 = ((_e3889 * _e3912) + ((_e3900 * _e3882) + ((_e3875 * _e3913) - (_e3908 * _e3896))));
            let _e4006 = ((_e3889 * _e3908) + ((_e3904 * _e3882) + ((_e3900 * _e3875) + (_e3896 * _e3912))));
            let _e4008 = (_e4006 < 0f);
            let _e4012 = select(_e3999, -(_e3999), _e4008);
            let _e4013 = select(_e3992, -(_e3992), _e4008);
            let _e4014 = select(_e3985, -(_e3985), _e4008);
            let _e4016 = length(vec3<f32>(_e4014, _e4013, _e4012));
            if (_e4016 < 0.000000001f) {
                diff0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                diff0_u002e_sroa_u002e_5_u002e_0_ = 0f;
                diff0_u002e_sroa_u002e_7_u002e_0_ = 0f;
            } else {
                let _e4028 = (atan2(_e4016, abs(_e4006)) * 2f);
                diff0_u002e_sroa_u002e_0_u002e_0_ = (((_e4014 * _e4028) / _e4016) * 0.99f);
                diff0_u002e_sroa_u002e_5_u002e_0_ = (((_e4013 * _e4028) / _e4016) * 0.99f);
                diff0_u002e_sroa_u002e_7_u002e_0_ = (((_e4012 * _e4028) / _e4016) * 0.99f);
            }
            let _e4045 = diff0_u002e_sroa_u002e_0_u002e_0_;
            let _e4047 = diff0_u002e_sroa_u002e_5_u002e_0_;
            let _e4049 = diff0_u002e_sroa_u002e_7_u002e_0_;
            let _e4051 = (_e14 + 23u);
            let _e4054 = storage_0_7_[_e4051];
            let _e4059 = storage_0_7_[(_e14 + 24u)];
            let _e4064 = storage_0_7_[(_e14 + 25u)];
            let _e4066 = (_e14 + 26u);
            let _e4069 = storage_0_7_[_e4066];
            let _e4074 = storage_0_7_[(_e14 + 27u)];
            let _e4079 = storage_0_7_[(_e14 + 28u)];
            let _e4080 = (_e3974 - _e4045);
            if !((abs(_e4080) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_0_u002e_0_ = _e4054;
                pen_u002e_sroa_u002e_0_u002e_0_ = _e4069;
            } else {
                lam_u002e_sroa_u002e_0_u002e_0_ = (_e4054 + (_e4080 * _e4069));
                pen_u002e_sroa_u002e_0_u002e_0_ = min((_e4069 + (abs(_e4080) * 100f)), 10000000000f);
            }
            let _e4098 = lam_u002e_sroa_u002e_0_u002e_0_;
            let _e4100 = pen_u002e_sroa_u002e_0_u002e_0_;
            storage_0_7_[_e4051] = _e4098;
            storage_0_7_[_e4066] = _e4100;
            let _e4105 = (_e3976 - _e4047);
            if !((abs(_e4105) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_6_u002e_0_ = _e4059;
                pen_u002e_sroa_u002e_6_u002e_0_ = _e4074;
            } else {
                lam_u002e_sroa_u002e_6_u002e_0_ = (_e4059 + (_e4105 * _e4074));
                pen_u002e_sroa_u002e_6_u002e_0_ = min((_e4074 + (abs(_e4105) * 100f)), 10000000000f);
            }
            let _e4123 = lam_u002e_sroa_u002e_6_u002e_0_;
            let _e4125 = pen_u002e_sroa_u002e_6_u002e_0_;
            storage_0_7_[(_e14 + 24u)] = _e4123;
            storage_0_7_[(_e14 + 27u)] = _e4125;
            let _e4134 = (_e3978 - _e4049);
            if !((abs(_e4134) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_10_u002e_0_ = _e4064;
                pen_u002e_sroa_u002e_10_u002e_0_ = _e4079;
            } else {
                lam_u002e_sroa_u002e_10_u002e_0_ = (_e4064 + (_e4134 * _e4079));
                pen_u002e_sroa_u002e_10_u002e_0_ = min((_e4079 + (abs(_e4134) * 100f)), 10000000000f);
            }
            let _e4152 = lam_u002e_sroa_u002e_10_u002e_0_;
            let _e4154 = pen_u002e_sroa_u002e_10_u002e_0_;
            storage_0_7_[(_e14 + 25u)] = _e4152;
            storage_0_7_[(_e14 + 28u)] = _e4154;
        }
        let _e4165 = dual[_e1718];
        switch _e4165 {
            case 2u, 3u: {
                let _e4168 = dual[_e1722];
                let _e4172 = dual[_e1727];
                let _e4176 = dual[_e1732];
                let _e4180 = dual[_e1737];
                let _e4184 = dual[_e1742];
                let _e4188 = dual[_e1747];
                axis_a_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4168);
                axis_a_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e4172);
                axis_a_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e4176);
                axis_b_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4180);
                axis_b_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e4184);
                axis_b_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e4188);
                let _e4197 = axis_a_u002e_sroa_u002e_0_u002e_0_;
                let _e4199 = axis_a_u002e_sroa_u002e_6_u002e_0_;
                let _e4201 = axis_a_u002e_sroa_u002e_7_u002e_0_;
                let _e4203 = axis_b_u002e_sroa_u002e_0_u002e_0_;
                let _e4205 = axis_b_u002e_sroa_u002e_6_u002e_0_;
                let _e4207 = axis_b_u002e_sroa_u002e_7_u002e_0_;
                let _e4210 = dual[_e1475];
                let _e4211 = bitcast<f32>(_e4210);
                let _e4214 = dual[_e1480];
                let _e4215 = bitcast<f32>(_e4214);
                let _e4218 = dual[_e1485];
                let _e4219 = bitcast<f32>(_e4218);
                let _e4222 = dual[_e1490];
                let _e4223 = bitcast<f32>(_e4222);
                let _e4228 = (((_e4201 * _e4215) - (_e4199 * _e4219)) + (_e4197 * _e4223));
                let _e4233 = (((_e4197 * _e4219) - (_e4201 * _e4211)) + (_e4199 * _e4223));
                let _e4238 = (((_e4199 * _e4211) - (_e4197 * _e4215)) + (_e4201 * _e4223));
                let _e4259 = dual[_e1560];
                let _e4260 = bitcast<f32>(_e4259);
                let _e4263 = dual[_e1565];
                let _e4264 = bitcast<f32>(_e4263);
                let _e4267 = dual[_e1570];
                let _e4268 = bitcast<f32>(_e4267);
                let _e4271 = dual[_e1575];
                let _e4272 = bitcast<f32>(_e4271);
                let _e4277 = (((_e4207 * _e4264) - (_e4205 * _e4268)) + (_e4203 * _e4272));
                let _e4282 = (((_e4203 * _e4268) - (_e4207 * _e4260)) + (_e4205 * _e4272));
                let _e4287 = (((_e4205 * _e4260) - (_e4203 * _e4264)) + (_e4207 * _e4272));
                let _e4308 = dual[_e2087];
                let _e4309 = bitcast<f32>(_e4308);
                let _e4312 = dual[_e2089];
                let _e4313 = bitcast<f32>(_e4312);
                let _e4316 = dual[_e2091];
                let _e4317 = bitcast<f32>(_e4316);
                let _e4320 = dual[_e2093];
                let _e4321 = bitcast<f32>(_e4320);
                let _e4326 = (((_e4201 * _e4313) - (_e4199 * _e4317)) + (_e4197 * _e4321));
                let _e4331 = (((_e4197 * _e4317) - (_e4201 * _e4309)) + (_e4199 * _e4321));
                let _e4336 = (((_e4199 * _e4309) - (_e4197 * _e4313)) + (_e4201 * _e4321));
                let _e4342 = (_e4197 + (((_e4313 * _e4336) - (_e4317 * _e4331)) * 2f));
                let _e4348 = (_e4199 + (((_e4317 * _e4326) - (_e4309 * _e4336)) * 2f));
                let _e4354 = (_e4201 + (((_e4309 * _e4331) - (_e4313 * _e4326)) * 2f));
                let _e4357 = dual[_e2095];
                let _e4358 = bitcast<f32>(_e4357);
                let _e4361 = dual[_e2097];
                let _e4362 = bitcast<f32>(_e4361);
                let _e4365 = dual[_e2099];
                let _e4366 = bitcast<f32>(_e4365);
                let _e4369 = dual[_e2101];
                let _e4370 = bitcast<f32>(_e4369);
                let _e4375 = (((_e4207 * _e4362) - (_e4205 * _e4366)) + (_e4203 * _e4370));
                let _e4380 = (((_e4203 * _e4366) - (_e4207 * _e4358)) + (_e4205 * _e4370));
                let _e4385 = (((_e4205 * _e4358) - (_e4203 * _e4362)) + (_e4207 * _e4370));
                let _e4406 = (abs(_e4342) < 0.9f);
                let _e4409 = select(0f, 1f, _e4406);
                let _e4412 = select(1f, 0f, _e4406);
                let _e4416 = ((_e4348 * 0f) - (_e4354 * _e4412));
                let _e4420 = ((_e4354 * _e4409) - (_e4342 * 0f));
                let _e4423 = ((_e4342 * _e4412) - (_e4348 * _e4409));
                let _e4425 = length(vec3<f32>(_e4416, _e4420, _e4423));
                if (_e4425 > 0.000000001f) {
                    t1_u002e_sroa_u002e_0_u002e_0_1 = (_e4416 / _e4425);
                    t1_u002e_sroa_u002e_6_u002e_0_1 = (_e4420 / _e4425);
                    t1_u002e_sroa_u002e_9_u002e_0_1 = (_e4423 / _e4425);
                } else {
                    t1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                    t1_u002e_sroa_u002e_6_u002e_0_1 = 0f;
                    t1_u002e_sroa_u002e_9_u002e_0_1 = 1f;
                }
                let _e4441 = t1_u002e_sroa_u002e_0_u002e_0_1;
                let _e4443 = t1_u002e_sroa_u002e_6_u002e_0_1;
                let _e4445 = t1_u002e_sroa_u002e_9_u002e_0_1;
                let _e4448 = ((_e4354 * _e4443) - (_e4348 * _e4445));
                let _e4451 = ((_e4342 * _e4445) - (_e4354 * _e4441));
                let _e4454 = ((_e4348 * _e4441) - (_e4342 * _e4443));
                let _e4456 = (_e14 + 23u);
                let _e4459 = storage_0_7_[_e4456];
                let _e4464 = storage_0_7_[(_e14 + 24u)];
                let _e4471 = (_e14 + 26u);
                let _e4474 = storage_0_7_[_e4471];
                let _e4479 = storage_0_7_[(_e14 + 27u)];
                let _e4485 = ((_e4197 + (((_e4215 * _e4238) - (_e4219 * _e4233)) * 2f)) - (_e4203 + (((_e4264 * _e4287) - (_e4268 * _e4282)) * 2f)));
                let _e4486 = ((_e4199 + (((_e4219 * _e4228) - (_e4211 * _e4238)) * 2f)) - (_e4205 + (((_e4268 * _e4277) - (_e4260 * _e4287)) * 2f)));
                let _e4487 = ((_e4201 + (((_e4211 * _e4233) - (_e4215 * _e4228)) * 2f)) - (_e4207 + (((_e4260 * _e4282) - (_e4264 * _e4277)) * 2f)));
                let _e4488 = (_e4342 - (_e4203 + (((_e4362 * _e4385) - (_e4366 * _e4380)) * 2f)));
                let _e4489 = (_e4348 - (_e4205 + (((_e4366 * _e4375) - (_e4358 * _e4385)) * 2f)));
                let _e4490 = (_e4354 - (_e4207 + (((_e4358 * _e4380) - (_e4362 * _e4375)) * 2f)));
                let _e4499 = (dot(vec3<f32>(_e4441, _e4443, _e4445), vec3<f32>(_e4485, _e4486, _e4487)) - (dot(vec3<f32>(_e4441, _e4443, _e4445), vec3<f32>(_e4488, _e4489, _e4490)) * 0.99f));
                if !((abs(_e4499) >= 0.0000001f)) {
                    lam_u002e_sroa_u002e_0_u002e_0_1 = _e4459;
                    pen_u002e_sroa_u002e_0_u002e_0_1 = _e4474;
                } else {
                    lam_u002e_sroa_u002e_0_u002e_0_1 = ((_e4499 * _e4474) + _e4459);
                    pen_u002e_sroa_u002e_0_u002e_0_1 = min((_e4474 + (abs(_e4499) * 100f)), 10000000000f);
                }
                let _e4517 = lam_u002e_sroa_u002e_0_u002e_0_1;
                let _e4519 = pen_u002e_sroa_u002e_0_u002e_0_1;
                storage_0_7_[_e4456] = _e4517;
                storage_0_7_[_e4471] = _e4519;
                let _e4532 = (dot(vec3<f32>(_e4448, _e4451, _e4454), vec3<f32>(_e4485, _e4486, _e4487)) - (dot(vec3<f32>(_e4448, _e4451, _e4454), vec3<f32>(_e4488, _e4489, _e4490)) * 0.99f));
                if !((abs(_e4532) >= 0.0000001f)) {
                    lam_u002e_sroa_u002e_6_u002e_0_1 = _e4464;
                    pen_u002e_sroa_u002e_6_u002e_0_1 = _e4479;
                } else {
                    lam_u002e_sroa_u002e_6_u002e_0_1 = ((_e4532 * _e4479) + _e4464);
                    pen_u002e_sroa_u002e_6_u002e_0_1 = min((_e4479 + (abs(_e4532) * 100f)), 10000000000f);
                }
                let _e4550 = lam_u002e_sroa_u002e_6_u002e_0_1;
                let _e4552 = pen_u002e_sroa_u002e_6_u002e_0_1;
                storage_0_7_[(_e14 + 24u)] = _e4550;
                storage_0_7_[(_e14 + 27u)] = _e4552;
            }
            case 8u: {
                let _e4563 = dual[_e1796];
                let _e4567 = dual[_e1801];
                let _e4571 = dual[_e1806];
                let _e4575 = dual[_e1811];
                let _e4579 = dual[_e1816];
                let _e4583 = dual[_e1821];
                axis_a_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4563);
                axis_a_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e4567);
                axis_a_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e4571);
                axis_b_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4575);
                axis_b_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e4579);
                axis_b_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e4583);
                let _e4592 = axis_a_u002e_sroa_u002e_0_u002e_0_;
                let _e4594 = axis_a_u002e_sroa_u002e_6_u002e_0_;
                let _e4596 = axis_a_u002e_sroa_u002e_7_u002e_0_;
                let _e4598 = axis_b_u002e_sroa_u002e_0_u002e_0_;
                let _e4600 = axis_b_u002e_sroa_u002e_6_u002e_0_;
                let _e4602 = axis_b_u002e_sroa_u002e_7_u002e_0_;
                let _e4605 = dual[_e1475];
                let _e4606 = bitcast<f32>(_e4605);
                let _e4609 = dual[_e1480];
                let _e4610 = bitcast<f32>(_e4609);
                let _e4613 = dual[_e1485];
                let _e4614 = bitcast<f32>(_e4613);
                let _e4617 = dual[_e1490];
                let _e4618 = bitcast<f32>(_e4617);
                let _e4623 = (((_e4596 * _e4610) - (_e4594 * _e4614)) + (_e4592 * _e4618));
                let _e4628 = (((_e4592 * _e4614) - (_e4596 * _e4606)) + (_e4594 * _e4618));
                let _e4633 = (((_e4594 * _e4606) - (_e4592 * _e4610)) + (_e4596 * _e4618));
                let _e4654 = dual[_e1560];
                let _e4655 = bitcast<f32>(_e4654);
                let _e4658 = dual[_e1565];
                let _e4659 = bitcast<f32>(_e4658);
                let _e4662 = dual[_e1570];
                let _e4663 = bitcast<f32>(_e4662);
                let _e4666 = dual[_e1575];
                let _e4667 = bitcast<f32>(_e4666);
                let _e4672 = (((_e4602 * _e4659) - (_e4600 * _e4663)) + (_e4598 * _e4667));
                let _e4677 = (((_e4598 * _e4663) - (_e4602 * _e4655)) + (_e4600 * _e4667));
                let _e4682 = (((_e4600 * _e4655) - (_e4598 * _e4659)) + (_e4602 * _e4667));
                let _e4703 = dual[_e2087];
                let _e4704 = bitcast<f32>(_e4703);
                let _e4707 = dual[_e2089];
                let _e4708 = bitcast<f32>(_e4707);
                let _e4711 = dual[_e2091];
                let _e4712 = bitcast<f32>(_e4711);
                let _e4715 = dual[_e2093];
                let _e4716 = bitcast<f32>(_e4715);
                let _e4721 = (((_e4596 * _e4708) - (_e4594 * _e4712)) + (_e4592 * _e4716));
                let _e4726 = (((_e4592 * _e4712) - (_e4596 * _e4704)) + (_e4594 * _e4716));
                let _e4731 = (((_e4594 * _e4704) - (_e4592 * _e4708)) + (_e4596 * _e4716));
                let _e4737 = (_e4592 + (((_e4708 * _e4731) - (_e4712 * _e4726)) * 2f));
                let _e4743 = (_e4594 + (((_e4712 * _e4721) - (_e4704 * _e4731)) * 2f));
                let _e4749 = (_e4596 + (((_e4704 * _e4726) - (_e4708 * _e4721)) * 2f));
                let _e4752 = dual[_e2095];
                let _e4753 = bitcast<f32>(_e4752);
                let _e4756 = dual[_e2097];
                let _e4757 = bitcast<f32>(_e4756);
                let _e4760 = dual[_e2099];
                let _e4761 = bitcast<f32>(_e4760);
                let _e4764 = dual[_e2101];
                let _e4765 = bitcast<f32>(_e4764);
                let _e4770 = (((_e4602 * _e4757) - (_e4600 * _e4761)) + (_e4598 * _e4765));
                let _e4775 = (((_e4598 * _e4761) - (_e4602 * _e4753)) + (_e4600 * _e4765));
                let _e4780 = (((_e4600 * _e4753) - (_e4598 * _e4757)) + (_e4602 * _e4765));
                let _e4801 = (abs(_e4737) < 0.9f);
                let _e4804 = select(0f, 1f, _e4801);
                let _e4807 = select(1f, 0f, _e4801);
                let _e4811 = ((_e4743 * 0f) - (_e4749 * _e4807));
                let _e4815 = ((_e4749 * _e4804) - (_e4737 * 0f));
                let _e4818 = ((_e4737 * _e4807) - (_e4743 * _e4804));
                let _e4820 = length(vec3<f32>(_e4811, _e4815, _e4818));
                if (_e4820 > 0.000000001f) {
                    t1_u002e_sroa_u002e_0_u002e_0_1 = (_e4811 / _e4820);
                    t1_u002e_sroa_u002e_6_u002e_0_1 = (_e4815 / _e4820);
                    t1_u002e_sroa_u002e_9_u002e_0_1 = (_e4818 / _e4820);
                } else {
                    t1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                    t1_u002e_sroa_u002e_6_u002e_0_1 = 0f;
                    t1_u002e_sroa_u002e_9_u002e_0_1 = 1f;
                }
                let _e4836 = t1_u002e_sroa_u002e_0_u002e_0_1;
                let _e4838 = t1_u002e_sroa_u002e_6_u002e_0_1;
                let _e4840 = t1_u002e_sroa_u002e_9_u002e_0_1;
                let _e4843 = ((_e4749 * _e4838) - (_e4743 * _e4840));
                let _e4846 = ((_e4737 * _e4840) - (_e4749 * _e4836));
                let _e4849 = ((_e4743 * _e4836) - (_e4737 * _e4838));
                let _e4851 = (_e14 + 23u);
                let _e4854 = storage_0_7_[_e4851];
                let _e4859 = storage_0_7_[(_e14 + 24u)];
                let _e4866 = (_e14 + 26u);
                let _e4869 = storage_0_7_[_e4866];
                let _e4874 = storage_0_7_[(_e14 + 27u)];
                let _e4880 = ((_e4592 + (((_e4610 * _e4633) - (_e4614 * _e4628)) * 2f)) - (_e4598 + (((_e4659 * _e4682) - (_e4663 * _e4677)) * 2f)));
                let _e4881 = ((_e4594 + (((_e4614 * _e4623) - (_e4606 * _e4633)) * 2f)) - (_e4600 + (((_e4663 * _e4672) - (_e4655 * _e4682)) * 2f)));
                let _e4882 = ((_e4596 + (((_e4606 * _e4628) - (_e4610 * _e4623)) * 2f)) - (_e4602 + (((_e4655 * _e4677) - (_e4659 * _e4672)) * 2f)));
                let _e4883 = (_e4737 - (_e4598 + (((_e4757 * _e4780) - (_e4761 * _e4775)) * 2f)));
                let _e4884 = (_e4743 - (_e4600 + (((_e4761 * _e4770) - (_e4753 * _e4780)) * 2f)));
                let _e4885 = (_e4749 - (_e4602 + (((_e4753 * _e4775) - (_e4757 * _e4770)) * 2f)));
                let _e4894 = (dot(vec3<f32>(_e4836, _e4838, _e4840), vec3<f32>(_e4880, _e4881, _e4882)) - (dot(vec3<f32>(_e4836, _e4838, _e4840), vec3<f32>(_e4883, _e4884, _e4885)) * 0.99f));
                if !((abs(_e4894) >= 0.0000001f)) {
                    lam_u002e_sroa_u002e_0_u002e_0_1 = _e4854;
                    pen_u002e_sroa_u002e_0_u002e_0_1 = _e4869;
                } else {
                    lam_u002e_sroa_u002e_0_u002e_0_1 = ((_e4894 * _e4869) + _e4854);
                    pen_u002e_sroa_u002e_0_u002e_0_1 = min((_e4869 + (abs(_e4894) * 100f)), 10000000000f);
                }
                let _e4912 = lam_u002e_sroa_u002e_0_u002e_0_1;
                let _e4914 = pen_u002e_sroa_u002e_0_u002e_0_1;
                storage_0_7_[_e4851] = _e4912;
                storage_0_7_[_e4866] = _e4914;
                let _e4927 = (dot(vec3<f32>(_e4843, _e4846, _e4849), vec3<f32>(_e4880, _e4881, _e4882)) - (dot(vec3<f32>(_e4843, _e4846, _e4849), vec3<f32>(_e4883, _e4884, _e4885)) * 0.99f));
                if !((abs(_e4927) >= 0.0000001f)) {
                    lam_u002e_sroa_u002e_6_u002e_0_1 = _e4859;
                    pen_u002e_sroa_u002e_6_u002e_0_1 = _e4874;
                } else {
                    lam_u002e_sroa_u002e_6_u002e_0_1 = ((_e4927 * _e4874) + _e4859);
                    pen_u002e_sroa_u002e_6_u002e_0_1 = min((_e4874 + (abs(_e4927) * 100f)), 10000000000f);
                }
                let _e4945 = lam_u002e_sroa_u002e_6_u002e_0_1;
                let _e4947 = pen_u002e_sroa_u002e_6_u002e_0_1;
                storage_0_7_[(_e14 + 24u)] = _e4945;
                storage_0_7_[(_e14 + 27u)] = _e4947;
            }
            default: {
            }
        }
        let _e4958 = dual[_e1757];
        let _e4962 = dual[_e1762];
        if !((bitcast<f32>(_e4958) <= bitcast<f32>(_e4962))) {
        } else {
            let _e4968 = dual[_e1718];
            switch _e4968 {
                case 2u: {
                    let _e4971 = dual[_e1475];
                    let _e4972 = bitcast<f32>(_e4971);
                    let _e4975 = dual[_e1480];
                    let _e4976 = bitcast<f32>(_e4975);
                    let _e4979 = dual[_e1485];
                    let _e4980 = bitcast<f32>(_e4979);
                    let _e4983 = dual[_e1490];
                    let _e4984 = bitcast<f32>(_e4983);
                    let _e4987 = dual[_e1560];
                    let _e4988 = bitcast<f32>(_e4987);
                    let _e4991 = dual[_e1565];
                    let _e4992 = bitcast<f32>(_e4991);
                    let _e4995 = dual[_e1570];
                    let _e4996 = bitcast<f32>(_e4995);
                    let _e4999 = dual[_e1575];
                    let _e5000 = bitcast<f32>(_e4999);
                    let _e5003 = dual[_e1722];
                    let _e5004 = bitcast<f32>(_e5003);
                    let _e5007 = dual[_e1727];
                    let _e5008 = bitcast<f32>(_e5007);
                    let _e5011 = dual[_e1732];
                    let _e5012 = bitcast<f32>(_e5011);
                    let _e5046 = (atan2(dot(vec3<f32>(((_e4980 * _e4992) + (((_e4984 * _e4988) - (_e4972 * _e5000)) - (_e4976 * _e4996))), ((((_e4984 * _e4992) + (_e4972 * _e4996)) - (_e4976 * _e5000)) - (_e4980 * _e4988)), (((_e4976 * _e4988) + ((_e4984 * _e4996) - (_e4972 * _e4992))) - (_e4980 * _e5000))), vec3<f32>(_e5004, _e5008, _e5012)), ((_e4980 * _e4996) + ((_e4976 * _e4992) + ((_e4972 * _e4988) + (_e4984 * _e5000))))) * 2f);
                    let _e5057 = dual[_e1752];
                    let _e5058 = bitcast<f32>(_e5057);
                    let _e5059 = ((_e5046 - (floor(((_e5046 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e5058);
                    let _e5067 = (_e5059 - (floor(((_e5059 + 3.1415927f) / 6.2831855f)) * 6.2831855f));
                    let _e5070 = dual[_e1757];
                    let _e5071 = bitcast<f32>(_e5070);
                    let _e5074 = dual[_e1762];
                    let _e5075 = bitcast<f32>(_e5074);
                    let _e5078 = dual[_e1767];
                    let _e5079 = bitcast<f32>(_e5078);
                    let _e5083 = !((_e5067 <= (_e5071 + 0.005f)));
                    let _e5087 = !((_e5067 >= (_e5075 + -0.005f)));
                    if (_e5083 & _e5087) {
                        if (_e5079 < 0f) {
                            state_u002e_sroa_u002e_0_u002e_0_2 = 1u;
                        } else {
                            state_u002e_sroa_u002e_0_u002e_0_2 = select(0u, 2u, (_e5079 > 0f));
                        }
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_2 = select(1u, select(2u, 0u, _e5087), _e5083);
                    }
                    let _e5106 = state_u002e_sroa_u002e_0_u002e_0_2;
                    if (_e5106 == 0u) {
                        storage_0_7_[_e1278] = 0f;
                    } else {
                        let _e5113 = (_e5106 == 1u);
                        let _e5116 = dual[_e2087];
                        let _e5117 = bitcast<f32>(_e5116);
                        let _e5120 = dual[_e2089];
                        let _e5121 = bitcast<f32>(_e5120);
                        let _e5124 = dual[_e2091];
                        let _e5125 = bitcast<f32>(_e5124);
                        let _e5128 = dual[_e2093];
                        let _e5129 = bitcast<f32>(_e5128);
                        let _e5132 = dual[_e2095];
                        let _e5133 = bitcast<f32>(_e5132);
                        let _e5136 = dual[_e2097];
                        let _e5137 = bitcast<f32>(_e5136);
                        let _e5140 = dual[_e2099];
                        let _e5141 = bitcast<f32>(_e5140);
                        let _e5144 = dual[_e2101];
                        let _e5145 = bitcast<f32>(_e5144);
                        let _e5179 = (atan2(dot(vec3<f32>(((_e5125 * _e5137) + (((_e5129 * _e5133) - (_e5117 * _e5145)) - (_e5121 * _e5141))), ((((_e5129 * _e5137) + (_e5117 * _e5141)) - (_e5121 * _e5145)) - (_e5125 * _e5133)), (((_e5121 * _e5133) + ((_e5129 * _e5141) - (_e5117 * _e5137))) - (_e5125 * _e5145))), vec3<f32>(_e5004, _e5008, _e5012)), ((_e5125 * _e5141) + ((_e5121 * _e5137) + ((_e5117 * _e5133) + (_e5129 * _e5145))))) * 2f);
                        let _e5188 = ((_e5179 - (floor(((_e5179 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e5058);
                        let _e5197 = select(_e5075, _e5071, _e5113);
                        let _e5198 = ((_e5188 - (floor(((_e5188 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e5197);
                        if _e5113 {
                            violation_u002e_sroa_u002e_0_u002e_0_2 = min(_e5198, 0f);
                        } else {
                            violation_u002e_sroa_u002e_0_u002e_0_2 = max(_e5198, 0f);
                        }
                        let _e5206 = violation_u002e_sroa_u002e_0_u002e_0_2;
                        let _e5210 = ((_e5067 - _e5197) - (_e5206 * 0.99f));
                        if !((abs(_e5210) >= 0.0000001f)) {
                        } else {
                            let _e5216 = (_e14 + 28u);
                            let _e5219 = storage_0_7_[_e5216];
                            let _e5221 = (_e5079 + (_e5210 * _e5219));
                            if _e5113 {
                                dual_u002e_sroa_u002e_0_u002e_0_ = min(_e5221, 0f);
                            } else {
                                dual_u002e_sroa_u002e_0_u002e_0_ = max(_e5221, 0f);
                            }
                            let _e5229 = dual_u002e_sroa_u002e_0_u002e_0_;
                            storage_0_7_[_e1278] = _e5229;
                            storage_0_7_[_e5216] = min((_e5219 + (abs(_e5210) * 100f)), 10000f);
                        }
                    }
                }
                case 3u: {
                    let _e5242 = dual[_e1475];
                    let _e5243 = bitcast<f32>(_e5242);
                    let _e5246 = dual[_e1480];
                    let _e5247 = bitcast<f32>(_e5246);
                    let _e5250 = dual[_e1485];
                    let _e5251 = bitcast<f32>(_e5250);
                    let _e5254 = dual[_e1490];
                    let _e5255 = bitcast<f32>(_e5254);
                    let _e5258 = dual[_e1722];
                    let _e5259 = bitcast<f32>(_e5258);
                    let _e5262 = dual[_e1727];
                    let _e5263 = bitcast<f32>(_e5262);
                    let _e5266 = dual[_e1732];
                    let _e5267 = bitcast<f32>(_e5266);
                    let _e5272 = ((_e5255 * _e5259) + ((_e5247 * _e5267) - (_e5251 * _e5263)));
                    let _e5277 = ((_e5255 * _e5263) + ((_e5251 * _e5259) - (_e5243 * _e5267)));
                    let _e5282 = (((_e5243 * _e5263) - (_e5247 * _e5259)) + (_e5255 * _e5267));
                    let _e5288 = (_e5259 + (((_e5247 * _e5282) - (_e5251 * _e5277)) * 2f));
                    let _e5294 = (_e5263 + (((_e5251 * _e5272) - (_e5243 * _e5282)) * 2f));
                    let _e5300 = (_e5267 + (((_e5243 * _e5277) - (_e5247 * _e5272)) * 2f));
                    let _e5302 = length(vec3<f32>(_e5288, _e5294, _e5300));
                    if (_e5302 > 0.000000001f) {
                        wa_u002e_sroa_u002e_0_u002e_0_ = (_e5288 / _e5302);
                        wa_u002e_sroa_u002e_6_u002e_0_ = (_e5294 / _e5302);
                        wa_u002e_sroa_u002e_8_u002e_0_ = (_e5300 / _e5302);
                    } else {
                        wa_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        wa_u002e_sroa_u002e_6_u002e_0_ = 0f;
                        wa_u002e_sroa_u002e_8_u002e_0_ = 1f;
                    }
                    let _e5318 = wa_u002e_sroa_u002e_0_u002e_0_;
                    let _e5320 = wa_u002e_sroa_u002e_6_u002e_0_;
                    let _e5322 = wa_u002e_sroa_u002e_8_u002e_0_;
                    let _e5325 = dual[_e1475];
                    let _e5326 = bitcast<f32>(_e5325);
                    let _e5329 = dual[_e1480];
                    let _e5330 = bitcast<f32>(_e5329);
                    let _e5333 = dual[_e1485];
                    let _e5334 = bitcast<f32>(_e5333);
                    let _e5337 = dual[_e1490];
                    let _e5338 = bitcast<f32>(_e5337);
                    let _e5341 = dual[_e1653];
                    let _e5342 = bitcast<f32>(_e5341);
                    let _e5345 = dual[_e1658];
                    let _e5346 = bitcast<f32>(_e5345);
                    let _e5349 = dual[_e1663];
                    let _e5350 = bitcast<f32>(_e5349);
                    let _e5355 = ((_e5338 * _e5342) + ((_e5330 * _e5350) - (_e5334 * _e5346)));
                    let _e5360 = ((_e5338 * _e5346) + ((_e5334 * _e5342) - (_e5326 * _e5350)));
                    let _e5365 = (((_e5326 * _e5346) - (_e5330 * _e5342)) + (_e5338 * _e5350));
                    let _e5386 = dual[_e1560];
                    let _e5387 = bitcast<f32>(_e5386);
                    let _e5390 = dual[_e1565];
                    let _e5391 = bitcast<f32>(_e5390);
                    let _e5394 = dual[_e1570];
                    let _e5395 = bitcast<f32>(_e5394);
                    let _e5398 = dual[_e1575];
                    let _e5399 = bitcast<f32>(_e5398);
                    let _e5402 = dual[_e1668];
                    let _e5403 = bitcast<f32>(_e5402);
                    let _e5406 = dual[_e1673];
                    let _e5407 = bitcast<f32>(_e5406);
                    let _e5410 = dual[_e1678];
                    let _e5411 = bitcast<f32>(_e5410);
                    let _e5416 = ((_e5399 * _e5403) + ((_e5391 * _e5411) - (_e5395 * _e5407)));
                    let _e5421 = ((_e5399 * _e5407) + ((_e5395 * _e5403) - (_e5387 * _e5411)));
                    let _e5426 = (((_e5387 * _e5407) - (_e5391 * _e5403)) + (_e5399 * _e5411));
                    let _e5449 = dual[(0u + 53u)];
                    let _e5456 = dual[(0u + 36u)];
                    let _e5464 = dual[(0u + 54u)];
                    let _e5471 = dual[(0u + 37u)];
                    let _e5479 = dual[(0u + 55u)];
                    let _e5486 = dual[(0u + 38u)];
                    let _e5495 = dual[_e1752];
                    let _e5496 = bitcast<f32>(_e5495);
                    let _e5497 = (dot(vec3<f32>(_e5318, _e5320, _e5322), vec3<f32>((((bitcast<f32>(_e5449) + (_e5403 + (((_e5391 * _e5426) - (_e5395 * _e5421)) * 2f))) - bitcast<f32>(_e5456)) - (_e5342 + (((_e5330 * _e5365) - (_e5334 * _e5360)) * 2f))), (((bitcast<f32>(_e5464) + (_e5407 + (((_e5395 * _e5416) - (_e5387 * _e5426)) * 2f))) - bitcast<f32>(_e5471)) - (_e5346 + (((_e5334 * _e5355) - (_e5326 * _e5365)) * 2f))), (((bitcast<f32>(_e5479) + (_e5411 + (((_e5387 * _e5421) - (_e5391 * _e5416)) * 2f))) - bitcast<f32>(_e5486)) - (_e5350 + (((_e5326 * _e5360) - (_e5330 * _e5355)) * 2f))))) - _e5496);
                    let _e5500 = dual[_e1757];
                    let _e5501 = bitcast<f32>(_e5500);
                    let _e5504 = dual[_e1762];
                    let _e5505 = bitcast<f32>(_e5504);
                    let _e5508 = dual[_e1767];
                    let _e5509 = bitcast<f32>(_e5508);
                    let _e5513 = !((_e5497 <= (_e5501 + 0.002f)));
                    let _e5517 = !((_e5497 >= (_e5505 + -0.002f)));
                    if (_e5513 & _e5517) {
                        if (_e5509 < 0f) {
                            state_u002e_sroa_u002e_0_u002e_0_ = 1u;
                        } else {
                            state_u002e_sroa_u002e_0_u002e_0_ = select(0u, 2u, (_e5509 > 0f));
                        }
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_ = select(1u, select(2u, 0u, _e5517), _e5513);
                    }
                    let _e5536 = state_u002e_sroa_u002e_0_u002e_0_;
                    if (_e5536 == 0u) {
                        storage_0_7_[_e1278] = 0f;
                    } else {
                        let _e5543 = (_e5536 == 1u);
                        let _e5546 = dual[_e2087];
                        let _e5547 = bitcast<f32>(_e5546);
                        let _e5550 = dual[_e2089];
                        let _e5551 = bitcast<f32>(_e5550);
                        let _e5554 = dual[_e2091];
                        let _e5555 = bitcast<f32>(_e5554);
                        let _e5558 = dual[_e2093];
                        let _e5559 = bitcast<f32>(_e5558);
                        let _e5562 = dual[_e1722];
                        let _e5563 = bitcast<f32>(_e5562);
                        let _e5566 = dual[_e1727];
                        let _e5567 = bitcast<f32>(_e5566);
                        let _e5570 = dual[_e1732];
                        let _e5571 = bitcast<f32>(_e5570);
                        let _e5576 = ((_e5559 * _e5563) + ((_e5551 * _e5571) - (_e5555 * _e5567)));
                        let _e5581 = ((_e5559 * _e5567) + ((_e5555 * _e5563) - (_e5547 * _e5571)));
                        let _e5586 = (((_e5547 * _e5567) - (_e5551 * _e5563)) + (_e5559 * _e5571));
                        let _e5592 = (_e5563 + (((_e5551 * _e5586) - (_e5555 * _e5581)) * 2f));
                        let _e5598 = (_e5567 + (((_e5555 * _e5576) - (_e5547 * _e5586)) * 2f));
                        let _e5604 = (_e5571 + (((_e5547 * _e5581) - (_e5551 * _e5576)) * 2f));
                        let _e5606 = length(vec3<f32>(_e5592, _e5598, _e5604));
                        if (_e5606 > 0.000000001f) {
                            axis0_u002e_sroa_u002e_0_u002e_0_1 = (_e5592 / _e5606);
                            axis0_u002e_sroa_u002e_5_u002e_0_1 = (_e5598 / _e5606);
                            axis0_u002e_sroa_u002e_7_u002e_0_1 = (_e5604 / _e5606);
                        } else {
                            axis0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                            axis0_u002e_sroa_u002e_5_u002e_0_1 = 0f;
                            axis0_u002e_sroa_u002e_7_u002e_0_1 = 1f;
                        }
                        let _e5622 = axis0_u002e_sroa_u002e_0_u002e_0_1;
                        let _e5624 = axis0_u002e_sroa_u002e_5_u002e_0_1;
                        let _e5626 = axis0_u002e_sroa_u002e_7_u002e_0_1;
                        let _e5629 = dual[_e2087];
                        let _e5630 = bitcast<f32>(_e5629);
                        let _e5633 = dual[_e2089];
                        let _e5634 = bitcast<f32>(_e5633);
                        let _e5637 = dual[_e2091];
                        let _e5638 = bitcast<f32>(_e5637);
                        let _e5641 = dual[_e2093];
                        let _e5642 = bitcast<f32>(_e5641);
                        let _e5647 = (((_e5350 * _e5634) - (_e5346 * _e5638)) + (_e5342 * _e5642));
                        let _e5652 = (((_e5342 * _e5638) - (_e5350 * _e5630)) + (_e5346 * _e5642));
                        let _e5657 = (((_e5346 * _e5630) - (_e5342 * _e5634)) + (_e5350 * _e5642));
                        let _e5678 = dual[_e2095];
                        let _e5679 = bitcast<f32>(_e5678);
                        let _e5682 = dual[_e2097];
                        let _e5683 = bitcast<f32>(_e5682);
                        let _e5686 = dual[_e2099];
                        let _e5687 = bitcast<f32>(_e5686);
                        let _e5690 = dual[_e2101];
                        let _e5691 = bitcast<f32>(_e5690);
                        let _e5696 = (((_e5411 * _e5683) - (_e5407 * _e5687)) + (_e5403 * _e5691));
                        let _e5701 = (((_e5403 * _e5687) - (_e5411 * _e5679)) + (_e5407 * _e5691));
                        let _e5706 = (((_e5407 * _e5679) - (_e5403 * _e5683)) + (_e5411 * _e5691));
                        let _e5729 = dual[(0u + 56u)];
                        let _e5736 = dual[(0u + 39u)];
                        let _e5744 = dual[(0u + 57u)];
                        let _e5751 = dual[(0u + 40u)];
                        let _e5759 = dual[(0u + 58u)];
                        let _e5766 = dual[(0u + 41u)];
                        let _e5774 = select(_e5505, _e5501, _e5543);
                        let _e5775 = ((dot(vec3<f32>(_e5622, _e5624, _e5626), vec3<f32>((((bitcast<f32>(_e5729) + (_e5403 + (((_e5683 * _e5706) - (_e5687 * _e5701)) * 2f))) - bitcast<f32>(_e5736)) - (_e5342 + (((_e5634 * _e5657) - (_e5638 * _e5652)) * 2f))), (((bitcast<f32>(_e5744) + (_e5407 + (((_e5687 * _e5696) - (_e5679 * _e5706)) * 2f))) - bitcast<f32>(_e5751)) - (_e5346 + (((_e5638 * _e5647) - (_e5630 * _e5657)) * 2f))), (((bitcast<f32>(_e5759) + (_e5411 + (((_e5679 * _e5701) - (_e5683 * _e5696)) * 2f))) - bitcast<f32>(_e5766)) - (_e5350 + (((_e5630 * _e5652) - (_e5634 * _e5647)) * 2f))))) - _e5496) - _e5774);
                        if _e5543 {
                            violation_u002e_sroa_u002e_0_u002e_0_ = min(_e5775, 0f);
                        } else {
                            violation_u002e_sroa_u002e_0_u002e_0_ = max(_e5775, 0f);
                        }
                        let _e5783 = violation_u002e_sroa_u002e_0_u002e_0_;
                        let _e5787 = ((_e5497 - _e5774) - (_e5783 * 0.99f));
                        if !((abs(_e5787) >= 0.0000001f)) {
                        } else {
                            let _e5793 = (_e14 + 22u);
                            let _e5796 = storage_0_7_[_e5793];
                            let _e5798 = (_e5509 + (_e5787 * _e5796));
                            if _e5543 {
                                dual2_u002e_sroa_u002e_0_u002e_0_ = min(_e5798, 0f);
                            } else {
                                dual2_u002e_sroa_u002e_0_u002e_0_ = max(_e5798, 0f);
                            }
                            let _e5806 = dual2_u002e_sroa_u002e_0_u002e_0_;
                            storage_0_7_[_e1278] = _e5806;
                            storage_0_7_[_e5793] = min((_e5796 + (abs(_e5787) * 10000f)), 10000f);
                        }
                    }
                }
                default: {
                }
            }
        }
        let _e5819 = dual[_e1718];
        if (_e5819 == 9u) {
        } else {
            return;
        }
        let _e5824 = storage_0_7_[_e2547];
        let _e5827 = storage_0_7_[_e2552];
        let _e5830 = storage_0_7_[_e2557];
        lam[0u] = bitcast<u32>(_e5824);
        lam[(0u + 1u)] = bitcast<u32>(_e5827);
        lam[(0u + 2u)] = bitcast<u32>(_e5830);
        let _e5846 = storage_0_7_[_e2575];
        let _e5849 = storage_0_7_[_e2580];
        let _e5852 = storage_0_7_[_e2585];
        pen[0u] = bitcast<u32>(_e5846);
        pen[(0u + 1u)] = bitcast<u32>(_e5849);
        pen[(0u + 2u)] = bitcast<u32>(_e5852);
        let _e5874 = dual[(0u + 53u)];
        let _e5880 = dual[(0u + 36u)];
        let _e5886 = dual[(0u + 54u)];
        let _e5892 = dual[(0u + 37u)];
        let _e5898 = dual[(0u + 55u)];
        let _e5904 = dual[(0u + 38u)];
        let _e5910 = dual[(0u + 56u)];
        let _e5916 = dual[(0u + 39u)];
        let _e5922 = dual[(0u + 57u)];
        let _e5928 = dual[(0u + 40u)];
        let _e5934 = dual[(0u + 58u)];
        let _e5940 = dual[(0u + 41u)];
        sroa_u002e_0_u002e_0_ = 0u;
        loop {
            let _e5945 = sroa_u002e_0_u002e_0_;
            e[0u] = 0u;
            e[(0u + 1u)] = 0u;
            e[(0u + 2u)] = 0u;
            e[(0u + _e5945)] = bitcast<u32>(1f);
            let _e5964 = dual[_e1475];
            let _e5965 = bitcast<f32>(_e5964);
            let _e5968 = dual[_e1480];
            let _e5969 = bitcast<f32>(_e5968);
            let _e5972 = dual[_e1485];
            let _e5973 = bitcast<f32>(_e5972);
            let _e5976 = dual[_e1490];
            let _e5977 = bitcast<f32>(_e5976);
            let _e5980 = e[0u];
            let _e5981 = bitcast<f32>(_e5980);
            let _e5984 = e[(0u + 1u)];
            let _e5985 = bitcast<f32>(_e5984);
            let _e5988 = e[(0u + 2u)];
            let _e5989 = bitcast<f32>(_e5988);
            let _e5994 = ((_e5977 * _e5981) + ((_e5969 * _e5989) - (_e5973 * _e5985)));
            let _e5999 = ((_e5977 * _e5985) + ((_e5973 * _e5981) - (_e5965 * _e5989)));
            let _e6004 = (((_e5965 * _e5985) - (_e5969 * _e5981)) + (_e5977 * _e5989));
            let _e6010 = (_e5981 + (((_e5969 * _e6004) - (_e5973 * _e5999)) * 2f));
            let _e6016 = (_e5985 + (((_e5973 * _e5994) - (_e5965 * _e6004)) * 2f));
            let _e6022 = (_e5989 + (((_e5965 * _e5999) - (_e5969 * _e5994)) * 2f));
            let _e6024 = length(vec3<f32>(_e6010, _e6016, _e6022));
            if (_e6024 > 0.000000001f) {
                dir_u002e_sroa_u002e_0_u002e_0_ = (_e6010 / _e6024);
                dir_u002e_sroa_u002e_5_u002e_0_ = (_e6016 / _e6024);
                dir_u002e_sroa_u002e_7_u002e_0_ = (_e6022 / _e6024);
            } else {
                dir_u002e_sroa_u002e_0_u002e_0_ = _e5981;
                dir_u002e_sroa_u002e_5_u002e_0_ = _e5985;
                dir_u002e_sroa_u002e_7_u002e_0_ = _e5989;
            }
            let _e6037 = dir_u002e_sroa_u002e_0_u002e_0_;
            let _e6039 = dir_u002e_sroa_u002e_5_u002e_0_;
            let _e6041 = dir_u002e_sroa_u002e_7_u002e_0_;
            let _e6044 = dual[_e1653];
            let _e6045 = bitcast<f32>(_e6044);
            let _e6048 = dual[_e1658];
            let _e6049 = bitcast<f32>(_e6048);
            let _e6052 = dual[_e1663];
            let _e6053 = bitcast<f32>(_e6052);
            let _e6058 = ((_e5977 * _e6045) + ((_e5969 * _e6053) - (_e5973 * _e6049)));
            let _e6063 = ((_e5977 * _e6049) + ((_e5973 * _e6045) - (_e5965 * _e6053)));
            let _e6068 = (((_e5965 * _e6049) - (_e5969 * _e6045)) + (_e5977 * _e6053));
            let _e6089 = dual[_e1560];
            let _e6090 = bitcast<f32>(_e6089);
            let _e6093 = dual[_e1565];
            let _e6094 = bitcast<f32>(_e6093);
            let _e6097 = dual[_e1570];
            let _e6098 = bitcast<f32>(_e6097);
            let _e6101 = dual[_e1575];
            let _e6102 = bitcast<f32>(_e6101);
            let _e6105 = dual[_e1668];
            let _e6106 = bitcast<f32>(_e6105);
            let _e6109 = dual[_e1673];
            let _e6110 = bitcast<f32>(_e6109);
            let _e6113 = dual[_e1678];
            let _e6114 = bitcast<f32>(_e6113);
            let _e6119 = ((_e6102 * _e6106) + ((_e6094 * _e6114) - (_e6098 * _e6110)));
            let _e6124 = ((_e6102 * _e6110) + ((_e6098 * _e6106) - (_e6090 * _e6114)));
            let _e6129 = (((_e6090 * _e6110) - (_e6094 * _e6106)) + (_e6102 * _e6114));
            let _e6150 = dual[_e1683];
            let _e6151 = bitcast<f32>(_e6150);
            let _e6154 = dual[_e1688];
            let _e6155 = bitcast<f32>(_e6154);
            let _e6158 = dual[_e1693];
            let _e6159 = bitcast<f32>(_e6158);
            let _e6164 = ((_e5977 * _e6151) + ((_e5969 * _e6159) - (_e5973 * _e6155)));
            let _e6169 = ((_e5977 * _e6155) + ((_e5973 * _e6151) - (_e5965 * _e6159)));
            let _e6174 = (((_e5965 * _e6155) - (_e5969 * _e6151)) + (_e5977 * _e6159));
            let _e6207 = dot(vec3<f32>(_e6037, _e6039, _e6041), vec3<f32>(((((bitcast<f32>(_e5874) + (_e6106 + (((_e6094 * _e6129) - (_e6098 * _e6124)) * 2f))) - bitcast<f32>(_e5880)) - (_e6045 + (((_e5969 * _e6068) - (_e5973 * _e6063)) * 2f))) - (_e6151 + (((_e5969 * _e6174) - (_e5973 * _e6169)) * 2f))), ((((bitcast<f32>(_e5886) + (_e6110 + (((_e6098 * _e6119) - (_e6090 * _e6129)) * 2f))) - bitcast<f32>(_e5892)) - (_e6049 + (((_e5973 * _e6058) - (_e5965 * _e6068)) * 2f))) - (_e6155 + (((_e5973 * _e6164) - (_e5965 * _e6174)) * 2f))), (((((_e6114 + (((_e6090 * _e6124) - (_e6094 * _e6119)) * 2f)) + bitcast<f32>(_e5898)) - bitcast<f32>(_e5904)) - (_e6053 + (((_e5965 * _e6063) - (_e5969 * _e6058)) * 2f))) - (_e6159 + (((_e5965 * _e6169) - (_e5969 * _e6164)) * 2f)))));
            let _e6211 = dual[(_e1864 + _e5945)];
            switch _e6211 {
                case 1u: {
                    if !((abs(_e6207) >= 0.0000001f)) {
                    } else {
                        let _e6216 = (0u + _e5945);
                        let _e6219 = pen[_e6216];
                        let _e6220 = bitcast<f32>(_e6219);
                        let _e6222 = (0u + _e5945);
                        let _e6225 = lam[_e6222];
                        let _e6227 = (bitcast<f32>(_e6225) + (_e6207 * _e6220));
                        lam[_e6222] = bitcast<u32>(_e6227);
                        let _e6236 = min((_e6220 + (abs(_e6207) * 10000f)), 10000000000f);
                        pen[_e6216] = bitcast<u32>(_e6236);
                        storage_0_7_[(_e5945 + _e2547)] = _e6227;
                        _8_u002e_sink = _e2575;
                        u002e_sink2_ = _e6236;
                        let _e6246 = _8_u002e_sink;
                        let _e6248 = u002e_sink2_;
                        storage_0_7_[(_e5945 + _e6246)] = _e6248;
                    }
                }
                case 2u: {
                    let _e6252 = (_e1876 + _e5945);
                    let _e6255 = dual[_e6252];
                    let _e6257 = (_e1891 + _e5945);
                    let _e6260 = dual[_e6257];
                    let _e6265 = dual[(0u + _e5945)];
                    let _e6266 = bitcast<f32>(_e6265);
                    let _e6270 = !((_e6207 <= (bitcast<f32>(_e6255) + 0.002f)));
                    let _e6274 = !((_e6207 >= (bitcast<f32>(_e6260) + -0.002f)));
                    if (_e6270 & _e6274) {
                        if (_e6266 < 0f) {
                            state_u002e_sroa_u002e_0_u002e_0_1 = 1u;
                        } else {
                            state_u002e_sroa_u002e_0_u002e_0_1 = select(0u, 2u, (_e6266 > 0f));
                        }
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_1 = select(1u, select(2u, 0u, _e6274), _e6270);
                    }
                    let _e6293 = state_u002e_sroa_u002e_0_u002e_0_1;
                    if (_e6293 == 0u) {
                        _8_u002e_sink = _e1445;
                        u002e_sink2_ = 0f;
                        let _e6300 = _8_u002e_sink;
                        let _e6302 = u002e_sink2_;
                        storage_0_7_[(_e5945 + _e6300)] = _e6302;
                    } else {
                        let _e6307 = (_e6293 == 1u);
                        let _e6310 = dual[_e2087];
                        let _e6311 = bitcast<f32>(_e6310);
                        let _e6314 = dual[_e2089];
                        let _e6315 = bitcast<f32>(_e6314);
                        let _e6318 = dual[_e2091];
                        let _e6319 = bitcast<f32>(_e6318);
                        let _e6322 = dual[_e2093];
                        let _e6323 = bitcast<f32>(_e6322);
                        let _e6328 = (((_e5989 * _e6315) - (_e5985 * _e6319)) + (_e5981 * _e6323));
                        let _e6333 = (((_e5981 * _e6319) - (_e5989 * _e6311)) + (_e5985 * _e6323));
                        let _e6338 = (((_e5985 * _e6311) - (_e5981 * _e6315)) + (_e5989 * _e6323));
                        let _e6344 = (_e5981 + (((_e6315 * _e6338) - (_e6319 * _e6333)) * 2f));
                        let _e6350 = (_e5985 + (((_e6319 * _e6328) - (_e6311 * _e6338)) * 2f));
                        let _e6356 = (_e5989 + (((_e6311 * _e6333) - (_e6315 * _e6328)) * 2f));
                        let _e6358 = length(vec3<f32>(_e6344, _e6350, _e6356));
                        if (_e6358 > 0.000000001f) {
                            axis0_u002e_sroa_u002e_0_u002e_0_ = (_e6344 / _e6358);
                            axis0_u002e_sroa_u002e_5_u002e_0_ = (_e6350 / _e6358);
                            axis0_u002e_sroa_u002e_7_u002e_0_ = (_e6356 / _e6358);
                        } else {
                            axis0_u002e_sroa_u002e_0_u002e_0_ = _e5981;
                            axis0_u002e_sroa_u002e_5_u002e_0_ = _e5985;
                            axis0_u002e_sroa_u002e_7_u002e_0_ = _e5989;
                        }
                        let _e6371 = axis0_u002e_sroa_u002e_0_u002e_0_;
                        let _e6373 = axis0_u002e_sroa_u002e_5_u002e_0_;
                        let _e6375 = axis0_u002e_sroa_u002e_7_u002e_0_;
                        let _e6380 = (((_e6053 * _e6315) - (_e6049 * _e6319)) + (_e6045 * _e6323));
                        let _e6385 = (((_e6045 * _e6319) - (_e6053 * _e6311)) + (_e6049 * _e6323));
                        let _e6390 = (((_e6049 * _e6311) - (_e6045 * _e6315)) + (_e6053 * _e6323));
                        let _e6411 = dual[_e2095];
                        let _e6412 = bitcast<f32>(_e6411);
                        let _e6415 = dual[_e2097];
                        let _e6416 = bitcast<f32>(_e6415);
                        let _e6419 = dual[_e2099];
                        let _e6420 = bitcast<f32>(_e6419);
                        let _e6423 = dual[_e2101];
                        let _e6424 = bitcast<f32>(_e6423);
                        let _e6429 = (((_e6114 * _e6416) - (_e6110 * _e6420)) + (_e6106 * _e6424));
                        let _e6434 = (((_e6106 * _e6420) - (_e6114 * _e6412)) + (_e6110 * _e6424));
                        let _e6439 = (((_e6110 * _e6412) - (_e6106 * _e6416)) + (_e6114 * _e6424));
                        let _e6462 = (((_e6159 * _e6315) - (_e6155 * _e6319)) + (_e6151 * _e6323));
                        let _e6467 = (((_e6151 * _e6319) - (_e6159 * _e6311)) + (_e6155 * _e6323));
                        let _e6472 = (((_e6155 * _e6311) - (_e6151 * _e6315)) + (_e6159 * _e6323));
                        let _e6509 = dual[select(_e6257, _e6252, _e6307)];
                        let _e6510 = bitcast<f32>(_e6509);
                        let _e6511 = (dot(vec3<f32>(_e6371, _e6373, _e6375), vec3<f32>(((((bitcast<f32>(_e5910) + (_e6106 + (((_e6416 * _e6439) - (_e6420 * _e6434)) * 2f))) - bitcast<f32>(_e5916)) - (_e6045 + (((_e6315 * _e6390) - (_e6319 * _e6385)) * 2f))) - (_e6151 + (((_e6315 * _e6472) - (_e6319 * _e6467)) * 2f))), ((((bitcast<f32>(_e5922) + (_e6110 + (((_e6420 * _e6429) - (_e6412 * _e6439)) * 2f))) - bitcast<f32>(_e5928)) - (_e6049 + (((_e6319 * _e6380) - (_e6311 * _e6390)) * 2f))) - (_e6155 + (((_e6319 * _e6462) - (_e6311 * _e6472)) * 2f))), ((((bitcast<f32>(_e5934) + (_e6114 + (((_e6412 * _e6434) - (_e6416 * _e6429)) * 2f))) - bitcast<f32>(_e5940)) - (_e6053 + (((_e6311 * _e6385) - (_e6315 * _e6380)) * 2f))) - (_e6159 + (((_e6311 * _e6467) - (_e6315 * _e6462)) * 2f))))) - _e6510);
                        if _e6307 {
                            violation_u002e_sroa_u002e_0_u002e_0_1 = min(_e6511, 0f);
                        } else {
                            violation_u002e_sroa_u002e_0_u002e_0_1 = max(_e6511, 0f);
                        }
                        let _e6519 = violation_u002e_sroa_u002e_0_u002e_0_1;
                        let _e6523 = ((_e6207 - _e6510) - (_e6519 * 0.99f));
                        if !((abs(_e6523) >= 0.0000001f)) {
                        } else {
                            let _e6528 = (0u + _e5945);
                            let _e6531 = pen[_e6528];
                            let _e6532 = bitcast<f32>(_e6531);
                            let _e6534 = (_e6266 + (_e6523 * _e6532));
                            if _e6307 {
                                dual_u002e_sroa_u002e_0_u002e_0_1 = min(_e6534, 0f);
                            } else {
                                dual_u002e_sroa_u002e_0_u002e_0_1 = max(_e6534, 0f);
                            }
                            let _e6542 = dual_u002e_sroa_u002e_0_u002e_0_1;
                            storage_0_7_[(_e5945 + _e1445)] = _e6542;
                            let _e6551 = min((_e6532 + (abs(_e6523) * 10000f)), 10000f);
                            pen[_e6528] = bitcast<u32>(_e6551);
                            _8_u002e_sink = _e2575;
                            u002e_sink2_ = _e6551;
                            let _e6558 = _8_u002e_sink;
                            let _e6560 = u002e_sink2_;
                            storage_0_7_[(_e5945 + _e6558)] = _e6560;
                        }
                    }
                }
                default: {
                }
            }
            let _e6565 = (_e5945 + 1u);
            if (_e6565 == 3u) {
                break;
            } else {
                sroa_u002e_0_u002e_0_ = _e6565;
                continue;
            }
        }
        let _e6570 = (_e14 + 23u);
        let _e6573 = storage_0_7_[_e6570];
        let _e6578 = storage_0_7_[(_e14 + 24u)];
        let _e6583 = storage_0_7_[(_e14 + 25u)];
        lam_a[0u] = bitcast<u32>(_e6573);
        lam_a[(0u + 1u)] = bitcast<u32>(_e6578);
        lam_a[(0u + 2u)] = bitcast<u32>(_e6583);
        let _e6598 = (_e14 + 26u);
        let _e6601 = storage_0_7_[_e6598];
        let _e6606 = storage_0_7_[(_e14 + 27u)];
        let _e6611 = storage_0_7_[(_e14 + 28u)];
        pen_a[0u] = bitcast<u32>(_e6601);
        pen_a[(0u + 1u)] = bitcast<u32>(_e6606);
        pen_a[(0u + 2u)] = bitcast<u32>(_e6611);
        let _e6627 = dual[_e1475];
        let _e6628 = bitcast<f32>(_e6627);
        let _e6633 = dual[(0u + 29u)];
        let _e6634 = bitcast<f32>(_e6633);
        let _e6639 = dual[(0u + 30u)];
        let _e6640 = bitcast<f32>(_e6639);
        let _e6645 = dual[(0u + 31u)];
        let _e6646 = bitcast<f32>(_e6645);
        let _e6649 = dual[_e1560];
        let _e6650 = bitcast<f32>(_e6649);
        let _e6653 = dual[_e1565];
        let _e6654 = bitcast<f32>(_e6653);
        let _e6657 = dual[_e1570];
        let _e6658 = bitcast<f32>(_e6657);
        let _e6661 = dual[_e1575];
        let _e6662 = bitcast<f32>(_e6661);
        let _e6669 = ((_e6640 * _e6654) + (((_e6646 * _e6650) - (_e6628 * _e6662)) - (_e6634 * _e6658)));
        let _e6676 = ((((_e6646 * _e6654) + (_e6628 * _e6658)) - (_e6634 * _e6662)) - (_e6640 * _e6650));
        let _e6683 = (((_e6634 * _e6650) + ((_e6646 * _e6658) - (_e6628 * _e6654))) - (_e6640 * _e6662));
        let _e6690 = ((_e6640 * _e6658) + ((_e6634 * _e6654) + ((_e6628 * _e6650) + (_e6646 * _e6662))));
        let _e6693 = dual[_e1698];
        let _e6694 = bitcast<f32>(_e6693);
        let _e6697 = dual[_e1703];
        let _e6698 = bitcast<f32>(_e6697);
        let _e6701 = dual[_e1708];
        let _e6702 = bitcast<f32>(_e6701);
        let _e6705 = dual[_e1713];
        let _e6706 = bitcast<f32>(_e6705);
        let _e6714 = ((_e6698 * _e6683) + (((_e6669 * _e6706) - (_e6694 * _e6690)) - (_e6702 * _e6676)));
        let _e6721 = (((_e6676 * _e6706) + ((_e6702 * _e6669) - (_e6698 * _e6690))) - (_e6694 * _e6683));
        let _e6728 = ((_e6683 * _e6706) + ((_e6694 * _e6676) + ((_e6669 * -(_e6698)) - (_e6702 * _e6690))));
        let _e6735 = ((_e6702 * _e6683) + ((_e6698 * _e6676) + ((_e6690 * _e6706) + (_e6694 * _e6669))));
        let _e6737 = (_e6735 < 0f);
        let _e6741 = select(_e6728, -(_e6728), _e6737);
        let _e6742 = select(_e6721, -(_e6721), _e6737);
        let _e6743 = select(_e6714, -(_e6714), _e6737);
        let _e6745 = length(vec3<f32>(_e6743, _e6742, _e6741));
        if (_e6745 < 0.000000001f) {
            diff_u002e_sroa_u002e_0_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_7_u002e_0_ = 0f;
        } else {
            let _e6757 = (atan2(_e6745, abs(_e6735)) * 2f);
            diff_u002e_sroa_u002e_0_u002e_0_ = ((_e6743 * _e6757) / _e6745);
            diff_u002e_sroa_u002e_5_u002e_0_ = ((_e6742 * _e6757) / _e6745);
            diff_u002e_sroa_u002e_7_u002e_0_ = ((_e6741 * _e6757) / _e6745);
        }
        let _e6768 = diff_u002e_sroa_u002e_0_u002e_0_;
        let _e6770 = diff_u002e_sroa_u002e_5_u002e_0_;
        let _e6772 = diff_u002e_sroa_u002e_7_u002e_0_;
        sroa_u002e_0_u002e_0_1 = 0u;
        loop {
            let _e6784 = sroa_u002e_0_u002e_0_1;
            e2_[0u] = 0u;
            e2_[(0u + 1u)] = 0u;
            e2_[(0u + 2u)] = 0u;
            e2_[(0u + _e6784)] = bitcast<u32>(1f);
            let _e6804 = dual[(_e1906 + _e6784)];
            switch _e6804 {
                case 1u: {
                    let _e6807 = e2_[0u];
                    let _e6811 = e2_[(0u + 1u)];
                    let _e6815 = e2_[(0u + 2u)];
                    let _e6819 = dot(vec3<f32>(_e6768, _e6770, _e6772), vec3<f32>(bitcast<f32>(_e6807), bitcast<f32>(_e6811), bitcast<f32>(_e6815)));
                    if !((abs(_e6819) >= 0.0000001f)) {
                    } else {
                        let _e6824 = (0u + _e6784);
                        let _e6827 = pen_a[_e6824];
                        let _e6828 = bitcast<f32>(_e6827);
                        let _e6830 = (0u + _e6784);
                        let _e6833 = lam_a[_e6830];
                        let _e6835 = (bitcast<f32>(_e6833) + (_e6819 * _e6828));
                        lam_a[_e6830] = bitcast<u32>(_e6835);
                        let _e6844 = min((_e6828 + (abs(_e6819) * 100f)), 10000000000f);
                        pen_a[_e6824] = bitcast<u32>(_e6844);
                        storage_0_7_[(_e6784 + _e6570)] = _e6835;
                        _188_u002e_sink = _e6598;
                        u002e_sink1_ = _e6844;
                        let _e6854 = _188_u002e_sink;
                        let _e6856 = u002e_sink1_;
                        storage_0_7_[(_e6784 + _e6854)] = _e6856;
                    }
                }
                case 2u: {
                    let _e6862 = dual[_e1475];
                    let _e6863 = bitcast<f32>(_e6862);
                    let _e6866 = dual[_e1480];
                    let _e6867 = bitcast<f32>(_e6866);
                    let _e6870 = dual[_e1485];
                    let _e6871 = bitcast<f32>(_e6870);
                    let _e6874 = dual[_e1490];
                    let _e6875 = bitcast<f32>(_e6874);
                    let _e6878 = e2_[0u];
                    let _e6879 = bitcast<f32>(_e6878);
                    let _e6882 = e2_[(0u + 1u)];
                    let _e6883 = bitcast<f32>(_e6882);
                    let _e6886 = e2_[(0u + 2u)];
                    let _e6887 = bitcast<f32>(_e6886);
                    let _e6921 = (atan2(dot(vec3<f32>(((_e6654 * _e6871) + (((_e6650 * _e6875) - (_e6662 * _e6863)) - (_e6658 * _e6867))), ((((_e6658 * _e6863) + (_e6654 * _e6875)) - (_e6662 * _e6867)) - (_e6650 * _e6871)), (((_e6650 * _e6867) + ((_e6658 * _e6875) - (_e6654 * _e6863))) - (_e6662 * _e6871))), vec3<f32>(_e6879, _e6883, _e6887)), ((_e6658 * _e6871) + ((_e6654 * _e6867) + ((_e6650 * _e6863) + (_e6662 * _e6875))))) * 2f);
                    let _e6935 = (atan2(dot(vec3<f32>(_e6694, _e6698, _e6702), vec3<f32>(_e6879, _e6883, _e6887)), _e6706) * 2f);
                    let _e6944 = ((_e6921 - (floor(((_e6921 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - (_e6935 - (floor(((_e6935 + 3.1415927f) / 6.2831855f)) * 6.2831855f)));
                    let _e6945 = (_e1918 + _e6784);
                    let _e6948 = dual[_e6945];
                    let _e6950 = (_e1933 + _e6784);
                    let _e6953 = dual[_e6950];
                    let _e6960 = dual[((0u + _e6784) + 3u)];
                    let _e6961 = bitcast<f32>(_e6960);
                    let _e6965 = !((_e6944 <= (bitcast<f32>(_e6948) + 0.005f)));
                    let _e6969 = !((_e6944 >= (bitcast<f32>(_e6953) + -0.005f)));
                    if (_e6965 & _e6969) {
                        if (_e6961 < 0f) {
                            state_u002e_sroa_u002e_0_u002e_0_3 = 1u;
                        } else {
                            state_u002e_sroa_u002e_0_u002e_0_3 = select(0u, 2u, (_e6961 > 0f));
                        }
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_3 = select(1u, select(2u, 0u, _e6969), _e6965);
                    }
                    let _e6988 = state_u002e_sroa_u002e_0_u002e_0_3;
                    if (_e6988 == 0u) {
                        _188_u002e_sink = _e1460;
                        u002e_sink1_ = 0f;
                        let _e6995 = _188_u002e_sink;
                        let _e6997 = u002e_sink1_;
                        storage_0_7_[(_e6784 + _e6995)] = _e6997;
                    } else {
                        let _e7002 = (_e6988 == 1u);
                        let _e7005 = dual[_e2087];
                        let _e7006 = bitcast<f32>(_e7005);
                        let _e7009 = dual[_e2089];
                        let _e7010 = bitcast<f32>(_e7009);
                        let _e7013 = dual[_e2091];
                        let _e7014 = bitcast<f32>(_e7013);
                        let _e7017 = dual[_e2093];
                        let _e7018 = bitcast<f32>(_e7017);
                        let _e7021 = dual[_e2095];
                        let _e7022 = bitcast<f32>(_e7021);
                        let _e7025 = dual[_e2097];
                        let _e7026 = bitcast<f32>(_e7025);
                        let _e7029 = dual[_e2099];
                        let _e7030 = bitcast<f32>(_e7029);
                        let _e7033 = dual[_e2101];
                        let _e7034 = bitcast<f32>(_e7033);
                        let _e7068 = (atan2(dot(vec3<f32>(((_e7014 * _e7026) + (((_e7018 * _e7022) - (_e7006 * _e7034)) - (_e7010 * _e7030))), ((((_e7018 * _e7026) + (_e7006 * _e7030)) - (_e7010 * _e7034)) - (_e7014 * _e7022)), (((_e7010 * _e7022) + ((_e7018 * _e7030) - (_e7006 * _e7026))) - (_e7014 * _e7034))), vec3<f32>(_e6879, _e6883, _e6887)), ((_e7014 * _e7030) + ((_e7010 * _e7026) + ((_e7006 * _e7022) + (_e7018 * _e7034))))) * 2f);
                        let _e7082 = (atan2(dot(vec3<f32>(_e6694, _e6698, _e6702), vec3<f32>(_e6879, _e6883, _e6887)), _e6706) * 2f);
                        let _e7095 = dual[select(_e6950, _e6945, _e7002)];
                        let _e7096 = bitcast<f32>(_e7095);
                        let _e7097 = (((_e7068 - (floor(((_e7068 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - (_e7082 - (floor(((_e7082 + 3.1415927f) / 6.2831855f)) * 6.2831855f))) - _e7096);
                        if _e7002 {
                            violation_u002e_sroa_u002e_0_u002e_0_3 = min(_e7097, 0f);
                        } else {
                            violation_u002e_sroa_u002e_0_u002e_0_3 = max(_e7097, 0f);
                        }
                        let _e7105 = violation_u002e_sroa_u002e_0_u002e_0_3;
                        let _e7109 = ((_e6944 - _e7096) - (_e7105 * 0.99f));
                        if !((abs(_e7109) >= 0.0000001f)) {
                        } else {
                            let _e7114 = (0u + _e6784);
                            let _e7117 = pen_a[_e7114];
                            let _e7118 = bitcast<f32>(_e7117);
                            let _e7120 = (_e6961 + (_e7109 * _e7118));
                            if _e7002 {
                                dual4_u002e_sroa_u002e_0_u002e_0_ = min(_e7120, 0f);
                            } else {
                                dual4_u002e_sroa_u002e_0_u002e_0_ = max(_e7120, 0f);
                            }
                            let _e7128 = dual4_u002e_sroa_u002e_0_u002e_0_;
                            storage_0_7_[(_e6784 + _e1460)] = _e7128;
                            let _e7137 = min((_e7118 + (abs(_e7109) * 100f)), 10000f);
                            pen_a[_e7114] = bitcast<u32>(_e7137);
                            _188_u002e_sink = _e6598;
                            u002e_sink1_ = _e7137;
                            let _e7144 = _188_u002e_sink;
                            let _e7146 = u002e_sink1_;
                            storage_0_7_[(_e6784 + _e7144)] = _e7146;
                        }
                    }
                }
                default: {
                }
            }
            let _e7151 = (_e6784 + 1u);
            if (_e7151 == 3u) {
                break;
            } else {
                sroa_u002e_0_u002e_0_1 = _e7151;
                continue;
            }
        }
    }
    return;
}

fn _RINvCs_14ornis_gpu_avbd17contact_dual_laneNtNtCs_16ornis_gpu_shader6access9ReadWriteEB2_(index_1: u32, points_off: u32, sides_off: u32) {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_2: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_3: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_4: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_5: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_u002e_sink: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_u002e_sink_1: f32;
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
    var lam_u002e_sroa_u002e_0_u002e_0_2: f32;
    var lam_u002e_sroa_u002e_0_u002e_0_3: f32;
    var lam_u002e_sroa_u002e_5_u002e_0_: f32;
    var lam_u002e_sroa_u002e_5_u002e_0_1: f32;
    var lam_u002e_sroa_u002e_9_u002e_0_: f32;
    var lam_u002e_sroa_u002e_9_u002e_0_1: f32;
    var out_u002e_47_: f32;
    var out_u002e_49_: f32;
    var out_u002e_52_: f32;
    var out_u002e_54_: f32;
    var out_u002e_56_: f32;
    var out_u002e_58_: f32;
    var pen_u002e_sroa_u002e_0_u002e_0_2: f32;
    var pen_u002e_sroa_u002e_0_u002e_0_3: f32;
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
    var spin_u002e_sroa_u002e_0_u002e_0_2: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_3: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_2: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_3: f32;
    var spin_u002e_sroa_u002e_7_u002e_0_: f32;
    var spin_u002e_sroa_u002e_7_u002e_0_1: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_2: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_3: f32;
    var u002e_sink6_: u32;
    var u002e_sink_1: u32;

    let _e4 = (index_1 * 20u);
    let _e9 = storage_0_7_[(_e4 + 10u)];
    if !((_e9 <= 0.5f)) {
    } else {
        return;
    }
    let _e15 = storage_0_7_[_e4];
    let _e16 = u32(_e15);
    let _e21 = storage_0_7_[(_e4 | 1u)];
    let _e22 = u32(_e21);
    let _e27 = storage_0_7_[(_e4 | 2u)];
    let _e32 = storage_0_7_[(_e4 | 3u)];
    let _e37 = storage_0_7_[(_e4 + 4u)];
    let _e42 = storage_0_7_[(_e4 + 11u)];
    let _e47 = storage_0_7_[(_e4 + 12u)];
    let _e52 = storage_0_7_[(_e4 + 13u)];
    let _e57 = storage_0_7_[(_e4 + 5u)];
    let _e62 = storage_0_7_[(_e4 + 6u)];
    let _e64 = (_e16 * 40u);
    let _e66 = (_e16 << 3u);
    let _e69 = storage_0_6_[_e66];
    let _e74 = storage_0_6_[(_e66 | 1u)];
    let _e79 = storage_0_6_[(_e66 | 2u)];
    let _e84 = storage_0_0_[(_e64 + 24u)];
    let _e89 = storage_0_0_[(_e64 + 25u)];
    let _e94 = storage_0_0_[(_e64 + 26u)];
    let _e99 = storage_0_6_[(_e66 | 4u)];
    let _e104 = storage_0_6_[(_e66 | 5u)];
    let _e109 = storage_0_6_[(_e66 | 6u)];
    let _e114 = storage_0_6_[(_e66 | 7u)];
    let _e119 = storage_0_0_[(_e64 + 28u)];
    let _e124 = storage_0_0_[(_e64 + 29u)];
    let _e129 = storage_0_0_[(_e64 + 30u)];
    let _e134 = storage_0_0_[(_e64 + 31u)];
    let _e142 = ((_e109 * _e124) + (((_e99 * _e134) - (_e114 * _e119)) - (_e104 * _e129)));
    let _e149 = ((((_e99 * _e129) - (_e114 * _e124)) + (_e104 * _e134)) - (_e109 * _e119));
    let _e156 = ((_e109 * _e134) + ((_e104 * _e119) + ((_e99 * -(_e124)) - (_e114 * _e129))));
    let _e163 = ((_e109 * _e129) + ((_e104 * _e124) + ((_e99 * _e119) + (_e114 * _e134))));
    let _e165 = (_e163 < 0f);
    let _e169 = select(_e156, -(_e156), _e165);
    let _e170 = select(_e149, -(_e149), _e165);
    let _e171 = select(_e142, -(_e142), _e165);
    let _e173 = length(vec3<f32>(_e171, _e170, _e169));
    if (_e173 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_2 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_2 = 0f;
        spin_u002e_sroa_u002e_7_u002e_0_ = 0f;
    } else {
        let _e185 = (atan2(_e173, abs(_e163)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_2 = ((_e171 * _e185) / _e173);
        spin_u002e_sroa_u002e_5_u002e_0_2 = ((_e170 * _e185) / _e173);
        spin_u002e_sroa_u002e_7_u002e_0_ = ((_e169 * _e185) / _e173);
    }
    let _e196 = spin_u002e_sroa_u002e_0_u002e_0_2;
    let _e198 = spin_u002e_sroa_u002e_5_u002e_0_2;
    let _e200 = spin_u002e_sroa_u002e_7_u002e_0_;
    let _e205 = storage_0_0_[(_e64 + 14u)];
    let _e207 = (_e205 > 0.5f);
    let _e212 = storage_0_0_[(_e64 + 15u)];
    let _e214 = (_e22 * 40u);
    let _e216 = (_e22 << 3u);
    let _e219 = storage_0_6_[_e216];
    let _e221 = (_e216 | 1u);
    let _e224 = storage_0_6_[_e221];
    let _e226 = (_e216 | 2u);
    let _e229 = storage_0_6_[_e226];
    let _e231 = (_e214 + 24u);
    let _e234 = storage_0_0_[_e231];
    let _e236 = (_e214 + 25u);
    let _e239 = storage_0_0_[_e236];
    let _e241 = (_e214 + 26u);
    let _e244 = storage_0_0_[_e241];
    let _e246 = (_e216 | 4u);
    let _e249 = storage_0_6_[_e246];
    let _e251 = (_e216 | 5u);
    let _e254 = storage_0_6_[_e251];
    let _e256 = (_e216 | 6u);
    let _e259 = storage_0_6_[_e256];
    let _e261 = (_e216 | 7u);
    let _e264 = storage_0_6_[_e261];
    let _e266 = (_e214 + 28u);
    let _e269 = storage_0_0_[_e266];
    let _e271 = (_e214 + 29u);
    let _e274 = storage_0_0_[_e271];
    let _e276 = (_e214 + 30u);
    let _e279 = storage_0_0_[_e276];
    let _e281 = (_e214 + 31u);
    let _e284 = storage_0_0_[_e281];
    let _e292 = ((_e259 * _e274) + (((_e249 * _e284) - (_e264 * _e269)) - (_e254 * _e279)));
    let _e299 = ((((_e249 * _e279) - (_e264 * _e274)) + (_e254 * _e284)) - (_e259 * _e269));
    let _e306 = ((_e259 * _e284) + ((_e254 * _e269) + ((_e249 * -(_e274)) - (_e264 * _e279))));
    let _e313 = ((_e259 * _e279) + ((_e254 * _e274) + ((_e249 * _e269) + (_e264 * _e284))));
    let _e315 = (_e313 < 0f);
    let _e319 = select(_e306, -(_e306), _e315);
    let _e320 = select(_e299, -(_e299), _e315);
    let _e321 = select(_e292, -(_e292), _e315);
    let _e323 = length(vec3<f32>(_e321, _e320, _e319));
    if (_e323 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_3 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_3 = 0f;
        spin_u002e_sroa_u002e_7_u002e_0_1 = 0f;
    } else {
        let _e335 = (atan2(_e323, abs(_e313)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_3 = ((_e321 * _e335) / _e323);
        spin_u002e_sroa_u002e_5_u002e_0_3 = ((_e320 * _e335) / _e323);
        spin_u002e_sroa_u002e_7_u002e_0_1 = ((_e319 * _e335) / _e323);
    }
    let _e346 = spin_u002e_sroa_u002e_0_u002e_0_3;
    let _e348 = spin_u002e_sroa_u002e_5_u002e_0_3;
    let _e350 = spin_u002e_sroa_u002e_7_u002e_0_1;
    let _e355 = storage_0_0_[(_e214 + 14u)];
    let _e357 = (_e355 > 0.5f);
    let _e362 = storage_0_0_[(_e214 + 15u)];
    let _e367 = storage_0_7_[(_e4 + 14u)];
    let _e372 = storage_0_7_[(_e4 + 15u)];
    let _e377 = storage_0_7_[(_e4 + 7u)];
    let _e380 = ((_e37 * _e47) - (_e32 * _e52));
    let _e383 = ((_e27 * _e52) - (_e37 * _e42));
    let _e386 = ((_e32 * _e42) - (_e27 * _e47));
    let _e391 = storage_0_7_[(_e4 + 8u)];
    let _e397 = storage_0_7_[(_e4 + 9u)];
    let _e398 = u32(_e397);
    let _e403 = storage_0_7_[(_e4 + 16u)];
    let _e404 = u32(_e403);
    let _e409 = storage_0_7_[(_e4 + 17u)];
    let _e410 = u32(_e409);
    let _e415 = storage_0_7_[(_e4 + 18u)];
    let _e416 = u32(_e415);
    let _e421 = storage_0_7_[(_e4 + 19u)];
    let _e422 = u32(_e421);
    if (_e398 == 0u) {
        return;
    }
    let _e431 = (_e422 == 0u);
    let _e433 = (_e377 <= 0f);
    let _e451 = (_e377 > 0f);
    let _e455 = (_e69 - _e84);
    let _e456 = (_e74 - _e89);
    let _e457 = (_e79 - _e94);
    let _e458 = (_e219 - _e234);
    let _e459 = (_e224 - _e239);
    let _e460 = (_e229 - _e244);
    let _e463 = !((_e377 <= 0f));
    let _e472 = (_e196 - _e346);
    let _e473 = (_e198 - _e348);
    let _e474 = (_e200 - _e350);
    point_index_u002e_sroa_u002e_0_ = 0u;
    loop {
        let _e488 = point_index_u002e_sroa_u002e_0_;
        let _e492 = (((_e488 + u32(_e391)) << 4u) + points_off);
        if (_e410 == (0u - _e422)) {
            let _e495 = storage_0_7_[_e492];
            let _e500 = storage_0_7_[(_e492 + 1u)];
            let _e505 = storage_0_7_[(_e492 + 2u)];
            let _e510 = storage_0_7_[(_e492 + 3u)];
            let _e515 = storage_0_7_[(_e492 + 4u)];
            let _e520 = storage_0_7_[(_e492 + 5u)];
            let _e522 = (_e492 + 6u);
            let _e525 = storage_0_7_[_e522];
            let _e530 = storage_0_7_[(_e492 + 7u)];
            let _e535 = storage_0_7_[(_e492 + 8u)];
            let _e537 = (_e492 + 9u);
            let _e540 = storage_0_7_[_e537];
            let _e545 = storage_0_7_[(_e492 + 10u)];
            let _e550 = storage_0_7_[(_e492 + 11u)];
            if _e207 {
                ra_w_u002e_sroa_u002e_0_u002e_0_ = (_e27 * -(_e212));
                ra_w_u002e_sroa_u002e_6_u002e_0_ = (_e32 * -(_e212));
                ra_w_u002e_sroa_u002e_9_u002e_0_ = (_e37 * -(_e212));
            } else {
                let _e558 = ((_e114 * _e495) + ((_e104 * _e505) - (_e109 * _e500)));
                let _e563 = ((_e114 * _e500) + ((_e109 * _e495) - (_e99 * _e505)));
                let _e568 = (((_e99 * _e500) - (_e104 * _e495)) + (_e114 * _e505));
                ra_w_u002e_sroa_u002e_0_u002e_0_ = (_e495 + (((_e104 * _e568) - (_e109 * _e563)) * 2f));
                ra_w_u002e_sroa_u002e_6_u002e_0_ = (_e500 + (((_e109 * _e558) - (_e99 * _e568)) * 2f));
                ra_w_u002e_sroa_u002e_9_u002e_0_ = (_e505 + (((_e99 * _e563) - (_e104 * _e558)) * 2f));
            }
            let _e591 = ra_w_u002e_sroa_u002e_0_u002e_0_;
            let _e593 = ra_w_u002e_sroa_u002e_6_u002e_0_;
            let _e595 = ra_w_u002e_sroa_u002e_9_u002e_0_;
            if _e357 {
                rb_w_u002e_sroa_u002e_0_u002e_0_ = (_e27 * _e362);
                rb_w_u002e_sroa_u002e_6_u002e_0_ = (_e32 * _e362);
                rb_w_u002e_sroa_u002e_9_u002e_0_ = (_e37 * _e362);
            } else {
                let _e603 = ((_e264 * _e510) + ((_e254 * _e520) - (_e259 * _e515)));
                let _e608 = ((_e264 * _e515) + ((_e259 * _e510) - (_e249 * _e520)));
                let _e613 = (((_e249 * _e515) - (_e254 * _e510)) + (_e264 * _e520));
                rb_w_u002e_sroa_u002e_0_u002e_0_ = (_e510 + (((_e254 * _e613) - (_e259 * _e608)) * 2f));
                rb_w_u002e_sroa_u002e_6_u002e_0_ = (_e515 + (((_e259 * _e603) - (_e249 * _e613)) * 2f));
                rb_w_u002e_sroa_u002e_9_u002e_0_ = (_e520 + (((_e249 * _e608) - (_e254 * _e603)) * 2f));
            }
            let _e636 = rb_w_u002e_sroa_u002e_0_u002e_0_;
            let _e638 = rb_w_u002e_sroa_u002e_6_u002e_0_;
            let _e640 = rb_w_u002e_sroa_u002e_9_u002e_0_;
            if (_e451 | (_e207 | _e357)) {
                _0_u002e_sroa_u002e_0_u002e_0_4 = select((_e377 + 0.01f), 0f, _e451);
            } else {
                let _e646 = ((_e134 * _e495) + ((_e124 * _e505) - (_e129 * _e500)));
                let _e651 = ((_e134 * _e500) + ((_e129 * _e495) - (_e119 * _e505)));
                let _e656 = (((_e119 * _e500) - (_e124 * _e495)) + (_e134 * _e505));
                let _e679 = ((_e284 * _e510) + ((_e274 * _e520) - (_e279 * _e515)));
                let _e684 = ((_e284 * _e515) + ((_e279 * _e510) - (_e269 * _e520)));
                let _e689 = (((_e269 * _e515) - (_e274 * _e510)) + (_e284 * _e520));
                _0_u002e_sroa_u002e_0_u002e_0_4 = (dot(vec3<f32>(_e27, _e32, _e37), vec3<f32>((((_e84 + (_e495 + (((_e124 * _e656) - (_e129 * _e651)) * 2f))) - _e234) - (_e510 + (((_e274 * _e689) - (_e279 * _e684)) * 2f))), (((_e89 + (_e500 + (((_e129 * _e646) - (_e119 * _e656)) * 2f))) - _e239) - (_e515 + (((_e279 * _e679) - (_e269 * _e689)) * 2f))), (((_e94 + (_e505 + (((_e119 * _e651) - (_e124 * _e646)) * 2f))) - _e244) - (_e520 + (((_e269 * _e684) - (_e274 * _e679)) * 2f))))) + 0.01f);
            }
            let _e724 = _0_u002e_sroa_u002e_0_u002e_0_4;
            let _e745 = dot(vec3<f32>(((_e37 * _e593) - (_e32 * _e595)), ((_e27 * _e595) - (_e37 * _e591)), ((_e32 * _e591) - (_e27 * _e593))), vec3<f32>(_e196, _e198, _e200));
            let _e748 = dot(vec3<f32>(((_e37 * _e638) - (_e32 * _e640)), ((_e27 * _e640) - (_e37 * _e636)), ((_e32 * _e636) - (_e27 * _e638))), vec3<f32>(_e346, _e348, _e350));
            let _e769 = ((_e724 * 0.00999999f) + dot(vec3<f32>(_e27, _e32, _e37), vec3<f32>(((_e455 + (_e27 * _e745)) - (_e458 + (_e27 * _e748))), ((_e456 + (_e32 * _e745)) - (_e459 + (_e32 * _e748))), ((_e457 + (_e37 * _e745)) - (_e460 + (_e37 * _e748))))));
            let _e783 = (dot(vec3<f32>(((_e69 + _e591) - (_e219 + _e636)), ((_e74 + _e593) - (_e224 + _e638)), ((_e79 + _e595) - (_e229 + _e640))), vec3<f32>(_e27, _e32, _e37)) * 0.5f);
            let _e784 = (_e27 * _e783);
            let _e785 = (_e591 - _e784);
            let _e786 = (_e32 * _e783);
            let _e787 = (_e593 - _e786);
            let _e788 = (_e37 * _e783);
            let _e789 = (_e595 - _e788);
            let _e790 = (_e636 + _e784);
            let _e791 = (_e638 + _e786);
            let _e792 = (_e640 + _e788);
            let _e813 = dot(vec3<f32>(((_e52 * _e787) - (_e47 * _e789)), ((_e42 * _e789) - (_e52 * _e785)), ((_e47 * _e785) - (_e42 * _e787))), vec3<f32>(_e196, _e198, _e200));
            let _e816 = dot(vec3<f32>(((_e52 * _e791) - (_e47 * _e792)), ((_e42 * _e792) - (_e52 * _e790)), ((_e47 * _e790) - (_e42 * _e791))), vec3<f32>(_e346, _e348, _e350));
            let _e836 = (dot(vec3<f32>(_e42, _e47, _e52), vec3<f32>(((_e455 + (_e42 * _e813)) - (_e458 + (_e42 * _e816))), ((_e456 + (_e47 * _e813)) - (_e459 + (_e47 * _e816))), ((_e457 + (_e52 * _e813)) - (_e460 + (_e52 * _e816))))) + 0f);
            let _e857 = dot(vec3<f32>(((_e386 * _e787) - (_e383 * _e789)), ((_e380 * _e789) - (_e386 * _e785)), ((_e383 * _e785) - (_e380 * _e787))), vec3<f32>(_e196, _e198, _e200));
            let _e860 = dot(vec3<f32>(((_e386 * _e791) - (_e383 * _e792)), ((_e380 * _e792) - (_e386 * _e790)), ((_e383 * _e790) - (_e380 * _e791))), vec3<f32>(_e346, _e348, _e350));
            let _e880 = (dot(vec3<f32>(_e380, _e383, _e386), vec3<f32>(((_e455 + (_e380 * _e857)) - (_e458 + (_e380 * _e860))), ((_e456 + (_e383 * _e857)) - (_e459 + (_e383 * _e860))), ((_e457 + (_e386 * _e857)) - (_e460 + (_e386 * _e860))))) + 0f);
            let _e882 = (_e525 + (_e540 * _e769));
            let _e886 = select(_e882, 0f, (_e882 > 0f));
            let _e888 = (_e530 + (_e545 * _e836));
            let _e890 = (_e535 + (_e550 * _e880));
            let _e892 = (_e57 * abs(_e886));
            let _e894 = (_e62 * abs(_e886));
            if ((_e892 <= 0f) | (_e894 <= 0f)) {
                if (_e892 > 0f) {
                    t1_u002e_sroa_u002e_0_u002e_0_3 = min(max(_e888, -(_e892)), _e892);
                } else {
                    t1_u002e_sroa_u002e_0_u002e_0_3 = 0f;
                }
                let _e909 = t1_u002e_sroa_u002e_0_u002e_0_3;
                if (_e894 > 0f) {
                    f_u002e_sroa_u002e_5_u002e_0_1 = _e909;
                    f_u002e_sroa_u002e_9_u002e_0_1 = min(max(_e890, -(_e894)), _e894);
                } else {
                    f_u002e_sroa_u002e_5_u002e_0_1 = _e909;
                    f_u002e_sroa_u002e_9_u002e_0_1 = 0f;
                }
            } else {
                let _e920 = (_e888 / _e892);
                let _e921 = (_e890 / _e894);
                let _e924 = ((_e920 * _e920) + (_e921 * _e921));
                if (_e924 > 1f) {
                    k_u002e_sroa_u002e_0_u002e_0_1 = (1f / sqrt(_e924));
                } else {
                    k_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                }
                let _e934 = k_u002e_sroa_u002e_0_u002e_0_1;
                f_u002e_sroa_u002e_5_u002e_0_1 = (_e888 * _e934);
                f_u002e_sroa_u002e_9_u002e_0_1 = (_e890 * _e934);
            }
            let _e940 = f_u002e_sroa_u002e_5_u002e_0_1;
            let _e942 = f_u002e_sroa_u002e_9_u002e_0_1;
            if !((sqrt(dot(vec2<f32>(_e888, _e890), vec2<f32>(_e888, _e890))) <= (max(_e57, _e62) * abs(_e886)))) {
                _37_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            } else {
                if (sqrt(dot(vec2<f32>(_e836, _e880), vec2<f32>(_e836, _e880))) < 0.00001f) {
                    _37_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                } else {
                    _37_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                }
            }
            let _e964 = _37_u002e_sroa_u002e_0_u002e_0_1;
            storage_0_7_[(_e492 + 12u)] = _e964;
            if _e463 {
                pen_u002e_sroa_u002e_0_u002e_0_3 = _e540;
                lam_u002e_sroa_u002e_0_u002e_0_3 = _e525;
            } else {
                if !((abs(_e769) >= 0.0000001f)) {
                    pen_u002e_sroa_u002e_0_u002e_0_3 = _e540;
                    lam_u002e_sroa_u002e_0_u002e_0_3 = _e525;
                } else {
                    if (_e886 < 0f) {
                        pen_u002e_sroa_u002e_0_u002e_0_3 = min((_e540 + (abs(_e769) * 10000f)), 10000000000f);
                        lam_u002e_sroa_u002e_0_u002e_0_3 = _e886;
                    } else {
                        pen_u002e_sroa_u002e_0_u002e_0_3 = _e540;
                        lam_u002e_sroa_u002e_0_u002e_0_3 = _e886;
                    }
                }
            }
            let _e990 = pen_u002e_sroa_u002e_0_u002e_0_3;
            let _e992 = lam_u002e_sroa_u002e_0_u002e_0_3;
            let _e994 = (_e57 * abs(_e886));
            let _e996 = (_e62 * abs(_e886));
            if ((_e994 > 0f) & (_e996 > 0f)) {
                let _e1002 = (_e888 / _e994);
                let _e1003 = (_e890 / _e996);
                if _e463 {
                    pen_u002e_sroa_u002e_8_u002e_0_1 = _e550;
                    pen_u002e_sroa_u002e_5_u002e_0_1 = _e545;
                    lam_u002e_sroa_u002e_9_u002e_0_1 = _e535;
                    lam_u002e_sroa_u002e_5_u002e_0_1 = _e530;
                } else {
                    if !((dot(vec2<f32>(_e1002, _e1003), vec2<f32>(_e1002, _e1003)) <= 1f)) {
                        pen_u002e_sroa_u002e_8_u002e_0_1 = _e550;
                        pen_u002e_sroa_u002e_5_u002e_0_1 = _e545;
                        lam_u002e_sroa_u002e_9_u002e_0_1 = _e942;
                        lam_u002e_sroa_u002e_5_u002e_0_1 = _e940;
                    } else {
                        if !((abs(_e836) >= 0.0000001f)) {
                            pen_u002e_sroa_u002e_5_u002e_1_1 = _e545;
                        } else {
                            pen_u002e_sroa_u002e_5_u002e_1_1 = min((_e545 + (abs(_e836) * 10000f)), 10000000000f);
                        }
                        let _e1031 = pen_u002e_sroa_u002e_5_u002e_1_1;
                        if !((abs(_e880) >= 0.0000001f)) {
                            pen_u002e_sroa_u002e_8_u002e_0_1 = _e550;
                            pen_u002e_sroa_u002e_5_u002e_0_1 = _e1031;
                            lam_u002e_sroa_u002e_9_u002e_0_1 = _e942;
                            lam_u002e_sroa_u002e_5_u002e_0_1 = _e940;
                        } else {
                            pen_u002e_sroa_u002e_8_u002e_0_1 = min((_e550 + (abs(_e880) * 10000f)), 10000000000f);
                            pen_u002e_sroa_u002e_5_u002e_0_1 = _e1031;
                            lam_u002e_sroa_u002e_9_u002e_0_1 = _e942;
                            lam_u002e_sroa_u002e_5_u002e_0_1 = _e940;
                        }
                    }
                }
            } else {
                if _e463 {
                    pen_u002e_sroa_u002e_8_u002e_0_1 = _e550;
                    pen_u002e_sroa_u002e_5_u002e_0_1 = _e545;
                    lam_u002e_sroa_u002e_9_u002e_0_1 = _e535;
                    lam_u002e_sroa_u002e_5_u002e_0_1 = _e530;
                } else {
                    pen_u002e_sroa_u002e_8_u002e_0_1 = _e550;
                    pen_u002e_sroa_u002e_5_u002e_0_1 = _e545;
                    lam_u002e_sroa_u002e_9_u002e_0_1 = _e942;
                    lam_u002e_sroa_u002e_5_u002e_0_1 = _e940;
                }
            }
            let _e1059 = pen_u002e_sroa_u002e_8_u002e_0_1;
            let _e1061 = pen_u002e_sroa_u002e_5_u002e_0_1;
            let _e1063 = lam_u002e_sroa_u002e_9_u002e_0_1;
            let _e1065 = lam_u002e_sroa_u002e_5_u002e_0_1;
            storage_0_7_[_e522] = _e992;
            storage_0_7_[_e537] = _e990;
            storage_0_7_[(_e492 + 7u)] = _e1065;
            storage_0_7_[(_e492 + 10u)] = _e1061;
            storage_0_7_[(_e492 + 8u)] = _e1063;
            storage_0_7_[(_e492 + 11u)] = _e1059;
            if (_e463 | (!((_e367 > 0f)) & !((_e372 > 0f)))) {
            } else {
                let _e1087 = (_e492 + 13u);
                let _e1090 = storage_0_7_[_e1087];
                let _e1095 = storage_0_7_[(_e492 + 14u)];
                let _e1100 = storage_0_7_[(_e492 + 15u)];
                let _e1101 = abs(_e992);
                if !((_e367 <= 0f)) {
                    let _e1105 = (_e367 * _e1101);
                    let _e1115 = (_e367 * _e1101);
                    roll_u002e_sroa_u002e_0_u002e_0_ = min(max((_e1090 + (dot(vec3<f32>(_e472, _e473, _e474), vec3<f32>(_e42, _e47, _e52)) * 100f)), -(_e1105)), _e1105);
                    _0_u002e_sroa_u002e_0_u002e_0_3 = min(max((_e1095 + (dot(vec3<f32>(_e472, _e473, _e474), vec3<f32>(_e380, _e383, _e386)) * 100f)), -(_e1115)), _e1115);
                } else {
                    roll_u002e_sroa_u002e_0_u002e_0_ = _e1090;
                    _0_u002e_sroa_u002e_0_u002e_0_3 = _e1095;
                }
                let _e1127 = roll_u002e_sroa_u002e_0_u002e_0_;
                let _e1129 = _0_u002e_sroa_u002e_0_u002e_0_3;
                if !((_e372 <= 0f)) {
                    let _e1133 = (_e372 * _e1101);
                    _0_u002e_sroa_u002e_0_u002e_0_5 = min(max((_e1100 + (dot(vec3<f32>(_e472, _e473, _e474), vec3<f32>(_e27, _e32, _e37)) * 100f)), -(_e1133)), _e1133);
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_5 = _e1100;
                }
                let _e1143 = _0_u002e_sroa_u002e_0_u002e_0_5;
                storage_0_7_[_e1087] = _e1127;
                u002e_sink6_ = 14u;
                _0_u002e_sroa_u002e_0_u002e_0_u002e_sink = _e1129;
                u002e_sink_1 = 15u;
                _0_u002e_sroa_u002e_0_u002e_0_u002e_sink_1 = _e1143;
                let _e1153 = u002e_sink6_;
                let _e1155 = _0_u002e_sroa_u002e_0_u002e_0_u002e_sink;
                let _e1157 = u002e_sink_1;
                let _e1159 = _0_u002e_sroa_u002e_0_u002e_0_u002e_sink_1;
                storage_0_7_[(_e492 + _e1153)] = _e1155;
                storage_0_7_[(_e492 + _e1157)] = _e1159;
            }
        } else {
            let _e1167 = (_e492 + 6u);
            let _e1170 = storage_0_7_[_e1167];
            let _e1175 = storage_0_7_[(_e492 + 7u)];
            let _e1180 = storage_0_7_[(_e492 + 8u)];
            let _e1182 = (_e492 + 9u);
            let _e1185 = storage_0_7_[_e1182];
            let _e1190 = storage_0_7_[(_e492 + 10u)];
            let _e1195 = storage_0_7_[(_e492 + 11u)];
            let _e1200 = storage_0_7_[(_e492 + 3u)];
            let _e1205 = storage_0_7_[(_e492 + 4u)];
            let _e1210 = storage_0_7_[(_e492 + 5u)];
            if (_e410 == 0u) {
                delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_2 = 0f;
            } else {
                delta_u002e_sroa_u002e_0_u002e_0_4 = 0f;
                entry_u002e_sroa_u002e_0_u002e_0_4 = 0u;
                loop {
                    let _e1218 = delta_u002e_sroa_u002e_0_u002e_0_4;
                    let _e1220 = entry_u002e_sroa_u002e_0_u002e_0_4;
                    let _e1224 = (((_e1220 + _e404) << 1u) + sides_off);
                    let _e1227 = storage_0_7_[_e1224];
                    let _e1228 = u32(_e1227);
                    let _e1233 = storage_0_7_[(_e1224 + 1u)];
                    let _e1235 = (_e1228 << 3u);
                    let _e1238 = storage_0_6_[_e1235];
                    let _e1243 = storage_0_6_[(_e1235 | 1u)];
                    let _e1248 = storage_0_6_[(_e1235 | 2u)];
                    let _e1250 = (_e1228 * 40u);
                    let _e1255 = storage_0_0_[(_e1250 + 24u)];
                    let _e1260 = storage_0_0_[(_e1250 + 25u)];
                    let _e1265 = storage_0_0_[(_e1250 + 26u)];
                    let _e1273 = (_e1218 + (_e1233 * dot(vec3<f32>(_e27, _e32, _e37), vec3<f32>((_e1238 - _e1255), (_e1243 - _e1260), (_e1248 - _e1265)))));
                    out_u002e_47_ = _e1273;
                    let _e1276 = (_e1220 + 1u);
                    if (_e1276 == _e410) {
                        delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_2 = _e1273;
                        break;
                    } else {
                        delta_u002e_sroa_u002e_0_u002e_0_4 = _e1273;
                        entry_u002e_sroa_u002e_0_u002e_0_4 = _e1276;
                        continue;
                    }
                }
            }
            let _e1284 = delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_2;
            if _e431 {
                let _e1287 = storage_0_6_[_e216];
                let _e1290 = storage_0_6_[_e221];
                let _e1293 = storage_0_6_[_e226];
                let _e1296 = storage_0_6_[_e246];
                let _e1299 = storage_0_6_[_e251];
                let _e1302 = storage_0_6_[_e256];
                let _e1305 = storage_0_6_[_e261];
                let _e1308 = storage_0_0_[_e231];
                let _e1311 = storage_0_0_[_e236];
                let _e1314 = storage_0_0_[_e241];
                let _e1317 = storage_0_0_[_e266];
                let _e1320 = storage_0_0_[_e271];
                let _e1323 = storage_0_0_[_e276];
                let _e1326 = storage_0_0_[_e281];
                let _e1331 = (((_e1210 * _e1299) - (_e1205 * _e1302)) + (_e1200 * _e1305));
                let _e1336 = (((_e1200 * _e1302) - (_e1210 * _e1296)) + (_e1205 * _e1305));
                let _e1341 = (((_e1205 * _e1296) - (_e1200 * _e1299)) + (_e1210 * _e1305));
                let _e1364 = (((_e1210 * _e1320) - (_e1205 * _e1323)) + (_e1200 * _e1326));
                let _e1369 = (((_e1200 * _e1323) - (_e1210 * _e1317)) + (_e1205 * _e1326));
                let _e1374 = (((_e1205 * _e1317) - (_e1200 * _e1320)) + (_e1210 * _e1326));
                _0_u002e_sroa_u002e_0_u002e_0_ = dot(vec3<f32>(_e27, _e32, _e37), vec3<f32>(((_e1287 + (_e1200 + (((_e1299 * _e1341) - (_e1302 * _e1336)) * 2f))) - (_e1308 + (_e1200 + (((_e1320 * _e1374) - (_e1323 * _e1369)) * 2f)))), ((_e1290 + (_e1205 + (((_e1302 * _e1331) - (_e1296 * _e1341)) * 2f))) - (_e1311 + (_e1205 + (((_e1323 * _e1364) - (_e1317 * _e1374)) * 2f)))), ((_e1293 + (_e1210 + (((_e1296 * _e1336) - (_e1299 * _e1331)) * 2f))) - (_e1314 + (_e1210 + (((_e1317 * _e1369) - (_e1320 * _e1364)) * 2f))))));
            } else {
                delta_u002e_sroa_u002e_0_u002e_0_5 = 0f;
                entry_u002e_sroa_u002e_0_u002e_0_5 = 0u;
                loop {
                    let _e1411 = delta_u002e_sroa_u002e_0_u002e_0_5;
                    let _e1413 = entry_u002e_sroa_u002e_0_u002e_0_5;
                    let _e1417 = (((_e1413 + _e416) << 1u) + sides_off);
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
                    let _e1466 = (_e1411 + (_e1426 * dot(vec3<f32>(_e27, _e32, _e37), vec3<f32>((_e1431 - _e1448), (_e1436 - _e1453), (_e1441 - _e1458)))));
                    out_u002e_49_ = _e1466;
                    let _e1469 = (_e1413 + 1u);
                    if (_e1469 == _e422) {
                        _0_u002e_sroa_u002e_0_u002e_0_ = _e1466;
                        break;
                    } else {
                        delta_u002e_sroa_u002e_0_u002e_0_5 = _e1466;
                        entry_u002e_sroa_u002e_0_u002e_0_5 = _e1469;
                        continue;
                    }
                }
            }
            let _e1479 = _0_u002e_sroa_u002e_0_u002e_0_;
            let _e1480 = (_e1284 - _e1479);
            let _e1482 = select(_e1480, ((_e377 * 0.00999999f) + _e1480), _e433);
            if (_e410 == 0u) {
                delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = 0f;
            } else {
                delta_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                entry_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                loop {
                    let _e1490 = delta_u002e_sroa_u002e_0_u002e_0_1;
                    let _e1492 = entry_u002e_sroa_u002e_0_u002e_0_1;
                    let _e1496 = (((_e1492 + _e404) << 1u) + sides_off);
                    let _e1499 = storage_0_7_[_e1496];
                    let _e1500 = u32(_e1499);
                    let _e1505 = storage_0_7_[(_e1496 + 1u)];
                    let _e1507 = (_e1500 << 3u);
                    let _e1510 = storage_0_6_[_e1507];
                    let _e1515 = storage_0_6_[(_e1507 | 1u)];
                    let _e1520 = storage_0_6_[(_e1507 | 2u)];
                    let _e1522 = (_e1500 * 40u);
                    let _e1527 = storage_0_0_[(_e1522 + 24u)];
                    let _e1532 = storage_0_0_[(_e1522 + 25u)];
                    let _e1537 = storage_0_0_[(_e1522 + 26u)];
                    let _e1545 = (_e1490 + (_e1505 * dot(vec3<f32>(_e42, _e47, _e52), vec3<f32>((_e1510 - _e1527), (_e1515 - _e1532), (_e1520 - _e1537)))));
                    out_u002e_52_ = _e1545;
                    let _e1548 = (_e1492 + 1u);
                    if (_e1548 == _e410) {
                        delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e1545;
                        break;
                    } else {
                        delta_u002e_sroa_u002e_0_u002e_0_1 = _e1545;
                        entry_u002e_sroa_u002e_0_u002e_0_1 = _e1548;
                        continue;
                    }
                }
            }
            let _e1560 = delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1;
            if _e431 {
                let _e1563 = storage_0_6_[_e216];
                let _e1566 = storage_0_6_[_e221];
                let _e1569 = storage_0_6_[_e226];
                let _e1572 = storage_0_6_[_e246];
                let _e1575 = storage_0_6_[_e251];
                let _e1578 = storage_0_6_[_e256];
                let _e1581 = storage_0_6_[_e261];
                let _e1584 = storage_0_0_[_e231];
                let _e1587 = storage_0_0_[_e236];
                let _e1590 = storage_0_0_[_e241];
                let _e1593 = storage_0_0_[_e266];
                let _e1596 = storage_0_0_[_e271];
                let _e1599 = storage_0_0_[_e276];
                let _e1602 = storage_0_0_[_e281];
                let _e1607 = (((_e1210 * _e1575) - (_e1205 * _e1578)) + (_e1200 * _e1581));
                let _e1612 = (((_e1200 * _e1578) - (_e1210 * _e1572)) + (_e1205 * _e1581));
                let _e1617 = (((_e1205 * _e1572) - (_e1200 * _e1575)) + (_e1210 * _e1581));
                let _e1640 = (((_e1210 * _e1596) - (_e1205 * _e1599)) + (_e1200 * _e1602));
                let _e1645 = (((_e1200 * _e1599) - (_e1210 * _e1593)) + (_e1205 * _e1602));
                let _e1650 = (((_e1205 * _e1593) - (_e1200 * _e1596)) + (_e1210 * _e1602));
                _0_u002e_sroa_u002e_0_u002e_0_1 = dot(vec3<f32>(_e42, _e47, _e52), vec3<f32>(((_e1563 + (_e1200 + (((_e1575 * _e1617) - (_e1578 * _e1612)) * 2f))) - (_e1584 + (_e1200 + (((_e1596 * _e1650) - (_e1599 * _e1645)) * 2f)))), ((_e1566 + (_e1205 + (((_e1578 * _e1607) - (_e1572 * _e1617)) * 2f))) - (_e1587 + (_e1205 + (((_e1599 * _e1640) - (_e1593 * _e1650)) * 2f)))), ((_e1569 + (_e1210 + (((_e1572 * _e1612) - (_e1575 * _e1607)) * 2f))) - (_e1590 + (_e1210 + (((_e1593 * _e1645) - (_e1596 * _e1640)) * 2f))))));
            } else {
                delta_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                entry_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                loop {
                    let _e1687 = delta_u002e_sroa_u002e_0_u002e_0_2;
                    let _e1689 = entry_u002e_sroa_u002e_0_u002e_0_2;
                    let _e1693 = (((_e1689 + _e416) << 1u) + sides_off);
                    let _e1696 = storage_0_7_[_e1693];
                    let _e1697 = u32(_e1696);
                    let _e1702 = storage_0_7_[(_e1693 + 1u)];
                    let _e1704 = (_e1697 << 3u);
                    let _e1707 = storage_0_6_[_e1704];
                    let _e1712 = storage_0_6_[(_e1704 | 1u)];
                    let _e1717 = storage_0_6_[(_e1704 | 2u)];
                    let _e1719 = (_e1697 * 40u);
                    let _e1724 = storage_0_0_[(_e1719 + 24u)];
                    let _e1729 = storage_0_0_[(_e1719 + 25u)];
                    let _e1734 = storage_0_0_[(_e1719 + 26u)];
                    let _e1742 = (_e1687 + (_e1702 * dot(vec3<f32>(_e42, _e47, _e52), vec3<f32>((_e1707 - _e1724), (_e1712 - _e1729), (_e1717 - _e1734)))));
                    out_u002e_54_ = _e1742;
                    let _e1745 = (_e1689 + 1u);
                    if (_e1745 == _e422) {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = _e1742;
                        break;
                    } else {
                        delta_u002e_sroa_u002e_0_u002e_0_2 = _e1742;
                        entry_u002e_sroa_u002e_0_u002e_0_2 = _e1745;
                        continue;
                    }
                }
            }
            let _e1759 = _0_u002e_sroa_u002e_0_u002e_0_1;
            let _e1760 = (_e1560 - _e1759);
            if (_e410 == 0u) {
                delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
            } else {
                delta_u002e_sroa_u002e_0_u002e_0_ = 0f;
                entry_u002e_sroa_u002e_0_u002e_0_ = 0u;
                loop {
                    let _e1768 = delta_u002e_sroa_u002e_0_u002e_0_;
                    let _e1770 = entry_u002e_sroa_u002e_0_u002e_0_;
                    let _e1774 = (((_e1770 + _e404) << 1u) + sides_off);
                    let _e1777 = storage_0_7_[_e1774];
                    let _e1778 = u32(_e1777);
                    let _e1783 = storage_0_7_[(_e1774 + 1u)];
                    let _e1785 = (_e1778 << 3u);
                    let _e1788 = storage_0_6_[_e1785];
                    let _e1793 = storage_0_6_[(_e1785 | 1u)];
                    let _e1798 = storage_0_6_[(_e1785 | 2u)];
                    let _e1800 = (_e1778 * 40u);
                    let _e1805 = storage_0_0_[(_e1800 + 24u)];
                    let _e1810 = storage_0_0_[(_e1800 + 25u)];
                    let _e1815 = storage_0_0_[(_e1800 + 26u)];
                    let _e1823 = (_e1768 + (_e1783 * dot(vec3<f32>(_e380, _e383, _e386), vec3<f32>((_e1788 - _e1805), (_e1793 - _e1810), (_e1798 - _e1815)))));
                    out_u002e_56_ = _e1823;
                    let _e1826 = (_e1770 + 1u);
                    if (_e1826 == _e410) {
                        delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1823;
                        break;
                    } else {
                        delta_u002e_sroa_u002e_0_u002e_0_ = _e1823;
                        entry_u002e_sroa_u002e_0_u002e_0_ = _e1826;
                        continue;
                    }
                }
            }
            let _e1842 = delta_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            if _e431 {
                let _e1845 = storage_0_6_[_e216];
                let _e1848 = storage_0_6_[_e221];
                let _e1851 = storage_0_6_[_e226];
                let _e1854 = storage_0_6_[_e246];
                let _e1857 = storage_0_6_[_e251];
                let _e1860 = storage_0_6_[_e256];
                let _e1863 = storage_0_6_[_e261];
                let _e1866 = storage_0_0_[_e231];
                let _e1869 = storage_0_0_[_e236];
                let _e1872 = storage_0_0_[_e241];
                let _e1875 = storage_0_0_[_e266];
                let _e1878 = storage_0_0_[_e271];
                let _e1881 = storage_0_0_[_e276];
                let _e1884 = storage_0_0_[_e281];
                let _e1889 = (((_e1210 * _e1857) - (_e1205 * _e1860)) + (_e1200 * _e1863));
                let _e1894 = (((_e1200 * _e1860) - (_e1210 * _e1854)) + (_e1205 * _e1863));
                let _e1899 = (((_e1205 * _e1854) - (_e1200 * _e1857)) + (_e1210 * _e1863));
                let _e1922 = (((_e1210 * _e1878) - (_e1205 * _e1881)) + (_e1200 * _e1884));
                let _e1927 = (((_e1200 * _e1881) - (_e1210 * _e1875)) + (_e1205 * _e1884));
                let _e1932 = (((_e1205 * _e1875) - (_e1200 * _e1878)) + (_e1210 * _e1884));
                _0_u002e_sroa_u002e_0_u002e_0_2 = dot(vec3<f32>(_e380, _e383, _e386), vec3<f32>(((_e1845 + (_e1200 + (((_e1857 * _e1899) - (_e1860 * _e1894)) * 2f))) - (_e1866 + (_e1200 + (((_e1878 * _e1932) - (_e1881 * _e1927)) * 2f)))), ((_e1848 + (_e1205 + (((_e1860 * _e1889) - (_e1854 * _e1899)) * 2f))) - (_e1869 + (_e1205 + (((_e1881 * _e1922) - (_e1875 * _e1932)) * 2f)))), ((_e1851 + (_e1210 + (((_e1854 * _e1894) - (_e1857 * _e1889)) * 2f))) - (_e1872 + (_e1210 + (((_e1875 * _e1927) - (_e1878 * _e1922)) * 2f))))));
            } else {
                delta_u002e_sroa_u002e_0_u002e_0_3 = 0f;
                entry_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                loop {
                    let _e1969 = delta_u002e_sroa_u002e_0_u002e_0_3;
                    let _e1971 = entry_u002e_sroa_u002e_0_u002e_0_3;
                    let _e1975 = (((_e1971 + _e416) << 1u) + sides_off);
                    let _e1978 = storage_0_7_[_e1975];
                    let _e1979 = u32(_e1978);
                    let _e1984 = storage_0_7_[(_e1975 + 1u)];
                    let _e1986 = (_e1979 << 3u);
                    let _e1989 = storage_0_6_[_e1986];
                    let _e1994 = storage_0_6_[(_e1986 | 1u)];
                    let _e1999 = storage_0_6_[(_e1986 | 2u)];
                    let _e2001 = (_e1979 * 40u);
                    let _e2006 = storage_0_0_[(_e2001 + 24u)];
                    let _e2011 = storage_0_0_[(_e2001 + 25u)];
                    let _e2016 = storage_0_0_[(_e2001 + 26u)];
                    let _e2024 = (_e1969 + (_e1984 * dot(vec3<f32>(_e380, _e383, _e386), vec3<f32>((_e1989 - _e2006), (_e1994 - _e2011), (_e1999 - _e2016)))));
                    out_u002e_58_ = _e2024;
                    let _e2027 = (_e1971 + 1u);
                    if (_e2027 == _e422) {
                        _0_u002e_sroa_u002e_0_u002e_0_2 = _e2024;
                        break;
                    } else {
                        delta_u002e_sroa_u002e_0_u002e_0_3 = _e2024;
                        entry_u002e_sroa_u002e_0_u002e_0_3 = _e2027;
                        continue;
                    }
                }
            }
            let _e2045 = _0_u002e_sroa_u002e_0_u002e_0_2;
            let _e2046 = (_e1842 - _e2045);
            let _e2048 = (_e1170 + (_e1185 * _e1482));
            let _e2052 = select(_e2048, 0f, (_e2048 > 0f));
            let _e2054 = (_e1175 + (_e1190 * _e1760));
            let _e2056 = (_e1180 + (_e1195 * _e2046));
            let _e2058 = (_e57 * abs(_e2052));
            let _e2060 = (_e62 * abs(_e2052));
            if ((_e2058 <= 0f) | (_e2060 <= 0f)) {
                if (_e2058 > 0f) {
                    t1_u002e_sroa_u002e_0_u002e_0_2 = min(max(_e2054, -(_e2058)), _e2058);
                } else {
                    t1_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                }
                let _e2075 = t1_u002e_sroa_u002e_0_u002e_0_2;
                if (_e2060 > 0f) {
                    f_u002e_sroa_u002e_5_u002e_0_ = _e2075;
                    f_u002e_sroa_u002e_9_u002e_0_ = min(max(_e2056, -(_e2060)), _e2060);
                } else {
                    f_u002e_sroa_u002e_5_u002e_0_ = _e2075;
                    f_u002e_sroa_u002e_9_u002e_0_ = 0f;
                }
            } else {
                let _e2086 = (_e2054 / _e2058);
                let _e2087 = (_e2056 / _e2060);
                let _e2090 = ((_e2086 * _e2086) + (_e2087 * _e2087));
                if (_e2090 > 1f) {
                    k_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e2090));
                } else {
                    k_u002e_sroa_u002e_0_u002e_0_ = 1f;
                }
                let _e2100 = k_u002e_sroa_u002e_0_u002e_0_;
                f_u002e_sroa_u002e_5_u002e_0_ = (_e2054 * _e2100);
                f_u002e_sroa_u002e_9_u002e_0_ = (_e2056 * _e2100);
            }
            let _e2106 = f_u002e_sroa_u002e_5_u002e_0_;
            let _e2108 = f_u002e_sroa_u002e_9_u002e_0_;
            if !((sqrt(dot(vec2<f32>(_e2054, _e2056), vec2<f32>(_e2054, _e2056))) <= (max(_e57, _e62) * abs(_e2052)))) {
                _37_u002e_sroa_u002e_0_u002e_0_ = 0f;
            } else {
                if (sqrt(dot(vec2<f32>(_e1760, _e2046), vec2<f32>(_e1760, _e2046))) < 0.00001f) {
                    _37_u002e_sroa_u002e_0_u002e_0_ = 1f;
                } else {
                    _37_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
            }
            let _e2130 = _37_u002e_sroa_u002e_0_u002e_0_;
            storage_0_7_[(_e492 + 12u)] = _e2130;
            if _e433 {
                if !((abs(_e1482) >= 0.0000001f)) {
                    pen_u002e_sroa_u002e_0_u002e_0_2 = _e1185;
                    lam_u002e_sroa_u002e_0_u002e_0_2 = _e1170;
                } else {
                    if (_e2052 < 0f) {
                        pen_u002e_sroa_u002e_0_u002e_0_2 = min((_e1185 + (abs(_e1482) * 10000f)), 10000000000f);
                        lam_u002e_sroa_u002e_0_u002e_0_2 = _e2052;
                    } else {
                        pen_u002e_sroa_u002e_0_u002e_0_2 = _e1185;
                        lam_u002e_sroa_u002e_0_u002e_0_2 = _e2052;
                    }
                }
            } else {
                pen_u002e_sroa_u002e_0_u002e_0_2 = _e1185;
                lam_u002e_sroa_u002e_0_u002e_0_2 = _e1170;
            }
            let _e2156 = pen_u002e_sroa_u002e_0_u002e_0_2;
            let _e2158 = lam_u002e_sroa_u002e_0_u002e_0_2;
            let _e2160 = (_e57 * abs(_e2052));
            let _e2162 = (_e62 * abs(_e2052));
            if ((_e2160 > 0f) & (_e2162 > 0f)) {
                let _e2168 = (_e2054 / _e2160);
                let _e2169 = (_e2056 / _e2162);
                if _e433 {
                    if !((dot(vec2<f32>(_e2168, _e2169), vec2<f32>(_e2168, _e2169)) <= 1f)) {
                        pen_u002e_sroa_u002e_8_u002e_0_ = _e1195;
                        pen_u002e_sroa_u002e_5_u002e_0_ = _e1190;
                        lam_u002e_sroa_u002e_9_u002e_0_ = _e2108;
                        lam_u002e_sroa_u002e_5_u002e_0_ = _e2106;
                    } else {
                        if !((abs(_e1760) >= 0.0000001f)) {
                            pen_u002e_sroa_u002e_5_u002e_1_ = _e1190;
                        } else {
                            pen_u002e_sroa_u002e_5_u002e_1_ = min((_e1190 + (abs(_e1760) * 10000f)), 10000000000f);
                        }
                        let _e2193 = pen_u002e_sroa_u002e_5_u002e_1_;
                        if !((abs(_e2046) >= 0.0000001f)) {
                            pen_u002e_sroa_u002e_8_u002e_0_ = _e1195;
                            pen_u002e_sroa_u002e_5_u002e_0_ = _e2193;
                            lam_u002e_sroa_u002e_9_u002e_0_ = _e2108;
                            lam_u002e_sroa_u002e_5_u002e_0_ = _e2106;
                        } else {
                            pen_u002e_sroa_u002e_8_u002e_0_ = min((_e1195 + (abs(_e2046) * 10000f)), 10000000000f);
                            pen_u002e_sroa_u002e_5_u002e_0_ = _e2193;
                            lam_u002e_sroa_u002e_9_u002e_0_ = _e2108;
                            lam_u002e_sroa_u002e_5_u002e_0_ = _e2106;
                        }
                    }
                } else {
                    pen_u002e_sroa_u002e_8_u002e_0_ = _e1195;
                    pen_u002e_sroa_u002e_5_u002e_0_ = _e1190;
                    lam_u002e_sroa_u002e_9_u002e_0_ = _e1180;
                    lam_u002e_sroa_u002e_5_u002e_0_ = _e1175;
                }
            } else {
                if _e433 {
                    pen_u002e_sroa_u002e_8_u002e_0_ = _e1195;
                    pen_u002e_sroa_u002e_5_u002e_0_ = _e1190;
                    lam_u002e_sroa_u002e_9_u002e_0_ = _e2108;
                    lam_u002e_sroa_u002e_5_u002e_0_ = _e2106;
                } else {
                    pen_u002e_sroa_u002e_8_u002e_0_ = _e1195;
                    pen_u002e_sroa_u002e_5_u002e_0_ = _e1190;
                    lam_u002e_sroa_u002e_9_u002e_0_ = _e1180;
                    lam_u002e_sroa_u002e_5_u002e_0_ = _e1175;
                }
            }
            let _e2225 = pen_u002e_sroa_u002e_8_u002e_0_;
            let _e2227 = pen_u002e_sroa_u002e_5_u002e_0_;
            let _e2229 = lam_u002e_sroa_u002e_9_u002e_0_;
            let _e2231 = lam_u002e_sroa_u002e_5_u002e_0_;
            storage_0_7_[_e1167] = _e2158;
            storage_0_7_[_e1182] = _e2156;
            storage_0_7_[(_e492 + 7u)] = _e2231;
            storage_0_7_[(_e492 + 10u)] = _e2227;
            u002e_sink6_ = 8u;
            _0_u002e_sroa_u002e_0_u002e_0_u002e_sink = _e2229;
            u002e_sink_1 = 11u;
            _0_u002e_sroa_u002e_0_u002e_0_u002e_sink_1 = _e2225;
            let _e2251 = u002e_sink6_;
            let _e2253 = _0_u002e_sroa_u002e_0_u002e_0_u002e_sink;
            let _e2255 = u002e_sink_1;
            let _e2257 = _0_u002e_sroa_u002e_0_u002e_0_u002e_sink_1;
            storage_0_7_[(_e492 + _e2251)] = _e2253;
            storage_0_7_[(_e492 + _e2255)] = _e2257;
        }
        let _e2265 = (_e488 + 1u);
        if (_e2265 == _e398) {
            break;
        } else {
            point_index_u002e_sroa_u002e_0_ = _e2265;
            continue;
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_scene_dual(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    let _e5 = uniform_struct_0_4_.f0_;
    if (global_invocation_id.x < _e5) {
        let _e9 = uniform_struct_0_4_.f2_;
        let _e12 = uniform_struct_0_4_.f6_;
        _RINvCs_14ornis_gpu_avbd17contact_dual_laneNtNtCs_16ornis_gpu_shader6access9ReadWriteEB2_(global_invocation_id.x, _e9, _e12);
    }
    let _e15 = uniform_struct_0_4_.f1_;
    if (global_invocation_id.x < _e15) {
    } else {
        return;
    }
    let _e19 = uniform_struct_0_4_.f3_;
    _RINvCs_14ornis_gpu_avbd15joint_dual_laneNtNtCs_16ornis_gpu_shader6access9ReadWriteEB2_(global_invocation_id.x, _e19);
    return;
}
