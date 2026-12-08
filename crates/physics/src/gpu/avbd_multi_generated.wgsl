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
    var h_u002e_sroa_u002e_0_u002e_0_: f32;
    var f_u002e_sroa_u002e_5_u002e_0_: f32;
    var f_u002e_sroa_u002e_8_u002e_0_: f32;
    var my_world_u002e_sroa_u002e_6_u002e_0_: f32;
    var my_world_u002e_sroa_u002e_0_u002e_0_: f32;
    var my_world_u002e_sroa_u002e_9_u002e_0_: f32;
    var other_world_u002e_sroa_u002e_18_u002e_1_: f32;
    var other_world_u002e_sroa_u002e_12_u002e_1_: f32;
    var other_world_u002e_sroa_u002e_0_u002e_1_: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_: f32;
    var t1_u002e_sroa_u002e_5_u002e_0_: f32;
    var t1_u002e_sroa_u002e_9_u002e_0_: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_: f32;
    var spin_u002e_sroa_u002e_7_u002e_0_: f32;
    var spin_u002e_sroa_u002e_7_u002e_2_: f32;
    var spin_u002e_sroa_u002e_5_u002e_2_: f32;
    var spin_u002e_sroa_u002e_0_u002e_2_: f32;
    var spin_u002e_sroa_u002e_7_u002e_2_1: f32;
    var spin_u002e_sroa_u002e_5_u002e_2_1: f32;
    var spin_u002e_sroa_u002e_0_u002e_2_1: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_1: f32;
    var r_side_u002e_sroa_u002e_0_u002e_1_: f32;
    var r_side_u002e_sroa_u002e_6_u002e_1_: f32;
    var r_side_u002e_sroa_u002e_10_u002e_1_: f32;
    var ra_f_u002e_sroa_u002e_0_u002e_0_: f32;
    var ra_f_u002e_sroa_u002e_8_u002e_0_: f32;
    var ra_f_u002e_sroa_u002e_11_u002e_0_: f32;
    var rb_f_u002e_sroa_u002e_0_u002e_0_: f32;
    var rb_f_u002e_sroa_u002e_8_u002e_0_: f32;
    var rb_f_u002e_sroa_u002e_11_u002e_0_: f32;
    var r_side_f_u002e_sroa_u002e_0_u002e_0_: f32;
    var r_side_f_u002e_sroa_u002e_4_u002e_0_: f32;
    var r_side_f_u002e_sroa_u002e_7_u002e_0_: f32;
    var _0_u002e_pn: f32;
    var row_index_u002e_sroa_u002e_0_: u32;
    var q3_u002e_sroa_u002e_0_u002e_0_: f32;
    var q3_u002e_sroa_u002e_6_u002e_0_: f32;
    var q3_u002e_sroa_u002e_8_u002e_0_: f32;
    var q3_u002e_sroa_u002e_10_u002e_0_: f32;
    var k_u002e_sroa_u002e_0_u002e_0_: f32;
    var c0_u002e_sroa_u002e_0_u002e_0_u002e_in: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_1_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_2_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_4_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_5_: f32;
    var ok_u002e_sroa_u002e_0_u002e_0_: f32;
    var sroa_u002e_0_u002e_0_: u32;
    var x_u002e_sroa_u002e_0_u002e_0_: u32;
    var x_u002e_sroa_u002e_0_u002e_0_1: u32;
    var x_u002e_sroa_u002e_0_u002e_0_2: u32;
    var x_u002e_sroa_u002e_0_u002e_0_3: u32;
    var x_u002e_sroa_u002e_0_u002e_0_4: u32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_1_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_2_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_4_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_5_: f32;
    var pair_index_u002e_sroa_u002e_0_: u32;
    var _0_u002e_0_: f32;
    var _0_u002e_0_1: f32;
    var _0_u002e_0_2: f32;
    var _0_u002e_0_3: f32;
    var _0_u002e_0_4: f32;
    var _0_u002e_0_5: f32;
    var q_a_u002e_sroa_u002e_0_u002e_0_: f32;
    var q_a_u002e_sroa_u002e_3_u002e_0_: f32;
    var q_a_u002e_sroa_u002e_6_u002e_0_: f32;
    var q_a_u002e_sroa_u002e_9_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_0_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_3_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_6_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_9_u002e_0_: f32;
    var other_q0_u002e_sroa_u002e_9_u002e_0_: f32;
    var other_q0_u002e_sroa_u002e_7_u002e_0_: f32;
    var other_q0_u002e_sroa_u002e_5_u002e_0_: f32;
    var other_q0_u002e_sroa_u002e_0_u002e_0_: f32;
    var q0_a_u002e_sroa_u002e_0_u002e_0_: f32;
    var q0_a_u002e_sroa_u002e_4_u002e_0_: f32;
    var q0_a_u002e_sroa_u002e_6_u002e_0_: f32;
    var q0_a_u002e_sroa_u002e_8_u002e_0_: f32;
    var point_index_u002e_sroa_u002e_0_: u32;
    var d: array<u32, 6>;
    var l: array<u32, 36>;
    var ta: array<u32, 3>;
    var na: array<u32, 3>;
    var ta_1: array<u32, 3>;
    var na_1: array<u32, 3>;
    var ta_2: array<u32, 3>;
    var na_2: array<u32, 3>;
    var ta_3: array<u32, 3>;
    var na_3: array<u32, 3>;
    var ta_4: array<u32, 3>;
    var na_4: array<u32, 3>;
    var b: array<u32, 6>;
    var h: array<u32, 36>;
    var out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_: f32;

    let _e19 = uniform_struct_0_4_.f0_;
    if (global_invocation_id.x < _e19) {
    } else {
        return;
    }
    let _e22 = (global_invocation_id.x * 36u);
    let _e27 = storage_0_0_[(_e22 + 34u)];
    if !((_e27 <= 0.5f)) {
        let _e33 = uniform_struct_0_5_.f0_;
        let _e35 = (_e22 | 3u);
        let _e38 = storage_0_0_[_e35];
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
        let _e540 = storage_0_0_[(_e22 + 12u)];
        let _e546 = storage_0_0_[(_e22 + 13u)];
        let _e547 = u32(_e546);
        let _e552 = storage_0_0_[(_e22 + 32u)];
        let _e558 = storage_0_0_[(_e22 + 33u)];
        let _e559 = u32(_e558);
        let _e564 = storage_0_0_[(_e22 + 14u)];
        let _e566 = (_e564 > 0.5f);
        let _e571 = storage_0_0_[(_e22 + 15u)];
        let _e576 = storage_0_0_[(_e22 + 24u)];
        let _e581 = storage_0_0_[(_e22 + 25u)];
        let _e586 = storage_0_0_[(_e22 + 26u)];
        let _e591 = storage_0_0_[(_e22 + 28u)];
        let _e596 = storage_0_0_[(_e22 + 29u)];
        let _e601 = storage_0_0_[(_e22 + 30u)];
        let _e606 = storage_0_0_[(_e22 + 31u)];
        let _e609 = uniform_struct_0_4_.f2_;
        if (_e559 == 0u) {
        } else {
            pair_index_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e653 = pair_index_u002e_sroa_u002e_0_;
                let _e656 = ((_e653 + u32(_e552)) * 12u);
                let _e659 = storage_0_7_[_e656];
                let _e660 = u32(_e659);
                let _e665 = storage_0_7_[(_e656 | 1u)];
                let _e666 = u32(_e665);
                let _e667 = (_e660 == global_invocation_id.x);
                if (_e667 | (_e666 == global_invocation_id.x)) {
                    let _e672 = select(-1f, 1f, _e667);
                    let _e677 = storage_0_7_[(_e656 | 2u)];
                    let _e682 = storage_0_7_[(_e656 | 3u)];
                    let _e687 = storage_0_7_[(_e656 + 4u)];
                    let _e692 = storage_0_7_[(_e656 + 5u)];
                    let _e697 = storage_0_7_[(_e656 + 6u)];
                    let _e702 = storage_0_7_[(_e656 + 7u)];
                    let _e707 = storage_0_7_[(_e656 + 8u)];
                    let _e713 = storage_0_7_[(_e656 + 9u)];
                    let _e714 = u32(_e713);
                    let _e715 = select(_e660, _e666, _e667);
                    let _e717 = (_e715 * 36u);
                    let _e719 = (_e715 << 3u);
                    let _e722 = storage_0_6_[_e719];
                    let _e727 = storage_0_6_[(_e719 | 1u)];
                    let _e732 = storage_0_6_[(_e719 | 2u)];
                    let _e737 = storage_0_6_[(_e719 | 4u)];
                    let _e742 = storage_0_6_[(_e719 | 5u)];
                    let _e747 = storage_0_6_[(_e719 | 6u)];
                    let _e752 = storage_0_6_[(_e719 | 7u)];
                    let _e757 = storage_0_0_[(_e717 + 24u)];
                    let _e762 = storage_0_0_[(_e717 + 25u)];
                    let _e767 = storage_0_0_[(_e717 + 26u)];
                    let _e772 = storage_0_0_[(_e717 + 28u)];
                    let _e777 = storage_0_0_[(_e717 + 29u)];
                    let _e782 = storage_0_0_[(_e717 + 30u)];
                    let _e787 = storage_0_0_[(_e717 + 31u)];
                    let _e788 = select(_e264, _e732, _e667);
                    let _e789 = select(_e259, _e727, _e667);
                    let _e790 = select(_e254, _e722, _e667);
                    let _e791 = select(_e722, _e254, _e667);
                    let _e792 = select(_e727, _e259, _e667);
                    let _e793 = select(_e732, _e264, _e667);
                    if _e667 {
                        _0_u002e_0_ = _e586;
                        _0_u002e_0_1 = _e581;
                        _0_u002e_0_2 = _e576;
                        _0_u002e_0_3 = _e757;
                        _0_u002e_0_4 = _e762;
                        _0_u002e_0_5 = _e767;
                        q_a_u002e_sroa_u002e_0_u002e_0_ = _e269;
                        q_a_u002e_sroa_u002e_3_u002e_0_ = _e274;
                        q_a_u002e_sroa_u002e_6_u002e_0_ = _e279;
                        q_a_u002e_sroa_u002e_9_u002e_0_ = _e284;
                        q_b_u002e_sroa_u002e_0_u002e_0_ = _e737;
                        q_b_u002e_sroa_u002e_3_u002e_0_ = _e742;
                        q_b_u002e_sroa_u002e_6_u002e_0_ = _e747;
                        q_b_u002e_sroa_u002e_9_u002e_0_ = _e752;
                    } else {
                        _0_u002e_0_ = _e767;
                        _0_u002e_0_1 = _e762;
                        _0_u002e_0_2 = _e757;
                        _0_u002e_0_3 = _e576;
                        _0_u002e_0_4 = _e581;
                        _0_u002e_0_5 = _e586;
                        q_a_u002e_sroa_u002e_0_u002e_0_ = _e737;
                        q_a_u002e_sroa_u002e_3_u002e_0_ = _e742;
                        q_a_u002e_sroa_u002e_6_u002e_0_ = _e747;
                        q_a_u002e_sroa_u002e_9_u002e_0_ = _e752;
                        q_b_u002e_sroa_u002e_0_u002e_0_ = _e269;
                        q_b_u002e_sroa_u002e_3_u002e_0_ = _e274;
                        q_b_u002e_sroa_u002e_6_u002e_0_ = _e279;
                        q_b_u002e_sroa_u002e_9_u002e_0_ = _e284;
                    }
                    let _e823 = _0_u002e_0_;
                    let _e825 = _0_u002e_0_1;
                    let _e827 = _0_u002e_0_2;
                    let _e829 = _0_u002e_0_3;
                    let _e831 = _0_u002e_0_4;
                    let _e833 = _0_u002e_0_5;
                    let _e835 = q_a_u002e_sroa_u002e_0_u002e_0_;
                    let _e837 = q_a_u002e_sroa_u002e_3_u002e_0_;
                    let _e839 = q_a_u002e_sroa_u002e_6_u002e_0_;
                    let _e841 = q_a_u002e_sroa_u002e_9_u002e_0_;
                    let _e843 = q_b_u002e_sroa_u002e_0_u002e_0_;
                    let _e845 = q_b_u002e_sroa_u002e_3_u002e_0_;
                    let _e847 = q_b_u002e_sroa_u002e_6_u002e_0_;
                    let _e849 = q_b_u002e_sroa_u002e_9_u002e_0_;
                    if _e667 {
                        other_q0_u002e_sroa_u002e_9_u002e_0_ = _e787;
                        other_q0_u002e_sroa_u002e_7_u002e_0_ = _e782;
                        other_q0_u002e_sroa_u002e_5_u002e_0_ = _e777;
                        other_q0_u002e_sroa_u002e_0_u002e_0_ = _e772;
                        q0_a_u002e_sroa_u002e_0_u002e_0_ = _e591;
                        q0_a_u002e_sroa_u002e_4_u002e_0_ = _e596;
                        q0_a_u002e_sroa_u002e_6_u002e_0_ = _e601;
                        q0_a_u002e_sroa_u002e_8_u002e_0_ = _e606;
                    } else {
                        other_q0_u002e_sroa_u002e_9_u002e_0_ = _e606;
                        other_q0_u002e_sroa_u002e_7_u002e_0_ = _e601;
                        other_q0_u002e_sroa_u002e_5_u002e_0_ = _e596;
                        other_q0_u002e_sroa_u002e_0_u002e_0_ = _e591;
                        q0_a_u002e_sroa_u002e_0_u002e_0_ = _e772;
                        q0_a_u002e_sroa_u002e_4_u002e_0_ = _e777;
                        q0_a_u002e_sroa_u002e_6_u002e_0_ = _e782;
                        q0_a_u002e_sroa_u002e_8_u002e_0_ = _e787;
                    }
                    let _e867 = other_q0_u002e_sroa_u002e_9_u002e_0_;
                    let _e869 = other_q0_u002e_sroa_u002e_7_u002e_0_;
                    let _e871 = other_q0_u002e_sroa_u002e_5_u002e_0_;
                    let _e873 = other_q0_u002e_sroa_u002e_0_u002e_0_;
                    let _e875 = q0_a_u002e_sroa_u002e_0_u002e_0_;
                    let _e877 = q0_a_u002e_sroa_u002e_4_u002e_0_;
                    let _e879 = q0_a_u002e_sroa_u002e_6_u002e_0_;
                    let _e881 = q0_a_u002e_sroa_u002e_8_u002e_0_;
                    let _e889 = ((_e839 * _e877) + (((_e835 * _e881) - (_e841 * _e875)) - (_e837 * _e879)));
                    let _e896 = ((((_e835 * _e879) - (_e841 * _e877)) + (_e837 * _e881)) - (_e839 * _e875));
                    let _e903 = ((_e839 * _e881) + ((_e837 * _e875) + ((_e835 * -(_e877)) - (_e841 * _e879))));
                    let _e912 = (((_e839 * _e879) + ((_e837 * _e877) + ((_e835 * _e875) + (_e841 * _e881)))) < 0f);
                    let _e916 = select(_e903, -(_e903), _e912);
                    let _e917 = select(_e896, -(_e896), _e912);
                    let _e918 = select(_e889, -(_e889), _e912);
                    let _e920 = length(vec3<f32>(_e918, _e917, _e916));
                    if (_e920 < 0.000000001f) {
                        spin_u002e_sroa_u002e_7_u002e_2_1 = 0f;
                        spin_u002e_sroa_u002e_5_u002e_2_1 = 0f;
                        spin_u002e_sroa_u002e_0_u002e_2_1 = 0f;
                    } else {
                        let _e937 = ((1.5707964f - acos(select(_e920, 1f, (_e920 > 1f)))) * 2f);
                        spin_u002e_sroa_u002e_7_u002e_2_1 = ((_e916 * _e937) / _e920);
                        spin_u002e_sroa_u002e_5_u002e_2_1 = ((_e917 * _e937) / _e920);
                        spin_u002e_sroa_u002e_0_u002e_2_1 = ((_e918 * _e937) / _e920);
                    }
                    let _e948 = spin_u002e_sroa_u002e_7_u002e_2_1;
                    let _e950 = spin_u002e_sroa_u002e_5_u002e_2_1;
                    let _e952 = spin_u002e_sroa_u002e_0_u002e_2_1;
                    let _e960 = ((_e847 * _e871) + (((_e843 * _e867) - (_e849 * _e873)) - (_e845 * _e869)));
                    let _e967 = (((_e845 * _e867) + ((_e843 * _e869) - (_e849 * _e871))) - (_e847 * _e873));
                    let _e974 = ((_e847 * _e867) + (((_e843 * -(_e871)) - (_e849 * _e869)) + (_e845 * _e873)));
                    let _e983 = (((_e847 * _e869) + ((_e845 * _e871) + ((_e849 * _e867) + (_e843 * _e873)))) < 0f);
                    let _e987 = select(_e974, -(_e974), _e983);
                    let _e988 = select(_e967, -(_e967), _e983);
                    let _e989 = select(_e960, -(_e960), _e983);
                    let _e991 = length(vec3<f32>(_e989, _e988, _e987));
                    if (_e991 < 0.000000001f) {
                        spin_u002e_sroa_u002e_7_u002e_2_ = 0f;
                        spin_u002e_sroa_u002e_5_u002e_2_ = 0f;
                        spin_u002e_sroa_u002e_0_u002e_2_ = 0f;
                    } else {
                        let _e1008 = ((1.5707964f - acos(select(_e991, 1f, (_e991 > 1f)))) * 2f);
                        spin_u002e_sroa_u002e_7_u002e_2_ = ((_e987 * _e1008) / _e991);
                        spin_u002e_sroa_u002e_5_u002e_2_ = ((_e988 * _e1008) / _e991);
                        spin_u002e_sroa_u002e_0_u002e_2_ = ((_e989 * _e1008) / _e991);
                    }
                    let _e1019 = spin_u002e_sroa_u002e_7_u002e_2_;
                    let _e1021 = spin_u002e_sroa_u002e_5_u002e_2_;
                    let _e1023 = spin_u002e_sroa_u002e_0_u002e_2_;
                    let _e1031 = storage_0_0_[(_e717 + 14u)];
                    let _e1033 = (_e1031 > 0.5f);
                    let _e1038 = storage_0_0_[(_e717 + 15u)];
                    let _e1043 = storage_0_0_[(_e717 + 4u)];
                    let _e1048 = storage_0_0_[(_e717 + 5u)];
                    let _e1053 = storage_0_0_[(_e717 + 6u)];
                    let _e1056 = storage_0_0_[(_e22 + 4u)];
                    let _e1059 = storage_0_0_[(_e22 + 5u)];
                    let _e1062 = storage_0_0_[(_e22 + 6u)];
                    let _e1071 = storage_0_0_[_e35];
                    let _e1076 = storage_0_0_[(_e717 | 3u)];
                    let _e1077 = (_e1071 + _e1076);
                    let _e1080 = (abs(_e677) < 0.9f);
                    let _e1083 = select(1f, 0f, _e1080);
                    let _e1086 = select(0f, 1f, _e1080);
                    let _e1090 = ((_e682 * 0f) - (_e687 * _e1083));
                    let _e1094 = ((_e687 * _e1086) - (_e677 * 0f));
                    let _e1097 = ((_e677 * _e1083) - (_e682 * _e1086));
                    let _e1099 = length(vec3<f32>(_e1090, _e1094, _e1097));
                    if (_e1099 > 0.000000001f) {
                        t1_u002e_sroa_u002e_0_u002e_0_ = (_e1090 / _e1099);
                        t1_u002e_sroa_u002e_5_u002e_0_ = (_e1094 / _e1099);
                        t1_u002e_sroa_u002e_9_u002e_0_ = (_e1097 / _e1099);
                    } else {
                        t1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        t1_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        t1_u002e_sroa_u002e_9_u002e_0_ = 1f;
                    }
                    let _e1115 = t1_u002e_sroa_u002e_0_u002e_0_;
                    let _e1117 = t1_u002e_sroa_u002e_5_u002e_0_;
                    let _e1119 = t1_u002e_sroa_u002e_9_u002e_0_;
                    let _e1122 = ((_e687 * _e1117) - (_e682 * _e1119));
                    let _e1125 = ((_e677 * _e1119) - (_e687 * _e1115));
                    let _e1128 = ((_e682 * _e1115) - (_e677 * _e1117));
                    if (_e714 == 0u) {
                    } else {
                        let _e1131 = (_e715 == _e660);
                        let _e1140 = select(1f, -1f, _e667);
                        let _e1160 = (_e791 - _e827);
                        let _e1161 = (_e792 - _e825);
                        let _e1162 = (_e793 - _e823);
                        let _e1163 = (_e790 - _e829);
                        let _e1164 = (_e789 - _e831);
                        let _e1165 = (_e788 - _e833);
                        let _e1166 = (_e672 * _e677);
                        let _e1167 = (_e672 * _e682);
                        let _e1168 = (_e672 * _e687);
                        let _e1169 = (_e672 * _e1115);
                        let _e1170 = (_e672 * _e1117);
                        let _e1171 = (_e672 * _e1119);
                        let _e1172 = (_e672 * _e1122);
                        let _e1173 = (_e672 * _e1125);
                        let _e1174 = (_e672 * _e1128);
                        let _e1187 = ((((1f / _e1077) * 2f) / _e446) / f32(_e714));
                        let _e1191 = select(_e1187, 10000000000f, (_e1187 > 10000000000f));
                        let _e1192 = (_e672 * _e677);
                        let _e1193 = (_e672 * _e682);
                        let _e1194 = (_e672 * _e687);
                        point_index_u002e_sroa_u002e_0_ = 0u;
                        loop {
                            let _e1204 = point_index_u002e_sroa_u002e_0_;
                            let _e1208 = (((_e1204 + u32(_e707)) << 4u) + _e609);
                            let _e1211 = storage_0_7_[_e1208];
                            let _e1216 = storage_0_7_[(_e1208 + 1u)];
                            let _e1221 = storage_0_7_[(_e1208 + 2u)];
                            let _e1226 = storage_0_7_[(_e1208 + 3u)];
                            let _e1231 = storage_0_7_[(_e1208 + 4u)];
                            let _e1236 = storage_0_7_[(_e1208 + 5u)];
                            let _e1241 = storage_0_7_[(_e1208 + 6u)];
                            let _e1246 = storage_0_7_[(_e1208 + 7u)];
                            let _e1251 = storage_0_7_[(_e1208 + 8u)];
                            let _e1256 = storage_0_7_[(_e1208 + 9u)];
                            let _e1261 = storage_0_7_[(_e1208 + 10u)];
                            let _e1266 = storage_0_7_[(_e1208 + 11u)];
                            let _e1267 = select(_e1236, _e1221, _e667);
                            let _e1268 = select(_e1231, _e1216, _e667);
                            let _e1269 = select(_e1226, _e1211, _e667);
                            if _e1033 {
                                other_world_u002e_sroa_u002e_18_u002e_1_ = (_e672 * (_e687 * _e1038));
                                other_world_u002e_sroa_u002e_12_u002e_1_ = (_e672 * (_e682 * _e1038));
                                other_world_u002e_sroa_u002e_0_u002e_1_ = (_e672 * (_e677 * _e1038));
                            } else {
                                let _e1273 = select(_e1226, _e1211, _e1131);
                                let _e1274 = select(_e1231, _e1216, _e1131);
                                let _e1275 = select(_e1236, _e1221, _e1131);
                                let _e1280 = ((_e752 * _e1273) + ((_e742 * _e1275) - (_e747 * _e1274)));
                                let _e1285 = ((_e752 * _e1274) + ((_e747 * _e1273) - (_e737 * _e1275)));
                                let _e1290 = (((_e737 * _e1274) - (_e742 * _e1273)) + (_e752 * _e1275));
                                other_world_u002e_sroa_u002e_18_u002e_1_ = (_e1275 + (((_e737 * _e1285) - (_e742 * _e1280)) * 2f));
                                other_world_u002e_sroa_u002e_12_u002e_1_ = (_e1274 + (((_e747 * _e1280) - (_e737 * _e1290)) * 2f));
                                other_world_u002e_sroa_u002e_0_u002e_1_ = (_e1273 + (((_e742 * _e1290) - (_e747 * _e1285)) * 2f));
                            }
                            let _e1313 = other_world_u002e_sroa_u002e_18_u002e_1_;
                            let _e1315 = other_world_u002e_sroa_u002e_12_u002e_1_;
                            let _e1317 = other_world_u002e_sroa_u002e_0_u002e_1_;
                            if _e566 {
                                my_world_u002e_sroa_u002e_6_u002e_0_ = (_e1140 * (_e571 * _e682));
                                my_world_u002e_sroa_u002e_0_u002e_0_ = (_e1140 * (_e571 * _e677));
                                my_world_u002e_sroa_u002e_9_u002e_0_ = (_e1140 * (_e571 * _e687));
                            } else {
                                let _e1325 = ((_e284 * _e1269) + ((_e274 * _e1267) - (_e279 * _e1268)));
                                let _e1330 = ((_e284 * _e1268) + ((_e279 * _e1269) - (_e269 * _e1267)));
                                let _e1335 = (((_e269 * _e1268) - (_e274 * _e1269)) + (_e284 * _e1267));
                                my_world_u002e_sroa_u002e_6_u002e_0_ = (_e1268 + (((_e279 * _e1325) - (_e269 * _e1335)) * 2f));
                                my_world_u002e_sroa_u002e_0_u002e_0_ = (_e1269 + (((_e274 * _e1335) - (_e279 * _e1330)) * 2f));
                                my_world_u002e_sroa_u002e_9_u002e_0_ = (_e1267 + (((_e269 * _e1330) - (_e274 * _e1325)) * 2f));
                            }
                            let _e1358 = my_world_u002e_sroa_u002e_6_u002e_0_;
                            let _e1360 = my_world_u002e_sroa_u002e_0_u002e_0_;
                            let _e1362 = my_world_u002e_sroa_u002e_9_u002e_0_;
                            let _e1363 = select(_e1362, _e1313, _e667);
                            let _e1364 = select(_e1358, _e1315, _e667);
                            let _e1365 = select(_e1360, _e1317, _e667);
                            let _e1366 = select(_e1317, _e1360, _e667);
                            let _e1367 = select(_e1315, _e1358, _e667);
                            let _e1368 = select(_e1313, _e1362, _e667);
                            if !((_e702 <= 0f)) {
                                let _e1389 = dot(vec3<f32>(((_e687 * _e1367) - (_e682 * _e1368)), ((_e677 * _e1368) - (_e687 * _e1366)), ((_e682 * _e1366) - (_e677 * _e1367))), vec3<f32>(_e952, _e950, _e948));
                                let _e1392 = dot(vec3<f32>(((_e687 * _e1364) - (_e682 * _e1363)), ((_e677 * _e1363) - (_e687 * _e1365)), ((_e682 * _e1365) - (_e677 * _e1364))), vec3<f32>(_e1023, _e1021, _e1019));
                                let _e1412 = (dot(vec3<f32>(_e677, _e682, _e687), vec3<f32>((((_e791 - _e827) + (_e677 * _e1389)) - ((_e790 - _e829) + (_e677 * _e1392))), (((_e792 - _e825) + (_e682 * _e1389)) - ((_e789 - _e831) + (_e682 * _e1392))), (((_e793 - _e823) + (_e687 * _e1389)) - ((_e788 - _e833) + (_e687 * _e1392))))) + 0f);
                                let _e1415 = dot(vec3<f32>((select(_e1056, _e1043, _e667) - select(_e1043, _e1056, _e667)), (select(_e1059, _e1048, _e667) - select(_e1048, _e1059, _e667)), (select(_e1062, _e1053, _e667) - select(_e1053, _e1062, _e667))), vec3<f32>(_e677, _e682, _e687));
                                if (_e702 > (_e33 * select(0f, _e1415, (_e1415 > 0f)))) {
                                } else {
                                    if (!((_e1077 <= 0.000000001f)) & !((abs(_e1412) < 0.0000001f))) {
                                        let _e1427 = (_e1191 * _e1412);
                                        let _e1431 = select(_e1427, 0f, (_e1427 > 0f));
                                        na[0u] = bitcast<u32>(_e1192);
                                        na[(0u + 1u)] = bitcast<u32>(_e1193);
                                        na[(0u + 2u)] = bitcast<u32>(_e1194);
                                        let _e1443 = ((_e1194 * _e1358) - (_e1193 * _e1362));
                                        let _e1446 = ((_e1192 * _e1362) - (_e1194 * _e1360));
                                        let _e1449 = ((_e1193 * _e1360) - (_e1192 * _e1358));
                                        ta[0u] = bitcast<u32>(_e1443);
                                        ta[(0u + 1u)] = bitcast<u32>(_e1446);
                                        ta[(0u + 2u)] = bitcast<u32>(_e1449);
                                        x_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                        loop {
                                            let _e1462 = x_u002e_sroa_u002e_0_u002e_0_;
                                            let _e1466 = ta[(0u + _e1462)];
                                            let _e1468 = (_e1191 * bitcast<f32>(_e1466));
                                            let _e1473 = (0u + ((_e1462 * 24u) / 4u));
                                            let _e1475 = (_e1473 + 18u);
                                            let _e1479 = na[(0u + _e1462)];
                                            let _e1481 = (_e1191 * bitcast<f32>(_e1479));
                                            let _e1486 = (0u + ((_e1462 * 24u) / 4u));
                                            let _e1489 = h[_e1486];
                                            h[_e1486] = bitcast<u32>(((_e1481 * _e1192) + bitcast<f32>(_e1489)));
                                            let _e1497 = (_e1473 + 21u);
                                            let _e1500 = h[_e1497];
                                            h[_e1497] = bitcast<u32>(((_e1468 * _e1443) + bitcast<f32>(_e1500)));
                                            let _e1508 = (_e1486 + 3u);
                                            let _e1511 = h[_e1508];
                                            h[_e1508] = bitcast<u32>(((_e1481 * _e1443) + bitcast<f32>(_e1511)));
                                            let _e1520 = h[_e1475];
                                            h[_e1475] = bitcast<u32>(((_e1192 * _e1468) + bitcast<f32>(_e1520)));
                                            let _e1528 = (_e1486 + 1u);
                                            let _e1531 = h[_e1528];
                                            h[_e1528] = bitcast<u32>(((_e1481 * _e1193) + bitcast<f32>(_e1531)));
                                            let _e1539 = (_e1473 + 22u);
                                            let _e1542 = h[_e1539];
                                            h[_e1539] = bitcast<u32>(((_e1468 * _e1446) + bitcast<f32>(_e1542)));
                                            let _e1550 = (_e1486 + 4u);
                                            let _e1553 = h[_e1550];
                                            h[_e1550] = bitcast<u32>(((_e1481 * _e1446) + bitcast<f32>(_e1553)));
                                            let _e1561 = (_e1473 + 19u);
                                            let _e1564 = h[_e1561];
                                            h[_e1561] = bitcast<u32>(((_e1193 * _e1468) + bitcast<f32>(_e1564)));
                                            let _e1572 = (_e1486 + 2u);
                                            let _e1575 = h[_e1572];
                                            h[_e1572] = bitcast<u32>(((_e1481 * _e1194) + bitcast<f32>(_e1575)));
                                            let _e1583 = (_e1473 + 23u);
                                            let _e1586 = h[_e1583];
                                            h[_e1583] = bitcast<u32>(((_e1468 * _e1449) + bitcast<f32>(_e1586)));
                                            let _e1594 = (_e1486 + 5u);
                                            let _e1597 = h[_e1594];
                                            h[_e1594] = bitcast<u32>(((_e1481 * _e1449) + bitcast<f32>(_e1597)));
                                            let _e1605 = (_e1473 + 20u);
                                            let _e1608 = h[_e1605];
                                            h[_e1605] = bitcast<u32>(((_e1194 * _e1468) + bitcast<f32>(_e1608)));
                                            let _e1618 = na[(0u + _e1462)];
                                            let _e1621 = (0u + _e1462);
                                            let _e1624 = b[_e1621];
                                            b[_e1621] = bitcast<u32>((bitcast<f32>(_e1624) + (_e1431 * bitcast<f32>(_e1618))));
                                            let _e1633 = ta[(0u + _e1462)];
                                            let _e1637 = (_e1621 + 3u);
                                            let _e1640 = b[_e1637];
                                            b[_e1637] = bitcast<u32>((bitcast<f32>(_e1640) + (_e1431 * bitcast<f32>(_e1633))));
                                            let _e1647 = (_e1462 + 1u);
                                            if (_e1647 == 3u) {
                                                break;
                                            } else {
                                                x_u002e_sroa_u002e_0_u002e_0_ = _e1647;
                                                continue;
                                            }
                                        }
                                    }
                                }
                            } else {
                                if (_e566 | _e1033) {
                                    c0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e702;
                                } else {
                                    let _e1656 = ((_e881 * _e1211) + ((_e877 * _e1221) - (_e879 * _e1216)));
                                    let _e1661 = ((_e881 * _e1216) + ((_e879 * _e1211) - (_e875 * _e1221)));
                                    let _e1666 = (((_e875 * _e1216) - (_e877 * _e1211)) + (_e881 * _e1221));
                                    let _e1689 = ((_e867 * _e1226) + ((_e871 * _e1236) - (_e869 * _e1231)));
                                    let _e1694 = ((_e867 * _e1231) + ((_e869 * _e1226) - (_e873 * _e1236)));
                                    let _e1699 = (((_e873 * _e1231) - (_e871 * _e1226)) + (_e867 * _e1236));
                                    c0_u002e_sroa_u002e_0_u002e_0_u002e_in = dot(vec3<f32>(_e677, _e682, _e687), vec3<f32>((((_e827 + (_e1211 + (((_e877 * _e1666) - (_e879 * _e1661)) * 2f))) - _e829) - (_e1226 + (((_e871 * _e1699) - (_e869 * _e1694)) * 2f))), (((_e825 + (_e1216 + (((_e879 * _e1656) - (_e875 * _e1666)) * 2f))) - _e831) - (_e1231 + (((_e869 * _e1689) - (_e873 * _e1699)) * 2f))), (((_e823 + (_e1221 + (((_e875 * _e1661) - (_e877 * _e1656)) * 2f))) - _e833) - (_e1236 + (((_e873 * _e1694) - (_e871 * _e1689)) * 2f)))));
                                }
                                let _e1732 = c0_u002e_sroa_u002e_0_u002e_0_u002e_in;
                                let _e1755 = dot(vec3<f32>(((_e687 * _e1367) - (_e682 * _e1368)), ((_e677 * _e1368) - (_e687 * _e1366)), ((_e682 * _e1366) - (_e677 * _e1367))), vec3<f32>(_e952, _e950, _e948));
                                let _e1758 = dot(vec3<f32>(((_e687 * _e1364) - (_e682 * _e1363)), ((_e677 * _e1363) - (_e687 * _e1365)), ((_e682 * _e1365) - (_e677 * _e1364))), vec3<f32>(_e1023, _e1021, _e1019));
                                let _e1759 = (_e677 * _e1755);
                                let _e1760 = (_e682 * _e1755);
                                let _e1761 = (_e687 * _e1755);
                                let _e1762 = (_e677 * _e1758);
                                let _e1763 = (_e682 * _e1758);
                                let _e1764 = (_e687 * _e1758);
                                let _e1769 = ((_e791 + _e1366) - (_e790 + _e1365));
                                let _e1772 = ((_e792 + _e1367) - (_e789 + _e1364));
                                let _e1775 = ((_e793 + _e1368) - (_e788 + _e1363));
                                if _e667 {
                                    let _e1792 = (dot(vec3<f32>(_e1769, _e1772, _e1775), vec3<f32>(_e677, _e682, _e687)) * 0.5f);
                                    let _e1793 = (_e677 * _e1792);
                                    let _e1794 = (_e1366 - _e1793);
                                    let _e1795 = (_e682 * _e1792);
                                    let _e1796 = (_e1367 - _e1795);
                                    let _e1797 = (_e687 * _e1792);
                                    let _e1798 = (_e1368 - _e1797);
                                    r_side_u002e_sroa_u002e_0_u002e_1_ = _e1366;
                                    r_side_u002e_sroa_u002e_6_u002e_1_ = _e1367;
                                    r_side_u002e_sroa_u002e_10_u002e_1_ = _e1368;
                                    ra_f_u002e_sroa_u002e_0_u002e_0_ = _e1794;
                                    ra_f_u002e_sroa_u002e_8_u002e_0_ = _e1796;
                                    ra_f_u002e_sroa_u002e_11_u002e_0_ = _e1798;
                                    rb_f_u002e_sroa_u002e_0_u002e_0_ = (_e1365 + _e1793);
                                    rb_f_u002e_sroa_u002e_8_u002e_0_ = (_e1364 + _e1795);
                                    rb_f_u002e_sroa_u002e_11_u002e_0_ = (_e1363 + _e1797);
                                    r_side_f_u002e_sroa_u002e_0_u002e_0_ = _e1794;
                                    r_side_f_u002e_sroa_u002e_4_u002e_0_ = _e1796;
                                    r_side_f_u002e_sroa_u002e_7_u002e_0_ = _e1798;
                                    _0_u002e_pn = dot(vec3<f32>(_e677, _e682, _e687), vec3<f32>((((_e791 - _e827) + _e1759) - ((_e790 - _e829) + _e1762)), (((_e792 - _e825) + _e1760) - ((_e789 - _e831) + _e1763)), (((_e793 - _e823) + _e1761) - ((_e788 - _e833) + _e1764))));
                                } else {
                                    let _e1831 = (dot(vec3<f32>(_e1769, _e1772, _e1775), vec3<f32>(_e677, _e682, _e687)) * 0.5f);
                                    let _e1832 = (_e677 * _e1831);
                                    let _e1834 = (_e682 * _e1831);
                                    let _e1836 = (_e687 * _e1831);
                                    let _e1838 = (_e1365 + _e1832);
                                    let _e1839 = (_e1364 + _e1834);
                                    let _e1840 = (_e1363 + _e1836);
                                    r_side_u002e_sroa_u002e_0_u002e_1_ = _e1365;
                                    r_side_u002e_sroa_u002e_6_u002e_1_ = _e1364;
                                    r_side_u002e_sroa_u002e_10_u002e_1_ = _e1363;
                                    ra_f_u002e_sroa_u002e_0_u002e_0_ = (_e1366 - _e1832);
                                    ra_f_u002e_sroa_u002e_8_u002e_0_ = (_e1367 - _e1834);
                                    ra_f_u002e_sroa_u002e_11_u002e_0_ = (_e1368 - _e1836);
                                    rb_f_u002e_sroa_u002e_0_u002e_0_ = _e1838;
                                    rb_f_u002e_sroa_u002e_8_u002e_0_ = _e1839;
                                    rb_f_u002e_sroa_u002e_11_u002e_0_ = _e1840;
                                    r_side_f_u002e_sroa_u002e_0_u002e_0_ = _e1838;
                                    r_side_f_u002e_sroa_u002e_4_u002e_0_ = _e1839;
                                    r_side_f_u002e_sroa_u002e_7_u002e_0_ = _e1840;
                                    _0_u002e_pn = dot(vec3<f32>(_e677, _e682, _e687), vec3<f32>((((_e791 - _e827) + _e1759) - ((_e790 - _e829) + _e1762)), (((_e792 - _e825) + _e1760) - ((_e789 - _e831) + _e1763)), (((_e793 - _e823) + _e1761) - ((_e788 - _e833) + _e1764))));
                                }
                                let _e1855 = r_side_u002e_sroa_u002e_0_u002e_1_;
                                let _e1857 = r_side_u002e_sroa_u002e_6_u002e_1_;
                                let _e1859 = r_side_u002e_sroa_u002e_10_u002e_1_;
                                let _e1861 = ra_f_u002e_sroa_u002e_0_u002e_0_;
                                let _e1863 = ra_f_u002e_sroa_u002e_8_u002e_0_;
                                let _e1865 = ra_f_u002e_sroa_u002e_11_u002e_0_;
                                let _e1867 = rb_f_u002e_sroa_u002e_0_u002e_0_;
                                let _e1869 = rb_f_u002e_sroa_u002e_8_u002e_0_;
                                let _e1871 = rb_f_u002e_sroa_u002e_11_u002e_0_;
                                let _e1873 = r_side_f_u002e_sroa_u002e_0_u002e_0_;
                                let _e1875 = r_side_f_u002e_sroa_u002e_4_u002e_0_;
                                let _e1877 = r_side_f_u002e_sroa_u002e_7_u002e_0_;
                                let _e1879 = _0_u002e_pn;
                                let _e1880 = (((_e1732 + 0.01f) * 0.00999999f) + _e1879);
                                let _e1901 = dot(vec3<f32>(((_e1119 * _e1863) - (_e1117 * _e1865)), ((_e1115 * _e1865) - (_e1119 * _e1861)), ((_e1117 * _e1861) - (_e1115 * _e1863))), vec3<f32>(_e952, _e950, _e948));
                                let _e1904 = dot(vec3<f32>(((_e1119 * _e1869) - (_e1117 * _e1871)), ((_e1115 * _e1871) - (_e1119 * _e1867)), ((_e1117 * _e1867) - (_e1115 * _e1869))), vec3<f32>(_e1023, _e1021, _e1019));
                                let _e1924 = (dot(vec3<f32>(_e1115, _e1117, _e1119), vec3<f32>(((_e1160 + (_e1115 * _e1901)) - (_e1163 + (_e1115 * _e1904))), ((_e1161 + (_e1117 * _e1901)) - (_e1164 + (_e1117 * _e1904))), ((_e1162 + (_e1119 * _e1901)) - (_e1165 + (_e1119 * _e1904))))) + 0f);
                                let _e1945 = dot(vec3<f32>(((_e1128 * _e1863) - (_e1125 * _e1865)), ((_e1122 * _e1865) - (_e1128 * _e1861)), ((_e1125 * _e1861) - (_e1122 * _e1863))), vec3<f32>(_e952, _e950, _e948));
                                let _e1948 = dot(vec3<f32>(((_e1128 * _e1869) - (_e1125 * _e1871)), ((_e1122 * _e1871) - (_e1128 * _e1867)), ((_e1125 * _e1867) - (_e1122 * _e1869))), vec3<f32>(_e1023, _e1021, _e1019));
                                let _e1968 = (dot(vec3<f32>(_e1122, _e1125, _e1128), vec3<f32>(((_e1160 + (_e1122 * _e1945)) - (_e1163 + (_e1122 * _e1948))), ((_e1161 + (_e1125 * _e1945)) - (_e1164 + (_e1125 * _e1948))), ((_e1162 + (_e1128 * _e1945)) - (_e1165 + (_e1128 * _e1948))))) + 0f);
                                let _e1970 = (_e1241 + (_e1256 * _e1880));
                                let _e1974 = select(_e1970, 0f, (_e1970 > 0f));
                                let _e1976 = (_e1246 + (_e1261 * _e1924));
                                let _e1978 = (_e1251 + (_e1266 * _e1968));
                                let _e1980 = (_e692 * abs(_e1974));
                                let _e1982 = (_e697 * abs(_e1974));
                                if ((_e1980 <= 0f) | (_e1982 <= 0f)) {
                                    if (_e1980 > 0f) {
                                        t1_u002e_sroa_u002e_0_u002e_0_1 = min(max(_e1976, -(_e1980)), _e1980);
                                    } else {
                                        t1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    }
                                    let _e1997 = t1_u002e_sroa_u002e_0_u002e_0_1;
                                    if (_e1982 > 0f) {
                                        f_u002e_sroa_u002e_5_u002e_0_ = _e1997;
                                        f_u002e_sroa_u002e_8_u002e_0_ = min(max(_e1978, -(_e1982)), _e1982);
                                    } else {
                                        f_u002e_sroa_u002e_5_u002e_0_ = _e1997;
                                        f_u002e_sroa_u002e_8_u002e_0_ = 0f;
                                    }
                                } else {
                                    let _e2008 = (_e1976 / _e1980);
                                    let _e2009 = (_e1978 / _e1982);
                                    let _e2012 = ((_e2008 * _e2008) + (_e2009 * _e2009));
                                    if (_e2012 > 1f) {
                                        k_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e2012));
                                    } else {
                                        k_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                    }
                                    let _e2022 = k_u002e_sroa_u002e_0_u002e_0_;
                                    f_u002e_sroa_u002e_5_u002e_0_ = (_e1976 * _e2022);
                                    f_u002e_sroa_u002e_8_u002e_0_ = (_e1978 * _e2022);
                                }
                                let _e2028 = f_u002e_sroa_u002e_5_u002e_0_;
                                let _e2030 = f_u002e_sroa_u002e_8_u002e_0_;
                                if (!((((_e1974 <= _e1974) && (0f <= 0f)) && (_e1974 == 0f))) | (abs(_e1880) >= 0.0000001f)) {
                                    na_1[0u] = bitcast<u32>(_e1166);
                                    na_1[(0u + 1u)] = bitcast<u32>(_e1167);
                                    na_1[(0u + 2u)] = bitcast<u32>(_e1168);
                                    let _e2053 = ((_e1168 * _e1857) - (_e1167 * _e1859));
                                    let _e2056 = ((_e1166 * _e1859) - (_e1168 * _e1855));
                                    let _e2059 = ((_e1167 * _e1855) - (_e1166 * _e1857));
                                    ta_1[0u] = bitcast<u32>(_e2053);
                                    ta_1[(0u + 1u)] = bitcast<u32>(_e2056);
                                    ta_1[(0u + 2u)] = bitcast<u32>(_e2059);
                                    x_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    loop {
                                        let _e2072 = x_u002e_sroa_u002e_0_u002e_0_1;
                                        let _e2076 = ta_1[(0u + _e2072)];
                                        let _e2078 = (_e1256 * bitcast<f32>(_e2076));
                                        let _e2083 = (0u + ((_e2072 * 24u) / 4u));
                                        let _e2085 = (_e2083 + 18u);
                                        let _e2089 = na_1[(0u + _e2072)];
                                        let _e2091 = (_e1256 * bitcast<f32>(_e2089));
                                        let _e2096 = (0u + ((_e2072 * 24u) / 4u));
                                        let _e2099 = h[_e2096];
                                        h[_e2096] = bitcast<u32>(((_e2091 * _e1166) + bitcast<f32>(_e2099)));
                                        let _e2107 = (_e2083 + 21u);
                                        let _e2110 = h[_e2107];
                                        h[_e2107] = bitcast<u32>(((_e2078 * _e2053) + bitcast<f32>(_e2110)));
                                        let _e2118 = (_e2096 + 3u);
                                        let _e2121 = h[_e2118];
                                        h[_e2118] = bitcast<u32>(((_e2091 * _e2053) + bitcast<f32>(_e2121)));
                                        let _e2130 = h[_e2085];
                                        h[_e2085] = bitcast<u32>(((_e1166 * _e2078) + bitcast<f32>(_e2130)));
                                        let _e2138 = (_e2096 + 1u);
                                        let _e2141 = h[_e2138];
                                        h[_e2138] = bitcast<u32>(((_e2091 * _e1167) + bitcast<f32>(_e2141)));
                                        let _e2149 = (_e2083 + 22u);
                                        let _e2152 = h[_e2149];
                                        h[_e2149] = bitcast<u32>(((_e2078 * _e2056) + bitcast<f32>(_e2152)));
                                        let _e2160 = (_e2096 + 4u);
                                        let _e2163 = h[_e2160];
                                        h[_e2160] = bitcast<u32>(((_e2091 * _e2056) + bitcast<f32>(_e2163)));
                                        let _e2171 = (_e2083 + 19u);
                                        let _e2174 = h[_e2171];
                                        h[_e2171] = bitcast<u32>(((_e1167 * _e2078) + bitcast<f32>(_e2174)));
                                        let _e2182 = (_e2096 + 2u);
                                        let _e2185 = h[_e2182];
                                        h[_e2182] = bitcast<u32>(((_e2091 * _e1168) + bitcast<f32>(_e2185)));
                                        let _e2193 = (_e2083 + 23u);
                                        let _e2196 = h[_e2193];
                                        h[_e2193] = bitcast<u32>(((_e2078 * _e2059) + bitcast<f32>(_e2196)));
                                        let _e2204 = (_e2096 + 5u);
                                        let _e2207 = h[_e2204];
                                        h[_e2204] = bitcast<u32>(((_e2091 * _e2059) + bitcast<f32>(_e2207)));
                                        let _e2215 = (_e2083 + 20u);
                                        let _e2218 = h[_e2215];
                                        h[_e2215] = bitcast<u32>(((_e1168 * _e2078) + bitcast<f32>(_e2218)));
                                        let _e2228 = na_1[(0u + _e2072)];
                                        let _e2231 = (0u + _e2072);
                                        let _e2234 = b[_e2231];
                                        b[_e2231] = bitcast<u32>((bitcast<f32>(_e2234) + (_e1974 * bitcast<f32>(_e2228))));
                                        let _e2243 = ta_1[(0u + _e2072)];
                                        let _e2247 = (_e2231 + 3u);
                                        let _e2250 = b[_e2247];
                                        b[_e2247] = bitcast<u32>((bitcast<f32>(_e2250) + (_e1974 * bitcast<f32>(_e2243))));
                                        let _e2257 = (_e2072 + 1u);
                                        if (_e2257 == 3u) {
                                            break;
                                        } else {
                                            x_u002e_sroa_u002e_0_u002e_0_1 = _e2257;
                                            continue;
                                        }
                                    }
                                }
                                if (!((((_e2028 <= _e2028) && (0f <= 0f)) && (_e2028 == 0f))) | (abs(_e1924) >= 0.0000001f)) {
                                    na_2[0u] = bitcast<u32>(_e1169);
                                    na_2[(0u + 1u)] = bitcast<u32>(_e1170);
                                    na_2[(0u + 2u)] = bitcast<u32>(_e1171);
                                    let _e2283 = ((_e1171 * _e1875) - (_e1170 * _e1877));
                                    let _e2286 = ((_e1169 * _e1877) - (_e1171 * _e1873));
                                    let _e2289 = ((_e1170 * _e1873) - (_e1169 * _e1875));
                                    ta_2[0u] = bitcast<u32>(_e2283);
                                    ta_2[(0u + 1u)] = bitcast<u32>(_e2286);
                                    ta_2[(0u + 2u)] = bitcast<u32>(_e2289);
                                    x_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                                    loop {
                                        let _e2302 = x_u002e_sroa_u002e_0_u002e_0_2;
                                        let _e2306 = ta_2[(0u + _e2302)];
                                        let _e2308 = (_e1261 * bitcast<f32>(_e2306));
                                        let _e2313 = (0u + ((_e2302 * 24u) / 4u));
                                        let _e2315 = (_e2313 + 18u);
                                        let _e2319 = na_2[(0u + _e2302)];
                                        let _e2321 = (_e1261 * bitcast<f32>(_e2319));
                                        let _e2326 = (0u + ((_e2302 * 24u) / 4u));
                                        let _e2329 = h[_e2326];
                                        h[_e2326] = bitcast<u32>(((_e2321 * _e1169) + bitcast<f32>(_e2329)));
                                        let _e2337 = (_e2313 + 21u);
                                        let _e2340 = h[_e2337];
                                        h[_e2337] = bitcast<u32>(((_e2308 * _e2283) + bitcast<f32>(_e2340)));
                                        let _e2348 = (_e2326 + 3u);
                                        let _e2351 = h[_e2348];
                                        h[_e2348] = bitcast<u32>(((_e2321 * _e2283) + bitcast<f32>(_e2351)));
                                        let _e2360 = h[_e2315];
                                        h[_e2315] = bitcast<u32>(((_e1169 * _e2308) + bitcast<f32>(_e2360)));
                                        let _e2368 = (_e2326 + 1u);
                                        let _e2371 = h[_e2368];
                                        h[_e2368] = bitcast<u32>(((_e2321 * _e1170) + bitcast<f32>(_e2371)));
                                        let _e2379 = (_e2313 + 22u);
                                        let _e2382 = h[_e2379];
                                        h[_e2379] = bitcast<u32>(((_e2308 * _e2286) + bitcast<f32>(_e2382)));
                                        let _e2390 = (_e2326 + 4u);
                                        let _e2393 = h[_e2390];
                                        h[_e2390] = bitcast<u32>(((_e2321 * _e2286) + bitcast<f32>(_e2393)));
                                        let _e2401 = (_e2313 + 19u);
                                        let _e2404 = h[_e2401];
                                        h[_e2401] = bitcast<u32>(((_e1170 * _e2308) + bitcast<f32>(_e2404)));
                                        let _e2412 = (_e2326 + 2u);
                                        let _e2415 = h[_e2412];
                                        h[_e2412] = bitcast<u32>(((_e2321 * _e1171) + bitcast<f32>(_e2415)));
                                        let _e2423 = (_e2313 + 23u);
                                        let _e2426 = h[_e2423];
                                        h[_e2423] = bitcast<u32>(((_e2308 * _e2289) + bitcast<f32>(_e2426)));
                                        let _e2434 = (_e2326 + 5u);
                                        let _e2437 = h[_e2434];
                                        h[_e2434] = bitcast<u32>(((_e2321 * _e2289) + bitcast<f32>(_e2437)));
                                        let _e2445 = (_e2313 + 20u);
                                        let _e2448 = h[_e2445];
                                        h[_e2445] = bitcast<u32>(((_e1171 * _e2308) + bitcast<f32>(_e2448)));
                                        let _e2458 = na_2[(0u + _e2302)];
                                        let _e2461 = (0u + _e2302);
                                        let _e2464 = b[_e2461];
                                        b[_e2461] = bitcast<u32>((bitcast<f32>(_e2464) + (_e2028 * bitcast<f32>(_e2458))));
                                        let _e2473 = ta_2[(0u + _e2302)];
                                        let _e2477 = (_e2461 + 3u);
                                        let _e2480 = b[_e2477];
                                        b[_e2477] = bitcast<u32>((bitcast<f32>(_e2480) + (_e2028 * bitcast<f32>(_e2473))));
                                        let _e2487 = (_e2302 + 1u);
                                        if (_e2487 == 3u) {
                                            break;
                                        } else {
                                            x_u002e_sroa_u002e_0_u002e_0_2 = _e2487;
                                            continue;
                                        }
                                    }
                                }
                                if (!((((_e2030 <= _e2030) && (0f <= 0f)) && (_e2030 == 0f))) | (abs(_e1968) >= 0.0000001f)) {
                                    na_3[0u] = bitcast<u32>(_e1172);
                                    na_3[(0u + 1u)] = bitcast<u32>(_e1173);
                                    na_3[(0u + 2u)] = bitcast<u32>(_e1174);
                                    let _e2513 = ((_e1174 * _e1875) - (_e1173 * _e1877));
                                    let _e2516 = ((_e1172 * _e1877) - (_e1174 * _e1873));
                                    let _e2519 = ((_e1173 * _e1873) - (_e1172 * _e1875));
                                    ta_3[0u] = bitcast<u32>(_e2513);
                                    ta_3[(0u + 1u)] = bitcast<u32>(_e2516);
                                    ta_3[(0u + 2u)] = bitcast<u32>(_e2519);
                                    x_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                                    loop {
                                        let _e2532 = x_u002e_sroa_u002e_0_u002e_0_3;
                                        let _e2536 = ta_3[(0u + _e2532)];
                                        let _e2538 = (_e1266 * bitcast<f32>(_e2536));
                                        let _e2543 = (0u + ((_e2532 * 24u) / 4u));
                                        let _e2545 = (_e2543 + 18u);
                                        let _e2549 = na_3[(0u + _e2532)];
                                        let _e2551 = (_e1266 * bitcast<f32>(_e2549));
                                        let _e2556 = (0u + ((_e2532 * 24u) / 4u));
                                        let _e2559 = h[_e2556];
                                        h[_e2556] = bitcast<u32>(((_e2551 * _e1172) + bitcast<f32>(_e2559)));
                                        let _e2567 = (_e2543 + 21u);
                                        let _e2570 = h[_e2567];
                                        h[_e2567] = bitcast<u32>(((_e2538 * _e2513) + bitcast<f32>(_e2570)));
                                        let _e2578 = (_e2556 + 3u);
                                        let _e2581 = h[_e2578];
                                        h[_e2578] = bitcast<u32>(((_e2551 * _e2513) + bitcast<f32>(_e2581)));
                                        let _e2590 = h[_e2545];
                                        h[_e2545] = bitcast<u32>(((_e1172 * _e2538) + bitcast<f32>(_e2590)));
                                        let _e2598 = (_e2556 + 1u);
                                        let _e2601 = h[_e2598];
                                        h[_e2598] = bitcast<u32>(((_e2551 * _e1173) + bitcast<f32>(_e2601)));
                                        let _e2609 = (_e2543 + 22u);
                                        let _e2612 = h[_e2609];
                                        h[_e2609] = bitcast<u32>(((_e2538 * _e2516) + bitcast<f32>(_e2612)));
                                        let _e2620 = (_e2556 + 4u);
                                        let _e2623 = h[_e2620];
                                        h[_e2620] = bitcast<u32>(((_e2551 * _e2516) + bitcast<f32>(_e2623)));
                                        let _e2631 = (_e2543 + 19u);
                                        let _e2634 = h[_e2631];
                                        h[_e2631] = bitcast<u32>(((_e1173 * _e2538) + bitcast<f32>(_e2634)));
                                        let _e2642 = (_e2556 + 2u);
                                        let _e2645 = h[_e2642];
                                        h[_e2642] = bitcast<u32>(((_e2551 * _e1174) + bitcast<f32>(_e2645)));
                                        let _e2653 = (_e2543 + 23u);
                                        let _e2656 = h[_e2653];
                                        h[_e2653] = bitcast<u32>(((_e2538 * _e2519) + bitcast<f32>(_e2656)));
                                        let _e2664 = (_e2556 + 5u);
                                        let _e2667 = h[_e2664];
                                        h[_e2664] = bitcast<u32>(((_e2551 * _e2519) + bitcast<f32>(_e2667)));
                                        let _e2675 = (_e2543 + 20u);
                                        let _e2678 = h[_e2675];
                                        h[_e2675] = bitcast<u32>(((_e1174 * _e2538) + bitcast<f32>(_e2678)));
                                        let _e2688 = na_3[(0u + _e2532)];
                                        let _e2691 = (0u + _e2532);
                                        let _e2694 = b[_e2691];
                                        b[_e2691] = bitcast<u32>((bitcast<f32>(_e2694) + (_e2030 * bitcast<f32>(_e2688))));
                                        let _e2703 = ta_3[(0u + _e2532)];
                                        let _e2707 = (_e2691 + 3u);
                                        let _e2710 = b[_e2707];
                                        b[_e2707] = bitcast<u32>((bitcast<f32>(_e2710) + (_e2030 * bitcast<f32>(_e2703))));
                                        let _e2717 = (_e2532 + 1u);
                                        if (_e2717 == 3u) {
                                            break;
                                        } else {
                                            x_u002e_sroa_u002e_0_u002e_0_3 = _e2717;
                                            continue;
                                        }
                                    }
                                }
                            }
                            let _e2722 = (_e1204 + 1u);
                            if (_e2722 == _e714) {
                                break;
                            } else {
                                point_index_u002e_sroa_u002e_0_ = _e2722;
                                continue;
                            }
                        }
                    }
                }
                let _e2726 = (_e653 + 1u);
                if (_e2726 == _e559) {
                    break;
                } else {
                    pair_index_u002e_sroa_u002e_0_ = _e2726;
                    continue;
                }
            }
        }
        if (_e547 == 0u) {
        } else {
            let _e2740 = (0u + 21u);
            let _e2742 = (0u + 22u);
            let _e2744 = (0u + 23u);
            let _e2746 = (0u + 3u);
            let _e2748 = (0u + 27u);
            let _e2750 = (0u + 28u);
            let _e2752 = (0u + 29u);
            let _e2754 = (0u + 4u);
            let _e2756 = (0u + 33u);
            let _e2758 = (0u + 34u);
            let _e2760 = (0u + 35u);
            let _e2762 = (0u + 5u);
            row_index_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e2766 = row_index_u002e_sroa_u002e_0_;
                let _e2769 = ((_e2766 + u32(_e540)) * 12u);
                let _e2774 = storage_0_1_[(_e2769 + 8u)];
                let _e2777 = storage_0_1_[_e2769];
                let _e2778 = (_e2774 * _e2777);
                let _e2783 = storage_0_1_[(_e2769 | 1u)];
                let _e2784 = (_e2774 * _e2783);
                let _e2789 = storage_0_1_[(_e2769 | 2u)];
                let _e2790 = (_e2774 * _e2789);
                na_4[0u] = bitcast<u32>(_e2778);
                na_4[(0u + 1u)] = bitcast<u32>(_e2784);
                na_4[(0u + 2u)] = bitcast<u32>(_e2790);
                let _e2804 = storage_0_1_[(_e2769 + 4u)];
                let _e2809 = storage_0_1_[(_e2769 + 5u)];
                let _e2814 = storage_0_1_[(_e2769 + 6u)];
                let _e2817 = ((_e2790 * _e2809) - (_e2784 * _e2814));
                let _e2820 = ((_e2778 * _e2814) - (_e2790 * _e2804));
                let _e2823 = ((_e2784 * _e2804) - (_e2778 * _e2809));
                ta_4[0u] = bitcast<u32>(_e2817);
                ta_4[(0u + 1u)] = bitcast<u32>(_e2820);
                ta_4[(0u + 2u)] = bitcast<u32>(_e2823);
                let _e2837 = storage_0_1_[(_e2769 | 3u)];
                let _e2842 = storage_0_1_[(_e2769 + 7u)];
                let _e2847 = storage_0_1_[(_e2769 + 9u)];
                if (_e2847 > 0.5f) {
                    let _e2850 = (_e2837 * _e2778);
                    let _e2853 = h[_e2740];
                    h[_e2740] = bitcast<u32>((bitcast<f32>(_e2853) + (_e2850 * _e2778)));
                    let _e2862 = h[_e2742];
                    h[_e2742] = bitcast<u32>((bitcast<f32>(_e2862) + (_e2850 * _e2784)));
                    let _e2871 = h[_e2744];
                    h[_e2744] = bitcast<u32>((bitcast<f32>(_e2871) + (_e2850 * _e2790)));
                    let _e2881 = b[_e2746];
                    b[_e2746] = bitcast<u32>((bitcast<f32>(_e2881) + (_e2842 * _e2778)));
                    let _e2887 = (_e2837 * _e2784);
                    let _e2890 = h[_e2748];
                    h[_e2748] = bitcast<u32>((bitcast<f32>(_e2890) + (_e2887 * _e2778)));
                    let _e2899 = h[_e2750];
                    h[_e2750] = bitcast<u32>((bitcast<f32>(_e2899) + (_e2887 * _e2784)));
                    let _e2908 = h[_e2752];
                    h[_e2752] = bitcast<u32>((bitcast<f32>(_e2908) + (_e2887 * _e2790)));
                    let _e2918 = b[_e2754];
                    b[_e2754] = bitcast<u32>((bitcast<f32>(_e2918) + (_e2842 * _e2784)));
                    let _e2924 = (_e2837 * _e2790);
                    let _e2927 = h[_e2756];
                    h[_e2756] = bitcast<u32>((bitcast<f32>(_e2927) + (_e2924 * _e2778)));
                    let _e2936 = h[_e2758];
                    h[_e2758] = bitcast<u32>((bitcast<f32>(_e2936) + (_e2924 * _e2784)));
                    let _e2945 = h[_e2760];
                    h[_e2760] = bitcast<u32>((bitcast<f32>(_e2945) + (_e2924 * _e2790)));
                    let _e2955 = b[_e2762];
                    b[_e2762] = bitcast<u32>((bitcast<f32>(_e2955) + (_e2842 * _e2790)));
                } else {
                    x_u002e_sroa_u002e_0_u002e_0_4 = 0u;
                    loop {
                        let _e2964 = x_u002e_sroa_u002e_0_u002e_0_4;
                        let _e2968 = ta_4[(0u + _e2964)];
                        let _e2970 = (_e2837 * bitcast<f32>(_e2968));
                        let _e2975 = (0u + ((_e2964 * 24u) / 4u));
                        let _e2977 = (_e2975 + 18u);
                        let _e2981 = na_4[(0u + _e2964)];
                        let _e2983 = (_e2837 * bitcast<f32>(_e2981));
                        let _e2988 = (0u + ((_e2964 * 24u) / 4u));
                        let _e2991 = h[_e2988];
                        h[_e2988] = bitcast<u32>(((_e2983 * _e2778) + bitcast<f32>(_e2991)));
                        let _e2999 = (_e2975 + 21u);
                        let _e3002 = h[_e2999];
                        h[_e2999] = bitcast<u32>(((_e2970 * _e2817) + bitcast<f32>(_e3002)));
                        let _e3010 = (_e2988 + 3u);
                        let _e3013 = h[_e3010];
                        h[_e3010] = bitcast<u32>(((_e2983 * _e2817) + bitcast<f32>(_e3013)));
                        let _e3022 = h[_e2977];
                        h[_e2977] = bitcast<u32>(((_e2778 * _e2970) + bitcast<f32>(_e3022)));
                        let _e3030 = (_e2988 + 1u);
                        let _e3033 = h[_e3030];
                        h[_e3030] = bitcast<u32>(((_e2983 * _e2784) + bitcast<f32>(_e3033)));
                        let _e3041 = (_e2975 + 22u);
                        let _e3044 = h[_e3041];
                        h[_e3041] = bitcast<u32>(((_e2970 * _e2820) + bitcast<f32>(_e3044)));
                        let _e3052 = (_e2988 + 4u);
                        let _e3055 = h[_e3052];
                        h[_e3052] = bitcast<u32>(((_e2983 * _e2820) + bitcast<f32>(_e3055)));
                        let _e3063 = (_e2975 + 19u);
                        let _e3066 = h[_e3063];
                        h[_e3063] = bitcast<u32>(((_e2784 * _e2970) + bitcast<f32>(_e3066)));
                        let _e3074 = (_e2988 + 2u);
                        let _e3077 = h[_e3074];
                        h[_e3074] = bitcast<u32>(((_e2983 * _e2790) + bitcast<f32>(_e3077)));
                        let _e3085 = (_e2975 + 23u);
                        let _e3088 = h[_e3085];
                        h[_e3085] = bitcast<u32>(((_e2970 * _e2823) + bitcast<f32>(_e3088)));
                        let _e3096 = (_e2988 + 5u);
                        let _e3099 = h[_e3096];
                        h[_e3096] = bitcast<u32>(((_e2983 * _e2823) + bitcast<f32>(_e3099)));
                        let _e3107 = (_e2975 + 20u);
                        let _e3110 = h[_e3107];
                        h[_e3107] = bitcast<u32>(((_e2790 * _e2970) + bitcast<f32>(_e3110)));
                        let _e3120 = na_4[(0u + _e2964)];
                        let _e3123 = (0u + _e2964);
                        let _e3126 = b[_e3123];
                        b[_e3123] = bitcast<u32>((bitcast<f32>(_e3126) + (_e2842 * bitcast<f32>(_e3120))));
                        let _e3135 = ta_4[(0u + _e2964)];
                        let _e3139 = (_e3123 + 3u);
                        let _e3142 = b[_e3139];
                        b[_e3139] = bitcast<u32>((bitcast<f32>(_e3142) + (_e2842 * bitcast<f32>(_e3135))));
                        let _e3149 = (_e2964 + 1u);
                        if (_e3149 == 3u) {
                            break;
                        } else {
                            x_u002e_sroa_u002e_0_u002e_0_4 = _e3149;
                            continue;
                        }
                    }
                }
                let _e3154 = (_e2766 + 1u);
                if (_e3154 == _e547) {
                    break;
                } else {
                    row_index_u002e_sroa_u002e_0_ = _e3154;
                    continue;
                }
            }
        }
        let _e3159 = b[0u];
        let _e3160 = bitcast<f32>(_e3159);
        let _e3166 = b[(0u + 1u)];
        let _e3172 = b[(0u + 2u)];
        let _e3178 = b[(0u + 3u)];
        let _e3184 = b[(0u + 4u)];
        let _e3190 = b[(0u + 5u)];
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
            let _e3423 = ok_u002e_sroa_u002e_0_u002e_0_;
            let _e3425 = sroa_u002e_0_u002e_0_;
            let _e3428 = (_e3425 * 24u);
            let _e3431 = (0u + (_e3428 / 4u));
            let _e3434 = (0u + (_e3428 / 4u));
            let _e3435 = (0u + _e3425);
            let _e3438 = ((0u + _e3425) + (_e3428 / 4u));
            let _e3441 = (0u + (_e3428 / 4u));
            let _e3444 = h[_e3431];
            let _e3445 = bitcast<f32>(_e3444);
            let _e3447 = (_e3425 == 0u);
            if _e3447 {
                d[_e3435] = bitcast<u32>(_e3445);
                l[_e3438] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_ = select(0f, _e3423, !((_e3445 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_ = _e3423;
            }
            let _e3463 = ok_u002e_sroa_u002e_0_u002e_3_;
            if _e3447 {
            } else {
                let _e3466 = d[0u];
                l[_e3441] = bitcast<u32>((_e3445 / bitcast<f32>(_e3466)));
            }
            if (_e3425 == 0u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e3463;
            } else {
                let _e3479 = h[(_e3431 + 1u)];
                let _e3483 = l[_e3434];
                let _e3487 = d[0u];
                let _e3492 = l[(0u + 6u)];
                let _e3495 = (bitcast<f32>(_e3479) - ((bitcast<f32>(_e3483) * bitcast<f32>(_e3487)) * bitcast<f32>(_e3492)));
                let _e3497 = (_e3425 == 1u);
                if _e3497 {
                    d[_e3435] = bitcast<u32>(_e3495);
                    l[_e3438] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_1_ = select(0f, _e3463, !((_e3495 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_1_ = _e3463;
                }
                let _e3513 = ok_u002e_sroa_u002e_0_u002e_3_u002e_1_;
                if _e3497 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e3513;
                } else {
                    let _e3517 = d[(0u + 1u)];
                    l[(_e3441 + 1u)] = bitcast<u32>((_e3495 / bitcast<f32>(_e3517)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e3513;
                }
            }
            let _e3527 = ok_u002e_sroa_u002e_0_u002e_2_u002e_1_;
            if (_e3425 < 2u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e3527;
            } else {
                let _e3535 = h[(_e3431 + 2u)];
                let _e3539 = l[_e3434];
                let _e3543 = d[0u];
                let _e3548 = l[(0u + 12u)];
                let _e3556 = l[(_e3434 + 1u)];
                let _e3560 = d[(0u + 1u)];
                let _e3565 = l[(0u + 13u)];
                let _e3568 = ((bitcast<f32>(_e3535) - ((bitcast<f32>(_e3539) * bitcast<f32>(_e3543)) * bitcast<f32>(_e3548))) - ((bitcast<f32>(_e3556) * bitcast<f32>(_e3560)) * bitcast<f32>(_e3565)));
                let _e3570 = (_e3425 == 2u);
                if _e3570 {
                    d[_e3435] = bitcast<u32>(_e3568);
                    l[_e3438] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_2_ = select(0f, _e3527, !((_e3568 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_2_ = _e3527;
                }
                let _e3586 = ok_u002e_sroa_u002e_0_u002e_3_u002e_2_;
                if _e3570 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e3586;
                } else {
                    let _e3590 = d[(0u + 2u)];
                    l[(_e3441 + 2u)] = bitcast<u32>((_e3568 / bitcast<f32>(_e3590)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e3586;
                }
            }
            let _e3600 = ok_u002e_sroa_u002e_0_u002e_2_u002e_2_;
            if (_e3425 < 3u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e3600;
            } else {
                let _e3608 = h[(_e3431 + 3u)];
                let _e3612 = l[_e3434];
                let _e3616 = d[0u];
                let _e3621 = l[(0u + 18u)];
                let _e3629 = l[(_e3434 + 1u)];
                let _e3633 = d[(0u + 1u)];
                let _e3638 = l[(0u + 19u)];
                let _e3646 = l[(_e3434 + 2u)];
                let _e3650 = d[(0u + 2u)];
                let _e3655 = l[(0u + 20u)];
                let _e3658 = (((bitcast<f32>(_e3608) - ((bitcast<f32>(_e3612) * bitcast<f32>(_e3616)) * bitcast<f32>(_e3621))) - ((bitcast<f32>(_e3629) * bitcast<f32>(_e3633)) * bitcast<f32>(_e3638))) - ((bitcast<f32>(_e3646) * bitcast<f32>(_e3650)) * bitcast<f32>(_e3655)));
                let _e3660 = (_e3425 == 3u);
                if _e3660 {
                    d[_e3435] = bitcast<u32>(_e3658);
                    l[_e3438] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_3_ = select(0f, _e3600, !((_e3658 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_3_ = _e3600;
                }
                let _e3676 = ok_u002e_sroa_u002e_0_u002e_3_u002e_3_;
                if _e3660 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e3676;
                } else {
                    let _e3680 = d[(0u + 3u)];
                    l[(_e3441 + 3u)] = bitcast<u32>((_e3658 / bitcast<f32>(_e3680)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e3676;
                }
            }
            let _e3690 = ok_u002e_sroa_u002e_0_u002e_2_u002e_3_;
            if (_e3425 < 4u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e3690;
            } else {
                let _e3698 = h[(_e3431 + 4u)];
                let _e3702 = l[_e3434];
                let _e3706 = d[0u];
                let _e3711 = l[(0u + 24u)];
                let _e3719 = l[(_e3434 + 1u)];
                let _e3723 = d[(0u + 1u)];
                let _e3728 = l[(0u + 25u)];
                let _e3736 = l[(_e3434 + 2u)];
                let _e3740 = d[(0u + 2u)];
                let _e3745 = l[(0u + 26u)];
                let _e3753 = l[(_e3434 + 3u)];
                let _e3757 = d[(0u + 3u)];
                let _e3762 = l[(0u + 27u)];
                let _e3765 = ((((bitcast<f32>(_e3698) - ((bitcast<f32>(_e3702) * bitcast<f32>(_e3706)) * bitcast<f32>(_e3711))) - ((bitcast<f32>(_e3719) * bitcast<f32>(_e3723)) * bitcast<f32>(_e3728))) - ((bitcast<f32>(_e3736) * bitcast<f32>(_e3740)) * bitcast<f32>(_e3745))) - ((bitcast<f32>(_e3753) * bitcast<f32>(_e3757)) * bitcast<f32>(_e3762)));
                let _e3767 = (_e3425 == 4u);
                if _e3767 {
                    d[_e3435] = bitcast<u32>(_e3765);
                    l[_e3438] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_4_ = select(0f, _e3690, !((_e3765 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_4_ = _e3690;
                }
                let _e3783 = ok_u002e_sroa_u002e_0_u002e_3_u002e_4_;
                if _e3767 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e3783;
                } else {
                    let _e3787 = d[(0u + 4u)];
                    l[(_e3441 + 4u)] = bitcast<u32>((_e3765 / bitcast<f32>(_e3787)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e3783;
                }
            }
            let _e3797 = ok_u002e_sroa_u002e_0_u002e_2_u002e_4_;
            if (_e3425 < 5u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e3797;
            } else {
                let _e3805 = h[(_e3431 + 5u)];
                let _e3809 = l[_e3434];
                let _e3813 = d[0u];
                let _e3818 = l[(0u + 30u)];
                let _e3826 = l[(_e3434 + 1u)];
                let _e3830 = d[(0u + 1u)];
                let _e3835 = l[(0u + 31u)];
                let _e3843 = l[(_e3434 + 2u)];
                let _e3847 = d[(0u + 2u)];
                let _e3852 = l[(0u + 32u)];
                let _e3860 = l[(_e3434 + 3u)];
                let _e3864 = d[(0u + 3u)];
                let _e3869 = l[(0u + 33u)];
                let _e3877 = l[(_e3434 + 4u)];
                let _e3881 = d[(0u + 4u)];
                let _e3886 = l[(0u + 34u)];
                let _e3889 = (((((bitcast<f32>(_e3805) - ((bitcast<f32>(_e3809) * bitcast<f32>(_e3813)) * bitcast<f32>(_e3818))) - ((bitcast<f32>(_e3826) * bitcast<f32>(_e3830)) * bitcast<f32>(_e3835))) - ((bitcast<f32>(_e3843) * bitcast<f32>(_e3847)) * bitcast<f32>(_e3852))) - ((bitcast<f32>(_e3860) * bitcast<f32>(_e3864)) * bitcast<f32>(_e3869))) - ((bitcast<f32>(_e3877) * bitcast<f32>(_e3881)) * bitcast<f32>(_e3886)));
                let _e3891 = (_e3425 == 5u);
                if _e3891 {
                    d[_e3435] = bitcast<u32>(_e3889);
                    l[_e3438] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_5_ = select(0f, _e3797, !((_e3889 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_5_ = _e3797;
                }
                let _e3907 = ok_u002e_sroa_u002e_0_u002e_3_u002e_5_;
                if _e3891 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e3907;
                } else {
                    let _e3911 = d[(0u + 5u)];
                    l[(_e3441 + 5u)] = bitcast<u32>((_e3889 / bitcast<f32>(_e3911)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e3907;
                }
            }
            let _e3921 = ok_u002e_sroa_u002e_0_u002e_2_u002e_5_;
            out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e3921;
            let _e3924 = (_e3425 + 1u);
            if (_e3924 == 6u) {
                break;
            } else {
                ok_u002e_sroa_u002e_0_u002e_0_ = _e3921;
                sroa_u002e_0_u002e_0_ = _e3924;
                continue;
            }
        }
        let _e3930 = out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_;
        let _e3933 = d[0u];
        let _e3939 = l[(0u + 6u)];
        let _e3942 = ((_e3160 * bitcast<f32>(_e3939)) - bitcast<f32>(_e3166));
        let _e3947 = d[(0u + 1u)];
        let _e3953 = l[(0u + 12u)];
        let _e3961 = l[(0u + 13u)];
        let _e3964 = (((_e3160 * bitcast<f32>(_e3953)) - bitcast<f32>(_e3172)) - (bitcast<f32>(_e3961) * _e3942));
        let _e3969 = d[(0u + 2u)];
        let _e3975 = l[(0u + 18u)];
        let _e3983 = l[(0u + 19u)];
        let _e3991 = l[(0u + 20u)];
        let _e3994 = ((((_e3160 * bitcast<f32>(_e3975)) - bitcast<f32>(_e3178)) - (bitcast<f32>(_e3983) * _e3942)) - (bitcast<f32>(_e3991) * _e3964));
        let _e3999 = d[(0u + 3u)];
        let _e4006 = l[(0u + 24u)];
        let _e4014 = l[(0u + 25u)];
        let _e4022 = l[(0u + 26u)];
        let _e4030 = l[(0u + 27u)];
        let _e4033 = (((((_e3160 * bitcast<f32>(_e4006)) - bitcast<f32>(_e3184)) - (bitcast<f32>(_e4014) * _e3942)) - (bitcast<f32>(_e4022) * _e3964)) - (bitcast<f32>(_e4030) * _e3994));
        let _e4038 = d[(0u + 4u)];
        let _e4045 = l[(0u + 30u)];
        let _e4053 = l[(0u + 31u)];
        let _e4061 = l[(0u + 32u)];
        let _e4069 = l[(0u + 33u)];
        let _e4077 = l[(0u + 34u)];
        let _e4085 = d[(0u + 5u)];
        let _e4087 = (((((((_e3160 * bitcast<f32>(_e4045)) - bitcast<f32>(_e3190)) - (bitcast<f32>(_e4053) * _e3942)) - (bitcast<f32>(_e4061) * _e3964)) - (bitcast<f32>(_e4069) * _e3994)) - (bitcast<f32>(_e4077) * _e4033)) / bitcast<f32>(_e4085));
        let _e4092 = l[(0u + 34u)];
        let _e4095 = ((_e4033 / bitcast<f32>(_e4038)) - (bitcast<f32>(_e4092) * _e4087));
        let _e4100 = l[(0u + 27u)];
        let _e4108 = l[(0u + 33u)];
        let _e4111 = (((_e3994 / bitcast<f32>(_e3999)) - (bitcast<f32>(_e4100) * _e4095)) - (bitcast<f32>(_e4108) * _e4087));
        let _e4116 = l[(0u + 20u)];
        let _e4122 = l[(0u + 26u)];
        let _e4128 = l[(0u + 32u)];
        let _e4134 = l[(0u + 13u)];
        let _e4140 = l[(0u + 19u)];
        let _e4146 = l[(0u + 25u)];
        let _e4152 = l[(0u + 31u)];
        let _e4158 = l[(0u + 6u)];
        let _e4164 = l[(0u + 12u)];
        let _e4170 = l[(0u + 18u)];
        let _e4176 = l[(0u + 24u)];
        let _e4182 = l[(0u + 30u)];
        if (_e3930 > 0.5f) {
            let _e4194 = ((((_e3964 / bitcast<f32>(_e3969)) - (bitcast<f32>(_e4116) * _e4111)) - (bitcast<f32>(_e4122) * _e4095)) - (bitcast<f32>(_e4128) * _e4087));
            let _e4202 = (((((_e3942 / bitcast<f32>(_e3947)) - (bitcast<f32>(_e4134) * _e4194)) - (bitcast<f32>(_e4140) * _e4111)) - (bitcast<f32>(_e4146) * _e4095)) - (bitcast<f32>(_e4152) * _e4087));
            let _e4212 = ((((((-(_e3160) / bitcast<f32>(_e3933)) - (bitcast<f32>(_e4158) * _e4202)) - (bitcast<f32>(_e4164) * _e4194)) - (bitcast<f32>(_e4170) * _e4111)) - (bitcast<f32>(_e4176) * _e4095)) - (bitcast<f32>(_e4182) * _e4087));
            storage_0_2_[_e251] = _e4212;
            let _e4216 = (_e251 | 1u);
            storage_0_2_[_e4216] = _e4202;
            let _e4220 = (_e251 | 2u);
            storage_0_2_[_e4220] = _e4194;
            storage_0_2_[_e266] = _e4111;
            storage_0_2_[(_e251 | 5u)] = _e4095;
            storage_0_2_[(_e251 | 6u)] = _e4087;
            storage_0_3_[global_invocation_id.x] = 1f;
            let _e4238 = storage_0_6_[_e251];
            storage_0_6_[_e251] = (_e4212 + _e4238);
            let _e4244 = storage_0_6_[_e4216];
            storage_0_6_[_e4216] = (_e4202 + _e4244);
            let _e4250 = storage_0_6_[_e4220];
            storage_0_6_[_e4220] = (_e4194 + _e4250);
            let _e4256 = storage_0_6_[_e266];
            let _e4261 = storage_0_6_[(_e251 | 5u)];
            let _e4266 = storage_0_6_[(_e251 | 6u)];
            let _e4271 = storage_0_6_[(_e251 | 7u)];
            let _e4273 = length(vec3<f32>(_e4111, _e4095, _e4087));
            if (_e4273 < 0.000000001f) {
                q3_u002e_sroa_u002e_0_u002e_0_ = _e4256;
                q3_u002e_sroa_u002e_6_u002e_0_ = _e4261;
                q3_u002e_sroa_u002e_8_u002e_0_ = _e4266;
                q3_u002e_sroa_u002e_10_u002e_0_ = _e4271;
            } else {
                let _e4281 = (_e4273 * 0.5f);
                let _e4283 = (sin(_e4281) / _e4273);
                let _e4284 = cos(_e4281);
                let _e4285 = (_e4111 * _e4283);
                let _e4286 = (_e4095 * _e4283);
                let _e4287 = (_e4087 * _e4283);
                let _e4294 = ((((_e4284 * _e4256) + (_e4285 * _e4271)) + (_e4286 * _e4266)) - (_e4287 * _e4261));
                let _e4301 = ((_e4287 * _e4256) + ((_e4286 * _e4271) + ((_e4284 * _e4261) - (_e4285 * _e4266))));
                let _e4308 = ((_e4287 * _e4271) + (((_e4284 * _e4266) + (_e4285 * _e4261)) - (_e4286 * _e4256)));
                let _e4315 = ((((_e4284 * _e4271) - (_e4285 * _e4256)) - (_e4286 * _e4261)) - (_e4287 * _e4266));
                let _e4323 = sqrt((dot(vec2<f32>(_e4294, _e4294), vec2<f32>(_e4301, _e4301)) + dot(vec2<f32>(_e4308, _e4308), vec2<f32>(_e4315, _e4315))));
                if (_e4323 > 0.000000001f) {
                    q3_u002e_sroa_u002e_0_u002e_0_ = (_e4294 / _e4323);
                    q3_u002e_sroa_u002e_6_u002e_0_ = (_e4301 / _e4323);
                    q3_u002e_sroa_u002e_8_u002e_0_ = (_e4308 / _e4323);
                    q3_u002e_sroa_u002e_10_u002e_0_ = (_e4315 / _e4323);
                } else {
                    q3_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    q3_u002e_sroa_u002e_6_u002e_0_ = 0f;
                    q3_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    q3_u002e_sroa_u002e_10_u002e_0_ = 1f;
                }
            }
            let _e4343 = q3_u002e_sroa_u002e_0_u002e_0_;
            let _e4345 = q3_u002e_sroa_u002e_6_u002e_0_;
            let _e4347 = q3_u002e_sroa_u002e_8_u002e_0_;
            let _e4349 = q3_u002e_sroa_u002e_10_u002e_0_;
            storage_0_6_[_e266] = _e4343;
            storage_0_6_[(_e251 | 5u)] = _e4345;
            storage_0_6_[(_e251 | 6u)] = _e4347;
            storage_0_6_[(_e251 | 7u)] = _e4349;
        }
        if !((_e3930 <= 0.5f)) {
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
        let _e4397 = (global_invocation_id.x << 3u);
        storage_0_2_[_e4397] = 0f;
        storage_0_2_[(_e4397 | 1u)] = 0f;
        storage_0_2_[(_e4397 | 2u)] = 0f;
        storage_0_2_[(_e4397 | 4u)] = 0f;
        storage_0_2_[(_e4397 | 5u)] = 0f;
        storage_0_2_[(_e4397 | 6u)] = 0f;
        storage_0_3_[global_invocation_id.x] = 0f;
    }
    return;
}
