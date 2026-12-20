struct UniformStruct0_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
}

@group(0) @binding(4)
var<uniform> uniform_struct_0_4_: UniformStruct0_;
@group(0) @binding(7)
var<storage, read_write> storage_0_7_: array<f32>;
@group(0) @binding(6)
var<storage> storage_0_6_: array<f32>;
@group(0) @binding(0)
var<storage> storage_0_0_: array<f32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_joint_dual(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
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
    var u002e_sink1656_: f32;
    var u002e_sink1657_: f32;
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

    let _e15 = uniform_struct_0_4_.f1_;
    if (global_invocation_id.x < _e15) {
    } else {
        return;
    }
    let _e19 = uniform_struct_0_4_.f3_;
    let _e22 = (_e19 + (global_invocation_id.x * 80u));
    let _e25 = storage_0_7_[_e22];
    let _e26 = u32(_e25);
    let _e31 = storage_0_7_[(_e22 + 1u)];
    let _e32 = u32(_e31);
    let _e34 = (_e26 * 40u);
    let _e36 = (_e26 << 3u);
    let _e39 = storage_0_6_[_e36];
    let _e44 = storage_0_6_[(_e36 | 1u)];
    let _e49 = storage_0_6_[(_e36 | 2u)];
    let _e54 = storage_0_0_[(_e34 + 24u)];
    let _e59 = storage_0_0_[(_e34 + 25u)];
    let _e64 = storage_0_0_[(_e34 + 26u)];
    let _e69 = storage_0_6_[(_e36 | 4u)];
    let _e74 = storage_0_6_[(_e36 | 5u)];
    let _e79 = storage_0_6_[(_e36 | 6u)];
    let _e84 = storage_0_6_[(_e36 | 7u)];
    let _e89 = storage_0_0_[(_e34 + 28u)];
    let _e94 = storage_0_0_[(_e34 + 29u)];
    let _e99 = storage_0_0_[(_e34 + 30u)];
    let _e104 = storage_0_0_[(_e34 + 31u)];
    let _e112 = ((_e79 * _e94) + (((_e69 * _e104) - (_e84 * _e89)) - (_e74 * _e99)));
    let _e119 = ((((_e69 * _e99) - (_e84 * _e94)) + (_e74 * _e104)) - (_e79 * _e89));
    let _e126 = ((_e79 * _e104) + ((_e74 * _e89) + ((_e69 * -(_e94)) - (_e84 * _e99))));
    let _e133 = ((_e79 * _e99) + ((_e74 * _e94) + ((_e69 * _e89) + (_e84 * _e104))));
    let _e135 = (_e133 < 0f);
    let _e139 = select(_e126, -(_e126), _e135);
    let _e140 = select(_e119, -(_e119), _e135);
    let _e141 = select(_e112, -(_e112), _e135);
    let _e143 = length(vec3<f32>(_e141, _e140, _e139));
    if (_e143 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_1 = 0f;
    } else {
        let _e155 = (atan2(_e143, abs(_e133)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_1 = ((_e141 * _e155) / _e143);
        spin_u002e_sroa_u002e_5_u002e_0_1 = ((_e140 * _e155) / _e143);
        spin_u002e_sroa_u002e_6_u002e_0_1 = ((_e139 * _e155) / _e143);
    }
    let _e166 = spin_u002e_sroa_u002e_0_u002e_0_1;
    let _e168 = spin_u002e_sroa_u002e_5_u002e_0_1;
    let _e170 = spin_u002e_sroa_u002e_6_u002e_0_1;
    let _e172 = (_e32 * 40u);
    let _e174 = (_e32 << 3u);
    let _e177 = storage_0_6_[_e174];
    let _e182 = storage_0_6_[(_e174 | 1u)];
    let _e187 = storage_0_6_[(_e174 | 2u)];
    let _e192 = storage_0_0_[(_e172 + 24u)];
    let _e197 = storage_0_0_[(_e172 + 25u)];
    let _e202 = storage_0_0_[(_e172 + 26u)];
    let _e207 = storage_0_6_[(_e174 | 4u)];
    let _e212 = storage_0_6_[(_e174 | 5u)];
    let _e217 = storage_0_6_[(_e174 | 6u)];
    let _e222 = storage_0_6_[(_e174 | 7u)];
    let _e227 = storage_0_0_[(_e172 + 28u)];
    let _e232 = storage_0_0_[(_e172 + 29u)];
    let _e237 = storage_0_0_[(_e172 + 30u)];
    let _e242 = storage_0_0_[(_e172 + 31u)];
    let _e250 = ((_e217 * _e232) + (((_e207 * _e242) - (_e222 * _e227)) - (_e212 * _e237)));
    let _e257 = ((((_e207 * _e237) - (_e222 * _e232)) + (_e212 * _e242)) - (_e217 * _e227));
    let _e264 = ((_e217 * _e242) + ((_e212 * _e227) + ((_e207 * -(_e232)) - (_e222 * _e237))));
    let _e271 = ((_e217 * _e237) + ((_e212 * _e232) + ((_e207 * _e227) + (_e222 * _e242))));
    let _e273 = (_e271 < 0f);
    let _e277 = select(_e264, -(_e264), _e273);
    let _e278 = select(_e257, -(_e257), _e273);
    let _e279 = select(_e250, -(_e250), _e273);
    let _e281 = length(vec3<f32>(_e279, _e278, _e277));
    if (_e281 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_ = 0f;
    } else {
        let _e293 = (atan2(_e281, abs(_e271)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_ = ((_e279 * _e293) / _e281);
        spin_u002e_sroa_u002e_5_u002e_0_ = ((_e278 * _e293) / _e281);
        spin_u002e_sroa_u002e_6_u002e_0_ = ((_e277 * _e293) / _e281);
    }
    let _e304 = spin_u002e_sroa_u002e_0_u002e_0_;
    let _e306 = spin_u002e_sroa_u002e_5_u002e_0_;
    let _e308 = spin_u002e_sroa_u002e_6_u002e_0_;
    let _e313 = storage_0_7_[(_e22 + 4u)];
    let _e318 = storage_0_7_[(_e22 + 5u)];
    let _e323 = storage_0_7_[(_e22 + 6u)];
    let _e328 = storage_0_7_[(_e22 + 7u)];
    let _e333 = storage_0_7_[(_e22 + 8u)];
    let _e338 = storage_0_7_[(_e22 + 9u)];
    let _e343 = storage_0_7_[(_e22 + 10u)];
    let _e348 = storage_0_7_[(_e22 + 11u)];
    let _e353 = storage_0_7_[(_e22 + 12u)];
    let _e358 = storage_0_7_[(_e22 + 13u)];
    let _e363 = storage_0_7_[(_e22 + 14u)];
    let _e368 = storage_0_7_[(_e22 + 15u)];
    let _e373 = storage_0_7_[(_e22 + 16u)];
    let _e378 = storage_0_7_[(_e22 + 2u)];
    let _e379 = u32(_e378);
    let _e384 = storage_0_7_[(_e22 + 32u)];
    let _e389 = storage_0_7_[(_e22 + 33u)];
    let _e394 = storage_0_7_[(_e22 + 34u)];
    let _e399 = storage_0_7_[(_e22 + 35u)];
    let _e404 = storage_0_7_[(_e22 + 36u)];
    let _e409 = storage_0_7_[(_e22 + 37u)];
    let _e414 = storage_0_7_[(_e22 + 29u)];
    let _e419 = storage_0_7_[(_e22 + 30u)];
    let _e424 = storage_0_7_[(_e22 + 31u)];
    let _e426 = (_e22 + 42u);
    let _e429 = storage_0_7_[_e426];
    let _e434 = storage_0_7_[(_e22 + 44u)];
    let _e439 = storage_0_7_[(_e22 + 45u)];
    let _e444 = storage_0_7_[(_e22 + 46u)];
    let _e450 = storage_0_0_[(_e34 | 3u)];
    let _e455 = storage_0_0_[(_e172 | 3u)];
    let _e460 = storage_0_7_[(_e22 + 47u)];
    let _e465 = storage_0_7_[(_e22 + 48u)];
    let _e470 = storage_0_7_[(_e22 + 49u)];
    let _e475 = storage_0_7_[(_e22 + 50u)];
    let _e480 = storage_0_7_[(_e22 + 51u)];
    let _e485 = storage_0_7_[(_e22 + 52u)];
    let _e490 = storage_0_7_[(_e22 + 53u)];
    let _e495 = storage_0_7_[(_e22 + 54u)];
    let _e500 = storage_0_7_[(_e22 + 55u)];
    let _e506 = storage_0_7_[(_e22 + 56u)];
    let _e512 = storage_0_7_[(_e22 + 57u)];
    let _e518 = storage_0_7_[(_e22 + 58u)];
    let _e523 = storage_0_7_[(_e22 + 59u)];
    let _e528 = storage_0_7_[(_e22 + 60u)];
    let _e533 = storage_0_7_[(_e22 + 61u)];
    let _e538 = storage_0_7_[(_e22 + 62u)];
    let _e543 = storage_0_7_[(_e22 + 63u)];
    let _e548 = storage_0_7_[(_e22 + 64u)];
    let _e554 = storage_0_7_[(_e22 + 65u)];
    let _e560 = storage_0_7_[(_e22 + 66u)];
    let _e566 = storage_0_7_[(_e22 + 67u)];
    let _e571 = storage_0_7_[(_e22 + 68u)];
    let _e576 = storage_0_7_[(_e22 + 69u)];
    let _e581 = storage_0_7_[(_e22 + 70u)];
    let _e586 = storage_0_7_[(_e22 + 71u)];
    let _e591 = storage_0_7_[(_e22 + 72u)];
    let _e593 = (_e22 + 73u);
    let _e596 = storage_0_7_[_e593];
    let _e601 = storage_0_7_[(_e22 + 74u)];
    let _e606 = storage_0_7_[(_e22 + 75u)];
    let _e608 = (_e22 + 76u);
    let _e611 = storage_0_7_[_e608];
    let _e616 = storage_0_7_[(_e22 + 77u)];
    let _e621 = storage_0_7_[(_e22 + 78u)];
    let _e623 = (0u + 10u);
    dual[_e623] = bitcast<u32>(_e69);
    let _e628 = (0u + 11u);
    dual[_e628] = bitcast<u32>(_e74);
    let _e633 = (0u + 12u);
    dual[_e633] = bitcast<u32>(_e79);
    let _e638 = (0u + 13u);
    dual[_e638] = bitcast<u32>(_e84);
    dual[(0u + 14u)] = bitcast<u32>(_e89);
    dual[(0u + 15u)] = bitcast<u32>(_e94);
    dual[(0u + 16u)] = bitcast<u32>(_e99);
    dual[(0u + 17u)] = bitcast<u32>(_e104);
    dual[(0u + 18u)] = bitcast<u32>(_e39);
    dual[(0u + 19u)] = bitcast<u32>(_e44);
    dual[(0u + 20u)] = bitcast<u32>(_e49);
    dual[(0u + 21u)] = bitcast<u32>(_e54);
    dual[(0u + 22u)] = bitcast<u32>(_e59);
    dual[(0u + 23u)] = bitcast<u32>(_e64);
    dual[(0u + 24u)] = bitcast<u32>(_e166);
    dual[(0u + 25u)] = bitcast<u32>(_e168);
    dual[(0u + 26u)] = bitcast<u32>(_e170);
    let _e708 = (0u + 27u);
    dual[_e708] = bitcast<u32>(_e207);
    let _e713 = (0u + 28u);
    dual[_e713] = bitcast<u32>(_e212);
    let _e718 = (0u + 29u);
    dual[_e718] = bitcast<u32>(_e217);
    let _e723 = (0u + 30u);
    dual[_e723] = bitcast<u32>(_e222);
    dual[(0u + 31u)] = bitcast<u32>(_e227);
    dual[(0u + 32u)] = bitcast<u32>(_e232);
    dual[(0u + 33u)] = bitcast<u32>(_e237);
    dual[(0u + 34u)] = bitcast<u32>(_e242);
    dual[(0u + 35u)] = bitcast<u32>(_e177);
    dual[(0u + 36u)] = bitcast<u32>(_e182);
    dual[(0u + 37u)] = bitcast<u32>(_e187);
    dual[(0u + 38u)] = bitcast<u32>(_e192);
    dual[(0u + 39u)] = bitcast<u32>(_e197);
    dual[(0u + 40u)] = bitcast<u32>(_e202);
    dual[(0u + 41u)] = bitcast<u32>(_e304);
    dual[(0u + 42u)] = bitcast<u32>(_e306);
    dual[(0u + 43u)] = bitcast<u32>(_e308);
    dual[(0u + 44u)] = _e26;
    dual[(0u + 45u)] = _e32;
    let _e801 = (0u + 46u);
    dual[_e801] = bitcast<u32>(_e313);
    let _e806 = (0u + 47u);
    dual[_e806] = bitcast<u32>(_e318);
    let _e811 = (0u + 48u);
    dual[_e811] = bitcast<u32>(_e323);
    let _e816 = (0u + 49u);
    dual[_e816] = bitcast<u32>(_e328);
    let _e821 = (0u + 50u);
    dual[_e821] = bitcast<u32>(_e333);
    let _e826 = (0u + 51u);
    dual[_e826] = bitcast<u32>(_e338);
    let _e831 = (0u + 52u);
    dual[_e831] = bitcast<u32>(_e343);
    let _e836 = (0u + 53u);
    dual[_e836] = bitcast<u32>(_e348);
    let _e841 = (0u + 54u);
    dual[_e841] = bitcast<u32>(_e353);
    dual[0u] = bitcast<u32>(_e358);
    let _e849 = (0u + 1u);
    dual[_e849] = bitcast<u32>(_e363);
    let _e854 = (0u + 2u);
    dual[_e854] = bitcast<u32>(_e368);
    let _e859 = (0u + 3u);
    dual[_e859] = bitcast<u32>(_e373);
    let _e864 = (0u + 55u);
    dual[_e864] = _e379;
    let _e868 = (0u + 56u);
    dual[_e868] = bitcast<u32>(_e384);
    let _e873 = (0u + 57u);
    dual[_e873] = bitcast<u32>(_e389);
    let _e878 = (0u + 58u);
    dual[_e878] = bitcast<u32>(_e394);
    let _e883 = (0u + 59u);
    dual[_e883] = bitcast<u32>(_e399);
    let _e888 = (0u + 60u);
    dual[_e888] = bitcast<u32>(_e404);
    let _e893 = (0u + 61u);
    dual[_e893] = bitcast<u32>(_e409);
    let _e898 = (0u + 62u);
    dual[_e898] = bitcast<u32>(_e414);
    let _e903 = (0u + 63u);
    dual[_e903] = bitcast<u32>(_e419);
    let _e908 = (0u + 64u);
    dual[_e908] = bitcast<u32>(_e424);
    let _e913 = (0u + 65u);
    dual[_e913] = bitcast<u32>(_e429);
    dual[(0u + 66u)] = bitcast<u32>(_e434);
    dual[(0u + 67u)] = bitcast<u32>(_e439);
    dual[(0u + 68u)] = u32(_e444);
    dual[(0u + 69u)] = bitcast<u32>(_e450);
    dual[(0u + 70u)] = bitcast<u32>(_e455);
    let _e942 = (0u + 71u);
    dual[_e942] = bitcast<u32>(_e460);
    let _e947 = (0u + 72u);
    dual[_e947] = bitcast<u32>(_e465);
    let _e952 = (0u + 73u);
    dual[_e952] = bitcast<u32>(_e470);
    let _e957 = (0u + 74u);
    dual[_e957] = bitcast<u32>(_e475);
    let _e962 = (0u + 75u);
    dual[_e962] = bitcast<u32>(_e480);
    let _e967 = (0u + 76u);
    dual[_e967] = bitcast<u32>(_e485);
    let _e972 = (0u + 77u);
    dual[_e972] = bitcast<u32>(_e490);
    dual[(0u + 78u)] = bitcast<u32>(_e495);
    let _e982 = (0u + 79u);
    dual[_e982] = u32(_e500);
    dual[(0u + 80u)] = u32(_e506);
    dual[(0u + 81u)] = u32(_e512);
    let _e994 = (0u + 82u);
    dual[_e994] = bitcast<u32>(_e518);
    dual[(0u + 83u)] = bitcast<u32>(_e523);
    dual[(0u + 84u)] = bitcast<u32>(_e528);
    let _e1009 = (0u + 85u);
    dual[_e1009] = bitcast<u32>(_e533);
    dual[(0u + 86u)] = bitcast<u32>(_e538);
    dual[(0u + 87u)] = bitcast<u32>(_e543);
    let _e1024 = (0u + 88u);
    dual[_e1024] = u32(_e548);
    dual[(0u + 89u)] = u32(_e554);
    dual[(0u + 90u)] = u32(_e560);
    let _e1036 = (0u + 91u);
    dual[_e1036] = bitcast<u32>(_e566);
    dual[(0u + 92u)] = bitcast<u32>(_e571);
    dual[(0u + 93u)] = bitcast<u32>(_e576);
    let _e1051 = (0u + 94u);
    dual[_e1051] = bitcast<u32>(_e581);
    dual[(0u + 95u)] = bitcast<u32>(_e586);
    dual[(0u + 96u)] = bitcast<u32>(_e591);
    let _e1066 = (0u + 4u);
    dual[_e1066] = bitcast<u32>(_e596);
    dual[(0u + 5u)] = bitcast<u32>(_e601);
    dual[(0u + 6u)] = bitcast<u32>(_e606);
    let _e1081 = (0u + 7u);
    dual[_e1081] = bitcast<u32>(_e611);
    dual[(0u + 8u)] = bitcast<u32>(_e616);
    dual[(0u + 9u)] = bitcast<u32>(_e621);
    let _e1096 = (0u + 14u);
    let _e1098 = (0u + 15u);
    let _e1100 = (0u + 16u);
    let _e1102 = (0u + 17u);
    let _e1104 = (0u + 31u);
    let _e1106 = (0u + 32u);
    let _e1108 = (0u + 33u);
    let _e1110 = (0u + 34u);
    let _e1113 = dual[_e1110];
    let _e1114 = bitcast<f32>(_e1113);
    let _e1117 = dual[_e1108];
    let _e1118 = bitcast<f32>(_e1117);
    let _e1121 = dual[_e1106];
    let _e1122 = bitcast<f32>(_e1121);
    let _e1125 = dual[_e1104];
    let _e1126 = bitcast<f32>(_e1125);
    let _e1129 = dual[_e1102];
    let _e1130 = bitcast<f32>(_e1129);
    let _e1133 = dual[_e1100];
    let _e1134 = bitcast<f32>(_e1133);
    let _e1137 = dual[_e1098];
    let _e1138 = bitcast<f32>(_e1137);
    let _e1141 = dual[_e1096];
    let _e1142 = bitcast<f32>(_e1141);
    let _e1147 = ((_e84 * _e313) + ((_e74 * _e323) - (_e79 * _e318)));
    let _e1152 = ((_e84 * _e318) + ((_e79 * _e313) - (_e69 * _e323)));
    let _e1157 = (((_e69 * _e318) - (_e74 * _e313)) + (_e84 * _e323));
    let _e1163 = (_e313 + (((_e74 * _e1157) - (_e79 * _e1152)) * 2f));
    let _e1169 = (_e318 + (((_e79 * _e1147) - (_e69 * _e1157)) * 2f));
    let _e1175 = (_e323 + (((_e69 * _e1152) - (_e74 * _e1147)) * 2f));
    let _e1180 = ((_e222 * _e328) + ((_e212 * _e338) - (_e217 * _e333)));
    let _e1185 = ((_e222 * _e333) + ((_e217 * _e328) - (_e207 * _e338)));
    let _e1190 = (((_e207 * _e333) - (_e212 * _e328)) + (_e222 * _e338));
    let _e1196 = (_e328 + (((_e212 * _e1190) - (_e217 * _e1185)) * 2f));
    let _e1202 = (_e333 + (((_e217 * _e1180) - (_e207 * _e1190)) * 2f));
    let _e1208 = (_e338 + (((_e207 * _e1185) - (_e212 * _e1180)) * 2f));
    let _e1213 = (((_e323 * _e1138) - (_e318 * _e1134)) + (_e313 * _e1130));
    let _e1218 = (((_e313 * _e1134) - (_e323 * _e1142)) + (_e318 * _e1130));
    let _e1223 = (((_e318 * _e1142) - (_e313 * _e1138)) + (_e323 * _e1130));
    let _e1229 = (_e313 + (((_e1138 * _e1223) - (_e1134 * _e1218)) * 2f));
    let _e1235 = (_e318 + (((_e1134 * _e1213) - (_e1142 * _e1223)) * 2f));
    let _e1241 = (_e323 + (((_e1142 * _e1218) - (_e1138 * _e1213)) * 2f));
    let _e1246 = (((_e338 * _e1122) - (_e333 * _e1118)) + (_e328 * _e1114));
    let _e1251 = (((_e328 * _e1118) - (_e338 * _e1126)) + (_e333 * _e1114));
    let _e1256 = (((_e333 * _e1126) - (_e328 * _e1122)) + (_e338 * _e1114));
    let _e1262 = (_e328 + (((_e1122 * _e1256) - (_e1118 * _e1251)) * 2f));
    let _e1268 = (_e333 + (((_e1118 * _e1246) - (_e1126 * _e1256)) * 2f));
    let _e1274 = (_e338 + (((_e1126 * _e1251) - (_e1122 * _e1246)) * 2f));
    let _e1279 = ((_e84 * _e343) + ((_e74 * _e353) - (_e79 * _e348)));
    let _e1284 = ((_e84 * _e348) + ((_e79 * _e343) - (_e69 * _e353)));
    let _e1289 = (((_e69 * _e348) - (_e74 * _e343)) + (_e84 * _e353));
    let _e1295 = (_e343 + (((_e74 * _e1289) - (_e79 * _e1284)) * 2f));
    let _e1301 = (_e348 + (((_e79 * _e1279) - (_e69 * _e1289)) * 2f));
    let _e1307 = (_e353 + (((_e69 * _e1284) - (_e74 * _e1279)) * 2f));
    let _e1312 = (((_e353 * _e1138) - (_e348 * _e1134)) + (_e343 * _e1130));
    let _e1317 = (((_e343 * _e1134) - (_e353 * _e1142)) + (_e348 * _e1130));
    let _e1322 = (((_e348 * _e1142) - (_e343 * _e1138)) + (_e353 * _e1130));
    let _e1328 = (_e343 + (((_e1138 * _e1322) - (_e1134 * _e1317)) * 2f));
    let _e1334 = (_e348 + (((_e1134 * _e1312) - (_e1142 * _e1322)) * 2f));
    let _e1340 = (_e353 + (((_e1142 * _e1317) - (_e1138 * _e1312)) * 2f));
    let _e1342 = (_e379 == 1u);
    frames[0u] = bitcast<u32>(_e1163);
    frames[(0u + 1u)] = bitcast<u32>(_e1169);
    frames[(0u + 2u)] = bitcast<u32>(_e1175);
    let _e1369 = (0u + 3u);
    frames[_e1369] = bitcast<u32>(_e1196);
    frames[(0u + 4u)] = bitcast<u32>(_e1202);
    frames[(0u + 5u)] = bitcast<u32>(_e1208);
    let _e1384 = (0u + 6u);
    frames[_e1384] = bitcast<u32>(_e1229);
    frames[(0u + 7u)] = bitcast<u32>(_e1235);
    frames[(0u + 8u)] = bitcast<u32>(_e1241);
    let _e1399 = (0u + 9u);
    frames[_e1399] = bitcast<u32>(_e1262);
    frames[(0u + 10u)] = bitcast<u32>(_e1268);
    frames[(0u + 11u)] = bitcast<u32>(_e1274);
    let _e1414 = (0u + 12u);
    frames[_e1414] = bitcast<u32>(_e1295);
    frames[(0u + 13u)] = bitcast<u32>(_e1301);
    frames[(0u + 14u)] = bitcast<u32>(_e1307);
    let _e1429 = (0u + 15u);
    frames[_e1429] = bitcast<u32>(_e1328);
    frames[(0u + 16u)] = bitcast<u32>(_e1334);
    frames[(0u + 17u)] = bitcast<u32>(_e1340);
    frames[(0u + 18u)] = bitcast<u32>(select(0f, _e1295, _e1342));
    frames[(0u + 19u)] = bitcast<u32>(select(0f, _e1301, _e1342));
    frames[(0u + 20u)] = bitcast<u32>(select(0f, _e1307, _e1342));
    frames[(0u + 21u)] = bitcast<u32>(select(0f, _e1328, _e1342));
    frames[(0u + 22u)] = bitcast<u32>(select(0f, _e1334, _e1342));
    frames[(0u + 23u)] = bitcast<u32>(select(0f, _e1340, _e1342));
    let _e1474 = (_e22 + 17u);
    let _e1477 = storage_0_7_[_e1474];
    let _e1479 = (_e22 + 18u);
    let _e1482 = storage_0_7_[_e1479];
    let _e1484 = (_e22 + 19u);
    let _e1487 = storage_0_7_[_e1484];
    lam_1[0u] = bitcast<u32>(_e1477);
    lam_1[(0u + 1u)] = bitcast<u32>(_e1482);
    let _e1497 = (0u + 2u);
    lam_1[_e1497] = bitcast<u32>(_e1487);
    let _e1502 = (_e22 + 20u);
    let _e1505 = storage_0_7_[_e1502];
    let _e1507 = (_e22 + 21u);
    let _e1510 = storage_0_7_[_e1507];
    let _e1512 = (_e22 + 22u);
    let _e1515 = storage_0_7_[_e1512];
    pen_1[0u] = bitcast<u32>(_e1505);
    pen_1[(0u + 1u)] = bitcast<u32>(_e1510);
    let _e1525 = (0u + 2u);
    pen_1[_e1525] = bitcast<u32>(_e1515);
    let _e1531 = dual[_e864];
    switch _e1531 {
        case 6u, 7u: {
        }
        case 4u, 5u: {
            let _e1536 = dual[(0u + 18u)];
            let _e1543 = dual[(0u + 35u)];
            let _e1551 = dual[(0u + 19u)];
            let _e1558 = dual[(0u + 36u)];
            let _e1566 = dual[(0u + 20u)];
            let _e1573 = dual[(0u + 37u)];
            let _e1581 = dual[(0u + 21u)];
            let _e1588 = dual[(0u + 38u)];
            let _e1596 = dual[(0u + 22u)];
            let _e1603 = dual[(0u + 39u)];
            let _e1611 = dual[(0u + 23u)];
            let _e1618 = dual[(0u + 40u)];
            let _e1623 = length(vec3<f32>((((_e1163 + bitcast<f32>(_e1536)) - bitcast<f32>(_e1543)) - _e1196), (((_e1169 + bitcast<f32>(_e1551)) - bitcast<f32>(_e1558)) - _e1202), (((_e1175 + bitcast<f32>(_e1566)) - bitcast<f32>(_e1573)) - _e1208)));
            let _e1625 = length(vec3<f32>((((_e1229 + bitcast<f32>(_e1581)) - bitcast<f32>(_e1588)) - _e1262), (((_e1235 + bitcast<f32>(_e1596)) - bitcast<f32>(_e1603)) - _e1268), (((_e1241 + bitcast<f32>(_e1611)) - bitcast<f32>(_e1618)) - _e1274)));
            let _e1630 = dual[_e898];
            let _e1631 = bitcast<f32>(_e1630);
            if (_e1531 == 5u) {
                if !((_e1623 <= _e1631)) {
                    let _e1638 = ((_e1623 - _e1631) - ((_e1625 - _e1631) * 0.99f));
                    if !((abs(_e1638) >= 0.0000001f)) {
                    } else {
                        lam_1[0u] = bitcast<u32>(max((_e1477 + (_e1505 * _e1638)), 0f));
                        u002e_sink = min((_e1505 + (abs(_e1638) * 10000f)), 10000f);
                        let _e1658 = u002e_sink;
                        pen_1[0u] = bitcast<u32>(_e1658);
                    }
                    let _e1664 = lam_1[0u];
                    storage_0_7_[_e1474] = bitcast<f32>(_e1664);
                    let _e1670 = pen_1[0u];
                    storage_0_7_[_e1502] = bitcast<f32>(_e1670);
                } else {
                    storage_0_7_[_e1474] = 0f;
                }
            } else {
                let _e1681 = ((_e1623 - _e1631) - ((_e1625 - _e1631) * 0.99f));
                if !((abs(_e1681) >= 0.0000001f)) {
                } else {
                    lam_1[0u] = bitcast<u32>((_e1477 + (_e1505 * _e1681)));
                    u002e_sink = min((_e1505 + (abs(_e1681) * 10000f)), 10000000000f);
                    let _e1699 = u002e_sink;
                    pen_1[0u] = bitcast<u32>(_e1699);
                }
                let _e1705 = lam_1[0u];
                storage_0_7_[_e1474] = bitcast<f32>(_e1705);
                let _e1711 = pen_1[0u];
                storage_0_7_[_e1502] = bitcast<f32>(_e1711);
            }
        }
        default: {
            switch _e1531 {
                case 3u, 8u: {
                    let _e1719 = dual[_e623];
                    let _e1720 = bitcast<f32>(_e1719);
                    let _e1723 = dual[_e628];
                    let _e1724 = bitcast<f32>(_e1723);
                    let _e1727 = dual[_e633];
                    let _e1728 = bitcast<f32>(_e1727);
                    let _e1731 = dual[_e638];
                    let _e1732 = bitcast<f32>(_e1731);
                    let _e1735 = dual[_e868];
                    let _e1736 = bitcast<f32>(_e1735);
                    let _e1739 = dual[_e873];
                    let _e1740 = bitcast<f32>(_e1739);
                    let _e1743 = dual[_e878];
                    let _e1744 = bitcast<f32>(_e1743);
                    let _e1749 = ((_e1732 * _e1736) + ((_e1724 * _e1744) - (_e1728 * _e1740)));
                    let _e1754 = ((_e1732 * _e1740) + ((_e1728 * _e1736) - (_e1720 * _e1744)));
                    let _e1759 = (((_e1720 * _e1740) - (_e1724 * _e1736)) + (_e1732 * _e1744));
                    let _e1765 = (_e1736 + (((_e1724 * _e1759) - (_e1728 * _e1754)) * 2f));
                    let _e1771 = (_e1740 + (((_e1728 * _e1749) - (_e1720 * _e1759)) * 2f));
                    let _e1777 = (_e1744 + (((_e1720 * _e1754) - (_e1724 * _e1749)) * 2f));
                    let _e1779 = length(vec3<f32>(_e1765, _e1771, _e1777));
                    if (_e1779 > 0.000000001f) {
                        wa_u002e_sroa_u002e_0_u002e_0_1 = (_e1765 / _e1779);
                        wa_u002e_sroa_u002e_7_u002e_0_ = (_e1771 / _e1779);
                        wa_u002e_sroa_u002e_9_u002e_0_ = (_e1777 / _e1779);
                    } else {
                        wa_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        wa_u002e_sroa_u002e_7_u002e_0_ = 0f;
                        wa_u002e_sroa_u002e_9_u002e_0_ = 1f;
                    }
                    let _e1795 = wa_u002e_sroa_u002e_0_u002e_0_1;
                    let _e1797 = wa_u002e_sroa_u002e_7_u002e_0_;
                    let _e1799 = wa_u002e_sroa_u002e_9_u002e_0_;
                    let _e1802 = (abs(_e1795) < 0.9f);
                    let _e1805 = select(0f, 1f, _e1802);
                    let _e1808 = select(1f, 0f, _e1802);
                    let _e1812 = ((_e1797 * 0f) - (_e1799 * _e1808));
                    let _e1816 = ((_e1799 * _e1805) - (_e1795 * 0f));
                    let _e1819 = ((_e1795 * _e1808) - (_e1797 * _e1805));
                    let _e1821 = length(vec3<f32>(_e1812, _e1816, _e1819));
                    if (_e1821 > 0.000000001f) {
                        t1_u002e_sroa_u002e_0_u002e_0_ = (_e1812 / _e1821);
                        t1_u002e_sroa_u002e_6_u002e_0_ = (_e1816 / _e1821);
                        t1_u002e_sroa_u002e_9_u002e_0_ = (_e1819 / _e1821);
                    } else {
                        t1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        t1_u002e_sroa_u002e_6_u002e_0_ = 0f;
                        t1_u002e_sroa_u002e_9_u002e_0_ = 1f;
                    }
                    let _e1837 = t1_u002e_sroa_u002e_0_u002e_0_;
                    let _e1839 = t1_u002e_sroa_u002e_6_u002e_0_;
                    let _e1841 = t1_u002e_sroa_u002e_9_u002e_0_;
                    lane_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    loop {
                        let _e1878 = lane_u002e_sroa_u002e_0_u002e_0_;
                        let _e1880 = (_e1878 == 0u);
                        let _e1886 = dual[(0u + 18u)];
                        let _e1891 = dual[(0u + 35u)];
                        let _e1897 = dual[(0u + 21u)];
                        let _e1902 = dual[(0u + 38u)];
                        let _e1911 = dual[(0u + 19u)];
                        let _e1916 = dual[(0u + 36u)];
                        let _e1922 = dual[(0u + 22u)];
                        let _e1927 = dual[(0u + 39u)];
                        let _e1936 = dual[(0u + 20u)];
                        let _e1941 = dual[(0u + 37u)];
                        let _e1947 = dual[(0u + 23u)];
                        let _e1952 = dual[(0u + 40u)];
                        let _e1961 = dot(vec3<f32>(select(((_e1799 * _e1839) - (_e1797 * _e1841)), _e1837, _e1880), select(((_e1795 * _e1841) - (_e1799 * _e1837)), _e1839, _e1880), select(((_e1797 * _e1837) - (_e1795 * _e1839)), _e1841, _e1880)), vec3<f32>(((((_e1163 + bitcast<f32>(_e1886)) - bitcast<f32>(_e1891)) - _e1196) - ((((_e1229 + bitcast<f32>(_e1897)) - bitcast<f32>(_e1902)) - _e1262) * 0.99f)), ((((_e1169 + bitcast<f32>(_e1911)) - bitcast<f32>(_e1916)) - _e1202) - ((((_e1235 + bitcast<f32>(_e1922)) - bitcast<f32>(_e1927)) - _e1268) * 0.99f)), ((((_e1175 + bitcast<f32>(_e1936)) - bitcast<f32>(_e1941)) - _e1208) - ((((_e1241 + bitcast<f32>(_e1947)) - bitcast<f32>(_e1952)) - _e1274) * 0.99f))));
                        if !((abs(_e1961) >= 0.0000001f)) {
                        } else {
                            let _e1966 = (0u + _e1878);
                            let _e1969 = pen_1[_e1966];
                            let _e1970 = bitcast<f32>(_e1969);
                            let _e1972 = (0u + _e1878);
                            let _e1975 = lam_1[_e1972];
                            lam_1[_e1972] = bitcast<u32>((bitcast<f32>(_e1975) + (_e1961 * _e1970)));
                            pen_1[_e1966] = bitcast<u32>(min((_e1970 + (abs(_e1961) * 10000f)), 10000000000f));
                        }
                        let _e1994 = lam_1[(0u + _e1878)];
                        storage_0_7_[(_e1878 + _e1474)] = bitcast<f32>(_e1994);
                        let _e2002 = pen_1[(0u + _e1878)];
                        storage_0_7_[(_e1878 + _e1502)] = bitcast<f32>(_e2002);
                        if (_e1878 == 0u) {
                            lane_u002e_sroa_u002e_0_u002e_0_ = (_e1878 + 1u);
                            continue;
                        } else {
                            break;
                        }
                    }
                    let _e2013 = dual[_e972];
                    if select(false, (bitcast<f32>(_e2013) <= 0f), (_e1531 != 3u)) {
                        let _e2021 = dual[_e623];
                        let _e2022 = bitcast<f32>(_e2021);
                        let _e2025 = dual[_e628];
                        let _e2026 = bitcast<f32>(_e2025);
                        let _e2029 = dual[_e633];
                        let _e2030 = bitcast<f32>(_e2029);
                        let _e2033 = dual[_e638];
                        let _e2034 = bitcast<f32>(_e2033);
                        let _e2037 = dual[_e868];
                        let _e2038 = bitcast<f32>(_e2037);
                        let _e2041 = dual[_e873];
                        let _e2042 = bitcast<f32>(_e2041);
                        let _e2045 = dual[_e878];
                        let _e2046 = bitcast<f32>(_e2045);
                        let _e2051 = ((_e2034 * _e2038) + ((_e2026 * _e2046) - (_e2030 * _e2042)));
                        let _e2056 = ((_e2034 * _e2042) + ((_e2030 * _e2038) - (_e2022 * _e2046)));
                        let _e2061 = (((_e2022 * _e2042) - (_e2026 * _e2038)) + (_e2034 * _e2046));
                        let _e2067 = (_e2038 + (((_e2026 * _e2061) - (_e2030 * _e2056)) * 2f));
                        let _e2073 = (_e2042 + (((_e2030 * _e2051) - (_e2022 * _e2061)) * 2f));
                        let _e2079 = (_e2046 + (((_e2022 * _e2056) - (_e2026 * _e2051)) * 2f));
                        let _e2081 = length(vec3<f32>(_e2067, _e2073, _e2079));
                        if (_e2081 > 0.000000001f) {
                            wa1_u002e_sroa_u002e_0_u002e_0_ = (_e2067 / _e2081);
                            wa1_u002e_sroa_u002e_5_u002e_0_ = (_e2073 / _e2081);
                            wa1_u002e_sroa_u002e_7_u002e_0_ = (_e2079 / _e2081);
                        } else {
                            wa1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            wa1_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            wa1_u002e_sroa_u002e_7_u002e_0_ = 1f;
                        }
                        let _e2097 = wa1_u002e_sroa_u002e_0_u002e_0_;
                        let _e2099 = wa1_u002e_sroa_u002e_5_u002e_0_;
                        let _e2101 = wa1_u002e_sroa_u002e_7_u002e_0_;
                        let _e2104 = dual[_e623];
                        let _e2105 = bitcast<f32>(_e2104);
                        let _e2108 = dual[_e628];
                        let _e2109 = bitcast<f32>(_e2108);
                        let _e2112 = dual[_e633];
                        let _e2113 = bitcast<f32>(_e2112);
                        let _e2116 = dual[_e638];
                        let _e2117 = bitcast<f32>(_e2116);
                        let _e2120 = dual[_e801];
                        let _e2121 = bitcast<f32>(_e2120);
                        let _e2124 = dual[_e806];
                        let _e2125 = bitcast<f32>(_e2124);
                        let _e2128 = dual[_e811];
                        let _e2129 = bitcast<f32>(_e2128);
                        let _e2134 = ((_e2117 * _e2121) + ((_e2109 * _e2129) - (_e2113 * _e2125)));
                        let _e2139 = ((_e2117 * _e2125) + ((_e2113 * _e2121) - (_e2105 * _e2129)));
                        let _e2144 = (((_e2105 * _e2125) - (_e2109 * _e2121)) + (_e2117 * _e2129));
                        let _e2165 = dual[_e708];
                        let _e2166 = bitcast<f32>(_e2165);
                        let _e2169 = dual[_e713];
                        let _e2170 = bitcast<f32>(_e2169);
                        let _e2173 = dual[_e718];
                        let _e2174 = bitcast<f32>(_e2173);
                        let _e2177 = dual[_e723];
                        let _e2178 = bitcast<f32>(_e2177);
                        let _e2181 = dual[_e816];
                        let _e2182 = bitcast<f32>(_e2181);
                        let _e2185 = dual[_e821];
                        let _e2186 = bitcast<f32>(_e2185);
                        let _e2189 = dual[_e826];
                        let _e2190 = bitcast<f32>(_e2189);
                        let _e2195 = ((_e2178 * _e2182) + ((_e2170 * _e2190) - (_e2174 * _e2186)));
                        let _e2200 = ((_e2178 * _e2186) + ((_e2174 * _e2182) - (_e2166 * _e2190)));
                        let _e2205 = (((_e2166 * _e2186) - (_e2170 * _e2182)) + (_e2178 * _e2190));
                        let _e2228 = dual[(0u + 35u)];
                        let _e2235 = dual[(0u + 18u)];
                        let _e2243 = dual[(0u + 36u)];
                        let _e2250 = dual[(0u + 19u)];
                        let _e2258 = dual[(0u + 37u)];
                        let _e2265 = dual[(0u + 20u)];
                        let _e2274 = dual[_e898];
                        let _e2275 = bitcast<f32>(_e2274);
                        let _e2279 = dual[_e1096];
                        let _e2280 = bitcast<f32>(_e2279);
                        let _e2283 = dual[_e1098];
                        let _e2284 = bitcast<f32>(_e2283);
                        let _e2287 = dual[_e1100];
                        let _e2288 = bitcast<f32>(_e2287);
                        let _e2291 = dual[_e1102];
                        let _e2292 = bitcast<f32>(_e2291);
                        let _e2295 = dual[_e868];
                        let _e2296 = bitcast<f32>(_e2295);
                        let _e2299 = dual[_e873];
                        let _e2300 = bitcast<f32>(_e2299);
                        let _e2303 = dual[_e878];
                        let _e2304 = bitcast<f32>(_e2303);
                        let _e2309 = ((_e2292 * _e2296) + ((_e2284 * _e2304) - (_e2288 * _e2300)));
                        let _e2314 = ((_e2292 * _e2300) + ((_e2288 * _e2296) - (_e2280 * _e2304)));
                        let _e2319 = (((_e2280 * _e2300) - (_e2284 * _e2296)) + (_e2292 * _e2304));
                        let _e2325 = (_e2296 + (((_e2284 * _e2319) - (_e2288 * _e2314)) * 2f));
                        let _e2331 = (_e2300 + (((_e2288 * _e2309) - (_e2280 * _e2319)) * 2f));
                        let _e2337 = (_e2304 + (((_e2280 * _e2314) - (_e2284 * _e2309)) * 2f));
                        let _e2339 = length(vec3<f32>(_e2325, _e2331, _e2337));
                        if (_e2339 > 0.000000001f) {
                            wa0_u002e_sroa_u002e_0_u002e_0_ = (_e2325 / _e2339);
                            wa0_u002e_sroa_u002e_5_u002e_0_ = (_e2331 / _e2339);
                            wa0_u002e_sroa_u002e_7_u002e_0_ = (_e2337 / _e2339);
                        } else {
                            wa0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            wa0_u002e_sroa_u002e_5_u002e_0_ = 0f;
                            wa0_u002e_sroa_u002e_7_u002e_0_ = 1f;
                        }
                        let _e2355 = wa0_u002e_sroa_u002e_0_u002e_0_;
                        let _e2357 = wa0_u002e_sroa_u002e_5_u002e_0_;
                        let _e2359 = wa0_u002e_sroa_u002e_7_u002e_0_;
                        let _e2362 = dual[_e1096];
                        let _e2363 = bitcast<f32>(_e2362);
                        let _e2366 = dual[_e1098];
                        let _e2367 = bitcast<f32>(_e2366);
                        let _e2370 = dual[_e1100];
                        let _e2371 = bitcast<f32>(_e2370);
                        let _e2374 = dual[_e1102];
                        let _e2375 = bitcast<f32>(_e2374);
                        let _e2380 = (((_e2129 * _e2367) - (_e2125 * _e2371)) + (_e2121 * _e2375));
                        let _e2385 = (((_e2121 * _e2371) - (_e2129 * _e2363)) + (_e2125 * _e2375));
                        let _e2390 = (((_e2125 * _e2363) - (_e2121 * _e2367)) + (_e2129 * _e2375));
                        let _e2411 = dual[_e1104];
                        let _e2412 = bitcast<f32>(_e2411);
                        let _e2415 = dual[_e1106];
                        let _e2416 = bitcast<f32>(_e2415);
                        let _e2419 = dual[_e1108];
                        let _e2420 = bitcast<f32>(_e2419);
                        let _e2423 = dual[_e1110];
                        let _e2424 = bitcast<f32>(_e2423);
                        let _e2429 = (((_e2190 * _e2416) - (_e2186 * _e2420)) + (_e2182 * _e2424));
                        let _e2434 = (((_e2182 * _e2420) - (_e2190 * _e2412)) + (_e2186 * _e2424));
                        let _e2439 = (((_e2186 * _e2412) - (_e2182 * _e2416)) + (_e2190 * _e2424));
                        let _e2462 = dual[(0u + 38u)];
                        let _e2469 = dual[(0u + 21u)];
                        let _e2477 = dual[(0u + 39u)];
                        let _e2484 = dual[(0u + 22u)];
                        let _e2492 = dual[(0u + 40u)];
                        let _e2499 = dual[(0u + 23u)];
                        let _e2509 = ((dot(vec3<f32>(_e2097, _e2099, _e2101), vec3<f32>((((bitcast<f32>(_e2228) + (_e2182 + (((_e2170 * _e2205) - (_e2174 * _e2200)) * 2f))) - bitcast<f32>(_e2235)) - (_e2121 + (((_e2109 * _e2144) - (_e2113 * _e2139)) * 2f))), (((bitcast<f32>(_e2243) + (_e2186 + (((_e2174 * _e2195) - (_e2166 * _e2205)) * 2f))) - bitcast<f32>(_e2250)) - (_e2125 + (((_e2113 * _e2134) - (_e2105 * _e2144)) * 2f))), (((bitcast<f32>(_e2258) + (_e2190 + (((_e2166 * _e2200) - (_e2170 * _e2195)) * 2f))) - bitcast<f32>(_e2265)) - (_e2129 + (((_e2105 * _e2139) - (_e2109 * _e2134)) * 2f))))) - _e2275) - ((dot(vec3<f32>(_e2355, _e2357, _e2359), vec3<f32>((((bitcast<f32>(_e2462) + (_e2182 + (((_e2416 * _e2439) - (_e2420 * _e2434)) * 2f))) - bitcast<f32>(_e2469)) - (_e2121 + (((_e2367 * _e2390) - (_e2371 * _e2385)) * 2f))), (((bitcast<f32>(_e2477) + (_e2186 + (((_e2420 * _e2429) - (_e2412 * _e2439)) * 2f))) - bitcast<f32>(_e2484)) - (_e2125 + (((_e2371 * _e2380) - (_e2363 * _e2390)) * 2f))), (((bitcast<f32>(_e2492) + (_e2190 + (((_e2412 * _e2434) - (_e2416 * _e2429)) * 2f))) - bitcast<f32>(_e2499)) - (_e2129 + (((_e2363 * _e2385) - (_e2367 * _e2380)) * 2f))))) - _e2275) * 0.99f));
                        if !((abs(_e2509) >= 0.0000001f)) {
                        } else {
                            let _e2516 = pen_1[_e1525];
                            let _e2517 = bitcast<f32>(_e2516);
                            let _e2521 = lam_1[_e1497];
                            lam_1[_e1497] = bitcast<u32>((bitcast<f32>(_e2521) + (_e2509 * _e2517)));
                            pen_1[_e1525] = bitcast<u32>(min((_e2517 + (abs(_e2509) * 10000f)), 10000f));
                        }
                        let _e2540 = lam_1[_e1497];
                        storage_0_7_[(_e22 + 19u)] = bitcast<f32>(_e2540);
                        let _e2548 = pen_1[_e1525];
                        storage_0_7_[(_e22 + 22u)] = bitcast<f32>(_e2548);
                    }
                }
                case 9u: {
                }
                default: {
                    lane2_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    loop {
                        let _e2563 = lane2_u002e_sroa_u002e_0_u002e_0_;
                        let _e2567 = dual[((0u + 18u) + _e2563)];
                        let _e2572 = frames[(0u + _e2563)];
                        let _e2578 = dual[((0u + 35u) + _e2563)];
                        let _e2584 = frames[(_e1369 + _e2563)];
                        let _e2586 = (((bitcast<f32>(_e2567) + bitcast<f32>(_e2572)) - bitcast<f32>(_e2578)) - bitcast<f32>(_e2584));
                        let _e2590 = dual[((0u + 21u) + _e2563)];
                        let _e2595 = frames[(_e1384 + _e2563)];
                        let _e2601 = dual[((0u + 38u) + _e2563)];
                        let _e2607 = frames[(_e1399 + _e2563)];
                        let _e2609 = (((bitcast<f32>(_e2590) + bitcast<f32>(_e2595)) - bitcast<f32>(_e2601)) - bitcast<f32>(_e2607));
                        let _e2612 = dual[_e864];
                        if (_e2612 == 1u) {
                            let _e2618 = frames[(_e1414 + _e2563)];
                            let _e2624 = frames[(_e1429 + _e2563)];
                            _277_u002e_sink = (_e2609 + bitcast<f32>(_e2624));
                            _274_u002e_sink = (_e2586 + bitcast<f32>(_e2618));
                        } else {
                            _277_u002e_sink = _e2609;
                            _274_u002e_sink = _e2586;
                        }
                        let _e2632 = _277_u002e_sink;
                        let _e2634 = _274_u002e_sink;
                        let _e2637 = (_e2634 - (_e2632 * 0.99f));
                        if !((abs(_e2637) >= 0.0000001f)) {
                        } else {
                            let _e2642 = (0u + _e2563);
                            let _e2645 = pen_1[_e2642];
                            let _e2646 = bitcast<f32>(_e2645);
                            let _e2648 = (0u + _e2563);
                            let _e2651 = lam_1[_e2648];
                            lam_1[_e2648] = bitcast<u32>((bitcast<f32>(_e2651) + (_e2637 * _e2646)));
                            pen_1[_e2642] = bitcast<u32>(min((_e2646 + (abs(_e2637) * 10000f)), 10000000000f));
                        }
                        let _e2670 = lam_1[(0u + _e2563)];
                        storage_0_7_[(_e2563 + _e1474)] = bitcast<f32>(_e2670);
                        let _e2678 = pen_1[(0u + _e2563)];
                        storage_0_7_[(_e2563 + _e1502)] = bitcast<f32>(_e2678);
                        let _e2683 = (_e2563 + 1u);
                        if (_e2683 == 3u) {
                            break;
                        } else {
                            lane2_u002e_sroa_u002e_0_u002e_0_ = _e2683;
                            continue;
                        }
                    }
                }
            }
        }
    }
    let _e2689 = dual[_e864];
    if (_e2689 == 1u) {
        let _e2694 = dual[_e623];
        let _e2695 = bitcast<f32>(_e2694);
        let _e2700 = dual[(0u + 11u)];
        let _e2701 = bitcast<f32>(_e2700);
        let _e2706 = dual[(0u + 12u)];
        let _e2707 = bitcast<f32>(_e2706);
        let _e2712 = dual[(0u + 13u)];
        let _e2713 = bitcast<f32>(_e2712);
        let _e2716 = dual[_e1096];
        let _e2717 = bitcast<f32>(_e2716);
        let _e2722 = dual[(0u + 15u)];
        let _e2723 = bitcast<f32>(_e2722);
        let _e2728 = dual[(0u + 16u)];
        let _e2729 = bitcast<f32>(_e2728);
        let _e2734 = dual[(0u + 17u)];
        let _e2735 = bitcast<f32>(_e2734);
        let _e2738 = dual[_e708];
        let _e2739 = bitcast<f32>(_e2738);
        let _e2742 = dual[_e713];
        let _e2743 = bitcast<f32>(_e2742);
        let _e2746 = dual[_e718];
        let _e2747 = bitcast<f32>(_e2746);
        let _e2750 = dual[_e723];
        let _e2751 = bitcast<f32>(_e2750);
        let _e2758 = ((_e2707 * _e2743) + (((_e2713 * _e2739) - (_e2695 * _e2751)) - (_e2701 * _e2747)));
        let _e2765 = ((((_e2713 * _e2743) + (_e2695 * _e2747)) - (_e2701 * _e2751)) - (_e2707 * _e2739));
        let _e2772 = (((_e2701 * _e2739) + ((_e2713 * _e2747) - (_e2695 * _e2743))) - (_e2707 * _e2751));
        let _e2779 = ((_e2707 * _e2747) + ((_e2701 * _e2743) + ((_e2695 * _e2739) + (_e2713 * _e2751))));
        let _e2782 = dual[_e1104];
        let _e2783 = bitcast<f32>(_e2782);
        let _e2786 = dual[_e1106];
        let _e2787 = bitcast<f32>(_e2786);
        let _e2790 = dual[_e1108];
        let _e2791 = bitcast<f32>(_e2790);
        let _e2794 = dual[_e1110];
        let _e2795 = bitcast<f32>(_e2794);
        let _e2802 = ((_e2729 * _e2787) + (((_e2735 * _e2783) - (_e2717 * _e2795)) - (_e2723 * _e2791)));
        let _e2809 = ((((_e2735 * _e2787) + (_e2717 * _e2791)) - (_e2723 * _e2795)) - (_e2729 * _e2783));
        let _e2816 = (((_e2723 * _e2783) + ((_e2735 * _e2791) - (_e2717 * _e2787))) - (_e2729 * _e2795));
        let _e2823 = ((_e2729 * _e2791) + ((_e2723 * _e2787) + ((_e2717 * _e2783) + (_e2735 * _e2795))));
        let _e2826 = dual[0u];
        let _e2827 = bitcast<f32>(_e2826);
        let _e2830 = dual[_e849];
        let _e2831 = bitcast<f32>(_e2830);
        let _e2834 = dual[_e854];
        let _e2835 = bitcast<f32>(_e2834);
        let _e2838 = dual[_e859];
        let _e2839 = bitcast<f32>(_e2838);
        let _e2847 = ((_e2772 * _e2831) + (((_e2758 * _e2839) - (_e2779 * _e2827)) - (_e2765 * _e2835)));
        let _e2854 = ((((_e2758 * _e2835) - (_e2779 * _e2831)) + (_e2765 * _e2839)) - (_e2772 * _e2827));
        let _e2861 = ((_e2772 * _e2839) + ((_e2765 * _e2827) + ((_e2758 * -(_e2831)) - (_e2779 * _e2835))));
        let _e2868 = ((_e2772 * _e2835) + ((_e2765 * _e2831) + ((_e2758 * _e2827) + (_e2779 * _e2839))));
        let _e2870 = (_e2868 < 0f);
        let _e2874 = select(_e2861, -(_e2861), _e2870);
        let _e2875 = select(_e2854, -(_e2854), _e2870);
        let _e2876 = select(_e2847, -(_e2847), _e2870);
        let _e2878 = length(vec3<f32>(_e2876, _e2875, _e2874));
        if (_e2878 < 0.000000001f) {
            diff_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            diff_u002e_sroa_u002e_5_u002e_0_1 = 0f;
            diff_u002e_sroa_u002e_7_u002e_0_1 = 0f;
        } else {
            let _e2890 = (atan2(_e2878, abs(_e2868)) * 2f);
            diff_u002e_sroa_u002e_0_u002e_0_1 = ((_e2876 * _e2890) / _e2878);
            diff_u002e_sroa_u002e_5_u002e_0_1 = ((_e2875 * _e2890) / _e2878);
            diff_u002e_sroa_u002e_7_u002e_0_1 = ((_e2874 * _e2890) / _e2878);
        }
        let _e2901 = diff_u002e_sroa_u002e_0_u002e_0_1;
        let _e2903 = diff_u002e_sroa_u002e_5_u002e_0_1;
        let _e2905 = diff_u002e_sroa_u002e_7_u002e_0_1;
        let _e2908 = dual[0u];
        let _e2909 = bitcast<f32>(_e2908);
        let _e2912 = dual[_e849];
        let _e2913 = bitcast<f32>(_e2912);
        let _e2917 = dual[_e854];
        let _e2918 = bitcast<f32>(_e2917);
        let _e2921 = dual[_e859];
        let _e2922 = bitcast<f32>(_e2921);
        let _e2929 = ((_e2816 * _e2913) + (((_e2802 * _e2922) - (_e2823 * _e2909)) - (_e2809 * _e2918)));
        let _e2936 = ((((_e2802 * _e2918) - (_e2823 * _e2913)) + (_e2809 * _e2922)) - (_e2816 * _e2909));
        let _e2943 = ((_e2816 * _e2922) + ((_e2809 * _e2909) + ((_e2802 * -(_e2913)) - (_e2823 * _e2918))));
        let _e2950 = ((_e2816 * _e2918) + ((_e2809 * _e2913) + ((_e2802 * _e2909) + (_e2823 * _e2922))));
        let _e2952 = (_e2950 < 0f);
        let _e2956 = select(_e2943, -(_e2943), _e2952);
        let _e2957 = select(_e2936, -(_e2936), _e2952);
        let _e2958 = select(_e2929, -(_e2929), _e2952);
        let _e2960 = length(vec3<f32>(_e2958, _e2957, _e2956));
        if (_e2960 < 0.000000001f) {
            diff0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            diff0_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff0_u002e_sroa_u002e_7_u002e_0_ = 0f;
        } else {
            let _e2972 = (atan2(_e2960, abs(_e2950)) * 2f);
            diff0_u002e_sroa_u002e_0_u002e_0_ = (((_e2958 * _e2972) / _e2960) * 0.99f);
            diff0_u002e_sroa_u002e_5_u002e_0_ = (((_e2957 * _e2972) / _e2960) * 0.99f);
            diff0_u002e_sroa_u002e_7_u002e_0_ = (((_e2956 * _e2972) / _e2960) * 0.99f);
        }
        let _e2989 = diff0_u002e_sroa_u002e_0_u002e_0_;
        let _e2991 = diff0_u002e_sroa_u002e_5_u002e_0_;
        let _e2993 = diff0_u002e_sroa_u002e_7_u002e_0_;
        let _e2995 = (_e22 + 23u);
        let _e2998 = storage_0_7_[_e2995];
        let _e3003 = storage_0_7_[(_e22 + 24u)];
        let _e3008 = storage_0_7_[(_e22 + 25u)];
        let _e3010 = (_e22 + 26u);
        let _e3013 = storage_0_7_[_e3010];
        let _e3018 = storage_0_7_[(_e22 + 27u)];
        let _e3023 = storage_0_7_[(_e22 + 28u)];
        let _e3024 = (_e2901 - _e2989);
        if !((abs(_e3024) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_0_u002e_0_ = _e2998;
            pen_u002e_sroa_u002e_0_u002e_0_ = _e3013;
        } else {
            lam_u002e_sroa_u002e_0_u002e_0_ = (_e2998 + (_e3024 * _e3013));
            pen_u002e_sroa_u002e_0_u002e_0_ = min((_e3013 + (abs(_e3024) * 100f)), 10000000000f);
        }
        let _e3042 = lam_u002e_sroa_u002e_0_u002e_0_;
        let _e3044 = pen_u002e_sroa_u002e_0_u002e_0_;
        storage_0_7_[_e2995] = _e3042;
        storage_0_7_[_e3010] = _e3044;
        let _e3049 = (_e2903 - _e2991);
        if !((abs(_e3049) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_6_u002e_0_ = _e3003;
            pen_u002e_sroa_u002e_6_u002e_0_ = _e3018;
        } else {
            lam_u002e_sroa_u002e_6_u002e_0_ = (_e3003 + (_e3049 * _e3018));
            pen_u002e_sroa_u002e_6_u002e_0_ = min((_e3018 + (abs(_e3049) * 100f)), 10000000000f);
        }
        let _e3067 = lam_u002e_sroa_u002e_6_u002e_0_;
        let _e3069 = pen_u002e_sroa_u002e_6_u002e_0_;
        storage_0_7_[(_e22 + 24u)] = _e3067;
        storage_0_7_[(_e22 + 27u)] = _e3069;
        let _e3078 = (_e2905 - _e2993);
        if !((abs(_e3078) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_10_u002e_0_ = _e3008;
            pen_u002e_sroa_u002e_10_u002e_0_ = _e3023;
        } else {
            lam_u002e_sroa_u002e_10_u002e_0_ = (_e3008 + (_e3078 * _e3023));
            pen_u002e_sroa_u002e_10_u002e_0_ = min((_e3023 + (abs(_e3078) * 100f)), 10000000000f);
        }
        let _e3096 = lam_u002e_sroa_u002e_10_u002e_0_;
        let _e3098 = pen_u002e_sroa_u002e_10_u002e_0_;
        storage_0_7_[(_e22 + 25u)] = _e3096;
        storage_0_7_[(_e22 + 28u)] = _e3098;
    }
    let _e3109 = dual[_e864];
    switch _e3109 {
        case 2u, 3u: {
            let _e3112 = dual[_e868];
            let _e3116 = dual[_e873];
            let _e3120 = dual[_e878];
            let _e3124 = dual[_e883];
            let _e3128 = dual[_e888];
            let _e3132 = dual[_e893];
            axis_a_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3112);
            axis_a_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3116);
            axis_a_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e3120);
            axis_b_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3124);
            axis_b_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3128);
            axis_b_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e3132);
            let _e3141 = axis_a_u002e_sroa_u002e_0_u002e_0_;
            let _e3143 = axis_a_u002e_sroa_u002e_6_u002e_0_;
            let _e3145 = axis_a_u002e_sroa_u002e_7_u002e_0_;
            let _e3147 = axis_b_u002e_sroa_u002e_0_u002e_0_;
            let _e3149 = axis_b_u002e_sroa_u002e_6_u002e_0_;
            let _e3151 = axis_b_u002e_sroa_u002e_7_u002e_0_;
            let _e3154 = dual[_e623];
            let _e3155 = bitcast<f32>(_e3154);
            let _e3158 = dual[_e628];
            let _e3159 = bitcast<f32>(_e3158);
            let _e3162 = dual[_e633];
            let _e3163 = bitcast<f32>(_e3162);
            let _e3166 = dual[_e638];
            let _e3167 = bitcast<f32>(_e3166);
            let _e3172 = (((_e3145 * _e3159) - (_e3143 * _e3163)) + (_e3141 * _e3167));
            let _e3177 = (((_e3141 * _e3163) - (_e3145 * _e3155)) + (_e3143 * _e3167));
            let _e3182 = (((_e3143 * _e3155) - (_e3141 * _e3159)) + (_e3145 * _e3167));
            let _e3203 = dual[_e708];
            let _e3204 = bitcast<f32>(_e3203);
            let _e3207 = dual[_e713];
            let _e3208 = bitcast<f32>(_e3207);
            let _e3211 = dual[_e718];
            let _e3212 = bitcast<f32>(_e3211);
            let _e3215 = dual[_e723];
            let _e3216 = bitcast<f32>(_e3215);
            let _e3221 = (((_e3151 * _e3208) - (_e3149 * _e3212)) + (_e3147 * _e3216));
            let _e3226 = (((_e3147 * _e3212) - (_e3151 * _e3204)) + (_e3149 * _e3216));
            let _e3231 = (((_e3149 * _e3204) - (_e3147 * _e3208)) + (_e3151 * _e3216));
            let _e3252 = dual[_e1096];
            let _e3253 = bitcast<f32>(_e3252);
            let _e3256 = dual[_e1098];
            let _e3257 = bitcast<f32>(_e3256);
            let _e3260 = dual[_e1100];
            let _e3261 = bitcast<f32>(_e3260);
            let _e3264 = dual[_e1102];
            let _e3265 = bitcast<f32>(_e3264);
            let _e3270 = (((_e3145 * _e3257) - (_e3143 * _e3261)) + (_e3141 * _e3265));
            let _e3275 = (((_e3141 * _e3261) - (_e3145 * _e3253)) + (_e3143 * _e3265));
            let _e3280 = (((_e3143 * _e3253) - (_e3141 * _e3257)) + (_e3145 * _e3265));
            let _e3286 = (_e3141 + (((_e3257 * _e3280) - (_e3261 * _e3275)) * 2f));
            let _e3292 = (_e3143 + (((_e3261 * _e3270) - (_e3253 * _e3280)) * 2f));
            let _e3298 = (_e3145 + (((_e3253 * _e3275) - (_e3257 * _e3270)) * 2f));
            let _e3301 = dual[_e1104];
            let _e3302 = bitcast<f32>(_e3301);
            let _e3305 = dual[_e1106];
            let _e3306 = bitcast<f32>(_e3305);
            let _e3309 = dual[_e1108];
            let _e3310 = bitcast<f32>(_e3309);
            let _e3313 = dual[_e1110];
            let _e3314 = bitcast<f32>(_e3313);
            let _e3319 = (((_e3151 * _e3306) - (_e3149 * _e3310)) + (_e3147 * _e3314));
            let _e3324 = (((_e3147 * _e3310) - (_e3151 * _e3302)) + (_e3149 * _e3314));
            let _e3329 = (((_e3149 * _e3302) - (_e3147 * _e3306)) + (_e3151 * _e3314));
            let _e3350 = (abs(_e3286) < 0.9f);
            let _e3353 = select(0f, 1f, _e3350);
            let _e3356 = select(1f, 0f, _e3350);
            let _e3360 = ((_e3292 * 0f) - (_e3298 * _e3356));
            let _e3364 = ((_e3298 * _e3353) - (_e3286 * 0f));
            let _e3367 = ((_e3286 * _e3356) - (_e3292 * _e3353));
            let _e3369 = length(vec3<f32>(_e3360, _e3364, _e3367));
            if (_e3369 > 0.000000001f) {
                t1_u002e_sroa_u002e_0_u002e_0_1 = (_e3360 / _e3369);
                t1_u002e_sroa_u002e_6_u002e_0_1 = (_e3364 / _e3369);
                t1_u002e_sroa_u002e_9_u002e_0_1 = (_e3367 / _e3369);
            } else {
                t1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                t1_u002e_sroa_u002e_6_u002e_0_1 = 0f;
                t1_u002e_sroa_u002e_9_u002e_0_1 = 1f;
            }
            let _e3385 = t1_u002e_sroa_u002e_0_u002e_0_1;
            let _e3387 = t1_u002e_sroa_u002e_6_u002e_0_1;
            let _e3389 = t1_u002e_sroa_u002e_9_u002e_0_1;
            let _e3392 = ((_e3298 * _e3387) - (_e3292 * _e3389));
            let _e3395 = ((_e3286 * _e3389) - (_e3298 * _e3385));
            let _e3398 = ((_e3292 * _e3385) - (_e3286 * _e3387));
            let _e3400 = (_e22 + 23u);
            let _e3403 = storage_0_7_[_e3400];
            let _e3408 = storage_0_7_[(_e22 + 24u)];
            let _e3415 = (_e22 + 26u);
            let _e3418 = storage_0_7_[_e3415];
            let _e3423 = storage_0_7_[(_e22 + 27u)];
            let _e3429 = ((_e3141 + (((_e3159 * _e3182) - (_e3163 * _e3177)) * 2f)) - (_e3147 + (((_e3208 * _e3231) - (_e3212 * _e3226)) * 2f)));
            let _e3430 = ((_e3143 + (((_e3163 * _e3172) - (_e3155 * _e3182)) * 2f)) - (_e3149 + (((_e3212 * _e3221) - (_e3204 * _e3231)) * 2f)));
            let _e3431 = ((_e3145 + (((_e3155 * _e3177) - (_e3159 * _e3172)) * 2f)) - (_e3151 + (((_e3204 * _e3226) - (_e3208 * _e3221)) * 2f)));
            let _e3432 = (_e3286 - (_e3147 + (((_e3306 * _e3329) - (_e3310 * _e3324)) * 2f)));
            let _e3433 = (_e3292 - (_e3149 + (((_e3310 * _e3319) - (_e3302 * _e3329)) * 2f)));
            let _e3434 = (_e3298 - (_e3151 + (((_e3302 * _e3324) - (_e3306 * _e3319)) * 2f)));
            let _e3443 = (dot(vec3<f32>(_e3385, _e3387, _e3389), vec3<f32>(_e3429, _e3430, _e3431)) - (dot(vec3<f32>(_e3385, _e3387, _e3389), vec3<f32>(_e3432, _e3433, _e3434)) * 0.99f));
            if !((abs(_e3443) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_0_u002e_0_1 = _e3403;
                pen_u002e_sroa_u002e_0_u002e_0_1 = _e3418;
            } else {
                lam_u002e_sroa_u002e_0_u002e_0_1 = ((_e3443 * _e3418) + _e3403);
                pen_u002e_sroa_u002e_0_u002e_0_1 = min((_e3418 + (abs(_e3443) * 100f)), 10000000000f);
            }
            let _e3461 = lam_u002e_sroa_u002e_0_u002e_0_1;
            let _e3463 = pen_u002e_sroa_u002e_0_u002e_0_1;
            storage_0_7_[_e3400] = _e3461;
            storage_0_7_[_e3415] = _e3463;
            let _e3476 = (dot(vec3<f32>(_e3392, _e3395, _e3398), vec3<f32>(_e3429, _e3430, _e3431)) - (dot(vec3<f32>(_e3392, _e3395, _e3398), vec3<f32>(_e3432, _e3433, _e3434)) * 0.99f));
            if !((abs(_e3476) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_6_u002e_0_1 = _e3408;
                pen_u002e_sroa_u002e_6_u002e_0_1 = _e3423;
            } else {
                lam_u002e_sroa_u002e_6_u002e_0_1 = ((_e3476 * _e3423) + _e3408);
                pen_u002e_sroa_u002e_6_u002e_0_1 = min((_e3423 + (abs(_e3476) * 100f)), 10000000000f);
            }
            let _e3494 = lam_u002e_sroa_u002e_6_u002e_0_1;
            let _e3496 = pen_u002e_sroa_u002e_6_u002e_0_1;
            storage_0_7_[(_e22 + 24u)] = _e3494;
            storage_0_7_[(_e22 + 27u)] = _e3496;
        }
        case 8u: {
            let _e3507 = dual[_e942];
            let _e3511 = dual[_e947];
            let _e3515 = dual[_e952];
            let _e3519 = dual[_e957];
            let _e3523 = dual[_e962];
            let _e3527 = dual[_e967];
            axis_a_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3507);
            axis_a_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3511);
            axis_a_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e3515);
            axis_b_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3519);
            axis_b_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e3523);
            axis_b_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e3527);
            let _e3536 = axis_a_u002e_sroa_u002e_0_u002e_0_;
            let _e3538 = axis_a_u002e_sroa_u002e_6_u002e_0_;
            let _e3540 = axis_a_u002e_sroa_u002e_7_u002e_0_;
            let _e3542 = axis_b_u002e_sroa_u002e_0_u002e_0_;
            let _e3544 = axis_b_u002e_sroa_u002e_6_u002e_0_;
            let _e3546 = axis_b_u002e_sroa_u002e_7_u002e_0_;
            let _e3549 = dual[_e623];
            let _e3550 = bitcast<f32>(_e3549);
            let _e3553 = dual[_e628];
            let _e3554 = bitcast<f32>(_e3553);
            let _e3557 = dual[_e633];
            let _e3558 = bitcast<f32>(_e3557);
            let _e3561 = dual[_e638];
            let _e3562 = bitcast<f32>(_e3561);
            let _e3567 = (((_e3540 * _e3554) - (_e3538 * _e3558)) + (_e3536 * _e3562));
            let _e3572 = (((_e3536 * _e3558) - (_e3540 * _e3550)) + (_e3538 * _e3562));
            let _e3577 = (((_e3538 * _e3550) - (_e3536 * _e3554)) + (_e3540 * _e3562));
            let _e3598 = dual[_e708];
            let _e3599 = bitcast<f32>(_e3598);
            let _e3602 = dual[_e713];
            let _e3603 = bitcast<f32>(_e3602);
            let _e3606 = dual[_e718];
            let _e3607 = bitcast<f32>(_e3606);
            let _e3610 = dual[_e723];
            let _e3611 = bitcast<f32>(_e3610);
            let _e3616 = (((_e3546 * _e3603) - (_e3544 * _e3607)) + (_e3542 * _e3611));
            let _e3621 = (((_e3542 * _e3607) - (_e3546 * _e3599)) + (_e3544 * _e3611));
            let _e3626 = (((_e3544 * _e3599) - (_e3542 * _e3603)) + (_e3546 * _e3611));
            let _e3647 = dual[_e1096];
            let _e3648 = bitcast<f32>(_e3647);
            let _e3651 = dual[_e1098];
            let _e3652 = bitcast<f32>(_e3651);
            let _e3655 = dual[_e1100];
            let _e3656 = bitcast<f32>(_e3655);
            let _e3659 = dual[_e1102];
            let _e3660 = bitcast<f32>(_e3659);
            let _e3665 = (((_e3540 * _e3652) - (_e3538 * _e3656)) + (_e3536 * _e3660));
            let _e3670 = (((_e3536 * _e3656) - (_e3540 * _e3648)) + (_e3538 * _e3660));
            let _e3675 = (((_e3538 * _e3648) - (_e3536 * _e3652)) + (_e3540 * _e3660));
            let _e3681 = (_e3536 + (((_e3652 * _e3675) - (_e3656 * _e3670)) * 2f));
            let _e3687 = (_e3538 + (((_e3656 * _e3665) - (_e3648 * _e3675)) * 2f));
            let _e3693 = (_e3540 + (((_e3648 * _e3670) - (_e3652 * _e3665)) * 2f));
            let _e3696 = dual[_e1104];
            let _e3697 = bitcast<f32>(_e3696);
            let _e3700 = dual[_e1106];
            let _e3701 = bitcast<f32>(_e3700);
            let _e3704 = dual[_e1108];
            let _e3705 = bitcast<f32>(_e3704);
            let _e3708 = dual[_e1110];
            let _e3709 = bitcast<f32>(_e3708);
            let _e3714 = (((_e3546 * _e3701) - (_e3544 * _e3705)) + (_e3542 * _e3709));
            let _e3719 = (((_e3542 * _e3705) - (_e3546 * _e3697)) + (_e3544 * _e3709));
            let _e3724 = (((_e3544 * _e3697) - (_e3542 * _e3701)) + (_e3546 * _e3709));
            let _e3745 = (abs(_e3681) < 0.9f);
            let _e3748 = select(0f, 1f, _e3745);
            let _e3751 = select(1f, 0f, _e3745);
            let _e3755 = ((_e3687 * 0f) - (_e3693 * _e3751));
            let _e3759 = ((_e3693 * _e3748) - (_e3681 * 0f));
            let _e3762 = ((_e3681 * _e3751) - (_e3687 * _e3748));
            let _e3764 = length(vec3<f32>(_e3755, _e3759, _e3762));
            if (_e3764 > 0.000000001f) {
                t1_u002e_sroa_u002e_0_u002e_0_1 = (_e3755 / _e3764);
                t1_u002e_sroa_u002e_6_u002e_0_1 = (_e3759 / _e3764);
                t1_u002e_sroa_u002e_9_u002e_0_1 = (_e3762 / _e3764);
            } else {
                t1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                t1_u002e_sroa_u002e_6_u002e_0_1 = 0f;
                t1_u002e_sroa_u002e_9_u002e_0_1 = 1f;
            }
            let _e3780 = t1_u002e_sroa_u002e_0_u002e_0_1;
            let _e3782 = t1_u002e_sroa_u002e_6_u002e_0_1;
            let _e3784 = t1_u002e_sroa_u002e_9_u002e_0_1;
            let _e3787 = ((_e3693 * _e3782) - (_e3687 * _e3784));
            let _e3790 = ((_e3681 * _e3784) - (_e3693 * _e3780));
            let _e3793 = ((_e3687 * _e3780) - (_e3681 * _e3782));
            let _e3795 = (_e22 + 23u);
            let _e3798 = storage_0_7_[_e3795];
            let _e3803 = storage_0_7_[(_e22 + 24u)];
            let _e3810 = (_e22 + 26u);
            let _e3813 = storage_0_7_[_e3810];
            let _e3818 = storage_0_7_[(_e22 + 27u)];
            let _e3824 = ((_e3536 + (((_e3554 * _e3577) - (_e3558 * _e3572)) * 2f)) - (_e3542 + (((_e3603 * _e3626) - (_e3607 * _e3621)) * 2f)));
            let _e3825 = ((_e3538 + (((_e3558 * _e3567) - (_e3550 * _e3577)) * 2f)) - (_e3544 + (((_e3607 * _e3616) - (_e3599 * _e3626)) * 2f)));
            let _e3826 = ((_e3540 + (((_e3550 * _e3572) - (_e3554 * _e3567)) * 2f)) - (_e3546 + (((_e3599 * _e3621) - (_e3603 * _e3616)) * 2f)));
            let _e3827 = (_e3681 - (_e3542 + (((_e3701 * _e3724) - (_e3705 * _e3719)) * 2f)));
            let _e3828 = (_e3687 - (_e3544 + (((_e3705 * _e3714) - (_e3697 * _e3724)) * 2f)));
            let _e3829 = (_e3693 - (_e3546 + (((_e3697 * _e3719) - (_e3701 * _e3714)) * 2f)));
            let _e3838 = (dot(vec3<f32>(_e3780, _e3782, _e3784), vec3<f32>(_e3824, _e3825, _e3826)) - (dot(vec3<f32>(_e3780, _e3782, _e3784), vec3<f32>(_e3827, _e3828, _e3829)) * 0.99f));
            if !((abs(_e3838) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_0_u002e_0_1 = _e3798;
                pen_u002e_sroa_u002e_0_u002e_0_1 = _e3813;
            } else {
                lam_u002e_sroa_u002e_0_u002e_0_1 = ((_e3838 * _e3813) + _e3798);
                pen_u002e_sroa_u002e_0_u002e_0_1 = min((_e3813 + (abs(_e3838) * 100f)), 10000000000f);
            }
            let _e3856 = lam_u002e_sroa_u002e_0_u002e_0_1;
            let _e3858 = pen_u002e_sroa_u002e_0_u002e_0_1;
            storage_0_7_[_e3795] = _e3856;
            storage_0_7_[_e3810] = _e3858;
            let _e3871 = (dot(vec3<f32>(_e3787, _e3790, _e3793), vec3<f32>(_e3824, _e3825, _e3826)) - (dot(vec3<f32>(_e3787, _e3790, _e3793), vec3<f32>(_e3827, _e3828, _e3829)) * 0.99f));
            if !((abs(_e3871) >= 0.0000001f)) {
                lam_u002e_sroa_u002e_6_u002e_0_1 = _e3803;
                pen_u002e_sroa_u002e_6_u002e_0_1 = _e3818;
            } else {
                lam_u002e_sroa_u002e_6_u002e_0_1 = ((_e3871 * _e3818) + _e3803);
                pen_u002e_sroa_u002e_6_u002e_0_1 = min((_e3818 + (abs(_e3871) * 100f)), 10000000000f);
            }
            let _e3889 = lam_u002e_sroa_u002e_6_u002e_0_1;
            let _e3891 = pen_u002e_sroa_u002e_6_u002e_0_1;
            storage_0_7_[(_e22 + 24u)] = _e3889;
            storage_0_7_[(_e22 + 27u)] = _e3891;
        }
        default: {
        }
    }
    let _e3902 = dual[_e903];
    let _e3906 = dual[_e908];
    if !((bitcast<f32>(_e3902) <= bitcast<f32>(_e3906))) {
    } else {
        let _e3912 = dual[_e864];
        switch _e3912 {
            case 2u: {
                let _e3915 = dual[_e623];
                let _e3916 = bitcast<f32>(_e3915);
                let _e3919 = dual[_e628];
                let _e3920 = bitcast<f32>(_e3919);
                let _e3923 = dual[_e633];
                let _e3924 = bitcast<f32>(_e3923);
                let _e3927 = dual[_e638];
                let _e3928 = bitcast<f32>(_e3927);
                let _e3931 = dual[_e708];
                let _e3932 = bitcast<f32>(_e3931);
                let _e3935 = dual[_e713];
                let _e3936 = bitcast<f32>(_e3935);
                let _e3939 = dual[_e718];
                let _e3940 = bitcast<f32>(_e3939);
                let _e3943 = dual[_e723];
                let _e3944 = bitcast<f32>(_e3943);
                let _e3947 = dual[_e868];
                let _e3948 = bitcast<f32>(_e3947);
                let _e3951 = dual[_e873];
                let _e3952 = bitcast<f32>(_e3951);
                let _e3955 = dual[_e878];
                let _e3956 = bitcast<f32>(_e3955);
                let _e3990 = (atan2(dot(vec3<f32>(((_e3924 * _e3936) + (((_e3928 * _e3932) - (_e3916 * _e3944)) - (_e3920 * _e3940))), ((((_e3928 * _e3936) + (_e3916 * _e3940)) - (_e3920 * _e3944)) - (_e3924 * _e3932)), (((_e3920 * _e3932) + ((_e3928 * _e3940) - (_e3916 * _e3936))) - (_e3924 * _e3944))), vec3<f32>(_e3948, _e3952, _e3956)), ((_e3924 * _e3940) + ((_e3920 * _e3936) + ((_e3916 * _e3932) + (_e3928 * _e3944))))) * 2f);
                let _e4001 = dual[_e898];
                let _e4002 = bitcast<f32>(_e4001);
                let _e4003 = ((_e3990 - (floor(((_e3990 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e4002);
                let _e4011 = (_e4003 - (floor(((_e4003 + 3.1415927f) / 6.2831855f)) * 6.2831855f));
                let _e4014 = dual[_e903];
                let _e4015 = bitcast<f32>(_e4014);
                let _e4018 = dual[_e908];
                let _e4019 = bitcast<f32>(_e4018);
                let _e4022 = dual[_e913];
                let _e4023 = bitcast<f32>(_e4022);
                let _e4027 = !((_e4011 <= (_e4015 + 0.005f)));
                let _e4031 = !((_e4011 >= (_e4019 + -0.005f)));
                if (_e4027 & _e4031) {
                    if (_e4023 < 0f) {
                        state_u002e_sroa_u002e_0_u002e_0_2 = 1u;
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_2 = select(0u, 2u, (_e4023 > 0f));
                    }
                } else {
                    state_u002e_sroa_u002e_0_u002e_0_2 = select(1u, select(2u, 0u, _e4031), _e4027);
                }
                let _e4050 = state_u002e_sroa_u002e_0_u002e_0_2;
                if (_e4050 == 0u) {
                    storage_0_7_[_e426] = 0f;
                } else {
                    let _e4057 = (_e4050 == 1u);
                    let _e4060 = dual[_e1096];
                    let _e4061 = bitcast<f32>(_e4060);
                    let _e4064 = dual[_e1098];
                    let _e4065 = bitcast<f32>(_e4064);
                    let _e4068 = dual[_e1100];
                    let _e4069 = bitcast<f32>(_e4068);
                    let _e4072 = dual[_e1102];
                    let _e4073 = bitcast<f32>(_e4072);
                    let _e4076 = dual[_e1104];
                    let _e4077 = bitcast<f32>(_e4076);
                    let _e4080 = dual[_e1106];
                    let _e4081 = bitcast<f32>(_e4080);
                    let _e4084 = dual[_e1108];
                    let _e4085 = bitcast<f32>(_e4084);
                    let _e4088 = dual[_e1110];
                    let _e4089 = bitcast<f32>(_e4088);
                    let _e4123 = (atan2(dot(vec3<f32>(((_e4069 * _e4081) + (((_e4073 * _e4077) - (_e4061 * _e4089)) - (_e4065 * _e4085))), ((((_e4073 * _e4081) + (_e4061 * _e4085)) - (_e4065 * _e4089)) - (_e4069 * _e4077)), (((_e4065 * _e4077) + ((_e4073 * _e4085) - (_e4061 * _e4081))) - (_e4069 * _e4089))), vec3<f32>(_e3948, _e3952, _e3956)), ((_e4069 * _e4085) + ((_e4065 * _e4081) + ((_e4061 * _e4077) + (_e4073 * _e4089))))) * 2f);
                    let _e4132 = ((_e4123 - (floor(((_e4123 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e4002);
                    let _e4141 = select(_e4019, _e4015, _e4057);
                    let _e4142 = ((_e4132 - (floor(((_e4132 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e4141);
                    if _e4057 {
                        violation_u002e_sroa_u002e_0_u002e_0_2 = min(_e4142, 0f);
                    } else {
                        violation_u002e_sroa_u002e_0_u002e_0_2 = max(_e4142, 0f);
                    }
                    let _e4150 = violation_u002e_sroa_u002e_0_u002e_0_2;
                    let _e4154 = ((_e4011 - _e4141) - (_e4150 * 0.99f));
                    if !((abs(_e4154) >= 0.0000001f)) {
                    } else {
                        let _e4160 = (_e22 + 28u);
                        let _e4163 = storage_0_7_[_e4160];
                        let _e4165 = (_e4023 + (_e4154 * _e4163));
                        if _e4057 {
                            dual_u002e_sroa_u002e_0_u002e_0_ = min(_e4165, 0f);
                        } else {
                            dual_u002e_sroa_u002e_0_u002e_0_ = max(_e4165, 0f);
                        }
                        let _e4173 = dual_u002e_sroa_u002e_0_u002e_0_;
                        storage_0_7_[_e426] = _e4173;
                        storage_0_7_[_e4160] = min((_e4163 + (abs(_e4154) * 100f)), 10000f);
                    }
                }
            }
            case 3u: {
                let _e4186 = dual[_e623];
                let _e4187 = bitcast<f32>(_e4186);
                let _e4190 = dual[_e628];
                let _e4191 = bitcast<f32>(_e4190);
                let _e4194 = dual[_e633];
                let _e4195 = bitcast<f32>(_e4194);
                let _e4198 = dual[_e638];
                let _e4199 = bitcast<f32>(_e4198);
                let _e4202 = dual[_e868];
                let _e4203 = bitcast<f32>(_e4202);
                let _e4206 = dual[_e873];
                let _e4207 = bitcast<f32>(_e4206);
                let _e4210 = dual[_e878];
                let _e4211 = bitcast<f32>(_e4210);
                let _e4216 = ((_e4199 * _e4203) + ((_e4191 * _e4211) - (_e4195 * _e4207)));
                let _e4221 = ((_e4199 * _e4207) + ((_e4195 * _e4203) - (_e4187 * _e4211)));
                let _e4226 = (((_e4187 * _e4207) - (_e4191 * _e4203)) + (_e4199 * _e4211));
                let _e4232 = (_e4203 + (((_e4191 * _e4226) - (_e4195 * _e4221)) * 2f));
                let _e4238 = (_e4207 + (((_e4195 * _e4216) - (_e4187 * _e4226)) * 2f));
                let _e4244 = (_e4211 + (((_e4187 * _e4221) - (_e4191 * _e4216)) * 2f));
                let _e4246 = length(vec3<f32>(_e4232, _e4238, _e4244));
                if (_e4246 > 0.000000001f) {
                    wa_u002e_sroa_u002e_0_u002e_0_ = (_e4232 / _e4246);
                    wa_u002e_sroa_u002e_6_u002e_0_ = (_e4238 / _e4246);
                    wa_u002e_sroa_u002e_8_u002e_0_ = (_e4244 / _e4246);
                } else {
                    wa_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    wa_u002e_sroa_u002e_6_u002e_0_ = 0f;
                    wa_u002e_sroa_u002e_8_u002e_0_ = 1f;
                }
                let _e4262 = wa_u002e_sroa_u002e_0_u002e_0_;
                let _e4264 = wa_u002e_sroa_u002e_6_u002e_0_;
                let _e4266 = wa_u002e_sroa_u002e_8_u002e_0_;
                let _e4269 = dual[_e623];
                let _e4270 = bitcast<f32>(_e4269);
                let _e4273 = dual[_e628];
                let _e4274 = bitcast<f32>(_e4273);
                let _e4277 = dual[_e633];
                let _e4278 = bitcast<f32>(_e4277);
                let _e4281 = dual[_e638];
                let _e4282 = bitcast<f32>(_e4281);
                let _e4285 = dual[_e801];
                let _e4286 = bitcast<f32>(_e4285);
                let _e4289 = dual[_e806];
                let _e4290 = bitcast<f32>(_e4289);
                let _e4293 = dual[_e811];
                let _e4294 = bitcast<f32>(_e4293);
                let _e4299 = ((_e4282 * _e4286) + ((_e4274 * _e4294) - (_e4278 * _e4290)));
                let _e4304 = ((_e4282 * _e4290) + ((_e4278 * _e4286) - (_e4270 * _e4294)));
                let _e4309 = (((_e4270 * _e4290) - (_e4274 * _e4286)) + (_e4282 * _e4294));
                let _e4330 = dual[_e708];
                let _e4331 = bitcast<f32>(_e4330);
                let _e4334 = dual[_e713];
                let _e4335 = bitcast<f32>(_e4334);
                let _e4338 = dual[_e718];
                let _e4339 = bitcast<f32>(_e4338);
                let _e4342 = dual[_e723];
                let _e4343 = bitcast<f32>(_e4342);
                let _e4346 = dual[_e816];
                let _e4347 = bitcast<f32>(_e4346);
                let _e4350 = dual[_e821];
                let _e4351 = bitcast<f32>(_e4350);
                let _e4354 = dual[_e826];
                let _e4355 = bitcast<f32>(_e4354);
                let _e4360 = ((_e4343 * _e4347) + ((_e4335 * _e4355) - (_e4339 * _e4351)));
                let _e4365 = ((_e4343 * _e4351) + ((_e4339 * _e4347) - (_e4331 * _e4355)));
                let _e4370 = (((_e4331 * _e4351) - (_e4335 * _e4347)) + (_e4343 * _e4355));
                let _e4393 = dual[(0u + 35u)];
                let _e4400 = dual[(0u + 18u)];
                let _e4408 = dual[(0u + 36u)];
                let _e4415 = dual[(0u + 19u)];
                let _e4423 = dual[(0u + 37u)];
                let _e4430 = dual[(0u + 20u)];
                let _e4439 = dual[_e898];
                let _e4440 = bitcast<f32>(_e4439);
                let _e4441 = (dot(vec3<f32>(_e4262, _e4264, _e4266), vec3<f32>((((bitcast<f32>(_e4393) + (_e4347 + (((_e4335 * _e4370) - (_e4339 * _e4365)) * 2f))) - bitcast<f32>(_e4400)) - (_e4286 + (((_e4274 * _e4309) - (_e4278 * _e4304)) * 2f))), (((bitcast<f32>(_e4408) + (_e4351 + (((_e4339 * _e4360) - (_e4331 * _e4370)) * 2f))) - bitcast<f32>(_e4415)) - (_e4290 + (((_e4278 * _e4299) - (_e4270 * _e4309)) * 2f))), (((bitcast<f32>(_e4423) + (_e4355 + (((_e4331 * _e4365) - (_e4335 * _e4360)) * 2f))) - bitcast<f32>(_e4430)) - (_e4294 + (((_e4270 * _e4304) - (_e4274 * _e4299)) * 2f))))) - _e4440);
                let _e4444 = dual[_e903];
                let _e4445 = bitcast<f32>(_e4444);
                let _e4448 = dual[_e908];
                let _e4449 = bitcast<f32>(_e4448);
                let _e4452 = dual[_e913];
                let _e4453 = bitcast<f32>(_e4452);
                let _e4457 = !((_e4441 <= (_e4445 + 0.002f)));
                let _e4461 = !((_e4441 >= (_e4449 + -0.002f)));
                if (_e4457 & _e4461) {
                    if (_e4453 < 0f) {
                        state_u002e_sroa_u002e_0_u002e_0_ = 1u;
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_ = select(0u, 2u, (_e4453 > 0f));
                    }
                } else {
                    state_u002e_sroa_u002e_0_u002e_0_ = select(1u, select(2u, 0u, _e4461), _e4457);
                }
                let _e4480 = state_u002e_sroa_u002e_0_u002e_0_;
                if (_e4480 == 0u) {
                    storage_0_7_[_e426] = 0f;
                } else {
                    let _e4487 = (_e4480 == 1u);
                    let _e4490 = dual[_e1096];
                    let _e4491 = bitcast<f32>(_e4490);
                    let _e4494 = dual[_e1098];
                    let _e4495 = bitcast<f32>(_e4494);
                    let _e4498 = dual[_e1100];
                    let _e4499 = bitcast<f32>(_e4498);
                    let _e4502 = dual[_e1102];
                    let _e4503 = bitcast<f32>(_e4502);
                    let _e4506 = dual[_e868];
                    let _e4507 = bitcast<f32>(_e4506);
                    let _e4510 = dual[_e873];
                    let _e4511 = bitcast<f32>(_e4510);
                    let _e4514 = dual[_e878];
                    let _e4515 = bitcast<f32>(_e4514);
                    let _e4520 = ((_e4503 * _e4507) + ((_e4495 * _e4515) - (_e4499 * _e4511)));
                    let _e4525 = ((_e4503 * _e4511) + ((_e4499 * _e4507) - (_e4491 * _e4515)));
                    let _e4530 = (((_e4491 * _e4511) - (_e4495 * _e4507)) + (_e4503 * _e4515));
                    let _e4536 = (_e4507 + (((_e4495 * _e4530) - (_e4499 * _e4525)) * 2f));
                    let _e4542 = (_e4511 + (((_e4499 * _e4520) - (_e4491 * _e4530)) * 2f));
                    let _e4548 = (_e4515 + (((_e4491 * _e4525) - (_e4495 * _e4520)) * 2f));
                    let _e4550 = length(vec3<f32>(_e4536, _e4542, _e4548));
                    if (_e4550 > 0.000000001f) {
                        axis0_u002e_sroa_u002e_0_u002e_0_1 = (_e4536 / _e4550);
                        axis0_u002e_sroa_u002e_5_u002e_0_1 = (_e4542 / _e4550);
                        axis0_u002e_sroa_u002e_7_u002e_0_1 = (_e4548 / _e4550);
                    } else {
                        axis0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        axis0_u002e_sroa_u002e_5_u002e_0_1 = 0f;
                        axis0_u002e_sroa_u002e_7_u002e_0_1 = 1f;
                    }
                    let _e4566 = axis0_u002e_sroa_u002e_0_u002e_0_1;
                    let _e4568 = axis0_u002e_sroa_u002e_5_u002e_0_1;
                    let _e4570 = axis0_u002e_sroa_u002e_7_u002e_0_1;
                    let _e4573 = dual[_e1096];
                    let _e4574 = bitcast<f32>(_e4573);
                    let _e4577 = dual[_e1098];
                    let _e4578 = bitcast<f32>(_e4577);
                    let _e4581 = dual[_e1100];
                    let _e4582 = bitcast<f32>(_e4581);
                    let _e4585 = dual[_e1102];
                    let _e4586 = bitcast<f32>(_e4585);
                    let _e4591 = (((_e4294 * _e4578) - (_e4290 * _e4582)) + (_e4286 * _e4586));
                    let _e4596 = (((_e4286 * _e4582) - (_e4294 * _e4574)) + (_e4290 * _e4586));
                    let _e4601 = (((_e4290 * _e4574) - (_e4286 * _e4578)) + (_e4294 * _e4586));
                    let _e4622 = dual[_e1104];
                    let _e4623 = bitcast<f32>(_e4622);
                    let _e4626 = dual[_e1106];
                    let _e4627 = bitcast<f32>(_e4626);
                    let _e4630 = dual[_e1108];
                    let _e4631 = bitcast<f32>(_e4630);
                    let _e4634 = dual[_e1110];
                    let _e4635 = bitcast<f32>(_e4634);
                    let _e4640 = (((_e4355 * _e4627) - (_e4351 * _e4631)) + (_e4347 * _e4635));
                    let _e4645 = (((_e4347 * _e4631) - (_e4355 * _e4623)) + (_e4351 * _e4635));
                    let _e4650 = (((_e4351 * _e4623) - (_e4347 * _e4627)) + (_e4355 * _e4635));
                    let _e4673 = dual[(0u + 38u)];
                    let _e4680 = dual[(0u + 21u)];
                    let _e4688 = dual[(0u + 39u)];
                    let _e4695 = dual[(0u + 22u)];
                    let _e4703 = dual[(0u + 40u)];
                    let _e4710 = dual[(0u + 23u)];
                    let _e4718 = select(_e4449, _e4445, _e4487);
                    let _e4719 = ((dot(vec3<f32>(_e4566, _e4568, _e4570), vec3<f32>((((bitcast<f32>(_e4673) + (_e4347 + (((_e4627 * _e4650) - (_e4631 * _e4645)) * 2f))) - bitcast<f32>(_e4680)) - (_e4286 + (((_e4578 * _e4601) - (_e4582 * _e4596)) * 2f))), (((bitcast<f32>(_e4688) + (_e4351 + (((_e4631 * _e4640) - (_e4623 * _e4650)) * 2f))) - bitcast<f32>(_e4695)) - (_e4290 + (((_e4582 * _e4591) - (_e4574 * _e4601)) * 2f))), (((bitcast<f32>(_e4703) + (_e4355 + (((_e4623 * _e4645) - (_e4627 * _e4640)) * 2f))) - bitcast<f32>(_e4710)) - (_e4294 + (((_e4574 * _e4596) - (_e4578 * _e4591)) * 2f))))) - _e4440) - _e4718);
                    if _e4487 {
                        violation_u002e_sroa_u002e_0_u002e_0_ = min(_e4719, 0f);
                    } else {
                        violation_u002e_sroa_u002e_0_u002e_0_ = max(_e4719, 0f);
                    }
                    let _e4727 = violation_u002e_sroa_u002e_0_u002e_0_;
                    let _e4731 = ((_e4441 - _e4718) - (_e4727 * 0.99f));
                    if !((abs(_e4731) >= 0.0000001f)) {
                    } else {
                        let _e4737 = (_e22 + 22u);
                        let _e4740 = storage_0_7_[_e4737];
                        let _e4742 = (_e4453 + (_e4731 * _e4740));
                        if _e4487 {
                            dual2_u002e_sroa_u002e_0_u002e_0_ = min(_e4742, 0f);
                        } else {
                            dual2_u002e_sroa_u002e_0_u002e_0_ = max(_e4742, 0f);
                        }
                        let _e4750 = dual2_u002e_sroa_u002e_0_u002e_0_;
                        storage_0_7_[_e426] = _e4750;
                        storage_0_7_[_e4737] = min((_e4740 + (abs(_e4731) * 10000f)), 10000f);
                    }
                }
            }
            default: {
            }
        }
    }
    let _e4763 = dual[_e864];
    if (_e4763 == 9u) {
        let _e4768 = storage_0_7_[_e1474];
        let _e4771 = storage_0_7_[_e1479];
        let _e4774 = storage_0_7_[_e1484];
        lam[0u] = bitcast<u32>(_e4768);
        lam[(0u + 1u)] = bitcast<u32>(_e4771);
        lam[(0u + 2u)] = bitcast<u32>(_e4774);
        let _e4790 = storage_0_7_[_e1502];
        let _e4793 = storage_0_7_[_e1507];
        let _e4796 = storage_0_7_[_e1512];
        pen[0u] = bitcast<u32>(_e4790);
        pen[(0u + 1u)] = bitcast<u32>(_e4793);
        pen[(0u + 2u)] = bitcast<u32>(_e4796);
        let _e4818 = dual[(0u + 35u)];
        let _e4824 = dual[(0u + 18u)];
        let _e4830 = dual[(0u + 36u)];
        let _e4836 = dual[(0u + 19u)];
        let _e4842 = dual[(0u + 37u)];
        let _e4848 = dual[(0u + 20u)];
        let _e4854 = dual[(0u + 38u)];
        let _e4860 = dual[(0u + 21u)];
        let _e4866 = dual[(0u + 39u)];
        let _e4872 = dual[(0u + 22u)];
        let _e4878 = dual[(0u + 40u)];
        let _e4884 = dual[(0u + 23u)];
        sroa_u002e_0_u002e_0_ = 0u;
        loop {
            let _e4889 = sroa_u002e_0_u002e_0_;
            e[0u] = 0u;
            e[(0u + 1u)] = 0u;
            e[(0u + 2u)] = 0u;
            e[(0u + _e4889)] = bitcast<u32>(1f);
            let _e4908 = dual[_e623];
            let _e4909 = bitcast<f32>(_e4908);
            let _e4912 = dual[_e628];
            let _e4913 = bitcast<f32>(_e4912);
            let _e4916 = dual[_e633];
            let _e4917 = bitcast<f32>(_e4916);
            let _e4920 = dual[_e638];
            let _e4921 = bitcast<f32>(_e4920);
            let _e4924 = e[0u];
            let _e4925 = bitcast<f32>(_e4924);
            let _e4928 = e[(0u + 1u)];
            let _e4929 = bitcast<f32>(_e4928);
            let _e4932 = e[(0u + 2u)];
            let _e4933 = bitcast<f32>(_e4932);
            let _e4938 = ((_e4921 * _e4925) + ((_e4913 * _e4933) - (_e4917 * _e4929)));
            let _e4943 = ((_e4921 * _e4929) + ((_e4917 * _e4925) - (_e4909 * _e4933)));
            let _e4948 = (((_e4909 * _e4929) - (_e4913 * _e4925)) + (_e4921 * _e4933));
            let _e4954 = (_e4925 + (((_e4913 * _e4948) - (_e4917 * _e4943)) * 2f));
            let _e4960 = (_e4929 + (((_e4917 * _e4938) - (_e4909 * _e4948)) * 2f));
            let _e4966 = (_e4933 + (((_e4909 * _e4943) - (_e4913 * _e4938)) * 2f));
            let _e4968 = length(vec3<f32>(_e4954, _e4960, _e4966));
            if (_e4968 > 0.000000001f) {
                dir_u002e_sroa_u002e_0_u002e_0_ = (_e4954 / _e4968);
                dir_u002e_sroa_u002e_5_u002e_0_ = (_e4960 / _e4968);
                dir_u002e_sroa_u002e_7_u002e_0_ = (_e4966 / _e4968);
            } else {
                dir_u002e_sroa_u002e_0_u002e_0_ = _e4925;
                dir_u002e_sroa_u002e_5_u002e_0_ = _e4929;
                dir_u002e_sroa_u002e_7_u002e_0_ = _e4933;
            }
            let _e4981 = dir_u002e_sroa_u002e_0_u002e_0_;
            let _e4983 = dir_u002e_sroa_u002e_5_u002e_0_;
            let _e4985 = dir_u002e_sroa_u002e_7_u002e_0_;
            let _e4988 = dual[_e801];
            let _e4989 = bitcast<f32>(_e4988);
            let _e4992 = dual[_e806];
            let _e4993 = bitcast<f32>(_e4992);
            let _e4996 = dual[_e811];
            let _e4997 = bitcast<f32>(_e4996);
            let _e5002 = ((_e4921 * _e4989) + ((_e4913 * _e4997) - (_e4917 * _e4993)));
            let _e5007 = ((_e4921 * _e4993) + ((_e4917 * _e4989) - (_e4909 * _e4997)));
            let _e5012 = (((_e4909 * _e4993) - (_e4913 * _e4989)) + (_e4921 * _e4997));
            let _e5033 = dual[_e708];
            let _e5034 = bitcast<f32>(_e5033);
            let _e5037 = dual[_e713];
            let _e5038 = bitcast<f32>(_e5037);
            let _e5041 = dual[_e718];
            let _e5042 = bitcast<f32>(_e5041);
            let _e5045 = dual[_e723];
            let _e5046 = bitcast<f32>(_e5045);
            let _e5049 = dual[_e816];
            let _e5050 = bitcast<f32>(_e5049);
            let _e5053 = dual[_e821];
            let _e5054 = bitcast<f32>(_e5053);
            let _e5057 = dual[_e826];
            let _e5058 = bitcast<f32>(_e5057);
            let _e5063 = ((_e5046 * _e5050) + ((_e5038 * _e5058) - (_e5042 * _e5054)));
            let _e5068 = ((_e5046 * _e5054) + ((_e5042 * _e5050) - (_e5034 * _e5058)));
            let _e5073 = (((_e5034 * _e5054) - (_e5038 * _e5050)) + (_e5046 * _e5058));
            let _e5094 = dual[_e831];
            let _e5095 = bitcast<f32>(_e5094);
            let _e5098 = dual[_e836];
            let _e5099 = bitcast<f32>(_e5098);
            let _e5102 = dual[_e841];
            let _e5103 = bitcast<f32>(_e5102);
            let _e5108 = ((_e4921 * _e5095) + ((_e4913 * _e5103) - (_e4917 * _e5099)));
            let _e5113 = ((_e4921 * _e5099) + ((_e4917 * _e5095) - (_e4909 * _e5103)));
            let _e5118 = (((_e4909 * _e5099) - (_e4913 * _e5095)) + (_e4921 * _e5103));
            let _e5151 = dot(vec3<f32>(_e4981, _e4983, _e4985), vec3<f32>(((((bitcast<f32>(_e4818) + (_e5050 + (((_e5038 * _e5073) - (_e5042 * _e5068)) * 2f))) - bitcast<f32>(_e4824)) - (_e4989 + (((_e4913 * _e5012) - (_e4917 * _e5007)) * 2f))) - (_e5095 + (((_e4913 * _e5118) - (_e4917 * _e5113)) * 2f))), ((((bitcast<f32>(_e4830) + (_e5054 + (((_e5042 * _e5063) - (_e5034 * _e5073)) * 2f))) - bitcast<f32>(_e4836)) - (_e4993 + (((_e4917 * _e5002) - (_e4909 * _e5012)) * 2f))) - (_e5099 + (((_e4917 * _e5108) - (_e4909 * _e5118)) * 2f))), (((((_e5058 + (((_e5034 * _e5068) - (_e5038 * _e5063)) * 2f)) + bitcast<f32>(_e4842)) - bitcast<f32>(_e4848)) - (_e4997 + (((_e4909 * _e5007) - (_e4913 * _e5002)) * 2f))) - (_e5103 + (((_e4909 * _e5113) - (_e4913 * _e5108)) * 2f)))));
            let _e5155 = dual[(_e982 + _e4889)];
            switch _e5155 {
                case 1u: {
                    if !((abs(_e5151) >= 0.0000001f)) {
                    } else {
                        let _e5160 = (0u + _e4889);
                        let _e5163 = pen[_e5160];
                        let _e5164 = bitcast<f32>(_e5163);
                        let _e5166 = (0u + _e4889);
                        let _e5169 = lam[_e5166];
                        let _e5171 = (bitcast<f32>(_e5169) + (_e5151 * _e5164));
                        lam[_e5166] = bitcast<u32>(_e5171);
                        let _e5180 = min((_e5164 + (abs(_e5151) * 10000f)), 10000000000f);
                        pen[_e5160] = bitcast<u32>(_e5180);
                        storage_0_7_[(_e4889 + _e1474)] = _e5171;
                        _8_u002e_sink = _e1502;
                        u002e_sink1657_ = _e5180;
                        let _e5190 = _8_u002e_sink;
                        let _e5192 = u002e_sink1657_;
                        storage_0_7_[(_e4889 + _e5190)] = _e5192;
                    }
                }
                case 2u: {
                    let _e5196 = (_e994 + _e4889);
                    let _e5199 = dual[_e5196];
                    let _e5201 = (_e1009 + _e4889);
                    let _e5204 = dual[_e5201];
                    let _e5209 = dual[(_e1066 + _e4889)];
                    let _e5210 = bitcast<f32>(_e5209);
                    let _e5214 = !((_e5151 <= (bitcast<f32>(_e5199) + 0.002f)));
                    let _e5218 = !((_e5151 >= (bitcast<f32>(_e5204) + -0.002f)));
                    if (_e5214 & _e5218) {
                        if (_e5210 < 0f) {
                            state_u002e_sroa_u002e_0_u002e_0_1 = 1u;
                        } else {
                            state_u002e_sroa_u002e_0_u002e_0_1 = select(0u, 2u, (_e5210 > 0f));
                        }
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_1 = select(1u, select(2u, 0u, _e5218), _e5214);
                    }
                    let _e5237 = state_u002e_sroa_u002e_0_u002e_0_1;
                    if (_e5237 == 0u) {
                        _8_u002e_sink = _e593;
                        u002e_sink1657_ = 0f;
                        let _e5244 = _8_u002e_sink;
                        let _e5246 = u002e_sink1657_;
                        storage_0_7_[(_e4889 + _e5244)] = _e5246;
                    } else {
                        let _e5251 = (_e5237 == 1u);
                        let _e5254 = dual[_e1096];
                        let _e5255 = bitcast<f32>(_e5254);
                        let _e5258 = dual[_e1098];
                        let _e5259 = bitcast<f32>(_e5258);
                        let _e5262 = dual[_e1100];
                        let _e5263 = bitcast<f32>(_e5262);
                        let _e5266 = dual[_e1102];
                        let _e5267 = bitcast<f32>(_e5266);
                        let _e5272 = (((_e4933 * _e5259) - (_e4929 * _e5263)) + (_e4925 * _e5267));
                        let _e5277 = (((_e4925 * _e5263) - (_e4933 * _e5255)) + (_e4929 * _e5267));
                        let _e5282 = (((_e4929 * _e5255) - (_e4925 * _e5259)) + (_e4933 * _e5267));
                        let _e5288 = (_e4925 + (((_e5259 * _e5282) - (_e5263 * _e5277)) * 2f));
                        let _e5294 = (_e4929 + (((_e5263 * _e5272) - (_e5255 * _e5282)) * 2f));
                        let _e5300 = (_e4933 + (((_e5255 * _e5277) - (_e5259 * _e5272)) * 2f));
                        let _e5302 = length(vec3<f32>(_e5288, _e5294, _e5300));
                        if (_e5302 > 0.000000001f) {
                            axis0_u002e_sroa_u002e_0_u002e_0_ = (_e5288 / _e5302);
                            axis0_u002e_sroa_u002e_5_u002e_0_ = (_e5294 / _e5302);
                            axis0_u002e_sroa_u002e_7_u002e_0_ = (_e5300 / _e5302);
                        } else {
                            axis0_u002e_sroa_u002e_0_u002e_0_ = _e4925;
                            axis0_u002e_sroa_u002e_5_u002e_0_ = _e4929;
                            axis0_u002e_sroa_u002e_7_u002e_0_ = _e4933;
                        }
                        let _e5315 = axis0_u002e_sroa_u002e_0_u002e_0_;
                        let _e5317 = axis0_u002e_sroa_u002e_5_u002e_0_;
                        let _e5319 = axis0_u002e_sroa_u002e_7_u002e_0_;
                        let _e5324 = (((_e4997 * _e5259) - (_e4993 * _e5263)) + (_e4989 * _e5267));
                        let _e5329 = (((_e4989 * _e5263) - (_e4997 * _e5255)) + (_e4993 * _e5267));
                        let _e5334 = (((_e4993 * _e5255) - (_e4989 * _e5259)) + (_e4997 * _e5267));
                        let _e5355 = dual[_e1104];
                        let _e5356 = bitcast<f32>(_e5355);
                        let _e5359 = dual[_e1106];
                        let _e5360 = bitcast<f32>(_e5359);
                        let _e5363 = dual[_e1108];
                        let _e5364 = bitcast<f32>(_e5363);
                        let _e5367 = dual[_e1110];
                        let _e5368 = bitcast<f32>(_e5367);
                        let _e5373 = (((_e5058 * _e5360) - (_e5054 * _e5364)) + (_e5050 * _e5368));
                        let _e5378 = (((_e5050 * _e5364) - (_e5058 * _e5356)) + (_e5054 * _e5368));
                        let _e5383 = (((_e5054 * _e5356) - (_e5050 * _e5360)) + (_e5058 * _e5368));
                        let _e5406 = (((_e5103 * _e5259) - (_e5099 * _e5263)) + (_e5095 * _e5267));
                        let _e5411 = (((_e5095 * _e5263) - (_e5103 * _e5255)) + (_e5099 * _e5267));
                        let _e5416 = (((_e5099 * _e5255) - (_e5095 * _e5259)) + (_e5103 * _e5267));
                        let _e5453 = dual[select(_e5201, _e5196, _e5251)];
                        let _e5454 = bitcast<f32>(_e5453);
                        let _e5455 = (dot(vec3<f32>(_e5315, _e5317, _e5319), vec3<f32>(((((bitcast<f32>(_e4854) + (_e5050 + (((_e5360 * _e5383) - (_e5364 * _e5378)) * 2f))) - bitcast<f32>(_e4860)) - (_e4989 + (((_e5259 * _e5334) - (_e5263 * _e5329)) * 2f))) - (_e5095 + (((_e5259 * _e5416) - (_e5263 * _e5411)) * 2f))), ((((bitcast<f32>(_e4866) + (_e5054 + (((_e5364 * _e5373) - (_e5356 * _e5383)) * 2f))) - bitcast<f32>(_e4872)) - (_e4993 + (((_e5263 * _e5324) - (_e5255 * _e5334)) * 2f))) - (_e5099 + (((_e5263 * _e5406) - (_e5255 * _e5416)) * 2f))), ((((bitcast<f32>(_e4878) + (_e5058 + (((_e5356 * _e5378) - (_e5360 * _e5373)) * 2f))) - bitcast<f32>(_e4884)) - (_e4997 + (((_e5255 * _e5329) - (_e5259 * _e5324)) * 2f))) - (_e5103 + (((_e5255 * _e5411) - (_e5259 * _e5406)) * 2f))))) - _e5454);
                        if _e5251 {
                            violation_u002e_sroa_u002e_0_u002e_0_1 = min(_e5455, 0f);
                        } else {
                            violation_u002e_sroa_u002e_0_u002e_0_1 = max(_e5455, 0f);
                        }
                        let _e5463 = violation_u002e_sroa_u002e_0_u002e_0_1;
                        let _e5467 = ((_e5151 - _e5454) - (_e5463 * 0.99f));
                        if !((abs(_e5467) >= 0.0000001f)) {
                        } else {
                            let _e5472 = (0u + _e4889);
                            let _e5475 = pen[_e5472];
                            let _e5476 = bitcast<f32>(_e5475);
                            let _e5478 = (_e5210 + (_e5467 * _e5476));
                            if _e5251 {
                                dual_u002e_sroa_u002e_0_u002e_0_1 = min(_e5478, 0f);
                            } else {
                                dual_u002e_sroa_u002e_0_u002e_0_1 = max(_e5478, 0f);
                            }
                            let _e5486 = dual_u002e_sroa_u002e_0_u002e_0_1;
                            storage_0_7_[(_e4889 + _e593)] = _e5486;
                            let _e5495 = min((_e5476 + (abs(_e5467) * 10000f)), 10000f);
                            pen[_e5472] = bitcast<u32>(_e5495);
                            _8_u002e_sink = _e1502;
                            u002e_sink1657_ = _e5495;
                            let _e5502 = _8_u002e_sink;
                            let _e5504 = u002e_sink1657_;
                            storage_0_7_[(_e4889 + _e5502)] = _e5504;
                        }
                    }
                }
                default: {
                }
            }
            let _e5509 = (_e4889 + 1u);
            if (_e5509 == 3u) {
                break;
            } else {
                sroa_u002e_0_u002e_0_ = _e5509;
                continue;
            }
        }
        let _e5514 = (_e22 + 23u);
        let _e5517 = storage_0_7_[_e5514];
        let _e5522 = storage_0_7_[(_e22 + 24u)];
        let _e5527 = storage_0_7_[(_e22 + 25u)];
        lam_a[0u] = bitcast<u32>(_e5517);
        lam_a[(0u + 1u)] = bitcast<u32>(_e5522);
        lam_a[(0u + 2u)] = bitcast<u32>(_e5527);
        let _e5542 = (_e22 + 26u);
        let _e5545 = storage_0_7_[_e5542];
        let _e5550 = storage_0_7_[(_e22 + 27u)];
        let _e5555 = storage_0_7_[(_e22 + 28u)];
        pen_a[0u] = bitcast<u32>(_e5545);
        pen_a[(0u + 1u)] = bitcast<u32>(_e5550);
        pen_a[(0u + 2u)] = bitcast<u32>(_e5555);
        let _e5571 = dual[_e623];
        let _e5572 = bitcast<f32>(_e5571);
        let _e5577 = dual[(0u + 11u)];
        let _e5578 = bitcast<f32>(_e5577);
        let _e5583 = dual[(0u + 12u)];
        let _e5584 = bitcast<f32>(_e5583);
        let _e5589 = dual[(0u + 13u)];
        let _e5590 = bitcast<f32>(_e5589);
        let _e5593 = dual[_e708];
        let _e5594 = bitcast<f32>(_e5593);
        let _e5597 = dual[_e713];
        let _e5598 = bitcast<f32>(_e5597);
        let _e5601 = dual[_e718];
        let _e5602 = bitcast<f32>(_e5601);
        let _e5605 = dual[_e723];
        let _e5606 = bitcast<f32>(_e5605);
        let _e5613 = ((_e5584 * _e5598) + (((_e5590 * _e5594) - (_e5572 * _e5606)) - (_e5578 * _e5602)));
        let _e5620 = ((((_e5590 * _e5598) + (_e5572 * _e5602)) - (_e5578 * _e5606)) - (_e5584 * _e5594));
        let _e5627 = (((_e5578 * _e5594) + ((_e5590 * _e5602) - (_e5572 * _e5598))) - (_e5584 * _e5606));
        let _e5634 = ((_e5584 * _e5602) + ((_e5578 * _e5598) + ((_e5572 * _e5594) + (_e5590 * _e5606))));
        let _e5637 = dual[0u];
        let _e5638 = bitcast<f32>(_e5637);
        let _e5641 = dual[_e849];
        let _e5642 = bitcast<f32>(_e5641);
        let _e5645 = dual[_e854];
        let _e5646 = bitcast<f32>(_e5645);
        let _e5649 = dual[_e859];
        let _e5650 = bitcast<f32>(_e5649);
        let _e5658 = ((_e5642 * _e5627) + (((_e5613 * _e5650) - (_e5638 * _e5634)) - (_e5646 * _e5620)));
        let _e5665 = (((_e5620 * _e5650) + ((_e5646 * _e5613) - (_e5642 * _e5634))) - (_e5638 * _e5627));
        let _e5672 = ((_e5627 * _e5650) + ((_e5638 * _e5620) + ((_e5613 * -(_e5642)) - (_e5646 * _e5634))));
        let _e5679 = ((_e5646 * _e5627) + ((_e5642 * _e5620) + ((_e5634 * _e5650) + (_e5638 * _e5613))));
        let _e5681 = (_e5679 < 0f);
        let _e5685 = select(_e5672, -(_e5672), _e5681);
        let _e5686 = select(_e5665, -(_e5665), _e5681);
        let _e5687 = select(_e5658, -(_e5658), _e5681);
        let _e5689 = length(vec3<f32>(_e5687, _e5686, _e5685));
        if (_e5689 < 0.000000001f) {
            diff_u002e_sroa_u002e_0_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_7_u002e_0_ = 0f;
        } else {
            let _e5701 = (atan2(_e5689, abs(_e5679)) * 2f);
            diff_u002e_sroa_u002e_0_u002e_0_ = ((_e5687 * _e5701) / _e5689);
            diff_u002e_sroa_u002e_5_u002e_0_ = ((_e5686 * _e5701) / _e5689);
            diff_u002e_sroa_u002e_7_u002e_0_ = ((_e5685 * _e5701) / _e5689);
        }
        let _e5712 = diff_u002e_sroa_u002e_0_u002e_0_;
        let _e5714 = diff_u002e_sroa_u002e_5_u002e_0_;
        let _e5716 = diff_u002e_sroa_u002e_7_u002e_0_;
        sroa_u002e_0_u002e_0_1 = 0u;
        loop {
            let _e5728 = sroa_u002e_0_u002e_0_1;
            e2_[0u] = 0u;
            e2_[(0u + 1u)] = 0u;
            e2_[(0u + 2u)] = 0u;
            e2_[(0u + _e5728)] = bitcast<u32>(1f);
            let _e5748 = dual[(_e1024 + _e5728)];
            switch _e5748 {
                case 1u: {
                    let _e5751 = e2_[0u];
                    let _e5755 = e2_[(0u + 1u)];
                    let _e5759 = e2_[(0u + 2u)];
                    let _e5763 = dot(vec3<f32>(_e5712, _e5714, _e5716), vec3<f32>(bitcast<f32>(_e5751), bitcast<f32>(_e5755), bitcast<f32>(_e5759)));
                    if !((abs(_e5763) >= 0.0000001f)) {
                    } else {
                        let _e5768 = (0u + _e5728);
                        let _e5771 = pen_a[_e5768];
                        let _e5772 = bitcast<f32>(_e5771);
                        let _e5774 = (0u + _e5728);
                        let _e5777 = lam_a[_e5774];
                        let _e5779 = (bitcast<f32>(_e5777) + (_e5763 * _e5772));
                        lam_a[_e5774] = bitcast<u32>(_e5779);
                        let _e5788 = min((_e5772 + (abs(_e5763) * 100f)), 10000000000f);
                        pen_a[_e5768] = bitcast<u32>(_e5788);
                        storage_0_7_[(_e5728 + _e5514)] = _e5779;
                        _188_u002e_sink = _e5542;
                        u002e_sink1656_ = _e5788;
                        let _e5798 = _188_u002e_sink;
                        let _e5800 = u002e_sink1656_;
                        storage_0_7_[(_e5728 + _e5798)] = _e5800;
                    }
                }
                case 2u: {
                    let _e5806 = dual[_e623];
                    let _e5807 = bitcast<f32>(_e5806);
                    let _e5810 = dual[_e628];
                    let _e5811 = bitcast<f32>(_e5810);
                    let _e5814 = dual[_e633];
                    let _e5815 = bitcast<f32>(_e5814);
                    let _e5818 = dual[_e638];
                    let _e5819 = bitcast<f32>(_e5818);
                    let _e5822 = e2_[0u];
                    let _e5823 = bitcast<f32>(_e5822);
                    let _e5826 = e2_[(0u + 1u)];
                    let _e5827 = bitcast<f32>(_e5826);
                    let _e5830 = e2_[(0u + 2u)];
                    let _e5831 = bitcast<f32>(_e5830);
                    let _e5865 = (atan2(dot(vec3<f32>(((_e5598 * _e5815) + (((_e5594 * _e5819) - (_e5606 * _e5807)) - (_e5602 * _e5811))), ((((_e5602 * _e5807) + (_e5598 * _e5819)) - (_e5606 * _e5811)) - (_e5594 * _e5815)), (((_e5594 * _e5811) + ((_e5602 * _e5819) - (_e5598 * _e5807))) - (_e5606 * _e5815))), vec3<f32>(_e5823, _e5827, _e5831)), ((_e5602 * _e5815) + ((_e5598 * _e5811) + ((_e5594 * _e5807) + (_e5606 * _e5819))))) * 2f);
                    let _e5876 = dual[0u];
                    let _e5880 = dual[_e849];
                    let _e5884 = dual[_e854];
                    let _e5888 = dual[_e859];
                    let _e5895 = (atan2(dot(vec3<f32>(bitcast<f32>(_e5876), bitcast<f32>(_e5880), bitcast<f32>(_e5884)), vec3<f32>(_e5823, _e5827, _e5831)), bitcast<f32>(_e5888)) * 2f);
                    let _e5904 = ((_e5865 - (floor(((_e5865 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - (_e5895 - (floor(((_e5895 + 3.1415927f) / 6.2831855f)) * 6.2831855f)));
                    let _e5905 = (_e1036 + _e5728);
                    let _e5908 = dual[_e5905];
                    let _e5910 = (_e1051 + _e5728);
                    let _e5913 = dual[_e5910];
                    let _e5918 = dual[(_e1081 + _e5728)];
                    let _e5919 = bitcast<f32>(_e5918);
                    let _e5923 = !((_e5904 <= (bitcast<f32>(_e5908) + 0.005f)));
                    let _e5927 = !((_e5904 >= (bitcast<f32>(_e5913) + -0.005f)));
                    if (_e5923 & _e5927) {
                        if (_e5919 < 0f) {
                            state_u002e_sroa_u002e_0_u002e_0_3 = 1u;
                        } else {
                            state_u002e_sroa_u002e_0_u002e_0_3 = select(0u, 2u, (_e5919 > 0f));
                        }
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_3 = select(1u, select(2u, 0u, _e5927), _e5923);
                    }
                    let _e5946 = state_u002e_sroa_u002e_0_u002e_0_3;
                    if (_e5946 == 0u) {
                        _188_u002e_sink = _e608;
                        u002e_sink1656_ = 0f;
                        let _e5953 = _188_u002e_sink;
                        let _e5955 = u002e_sink1656_;
                        storage_0_7_[(_e5728 + _e5953)] = _e5955;
                    } else {
                        let _e5960 = (_e5946 == 1u);
                        let _e5963 = dual[_e1096];
                        let _e5964 = bitcast<f32>(_e5963);
                        let _e5967 = dual[_e1098];
                        let _e5968 = bitcast<f32>(_e5967);
                        let _e5971 = dual[_e1100];
                        let _e5972 = bitcast<f32>(_e5971);
                        let _e5975 = dual[_e1102];
                        let _e5976 = bitcast<f32>(_e5975);
                        let _e5979 = dual[_e1104];
                        let _e5980 = bitcast<f32>(_e5979);
                        let _e5983 = dual[_e1106];
                        let _e5984 = bitcast<f32>(_e5983);
                        let _e5987 = dual[_e1108];
                        let _e5988 = bitcast<f32>(_e5987);
                        let _e5991 = dual[_e1110];
                        let _e5992 = bitcast<f32>(_e5991);
                        let _e6026 = (atan2(dot(vec3<f32>(((_e5972 * _e5984) + (((_e5976 * _e5980) - (_e5964 * _e5992)) - (_e5968 * _e5988))), ((((_e5976 * _e5984) + (_e5964 * _e5988)) - (_e5968 * _e5992)) - (_e5972 * _e5980)), (((_e5968 * _e5980) + ((_e5976 * _e5988) - (_e5964 * _e5984))) - (_e5972 * _e5992))), vec3<f32>(_e5823, _e5827, _e5831)), ((_e5972 * _e5988) + ((_e5968 * _e5984) + ((_e5964 * _e5980) + (_e5976 * _e5992))))) * 2f);
                        let _e6037 = dual[0u];
                        let _e6041 = dual[_e849];
                        let _e6045 = dual[_e854];
                        let _e6049 = dual[_e859];
                        let _e6056 = (atan2(dot(vec3<f32>(bitcast<f32>(_e6037), bitcast<f32>(_e6041), bitcast<f32>(_e6045)), vec3<f32>(_e5823, _e5827, _e5831)), bitcast<f32>(_e6049)) * 2f);
                        let _e6069 = dual[select(_e5910, _e5905, _e5960)];
                        let _e6070 = bitcast<f32>(_e6069);
                        let _e6071 = (((_e6026 - (floor(((_e6026 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - (_e6056 - (floor(((_e6056 + 3.1415927f) / 6.2831855f)) * 6.2831855f))) - _e6070);
                        if _e5960 {
                            violation_u002e_sroa_u002e_0_u002e_0_3 = min(_e6071, 0f);
                        } else {
                            violation_u002e_sroa_u002e_0_u002e_0_3 = max(_e6071, 0f);
                        }
                        let _e6079 = violation_u002e_sroa_u002e_0_u002e_0_3;
                        let _e6083 = ((_e5904 - _e6070) - (_e6079 * 0.99f));
                        if !((abs(_e6083) >= 0.0000001f)) {
                        } else {
                            let _e6088 = (0u + _e5728);
                            let _e6091 = pen_a[_e6088];
                            let _e6092 = bitcast<f32>(_e6091);
                            let _e6094 = (_e5919 + (_e6083 * _e6092));
                            if _e5960 {
                                dual4_u002e_sroa_u002e_0_u002e_0_ = min(_e6094, 0f);
                            } else {
                                dual4_u002e_sroa_u002e_0_u002e_0_ = max(_e6094, 0f);
                            }
                            let _e6102 = dual4_u002e_sroa_u002e_0_u002e_0_;
                            storage_0_7_[(_e5728 + _e608)] = _e6102;
                            let _e6111 = min((_e6092 + (abs(_e6083) * 100f)), 10000f);
                            pen_a[_e6088] = bitcast<u32>(_e6111);
                            _188_u002e_sink = _e5542;
                            u002e_sink1656_ = _e6111;
                            let _e6118 = _188_u002e_sink;
                            let _e6120 = u002e_sink1656_;
                            storage_0_7_[(_e5728 + _e6118)] = _e6120;
                        }
                    }
                }
                default: {
                }
            }
            let _e6125 = (_e5728 + 1u);
            if (_e6125 == 3u) {
                break;
            } else {
                sroa_u002e_0_u002e_0_1 = _e6125;
                continue;
            }
        }
    }
    return;
}
