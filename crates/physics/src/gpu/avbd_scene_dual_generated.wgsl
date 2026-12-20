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
    var dual: array<u32, 97>;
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

    let _e14 = (joints_off + (index * 80u));
    let _e17 = storage_0_7_[_e14];
    let _e18 = u32(_e17);
    let _e23 = storage_0_7_[(_e14 + 1u)];
    let _e24 = u32(_e23);
    let _e26 = (_e18 * 40u);
    let _e28 = (_e18 << 3u);
    let _e31 = storage_0_6_[_e28];
    let _e36 = storage_0_6_[(_e28 | 1u)];
    let _e41 = storage_0_6_[(_e28 | 2u)];
    let _e46 = storage_0_0_[(_e26 + 24u)];
    let _e51 = storage_0_0_[(_e26 + 25u)];
    let _e56 = storage_0_0_[(_e26 + 26u)];
    let _e61 = storage_0_6_[(_e28 | 4u)];
    let _e66 = storage_0_6_[(_e28 | 5u)];
    let _e71 = storage_0_6_[(_e28 | 6u)];
    let _e76 = storage_0_6_[(_e28 | 7u)];
    let _e81 = storage_0_0_[(_e26 + 28u)];
    let _e86 = storage_0_0_[(_e26 + 29u)];
    let _e91 = storage_0_0_[(_e26 + 30u)];
    let _e96 = storage_0_0_[(_e26 + 31u)];
    let _e104 = ((_e71 * _e86) + (((_e61 * _e96) - (_e76 * _e81)) - (_e66 * _e91)));
    let _e111 = ((((_e61 * _e91) - (_e76 * _e86)) + (_e66 * _e96)) - (_e71 * _e81));
    let _e118 = ((_e71 * _e96) + ((_e66 * _e81) + ((_e61 * -(_e86)) - (_e76 * _e91))));
    let _e125 = ((_e71 * _e91) + ((_e66 * _e86) + ((_e61 * _e81) + (_e76 * _e96))));
    let _e127 = (_e125 < 0f);
    let _e131 = select(_e118, -(_e118), _e127);
    let _e132 = select(_e111, -(_e111), _e127);
    let _e133 = select(_e104, -(_e104), _e127);
    let _e135 = length(vec3<f32>(_e133, _e132, _e131));
    if (_e135 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_3 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_3 = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_1 = 0f;
    } else {
        let _e147 = (atan2(_e135, abs(_e125)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_3 = ((_e133 * _e147) / _e135);
        spin_u002e_sroa_u002e_5_u002e_0_3 = ((_e132 * _e147) / _e135);
        spin_u002e_sroa_u002e_6_u002e_0_1 = ((_e131 * _e147) / _e135);
    }
    let _e158 = spin_u002e_sroa_u002e_0_u002e_0_3;
    let _e160 = spin_u002e_sroa_u002e_5_u002e_0_3;
    let _e162 = spin_u002e_sroa_u002e_6_u002e_0_1;
    let _e164 = (_e24 * 40u);
    let _e166 = (_e24 << 3u);
    let _e169 = storage_0_6_[_e166];
    let _e174 = storage_0_6_[(_e166 | 1u)];
    let _e179 = storage_0_6_[(_e166 | 2u)];
    let _e184 = storage_0_0_[(_e164 + 24u)];
    let _e189 = storage_0_0_[(_e164 + 25u)];
    let _e194 = storage_0_0_[(_e164 + 26u)];
    let _e199 = storage_0_6_[(_e166 | 4u)];
    let _e204 = storage_0_6_[(_e166 | 5u)];
    let _e209 = storage_0_6_[(_e166 | 6u)];
    let _e214 = storage_0_6_[(_e166 | 7u)];
    let _e219 = storage_0_0_[(_e164 + 28u)];
    let _e224 = storage_0_0_[(_e164 + 29u)];
    let _e229 = storage_0_0_[(_e164 + 30u)];
    let _e234 = storage_0_0_[(_e164 + 31u)];
    let _e242 = ((_e209 * _e224) + (((_e199 * _e234) - (_e214 * _e219)) - (_e204 * _e229)));
    let _e249 = ((((_e199 * _e229) - (_e214 * _e224)) + (_e204 * _e234)) - (_e209 * _e219));
    let _e256 = ((_e209 * _e234) + ((_e204 * _e219) + ((_e199 * -(_e224)) - (_e214 * _e229))));
    let _e263 = ((_e209 * _e229) + ((_e204 * _e224) + ((_e199 * _e219) + (_e214 * _e234))));
    let _e265 = (_e263 < 0f);
    let _e269 = select(_e256, -(_e256), _e265);
    let _e270 = select(_e249, -(_e249), _e265);
    let _e271 = select(_e242, -(_e242), _e265);
    let _e273 = length(vec3<f32>(_e271, _e270, _e269));
    if (_e273 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_2 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_2 = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_ = 0f;
    } else {
        let _e285 = (atan2(_e273, abs(_e263)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_2 = ((_e271 * _e285) / _e273);
        spin_u002e_sroa_u002e_5_u002e_0_2 = ((_e270 * _e285) / _e273);
        spin_u002e_sroa_u002e_6_u002e_0_ = ((_e269 * _e285) / _e273);
    }
    let _e296 = spin_u002e_sroa_u002e_0_u002e_0_2;
    let _e298 = spin_u002e_sroa_u002e_5_u002e_0_2;
    let _e300 = spin_u002e_sroa_u002e_6_u002e_0_;
    let _e305 = storage_0_7_[(_e14 + 4u)];
    let _e310 = storage_0_7_[(_e14 + 5u)];
    let _e315 = storage_0_7_[(_e14 + 6u)];
    let _e320 = storage_0_7_[(_e14 + 7u)];
    let _e325 = storage_0_7_[(_e14 + 8u)];
    let _e330 = storage_0_7_[(_e14 + 9u)];
    let _e335 = storage_0_7_[(_e14 + 10u)];
    let _e340 = storage_0_7_[(_e14 + 11u)];
    let _e345 = storage_0_7_[(_e14 + 12u)];
    let _e350 = storage_0_7_[(_e14 + 13u)];
    let _e355 = storage_0_7_[(_e14 + 14u)];
    let _e360 = storage_0_7_[(_e14 + 15u)];
    let _e365 = storage_0_7_[(_e14 + 16u)];
    let _e370 = storage_0_7_[(_e14 + 2u)];
    let _e371 = u32(_e370);
    let _e376 = storage_0_7_[(_e14 + 32u)];
    let _e381 = storage_0_7_[(_e14 + 33u)];
    let _e386 = storage_0_7_[(_e14 + 34u)];
    let _e391 = storage_0_7_[(_e14 + 35u)];
    let _e396 = storage_0_7_[(_e14 + 36u)];
    let _e401 = storage_0_7_[(_e14 + 37u)];
    let _e406 = storage_0_7_[(_e14 + 29u)];
    let _e411 = storage_0_7_[(_e14 + 30u)];
    let _e416 = storage_0_7_[(_e14 + 31u)];
    let _e418 = (_e14 + 42u);
    let _e421 = storage_0_7_[_e418];
    let _e426 = storage_0_7_[(_e14 + 44u)];
    let _e431 = storage_0_7_[(_e14 + 45u)];
    let _e436 = storage_0_7_[(_e14 + 46u)];
    let _e442 = storage_0_0_[(_e26 | 3u)];
    let _e447 = storage_0_0_[(_e164 | 3u)];
    let _e452 = storage_0_7_[(_e14 + 47u)];
    let _e457 = storage_0_7_[(_e14 + 48u)];
    let _e462 = storage_0_7_[(_e14 + 49u)];
    let _e467 = storage_0_7_[(_e14 + 50u)];
    let _e472 = storage_0_7_[(_e14 + 51u)];
    let _e477 = storage_0_7_[(_e14 + 52u)];
    let _e482 = storage_0_7_[(_e14 + 53u)];
    let _e487 = storage_0_7_[(_e14 + 54u)];
    let _e492 = storage_0_7_[(_e14 + 55u)];
    let _e498 = storage_0_7_[(_e14 + 56u)];
    let _e504 = storage_0_7_[(_e14 + 57u)];
    let _e510 = storage_0_7_[(_e14 + 58u)];
    let _e515 = storage_0_7_[(_e14 + 59u)];
    let _e520 = storage_0_7_[(_e14 + 60u)];
    let _e525 = storage_0_7_[(_e14 + 61u)];
    let _e530 = storage_0_7_[(_e14 + 62u)];
    let _e535 = storage_0_7_[(_e14 + 63u)];
    let _e540 = storage_0_7_[(_e14 + 64u)];
    let _e546 = storage_0_7_[(_e14 + 65u)];
    let _e552 = storage_0_7_[(_e14 + 66u)];
    let _e558 = storage_0_7_[(_e14 + 67u)];
    let _e563 = storage_0_7_[(_e14 + 68u)];
    let _e568 = storage_0_7_[(_e14 + 69u)];
    let _e573 = storage_0_7_[(_e14 + 70u)];
    let _e578 = storage_0_7_[(_e14 + 71u)];
    let _e583 = storage_0_7_[(_e14 + 72u)];
    let _e585 = (_e14 + 73u);
    let _e588 = storage_0_7_[_e585];
    let _e593 = storage_0_7_[(_e14 + 74u)];
    let _e598 = storage_0_7_[(_e14 + 75u)];
    let _e600 = (_e14 + 76u);
    let _e603 = storage_0_7_[_e600];
    let _e608 = storage_0_7_[(_e14 + 77u)];
    let _e613 = storage_0_7_[(_e14 + 78u)];
    let _e615 = (0u + 10u);
    dual[_e615] = bitcast<u32>(_e61);
    let _e620 = (0u + 11u);
    dual[_e620] = bitcast<u32>(_e66);
    let _e625 = (0u + 12u);
    dual[_e625] = bitcast<u32>(_e71);
    let _e630 = (0u + 13u);
    dual[_e630] = bitcast<u32>(_e76);
    dual[(0u + 14u)] = bitcast<u32>(_e81);
    dual[(0u + 15u)] = bitcast<u32>(_e86);
    dual[(0u + 16u)] = bitcast<u32>(_e91);
    dual[(0u + 17u)] = bitcast<u32>(_e96);
    dual[(0u + 18u)] = bitcast<u32>(_e31);
    dual[(0u + 19u)] = bitcast<u32>(_e36);
    dual[(0u + 20u)] = bitcast<u32>(_e41);
    dual[(0u + 21u)] = bitcast<u32>(_e46);
    dual[(0u + 22u)] = bitcast<u32>(_e51);
    dual[(0u + 23u)] = bitcast<u32>(_e56);
    dual[(0u + 24u)] = bitcast<u32>(_e158);
    dual[(0u + 25u)] = bitcast<u32>(_e160);
    dual[(0u + 26u)] = bitcast<u32>(_e162);
    let _e700 = (0u + 27u);
    dual[_e700] = bitcast<u32>(_e199);
    let _e705 = (0u + 28u);
    dual[_e705] = bitcast<u32>(_e204);
    let _e710 = (0u + 29u);
    dual[_e710] = bitcast<u32>(_e209);
    let _e715 = (0u + 30u);
    dual[_e715] = bitcast<u32>(_e214);
    dual[(0u + 31u)] = bitcast<u32>(_e219);
    dual[(0u + 32u)] = bitcast<u32>(_e224);
    dual[(0u + 33u)] = bitcast<u32>(_e229);
    dual[(0u + 34u)] = bitcast<u32>(_e234);
    dual[(0u + 35u)] = bitcast<u32>(_e169);
    dual[(0u + 36u)] = bitcast<u32>(_e174);
    dual[(0u + 37u)] = bitcast<u32>(_e179);
    dual[(0u + 38u)] = bitcast<u32>(_e184);
    dual[(0u + 39u)] = bitcast<u32>(_e189);
    dual[(0u + 40u)] = bitcast<u32>(_e194);
    dual[(0u + 41u)] = bitcast<u32>(_e296);
    dual[(0u + 42u)] = bitcast<u32>(_e298);
    dual[(0u + 43u)] = bitcast<u32>(_e300);
    dual[(0u + 44u)] = _e18;
    dual[(0u + 45u)] = _e24;
    let _e793 = (0u + 46u);
    dual[_e793] = bitcast<u32>(_e305);
    let _e798 = (0u + 47u);
    dual[_e798] = bitcast<u32>(_e310);
    let _e803 = (0u + 48u);
    dual[_e803] = bitcast<u32>(_e315);
    let _e808 = (0u + 49u);
    dual[_e808] = bitcast<u32>(_e320);
    let _e813 = (0u + 50u);
    dual[_e813] = bitcast<u32>(_e325);
    let _e818 = (0u + 51u);
    dual[_e818] = bitcast<u32>(_e330);
    let _e823 = (0u + 52u);
    dual[_e823] = bitcast<u32>(_e335);
    let _e828 = (0u + 53u);
    dual[_e828] = bitcast<u32>(_e340);
    let _e833 = (0u + 54u);
    dual[_e833] = bitcast<u32>(_e345);
    dual[0u] = bitcast<u32>(_e350);
    let _e841 = (0u + 1u);
    dual[_e841] = bitcast<u32>(_e355);
    let _e846 = (0u + 2u);
    dual[_e846] = bitcast<u32>(_e360);
    let _e851 = (0u + 3u);
    dual[_e851] = bitcast<u32>(_e365);
    let _e856 = (0u + 55u);
    dual[_e856] = _e371;
    let _e860 = (0u + 56u);
    dual[_e860] = bitcast<u32>(_e376);
    let _e865 = (0u + 57u);
    dual[_e865] = bitcast<u32>(_e381);
    let _e870 = (0u + 58u);
    dual[_e870] = bitcast<u32>(_e386);
    let _e875 = (0u + 59u);
    dual[_e875] = bitcast<u32>(_e391);
    let _e880 = (0u + 60u);
    dual[_e880] = bitcast<u32>(_e396);
    let _e885 = (0u + 61u);
    dual[_e885] = bitcast<u32>(_e401);
    let _e890 = (0u + 62u);
    dual[_e890] = bitcast<u32>(_e406);
    let _e895 = (0u + 63u);
    dual[_e895] = bitcast<u32>(_e411);
    let _e900 = (0u + 64u);
    dual[_e900] = bitcast<u32>(_e416);
    let _e905 = (0u + 65u);
    dual[_e905] = bitcast<u32>(_e421);
    dual[(0u + 66u)] = bitcast<u32>(_e426);
    dual[(0u + 67u)] = bitcast<u32>(_e431);
    dual[(0u + 68u)] = u32(_e436);
    dual[(0u + 69u)] = bitcast<u32>(_e442);
    dual[(0u + 70u)] = bitcast<u32>(_e447);
    let _e934 = (0u + 71u);
    dual[_e934] = bitcast<u32>(_e452);
    let _e939 = (0u + 72u);
    dual[_e939] = bitcast<u32>(_e457);
    let _e944 = (0u + 73u);
    dual[_e944] = bitcast<u32>(_e462);
    let _e949 = (0u + 74u);
    dual[_e949] = bitcast<u32>(_e467);
    let _e954 = (0u + 75u);
    dual[_e954] = bitcast<u32>(_e472);
    let _e959 = (0u + 76u);
    dual[_e959] = bitcast<u32>(_e477);
    let _e964 = (0u + 77u);
    dual[_e964] = bitcast<u32>(_e482);
    dual[(0u + 78u)] = bitcast<u32>(_e487);
    let _e974 = (0u + 79u);
    dual[_e974] = u32(_e492);
    dual[(0u + 80u)] = u32(_e498);
    dual[(0u + 81u)] = u32(_e504);
    let _e986 = (0u + 82u);
    dual[_e986] = bitcast<u32>(_e510);
    dual[(0u + 83u)] = bitcast<u32>(_e515);
    dual[(0u + 84u)] = bitcast<u32>(_e520);
    let _e1001 = (0u + 85u);
    dual[_e1001] = bitcast<u32>(_e525);
    dual[(0u + 86u)] = bitcast<u32>(_e530);
    dual[(0u + 87u)] = bitcast<u32>(_e535);
    let _e1016 = (0u + 88u);
    dual[_e1016] = u32(_e540);
    dual[(0u + 89u)] = u32(_e546);
    dual[(0u + 90u)] = u32(_e552);
    let _e1028 = (0u + 91u);
    dual[_e1028] = bitcast<u32>(_e558);
    dual[(0u + 92u)] = bitcast<u32>(_e563);
    dual[(0u + 93u)] = bitcast<u32>(_e568);
    let _e1043 = (0u + 94u);
    dual[_e1043] = bitcast<u32>(_e573);
    dual[(0u + 95u)] = bitcast<u32>(_e578);
    dual[(0u + 96u)] = bitcast<u32>(_e583);
    let _e1058 = (0u + 4u);
    dual[_e1058] = bitcast<u32>(_e588);
    dual[(0u + 5u)] = bitcast<u32>(_e593);
    dual[(0u + 6u)] = bitcast<u32>(_e598);
    let _e1073 = (0u + 7u);
    dual[_e1073] = bitcast<u32>(_e603);
    dual[(0u + 8u)] = bitcast<u32>(_e608);
    dual[(0u + 9u)] = bitcast<u32>(_e613);
    let _e1088 = (0u + 14u);
    let _e1090 = (0u + 15u);
    let _e1092 = (0u + 16u);
    let _e1094 = (0u + 17u);
    let _e1096 = (0u + 31u);
    let _e1098 = (0u + 32u);
    let _e1100 = (0u + 33u);
    let _e1102 = (0u + 34u);
    let _e1105 = dual[_e1102];
    let _e1106 = bitcast<f32>(_e1105);
    let _e1109 = dual[_e1100];
    let _e1110 = bitcast<f32>(_e1109);
    let _e1113 = dual[_e1098];
    let _e1114 = bitcast<f32>(_e1113);
    let _e1117 = dual[_e1096];
    let _e1118 = bitcast<f32>(_e1117);
    let _e1121 = dual[_e1094];
    let _e1122 = bitcast<f32>(_e1121);
    let _e1125 = dual[_e1092];
    let _e1126 = bitcast<f32>(_e1125);
    let _e1129 = dual[_e1090];
    let _e1130 = bitcast<f32>(_e1129);
    let _e1133 = dual[_e1088];
    let _e1134 = bitcast<f32>(_e1133);
    let _e1139 = ((_e76 * _e305) + ((_e66 * _e315) - (_e71 * _e310)));
    let _e1144 = ((_e76 * _e310) + ((_e71 * _e305) - (_e61 * _e315)));
    let _e1149 = (((_e61 * _e310) - (_e66 * _e305)) + (_e76 * _e315));
    let _e1155 = (_e305 + (((_e66 * _e1149) - (_e71 * _e1144)) * 2f));
    let _e1161 = (_e310 + (((_e71 * _e1139) - (_e61 * _e1149)) * 2f));
    let _e1167 = (_e315 + (((_e61 * _e1144) - (_e66 * _e1139)) * 2f));
    let _e1172 = ((_e214 * _e320) + ((_e204 * _e330) - (_e209 * _e325)));
    let _e1177 = ((_e214 * _e325) + ((_e209 * _e320) - (_e199 * _e330)));
    let _e1182 = (((_e199 * _e325) - (_e204 * _e320)) + (_e214 * _e330));
    let _e1188 = (_e320 + (((_e204 * _e1182) - (_e209 * _e1177)) * 2f));
    let _e1194 = (_e325 + (((_e209 * _e1172) - (_e199 * _e1182)) * 2f));
    let _e1200 = (_e330 + (((_e199 * _e1177) - (_e204 * _e1172)) * 2f));
    let _e1205 = (((_e315 * _e1130) - (_e310 * _e1126)) + (_e305 * _e1122));
    let _e1210 = (((_e305 * _e1126) - (_e315 * _e1134)) + (_e310 * _e1122));
    let _e1215 = (((_e310 * _e1134) - (_e305 * _e1130)) + (_e315 * _e1122));
    let _e1221 = (_e305 + (((_e1130 * _e1215) - (_e1126 * _e1210)) * 2f));
    let _e1227 = (_e310 + (((_e1126 * _e1205) - (_e1134 * _e1215)) * 2f));
    let _e1233 = (_e315 + (((_e1134 * _e1210) - (_e1130 * _e1205)) * 2f));
    let _e1238 = (((_e330 * _e1114) - (_e325 * _e1110)) + (_e320 * _e1106));
    let _e1243 = (((_e320 * _e1110) - (_e330 * _e1118)) + (_e325 * _e1106));
    let _e1248 = (((_e325 * _e1118) - (_e320 * _e1114)) + (_e330 * _e1106));
    let _e1254 = (_e320 + (((_e1114 * _e1248) - (_e1110 * _e1243)) * 2f));
    let _e1260 = (_e325 + (((_e1110 * _e1238) - (_e1118 * _e1248)) * 2f));
    let _e1266 = (_e330 + (((_e1118 * _e1243) - (_e1114 * _e1238)) * 2f));
    let _e1271 = ((_e76 * _e335) + ((_e66 * _e345) - (_e71 * _e340)));
    let _e1276 = ((_e76 * _e340) + ((_e71 * _e335) - (_e61 * _e345)));
    let _e1281 = (((_e61 * _e340) - (_e66 * _e335)) + (_e76 * _e345));
    let _e1287 = (_e335 + (((_e66 * _e1281) - (_e71 * _e1276)) * 2f));
    let _e1293 = (_e340 + (((_e71 * _e1271) - (_e61 * _e1281)) * 2f));
    let _e1299 = (_e345 + (((_e61 * _e1276) - (_e66 * _e1271)) * 2f));
    let _e1304 = (((_e345 * _e1130) - (_e340 * _e1126)) + (_e335 * _e1122));
    let _e1309 = (((_e335 * _e1126) - (_e345 * _e1134)) + (_e340 * _e1122));
    let _e1314 = (((_e340 * _e1134) - (_e335 * _e1130)) + (_e345 * _e1122));
    let _e1320 = (_e335 + (((_e1130 * _e1314) - (_e1126 * _e1309)) * 2f));
    let _e1326 = (_e340 + (((_e1126 * _e1304) - (_e1134 * _e1314)) * 2f));
    let _e1332 = (_e345 + (((_e1134 * _e1309) - (_e1130 * _e1304)) * 2f));
    let _e1334 = (_e371 == 1u);
    frames[0u] = bitcast<u32>(_e1155);
    frames[(0u + 1u)] = bitcast<u32>(_e1161);
    frames[(0u + 2u)] = bitcast<u32>(_e1167);
    let _e1361 = (0u + 3u);
    frames[_e1361] = bitcast<u32>(_e1188);
    frames[(0u + 4u)] = bitcast<u32>(_e1194);
    frames[(0u + 5u)] = bitcast<u32>(_e1200);
    let _e1376 = (0u + 6u);
    frames[_e1376] = bitcast<u32>(_e1221);
    frames[(0u + 7u)] = bitcast<u32>(_e1227);
    frames[(0u + 8u)] = bitcast<u32>(_e1233);
    let _e1391 = (0u + 9u);
    frames[_e1391] = bitcast<u32>(_e1254);
    frames[(0u + 10u)] = bitcast<u32>(_e1260);
    frames[(0u + 11u)] = bitcast<u32>(_e1266);
    let _e1406 = (0u + 12u);
    frames[_e1406] = bitcast<u32>(_e1287);
    frames[(0u + 13u)] = bitcast<u32>(_e1293);
    frames[(0u + 14u)] = bitcast<u32>(_e1299);
    let _e1421 = (0u + 15u);
    frames[_e1421] = bitcast<u32>(_e1320);
    frames[(0u + 16u)] = bitcast<u32>(_e1326);
    frames[(0u + 17u)] = bitcast<u32>(_e1332);
    frames[(0u + 18u)] = bitcast<u32>(select(0f, _e1287, _e1334));
    frames[(0u + 19u)] = bitcast<u32>(select(0f, _e1293, _e1334));
    frames[(0u + 20u)] = bitcast<u32>(select(0f, _e1299, _e1334));
    frames[(0u + 21u)] = bitcast<u32>(select(0f, _e1320, _e1334));
    frames[(0u + 22u)] = bitcast<u32>(select(0f, _e1326, _e1334));
    frames[(0u + 23u)] = bitcast<u32>(select(0f, _e1332, _e1334));
    let _e1466 = (_e14 + 17u);
    let _e1469 = storage_0_7_[_e1466];
    let _e1471 = (_e14 + 18u);
    let _e1474 = storage_0_7_[_e1471];
    let _e1476 = (_e14 + 19u);
    let _e1479 = storage_0_7_[_e1476];
    lam_1[0u] = bitcast<u32>(_e1469);
    lam_1[(0u + 1u)] = bitcast<u32>(_e1474);
    let _e1489 = (0u + 2u);
    lam_1[_e1489] = bitcast<u32>(_e1479);
    let _e1494 = (_e14 + 20u);
    let _e1497 = storage_0_7_[_e1494];
    let _e1499 = (_e14 + 21u);
    let _e1502 = storage_0_7_[_e1499];
    let _e1504 = (_e14 + 22u);
    let _e1507 = storage_0_7_[_e1504];
    pen_1[0u] = bitcast<u32>(_e1497);
    pen_1[(0u + 1u)] = bitcast<u32>(_e1502);
    let _e1517 = (0u + 2u);
    pen_1[_e1517] = bitcast<u32>(_e1507);
    let _e1523 = dual[_e856];
    switch _e1523 {
        case 6u, 7u: {
        }
        case 4u, 5u: {
            let _e1528 = dual[(0u + 18u)];
            let _e1535 = dual[(0u + 35u)];
            let _e1543 = dual[(0u + 19u)];
            let _e1550 = dual[(0u + 36u)];
            let _e1558 = dual[(0u + 20u)];
            let _e1565 = dual[(0u + 37u)];
            let _e1573 = dual[(0u + 21u)];
            let _e1580 = dual[(0u + 38u)];
            let _e1588 = dual[(0u + 22u)];
            let _e1595 = dual[(0u + 39u)];
            let _e1603 = dual[(0u + 23u)];
            let _e1610 = dual[(0u + 40u)];
            let _e1615 = length(vec3<f32>((((_e1155 + bitcast<f32>(_e1528)) - bitcast<f32>(_e1535)) - _e1188), (((_e1161 + bitcast<f32>(_e1543)) - bitcast<f32>(_e1550)) - _e1194), (((_e1167 + bitcast<f32>(_e1558)) - bitcast<f32>(_e1565)) - _e1200)));
            let _e1617 = length(vec3<f32>((((_e1221 + bitcast<f32>(_e1573)) - bitcast<f32>(_e1580)) - _e1254), (((_e1227 + bitcast<f32>(_e1588)) - bitcast<f32>(_e1595)) - _e1260), (((_e1233 + bitcast<f32>(_e1603)) - bitcast<f32>(_e1610)) - _e1266)));
            let _e1622 = dual[_e890];
            let _e1623 = bitcast<f32>(_e1622);
            if (_e1523 == 5u) {
                if !((_e1615 <= _e1623)) {
                    let _e1630 = ((_e1615 - _e1623) - ((_e1617 - _e1623) * 0.99f));
                    if !((abs(_e1630) >= 0.0000001f)) {
                    } else {
                        lam_1[0u] = bitcast<u32>(max((_e1469 + (_e1497 * _e1630)), 0f));
                        u002e_sink = min((_e1497 + (abs(_e1630) * 10000f)), 10000f);
                        let _e1650 = u002e_sink;
                        pen_1[0u] = bitcast<u32>(_e1650);
                    }
                    let _e1656 = lam_1[0u];
                    storage_0_7_[_e1466] = bitcast<f32>(_e1656);
                    let _e1662 = pen_1[0u];
                    storage_0_7_[_e1494] = bitcast<f32>(_e1662);
                } else {
                    storage_0_7_[_e1466] = 0f;
                }
            } else {
                let _e1673 = ((_e1615 - _e1623) - ((_e1617 - _e1623) * 0.99f));
                if !((abs(_e1673) >= 0.0000001f)) {
                } else {
                    lam_1[0u] = bitcast<u32>((_e1469 + (_e1497 * _e1673)));
                    u002e_sink = min((_e1497 + (abs(_e1673) * 10000f)), 10000000000f);
                    let _e1691 = u002e_sink;
                    pen_1[0u] = bitcast<u32>(_e1691);
                }
                let _e1697 = lam_1[0u];
                storage_0_7_[_e1466] = bitcast<f32>(_e1697);
                let _e1703 = pen_1[0u];
                storage_0_7_[_e1494] = bitcast<f32>(_e1703);
            }
        }
        default: {
            switch _e1523 {
                case 3u, 8u: {
                    let _e1711 = dual[_e615];
                    let _e1712 = bitcast<f32>(_e1711);
                    let _e1715 = dual[_e620];
                    let _e1716 = bitcast<f32>(_e1715);
                    let _e1719 = dual[_e625];
                    let _e1720 = bitcast<f32>(_e1719);
                    let _e1723 = dual[_e630];
                    let _e1724 = bitcast<f32>(_e1723);
                    let _e1727 = dual[_e860];
                    let _e1728 = bitcast<f32>(_e1727);
                    let _e1731 = dual[_e865];
                    let _e1732 = bitcast<f32>(_e1731);
                    let _e1735 = dual[_e870];
                    let _e1736 = bitcast<f32>(_e1735);
                    let _e1741 = ((_e1724 * _e1728) + ((_e1716 * _e1736) - (_e1720 * _e1732)));
                    let _e1746 = ((_e1724 * _e1732) + ((_e1720 * _e1728) - (_e1712 * _e1736)));
                    let _e1751 = (((_e1712 * _e1732) - (_e1716 * _e1728)) + (_e1724 * _e1736));
                    let _e1757 = (_e1728 + (((_e1716 * _e1751) - (_e1720 * _e1746)) * 2f));
                    let _e1763 = (_e1732 + (((_e1720 * _e1741) - (_e1712 * _e1751)) * 2f));
                    let _e1769 = (_e1736 + (((_e1712 * _e1746) - (_e1716 * _e1741)) * 2f));
                    let _e1771 = length(vec3<f32>(_e1757, _e1763, _e1769));
                    if (_e1771 > 0.000000001f) {
                        wa_u002e_sroa_u002e_0_u002e_0_1 = (_e1757 / _e1771);
                        wa_u002e_sroa_u002e_7_u002e_0_ = (_e1763 / _e1771);
                        wa_u002e_sroa_u002e_9_u002e_0_ = (_e1769 / _e1771);
                    } else {
                        wa_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        wa_u002e_sroa_u002e_7_u002e_0_ = 0f;
                        wa_u002e_sroa_u002e_9_u002e_0_ = 1f;
                    }
                    let _e1787 = wa_u002e_sroa_u002e_0_u002e_0_1;
                    let _e1789 = wa_u002e_sroa_u002e_7_u002e_0_;
                    let _e1791 = wa_u002e_sroa_u002e_9_u002e_0_;
                    let _e1794 = (abs(_e1787) < 0.9f);
                    let _e1797 = select(0f, 1f, _e1794);
                    let _e1800 = select(1f, 0f, _e1794);
                    let _e1804 = ((_e1789 * 0f) - (_e1791 * _e1800));
                    let _e1808 = ((_e1791 * _e1797) - (_e1787 * 0f));
                    let _e1811 = ((_e1787 * _e1800) - (_e1789 * _e1797));
                    let _e1813 = length(vec3<f32>(_e1804, _e1808, _e1811));
                    if (_e1813 > 0.000000001f) {
                        t1_u002e_sroa_u002e_0_u002e_0_1 = (_e1804 / _e1813);
                        t1_u002e_sroa_u002e_6_u002e_0_ = (_e1808 / _e1813);
                        t1_u002e_sroa_u002e_9_u002e_0_ = (_e1811 / _e1813);
                    } else {
                        t1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        t1_u002e_sroa_u002e_6_u002e_0_ = 0f;
                        t1_u002e_sroa_u002e_9_u002e_0_ = 1f;
                    }
                    let _e1829 = t1_u002e_sroa_u002e_0_u002e_0_1;
                    let _e1831 = t1_u002e_sroa_u002e_6_u002e_0_;
                    let _e1833 = t1_u002e_sroa_u002e_9_u002e_0_;
                    lane_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    loop {
                        let _e1870 = lane_u002e_sroa_u002e_0_u002e_0_;
                        let _e1872 = (_e1870 == 0u);
                        let _e1878 = dual[(0u + 18u)];
                        let _e1883 = dual[(0u + 35u)];
                        let _e1889 = dual[(0u + 21u)];
                        let _e1894 = dual[(0u + 38u)];
                        let _e1903 = dual[(0u + 19u)];
                        let _e1908 = dual[(0u + 36u)];
                        let _e1914 = dual[(0u + 22u)];
                        let _e1919 = dual[(0u + 39u)];
                        let _e1928 = dual[(0u + 20u)];
                        let _e1933 = dual[(0u + 37u)];
                        let _e1939 = dual[(0u + 23u)];
                        let _e1944 = dual[(0u + 40u)];
                        let _e1953 = dot(vec3<f32>(select(((_e1791 * _e1831) - (_e1789 * _e1833)), _e1829, _e1872), select(((_e1787 * _e1833) - (_e1791 * _e1829)), _e1831, _e1872), select(((_e1789 * _e1829) - (_e1787 * _e1831)), _e1833, _e1872)), vec3<f32>(((((_e1155 + bitcast<f32>(_e1878)) - bitcast<f32>(_e1883)) - _e1188) - ((((_e1221 + bitcast<f32>(_e1889)) - bitcast<f32>(_e1894)) - _e1254) * 0.99f)), ((((_e1161 + bitcast<f32>(_e1903)) - bitcast<f32>(_e1908)) - _e1194) - ((((_e1227 + bitcast<f32>(_e1914)) - bitcast<f32>(_e1919)) - _e1260) * 0.99f)), ((((_e1167 + bitcast<f32>(_e1928)) - bitcast<f32>(_e1933)) - _e1200) - ((((_e1233 + bitcast<f32>(_e1939)) - bitcast<f32>(_e1944)) - _e1266) * 0.99f))));
                        if !((abs(_e1953) >= 0.0000001f)) {
                        } else {
                            let _e1958 = (0u + _e1870);
                            let _e1961 = pen_1[_e1958];
                            let _e1962 = bitcast<f32>(_e1961);
                            let _e1964 = (0u + _e1870);
                            let _e1967 = lam_1[_e1964];
                            lam_1[_e1964] = bitcast<u32>((bitcast<f32>(_e1967) + (_e1953 * _e1962)));
                            pen_1[_e1958] = bitcast<u32>(min((_e1962 + (abs(_e1953) * 10000f)), 10000000000f));
                        }
                        let _e1986 = lam_1[(0u + _e1870)];
                        storage_0_7_[(_e1870 + _e1466)] = bitcast<f32>(_e1986);
                        let _e1994 = pen_1[(0u + _e1870)];
                        storage_0_7_[(_e1870 + _e1494)] = bitcast<f32>(_e1994);
                        if (_e1870 == 0u) {
                            lane_u002e_sroa_u002e_0_u002e_0_ = (_e1870 + 1u);
                            continue;
                        } else {
                            break;
                        }
                    }
                    let _e2005 = dual[_e964];
                    if select(false, (bitcast<f32>(_e2005) <= 0f), (_e1523 != 3u)) {
                        let _e2013 = dual[_e615];
                        let _e2014 = bitcast<f32>(_e2013);
                        let _e2017 = dual[_e620];
                        let _e2018 = bitcast<f32>(_e2017);
                        let _e2021 = dual[_e625];
                        let _e2022 = bitcast<f32>(_e2021);
                        let _e2025 = dual[_e630];
                        let _e2026 = bitcast<f32>(_e2025);
                        let _e2029 = dual[_e860];
                        let _e2030 = bitcast<f32>(_e2029);
                        let _e2033 = dual[_e865];
                        let _e2034 = bitcast<f32>(_e2033);
                        let _e2037 = dual[_e870];
                        let _e2038 = bitcast<f32>(_e2037);
                        let _e2043 = ((_e2026 * _e2030) + ((_e2018 * _e2038) - (_e2022 * _e2034)));
                        let _e2048 = ((_e2026 * _e2034) + ((_e2022 * _e2030) - (_e2014 * _e2038)));
                        let _e2053 = (((_e2014 * _e2034) - (_e2018 * _e2030)) + (_e2026 * _e2038));
                        let _e2059 = (_e2030 + (((_e2018 * _e2053) - (_e2022 * _e2048)) * 2f));
                        let _e2065 = (_e2034 + (((_e2022 * _e2043) - (_e2014 * _e2053)) * 2f));
                        let _e2071 = (_e2038 + (((_e2014 * _e2048) - (_e2018 * _e2043)) * 2f));
                        let _e2073 = length(vec3<f32>(_e2059, _e2065, _e2071));
                        if (_e2073 > 0.000000001f) {
                            wa1_u002e_sroa_u002e_0_u002e_0_ = (_e2059 / _e2073);
                            wa1_u002e_sroa_u002e_5_u002e_0_ = (_e2065 / _e2073);
                            wa1_u002e_sroa_u002e_7_u002e_0_ = (_e2071 / _e2073);
                        } else {
                            wa1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            wa1_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            wa1_u002e_sroa_u002e_7_u002e_0_ = 1f;
                        }
                        let _e2089 = wa1_u002e_sroa_u002e_0_u002e_0_;
                        let _e2091 = wa1_u002e_sroa_u002e_5_u002e_0_;
                        let _e2093 = wa1_u002e_sroa_u002e_7_u002e_0_;
                        let _e2096 = dual[_e615];
                        let _e2097 = bitcast<f32>(_e2096);
                        let _e2100 = dual[_e620];
                        let _e2101 = bitcast<f32>(_e2100);
                        let _e2104 = dual[_e625];
                        let _e2105 = bitcast<f32>(_e2104);
                        let _e2108 = dual[_e630];
                        let _e2109 = bitcast<f32>(_e2108);
                        let _e2112 = dual[_e793];
                        let _e2113 = bitcast<f32>(_e2112);
                        let _e2116 = dual[_e798];
                        let _e2117 = bitcast<f32>(_e2116);
                        let _e2120 = dual[_e803];
                        let _e2121 = bitcast<f32>(_e2120);
                        let _e2126 = ((_e2109 * _e2113) + ((_e2101 * _e2121) - (_e2105 * _e2117)));
                        let _e2131 = ((_e2109 * _e2117) + ((_e2105 * _e2113) - (_e2097 * _e2121)));
                        let _e2136 = (((_e2097 * _e2117) - (_e2101 * _e2113)) + (_e2109 * _e2121));
                        let _e2157 = dual[_e700];
                        let _e2158 = bitcast<f32>(_e2157);
                        let _e2161 = dual[_e705];
                        let _e2162 = bitcast<f32>(_e2161);
                        let _e2165 = dual[_e710];
                        let _e2166 = bitcast<f32>(_e2165);
                        let _e2169 = dual[_e715];
                        let _e2170 = bitcast<f32>(_e2169);
                        let _e2173 = dual[_e808];
                        let _e2174 = bitcast<f32>(_e2173);
                        let _e2177 = dual[_e813];
                        let _e2178 = bitcast<f32>(_e2177);
                        let _e2181 = dual[_e818];
                        let _e2182 = bitcast<f32>(_e2181);
                        let _e2187 = ((_e2170 * _e2174) + ((_e2162 * _e2182) - (_e2166 * _e2178)));
                        let _e2192 = ((_e2170 * _e2178) + ((_e2166 * _e2174) - (_e2158 * _e2182)));
                        let _e2197 = (((_e2158 * _e2178) - (_e2162 * _e2174)) + (_e2170 * _e2182));
                        let _e2220 = dual[(0u + 35u)];
                        let _e2227 = dual[(0u + 18u)];
                        let _e2235 = dual[(0u + 36u)];
                        let _e2242 = dual[(0u + 19u)];
                        let _e2250 = dual[(0u + 37u)];
                        let _e2257 = dual[(0u + 20u)];
                        let _e2266 = dual[_e890];
                        let _e2267 = bitcast<f32>(_e2266);
                        let _e2271 = dual[_e1088];
                        let _e2272 = bitcast<f32>(_e2271);
                        let _e2275 = dual[_e1090];
                        let _e2276 = bitcast<f32>(_e2275);
                        let _e2279 = dual[_e1092];
                        let _e2280 = bitcast<f32>(_e2279);
                        let _e2283 = dual[_e1094];
                        let _e2284 = bitcast<f32>(_e2283);
                        let _e2287 = dual[_e860];
                        let _e2288 = bitcast<f32>(_e2287);
                        let _e2291 = dual[_e865];
                        let _e2292 = bitcast<f32>(_e2291);
                        let _e2295 = dual[_e870];
                        let _e2296 = bitcast<f32>(_e2295);
                        let _e2301 = ((_e2284 * _e2288) + ((_e2276 * _e2296) - (_e2280 * _e2292)));
                        let _e2306 = ((_e2284 * _e2292) + ((_e2280 * _e2288) - (_e2272 * _e2296)));
                        let _e2311 = (((_e2272 * _e2292) - (_e2276 * _e2288)) + (_e2284 * _e2296));
                        let _e2317 = (_e2288 + (((_e2276 * _e2311) - (_e2280 * _e2306)) * 2f));
                        let _e2323 = (_e2292 + (((_e2280 * _e2301) - (_e2272 * _e2311)) * 2f));
                        let _e2329 = (_e2296 + (((_e2272 * _e2306) - (_e2276 * _e2301)) * 2f));
                        let _e2331 = length(vec3<f32>(_e2317, _e2323, _e2329));
                        if (_e2331 > 0.000000001f) {
                            wa0_u002e_sroa_u002e_0_u002e_0_ = (_e2317 / _e2331);
                            wa0_u002e_sroa_u002e_5_u002e_0_ = (_e2323 / _e2331);
                            wa0_u002e_sroa_u002e_7_u002e_0_ = (_e2329 / _e2331);
                        } else {
                            wa0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            wa0_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            wa0_u002e_sroa_u002e_7_u002e_0_ = 1f;
                        }
                        let _e2347 = wa0_u002e_sroa_u002e_0_u002e_0_;
                        let _e2349 = wa0_u002e_sroa_u002e_5_u002e_0_;
                        let _e2351 = wa0_u002e_sroa_u002e_7_u002e_0_;
                        let _e2354 = dual[_e1088];
                        let _e2355 = bitcast<f32>(_e2354);
                        let _e2358 = dual[_e1090];
                        let _e2359 = bitcast<f32>(_e2358);
                        let _e2362 = dual[_e1092];
                        let _e2363 = bitcast<f32>(_e2362);
                        let _e2366 = dual[_e1094];
                        let _e2367 = bitcast<f32>(_e2366);
                        let _e2372 = (((_e2121 * _e2359) - (_e2117 * _e2363)) + (_e2113 * _e2367));
                        let _e2377 = (((_e2113 * _e2363) - (_e2121 * _e2355)) + (_e2117 * _e2367));
                        let _e2382 = (((_e2117 * _e2355) - (_e2113 * _e2359)) + (_e2121 * _e2367));
                        let _e2403 = dual[_e1096];
                        let _e2404 = bitcast<f32>(_e2403);
                        let _e2407 = dual[_e1098];
                        let _e2408 = bitcast<f32>(_e2407);
                        let _e2411 = dual[_e1100];
                        let _e2412 = bitcast<f32>(_e2411);
                        let _e2415 = dual[_e1102];
                        let _e2416 = bitcast<f32>(_e2415);
                        let _e2421 = (((_e2182 * _e2408) - (_e2178 * _e2412)) + (_e2174 * _e2416));
                        let _e2426 = (((_e2174 * _e2412) - (_e2182 * _e2404)) + (_e2178 * _e2416));
                        let _e2431 = (((_e2178 * _e2404) - (_e2174 * _e2408)) + (_e2182 * _e2416));
                        let _e2454 = dual[(0u + 38u)];
                        let _e2461 = dual[(0u + 21u)];
                        let _e2469 = dual[(0u + 39u)];
                        let _e2476 = dual[(0u + 22u)];
                        let _e2484 = dual[(0u + 40u)];
                        let _e2491 = dual[(0u + 23u)];
                        let _e2501 = ((dot(vec3<f32>(_e2089, _e2091, _e2093), vec3<f32>((((bitcast<f32>(_e2220) + (_e2174 + (((_e2162 * _e2197) - (_e2166 * _e2192)) * 2f))) - bitcast<f32>(_e2227)) - (_e2113 + (((_e2101 * _e2136) - (_e2105 * _e2131)) * 2f))), (((bitcast<f32>(_e2235) + (_e2178 + (((_e2166 * _e2187) - (_e2158 * _e2197)) * 2f))) - bitcast<f32>(_e2242)) - (_e2117 + (((_e2105 * _e2126) - (_e2097 * _e2136)) * 2f))), (((bitcast<f32>(_e2250) + (_e2182 + (((_e2158 * _e2192) - (_e2162 * _e2187)) * 2f))) - bitcast<f32>(_e2257)) - (_e2121 + (((_e2097 * _e2131) - (_e2101 * _e2126)) * 2f))))) - _e2267) - ((dot(vec3<f32>(_e2347, _e2349, _e2351), vec3<f32>((((bitcast<f32>(_e2454) + (_e2174 + (((_e2408 * _e2431) - (_e2412 * _e2426)) * 2f))) - bitcast<f32>(_e2461)) - (_e2113 + (((_e2359 * _e2382) - (_e2363 * _e2377)) * 2f))), (((bitcast<f32>(_e2469) + (_e2178 + (((_e2412 * _e2421) - (_e2404 * _e2431)) * 2f))) - bitcast<f32>(_e2476)) - (_e2117 + (((_e2363 * _e2372) - (_e2355 * _e2382)) * 2f))), (((bitcast<f32>(_e2484) + (_e2182 + (((_e2404 * _e2426) - (_e2408 * _e2421)) * 2f))) - bitcast<f32>(_e2491)) - (_e2121 + (((_e2355 * _e2377) - (_e2359 * _e2372)) * 2f))))) - _e2267) * 0.99f));
                        if !((abs(_e2501) >= 0.0000001f)) {
                        } else {
                            let _e2508 = pen_1[_e1517];
                            let _e2509 = bitcast<f32>(_e2508);
                            let _e2513 = lam_1[_e1489];
                            lam_1[_e1489] = bitcast<u32>((bitcast<f32>(_e2513) + (_e2501 * _e2509)));
                            pen_1[_e1517] = bitcast<u32>(min((_e2509 + (abs(_e2501) * 10000f)), 10000f));
                        }
                        let _e2532 = lam_1[_e1489];
                        storage_0_7_[(_e14 + 19u)] = bitcast<f32>(_e2532);
                        let _e2540 = pen_1[_e1517];
                        storage_0_7_[(_e14 + 22u)] = bitcast<f32>(_e2540);
                    }
                }
                case 9u: {
                }
                default: {
                    lane2_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    loop {
                        let _e2555 = lane2_u002e_sroa_u002e_0_u002e_0_;
                        let _e2559 = dual[((0u + 18u) + _e2555)];
                        let _e2564 = frames[(0u + _e2555)];
                        let _e2570 = dual[((0u + 35u) + _e2555)];
                        let _e2576 = frames[(_e1361 + _e2555)];
                        let _e2578 = (((bitcast<f32>(_e2559) + bitcast<f32>(_e2564)) - bitcast<f32>(_e2570)) - bitcast<f32>(_e2576));
                        let _e2582 = dual[((0u + 21u) + _e2555)];
                        let _e2587 = frames[(_e1376 + _e2555)];
                        let _e2593 = dual[((0u + 38u) + _e2555)];
                        let _e2599 = frames[(_e1391 + _e2555)];
                        let _e2601 = (((bitcast<f32>(_e2582) + bitcast<f32>(_e2587)) - bitcast<f32>(_e2593)) - bitcast<f32>(_e2599));
                        let _e2604 = dual[_e856];
                        if (_e2604 == 1u) {
                            let _e2610 = frames[(_e1406 + _e2555)];
                            let _e2616 = frames[(_e1421 + _e2555)];
                            _277_u002e_sink = (_e2601 + bitcast<f32>(_e2616));
                            _274_u002e_sink = (_e2578 + bitcast<f32>(_e2610));
                        } else {
                            _277_u002e_sink = _e2601;
                            _274_u002e_sink = _e2578;
                        }
                        let _e2624 = _277_u002e_sink;
                        let _e2626 = _274_u002e_sink;
                        let _e2629 = (_e2626 - (_e2624 * 0.99f));
                        if !((abs(_e2629) >= 0.0000001f)) {
                        } else {
                            let _e2634 = (0u + _e2555);
                            let _e2637 = pen_1[_e2634];
                            let _e2638 = bitcast<f32>(_e2637);
                            let _e2640 = (0u + _e2555);
                            let _e2643 = lam_1[_e2640];
                            lam_1[_e2640] = bitcast<u32>((bitcast<f32>(_e2643) + (_e2629 * _e2638)));
                            pen_1[_e2634] = bitcast<u32>(min((_e2638 + (abs(_e2629) * 10000f)), 10000000000f));
                        }
                        let _e2662 = lam_1[(0u + _e2555)];
                        storage_0_7_[(_e2555 + _e1466)] = bitcast<f32>(_e2662);
                        let _e2670 = pen_1[(0u + _e2555)];
                        storage_0_7_[(_e2555 + _e1494)] = bitcast<f32>(_e2670);
                        let _e2675 = (_e2555 + 1u);
                        if (_e2675 == 3u) {
                            break;
                        } else {
                            lane2_u002e_sroa_u002e_0_u002e_0_ = _e2675;
                            continue;
                        }
                    }
                }
            }
        }
    }
    let _e2681 = dual[_e856];
    if (_e2681 == 1u) {
        let _e2686 = dual[_e615];
        let _e2687 = bitcast<f32>(_e2686);
        let _e2692 = dual[(0u + 11u)];
        let _e2693 = bitcast<f32>(_e2692);
        let _e2698 = dual[(0u + 12u)];
        let _e2699 = bitcast<f32>(_e2698);
        let _e2704 = dual[(0u + 13u)];
        let _e2705 = bitcast<f32>(_e2704);
        let _e2708 = dual[_e1088];
        let _e2709 = bitcast<f32>(_e2708);
        let _e2714 = dual[(0u + 15u)];
        let _e2715 = bitcast<f32>(_e2714);
        let _e2720 = dual[(0u + 16u)];
        let _e2721 = bitcast<f32>(_e2720);
        let _e2726 = dual[(0u + 17u)];
        let _e2727 = bitcast<f32>(_e2726);
        let _e2730 = dual[_e700];
        let _e2731 = bitcast<f32>(_e2730);
        let _e2734 = dual[_e705];
        let _e2735 = bitcast<f32>(_e2734);
        let _e2738 = dual[_e710];
        let _e2739 = bitcast<f32>(_e2738);
        let _e2742 = dual[_e715];
        let _e2743 = bitcast<f32>(_e2742);
        let _e2750 = ((_e2699 * _e2735) + (((_e2705 * _e2731) - (_e2687 * _e2743)) - (_e2693 * _e2739)));
        let _e2757 = ((((_e2705 * _e2735) + (_e2687 * _e2739)) - (_e2693 * _e2743)) - (_e2699 * _e2731));
        let _e2764 = (((_e2693 * _e2731) + ((_e2705 * _e2739) - (_e2687 * _e2735))) - (_e2699 * _e2743));
        let _e2771 = ((_e2699 * _e2739) + ((_e2693 * _e2735) + ((_e2687 * _e2731) + (_e2705 * _e2743))));
        let _e2774 = dual[_e1096];
        let _e2775 = bitcast<f32>(_e2774);
        let _e2778 = dual[_e1098];
        let _e2779 = bitcast<f32>(_e2778);
        let _e2782 = dual[_e1100];
        let _e2783 = bitcast<f32>(_e2782);
        let _e2786 = dual[_e1102];
        let _e2787 = bitcast<f32>(_e2786);
        let _e2794 = ((_e2721 * _e2779) + (((_e2727 * _e2775) - (_e2709 * _e2787)) - (_e2715 * _e2783)));
        let _e2801 = ((((_e2727 * _e2779) + (_e2709 * _e2783)) - (_e2715 * _e2787)) - (_e2721 * _e2775));
        let _e2808 = (((_e2715 * _e2775) + ((_e2727 * _e2783) - (_e2709 * _e2779))) - (_e2721 * _e2787));
        let _e2815 = ((_e2721 * _e2783) + ((_e2715 * _e2779) + ((_e2709 * _e2775) + (_e2727 * _e2787))));
        let _e2818 = dual[0u];
        let _e2819 = bitcast<f32>(_e2818);
        let _e2822 = dual[_e841];
        let _e2823 = bitcast<f32>(_e2822);
        let _e2826 = dual[_e846];
        let _e2827 = bitcast<f32>(_e2826);
        let _e2830 = dual[_e851];
        let _e2831 = bitcast<f32>(_e2830);
        let _e2839 = ((_e2764 * _e2823) + (((_e2750 * _e2831) - (_e2771 * _e2819)) - (_e2757 * _e2827)));
        let _e2846 = ((((_e2750 * _e2827) - (_e2771 * _e2823)) + (_e2757 * _e2831)) - (_e2764 * _e2819));
        let _e2853 = ((_e2764 * _e2831) + ((_e2757 * _e2819) + ((_e2750 * -(_e2823)) - (_e2771 * _e2827))));
        let _e2860 = ((_e2764 * _e2827) + ((_e2757 * _e2823) + ((_e2750 * _e2819) + (_e2771 * _e2831))));
        let _e2862 = (_e2860 < 0f);
        let _e2866 = select(_e2853, -(_e2853), _e2862);
        let _e2867 = select(_e2846, -(_e2846), _e2862);
        let _e2868 = select(_e2839, -(_e2839), _e2862);
        let _e2870 = length(vec3<f32>(_e2868, _e2867, _e2866));
        if (_e2870 < 0.000000001f) {
            diff_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            diff_u002e_sroa_u002e_5_u002e_0_1 = 0f;
            diff_u002e_sroa_u002e_7_u002e_0_1 = 0f;
        } else {
            let _e2882 = (atan2(_e2870, abs(_e2860)) * 2f);
            diff_u002e_sroa_u002e_0_u002e_0_1 = ((_e2868 * _e2882) / _e2870);
            diff_u002e_sroa_u002e_5_u002e_0_1 = ((_e2867 * _e2882) / _e2870);
            diff_u002e_sroa_u002e_7_u002e_0_1 = ((_e2866 * _e2882) / _e2870);
        }
        let _e2893 = diff_u002e_sroa_u002e_0_u002e_0_1;
        let _e2895 = diff_u002e_sroa_u002e_5_u002e_0_1;
        let _e2897 = diff_u002e_sroa_u002e_7_u002e_0_1;
        let _e2900 = dual[0u];
        let _e2901 = bitcast<f32>(_e2900);
        let _e2904 = dual[_e841];
        let _e2905 = bitcast<f32>(_e2904);
        let _e2909 = dual[_e846];
        let _e2910 = bitcast<f32>(_e2909);
        let _e2913 = dual[_e851];
        let _e2914 = bitcast<f32>(_e2913);
        let _e2921 = ((_e2808 * _e2905) + (((_e2794 * _e2914) - (_e2815 * _e2901)) - (_e2801 * _e2910)));
        let _e2928 = ((((_e2794 * _e2910) - (_e2815 * _e2905)) + (_e2801 * _e2914)) - (_e2808 * _e2901));
        let _e2935 = ((_e2808 * _e2914) + ((_e2801 * _e2901) + ((_e2794 * -(_e2905)) - (_e2815 * _e2910))));
        let _e2942 = ((_e2808 * _e2910) + ((_e2801 * _e2905) + ((_e2794 * _e2901) + (_e2815 * _e2914))));
        let _e2944 = (_e2942 < 0f);
        let _e2948 = select(_e2935, -(_e2935), _e2944);
        let _e2949 = select(_e2928, -(_e2928), _e2944);
        let _e2950 = select(_e2921, -(_e2921), _e2944);
        let _e2952 = length(vec3<f32>(_e2950, _e2949, _e2948));
        if (_e2952 < 0.000000001f) {
            diff0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            diff0_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff0_u002e_sroa_u002e_7_u002e_0_ = 0f;
        } else {
            let _e2964 = (atan2(_e2952, abs(_e2942)) * 2f);
            diff0_u002e_sroa_u002e_0_u002e_0_ = (((_e2950 * _e2964) / _e2952) * 0.99f);
            diff0_u002e_sroa_u002e_5_u002e_0_ = (((_e2949 * _e2964) / _e2952) * 0.99f);
            diff0_u002e_sroa_u002e_7_u002e_0_ = (((_e2948 * _e2964) / _e2952) * 0.99f);
        }
        let _e2981 = diff0_u002e_sroa_u002e_0_u002e_0_;
        let _e2983 = diff0_u002e_sroa_u002e_5_u002e_0_;
        let _e2985 = diff0_u002e_sroa_u002e_7_u002e_0_;
        let _e2987 = (_e14 + 23u);
        let _e2990 = storage_0_7_[_e2987];
        let _e2995 = storage_0_7_[(_e14 + 24u)];
        let _e3000 = storage_0_7_[(_e14 + 25u)];
        let _e3002 = (_e14 + 26u);
        let _e3005 = storage_0_7_[_e3002];
        let _e3010 = storage_0_7_[(_e14 + 27u)];
        let _e3015 = storage_0_7_[(_e14 + 28u)];
        let _e3016 = (_e2893 - _e2981);
        if !((abs(_e3016) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_0_u002e_0_1 = _e2990;
            pen_u002e_sroa_u002e_0_u002e_0_1 = _e3005;
        } else {
            lam_u002e_sroa_u002e_0_u002e_0_1 = (_e2990 + (_e3016 * _e3005));
            pen_u002e_sroa_u002e_0_u002e_0_1 = min((_e3005 + (abs(_e3016) * 100f)), 10000000000f);
        }
        let _e3034 = lam_u002e_sroa_u002e_0_u002e_0_1;
        let _e3036 = pen_u002e_sroa_u002e_0_u002e_0_1;
        storage_0_7_[_e2987] = _e3034;
        storage_0_7_[_e3002] = _e3036;
        let _e3041 = (_e2895 - _e2983);
        if !((abs(_e3041) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_6_u002e_0_ = _e2995;
            pen_u002e_sroa_u002e_6_u002e_0_ = _e3010;
        } else {
            lam_u002e_sroa_u002e_6_u002e_0_ = (_e2995 + (_e3041 * _e3010));
            pen_u002e_sroa_u002e_6_u002e_0_ = min((_e3010 + (abs(_e3041) * 100f)), 10000000000f);
        }
        let _e3059 = lam_u002e_sroa_u002e_6_u002e_0_;
        let _e3061 = pen_u002e_sroa_u002e_6_u002e_0_;
        storage_0_7_[(_e14 + 24u)] = _e3059;
        storage_0_7_[(_e14 + 27u)] = _e3061;
        let _e3070 = (_e2897 - _e2985);
        if !((abs(_e3070) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_10_u002e_0_ = _e3000;
            pen_u002e_sroa_u002e_10_u002e_0_ = _e3015;
        } else {
            lam_u002e_sroa_u002e_10_u002e_0_ = (_e3000 + (_e3070 * _e3015));
            pen_u002e_sroa_u002e_10_u002e_0_ = min((_e3015 + (abs(_e3070) * 100f)), 10000000000f);
        }
        let _e3088 = lam_u002e_sroa_u002e_10_u002e_0_;
        let _e3090 = pen_u002e_sroa_u002e_10_u002e_0_;
        storage_0_7_[(_e14 + 25u)] = _e3088;
        storage_0_7_[(_e14 + 28u)] = _e3090;
    }
    let _e3101 = dual[_e856];
    switch _e3101 {
        case 2u, 3u: {
            let _e3104 = dual[_e860];
            let _e3108 = dual[_e865];
            let _e3112 = dual[_e870];
            let _e3116 = dual[_e875];
            let _e3120 = dual[_e880];
            let _e3124 = dual[_e885];
            axis_a_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3104);
            axis_a_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3108);
            axis_a_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e3112);
            axis_b_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3116);
            axis_b_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3120);
            axis_b_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e3124);
            let _e3133 = axis_a_u002e_sroa_u002e_0_u002e_0_;
            let _e3135 = axis_a_u002e_sroa_u002e_6_u002e_0_;
            let _e3137 = axis_a_u002e_sroa_u002e_7_u002e_0_;
            let _e3139 = axis_b_u002e_sroa_u002e_0_u002e_0_;
            let _e3141 = axis_b_u002e_sroa_u002e_6_u002e_0_;
            let _e3143 = axis_b_u002e_sroa_u002e_7_u002e_0_;
            let _e3146 = dual[_e615];
            let _e3147 = bitcast<f32>(_e3146);
            let _e3150 = dual[_e620];
            let _e3151 = bitcast<f32>(_e3150);
            let _e3154 = dual[_e625];
            let _e3155 = bitcast<f32>(_e3154);
            let _e3158 = dual[_e630];
            let _e3159 = bitcast<f32>(_e3158);
            let _e3164 = (((_e3137 * _e3151) - (_e3135 * _e3155)) + (_e3133 * _e3159));
            let _e3169 = (((_e3133 * _e3155) - (_e3137 * _e3147)) + (_e3135 * _e3159));
            let _e3174 = (((_e3135 * _e3147) - (_e3133 * _e3151)) + (_e3137 * _e3159));
            let _e3195 = dual[_e700];
            let _e3196 = bitcast<f32>(_e3195);
            let _e3199 = dual[_e705];
            let _e3200 = bitcast<f32>(_e3199);
            let _e3203 = dual[_e710];
            let _e3204 = bitcast<f32>(_e3203);
            let _e3207 = dual[_e715];
            let _e3208 = bitcast<f32>(_e3207);
            let _e3213 = (((_e3143 * _e3200) - (_e3141 * _e3204)) + (_e3139 * _e3208));
            let _e3218 = (((_e3139 * _e3204) - (_e3143 * _e3196)) + (_e3141 * _e3208));
            let _e3223 = (((_e3141 * _e3196) - (_e3139 * _e3200)) + (_e3143 * _e3208));
            let _e3244 = dual[_e1088];
            let _e3245 = bitcast<f32>(_e3244);
            let _e3248 = dual[_e1090];
            let _e3249 = bitcast<f32>(_e3248);
            let _e3252 = dual[_e1092];
            let _e3253 = bitcast<f32>(_e3252);
            let _e3256 = dual[_e1094];
            let _e3257 = bitcast<f32>(_e3256);
            let _e3262 = (((_e3137 * _e3249) - (_e3135 * _e3253)) + (_e3133 * _e3257));
            let _e3267 = (((_e3133 * _e3253) - (_e3137 * _e3245)) + (_e3135 * _e3257));
            let _e3272 = (((_e3135 * _e3245) - (_e3133 * _e3249)) + (_e3137 * _e3257));
            let _e3278 = (_e3133 + (((_e3249 * _e3272) - (_e3253 * _e3267)) * 2f));
            let _e3284 = (_e3135 + (((_e3253 * _e3262) - (_e3245 * _e3272)) * 2f));
            let _e3290 = (_e3137 + (((_e3245 * _e3267) - (_e3249 * _e3262)) * 2f));
            let _e3293 = dual[_e1096];
            let _e3294 = bitcast<f32>(_e3293);
            let _e3297 = dual[_e1098];
            let _e3298 = bitcast<f32>(_e3297);
            let _e3301 = dual[_e1100];
            let _e3302 = bitcast<f32>(_e3301);
            let _e3305 = dual[_e1102];
            let _e3306 = bitcast<f32>(_e3305);
            let _e3311 = (((_e3143 * _e3298) - (_e3141 * _e3302)) + (_e3139 * _e3306));
            let _e3316 = (((_e3139 * _e3302) - (_e3143 * _e3294)) + (_e3141 * _e3306));
            let _e3321 = (((_e3141 * _e3294) - (_e3139 * _e3298)) + (_e3143 * _e3306));
            let _e3342 = (abs(_e3278) < 0.9f);
            let _e3345 = select(0f, 1f, _e3342);
            let _e3348 = select(1f, 0f, _e3342);
            let _e3352 = ((_e3284 * 0f) - (_e3290 * _e3348));
            let _e3356 = ((_e3290 * _e3345) - (_e3278 * 0f));
            let _e3359 = ((_e3278 * _e3348) - (_e3284 * _e3345));
            let _e3361 = length(vec3<f32>(_e3352, _e3356, _e3359));
            if (_e3361 > 0.000000001f) {
                t1_u002e_sroa_u002e_0_u002e_0_2 = (_e3352 / _e3361);
                t1_u002e_sroa_u002e_6_u002e_0_1 = (_e3356 / _e3361);
                t1_u002e_sroa_u002e_9_u002e_0_1 = (_e3359 / _e3361);
            } else {
                t1_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                t1_u002e_sroa_u002e_6_u002e_0_1 = 0f;
                t1_u002e_sroa_u002e_9_u002e_0_1 = 1f;
            }
            let _e3377 = t1_u002e_sroa_u002e_0_u002e_0_2;
            let _e3379 = t1_u002e_sroa_u002e_6_u002e_0_1;
            let _e3381 = t1_u002e_sroa_u002e_9_u002e_0_1;
            let _e3384 = ((_e3290 * _e3379) - (_e3284 * _e3381));
            let _e3387 = ((_e3278 * _e3381) - (_e3290 * _e3377));
            let _e3390 = ((_e3284 * _e3377) - (_e3278 * _e3379));
            let _e3392 = (_e14 + 23u);
            let _e3395 = storage_0_7_[_e3392];
            let _e3400 = storage_0_7_[(_e14 + 24u)];
            let _e3407 = (_e14 + 26u);
            let _e3410 = storage_0_7_[_e3407];
            let _e3415 = storage_0_7_[(_e14 + 27u)];
            let _e3421 = ((_e3133 + (((_e3151 * _e3174) - (_e3155 * _e3169)) * 2f)) - (_e3139 + (((_e3200 * _e3223) - (_e3204 * _e3218)) * 2f)));
            let _e3422 = ((_e3135 + (((_e3155 * _e3164) - (_e3147 * _e3174)) * 2f)) - (_e3141 + (((_e3204 * _e3213) - (_e3196 * _e3223)) * 2f)));
            let _e3423 = ((_e3137 + (((_e3147 * _e3169) - (_e3151 * _e3164)) * 2f)) - (_e3143 + (((_e3196 * _e3218) - (_e3200 * _e3213)) * 2f)));
            let _e3424 = (_e3278 - (_e3139 + (((_e3298 * _e3321) - (_e3302 * _e3316)) * 2f)));
            let _e3425 = (_e3284 - (_e3141 + (((_e3302 * _e3311) - (_e3294 * _e3321)) * 2f)));
            let _e3426 = (_e3290 - (_e3143 + (((_e3294 * _e3316) - (_e3298 * _e3311)) * 2f)));
            let _e3435 = (dot(vec3<f32>(_e3377, _e3379, _e3381), vec3<f32>(_e3421, _e3422, _e3423)) - (dot(vec3<f32>(_e3377, _e3379, _e3381), vec3<f32>(_e3424, _e3425, _e3426)) * 0.99f));
            if !((abs(_e3435) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_0_u002e_0_2 = _e3395;
                pen_u002e_sroa_u002e_0_u002e_0_2 = _e3410;
            } else {
                lam_u002e_sroa_u002e_0_u002e_0_2 = ((_e3435 * _e3410) + _e3395);
                pen_u002e_sroa_u002e_0_u002e_0_2 = min((_e3410 + (abs(_e3435) * 100f)), 10000000000f);
            }
            let _e3453 = lam_u002e_sroa_u002e_0_u002e_0_2;
            let _e3455 = pen_u002e_sroa_u002e_0_u002e_0_2;
            storage_0_7_[_e3392] = _e3453;
            storage_0_7_[_e3407] = _e3455;
            let _e3468 = (dot(vec3<f32>(_e3384, _e3387, _e3390), vec3<f32>(_e3421, _e3422, _e3423)) - (dot(vec3<f32>(_e3384, _e3387, _e3390), vec3<f32>(_e3424, _e3425, _e3426)) * 0.99f));
            if !((abs(_e3468) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_6_u002e_0_1 = _e3400;
                pen_u002e_sroa_u002e_6_u002e_0_1 = _e3415;
            } else {
                lam_u002e_sroa_u002e_6_u002e_0_1 = ((_e3468 * _e3415) + _e3400);
                pen_u002e_sroa_u002e_6_u002e_0_1 = min((_e3415 + (abs(_e3468) * 100f)), 10000000000f);
            }
            let _e3486 = lam_u002e_sroa_u002e_6_u002e_0_1;
            let _e3488 = pen_u002e_sroa_u002e_6_u002e_0_1;
            storage_0_7_[(_e14 + 24u)] = _e3486;
            storage_0_7_[(_e14 + 27u)] = _e3488;
        }
        case 8u: {
            let _e3499 = dual[_e934];
            let _e3503 = dual[_e939];
            let _e3507 = dual[_e944];
            let _e3511 = dual[_e949];
            let _e3515 = dual[_e954];
            let _e3519 = dual[_e959];
            axis_a_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3499);
            axis_a_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3503);
            axis_a_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e3507);
            axis_b_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3511);
            axis_b_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3515);
            axis_b_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e3519);
            let _e3528 = axis_a_u002e_sroa_u002e_0_u002e_0_;
            let _e3530 = axis_a_u002e_sroa_u002e_6_u002e_0_;
            let _e3532 = axis_a_u002e_sroa_u002e_7_u002e_0_;
            let _e3534 = axis_b_u002e_sroa_u002e_0_u002e_0_;
            let _e3536 = axis_b_u002e_sroa_u002e_6_u002e_0_;
            let _e3538 = axis_b_u002e_sroa_u002e_7_u002e_0_;
            let _e3541 = dual[_e615];
            let _e3542 = bitcast<f32>(_e3541);
            let _e3545 = dual[_e620];
            let _e3546 = bitcast<f32>(_e3545);
            let _e3549 = dual[_e625];
            let _e3550 = bitcast<f32>(_e3549);
            let _e3553 = dual[_e630];
            let _e3554 = bitcast<f32>(_e3553);
            let _e3559 = (((_e3532 * _e3546) - (_e3530 * _e3550)) + (_e3528 * _e3554));
            let _e3564 = (((_e3528 * _e3550) - (_e3532 * _e3542)) + (_e3530 * _e3554));
            let _e3569 = (((_e3530 * _e3542) - (_e3528 * _e3546)) + (_e3532 * _e3554));
            let _e3590 = dual[_e700];
            let _e3591 = bitcast<f32>(_e3590);
            let _e3594 = dual[_e705];
            let _e3595 = bitcast<f32>(_e3594);
            let _e3598 = dual[_e710];
            let _e3599 = bitcast<f32>(_e3598);
            let _e3602 = dual[_e715];
            let _e3603 = bitcast<f32>(_e3602);
            let _e3608 = (((_e3538 * _e3595) - (_e3536 * _e3599)) + (_e3534 * _e3603));
            let _e3613 = (((_e3534 * _e3599) - (_e3538 * _e3591)) + (_e3536 * _e3603));
            let _e3618 = (((_e3536 * _e3591) - (_e3534 * _e3595)) + (_e3538 * _e3603));
            let _e3639 = dual[_e1088];
            let _e3640 = bitcast<f32>(_e3639);
            let _e3643 = dual[_e1090];
            let _e3644 = bitcast<f32>(_e3643);
            let _e3647 = dual[_e1092];
            let _e3648 = bitcast<f32>(_e3647);
            let _e3651 = dual[_e1094];
            let _e3652 = bitcast<f32>(_e3651);
            let _e3657 = (((_e3532 * _e3644) - (_e3530 * _e3648)) + (_e3528 * _e3652));
            let _e3662 = (((_e3528 * _e3648) - (_e3532 * _e3640)) + (_e3530 * _e3652));
            let _e3667 = (((_e3530 * _e3640) - (_e3528 * _e3644)) + (_e3532 * _e3652));
            let _e3673 = (_e3528 + (((_e3644 * _e3667) - (_e3648 * _e3662)) * 2f));
            let _e3679 = (_e3530 + (((_e3648 * _e3657) - (_e3640 * _e3667)) * 2f));
            let _e3685 = (_e3532 + (((_e3640 * _e3662) - (_e3644 * _e3657)) * 2f));
            let _e3688 = dual[_e1096];
            let _e3689 = bitcast<f32>(_e3688);
            let _e3692 = dual[_e1098];
            let _e3693 = bitcast<f32>(_e3692);
            let _e3696 = dual[_e1100];
            let _e3697 = bitcast<f32>(_e3696);
            let _e3700 = dual[_e1102];
            let _e3701 = bitcast<f32>(_e3700);
            let _e3706 = (((_e3538 * _e3693) - (_e3536 * _e3697)) + (_e3534 * _e3701));
            let _e3711 = (((_e3534 * _e3697) - (_e3538 * _e3689)) + (_e3536 * _e3701));
            let _e3716 = (((_e3536 * _e3689) - (_e3534 * _e3693)) + (_e3538 * _e3701));
            let _e3737 = (abs(_e3673) < 0.9f);
            let _e3740 = select(0f, 1f, _e3737);
            let _e3743 = select(1f, 0f, _e3737);
            let _e3747 = ((_e3679 * 0f) - (_e3685 * _e3743));
            let _e3751 = ((_e3685 * _e3740) - (_e3673 * 0f));
            let _e3754 = ((_e3673 * _e3743) - (_e3679 * _e3740));
            let _e3756 = length(vec3<f32>(_e3747, _e3751, _e3754));
            if (_e3756 > 0.000000001f) {
                t1_u002e_sroa_u002e_0_u002e_0_2 = (_e3747 / _e3756);
                t1_u002e_sroa_u002e_6_u002e_0_1 = (_e3751 / _e3756);
                t1_u002e_sroa_u002e_9_u002e_0_1 = (_e3754 / _e3756);
            } else {
                t1_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                t1_u002e_sroa_u002e_6_u002e_0_1 = 0f;
                t1_u002e_sroa_u002e_9_u002e_0_1 = 1f;
            }
            let _e3772 = t1_u002e_sroa_u002e_0_u002e_0_2;
            let _e3774 = t1_u002e_sroa_u002e_6_u002e_0_1;
            let _e3776 = t1_u002e_sroa_u002e_9_u002e_0_1;
            let _e3779 = ((_e3685 * _e3774) - (_e3679 * _e3776));
            let _e3782 = ((_e3673 * _e3776) - (_e3685 * _e3772));
            let _e3785 = ((_e3679 * _e3772) - (_e3673 * _e3774));
            let _e3787 = (_e14 + 23u);
            let _e3790 = storage_0_7_[_e3787];
            let _e3795 = storage_0_7_[(_e14 + 24u)];
            let _e3802 = (_e14 + 26u);
            let _e3805 = storage_0_7_[_e3802];
            let _e3810 = storage_0_7_[(_e14 + 27u)];
            let _e3816 = ((_e3528 + (((_e3546 * _e3569) - (_e3550 * _e3564)) * 2f)) - (_e3534 + (((_e3595 * _e3618) - (_e3599 * _e3613)) * 2f)));
            let _e3817 = ((_e3530 + (((_e3550 * _e3559) - (_e3542 * _e3569)) * 2f)) - (_e3536 + (((_e3599 * _e3608) - (_e3591 * _e3618)) * 2f)));
            let _e3818 = ((_e3532 + (((_e3542 * _e3564) - (_e3546 * _e3559)) * 2f)) - (_e3538 + (((_e3591 * _e3613) - (_e3595 * _e3608)) * 2f)));
            let _e3819 = (_e3673 - (_e3534 + (((_e3693 * _e3716) - (_e3697 * _e3711)) * 2f)));
            let _e3820 = (_e3679 - (_e3536 + (((_e3697 * _e3706) - (_e3689 * _e3716)) * 2f)));
            let _e3821 = (_e3685 - (_e3538 + (((_e3689 * _e3711) - (_e3693 * _e3706)) * 2f)));
            let _e3830 = (dot(vec3<f32>(_e3772, _e3774, _e3776), vec3<f32>(_e3816, _e3817, _e3818)) - (dot(vec3<f32>(_e3772, _e3774, _e3776), vec3<f32>(_e3819, _e3820, _e3821)) * 0.99f));
            if !((abs(_e3830) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_0_u002e_0_2 = _e3790;
                pen_u002e_sroa_u002e_0_u002e_0_2 = _e3805;
            } else {
                lam_u002e_sroa_u002e_0_u002e_0_2 = ((_e3830 * _e3805) + _e3790);
                pen_u002e_sroa_u002e_0_u002e_0_2 = min((_e3805 + (abs(_e3830) * 100f)), 10000000000f);
            }
            let _e3848 = lam_u002e_sroa_u002e_0_u002e_0_2;
            let _e3850 = pen_u002e_sroa_u002e_0_u002e_0_2;
            storage_0_7_[_e3787] = _e3848;
            storage_0_7_[_e3802] = _e3850;
            let _e3863 = (dot(vec3<f32>(_e3779, _e3782, _e3785), vec3<f32>(_e3816, _e3817, _e3818)) - (dot(vec3<f32>(_e3779, _e3782, _e3785), vec3<f32>(_e3819, _e3820, _e3821)) * 0.99f));
            if !((abs(_e3863) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_6_u002e_0_1 = _e3795;
                pen_u002e_sroa_u002e_6_u002e_0_1 = _e3810;
            } else {
                lam_u002e_sroa_u002e_6_u002e_0_1 = ((_e3863 * _e3810) + _e3795);
                pen_u002e_sroa_u002e_6_u002e_0_1 = min((_e3810 + (abs(_e3863) * 100f)), 10000000000f);
            }
            let _e3881 = lam_u002e_sroa_u002e_6_u002e_0_1;
            let _e3883 = pen_u002e_sroa_u002e_6_u002e_0_1;
            storage_0_7_[(_e14 + 24u)] = _e3881;
            storage_0_7_[(_e14 + 27u)] = _e3883;
        }
        default: {
        }
    }
    let _e3894 = dual[_e895];
    let _e3898 = dual[_e900];
    if !((bitcast<f32>(_e3894) <= bitcast<f32>(_e3898))) {
    } else {
        let _e3904 = dual[_e856];
        switch _e3904 {
            case 2u: {
                let _e3907 = dual[_e615];
                let _e3908 = bitcast<f32>(_e3907);
                let _e3911 = dual[_e620];
                let _e3912 = bitcast<f32>(_e3911);
                let _e3915 = dual[_e625];
                let _e3916 = bitcast<f32>(_e3915);
                let _e3919 = dual[_e630];
                let _e3920 = bitcast<f32>(_e3919);
                let _e3923 = dual[_e700];
                let _e3924 = bitcast<f32>(_e3923);
                let _e3927 = dual[_e705];
                let _e3928 = bitcast<f32>(_e3927);
                let _e3931 = dual[_e710];
                let _e3932 = bitcast<f32>(_e3931);
                let _e3935 = dual[_e715];
                let _e3936 = bitcast<f32>(_e3935);
                let _e3939 = dual[_e860];
                let _e3940 = bitcast<f32>(_e3939);
                let _e3943 = dual[_e865];
                let _e3944 = bitcast<f32>(_e3943);
                let _e3947 = dual[_e870];
                let _e3948 = bitcast<f32>(_e3947);
                let _e3982 = (atan2(dot(vec3<f32>(((_e3916 * _e3928) + (((_e3920 * _e3924) - (_e3908 * _e3936)) - (_e3912 * _e3932))), ((((_e3920 * _e3928) + (_e3908 * _e3932)) - (_e3912 * _e3936)) - (_e3916 * _e3924)), (((_e3912 * _e3924) + ((_e3920 * _e3932) - (_e3908 * _e3928))) - (_e3916 * _e3936))), vec3<f32>(_e3940, _e3944, _e3948)), ((_e3916 * _e3932) + ((_e3912 * _e3928) + ((_e3908 * _e3924) + (_e3920 * _e3936))))) * 2f);
                let _e3993 = dual[_e890];
                let _e3994 = bitcast<f32>(_e3993);
                let _e3995 = ((_e3982 - (floor(((_e3982 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e3994);
                let _e4003 = (_e3995 - (floor(((_e3995 + 3.1415927f) / 6.2831855f)) * 6.2831855f));
                let _e4006 = dual[_e895];
                let _e4007 = bitcast<f32>(_e4006);
                let _e4010 = dual[_e900];
                let _e4011 = bitcast<f32>(_e4010);
                let _e4014 = dual[_e905];
                let _e4015 = bitcast<f32>(_e4014);
                let _e4019 = !((_e4003 <= (_e4007 + 0.005f)));
                let _e4023 = !((_e4003 >= (_e4011 + -0.005f)));
                if (_e4019 & _e4023) {
                    if (_e4015 < 0f) {
                        state_u002e_sroa_u002e_0_u002e_0_2 = 1u;
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_2 = select(0u, 2u, (_e4015 > 0f));
                    }
                } else {
                    state_u002e_sroa_u002e_0_u002e_0_2 = select(1u, select(2u, 0u, _e4023), _e4019);
                }
                let _e4042 = state_u002e_sroa_u002e_0_u002e_0_2;
                if (_e4042 == 0u) {
                    storage_0_7_[_e418] = 0f;
                } else {
                    let _e4049 = (_e4042 == 1u);
                    let _e4052 = dual[_e1088];
                    let _e4053 = bitcast<f32>(_e4052);
                    let _e4056 = dual[_e1090];
                    let _e4057 = bitcast<f32>(_e4056);
                    let _e4060 = dual[_e1092];
                    let _e4061 = bitcast<f32>(_e4060);
                    let _e4064 = dual[_e1094];
                    let _e4065 = bitcast<f32>(_e4064);
                    let _e4068 = dual[_e1096];
                    let _e4069 = bitcast<f32>(_e4068);
                    let _e4072 = dual[_e1098];
                    let _e4073 = bitcast<f32>(_e4072);
                    let _e4076 = dual[_e1100];
                    let _e4077 = bitcast<f32>(_e4076);
                    let _e4080 = dual[_e1102];
                    let _e4081 = bitcast<f32>(_e4080);
                    let _e4115 = (atan2(dot(vec3<f32>(((_e4061 * _e4073) + (((_e4065 * _e4069) - (_e4053 * _e4081)) - (_e4057 * _e4077))), ((((_e4065 * _e4073) + (_e4053 * _e4077)) - (_e4057 * _e4081)) - (_e4061 * _e4069)), (((_e4057 * _e4069) + ((_e4065 * _e4077) - (_e4053 * _e4073))) - (_e4061 * _e4081))), vec3<f32>(_e3940, _e3944, _e3948)), ((_e4061 * _e4077) + ((_e4057 * _e4073) + ((_e4053 * _e4069) + (_e4065 * _e4081))))) * 2f);
                    let _e4124 = ((_e4115 - (floor(((_e4115 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e3994);
                    let _e4133 = select(_e4011, _e4007, _e4049);
                    let _e4134 = ((_e4124 - (floor(((_e4124 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e4133);
                    if _e4049 {
                        violation_u002e_sroa_u002e_0_u002e_0_2 = min(_e4134, 0f);
                    } else {
                        violation_u002e_sroa_u002e_0_u002e_0_2 = max(_e4134, 0f);
                    }
                    let _e4142 = violation_u002e_sroa_u002e_0_u002e_0_2;
                    let _e4146 = ((_e4003 - _e4133) - (_e4142 * 0.99f));
                    if !((abs(_e4146) >= 0.0000001f)) {
                    } else {
                        let _e4152 = (_e14 + 28u);
                        let _e4155 = storage_0_7_[_e4152];
                        let _e4157 = (_e4015 + (_e4146 * _e4155));
                        if _e4049 {
                            dual_u002e_sroa_u002e_0_u002e_0_ = min(_e4157, 0f);
                        } else {
                            dual_u002e_sroa_u002e_0_u002e_0_ = max(_e4157, 0f);
                        }
                        let _e4165 = dual_u002e_sroa_u002e_0_u002e_0_;
                        storage_0_7_[_e418] = _e4165;
                        storage_0_7_[_e4152] = min((_e4155 + (abs(_e4146) * 100f)), 10000f);
                    }
                }
            }
            case 3u: {
                let _e4178 = dual[_e615];
                let _e4179 = bitcast<f32>(_e4178);
                let _e4182 = dual[_e620];
                let _e4183 = bitcast<f32>(_e4182);
                let _e4186 = dual[_e625];
                let _e4187 = bitcast<f32>(_e4186);
                let _e4190 = dual[_e630];
                let _e4191 = bitcast<f32>(_e4190);
                let _e4194 = dual[_e860];
                let _e4195 = bitcast<f32>(_e4194);
                let _e4198 = dual[_e865];
                let _e4199 = bitcast<f32>(_e4198);
                let _e4202 = dual[_e870];
                let _e4203 = bitcast<f32>(_e4202);
                let _e4208 = ((_e4191 * _e4195) + ((_e4183 * _e4203) - (_e4187 * _e4199)));
                let _e4213 = ((_e4191 * _e4199) + ((_e4187 * _e4195) - (_e4179 * _e4203)));
                let _e4218 = (((_e4179 * _e4199) - (_e4183 * _e4195)) + (_e4191 * _e4203));
                let _e4224 = (_e4195 + (((_e4183 * _e4218) - (_e4187 * _e4213)) * 2f));
                let _e4230 = (_e4199 + (((_e4187 * _e4208) - (_e4179 * _e4218)) * 2f));
                let _e4236 = (_e4203 + (((_e4179 * _e4213) - (_e4183 * _e4208)) * 2f));
                let _e4238 = length(vec3<f32>(_e4224, _e4230, _e4236));
                if (_e4238 > 0.000000001f) {
                    wa_u002e_sroa_u002e_0_u002e_0_ = (_e4224 / _e4238);
                    wa_u002e_sroa_u002e_6_u002e_0_ = (_e4230 / _e4238);
                    wa_u002e_sroa_u002e_8_u002e_0_ = (_e4236 / _e4238);
                } else {
                    wa_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    wa_u002e_sroa_u002e_6_u002e_0_ = 0f;
                    wa_u002e_sroa_u002e_8_u002e_0_ = 1f;
                }
                let _e4254 = wa_u002e_sroa_u002e_0_u002e_0_;
                let _e4256 = wa_u002e_sroa_u002e_6_u002e_0_;
                let _e4258 = wa_u002e_sroa_u002e_8_u002e_0_;
                let _e4261 = dual[_e615];
                let _e4262 = bitcast<f32>(_e4261);
                let _e4265 = dual[_e620];
                let _e4266 = bitcast<f32>(_e4265);
                let _e4269 = dual[_e625];
                let _e4270 = bitcast<f32>(_e4269);
                let _e4273 = dual[_e630];
                let _e4274 = bitcast<f32>(_e4273);
                let _e4277 = dual[_e793];
                let _e4278 = bitcast<f32>(_e4277);
                let _e4281 = dual[_e798];
                let _e4282 = bitcast<f32>(_e4281);
                let _e4285 = dual[_e803];
                let _e4286 = bitcast<f32>(_e4285);
                let _e4291 = ((_e4274 * _e4278) + ((_e4266 * _e4286) - (_e4270 * _e4282)));
                let _e4296 = ((_e4274 * _e4282) + ((_e4270 * _e4278) - (_e4262 * _e4286)));
                let _e4301 = (((_e4262 * _e4282) - (_e4266 * _e4278)) + (_e4274 * _e4286));
                let _e4322 = dual[_e700];
                let _e4323 = bitcast<f32>(_e4322);
                let _e4326 = dual[_e705];
                let _e4327 = bitcast<f32>(_e4326);
                let _e4330 = dual[_e710];
                let _e4331 = bitcast<f32>(_e4330);
                let _e4334 = dual[_e715];
                let _e4335 = bitcast<f32>(_e4334);
                let _e4338 = dual[_e808];
                let _e4339 = bitcast<f32>(_e4338);
                let _e4342 = dual[_e813];
                let _e4343 = bitcast<f32>(_e4342);
                let _e4346 = dual[_e818];
                let _e4347 = bitcast<f32>(_e4346);
                let _e4352 = ((_e4335 * _e4339) + ((_e4327 * _e4347) - (_e4331 * _e4343)));
                let _e4357 = ((_e4335 * _e4343) + ((_e4331 * _e4339) - (_e4323 * _e4347)));
                let _e4362 = (((_e4323 * _e4343) - (_e4327 * _e4339)) + (_e4335 * _e4347));
                let _e4385 = dual[(0u + 35u)];
                let _e4392 = dual[(0u + 18u)];
                let _e4400 = dual[(0u + 36u)];
                let _e4407 = dual[(0u + 19u)];
                let _e4415 = dual[(0u + 37u)];
                let _e4422 = dual[(0u + 20u)];
                let _e4431 = dual[_e890];
                let _e4432 = bitcast<f32>(_e4431);
                let _e4433 = (dot(vec3<f32>(_e4254, _e4256, _e4258), vec3<f32>((((bitcast<f32>(_e4385) + (_e4339 + (((_e4327 * _e4362) - (_e4331 * _e4357)) * 2f))) - bitcast<f32>(_e4392)) - (_e4278 + (((_e4266 * _e4301) - (_e4270 * _e4296)) * 2f))), (((bitcast<f32>(_e4400) + (_e4343 + (((_e4331 * _e4352) - (_e4323 * _e4362)) * 2f))) - bitcast<f32>(_e4407)) - (_e4282 + (((_e4270 * _e4291) - (_e4262 * _e4301)) * 2f))), (((bitcast<f32>(_e4415) + (_e4347 + (((_e4323 * _e4357) - (_e4327 * _e4352)) * 2f))) - bitcast<f32>(_e4422)) - (_e4286 + (((_e4262 * _e4296) - (_e4266 * _e4291)) * 2f))))) - _e4432);
                let _e4436 = dual[_e895];
                let _e4437 = bitcast<f32>(_e4436);
                let _e4440 = dual[_e900];
                let _e4441 = bitcast<f32>(_e4440);
                let _e4444 = dual[_e905];
                let _e4445 = bitcast<f32>(_e4444);
                let _e4449 = !((_e4433 <= (_e4437 + 0.002f)));
                let _e4453 = !((_e4433 >= (_e4441 + -0.002f)));
                if (_e4449 & _e4453) {
                    if (_e4445 < 0f) {
                        state_u002e_sroa_u002e_0_u002e_0_ = 1u;
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_ = select(0u, 2u, (_e4445 > 0f));
                    }
                } else {
                    state_u002e_sroa_u002e_0_u002e_0_ = select(1u, select(2u, 0u, _e4453), _e4449);
                }
                let _e4472 = state_u002e_sroa_u002e_0_u002e_0_;
                if (_e4472 == 0u) {
                    storage_0_7_[_e418] = 0f;
                } else {
                    let _e4479 = (_e4472 == 1u);
                    let _e4482 = dual[_e1088];
                    let _e4483 = bitcast<f32>(_e4482);
                    let _e4486 = dual[_e1090];
                    let _e4487 = bitcast<f32>(_e4486);
                    let _e4490 = dual[_e1092];
                    let _e4491 = bitcast<f32>(_e4490);
                    let _e4494 = dual[_e1094];
                    let _e4495 = bitcast<f32>(_e4494);
                    let _e4498 = dual[_e860];
                    let _e4499 = bitcast<f32>(_e4498);
                    let _e4502 = dual[_e865];
                    let _e4503 = bitcast<f32>(_e4502);
                    let _e4506 = dual[_e870];
                    let _e4507 = bitcast<f32>(_e4506);
                    let _e4512 = ((_e4495 * _e4499) + ((_e4487 * _e4507) - (_e4491 * _e4503)));
                    let _e4517 = ((_e4495 * _e4503) + ((_e4491 * _e4499) - (_e4483 * _e4507)));
                    let _e4522 = (((_e4483 * _e4503) - (_e4487 * _e4499)) + (_e4495 * _e4507));
                    let _e4528 = (_e4499 + (((_e4487 * _e4522) - (_e4491 * _e4517)) * 2f));
                    let _e4534 = (_e4503 + (((_e4491 * _e4512) - (_e4483 * _e4522)) * 2f));
                    let _e4540 = (_e4507 + (((_e4483 * _e4517) - (_e4487 * _e4512)) * 2f));
                    let _e4542 = length(vec3<f32>(_e4528, _e4534, _e4540));
                    if (_e4542 > 0.000000001f) {
                        axis0_u002e_sroa_u002e_0_u002e_0_1 = (_e4528 / _e4542);
                        axis0_u002e_sroa_u002e_5_u002e_0_1 = (_e4534 / _e4542);
                        axis0_u002e_sroa_u002e_7_u002e_0_1 = (_e4540 / _e4542);
                    } else {
                        axis0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        axis0_u002e_sroa_u002e_5_u002e_0_1 = 0f;
                        axis0_u002e_sroa_u002e_7_u002e_0_1 = 1f;
                    }
                    let _e4558 = axis0_u002e_sroa_u002e_0_u002e_0_1;
                    let _e4560 = axis0_u002e_sroa_u002e_5_u002e_0_1;
                    let _e4562 = axis0_u002e_sroa_u002e_7_u002e_0_1;
                    let _e4565 = dual[_e1088];
                    let _e4566 = bitcast<f32>(_e4565);
                    let _e4569 = dual[_e1090];
                    let _e4570 = bitcast<f32>(_e4569);
                    let _e4573 = dual[_e1092];
                    let _e4574 = bitcast<f32>(_e4573);
                    let _e4577 = dual[_e1094];
                    let _e4578 = bitcast<f32>(_e4577);
                    let _e4583 = (((_e4286 * _e4570) - (_e4282 * _e4574)) + (_e4278 * _e4578));
                    let _e4588 = (((_e4278 * _e4574) - (_e4286 * _e4566)) + (_e4282 * _e4578));
                    let _e4593 = (((_e4282 * _e4566) - (_e4278 * _e4570)) + (_e4286 * _e4578));
                    let _e4614 = dual[_e1096];
                    let _e4615 = bitcast<f32>(_e4614);
                    let _e4618 = dual[_e1098];
                    let _e4619 = bitcast<f32>(_e4618);
                    let _e4622 = dual[_e1100];
                    let _e4623 = bitcast<f32>(_e4622);
                    let _e4626 = dual[_e1102];
                    let _e4627 = bitcast<f32>(_e4626);
                    let _e4632 = (((_e4347 * _e4619) - (_e4343 * _e4623)) + (_e4339 * _e4627));
                    let _e4637 = (((_e4339 * _e4623) - (_e4347 * _e4615)) + (_e4343 * _e4627));
                    let _e4642 = (((_e4343 * _e4615) - (_e4339 * _e4619)) + (_e4347 * _e4627));
                    let _e4665 = dual[(0u + 38u)];
                    let _e4672 = dual[(0u + 21u)];
                    let _e4680 = dual[(0u + 39u)];
                    let _e4687 = dual[(0u + 22u)];
                    let _e4695 = dual[(0u + 40u)];
                    let _e4702 = dual[(0u + 23u)];
                    let _e4710 = select(_e4441, _e4437, _e4479);
                    let _e4711 = ((dot(vec3<f32>(_e4558, _e4560, _e4562), vec3<f32>((((bitcast<f32>(_e4665) + (_e4339 + (((_e4619 * _e4642) - (_e4623 * _e4637)) * 2f))) - bitcast<f32>(_e4672)) - (_e4278 + (((_e4570 * _e4593) - (_e4574 * _e4588)) * 2f))), (((bitcast<f32>(_e4680) + (_e4343 + (((_e4623 * _e4632) - (_e4615 * _e4642)) * 2f))) - bitcast<f32>(_e4687)) - (_e4282 + (((_e4574 * _e4583) - (_e4566 * _e4593)) * 2f))), (((bitcast<f32>(_e4695) + (_e4347 + (((_e4615 * _e4637) - (_e4619 * _e4632)) * 2f))) - bitcast<f32>(_e4702)) - (_e4286 + (((_e4566 * _e4588) - (_e4570 * _e4583)) * 2f))))) - _e4432) - _e4710);
                    if _e4479 {
                        violation_u002e_sroa_u002e_0_u002e_0_ = min(_e4711, 0f);
                    } else {
                        violation_u002e_sroa_u002e_0_u002e_0_ = max(_e4711, 0f);
                    }
                    let _e4719 = violation_u002e_sroa_u002e_0_u002e_0_;
                    let _e4723 = ((_e4433 - _e4710) - (_e4719 * 0.99f));
                    if !((abs(_e4723) >= 0.0000001f)) {
                    } else {
                        let _e4729 = (_e14 + 22u);
                        let _e4732 = storage_0_7_[_e4729];
                        let _e4734 = (_e4445 + (_e4723 * _e4732));
                        if _e4479 {
                            dual2_u002e_sroa_u002e_0_u002e_0_ = min(_e4734, 0f);
                        } else {
                            dual2_u002e_sroa_u002e_0_u002e_0_ = max(_e4734, 0f);
                        }
                        let _e4742 = dual2_u002e_sroa_u002e_0_u002e_0_;
                        storage_0_7_[_e418] = _e4742;
                        storage_0_7_[_e4729] = min((_e4732 + (abs(_e4723) * 10000f)), 10000f);
                    }
                }
            }
            default: {
            }
        }
    }
    let _e4755 = dual[_e856];
    if (_e4755 == 9u) {
    } else {
        return;
    }
    let _e4760 = storage_0_7_[_e1466];
    let _e4763 = storage_0_7_[_e1471];
    let _e4766 = storage_0_7_[_e1476];
    lam[0u] = bitcast<u32>(_e4760);
    lam[(0u + 1u)] = bitcast<u32>(_e4763);
    lam[(0u + 2u)] = bitcast<u32>(_e4766);
    let _e4782 = storage_0_7_[_e1494];
    let _e4785 = storage_0_7_[_e1499];
    let _e4788 = storage_0_7_[_e1504];
    pen[0u] = bitcast<u32>(_e4782);
    pen[(0u + 1u)] = bitcast<u32>(_e4785);
    pen[(0u + 2u)] = bitcast<u32>(_e4788);
    let _e4810 = dual[(0u + 35u)];
    let _e4816 = dual[(0u + 18u)];
    let _e4822 = dual[(0u + 36u)];
    let _e4828 = dual[(0u + 19u)];
    let _e4834 = dual[(0u + 37u)];
    let _e4840 = dual[(0u + 20u)];
    let _e4846 = dual[(0u + 38u)];
    let _e4852 = dual[(0u + 21u)];
    let _e4858 = dual[(0u + 39u)];
    let _e4864 = dual[(0u + 22u)];
    let _e4870 = dual[(0u + 40u)];
    let _e4876 = dual[(0u + 23u)];
    sroa_u002e_0_u002e_0_ = 0u;
    loop {
        let _e4881 = sroa_u002e_0_u002e_0_;
        e[0u] = 0u;
        e[(0u + 1u)] = 0u;
        e[(0u + 2u)] = 0u;
        e[(0u + _e4881)] = bitcast<u32>(1f);
        let _e4900 = dual[_e615];
        let _e4901 = bitcast<f32>(_e4900);
        let _e4904 = dual[_e620];
        let _e4905 = bitcast<f32>(_e4904);
        let _e4908 = dual[_e625];
        let _e4909 = bitcast<f32>(_e4908);
        let _e4912 = dual[_e630];
        let _e4913 = bitcast<f32>(_e4912);
        let _e4916 = e[0u];
        let _e4917 = bitcast<f32>(_e4916);
        let _e4920 = e[(0u + 1u)];
        let _e4921 = bitcast<f32>(_e4920);
        let _e4924 = e[(0u + 2u)];
        let _e4925 = bitcast<f32>(_e4924);
        let _e4930 = ((_e4913 * _e4917) + ((_e4905 * _e4925) - (_e4909 * _e4921)));
        let _e4935 = ((_e4913 * _e4921) + ((_e4909 * _e4917) - (_e4901 * _e4925)));
        let _e4940 = (((_e4901 * _e4921) - (_e4905 * _e4917)) + (_e4913 * _e4925));
        let _e4946 = (_e4917 + (((_e4905 * _e4940) - (_e4909 * _e4935)) * 2f));
        let _e4952 = (_e4921 + (((_e4909 * _e4930) - (_e4901 * _e4940)) * 2f));
        let _e4958 = (_e4925 + (((_e4901 * _e4935) - (_e4905 * _e4930)) * 2f));
        let _e4960 = length(vec3<f32>(_e4946, _e4952, _e4958));
        if (_e4960 > 0.000000001f) {
            dir_u002e_sroa_u002e_0_u002e_0_ = (_e4946 / _e4960);
            dir_u002e_sroa_u002e_5_u002e_0_ = (_e4952 / _e4960);
            dir_u002e_sroa_u002e_7_u002e_0_ = (_e4958 / _e4960);
        } else {
            dir_u002e_sroa_u002e_0_u002e_0_ = _e4917;
            dir_u002e_sroa_u002e_5_u002e_0_ = _e4921;
            dir_u002e_sroa_u002e_7_u002e_0_ = _e4925;
        }
        let _e4973 = dir_u002e_sroa_u002e_0_u002e_0_;
        let _e4975 = dir_u002e_sroa_u002e_5_u002e_0_;
        let _e4977 = dir_u002e_sroa_u002e_7_u002e_0_;
        let _e4980 = dual[_e793];
        let _e4981 = bitcast<f32>(_e4980);
        let _e4984 = dual[_e798];
        let _e4985 = bitcast<f32>(_e4984);
        let _e4988 = dual[_e803];
        let _e4989 = bitcast<f32>(_e4988);
        let _e4994 = ((_e4913 * _e4981) + ((_e4905 * _e4989) - (_e4909 * _e4985)));
        let _e4999 = ((_e4913 * _e4985) + ((_e4909 * _e4981) - (_e4901 * _e4989)));
        let _e5004 = (((_e4901 * _e4985) - (_e4905 * _e4981)) + (_e4913 * _e4989));
        let _e5025 = dual[_e700];
        let _e5026 = bitcast<f32>(_e5025);
        let _e5029 = dual[_e705];
        let _e5030 = bitcast<f32>(_e5029);
        let _e5033 = dual[_e710];
        let _e5034 = bitcast<f32>(_e5033);
        let _e5037 = dual[_e715];
        let _e5038 = bitcast<f32>(_e5037);
        let _e5041 = dual[_e808];
        let _e5042 = bitcast<f32>(_e5041);
        let _e5045 = dual[_e813];
        let _e5046 = bitcast<f32>(_e5045);
        let _e5049 = dual[_e818];
        let _e5050 = bitcast<f32>(_e5049);
        let _e5055 = ((_e5038 * _e5042) + ((_e5030 * _e5050) - (_e5034 * _e5046)));
        let _e5060 = ((_e5038 * _e5046) + ((_e5034 * _e5042) - (_e5026 * _e5050)));
        let _e5065 = (((_e5026 * _e5046) - (_e5030 * _e5042)) + (_e5038 * _e5050));
        let _e5086 = dual[_e823];
        let _e5087 = bitcast<f32>(_e5086);
        let _e5090 = dual[_e828];
        let _e5091 = bitcast<f32>(_e5090);
        let _e5094 = dual[_e833];
        let _e5095 = bitcast<f32>(_e5094);
        let _e5100 = ((_e4913 * _e5087) + ((_e4905 * _e5095) - (_e4909 * _e5091)));
        let _e5105 = ((_e4913 * _e5091) + ((_e4909 * _e5087) - (_e4901 * _e5095)));
        let _e5110 = (((_e4901 * _e5091) - (_e4905 * _e5087)) + (_e4913 * _e5095));
        let _e5143 = dot(vec3<f32>(_e4973, _e4975, _e4977), vec3<f32>(((((bitcast<f32>(_e4810) + (_e5042 + (((_e5030 * _e5065) - (_e5034 * _e5060)) * 2f))) - bitcast<f32>(_e4816)) - (_e4981 + (((_e4905 * _e5004) - (_e4909 * _e4999)) * 2f))) - (_e5087 + (((_e4905 * _e5110) - (_e4909 * _e5105)) * 2f))), ((((bitcast<f32>(_e4822) + (_e5046 + (((_e5034 * _e5055) - (_e5026 * _e5065)) * 2f))) - bitcast<f32>(_e4828)) - (_e4985 + (((_e4909 * _e4994) - (_e4901 * _e5004)) * 2f))) - (_e5091 + (((_e4909 * _e5100) - (_e4901 * _e5110)) * 2f))), (((((_e5050 + (((_e5026 * _e5060) - (_e5030 * _e5055)) * 2f)) + bitcast<f32>(_e4834)) - bitcast<f32>(_e4840)) - (_e4989 + (((_e4901 * _e4999) - (_e4905 * _e4994)) * 2f))) - (_e5095 + (((_e4901 * _e5105) - (_e4905 * _e5100)) * 2f)))));
        let _e5147 = dual[(_e974 + _e4881)];
        switch _e5147 {
            case 1u: {
                if !((abs(_e5143) >= 0.0000001f)) {
                } else {
                    let _e5152 = (0u + _e4881);
                    let _e5155 = pen[_e5152];
                    let _e5156 = bitcast<f32>(_e5155);
                    let _e5158 = (0u + _e4881);
                    let _e5161 = lam[_e5158];
                    let _e5163 = (bitcast<f32>(_e5161) + (_e5143 * _e5156));
                    lam[_e5158] = bitcast<u32>(_e5163);
                    let _e5172 = min((_e5156 + (abs(_e5143) * 10000f)), 10000000000f);
                    pen[_e5152] = bitcast<u32>(_e5172);
                    storage_0_7_[(_e4881 + _e1466)] = _e5163;
                    _8_u002e_sink = _e1494;
                    u002e_sink2_ = _e5172;
                    let _e5182 = _8_u002e_sink;
                    let _e5184 = u002e_sink2_;
                    storage_0_7_[(_e4881 + _e5182)] = _e5184;
                }
            }
            case 2u: {
                let _e5188 = (_e986 + _e4881);
                let _e5191 = dual[_e5188];
                let _e5193 = (_e1001 + _e4881);
                let _e5196 = dual[_e5193];
                let _e5201 = dual[(_e1058 + _e4881)];
                let _e5202 = bitcast<f32>(_e5201);
                let _e5206 = !((_e5143 <= (bitcast<f32>(_e5191) + 0.002f)));
                let _e5210 = !((_e5143 >= (bitcast<f32>(_e5196) + -0.002f)));
                if (_e5206 & _e5210) {
                    if (_e5202 < 0f) {
                        state_u002e_sroa_u002e_0_u002e_0_1 = 1u;
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_1 = select(0u, 2u, (_e5202 > 0f));
                    }
                } else {
                    state_u002e_sroa_u002e_0_u002e_0_1 = select(1u, select(2u, 0u, _e5210), _e5206);
                }
                let _e5229 = state_u002e_sroa_u002e_0_u002e_0_1;
                if (_e5229 == 0u) {
                    _8_u002e_sink = _e585;
                    u002e_sink2_ = 0f;
                    let _e5236 = _8_u002e_sink;
                    let _e5238 = u002e_sink2_;
                    storage_0_7_[(_e4881 + _e5236)] = _e5238;
                } else {
                    let _e5243 = (_e5229 == 1u);
                    let _e5246 = dual[_e1088];
                    let _e5247 = bitcast<f32>(_e5246);
                    let _e5250 = dual[_e1090];
                    let _e5251 = bitcast<f32>(_e5250);
                    let _e5254 = dual[_e1092];
                    let _e5255 = bitcast<f32>(_e5254);
                    let _e5258 = dual[_e1094];
                    let _e5259 = bitcast<f32>(_e5258);
                    let _e5264 = (((_e4925 * _e5251) - (_e4921 * _e5255)) + (_e4917 * _e5259));
                    let _e5269 = (((_e4917 * _e5255) - (_e4925 * _e5247)) + (_e4921 * _e5259));
                    let _e5274 = (((_e4921 * _e5247) - (_e4917 * _e5251)) + (_e4925 * _e5259));
                    let _e5280 = (_e4917 + (((_e5251 * _e5274) - (_e5255 * _e5269)) * 2f));
                    let _e5286 = (_e4921 + (((_e5255 * _e5264) - (_e5247 * _e5274)) * 2f));
                    let _e5292 = (_e4925 + (((_e5247 * _e5269) - (_e5251 * _e5264)) * 2f));
                    let _e5294 = length(vec3<f32>(_e5280, _e5286, _e5292));
                    if (_e5294 > 0.000000001f) {
                        axis0_u002e_sroa_u002e_0_u002e_0_ = (_e5280 / _e5294);
                        axis0_u002e_sroa_u002e_5_u002e_0_ = (_e5286 / _e5294);
                        axis0_u002e_sroa_u002e_7_u002e_0_ = (_e5292 / _e5294);
                    } else {
                        axis0_u002e_sroa_u002e_0_u002e_0_ = _e4917;
                        axis0_u002e_sroa_u002e_5_u002e_0_ = _e4921;
                        axis0_u002e_sroa_u002e_7_u002e_0_ = _e4925;
                    }
                    let _e5307 = axis0_u002e_sroa_u002e_0_u002e_0_;
                    let _e5309 = axis0_u002e_sroa_u002e_5_u002e_0_;
                    let _e5311 = axis0_u002e_sroa_u002e_7_u002e_0_;
                    let _e5316 = (((_e4989 * _e5251) - (_e4985 * _e5255)) + (_e4981 * _e5259));
                    let _e5321 = (((_e4981 * _e5255) - (_e4989 * _e5247)) + (_e4985 * _e5259));
                    let _e5326 = (((_e4985 * _e5247) - (_e4981 * _e5251)) + (_e4989 * _e5259));
                    let _e5347 = dual[_e1096];
                    let _e5348 = bitcast<f32>(_e5347);
                    let _e5351 = dual[_e1098];
                    let _e5352 = bitcast<f32>(_e5351);
                    let _e5355 = dual[_e1100];
                    let _e5356 = bitcast<f32>(_e5355);
                    let _e5359 = dual[_e1102];
                    let _e5360 = bitcast<f32>(_e5359);
                    let _e5365 = (((_e5050 * _e5352) - (_e5046 * _e5356)) + (_e5042 * _e5360));
                    let _e5370 = (((_e5042 * _e5356) - (_e5050 * _e5348)) + (_e5046 * _e5360));
                    let _e5375 = (((_e5046 * _e5348) - (_e5042 * _e5352)) + (_e5050 * _e5360));
                    let _e5398 = (((_e5095 * _e5251) - (_e5091 * _e5255)) + (_e5087 * _e5259));
                    let _e5403 = (((_e5087 * _e5255) - (_e5095 * _e5247)) + (_e5091 * _e5259));
                    let _e5408 = (((_e5091 * _e5247) - (_e5087 * _e5251)) + (_e5095 * _e5259));
                    let _e5445 = dual[select(_e5193, _e5188, _e5243)];
                    let _e5446 = bitcast<f32>(_e5445);
                    let _e5447 = (dot(vec3<f32>(_e5307, _e5309, _e5311), vec3<f32>(((((bitcast<f32>(_e4846) + (_e5042 + (((_e5352 * _e5375) - (_e5356 * _e5370)) * 2f))) - bitcast<f32>(_e4852)) - (_e4981 + (((_e5251 * _e5326) - (_e5255 * _e5321)) * 2f))) - (_e5087 + (((_e5251 * _e5408) - (_e5255 * _e5403)) * 2f))), ((((bitcast<f32>(_e4858) + (_e5046 + (((_e5356 * _e5365) - (_e5348 * _e5375)) * 2f))) - bitcast<f32>(_e4864)) - (_e4985 + (((_e5255 * _e5316) - (_e5247 * _e5326)) * 2f))) - (_e5091 + (((_e5255 * _e5398) - (_e5247 * _e5408)) * 2f))), ((((bitcast<f32>(_e4870) + (_e5050 + (((_e5348 * _e5370) - (_e5352 * _e5365)) * 2f))) - bitcast<f32>(_e4876)) - (_e4989 + (((_e5247 * _e5321) - (_e5251 * _e5316)) * 2f))) - (_e5095 + (((_e5247 * _e5403) - (_e5251 * _e5398)) * 2f))))) - _e5446);
                    if _e5243 {
                        violation_u002e_sroa_u002e_0_u002e_0_1 = min(_e5447, 0f);
                    } else {
                        violation_u002e_sroa_u002e_0_u002e_0_1 = max(_e5447, 0f);
                    }
                    let _e5455 = violation_u002e_sroa_u002e_0_u002e_0_1;
                    let _e5459 = ((_e5143 - _e5446) - (_e5455 * 0.99f));
                    if !((abs(_e5459) >= 0.0000001f)) {
                    } else {
                        let _e5464 = (0u + _e4881);
                        let _e5467 = pen[_e5464];
                        let _e5468 = bitcast<f32>(_e5467);
                        let _e5470 = (_e5202 + (_e5459 * _e5468));
                        if _e5243 {
                            dual_u002e_sroa_u002e_0_u002e_0_1 = min(_e5470, 0f);
                        } else {
                            dual_u002e_sroa_u002e_0_u002e_0_1 = max(_e5470, 0f);
                        }
                        let _e5478 = dual_u002e_sroa_u002e_0_u002e_0_1;
                        storage_0_7_[(_e4881 + _e585)] = _e5478;
                        let _e5487 = min((_e5468 + (abs(_e5459) * 10000f)), 10000f);
                        pen[_e5464] = bitcast<u32>(_e5487);
                        _8_u002e_sink = _e1494;
                        u002e_sink2_ = _e5487;
                        let _e5494 = _8_u002e_sink;
                        let _e5496 = u002e_sink2_;
                        storage_0_7_[(_e4881 + _e5494)] = _e5496;
                    }
                }
            }
            default: {
            }
        }
        let _e5501 = (_e4881 + 1u);
        if (_e5501 == 3u) {
            break;
        } else {
            sroa_u002e_0_u002e_0_ = _e5501;
            continue;
        }
    }
    let _e5506 = (_e14 + 23u);
    let _e5509 = storage_0_7_[_e5506];
    let _e5514 = storage_0_7_[(_e14 + 24u)];
    let _e5519 = storage_0_7_[(_e14 + 25u)];
    lam_a[0u] = bitcast<u32>(_e5509);
    lam_a[(0u + 1u)] = bitcast<u32>(_e5514);
    lam_a[(0u + 2u)] = bitcast<u32>(_e5519);
    let _e5534 = (_e14 + 26u);
    let _e5537 = storage_0_7_[_e5534];
    let _e5542 = storage_0_7_[(_e14 + 27u)];
    let _e5547 = storage_0_7_[(_e14 + 28u)];
    pen_a[0u] = bitcast<u32>(_e5537);
    pen_a[(0u + 1u)] = bitcast<u32>(_e5542);
    pen_a[(0u + 2u)] = bitcast<u32>(_e5547);
    let _e5563 = dual[_e615];
    let _e5564 = bitcast<f32>(_e5563);
    let _e5569 = dual[(0u + 11u)];
    let _e5570 = bitcast<f32>(_e5569);
    let _e5575 = dual[(0u + 12u)];
    let _e5576 = bitcast<f32>(_e5575);
    let _e5581 = dual[(0u + 13u)];
    let _e5582 = bitcast<f32>(_e5581);
    let _e5585 = dual[_e700];
    let _e5586 = bitcast<f32>(_e5585);
    let _e5589 = dual[_e705];
    let _e5590 = bitcast<f32>(_e5589);
    let _e5593 = dual[_e710];
    let _e5594 = bitcast<f32>(_e5593);
    let _e5597 = dual[_e715];
    let _e5598 = bitcast<f32>(_e5597);
    let _e5605 = ((_e5576 * _e5590) + (((_e5582 * _e5586) - (_e5564 * _e5598)) - (_e5570 * _e5594)));
    let _e5612 = ((((_e5582 * _e5590) + (_e5564 * _e5594)) - (_e5570 * _e5598)) - (_e5576 * _e5586));
    let _e5619 = (((_e5570 * _e5586) + ((_e5582 * _e5594) - (_e5564 * _e5590))) - (_e5576 * _e5598));
    let _e5626 = ((_e5576 * _e5594) + ((_e5570 * _e5590) + ((_e5564 * _e5586) + (_e5582 * _e5598))));
    let _e5629 = dual[0u];
    let _e5630 = bitcast<f32>(_e5629);
    let _e5633 = dual[_e841];
    let _e5634 = bitcast<f32>(_e5633);
    let _e5637 = dual[_e846];
    let _e5638 = bitcast<f32>(_e5637);
    let _e5641 = dual[_e851];
    let _e5642 = bitcast<f32>(_e5641);
    let _e5650 = ((_e5634 * _e5619) + (((_e5605 * _e5642) - (_e5630 * _e5626)) - (_e5638 * _e5612)));
    let _e5657 = (((_e5612 * _e5642) + ((_e5638 * _e5605) - (_e5634 * _e5626))) - (_e5630 * _e5619));
    let _e5664 = ((_e5619 * _e5642) + ((_e5630 * _e5612) + ((_e5605 * -(_e5634)) - (_e5638 * _e5626))));
    let _e5671 = ((_e5638 * _e5619) + ((_e5634 * _e5612) + ((_e5626 * _e5642) + (_e5630 * _e5605))));
    let _e5673 = (_e5671 < 0f);
    let _e5677 = select(_e5664, -(_e5664), _e5673);
    let _e5678 = select(_e5657, -(_e5657), _e5673);
    let _e5679 = select(_e5650, -(_e5650), _e5673);
    let _e5681 = length(vec3<f32>(_e5679, _e5678, _e5677));
    if (_e5681 < 0.000000001f) {
        diff_u002e_sroa_u002e_0_u002e_0_ = 0f;
        diff_u002e_sroa_u002e_5_u002e_0_ = 0f;
        diff_u002e_sroa_u002e_7_u002e_0_ = 0f;
    } else {
        let _e5693 = (atan2(_e5681, abs(_e5671)) * 2f);
        diff_u002e_sroa_u002e_0_u002e_0_ = ((_e5679 * _e5693) / _e5681);
        diff_u002e_sroa_u002e_5_u002e_0_ = ((_e5678 * _e5693) / _e5681);
        diff_u002e_sroa_u002e_7_u002e_0_ = ((_e5677 * _e5693) / _e5681);
    }
    let _e5704 = diff_u002e_sroa_u002e_0_u002e_0_;
    let _e5706 = diff_u002e_sroa_u002e_5_u002e_0_;
    let _e5708 = diff_u002e_sroa_u002e_7_u002e_0_;
    sroa_u002e_0_u002e_0_1 = 0u;
    loop {
        let _e5720 = sroa_u002e_0_u002e_0_1;
        e2_[0u] = 0u;
        e2_[(0u + 1u)] = 0u;
        e2_[(0u + 2u)] = 0u;
        e2_[(0u + _e5720)] = bitcast<u32>(1f);
        let _e5740 = dual[(_e1016 + _e5720)];
        switch _e5740 {
            case 1u: {
                let _e5743 = e2_[0u];
                let _e5747 = e2_[(0u + 1u)];
                let _e5751 = e2_[(0u + 2u)];
                let _e5755 = dot(vec3<f32>(_e5704, _e5706, _e5708), vec3<f32>(bitcast<f32>(_e5743), bitcast<f32>(_e5747), bitcast<f32>(_e5751)));
                if !((abs(_e5755) >= 0.0000001f)) {
                } else {
                    let _e5760 = (0u + _e5720);
                    let _e5763 = pen_a[_e5760];
                    let _e5764 = bitcast<f32>(_e5763);
                    let _e5766 = (0u + _e5720);
                    let _e5769 = lam_a[_e5766];
                    let _e5771 = (bitcast<f32>(_e5769) + (_e5755 * _e5764));
                    lam_a[_e5766] = bitcast<u32>(_e5771);
                    let _e5780 = min((_e5764 + (abs(_e5755) * 100f)), 10000000000f);
                    pen_a[_e5760] = bitcast<u32>(_e5780);
                    storage_0_7_[(_e5720 + _e5506)] = _e5771;
                    _188_u002e_sink = _e5534;
                    u002e_sink1_ = _e5780;
                    let _e5790 = _188_u002e_sink;
                    let _e5792 = u002e_sink1_;
                    storage_0_7_[(_e5720 + _e5790)] = _e5792;
                }
            }
            case 2u: {
                let _e5798 = dual[_e615];
                let _e5799 = bitcast<f32>(_e5798);
                let _e5802 = dual[_e620];
                let _e5803 = bitcast<f32>(_e5802);
                let _e5806 = dual[_e625];
                let _e5807 = bitcast<f32>(_e5806);
                let _e5810 = dual[_e630];
                let _e5811 = bitcast<f32>(_e5810);
                let _e5814 = e2_[0u];
                let _e5815 = bitcast<f32>(_e5814);
                let _e5818 = e2_[(0u + 1u)];
                let _e5819 = bitcast<f32>(_e5818);
                let _e5822 = e2_[(0u + 2u)];
                let _e5823 = bitcast<f32>(_e5822);
                let _e5857 = (atan2(dot(vec3<f32>(((_e5590 * _e5807) + (((_e5586 * _e5811) - (_e5598 * _e5799)) - (_e5594 * _e5803))), ((((_e5594 * _e5799) + (_e5590 * _e5811)) - (_e5598 * _e5803)) - (_e5586 * _e5807)), (((_e5586 * _e5803) + ((_e5594 * _e5811) - (_e5590 * _e5799))) - (_e5598 * _e5807))), vec3<f32>(_e5815, _e5819, _e5823)), ((_e5594 * _e5807) + ((_e5590 * _e5803) + ((_e5586 * _e5799) + (_e5598 * _e5811))))) * 2f);
                let _e5868 = dual[0u];
                let _e5872 = dual[_e841];
                let _e5876 = dual[_e846];
                let _e5880 = dual[_e851];
                let _e5887 = (atan2(dot(vec3<f32>(bitcast<f32>(_e5868), bitcast<f32>(_e5872), bitcast<f32>(_e5876)), vec3<f32>(_e5815, _e5819, _e5823)), bitcast<f32>(_e5880)) * 2f);
                let _e5896 = ((_e5857 - (floor(((_e5857 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - (_e5887 - (floor(((_e5887 + 3.1415927f) / 6.2831855f)) * 6.2831855f)));
                let _e5897 = (_e1028 + _e5720);
                let _e5900 = dual[_e5897];
                let _e5902 = (_e1043 + _e5720);
                let _e5905 = dual[_e5902];
                let _e5910 = dual[(_e1073 + _e5720)];
                let _e5911 = bitcast<f32>(_e5910);
                let _e5915 = !((_e5896 <= (bitcast<f32>(_e5900) + 0.005f)));
                let _e5919 = !((_e5896 >= (bitcast<f32>(_e5905) + -0.005f)));
                if (_e5915 & _e5919) {
                    if (_e5911 < 0f) {
                        state_u002e_sroa_u002e_0_u002e_0_3 = 1u;
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_3 = select(0u, 2u, (_e5911 > 0f));
                    }
                } else {
                    state_u002e_sroa_u002e_0_u002e_0_3 = select(1u, select(2u, 0u, _e5919), _e5915);
                }
                let _e5938 = state_u002e_sroa_u002e_0_u002e_0_3;
                if (_e5938 == 0u) {
                    _188_u002e_sink = _e600;
                    u002e_sink1_ = 0f;
                    let _e5945 = _188_u002e_sink;
                    let _e5947 = u002e_sink1_;
                    storage_0_7_[(_e5720 + _e5945)] = _e5947;
                } else {
                    let _e5952 = (_e5938 == 1u);
                    let _e5955 = dual[_e1088];
                    let _e5956 = bitcast<f32>(_e5955);
                    let _e5959 = dual[_e1090];
                    let _e5960 = bitcast<f32>(_e5959);
                    let _e5963 = dual[_e1092];
                    let _e5964 = bitcast<f32>(_e5963);
                    let _e5967 = dual[_e1094];
                    let _e5968 = bitcast<f32>(_e5967);
                    let _e5971 = dual[_e1096];
                    let _e5972 = bitcast<f32>(_e5971);
                    let _e5975 = dual[_e1098];
                    let _e5976 = bitcast<f32>(_e5975);
                    let _e5979 = dual[_e1100];
                    let _e5980 = bitcast<f32>(_e5979);
                    let _e5983 = dual[_e1102];
                    let _e5984 = bitcast<f32>(_e5983);
                    let _e6018 = (atan2(dot(vec3<f32>(((_e5964 * _e5976) + (((_e5968 * _e5972) - (_e5956 * _e5984)) - (_e5960 * _e5980))), ((((_e5968 * _e5976) + (_e5956 * _e5980)) - (_e5960 * _e5984)) - (_e5964 * _e5972)), (((_e5960 * _e5972) + ((_e5968 * _e5980) - (_e5956 * _e5976))) - (_e5964 * _e5984))), vec3<f32>(_e5815, _e5819, _e5823)), ((_e5964 * _e5980) + ((_e5960 * _e5976) + ((_e5956 * _e5972) + (_e5968 * _e5984))))) * 2f);
                    let _e6029 = dual[0u];
                    let _e6033 = dual[_e841];
                    let _e6037 = dual[_e846];
                    let _e6041 = dual[_e851];
                    let _e6048 = (atan2(dot(vec3<f32>(bitcast<f32>(_e6029), bitcast<f32>(_e6033), bitcast<f32>(_e6037)), vec3<f32>(_e5815, _e5819, _e5823)), bitcast<f32>(_e6041)) * 2f);
                    let _e6061 = dual[select(_e5902, _e5897, _e5952)];
                    let _e6062 = bitcast<f32>(_e6061);
                    let _e6063 = (((_e6018 - (floor(((_e6018 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - (_e6048 - (floor(((_e6048 + 3.1415927f) / 6.2831855f)) * 6.2831855f))) - _e6062);
                    if _e5952 {
                        violation_u002e_sroa_u002e_0_u002e_0_3 = min(_e6063, 0f);
                    } else {
                        violation_u002e_sroa_u002e_0_u002e_0_3 = max(_e6063, 0f);
                    }
                    let _e6071 = violation_u002e_sroa_u002e_0_u002e_0_3;
                    let _e6075 = ((_e5896 - _e6062) - (_e6071 * 0.99f));
                    if !((abs(_e6075) >= 0.0000001f)) {
                    } else {
                        let _e6080 = (0u + _e5720);
                        let _e6083 = pen_a[_e6080];
                        let _e6084 = bitcast<f32>(_e6083);
                        let _e6086 = (_e5911 + (_e6075 * _e6084));
                        if _e5952 {
                            dual4_u002e_sroa_u002e_0_u002e_0_ = min(_e6086, 0f);
                        } else {
                            dual4_u002e_sroa_u002e_0_u002e_0_ = max(_e6086, 0f);
                        }
                        let _e6094 = dual4_u002e_sroa_u002e_0_u002e_0_;
                        storage_0_7_[(_e5720 + _e600)] = _e6094;
                        let _e6103 = min((_e6084 + (abs(_e6075) * 100f)), 10000f);
                        pen_a[_e6080] = bitcast<u32>(_e6103);
                        _188_u002e_sink = _e5534;
                        u002e_sink1_ = _e6103;
                        let _e6110 = _188_u002e_sink;
                        let _e6112 = u002e_sink1_;
                        storage_0_7_[(_e5720 + _e6110)] = _e6112;
                    }
                }
            }
            default: {
            }
        }
        let _e6117 = (_e5720 + 1u);
        if (_e6117 == 3u) {
            break;
        } else {
            sroa_u002e_0_u002e_0_1 = _e6117;
            continue;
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
