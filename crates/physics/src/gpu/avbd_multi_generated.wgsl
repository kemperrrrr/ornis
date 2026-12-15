struct UniformStruct0_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
}

struct UniformStruct1_ {
    f0_: f32,
    f1_: f32,
    f2_: f32,
    f3_: f32,
}

@group(0) @binding(4)
var<uniform> uniform_struct_0_4_: UniformStruct0_;
@group(0) @binding(0)
var<storage> storage_0_0_: array<f32>;
@group(0) @binding(5)
var<uniform> uniform_struct_0_5_: UniformStruct1_;
@group(0) @binding(6)
var<storage, read_write> storage_0_6_: array<f32>;
@group(0) @binding(7)
var<storage> storage_0_7_: array<f32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<f32>;
@group(0) @binding(3)
var<storage, read_write> storage_0_3_: array<f32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_multi(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var _0_u002e_0_: f32;
    var _0_u002e_0_1: f32;
    var _0_u002e_0_2: f32;
    var _0_u002e_0_3: f32;
    var _0_u002e_0_4: f32;
    var _0_u002e_0_5: f32;
    var _0_u002e_pn: f32;
    var b: array<u32, 6>;
    var c0_u002e_sroa_u002e_0_u002e_0_u002e_in: f32;
    var d: array<u32, 6>;
    var f_u002e_sroa_u002e_5_u002e_0_: f32;
    var f_u002e_sroa_u002e_8_u002e_0_: f32;
    var h: array<u32, 36>;
    var h_u002e_sroa_u002e_0_u002e_0_: f32;
    var k_u002e_sroa_u002e_0_u002e_0_: f32;
    var l: array<u32, 36>;
    var my_world_u002e_sroa_u002e_0_u002e_0_: f32;
    var my_world_u002e_sroa_u002e_6_u002e_0_: f32;
    var my_world_u002e_sroa_u002e_9_u002e_0_: f32;
    var na: array<u32, 3>;
    var na_1: array<u32, 3>;
    var na_2: array<u32, 3>;
    var na_3: array<u32, 3>;
    var na_4: array<u32, 3>;
    var ok_u002e_sroa_u002e_0_u002e_0_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_1_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_2_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_4_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_5_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_1_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_2_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_4_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_5_: f32;
    var other_q0_u002e_sroa_u002e_0_u002e_0_: f32;
    var other_q0_u002e_sroa_u002e_11_u002e_0_: f32;
    var other_q0_u002e_sroa_u002e_7_u002e_0_: f32;
    var other_q0_u002e_sroa_u002e_9_u002e_0_: f32;
    var other_world_u002e_sroa_u002e_0_u002e_1_: f32;
    var other_world_u002e_sroa_u002e_14_u002e_1_: f32;
    var other_world_u002e_sroa_u002e_20_u002e_1_: f32;
    var out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_: f32;
    var pair_index_u002e_sroa_u002e_0_u002e_0_: u32;
    var point_index_u002e_sroa_u002e_0_u002e_0_: u32;
    var q0_a_u002e_sroa_u002e_0_u002e_0_: f32;
    var q0_a_u002e_sroa_u002e_10_u002e_0_: f32;
    var q0_a_u002e_sroa_u002e_6_u002e_0_: f32;
    var q0_a_u002e_sroa_u002e_8_u002e_0_: f32;
    var q3_u002e_sroa_u002e_0_u002e_0_: f32;
    var q3_u002e_sroa_u002e_10_u002e_0_: f32;
    var q3_u002e_sroa_u002e_6_u002e_0_: f32;
    var q3_u002e_sroa_u002e_8_u002e_0_: f32;
    var q_a_u002e_sroa_u002e_0_u002e_0_: f32;
    var q_a_u002e_sroa_u002e_11_u002e_0_: f32;
    var q_a_u002e_sroa_u002e_5_u002e_0_: f32;
    var q_a_u002e_sroa_u002e_8_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_0_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_11_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_5_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_8_u002e_0_: f32;
    var r_side_f_u002e_sroa_u002e_0_u002e_0_: f32;
    var r_side_f_u002e_sroa_u002e_6_u002e_0_: f32;
    var r_side_f_u002e_sroa_u002e_9_u002e_0_: f32;
    var r_side_u002e_sroa_u002e_0_u002e_0_: f32;
    var r_side_u002e_sroa_u002e_12_u002e_0_: f32;
    var r_side_u002e_sroa_u002e_8_u002e_0_: f32;
    var ra_f_u002e_sroa_u002e_0_u002e_0_: f32;
    var ra_f_u002e_sroa_u002e_11_u002e_0_: f32;
    var ra_f_u002e_sroa_u002e_8_u002e_0_: f32;
    var rb_f_u002e_sroa_u002e_0_u002e_0_: f32;
    var rb_f_u002e_sroa_u002e_11_u002e_0_: f32;
    var rb_f_u002e_sroa_u002e_8_u002e_0_: f32;
    var row_index_u002e_sroa_u002e_0_: u32;
    var spin_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_0_u002e_2_: f32;
    var spin_u002e_sroa_u002e_0_u002e_2_1: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_: f32;
    var spin_u002e_sroa_u002e_5_u002e_2_: f32;
    var spin_u002e_sroa_u002e_5_u002e_2_1: f32;
    var spin_u002e_sroa_u002e_7_u002e_0_: f32;
    var spin_u002e_sroa_u002e_7_u002e_2_: f32;
    var spin_u002e_sroa_u002e_7_u002e_2_1: f32;
    var sroa_u002e_0_u002e_0_: u32;
    var t1_u002e_sroa_u002e_0_u002e_0_: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_1: f32;
    var t1_u002e_sroa_u002e_5_u002e_0_: f32;
    var t1_u002e_sroa_u002e_9_u002e_0_: f32;
    var ta: array<u32, 3>;
    var ta_1: array<u32, 3>;
    var ta_2: array<u32, 3>;
    var ta_3: array<u32, 3>;
    var ta_4: array<u32, 3>;
    var x_u002e_sroa_u002e_0_u002e_0_: u32;
    var x_u002e_sroa_u002e_0_u002e_0_1: u32;
    var x_u002e_sroa_u002e_0_u002e_0_2: u32;
    var x_u002e_sroa_u002e_0_u002e_0_3: u32;
    var x_u002e_sroa_u002e_0_u002e_0_4: u32;

    let _e19 = uniform_struct_0_4_.f0_;
    if (global_invocation_id.x < _e19) {
    } else {
        return;
    }
    let _e22 = (global_invocation_id.x * 36u);
    let _e27 = storage_0_0_[(_e22 + 34u)];
    if !((_e27 <= 0.5f)) {
        let _e33 = uniform_struct_0_5_.f0_;
        let _e38 = storage_0_0_[(_e22 | 3u)];
        if (_e38 > 0f) {
            let _e41 = (_e33 * _e33);
            if (_e41 > 0.000000000001f) {
                h_u002e_sroa_u002e_0_u002e_0_ = (1f / (_e38 * _e41));
            } else {
                h_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            h_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e53 = h_u002e_sroa_u002e_0_u002e_0_;
        h[0u] = 0u;
        h[(0u + 1u)] = 0u;
        h[(0u + 2u)] = 0u;
        h[(0u + 3u)] = 0u;
        h[(0u + 4u)] = 0u;
        h[(0u + 5u)] = 0u;
        h[(0u + 6u)] = 0u;
        h[(0u + 7u)] = 0u;
        h[(0u + 8u)] = 0u;
        h[(0u + 9u)] = 0u;
        h[(0u + 10u)] = 0u;
        h[(0u + 11u)] = 0u;
        h[(0u + 12u)] = 0u;
        h[(0u + 13u)] = 0u;
        h[(0u + 14u)] = 0u;
        h[(0u + 15u)] = 0u;
        h[(0u + 16u)] = 0u;
        h[(0u + 17u)] = 0u;
        h[(0u + 18u)] = 0u;
        h[(0u + 19u)] = 0u;
        h[(0u + 20u)] = 0u;
        h[(0u + 21u)] = 0u;
        h[(0u + 22u)] = 0u;
        h[(0u + 23u)] = 0u;
        h[(0u + 24u)] = 0u;
        h[(0u + 25u)] = 0u;
        h[(0u + 26u)] = 0u;
        h[(0u + 27u)] = 0u;
        h[(0u + 28u)] = 0u;
        h[(0u + 29u)] = 0u;
        h[(0u + 30u)] = 0u;
        h[(0u + 31u)] = 0u;
        h[(0u + 32u)] = 0u;
        h[(0u + 33u)] = 0u;
        h[(0u + 34u)] = 0u;
        h[(0u + 35u)] = 0u;
        let _e197 = (_e33 * _e33);
        let _e199 = (_e197 > 0.000000000001f);
        h[0u] = bitcast<u32>(_e53);
        let _e205 = storage_0_0_[_e22];
        h[(0u + 21u)] = bitcast<u32>(select(0f, (_e205 / _e197), _e199));
        h[(0u + 7u)] = bitcast<u32>(_e53);
        let _e223 = storage_0_0_[(_e22 | 1u)];
        h[(0u + 28u)] = bitcast<u32>(select(0f, (_e223 / _e197), _e199));
        h[(0u + 14u)] = bitcast<u32>(_e53);
        let _e241 = storage_0_0_[(_e22 | 2u)];
        h[(0u + 35u)] = bitcast<u32>(select(0f, (_e241 / _e197), _e199));
        let _e251 = (global_invocation_id.x << 3u);
        let _e254 = storage_0_6_[_e251];
        let _e259 = storage_0_6_[(_e251 | 1u)];
        let _e264 = storage_0_6_[(_e251 | 2u)];
        let _e266 = (_e251 | 4u);
        let _e269 = storage_0_6_[_e266];
        let _e274 = storage_0_6_[(_e251 | 5u)];
        let _e279 = storage_0_6_[(_e251 | 6u)];
        let _e284 = storage_0_6_[(_e251 | 7u)];
        let _e289 = storage_0_0_[(_e22 + 16u)];
        let _e294 = storage_0_0_[(_e22 + 17u)];
        let _e299 = storage_0_0_[(_e22 + 18u)];
        let _e304 = storage_0_0_[(_e22 + 20u)];
        let _e309 = storage_0_0_[(_e22 + 21u)];
        let _e314 = storage_0_0_[(_e22 + 22u)];
        let _e319 = storage_0_0_[(_e22 + 23u)];
        b[0u] = 0u;
        b[(0u + 1u)] = 0u;
        b[(0u + 2u)] = 0u;
        b[(0u + 3u)] = 0u;
        b[(0u + 4u)] = 0u;
        b[(0u + 5u)] = 0u;
        b[0u] = bitcast<u32>((_e53 * (_e254 - _e289)));
        b[(0u + 1u)] = bitcast<u32>((_e53 * (_e259 - _e294)));
        b[(0u + 2u)] = bitcast<u32>((_e53 * (_e264 - _e299)));
        let _e369 = ((_e279 * _e309) + (((_e269 * _e319) - (_e284 * _e304)) - (_e274 * _e314)));
        let _e376 = ((((_e269 * _e314) - (_e284 * _e309)) + (_e274 * _e319)) - (_e279 * _e304));
        let _e383 = ((_e279 * _e319) + ((_e274 * _e304) + ((_e269 * -(_e309)) - (_e284 * _e314))));
        let _e392 = (((_e279 * _e314) + ((_e274 * _e309) + ((_e269 * _e304) + (_e284 * _e319)))) < 0f);
        let _e396 = select(_e383, -(_e383), _e392);
        let _e397 = select(_e376, -(_e376), _e392);
        let _e398 = select(_e369, -(_e369), _e392);
        let _e400 = length(vec3<f32>(_e398, _e397, _e396));
        if (_e400 < 0.000000001f) {
            spin_u002e_sroa_u002e_0_u002e_0_ = 0f;
            spin_u002e_sroa_u002e_5_u002e_0_ = 0f;
            spin_u002e_sroa_u002e_7_u002e_0_ = 0f;
        } else {
            let _e417 = ((1.5707964f - acos(select(_e400, 1f, (_e400 > 1f)))) * 2f);
            spin_u002e_sroa_u002e_0_u002e_0_ = ((_e398 * _e417) / _e400);
            spin_u002e_sroa_u002e_5_u002e_0_ = ((_e397 * _e417) / _e400);
            spin_u002e_sroa_u002e_7_u002e_0_ = ((_e396 * _e417) / _e400);
        }
        let _e428 = spin_u002e_sroa_u002e_0_u002e_0_;
        let _e430 = spin_u002e_sroa_u002e_5_u002e_0_;
        let _e432 = spin_u002e_sroa_u002e_7_u002e_0_;
        let _e435 = storage_0_0_[_e22];
        let _e440 = storage_0_0_[(_e22 | 1u)];
        let _e445 = storage_0_0_[(_e22 | 2u)];
        let _e446 = (_e33 * _e33);
        let _e448 = (1f / _e446);
        let _e453 = (((_e279 * _e430) - (_e274 * _e432)) + (_e284 * _e428));
        let _e459 = ((_e284 * _e430) + ((_e269 * _e432) - (_e279 * _e428)));
        let _e465 = (_e445 * (_e432 + (((_e274 * _e453) - (_e269 * _e459)) * 2f)));
        let _e470 = ((_e284 * _e432) + ((_e274 * _e428) - (_e269 * _e430)));
        let _e477 = (_e440 * (_e430 + (((_e269 * _e470) - (_e279 * _e453)) * 2f)));
        let _e485 = (_e435 * (_e428 + (((_e279 * _e459) - (_e274 * _e470)) * 2f)));
        let _e489 = ((_e284 * _e477) + ((_e279 * _e485) - (_e269 * _e465)));
        let _e495 = ((_e284 * _e485) + ((_e274 * _e465) - (_e279 * _e477)));
        let _e506 = ((_e284 * _e465) + ((_e269 * _e477) - (_e274 * _e485)));
        b[(0u + 3u)] = bitcast<u32>((_e448 * (_e485 + (((_e274 * _e506) - (_e279 * _e489)) * 2f))));
        b[(0u + 4u)] = bitcast<u32>((_e448 * (_e477 + (((_e279 * _e495) - (_e269 * _e506)) * 2f))));
        b[(0u + 5u)] = bitcast<u32>((_e448 * (_e465 + (((_e269 * _e489) - (_e274 * _e495)) * 2f))));
        let _e538 = uniform_struct_0_4_.f2_;
        let _e543 = storage_0_0_[(_e22 + 32u)];
        let _e549 = storage_0_0_[(_e22 + 33u)];
        let _e550 = u32(_e549);
        let _e555 = storage_0_0_[(_e22 + 14u)];
        let _e557 = (_e555 > 0.5f);
        let _e562 = storage_0_0_[(_e22 + 15u)];
        let _e567 = storage_0_0_[(_e22 + 24u)];
        let _e572 = storage_0_0_[(_e22 + 25u)];
        let _e577 = storage_0_0_[(_e22 + 26u)];
        let _e582 = storage_0_0_[(_e22 + 28u)];
        let _e587 = storage_0_0_[(_e22 + 29u)];
        let _e592 = storage_0_0_[(_e22 + 30u)];
        let _e597 = storage_0_0_[(_e22 + 31u)];
        let _e602 = storage_0_0_[(_e22 + 4u)];
        let _e607 = storage_0_0_[(_e22 + 5u)];
        let _e612 = storage_0_0_[(_e22 + 6u)];
        let _e617 = storage_0_0_[(_e22 | 3u)];
        if (_e550 == 0u) {
        } else {
            pair_index_u002e_sroa_u002e_0_u002e_0_ = 0u;
            loop {
                let _e655 = pair_index_u002e_sroa_u002e_0_u002e_0_;
                let _e658 = ((_e655 + u32(_e543)) * 12u);
                let _e661 = storage_0_7_[_e658];
                let _e662 = u32(_e661);
                let _e667 = storage_0_7_[(_e658 | 1u)];
                let _e668 = u32(_e667);
                let _e669 = (_e662 == global_invocation_id.x);
                if (_e669 | (_e668 == global_invocation_id.x)) {
                    let _e674 = select(-1f, 1f, _e669);
                    let _e679 = storage_0_7_[(_e658 | 2u)];
                    let _e684 = storage_0_7_[(_e658 | 3u)];
                    let _e689 = storage_0_7_[(_e658 + 4u)];
                    let _e694 = storage_0_7_[(_e658 + 5u)];
                    let _e699 = storage_0_7_[(_e658 + 6u)];
                    let _e704 = storage_0_7_[(_e658 + 7u)];
                    let _e709 = storage_0_7_[(_e658 + 8u)];
                    let _e715 = storage_0_7_[(_e658 + 9u)];
                    let _e716 = u32(_e715);
                    let _e717 = select(_e662, _e668, _e669);
                    let _e719 = (_e717 * 36u);
                    let _e721 = (_e717 << 3u);
                    let _e724 = storage_0_6_[_e721];
                    let _e729 = storage_0_6_[(_e721 | 1u)];
                    let _e734 = storage_0_6_[(_e721 | 2u)];
                    let _e739 = storage_0_6_[(_e721 | 4u)];
                    let _e744 = storage_0_6_[(_e721 | 5u)];
                    let _e749 = storage_0_6_[(_e721 | 6u)];
                    let _e754 = storage_0_6_[(_e721 | 7u)];
                    let _e759 = storage_0_0_[(_e719 + 24u)];
                    let _e764 = storage_0_0_[(_e719 + 25u)];
                    let _e769 = storage_0_0_[(_e719 + 26u)];
                    let _e774 = storage_0_0_[(_e719 + 28u)];
                    let _e779 = storage_0_0_[(_e719 + 29u)];
                    let _e784 = storage_0_0_[(_e719 + 30u)];
                    let _e789 = storage_0_0_[(_e719 + 31u)];
                    let _e790 = select(_e264, _e734, _e669);
                    let _e791 = select(_e259, _e729, _e669);
                    let _e792 = select(_e254, _e724, _e669);
                    let _e793 = select(_e724, _e254, _e669);
                    let _e794 = select(_e729, _e259, _e669);
                    let _e795 = select(_e734, _e264, _e669);
                    if _e669 {
                        _0_u002e_0_ = _e577;
                        _0_u002e_0_1 = _e572;
                        _0_u002e_0_2 = _e567;
                        _0_u002e_0_3 = _e759;
                        _0_u002e_0_4 = _e764;
                        _0_u002e_0_5 = _e769;
                        q_a_u002e_sroa_u002e_0_u002e_0_ = _e269;
                        q_a_u002e_sroa_u002e_5_u002e_0_ = _e274;
                        q_a_u002e_sroa_u002e_8_u002e_0_ = _e279;
                        q_a_u002e_sroa_u002e_11_u002e_0_ = _e284;
                        q_b_u002e_sroa_u002e_0_u002e_0_ = _e739;
                        q_b_u002e_sroa_u002e_5_u002e_0_ = _e744;
                        q_b_u002e_sroa_u002e_8_u002e_0_ = _e749;
                        q_b_u002e_sroa_u002e_11_u002e_0_ = _e754;
                    } else {
                        _0_u002e_0_ = _e769;
                        _0_u002e_0_1 = _e764;
                        _0_u002e_0_2 = _e759;
                        _0_u002e_0_3 = _e567;
                        _0_u002e_0_4 = _e572;
                        _0_u002e_0_5 = _e577;
                        q_a_u002e_sroa_u002e_0_u002e_0_ = _e739;
                        q_a_u002e_sroa_u002e_5_u002e_0_ = _e744;
                        q_a_u002e_sroa_u002e_8_u002e_0_ = _e749;
                        q_a_u002e_sroa_u002e_11_u002e_0_ = _e754;
                        q_b_u002e_sroa_u002e_0_u002e_0_ = _e269;
                        q_b_u002e_sroa_u002e_5_u002e_0_ = _e274;
                        q_b_u002e_sroa_u002e_8_u002e_0_ = _e279;
                        q_b_u002e_sroa_u002e_11_u002e_0_ = _e284;
                    }
                    let _e825 = _0_u002e_0_;
                    let _e827 = _0_u002e_0_1;
                    let _e829 = _0_u002e_0_2;
                    let _e831 = _0_u002e_0_3;
                    let _e833 = _0_u002e_0_4;
                    let _e835 = _0_u002e_0_5;
                    let _e837 = q_a_u002e_sroa_u002e_0_u002e_0_;
                    let _e839 = q_a_u002e_sroa_u002e_5_u002e_0_;
                    let _e841 = q_a_u002e_sroa_u002e_8_u002e_0_;
                    let _e843 = q_a_u002e_sroa_u002e_11_u002e_0_;
                    let _e845 = q_b_u002e_sroa_u002e_0_u002e_0_;
                    let _e847 = q_b_u002e_sroa_u002e_5_u002e_0_;
                    let _e849 = q_b_u002e_sroa_u002e_8_u002e_0_;
                    let _e851 = q_b_u002e_sroa_u002e_11_u002e_0_;
                    if _e669 {
                        other_q0_u002e_sroa_u002e_11_u002e_0_ = _e789;
                        other_q0_u002e_sroa_u002e_9_u002e_0_ = _e784;
                        other_q0_u002e_sroa_u002e_7_u002e_0_ = _e779;
                        other_q0_u002e_sroa_u002e_0_u002e_0_ = _e774;
                        q0_a_u002e_sroa_u002e_0_u002e_0_ = _e582;
                        q0_a_u002e_sroa_u002e_6_u002e_0_ = _e587;
                        q0_a_u002e_sroa_u002e_8_u002e_0_ = _e592;
                        q0_a_u002e_sroa_u002e_10_u002e_0_ = _e597;
                    } else {
                        other_q0_u002e_sroa_u002e_11_u002e_0_ = _e597;
                        other_q0_u002e_sroa_u002e_9_u002e_0_ = _e592;
                        other_q0_u002e_sroa_u002e_7_u002e_0_ = _e587;
                        other_q0_u002e_sroa_u002e_0_u002e_0_ = _e582;
                        q0_a_u002e_sroa_u002e_0_u002e_0_ = _e774;
                        q0_a_u002e_sroa_u002e_6_u002e_0_ = _e779;
                        q0_a_u002e_sroa_u002e_8_u002e_0_ = _e784;
                        q0_a_u002e_sroa_u002e_10_u002e_0_ = _e789;
                    }
                    let _e869 = other_q0_u002e_sroa_u002e_11_u002e_0_;
                    let _e871 = other_q0_u002e_sroa_u002e_9_u002e_0_;
                    let _e873 = other_q0_u002e_sroa_u002e_7_u002e_0_;
                    let _e875 = other_q0_u002e_sroa_u002e_0_u002e_0_;
                    let _e877 = q0_a_u002e_sroa_u002e_0_u002e_0_;
                    let _e879 = q0_a_u002e_sroa_u002e_6_u002e_0_;
                    let _e881 = q0_a_u002e_sroa_u002e_8_u002e_0_;
                    let _e883 = q0_a_u002e_sroa_u002e_10_u002e_0_;
                    let _e891 = ((_e841 * _e879) + (((_e837 * _e883) - (_e843 * _e877)) - (_e839 * _e881)));
                    let _e898 = ((((_e837 * _e881) - (_e843 * _e879)) + (_e839 * _e883)) - (_e841 * _e877));
                    let _e905 = ((_e841 * _e883) + ((_e839 * _e877) + ((_e837 * -(_e879)) - (_e843 * _e881))));
                    let _e914 = (((_e841 * _e881) + ((_e839 * _e879) + ((_e837 * _e877) + (_e843 * _e883)))) < 0f);
                    let _e918 = select(_e905, -(_e905), _e914);
                    let _e919 = select(_e898, -(_e898), _e914);
                    let _e920 = select(_e891, -(_e891), _e914);
                    let _e922 = length(vec3<f32>(_e920, _e919, _e918));
                    if (_e922 < 0.000000001f) {
                        spin_u002e_sroa_u002e_7_u002e_2_1 = 0f;
                        spin_u002e_sroa_u002e_5_u002e_2_1 = 0f;
                        spin_u002e_sroa_u002e_0_u002e_2_1 = 0f;
                    } else {
                        let _e939 = ((1.5707964f - acos(select(_e922, 1f, (_e922 > 1f)))) * 2f);
                        spin_u002e_sroa_u002e_7_u002e_2_1 = ((_e918 * _e939) / _e922);
                        spin_u002e_sroa_u002e_5_u002e_2_1 = ((_e919 * _e939) / _e922);
                        spin_u002e_sroa_u002e_0_u002e_2_1 = ((_e920 * _e939) / _e922);
                    }
                    let _e950 = spin_u002e_sroa_u002e_7_u002e_2_1;
                    let _e952 = spin_u002e_sroa_u002e_5_u002e_2_1;
                    let _e954 = spin_u002e_sroa_u002e_0_u002e_2_1;
                    let _e962 = ((_e849 * _e873) + (((_e845 * _e869) - (_e851 * _e875)) - (_e847 * _e871)));
                    let _e969 = (((_e847 * _e869) + ((_e845 * _e871) - (_e851 * _e873))) - (_e849 * _e875));
                    let _e976 = ((_e849 * _e869) + (((_e845 * -(_e873)) - (_e851 * _e871)) + (_e847 * _e875)));
                    let _e985 = (((_e849 * _e871) + ((_e847 * _e873) + ((_e851 * _e869) + (_e845 * _e875)))) < 0f);
                    let _e989 = select(_e976, -(_e976), _e985);
                    let _e990 = select(_e969, -(_e969), _e985);
                    let _e991 = select(_e962, -(_e962), _e985);
                    let _e993 = length(vec3<f32>(_e991, _e990, _e989));
                    if (_e993 < 0.000000001f) {
                        spin_u002e_sroa_u002e_7_u002e_2_ = 0f;
                        spin_u002e_sroa_u002e_5_u002e_2_ = 0f;
                        spin_u002e_sroa_u002e_0_u002e_2_ = 0f;
                    } else {
                        let _e1010 = ((1.5707964f - acos(select(_e993, 1f, (_e993 > 1f)))) * 2f);
                        spin_u002e_sroa_u002e_7_u002e_2_ = ((_e989 * _e1010) / _e993);
                        spin_u002e_sroa_u002e_5_u002e_2_ = ((_e990 * _e1010) / _e993);
                        spin_u002e_sroa_u002e_0_u002e_2_ = ((_e991 * _e1010) / _e993);
                    }
                    let _e1021 = spin_u002e_sroa_u002e_7_u002e_2_;
                    let _e1023 = spin_u002e_sroa_u002e_5_u002e_2_;
                    let _e1025 = spin_u002e_sroa_u002e_0_u002e_2_;
                    let _e1033 = storage_0_0_[(_e719 + 14u)];
                    let _e1035 = (_e1033 > 0.5f);
                    let _e1040 = storage_0_0_[(_e719 + 15u)];
                    let _e1045 = storage_0_0_[(_e719 + 4u)];
                    let _e1050 = storage_0_0_[(_e719 + 5u)];
                    let _e1055 = storage_0_0_[(_e719 + 6u)];
                    let _e1066 = storage_0_0_[(_e719 | 3u)];
                    let _e1067 = (_e617 + _e1066);
                    let _e1070 = (abs(_e679) < 0.9f);
                    let _e1073 = select(1f, 0f, _e1070);
                    let _e1076 = select(0f, 1f, _e1070);
                    let _e1080 = ((_e684 * 0f) - (_e689 * _e1073));
                    let _e1084 = ((_e689 * _e1076) - (_e679 * 0f));
                    let _e1087 = ((_e679 * _e1073) - (_e684 * _e1076));
                    let _e1089 = length(vec3<f32>(_e1080, _e1084, _e1087));
                    if (_e1089 > 0.000000001f) {
                        t1_u002e_sroa_u002e_0_u002e_0_ = (_e1080 / _e1089);
                        t1_u002e_sroa_u002e_5_u002e_0_ = (_e1084 / _e1089);
                        t1_u002e_sroa_u002e_9_u002e_0_ = (_e1087 / _e1089);
                    } else {
                        t1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        t1_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        t1_u002e_sroa_u002e_9_u002e_0_ = 1f;
                    }
                    let _e1105 = t1_u002e_sroa_u002e_0_u002e_0_;
                    let _e1107 = t1_u002e_sroa_u002e_5_u002e_0_;
                    let _e1109 = t1_u002e_sroa_u002e_9_u002e_0_;
                    let _e1112 = ((_e689 * _e1107) - (_e684 * _e1109));
                    let _e1115 = ((_e679 * _e1109) - (_e689 * _e1105));
                    let _e1118 = ((_e684 * _e1105) - (_e679 * _e1107));
                    if (_e716 == 0u) {
                    } else {
                        let _e1121 = (_e717 == _e662);
                        let _e1130 = select(1f, -1f, _e669);
                        let _e1150 = (_e793 - _e829);
                        let _e1151 = (_e794 - _e827);
                        let _e1152 = (_e795 - _e825);
                        let _e1153 = (_e792 - _e831);
                        let _e1154 = (_e791 - _e833);
                        let _e1155 = (_e790 - _e835);
                        let _e1156 = (_e674 * _e679);
                        let _e1157 = (_e674 * _e684);
                        let _e1158 = (_e674 * _e689);
                        let _e1159 = (_e674 * _e1105);
                        let _e1160 = (_e674 * _e1107);
                        let _e1161 = (_e674 * _e1109);
                        let _e1162 = (_e674 * _e1112);
                        let _e1163 = (_e674 * _e1115);
                        let _e1164 = (_e674 * _e1118);
                        let _e1177 = ((((1f / _e1067) * 2f) / _e446) / f32(_e716));
                        let _e1181 = select(_e1177, 10000000000f, (_e1177 > 10000000000f));
                        let _e1182 = (_e674 * _e679);
                        let _e1183 = (_e674 * _e684);
                        let _e1184 = (_e674 * _e689);
                        point_index_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        loop {
                            let _e1194 = point_index_u002e_sroa_u002e_0_u002e_0_;
                            let _e1198 = (((_e1194 + u32(_e709)) << 4u) + _e538);
                            let _e1201 = storage_0_7_[_e1198];
                            let _e1206 = storage_0_7_[(_e1198 + 1u)];
                            let _e1211 = storage_0_7_[(_e1198 + 2u)];
                            let _e1216 = storage_0_7_[(_e1198 + 3u)];
                            let _e1221 = storage_0_7_[(_e1198 + 4u)];
                            let _e1226 = storage_0_7_[(_e1198 + 5u)];
                            let _e1231 = storage_0_7_[(_e1198 + 6u)];
                            let _e1236 = storage_0_7_[(_e1198 + 7u)];
                            let _e1241 = storage_0_7_[(_e1198 + 8u)];
                            let _e1246 = storage_0_7_[(_e1198 + 9u)];
                            let _e1251 = storage_0_7_[(_e1198 + 10u)];
                            let _e1256 = storage_0_7_[(_e1198 + 11u)];
                            let _e1257 = select(_e1216, _e1201, _e669);
                            let _e1258 = select(_e1221, _e1206, _e669);
                            let _e1259 = select(_e1226, _e1211, _e669);
                            if _e1035 {
                                other_world_u002e_sroa_u002e_0_u002e_1_ = (_e674 * (_e679 * _e1040));
                                other_world_u002e_sroa_u002e_14_u002e_1_ = (_e674 * (_e684 * _e1040));
                                other_world_u002e_sroa_u002e_20_u002e_1_ = (_e674 * (_e689 * _e1040));
                            } else {
                                let _e1263 = select(_e1226, _e1211, _e1121);
                                let _e1264 = select(_e1221, _e1206, _e1121);
                                let _e1265 = select(_e1216, _e1201, _e1121);
                                let _e1270 = ((_e754 * _e1265) + ((_e744 * _e1263) - (_e749 * _e1264)));
                                let _e1275 = ((_e754 * _e1264) + ((_e749 * _e1265) - (_e739 * _e1263)));
                                let _e1280 = (((_e739 * _e1264) - (_e744 * _e1265)) + (_e754 * _e1263));
                                other_world_u002e_sroa_u002e_0_u002e_1_ = (_e1265 + (((_e744 * _e1280) - (_e749 * _e1275)) * 2f));
                                other_world_u002e_sroa_u002e_14_u002e_1_ = (_e1264 + (((_e749 * _e1270) - (_e739 * _e1280)) * 2f));
                                other_world_u002e_sroa_u002e_20_u002e_1_ = (_e1263 + (((_e739 * _e1275) - (_e744 * _e1270)) * 2f));
                            }
                            let _e1303 = other_world_u002e_sroa_u002e_0_u002e_1_;
                            let _e1305 = other_world_u002e_sroa_u002e_14_u002e_1_;
                            let _e1307 = other_world_u002e_sroa_u002e_20_u002e_1_;
                            if _e557 {
                                my_world_u002e_sroa_u002e_0_u002e_0_ = (_e1130 * (_e562 * _e679));
                                my_world_u002e_sroa_u002e_6_u002e_0_ = (_e1130 * (_e562 * _e684));
                                my_world_u002e_sroa_u002e_9_u002e_0_ = (_e1130 * (_e562 * _e689));
                            } else {
                                let _e1315 = ((_e284 * _e1257) + ((_e274 * _e1259) - (_e279 * _e1258)));
                                let _e1320 = ((_e284 * _e1258) + ((_e279 * _e1257) - (_e269 * _e1259)));
                                let _e1325 = (((_e269 * _e1258) - (_e274 * _e1257)) + (_e284 * _e1259));
                                my_world_u002e_sroa_u002e_0_u002e_0_ = (_e1257 + (((_e274 * _e1325) - (_e279 * _e1320)) * 2f));
                                my_world_u002e_sroa_u002e_6_u002e_0_ = (_e1258 + (((_e279 * _e1315) - (_e269 * _e1325)) * 2f));
                                my_world_u002e_sroa_u002e_9_u002e_0_ = (_e1259 + (((_e269 * _e1320) - (_e274 * _e1315)) * 2f));
                            }
                            let _e1348 = my_world_u002e_sroa_u002e_0_u002e_0_;
                            let _e1350 = my_world_u002e_sroa_u002e_6_u002e_0_;
                            let _e1352 = my_world_u002e_sroa_u002e_9_u002e_0_;
                            let _e1353 = select(_e1348, _e1303, _e669);
                            let _e1354 = select(_e1350, _e1305, _e669);
                            let _e1355 = select(_e1352, _e1307, _e669);
                            let _e1356 = select(_e1303, _e1348, _e669);
                            let _e1357 = select(_e1305, _e1350, _e669);
                            let _e1358 = select(_e1307, _e1352, _e669);
                            if !((_e704 <= 0f)) {
                                let _e1379 = dot(vec3<f32>(((_e689 * _e1357) - (_e684 * _e1358)), ((_e679 * _e1358) - (_e689 * _e1356)), ((_e684 * _e1356) - (_e679 * _e1357))), vec3<f32>(_e954, _e952, _e950));
                                let _e1382 = dot(vec3<f32>(((_e689 * _e1354) - (_e684 * _e1355)), ((_e679 * _e1355) - (_e689 * _e1353)), ((_e684 * _e1353) - (_e679 * _e1354))), vec3<f32>(_e1025, _e1023, _e1021));
                                let _e1402 = (dot(vec3<f32>(_e679, _e684, _e689), vec3<f32>((((_e793 - _e829) + (_e679 * _e1379)) - ((_e792 - _e831) + (_e679 * _e1382))), (((_e794 - _e827) + (_e684 * _e1379)) - ((_e791 - _e833) + (_e684 * _e1382))), (((_e795 - _e825) + (_e689 * _e1379)) - ((_e790 - _e835) + (_e689 * _e1382))))) + 0f);
                                let _e1405 = dot(vec3<f32>((select(_e602, _e1045, _e669) - select(_e1045, _e602, _e669)), (select(_e607, _e1050, _e669) - select(_e1050, _e607, _e669)), (select(_e612, _e1055, _e669) - select(_e1055, _e612, _e669))), vec3<f32>(_e679, _e684, _e689));
                                if (_e704 > (_e33 * select(0f, _e1405, (_e1405 > 0f)))) {
                                } else {
                                    if (!((_e1067 <= 0.000000001f)) & !((abs(_e1402) < 0.0000001f))) {
                                        let _e1417 = (_e1181 * _e1402);
                                        let _e1421 = select(_e1417, 0f, (_e1417 > 0f));
                                        na_3[0u] = bitcast<u32>(_e1182);
                                        na_3[(0u + 1u)] = bitcast<u32>(_e1183);
                                        na_3[(0u + 2u)] = bitcast<u32>(_e1184);
                                        let _e1433 = ((_e1184 * _e1350) - (_e1183 * _e1352));
                                        let _e1436 = ((_e1182 * _e1352) - (_e1184 * _e1348));
                                        let _e1439 = ((_e1183 * _e1348) - (_e1182 * _e1350));
                                        ta_3[0u] = bitcast<u32>(_e1433);
                                        ta_3[(0u + 1u)] = bitcast<u32>(_e1436);
                                        ta_3[(0u + 2u)] = bitcast<u32>(_e1439);
                                        x_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                                        loop {
                                            let _e1452 = x_u002e_sroa_u002e_0_u002e_0_3;
                                            let _e1456 = ta_3[(0u + _e1452)];
                                            let _e1458 = (_e1181 * bitcast<f32>(_e1456));
                                            let _e1463 = (0u + ((_e1452 * 24u) / 4u));
                                            let _e1465 = (_e1463 + 18u);
                                            let _e1469 = na_3[(0u + _e1452)];
                                            let _e1471 = (_e1181 * bitcast<f32>(_e1469));
                                            let _e1476 = (0u + ((_e1452 * 24u) / 4u));
                                            let _e1479 = h[_e1476];
                                            h[_e1476] = bitcast<u32>(((_e1471 * _e1182) + bitcast<f32>(_e1479)));
                                            let _e1487 = (_e1463 + 21u);
                                            let _e1490 = h[_e1487];
                                            h[_e1487] = bitcast<u32>(((_e1458 * _e1433) + bitcast<f32>(_e1490)));
                                            let _e1498 = (_e1476 + 3u);
                                            let _e1501 = h[_e1498];
                                            h[_e1498] = bitcast<u32>(((_e1471 * _e1433) + bitcast<f32>(_e1501)));
                                            let _e1510 = h[_e1465];
                                            h[_e1465] = bitcast<u32>(((_e1182 * _e1458) + bitcast<f32>(_e1510)));
                                            let _e1518 = (_e1476 + 1u);
                                            let _e1521 = h[_e1518];
                                            h[_e1518] = bitcast<u32>(((_e1471 * _e1183) + bitcast<f32>(_e1521)));
                                            let _e1529 = (_e1463 + 22u);
                                            let _e1532 = h[_e1529];
                                            h[_e1529] = bitcast<u32>(((_e1458 * _e1436) + bitcast<f32>(_e1532)));
                                            let _e1540 = (_e1476 + 4u);
                                            let _e1543 = h[_e1540];
                                            h[_e1540] = bitcast<u32>(((_e1471 * _e1436) + bitcast<f32>(_e1543)));
                                            let _e1551 = (_e1463 + 19u);
                                            let _e1554 = h[_e1551];
                                            h[_e1551] = bitcast<u32>(((_e1183 * _e1458) + bitcast<f32>(_e1554)));
                                            let _e1562 = (_e1476 + 2u);
                                            let _e1565 = h[_e1562];
                                            h[_e1562] = bitcast<u32>(((_e1471 * _e1184) + bitcast<f32>(_e1565)));
                                            let _e1573 = (_e1463 + 23u);
                                            let _e1576 = h[_e1573];
                                            h[_e1573] = bitcast<u32>(((_e1458 * _e1439) + bitcast<f32>(_e1576)));
                                            let _e1584 = (_e1476 + 5u);
                                            let _e1587 = h[_e1584];
                                            h[_e1584] = bitcast<u32>(((_e1471 * _e1439) + bitcast<f32>(_e1587)));
                                            let _e1595 = (_e1463 + 20u);
                                            let _e1598 = h[_e1595];
                                            h[_e1595] = bitcast<u32>(((_e1184 * _e1458) + bitcast<f32>(_e1598)));
                                            let _e1608 = na_3[(0u + _e1452)];
                                            let _e1611 = (0u + _e1452);
                                            let _e1614 = b[_e1611];
                                            b[_e1611] = bitcast<u32>((bitcast<f32>(_e1614) + (_e1421 * bitcast<f32>(_e1608))));
                                            let _e1623 = ta_3[(0u + _e1452)];
                                            let _e1627 = (_e1611 + 3u);
                                            let _e1630 = b[_e1627];
                                            b[_e1627] = bitcast<u32>((bitcast<f32>(_e1630) + (_e1421 * bitcast<f32>(_e1623))));
                                            let _e1637 = (_e1452 + 1u);
                                            if (_e1637 == 3u) {
                                                break;
                                            } else {
                                                x_u002e_sroa_u002e_0_u002e_0_3 = _e1637;
                                                continue;
                                            }
                                        }
                                    }
                                }
                            } else {
                                if (_e557 | _e1035) {
                                    c0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e704;
                                } else {
                                    let _e1646 = ((_e883 * _e1201) + ((_e879 * _e1211) - (_e881 * _e1206)));
                                    let _e1651 = ((_e883 * _e1206) + ((_e881 * _e1201) - (_e877 * _e1211)));
                                    let _e1656 = (((_e877 * _e1206) - (_e879 * _e1201)) + (_e883 * _e1211));
                                    let _e1679 = ((_e869 * _e1216) + ((_e873 * _e1226) - (_e871 * _e1221)));
                                    let _e1684 = ((_e869 * _e1221) + ((_e871 * _e1216) - (_e875 * _e1226)));
                                    let _e1689 = (((_e875 * _e1221) - (_e873 * _e1216)) + (_e869 * _e1226));
                                    c0_u002e_sroa_u002e_0_u002e_0_u002e_in = dot(vec3<f32>(_e679, _e684, _e689), vec3<f32>((((_e829 + (_e1201 + (((_e879 * _e1656) - (_e881 * _e1651)) * 2f))) - _e831) - (_e1216 + (((_e873 * _e1689) - (_e871 * _e1684)) * 2f))), (((_e827 + (_e1206 + (((_e881 * _e1646) - (_e877 * _e1656)) * 2f))) - _e833) - (_e1221 + (((_e871 * _e1679) - (_e875 * _e1689)) * 2f))), (((_e825 + (_e1211 + (((_e877 * _e1651) - (_e879 * _e1646)) * 2f))) - _e835) - (_e1226 + (((_e875 * _e1684) - (_e873 * _e1679)) * 2f)))));
                                }
                                let _e1722 = c0_u002e_sroa_u002e_0_u002e_0_u002e_in;
                                let _e1745 = dot(vec3<f32>(((_e689 * _e1357) - (_e684 * _e1358)), ((_e679 * _e1358) - (_e689 * _e1356)), ((_e684 * _e1356) - (_e679 * _e1357))), vec3<f32>(_e954, _e952, _e950));
                                let _e1748 = dot(vec3<f32>(((_e689 * _e1354) - (_e684 * _e1355)), ((_e679 * _e1355) - (_e689 * _e1353)), ((_e684 * _e1353) - (_e679 * _e1354))), vec3<f32>(_e1025, _e1023, _e1021));
                                let _e1749 = (_e679 * _e1745);
                                let _e1750 = (_e684 * _e1745);
                                let _e1751 = (_e689 * _e1745);
                                let _e1752 = (_e679 * _e1748);
                                let _e1753 = (_e684 * _e1748);
                                let _e1754 = (_e689 * _e1748);
                                let _e1759 = ((_e793 + _e1356) - (_e792 + _e1353));
                                let _e1762 = ((_e794 + _e1357) - (_e791 + _e1354));
                                let _e1765 = ((_e795 + _e1358) - (_e790 + _e1355));
                                if _e669 {
                                    let _e1782 = (dot(vec3<f32>(_e1759, _e1762, _e1765), vec3<f32>(_e679, _e684, _e689)) * 0.5f);
                                    let _e1783 = (_e679 * _e1782);
                                    let _e1784 = (_e1356 - _e1783);
                                    let _e1785 = (_e684 * _e1782);
                                    let _e1786 = (_e1357 - _e1785);
                                    let _e1787 = (_e689 * _e1782);
                                    let _e1788 = (_e1358 - _e1787);
                                    r_side_u002e_sroa_u002e_0_u002e_0_ = _e1356;
                                    r_side_u002e_sroa_u002e_8_u002e_0_ = _e1357;
                                    r_side_u002e_sroa_u002e_12_u002e_0_ = _e1358;
                                    ra_f_u002e_sroa_u002e_0_u002e_0_ = _e1784;
                                    ra_f_u002e_sroa_u002e_8_u002e_0_ = _e1786;
                                    ra_f_u002e_sroa_u002e_11_u002e_0_ = _e1788;
                                    rb_f_u002e_sroa_u002e_0_u002e_0_ = (_e1353 + _e1783);
                                    rb_f_u002e_sroa_u002e_8_u002e_0_ = (_e1354 + _e1785);
                                    rb_f_u002e_sroa_u002e_11_u002e_0_ = (_e1355 + _e1787);
                                    r_side_f_u002e_sroa_u002e_0_u002e_0_ = _e1784;
                                    r_side_f_u002e_sroa_u002e_6_u002e_0_ = _e1786;
                                    r_side_f_u002e_sroa_u002e_9_u002e_0_ = _e1788;
                                    _0_u002e_pn = dot(vec3<f32>(_e679, _e684, _e689), vec3<f32>((((_e793 - _e829) + _e1749) - ((_e792 - _e831) + _e1752)), (((_e794 - _e827) + _e1750) - ((_e791 - _e833) + _e1753)), (((_e795 - _e825) + _e1751) - ((_e790 - _e835) + _e1754))));
                                } else {
                                    let _e1821 = (dot(vec3<f32>(_e1759, _e1762, _e1765), vec3<f32>(_e679, _e684, _e689)) * 0.5f);
                                    let _e1822 = (_e679 * _e1821);
                                    let _e1824 = (_e684 * _e1821);
                                    let _e1826 = (_e689 * _e1821);
                                    let _e1828 = (_e1353 + _e1822);
                                    let _e1829 = (_e1354 + _e1824);
                                    let _e1830 = (_e1355 + _e1826);
                                    r_side_u002e_sroa_u002e_0_u002e_0_ = _e1353;
                                    r_side_u002e_sroa_u002e_8_u002e_0_ = _e1354;
                                    r_side_u002e_sroa_u002e_12_u002e_0_ = _e1355;
                                    ra_f_u002e_sroa_u002e_0_u002e_0_ = (_e1356 - _e1822);
                                    ra_f_u002e_sroa_u002e_8_u002e_0_ = (_e1357 - _e1824);
                                    ra_f_u002e_sroa_u002e_11_u002e_0_ = (_e1358 - _e1826);
                                    rb_f_u002e_sroa_u002e_0_u002e_0_ = _e1828;
                                    rb_f_u002e_sroa_u002e_8_u002e_0_ = _e1829;
                                    rb_f_u002e_sroa_u002e_11_u002e_0_ = _e1830;
                                    r_side_f_u002e_sroa_u002e_0_u002e_0_ = _e1828;
                                    r_side_f_u002e_sroa_u002e_6_u002e_0_ = _e1829;
                                    r_side_f_u002e_sroa_u002e_9_u002e_0_ = _e1830;
                                    _0_u002e_pn = dot(vec3<f32>(_e679, _e684, _e689), vec3<f32>((((_e793 - _e829) + _e1749) - ((_e792 - _e831) + _e1752)), (((_e794 - _e827) + _e1750) - ((_e791 - _e833) + _e1753)), (((_e795 - _e825) + _e1751) - ((_e790 - _e835) + _e1754))));
                                }
                                let _e1845 = r_side_u002e_sroa_u002e_0_u002e_0_;
                                let _e1847 = r_side_u002e_sroa_u002e_8_u002e_0_;
                                let _e1849 = r_side_u002e_sroa_u002e_12_u002e_0_;
                                let _e1851 = ra_f_u002e_sroa_u002e_0_u002e_0_;
                                let _e1853 = ra_f_u002e_sroa_u002e_8_u002e_0_;
                                let _e1855 = ra_f_u002e_sroa_u002e_11_u002e_0_;
                                let _e1857 = rb_f_u002e_sroa_u002e_0_u002e_0_;
                                let _e1859 = rb_f_u002e_sroa_u002e_8_u002e_0_;
                                let _e1861 = rb_f_u002e_sroa_u002e_11_u002e_0_;
                                let _e1863 = r_side_f_u002e_sroa_u002e_0_u002e_0_;
                                let _e1865 = r_side_f_u002e_sroa_u002e_6_u002e_0_;
                                let _e1867 = r_side_f_u002e_sroa_u002e_9_u002e_0_;
                                let _e1869 = _0_u002e_pn;
                                let _e1870 = (((_e1722 + 0.01f) * 0.00999999f) + _e1869);
                                let _e1891 = dot(vec3<f32>(((_e1109 * _e1853) - (_e1107 * _e1855)), ((_e1105 * _e1855) - (_e1109 * _e1851)), ((_e1107 * _e1851) - (_e1105 * _e1853))), vec3<f32>(_e954, _e952, _e950));
                                let _e1894 = dot(vec3<f32>(((_e1109 * _e1859) - (_e1107 * _e1861)), ((_e1105 * _e1861) - (_e1109 * _e1857)), ((_e1107 * _e1857) - (_e1105 * _e1859))), vec3<f32>(_e1025, _e1023, _e1021));
                                let _e1914 = (dot(vec3<f32>(_e1105, _e1107, _e1109), vec3<f32>(((_e1150 + (_e1105 * _e1891)) - (_e1153 + (_e1105 * _e1894))), ((_e1151 + (_e1107 * _e1891)) - (_e1154 + (_e1107 * _e1894))), ((_e1152 + (_e1109 * _e1891)) - (_e1155 + (_e1109 * _e1894))))) + 0f);
                                let _e1935 = dot(vec3<f32>(((_e1118 * _e1853) - (_e1115 * _e1855)), ((_e1112 * _e1855) - (_e1118 * _e1851)), ((_e1115 * _e1851) - (_e1112 * _e1853))), vec3<f32>(_e954, _e952, _e950));
                                let _e1938 = dot(vec3<f32>(((_e1118 * _e1859) - (_e1115 * _e1861)), ((_e1112 * _e1861) - (_e1118 * _e1857)), ((_e1115 * _e1857) - (_e1112 * _e1859))), vec3<f32>(_e1025, _e1023, _e1021));
                                let _e1958 = (dot(vec3<f32>(_e1112, _e1115, _e1118), vec3<f32>(((_e1150 + (_e1112 * _e1935)) - (_e1153 + (_e1112 * _e1938))), ((_e1151 + (_e1115 * _e1935)) - (_e1154 + (_e1115 * _e1938))), ((_e1152 + (_e1118 * _e1935)) - (_e1155 + (_e1118 * _e1938))))) + 0f);
                                let _e1960 = (_e1231 + (_e1246 * _e1870));
                                let _e1964 = select(_e1960, 0f, (_e1960 > 0f));
                                let _e1966 = (_e1236 + (_e1251 * _e1914));
                                let _e1968 = (_e1241 + (_e1256 * _e1958));
                                let _e1970 = (_e694 * abs(_e1964));
                                let _e1972 = (_e699 * abs(_e1964));
                                if ((_e1970 <= 0f) | (_e1972 <= 0f)) {
                                    if (_e1970 > 0f) {
                                        t1_u002e_sroa_u002e_0_u002e_0_1 = min(max(_e1966, -(_e1970)), _e1970);
                                    } else {
                                        t1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    }
                                    let _e1987 = t1_u002e_sroa_u002e_0_u002e_0_1;
                                    if (_e1972 > 0f) {
                                        f_u002e_sroa_u002e_5_u002e_0_ = _e1987;
                                        f_u002e_sroa_u002e_8_u002e_0_ = min(max(_e1968, -(_e1972)), _e1972);
                                    } else {
                                        f_u002e_sroa_u002e_5_u002e_0_ = _e1987;
                                        f_u002e_sroa_u002e_8_u002e_0_ = 0f;
                                    }
                                } else {
                                    let _e1998 = (_e1966 / _e1970);
                                    let _e1999 = (_e1968 / _e1972);
                                    let _e2002 = ((_e1998 * _e1998) + (_e1999 * _e1999));
                                    if (_e2002 > 1f) {
                                        k_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e2002));
                                    } else {
                                        k_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                    }
                                    let _e2012 = k_u002e_sroa_u002e_0_u002e_0_;
                                    f_u002e_sroa_u002e_5_u002e_0_ = (_e1966 * _e2012);
                                    f_u002e_sroa_u002e_8_u002e_0_ = (_e1968 * _e2012);
                                }
                                let _e2018 = f_u002e_sroa_u002e_5_u002e_0_;
                                let _e2020 = f_u002e_sroa_u002e_8_u002e_0_;
                                if (!((((_e1964 <= _e1964) && (0f <= 0f)) && (_e1964 == 0f))) | (abs(_e1870) >= 0.0000001f)) {
                                    na_2[0u] = bitcast<u32>(_e1156);
                                    na_2[(0u + 1u)] = bitcast<u32>(_e1157);
                                    na_2[(0u + 2u)] = bitcast<u32>(_e1158);
                                    let _e2043 = ((_e1158 * _e1847) - (_e1157 * _e1849));
                                    let _e2046 = ((_e1156 * _e1849) - (_e1158 * _e1845));
                                    let _e2049 = ((_e1157 * _e1845) - (_e1156 * _e1847));
                                    ta_2[0u] = bitcast<u32>(_e2043);
                                    ta_2[(0u + 1u)] = bitcast<u32>(_e2046);
                                    ta_2[(0u + 2u)] = bitcast<u32>(_e2049);
                                    x_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                                    loop {
                                        let _e2062 = x_u002e_sroa_u002e_0_u002e_0_2;
                                        let _e2066 = ta_2[(0u + _e2062)];
                                        let _e2068 = (_e1246 * bitcast<f32>(_e2066));
                                        let _e2073 = (0u + ((_e2062 * 24u) / 4u));
                                        let _e2075 = (_e2073 + 18u);
                                        let _e2079 = na_2[(0u + _e2062)];
                                        let _e2081 = (_e1246 * bitcast<f32>(_e2079));
                                        let _e2086 = (0u + ((_e2062 * 24u) / 4u));
                                        let _e2089 = h[_e2086];
                                        h[_e2086] = bitcast<u32>(((_e2081 * _e1156) + bitcast<f32>(_e2089)));
                                        let _e2097 = (_e2073 + 21u);
                                        let _e2100 = h[_e2097];
                                        h[_e2097] = bitcast<u32>(((_e2068 * _e2043) + bitcast<f32>(_e2100)));
                                        let _e2108 = (_e2086 + 3u);
                                        let _e2111 = h[_e2108];
                                        h[_e2108] = bitcast<u32>(((_e2081 * _e2043) + bitcast<f32>(_e2111)));
                                        let _e2120 = h[_e2075];
                                        h[_e2075] = bitcast<u32>(((_e1156 * _e2068) + bitcast<f32>(_e2120)));
                                        let _e2128 = (_e2086 + 1u);
                                        let _e2131 = h[_e2128];
                                        h[_e2128] = bitcast<u32>(((_e2081 * _e1157) + bitcast<f32>(_e2131)));
                                        let _e2139 = (_e2073 + 22u);
                                        let _e2142 = h[_e2139];
                                        h[_e2139] = bitcast<u32>(((_e2068 * _e2046) + bitcast<f32>(_e2142)));
                                        let _e2150 = (_e2086 + 4u);
                                        let _e2153 = h[_e2150];
                                        h[_e2150] = bitcast<u32>(((_e2081 * _e2046) + bitcast<f32>(_e2153)));
                                        let _e2161 = (_e2073 + 19u);
                                        let _e2164 = h[_e2161];
                                        h[_e2161] = bitcast<u32>(((_e1157 * _e2068) + bitcast<f32>(_e2164)));
                                        let _e2172 = (_e2086 + 2u);
                                        let _e2175 = h[_e2172];
                                        h[_e2172] = bitcast<u32>(((_e2081 * _e1158) + bitcast<f32>(_e2175)));
                                        let _e2183 = (_e2073 + 23u);
                                        let _e2186 = h[_e2183];
                                        h[_e2183] = bitcast<u32>(((_e2068 * _e2049) + bitcast<f32>(_e2186)));
                                        let _e2194 = (_e2086 + 5u);
                                        let _e2197 = h[_e2194];
                                        h[_e2194] = bitcast<u32>(((_e2081 * _e2049) + bitcast<f32>(_e2197)));
                                        let _e2205 = (_e2073 + 20u);
                                        let _e2208 = h[_e2205];
                                        h[_e2205] = bitcast<u32>(((_e1158 * _e2068) + bitcast<f32>(_e2208)));
                                        let _e2218 = na_2[(0u + _e2062)];
                                        let _e2221 = (0u + _e2062);
                                        let _e2224 = b[_e2221];
                                        b[_e2221] = bitcast<u32>((bitcast<f32>(_e2224) + (_e1964 * bitcast<f32>(_e2218))));
                                        let _e2233 = ta_2[(0u + _e2062)];
                                        let _e2237 = (_e2221 + 3u);
                                        let _e2240 = b[_e2237];
                                        b[_e2237] = bitcast<u32>((bitcast<f32>(_e2240) + (_e1964 * bitcast<f32>(_e2233))));
                                        let _e2247 = (_e2062 + 1u);
                                        if (_e2247 == 3u) {
                                            break;
                                        } else {
                                            x_u002e_sroa_u002e_0_u002e_0_2 = _e2247;
                                            continue;
                                        }
                                    }
                                }
                                if (!((((_e2018 <= _e2018) && (0f <= 0f)) && (_e2018 == 0f))) | (abs(_e1914) >= 0.0000001f)) {
                                    na_1[0u] = bitcast<u32>(_e1159);
                                    na_1[(0u + 1u)] = bitcast<u32>(_e1160);
                                    na_1[(0u + 2u)] = bitcast<u32>(_e1161);
                                    let _e2273 = ((_e1161 * _e1865) - (_e1160 * _e1867));
                                    let _e2276 = ((_e1159 * _e1867) - (_e1161 * _e1863));
                                    let _e2279 = ((_e1160 * _e1863) - (_e1159 * _e1865));
                                    ta_1[0u] = bitcast<u32>(_e2273);
                                    ta_1[(0u + 1u)] = bitcast<u32>(_e2276);
                                    ta_1[(0u + 2u)] = bitcast<u32>(_e2279);
                                    x_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    loop {
                                        let _e2292 = x_u002e_sroa_u002e_0_u002e_0_1;
                                        let _e2296 = ta_1[(0u + _e2292)];
                                        let _e2298 = (_e1251 * bitcast<f32>(_e2296));
                                        let _e2303 = (0u + ((_e2292 * 24u) / 4u));
                                        let _e2305 = (_e2303 + 18u);
                                        let _e2309 = na_1[(0u + _e2292)];
                                        let _e2311 = (_e1251 * bitcast<f32>(_e2309));
                                        let _e2316 = (0u + ((_e2292 * 24u) / 4u));
                                        let _e2319 = h[_e2316];
                                        h[_e2316] = bitcast<u32>(((_e2311 * _e1159) + bitcast<f32>(_e2319)));
                                        let _e2327 = (_e2303 + 21u);
                                        let _e2330 = h[_e2327];
                                        h[_e2327] = bitcast<u32>(((_e2298 * _e2273) + bitcast<f32>(_e2330)));
                                        let _e2338 = (_e2316 + 3u);
                                        let _e2341 = h[_e2338];
                                        h[_e2338] = bitcast<u32>(((_e2311 * _e2273) + bitcast<f32>(_e2341)));
                                        let _e2350 = h[_e2305];
                                        h[_e2305] = bitcast<u32>(((_e1159 * _e2298) + bitcast<f32>(_e2350)));
                                        let _e2358 = (_e2316 + 1u);
                                        let _e2361 = h[_e2358];
                                        h[_e2358] = bitcast<u32>(((_e2311 * _e1160) + bitcast<f32>(_e2361)));
                                        let _e2369 = (_e2303 + 22u);
                                        let _e2372 = h[_e2369];
                                        h[_e2369] = bitcast<u32>(((_e2298 * _e2276) + bitcast<f32>(_e2372)));
                                        let _e2380 = (_e2316 + 4u);
                                        let _e2383 = h[_e2380];
                                        h[_e2380] = bitcast<u32>(((_e2311 * _e2276) + bitcast<f32>(_e2383)));
                                        let _e2391 = (_e2303 + 19u);
                                        let _e2394 = h[_e2391];
                                        h[_e2391] = bitcast<u32>(((_e1160 * _e2298) + bitcast<f32>(_e2394)));
                                        let _e2402 = (_e2316 + 2u);
                                        let _e2405 = h[_e2402];
                                        h[_e2402] = bitcast<u32>(((_e2311 * _e1161) + bitcast<f32>(_e2405)));
                                        let _e2413 = (_e2303 + 23u);
                                        let _e2416 = h[_e2413];
                                        h[_e2413] = bitcast<u32>(((_e2298 * _e2279) + bitcast<f32>(_e2416)));
                                        let _e2424 = (_e2316 + 5u);
                                        let _e2427 = h[_e2424];
                                        h[_e2424] = bitcast<u32>(((_e2311 * _e2279) + bitcast<f32>(_e2427)));
                                        let _e2435 = (_e2303 + 20u);
                                        let _e2438 = h[_e2435];
                                        h[_e2435] = bitcast<u32>(((_e1161 * _e2298) + bitcast<f32>(_e2438)));
                                        let _e2448 = na_1[(0u + _e2292)];
                                        let _e2451 = (0u + _e2292);
                                        let _e2454 = b[_e2451];
                                        b[_e2451] = bitcast<u32>((bitcast<f32>(_e2454) + (_e2018 * bitcast<f32>(_e2448))));
                                        let _e2463 = ta_1[(0u + _e2292)];
                                        let _e2467 = (_e2451 + 3u);
                                        let _e2470 = b[_e2467];
                                        b[_e2467] = bitcast<u32>((bitcast<f32>(_e2470) + (_e2018 * bitcast<f32>(_e2463))));
                                        let _e2477 = (_e2292 + 1u);
                                        if (_e2477 == 3u) {
                                            break;
                                        } else {
                                            x_u002e_sroa_u002e_0_u002e_0_1 = _e2477;
                                            continue;
                                        }
                                    }
                                }
                                if (!((((_e2020 <= _e2020) && (0f <= 0f)) && (_e2020 == 0f))) | (abs(_e1958) >= 0.0000001f)) {
                                    na[0u] = bitcast<u32>(_e1162);
                                    na[(0u + 1u)] = bitcast<u32>(_e1163);
                                    na[(0u + 2u)] = bitcast<u32>(_e1164);
                                    let _e2503 = ((_e1164 * _e1865) - (_e1163 * _e1867));
                                    let _e2506 = ((_e1162 * _e1867) - (_e1164 * _e1863));
                                    let _e2509 = ((_e1163 * _e1863) - (_e1162 * _e1865));
                                    ta[0u] = bitcast<u32>(_e2503);
                                    ta[(0u + 1u)] = bitcast<u32>(_e2506);
                                    ta[(0u + 2u)] = bitcast<u32>(_e2509);
                                    x_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                    loop {
                                        let _e2522 = x_u002e_sroa_u002e_0_u002e_0_;
                                        let _e2526 = ta[(0u + _e2522)];
                                        let _e2528 = (_e1256 * bitcast<f32>(_e2526));
                                        let _e2533 = (0u + ((_e2522 * 24u) / 4u));
                                        let _e2535 = (_e2533 + 18u);
                                        let _e2539 = na[(0u + _e2522)];
                                        let _e2541 = (_e1256 * bitcast<f32>(_e2539));
                                        let _e2546 = (0u + ((_e2522 * 24u) / 4u));
                                        let _e2549 = h[_e2546];
                                        h[_e2546] = bitcast<u32>(((_e2541 * _e1162) + bitcast<f32>(_e2549)));
                                        let _e2557 = (_e2533 + 21u);
                                        let _e2560 = h[_e2557];
                                        h[_e2557] = bitcast<u32>(((_e2528 * _e2503) + bitcast<f32>(_e2560)));
                                        let _e2568 = (_e2546 + 3u);
                                        let _e2571 = h[_e2568];
                                        h[_e2568] = bitcast<u32>(((_e2541 * _e2503) + bitcast<f32>(_e2571)));
                                        let _e2580 = h[_e2535];
                                        h[_e2535] = bitcast<u32>(((_e1162 * _e2528) + bitcast<f32>(_e2580)));
                                        let _e2588 = (_e2546 + 1u);
                                        let _e2591 = h[_e2588];
                                        h[_e2588] = bitcast<u32>(((_e2541 * _e1163) + bitcast<f32>(_e2591)));
                                        let _e2599 = (_e2533 + 22u);
                                        let _e2602 = h[_e2599];
                                        h[_e2599] = bitcast<u32>(((_e2528 * _e2506) + bitcast<f32>(_e2602)));
                                        let _e2610 = (_e2546 + 4u);
                                        let _e2613 = h[_e2610];
                                        h[_e2610] = bitcast<u32>(((_e2541 * _e2506) + bitcast<f32>(_e2613)));
                                        let _e2621 = (_e2533 + 19u);
                                        let _e2624 = h[_e2621];
                                        h[_e2621] = bitcast<u32>(((_e1163 * _e2528) + bitcast<f32>(_e2624)));
                                        let _e2632 = (_e2546 + 2u);
                                        let _e2635 = h[_e2632];
                                        h[_e2632] = bitcast<u32>(((_e2541 * _e1164) + bitcast<f32>(_e2635)));
                                        let _e2643 = (_e2533 + 23u);
                                        let _e2646 = h[_e2643];
                                        h[_e2643] = bitcast<u32>(((_e2528 * _e2509) + bitcast<f32>(_e2646)));
                                        let _e2654 = (_e2546 + 5u);
                                        let _e2657 = h[_e2654];
                                        h[_e2654] = bitcast<u32>(((_e2541 * _e2509) + bitcast<f32>(_e2657)));
                                        let _e2665 = (_e2533 + 20u);
                                        let _e2668 = h[_e2665];
                                        h[_e2665] = bitcast<u32>(((_e1164 * _e2528) + bitcast<f32>(_e2668)));
                                        let _e2678 = na[(0u + _e2522)];
                                        let _e2681 = (0u + _e2522);
                                        let _e2684 = b[_e2681];
                                        b[_e2681] = bitcast<u32>((bitcast<f32>(_e2684) + (_e2020 * bitcast<f32>(_e2678))));
                                        let _e2693 = ta[(0u + _e2522)];
                                        let _e2697 = (_e2681 + 3u);
                                        let _e2700 = b[_e2697];
                                        b[_e2697] = bitcast<u32>((bitcast<f32>(_e2700) + (_e2020 * bitcast<f32>(_e2693))));
                                        let _e2707 = (_e2522 + 1u);
                                        if (_e2707 == 3u) {
                                            break;
                                        } else {
                                            x_u002e_sroa_u002e_0_u002e_0_ = _e2707;
                                            continue;
                                        }
                                    }
                                }
                            }
                            let _e2712 = (_e1194 + 1u);
                            if (_e2712 == _e716) {
                                break;
                            } else {
                                point_index_u002e_sroa_u002e_0_u002e_0_ = _e2712;
                                continue;
                            }
                        }
                    }
                }
                let _e2716 = (_e655 + 1u);
                if (_e2716 == _e550) {
                    break;
                } else {
                    pair_index_u002e_sroa_u002e_0_u002e_0_ = _e2716;
                    continue;
                }
            }
        }
        let _e2723 = storage_0_0_[(_e22 + 12u)];
        let _e2729 = storage_0_0_[(_e22 + 13u)];
        let _e2730 = u32(_e2729);
        if (_e2730 == 0u) {
        } else {
            let _e2742 = (0u + 21u);
            let _e2744 = (0u + 22u);
            let _e2746 = (0u + 23u);
            let _e2748 = (0u + 3u);
            let _e2750 = (0u + 27u);
            let _e2752 = (0u + 28u);
            let _e2754 = (0u + 29u);
            let _e2756 = (0u + 4u);
            let _e2758 = (0u + 33u);
            let _e2760 = (0u + 34u);
            let _e2762 = (0u + 35u);
            let _e2764 = (0u + 5u);
            row_index_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e2768 = row_index_u002e_sroa_u002e_0_;
                let _e2771 = ((_e2768 + u32(_e2723)) * 12u);
                let _e2776 = storage_0_1_[(_e2771 + 8u)];
                let _e2779 = storage_0_1_[_e2771];
                let _e2780 = (_e2776 * _e2779);
                let _e2785 = storage_0_1_[(_e2771 | 1u)];
                let _e2786 = (_e2776 * _e2785);
                let _e2791 = storage_0_1_[(_e2771 | 2u)];
                let _e2792 = (_e2776 * _e2791);
                na_4[0u] = bitcast<u32>(_e2780);
                na_4[(0u + 1u)] = bitcast<u32>(_e2786);
                na_4[(0u + 2u)] = bitcast<u32>(_e2792);
                let _e2806 = storage_0_1_[(_e2771 + 4u)];
                let _e2811 = storage_0_1_[(_e2771 + 5u)];
                let _e2816 = storage_0_1_[(_e2771 + 6u)];
                let _e2819 = ((_e2792 * _e2811) - (_e2786 * _e2816));
                let _e2822 = ((_e2780 * _e2816) - (_e2792 * _e2806));
                let _e2825 = ((_e2786 * _e2806) - (_e2780 * _e2811));
                ta_4[0u] = bitcast<u32>(_e2819);
                ta_4[(0u + 1u)] = bitcast<u32>(_e2822);
                ta_4[(0u + 2u)] = bitcast<u32>(_e2825);
                let _e2839 = storage_0_1_[(_e2771 | 3u)];
                let _e2844 = storage_0_1_[(_e2771 + 7u)];
                let _e2849 = storage_0_1_[(_e2771 + 9u)];
                if (_e2849 > 0.5f) {
                    let _e2852 = (_e2839 * _e2780);
                    let _e2855 = h[_e2742];
                    h[_e2742] = bitcast<u32>((bitcast<f32>(_e2855) + (_e2852 * _e2780)));
                    let _e2864 = h[_e2744];
                    h[_e2744] = bitcast<u32>((bitcast<f32>(_e2864) + (_e2852 * _e2786)));
                    let _e2873 = h[_e2746];
                    h[_e2746] = bitcast<u32>((bitcast<f32>(_e2873) + (_e2852 * _e2792)));
                    let _e2883 = b[_e2748];
                    b[_e2748] = bitcast<u32>((bitcast<f32>(_e2883) + (_e2844 * _e2780)));
                    let _e2889 = (_e2839 * _e2786);
                    let _e2892 = h[_e2750];
                    h[_e2750] = bitcast<u32>((bitcast<f32>(_e2892) + (_e2889 * _e2780)));
                    let _e2901 = h[_e2752];
                    h[_e2752] = bitcast<u32>((bitcast<f32>(_e2901) + (_e2889 * _e2786)));
                    let _e2910 = h[_e2754];
                    h[_e2754] = bitcast<u32>((bitcast<f32>(_e2910) + (_e2889 * _e2792)));
                    let _e2920 = b[_e2756];
                    b[_e2756] = bitcast<u32>((bitcast<f32>(_e2920) + (_e2844 * _e2786)));
                    let _e2926 = (_e2839 * _e2792);
                    let _e2929 = h[_e2758];
                    h[_e2758] = bitcast<u32>((bitcast<f32>(_e2929) + (_e2926 * _e2780)));
                    let _e2938 = h[_e2760];
                    h[_e2760] = bitcast<u32>((bitcast<f32>(_e2938) + (_e2926 * _e2786)));
                    let _e2947 = h[_e2762];
                    h[_e2762] = bitcast<u32>((bitcast<f32>(_e2947) + (_e2926 * _e2792)));
                    let _e2957 = b[_e2764];
                    b[_e2764] = bitcast<u32>((bitcast<f32>(_e2957) + (_e2844 * _e2792)));
                } else {
                    x_u002e_sroa_u002e_0_u002e_0_4 = 0u;
                    loop {
                        let _e2966 = x_u002e_sroa_u002e_0_u002e_0_4;
                        let _e2970 = ta_4[(0u + _e2966)];
                        let _e2972 = (_e2839 * bitcast<f32>(_e2970));
                        let _e2977 = (0u + ((_e2966 * 24u) / 4u));
                        let _e2979 = (_e2977 + 18u);
                        let _e2983 = na_4[(0u + _e2966)];
                        let _e2985 = (_e2839 * bitcast<f32>(_e2983));
                        let _e2990 = (0u + ((_e2966 * 24u) / 4u));
                        let _e2993 = h[_e2990];
                        h[_e2990] = bitcast<u32>(((_e2985 * _e2780) + bitcast<f32>(_e2993)));
                        let _e3001 = (_e2977 + 21u);
                        let _e3004 = h[_e3001];
                        h[_e3001] = bitcast<u32>(((_e2972 * _e2819) + bitcast<f32>(_e3004)));
                        let _e3012 = (_e2990 + 3u);
                        let _e3015 = h[_e3012];
                        h[_e3012] = bitcast<u32>(((_e2985 * _e2819) + bitcast<f32>(_e3015)));
                        let _e3024 = h[_e2979];
                        h[_e2979] = bitcast<u32>(((_e2780 * _e2972) + bitcast<f32>(_e3024)));
                        let _e3032 = (_e2990 + 1u);
                        let _e3035 = h[_e3032];
                        h[_e3032] = bitcast<u32>(((_e2985 * _e2786) + bitcast<f32>(_e3035)));
                        let _e3043 = (_e2977 + 22u);
                        let _e3046 = h[_e3043];
                        h[_e3043] = bitcast<u32>(((_e2972 * _e2822) + bitcast<f32>(_e3046)));
                        let _e3054 = (_e2990 + 4u);
                        let _e3057 = h[_e3054];
                        h[_e3054] = bitcast<u32>(((_e2985 * _e2822) + bitcast<f32>(_e3057)));
                        let _e3065 = (_e2977 + 19u);
                        let _e3068 = h[_e3065];
                        h[_e3065] = bitcast<u32>(((_e2786 * _e2972) + bitcast<f32>(_e3068)));
                        let _e3076 = (_e2990 + 2u);
                        let _e3079 = h[_e3076];
                        h[_e3076] = bitcast<u32>(((_e2985 * _e2792) + bitcast<f32>(_e3079)));
                        let _e3087 = (_e2977 + 23u);
                        let _e3090 = h[_e3087];
                        h[_e3087] = bitcast<u32>(((_e2972 * _e2825) + bitcast<f32>(_e3090)));
                        let _e3098 = (_e2990 + 5u);
                        let _e3101 = h[_e3098];
                        h[_e3098] = bitcast<u32>(((_e2985 * _e2825) + bitcast<f32>(_e3101)));
                        let _e3109 = (_e2977 + 20u);
                        let _e3112 = h[_e3109];
                        h[_e3109] = bitcast<u32>(((_e2792 * _e2972) + bitcast<f32>(_e3112)));
                        let _e3122 = na_4[(0u + _e2966)];
                        let _e3125 = (0u + _e2966);
                        let _e3128 = b[_e3125];
                        b[_e3125] = bitcast<u32>((bitcast<f32>(_e3128) + (_e2844 * bitcast<f32>(_e3122))));
                        let _e3137 = ta_4[(0u + _e2966)];
                        let _e3141 = (_e3125 + 3u);
                        let _e3144 = b[_e3141];
                        b[_e3141] = bitcast<u32>((bitcast<f32>(_e3144) + (_e2844 * bitcast<f32>(_e3137))));
                        let _e3151 = (_e2966 + 1u);
                        if (_e3151 == 3u) {
                            break;
                        } else {
                            x_u002e_sroa_u002e_0_u002e_0_4 = _e3151;
                            continue;
                        }
                    }
                }
                let _e3156 = (_e2768 + 1u);
                if (_e3156 == _e2730) {
                    break;
                } else {
                    row_index_u002e_sroa_u002e_0_ = _e3156;
                    continue;
                }
            }
        }
        let _e3161 = b[0u];
        let _e3162 = bitcast<f32>(_e3161);
        let _e3168 = b[(0u + 1u)];
        let _e3174 = b[(0u + 2u)];
        let _e3180 = b[(0u + 3u)];
        let _e3186 = b[(0u + 4u)];
        let _e3192 = b[(0u + 5u)];
        l[0u] = 0u;
        l[(0u + 1u)] = 0u;
        l[(0u + 2u)] = 0u;
        l[(0u + 3u)] = 0u;
        l[(0u + 4u)] = 0u;
        l[(0u + 5u)] = 0u;
        l[(0u + 6u)] = 0u;
        l[(0u + 7u)] = 0u;
        l[(0u + 8u)] = 0u;
        l[(0u + 9u)] = 0u;
        l[(0u + 10u)] = 0u;
        l[(0u + 11u)] = 0u;
        l[(0u + 12u)] = 0u;
        l[(0u + 13u)] = 0u;
        l[(0u + 14u)] = 0u;
        l[(0u + 15u)] = 0u;
        l[(0u + 16u)] = 0u;
        l[(0u + 17u)] = 0u;
        l[(0u + 18u)] = 0u;
        l[(0u + 19u)] = 0u;
        l[(0u + 20u)] = 0u;
        l[(0u + 21u)] = 0u;
        l[(0u + 22u)] = 0u;
        l[(0u + 23u)] = 0u;
        l[(0u + 24u)] = 0u;
        l[(0u + 25u)] = 0u;
        l[(0u + 26u)] = 0u;
        l[(0u + 27u)] = 0u;
        l[(0u + 28u)] = 0u;
        l[(0u + 29u)] = 0u;
        l[(0u + 30u)] = 0u;
        l[(0u + 31u)] = 0u;
        l[(0u + 32u)] = 0u;
        l[(0u + 33u)] = 0u;
        l[(0u + 34u)] = 0u;
        l[(0u + 35u)] = 0u;
        d[0u] = 0u;
        d[(0u + 1u)] = 0u;
        d[(0u + 2u)] = 0u;
        d[(0u + 3u)] = 0u;
        d[(0u + 4u)] = 0u;
        d[(0u + 5u)] = 0u;
        ok_u002e_sroa_u002e_0_u002e_0_ = 1f;
        sroa_u002e_0_u002e_0_ = 0u;
        loop {
            let _e3425 = ok_u002e_sroa_u002e_0_u002e_0_;
            let _e3427 = sroa_u002e_0_u002e_0_;
            let _e3430 = (_e3427 * 24u);
            let _e3433 = (0u + (_e3430 / 4u));
            let _e3436 = (0u + (_e3430 / 4u));
            let _e3437 = (0u + _e3427);
            let _e3440 = ((0u + _e3427) + (_e3430 / 4u));
            let _e3443 = (0u + (_e3430 / 4u));
            let _e3446 = h[_e3433];
            let _e3447 = bitcast<f32>(_e3446);
            let _e3449 = (_e3427 == 0u);
            if _e3449 {
                d[_e3437] = bitcast<u32>(_e3447);
                l[_e3440] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_ = select(0f, _e3425, !((_e3447 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_ = _e3425;
            }
            let _e3465 = ok_u002e_sroa_u002e_0_u002e_3_;
            if _e3449 {
            } else {
                let _e3468 = d[0u];
                l[_e3443] = bitcast<u32>((_e3447 / bitcast<f32>(_e3468)));
            }
            if (_e3427 == 0u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e3465;
            } else {
                let _e3481 = h[(_e3433 + 1u)];
                let _e3485 = l[_e3436];
                let _e3489 = d[0u];
                let _e3494 = l[(0u + 6u)];
                let _e3497 = (bitcast<f32>(_e3481) - ((bitcast<f32>(_e3485) * bitcast<f32>(_e3489)) * bitcast<f32>(_e3494)));
                let _e3499 = (_e3427 == 1u);
                if _e3499 {
                    d[_e3437] = bitcast<u32>(_e3497);
                    l[_e3440] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_1_ = select(0f, _e3465, !((_e3497 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_1_ = _e3465;
                }
                let _e3515 = ok_u002e_sroa_u002e_0_u002e_3_u002e_1_;
                if _e3499 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e3515;
                } else {
                    let _e3519 = d[(0u + 1u)];
                    l[(_e3443 + 1u)] = bitcast<u32>((_e3497 / bitcast<f32>(_e3519)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e3515;
                }
            }
            let _e3529 = ok_u002e_sroa_u002e_0_u002e_2_u002e_1_;
            if (_e3427 < 2u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e3529;
            } else {
                let _e3537 = h[(_e3433 + 2u)];
                let _e3541 = l[_e3436];
                let _e3545 = d[0u];
                let _e3550 = l[(0u + 12u)];
                let _e3558 = l[(_e3436 + 1u)];
                let _e3562 = d[(0u + 1u)];
                let _e3567 = l[(0u + 13u)];
                let _e3570 = ((bitcast<f32>(_e3537) - ((bitcast<f32>(_e3541) * bitcast<f32>(_e3545)) * bitcast<f32>(_e3550))) - ((bitcast<f32>(_e3558) * bitcast<f32>(_e3562)) * bitcast<f32>(_e3567)));
                let _e3572 = (_e3427 == 2u);
                if _e3572 {
                    d[_e3437] = bitcast<u32>(_e3570);
                    l[_e3440] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_2_ = select(0f, _e3529, !((_e3570 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_2_ = _e3529;
                }
                let _e3588 = ok_u002e_sroa_u002e_0_u002e_3_u002e_2_;
                if _e3572 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e3588;
                } else {
                    let _e3592 = d[(0u + 2u)];
                    l[(_e3443 + 2u)] = bitcast<u32>((_e3570 / bitcast<f32>(_e3592)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e3588;
                }
            }
            let _e3602 = ok_u002e_sroa_u002e_0_u002e_2_u002e_2_;
            if (_e3427 < 3u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e3602;
            } else {
                let _e3610 = h[(_e3433 + 3u)];
                let _e3614 = l[_e3436];
                let _e3618 = d[0u];
                let _e3623 = l[(0u + 18u)];
                let _e3631 = l[(_e3436 + 1u)];
                let _e3635 = d[(0u + 1u)];
                let _e3640 = l[(0u + 19u)];
                let _e3648 = l[(_e3436 + 2u)];
                let _e3652 = d[(0u + 2u)];
                let _e3657 = l[(0u + 20u)];
                let _e3660 = (((bitcast<f32>(_e3610) - ((bitcast<f32>(_e3614) * bitcast<f32>(_e3618)) * bitcast<f32>(_e3623))) - ((bitcast<f32>(_e3631) * bitcast<f32>(_e3635)) * bitcast<f32>(_e3640))) - ((bitcast<f32>(_e3648) * bitcast<f32>(_e3652)) * bitcast<f32>(_e3657)));
                let _e3662 = (_e3427 == 3u);
                if _e3662 {
                    d[_e3437] = bitcast<u32>(_e3660);
                    l[_e3440] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_3_ = select(0f, _e3602, !((_e3660 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_3_ = _e3602;
                }
                let _e3678 = ok_u002e_sroa_u002e_0_u002e_3_u002e_3_;
                if _e3662 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e3678;
                } else {
                    let _e3682 = d[(0u + 3u)];
                    l[(_e3443 + 3u)] = bitcast<u32>((_e3660 / bitcast<f32>(_e3682)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e3678;
                }
            }
            let _e3692 = ok_u002e_sroa_u002e_0_u002e_2_u002e_3_;
            if (_e3427 < 4u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e3692;
            } else {
                let _e3700 = h[(_e3433 + 4u)];
                let _e3704 = l[_e3436];
                let _e3708 = d[0u];
                let _e3713 = l[(0u + 24u)];
                let _e3721 = l[(_e3436 + 1u)];
                let _e3725 = d[(0u + 1u)];
                let _e3730 = l[(0u + 25u)];
                let _e3738 = l[(_e3436 + 2u)];
                let _e3742 = d[(0u + 2u)];
                let _e3747 = l[(0u + 26u)];
                let _e3755 = l[(_e3436 + 3u)];
                let _e3759 = d[(0u + 3u)];
                let _e3764 = l[(0u + 27u)];
                let _e3767 = ((((bitcast<f32>(_e3700) - ((bitcast<f32>(_e3704) * bitcast<f32>(_e3708)) * bitcast<f32>(_e3713))) - ((bitcast<f32>(_e3721) * bitcast<f32>(_e3725)) * bitcast<f32>(_e3730))) - ((bitcast<f32>(_e3738) * bitcast<f32>(_e3742)) * bitcast<f32>(_e3747))) - ((bitcast<f32>(_e3755) * bitcast<f32>(_e3759)) * bitcast<f32>(_e3764)));
                let _e3769 = (_e3427 == 4u);
                if _e3769 {
                    d[_e3437] = bitcast<u32>(_e3767);
                    l[_e3440] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_4_ = select(0f, _e3692, !((_e3767 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_4_ = _e3692;
                }
                let _e3785 = ok_u002e_sroa_u002e_0_u002e_3_u002e_4_;
                if _e3769 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e3785;
                } else {
                    let _e3789 = d[(0u + 4u)];
                    l[(_e3443 + 4u)] = bitcast<u32>((_e3767 / bitcast<f32>(_e3789)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e3785;
                }
            }
            let _e3799 = ok_u002e_sroa_u002e_0_u002e_2_u002e_4_;
            if (_e3427 < 5u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e3799;
            } else {
                let _e3807 = h[(_e3433 + 5u)];
                let _e3811 = l[_e3436];
                let _e3815 = d[0u];
                let _e3820 = l[(0u + 30u)];
                let _e3828 = l[(_e3436 + 1u)];
                let _e3832 = d[(0u + 1u)];
                let _e3837 = l[(0u + 31u)];
                let _e3845 = l[(_e3436 + 2u)];
                let _e3849 = d[(0u + 2u)];
                let _e3854 = l[(0u + 32u)];
                let _e3862 = l[(_e3436 + 3u)];
                let _e3866 = d[(0u + 3u)];
                let _e3871 = l[(0u + 33u)];
                let _e3879 = l[(_e3436 + 4u)];
                let _e3883 = d[(0u + 4u)];
                let _e3888 = l[(0u + 34u)];
                let _e3891 = (((((bitcast<f32>(_e3807) - ((bitcast<f32>(_e3811) * bitcast<f32>(_e3815)) * bitcast<f32>(_e3820))) - ((bitcast<f32>(_e3828) * bitcast<f32>(_e3832)) * bitcast<f32>(_e3837))) - ((bitcast<f32>(_e3845) * bitcast<f32>(_e3849)) * bitcast<f32>(_e3854))) - ((bitcast<f32>(_e3862) * bitcast<f32>(_e3866)) * bitcast<f32>(_e3871))) - ((bitcast<f32>(_e3879) * bitcast<f32>(_e3883)) * bitcast<f32>(_e3888)));
                let _e3893 = (_e3427 == 5u);
                if _e3893 {
                    d[_e3437] = bitcast<u32>(_e3891);
                    l[_e3440] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_5_ = select(0f, _e3799, !((_e3891 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_5_ = _e3799;
                }
                let _e3909 = ok_u002e_sroa_u002e_0_u002e_3_u002e_5_;
                if _e3893 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e3909;
                } else {
                    let _e3913 = d[(0u + 5u)];
                    l[(_e3443 + 5u)] = bitcast<u32>((_e3891 / bitcast<f32>(_e3913)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e3909;
                }
            }
            let _e3923 = ok_u002e_sroa_u002e_0_u002e_2_u002e_5_;
            out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e3923;
            let _e3926 = (_e3427 + 1u);
            if (_e3926 == 6u) {
                break;
            } else {
                ok_u002e_sroa_u002e_0_u002e_0_ = _e3923;
                sroa_u002e_0_u002e_0_ = _e3926;
                continue;
            }
        }
        let _e3932 = out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_;
        let _e3935 = d[0u];
        let _e3941 = l[(0u + 6u)];
        let _e3944 = ((_e3162 * bitcast<f32>(_e3941)) - bitcast<f32>(_e3168));
        let _e3949 = d[(0u + 1u)];
        let _e3955 = l[(0u + 12u)];
        let _e3963 = l[(0u + 13u)];
        let _e3966 = (((_e3162 * bitcast<f32>(_e3955)) - bitcast<f32>(_e3174)) - (bitcast<f32>(_e3963) * _e3944));
        let _e3971 = d[(0u + 2u)];
        let _e3977 = l[(0u + 18u)];
        let _e3985 = l[(0u + 19u)];
        let _e3993 = l[(0u + 20u)];
        let _e3996 = ((((_e3162 * bitcast<f32>(_e3977)) - bitcast<f32>(_e3180)) - (bitcast<f32>(_e3985) * _e3944)) - (bitcast<f32>(_e3993) * _e3966));
        let _e4001 = d[(0u + 3u)];
        let _e4008 = l[(0u + 24u)];
        let _e4016 = l[(0u + 25u)];
        let _e4024 = l[(0u + 26u)];
        let _e4032 = l[(0u + 27u)];
        let _e4035 = (((((_e3162 * bitcast<f32>(_e4008)) - bitcast<f32>(_e3186)) - (bitcast<f32>(_e4016) * _e3944)) - (bitcast<f32>(_e4024) * _e3966)) - (bitcast<f32>(_e4032) * _e3996));
        let _e4040 = d[(0u + 4u)];
        let _e4047 = l[(0u + 30u)];
        let _e4055 = l[(0u + 31u)];
        let _e4063 = l[(0u + 32u)];
        let _e4071 = l[(0u + 33u)];
        let _e4079 = l[(0u + 34u)];
        let _e4087 = d[(0u + 5u)];
        let _e4089 = (((((((_e3162 * bitcast<f32>(_e4047)) - bitcast<f32>(_e3192)) - (bitcast<f32>(_e4055) * _e3944)) - (bitcast<f32>(_e4063) * _e3966)) - (bitcast<f32>(_e4071) * _e3996)) - (bitcast<f32>(_e4079) * _e4035)) / bitcast<f32>(_e4087));
        let _e4094 = l[(0u + 34u)];
        let _e4097 = ((_e4035 / bitcast<f32>(_e4040)) - (bitcast<f32>(_e4094) * _e4089));
        let _e4102 = l[(0u + 27u)];
        let _e4110 = l[(0u + 33u)];
        let _e4113 = (((_e3996 / bitcast<f32>(_e4001)) - (bitcast<f32>(_e4102) * _e4097)) - (bitcast<f32>(_e4110) * _e4089));
        let _e4118 = l[(0u + 20u)];
        let _e4124 = l[(0u + 26u)];
        let _e4130 = l[(0u + 32u)];
        let _e4136 = l[(0u + 13u)];
        let _e4142 = l[(0u + 19u)];
        let _e4148 = l[(0u + 25u)];
        let _e4154 = l[(0u + 31u)];
        let _e4160 = l[(0u + 6u)];
        let _e4166 = l[(0u + 12u)];
        let _e4172 = l[(0u + 18u)];
        let _e4178 = l[(0u + 24u)];
        let _e4184 = l[(0u + 30u)];
        if (_e3932 > 0.5f) {
            let _e4196 = ((((_e3966 / bitcast<f32>(_e3971)) - (bitcast<f32>(_e4118) * _e4113)) - (bitcast<f32>(_e4124) * _e4097)) - (bitcast<f32>(_e4130) * _e4089));
            let _e4204 = (((((_e3944 / bitcast<f32>(_e3949)) - (bitcast<f32>(_e4136) * _e4196)) - (bitcast<f32>(_e4142) * _e4113)) - (bitcast<f32>(_e4148) * _e4097)) - (bitcast<f32>(_e4154) * _e4089));
            let _e4214 = ((((((-(_e3162) / bitcast<f32>(_e3935)) - (bitcast<f32>(_e4160) * _e4204)) - (bitcast<f32>(_e4166) * _e4196)) - (bitcast<f32>(_e4172) * _e4113)) - (bitcast<f32>(_e4178) * _e4097)) - (bitcast<f32>(_e4184) * _e4089));
            storage_0_2_[_e251] = _e4214;
            let _e4218 = (_e251 | 1u);
            storage_0_2_[_e4218] = _e4204;
            let _e4222 = (_e251 | 2u);
            storage_0_2_[_e4222] = _e4196;
            storage_0_2_[_e266] = _e4113;
            storage_0_2_[(_e251 | 5u)] = _e4097;
            storage_0_2_[(_e251 | 6u)] = _e4089;
            storage_0_3_[global_invocation_id.x] = 1f;
            let _e4240 = storage_0_6_[_e251];
            storage_0_6_[_e251] = (_e4214 + _e4240);
            let _e4246 = storage_0_6_[_e4218];
            storage_0_6_[_e4218] = (_e4204 + _e4246);
            let _e4252 = storage_0_6_[_e4222];
            storage_0_6_[_e4222] = (_e4196 + _e4252);
            let _e4258 = storage_0_6_[_e266];
            let _e4263 = storage_0_6_[(_e251 | 5u)];
            let _e4268 = storage_0_6_[(_e251 | 6u)];
            let _e4273 = storage_0_6_[(_e251 | 7u)];
            let _e4275 = length(vec3<f32>(_e4113, _e4097, _e4089));
            if (_e4275 < 0.000000001f) {
                q3_u002e_sroa_u002e_0_u002e_0_ = _e4258;
                q3_u002e_sroa_u002e_6_u002e_0_ = _e4263;
                q3_u002e_sroa_u002e_8_u002e_0_ = _e4268;
                q3_u002e_sroa_u002e_10_u002e_0_ = _e4273;
            } else {
                let _e4283 = (_e4275 * 0.5f);
                let _e4285 = (sin(_e4283) / _e4275);
                let _e4286 = cos(_e4283);
                let _e4287 = (_e4113 * _e4285);
                let _e4288 = (_e4097 * _e4285);
                let _e4289 = (_e4089 * _e4285);
                let _e4296 = ((((_e4286 * _e4258) + (_e4287 * _e4273)) + (_e4288 * _e4268)) - (_e4289 * _e4263));
                let _e4303 = ((_e4289 * _e4258) + ((_e4288 * _e4273) + ((_e4286 * _e4263) - (_e4287 * _e4268))));
                let _e4310 = ((_e4289 * _e4273) + (((_e4286 * _e4268) + (_e4287 * _e4263)) - (_e4288 * _e4258)));
                let _e4317 = ((((_e4286 * _e4273) - (_e4287 * _e4258)) - (_e4288 * _e4263)) - (_e4289 * _e4268));
                let _e4325 = sqrt((dot(vec2<f32>(_e4296, _e4296), vec2<f32>(_e4303, _e4303)) + dot(vec2<f32>(_e4310, _e4310), vec2<f32>(_e4317, _e4317))));
                if (_e4325 > 0.000000001f) {
                    q3_u002e_sroa_u002e_0_u002e_0_ = (_e4296 / _e4325);
                    q3_u002e_sroa_u002e_6_u002e_0_ = (_e4303 / _e4325);
                    q3_u002e_sroa_u002e_8_u002e_0_ = (_e4310 / _e4325);
                    q3_u002e_sroa_u002e_10_u002e_0_ = (_e4317 / _e4325);
                } else {
                    q3_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    q3_u002e_sroa_u002e_6_u002e_0_ = 0f;
                    q3_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    q3_u002e_sroa_u002e_10_u002e_0_ = 1f;
                }
            }
            let _e4345 = q3_u002e_sroa_u002e_0_u002e_0_;
            let _e4347 = q3_u002e_sroa_u002e_6_u002e_0_;
            let _e4349 = q3_u002e_sroa_u002e_8_u002e_0_;
            let _e4351 = q3_u002e_sroa_u002e_10_u002e_0_;
            storage_0_6_[_e266] = _e4345;
            storage_0_6_[(_e251 | 5u)] = _e4347;
            storage_0_6_[(_e251 | 6u)] = _e4349;
            storage_0_6_[(_e251 | 7u)] = _e4351;
        }
        if !((_e3932 <= 0.5f)) {
        } else {
            storage_0_2_[_e251] = 0f;
            storage_0_2_[(_e251 | 1u)] = 0f;
            storage_0_2_[(_e251 | 2u)] = 0f;
            storage_0_2_[_e266] = 0f;
            storage_0_2_[(_e251 | 5u)] = 0f;
            storage_0_2_[(_e251 | 6u)] = 0f;
            storage_0_3_[global_invocation_id.x] = 0f;
        }
    } else {
        let _e4399 = (global_invocation_id.x << 3u);
        storage_0_2_[_e4399] = 0f;
        storage_0_2_[(_e4399 | 1u)] = 0f;
        storage_0_2_[(_e4399 | 2u)] = 0f;
        storage_0_2_[(_e4399 | 4u)] = 0f;
        storage_0_2_[(_e4399 | 5u)] = 0f;
        storage_0_2_[(_e4399 | 6u)] = 0f;
        storage_0_3_[global_invocation_id.x] = 0f;
    }
    return;
}
