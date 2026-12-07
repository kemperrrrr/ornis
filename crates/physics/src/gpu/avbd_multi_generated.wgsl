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
    var my_world_u002e_sroa_u002e_0_u002e_0_: f32;
    var my_world_u002e_sroa_u002e_7_u002e_0_: f32;
    var my_world_u002e_sroa_u002e_10_u002e_0_: f32;
    var other_world_u002e_sroa_u002e_13_u002e_1_: f32;
    var other_world_u002e_sroa_u002e_9_u002e_1_: f32;
    var other_world_u002e_sroa_u002e_0_u002e_1_: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_: f32;
    var t1_u002e_sroa_u002e_5_u002e_0_: f32;
    var t1_u002e_sroa_u002e_9_u002e_0_: f32;
    var spin_b_u002e_sroa_u002e_5_u002e_5_: f32;
    var spin_b_u002e_sroa_u002e_7_u002e_5_: f32;
    var spin_b_u002e_sroa_u002e_0_u002e_5_: f32;
    var spin_a_u002e_sroa_u002e_0_u002e_5_: f32;
    var spin_a_u002e_sroa_u002e_5_u002e_5_: f32;
    var spin_a_u002e_sroa_u002e_7_u002e_5_: f32;
    var spin_b_u002e_sroa_u002e_0_u002e_5_1: f32;
    var spin_b_u002e_sroa_u002e_5_u002e_5_1: f32;
    var spin_b_u002e_sroa_u002e_7_u002e_5_1: f32;
    var spin_a_u002e_sroa_u002e_0_u002e_5_1: f32;
    var spin_a_u002e_sroa_u002e_5_u002e_5_1: f32;
    var spin_a_u002e_sroa_u002e_7_u002e_5_1: f32;
    var spin_b_u002e_sroa_u002e_0_u002e_5_2: f32;
    var spin_b_u002e_sroa_u002e_5_u002e_5_2: f32;
    var spin_b_u002e_sroa_u002e_7_u002e_5_2: f32;
    var spin_a_u002e_sroa_u002e_0_u002e_5_2: f32;
    var spin_a_u002e_sroa_u002e_5_u002e_5_2: f32;
    var spin_a_u002e_sroa_u002e_7_u002e_5_2: f32;
    var spin_b_u002e_sroa_u002e_0_u002e_5_3: f32;
    var spin_b_u002e_sroa_u002e_5_u002e_5_3: f32;
    var spin_b_u002e_sroa_u002e_7_u002e_5_3: f32;
    var spin_a_u002e_sroa_u002e_0_u002e_5_3: f32;
    var spin_a_u002e_sroa_u002e_5_u002e_5_3: f32;
    var spin_a_u002e_sroa_u002e_7_u002e_5_3: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_: f32;
    var spin_u002e_sroa_u002e_7_u002e_0_: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_1: f32;
    var other_q0_u002e_sroa_u002e_0_u002e_2_: f32;
    var other_q0_u002e_sroa_u002e_7_u002e_2_: f32;
    var other_q0_u002e_sroa_u002e_12_u002e_2_: f32;
    var other_q0_u002e_sroa_u002e_17_u002e_2_: f32;
    var q_a_u002e_sroa_u002e_0_u002e_0_: f32;
    var q_a_u002e_sroa_u002e_6_u002e_0_: f32;
    var q_a_u002e_sroa_u002e_7_u002e_0_: f32;
    var q_a_u002e_sroa_u002e_8_u002e_0_: f32;
    var q0_a_u002e_sroa_u002e_0_u002e_0_: f32;
    var q0_a_u002e_sroa_u002e_7_u002e_0_: f32;
    var q0_a_u002e_sroa_u002e_8_u002e_0_: f32;
    var q0_a_u002e_sroa_u002e_9_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_0_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_6_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_7_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_8_u002e_0_: f32;
    var other_pos0_u002e_sroa_u002e_11_u002e_0_: f32;
    var other_pos0_u002e_sroa_u002e_8_u002e_0_: f32;
    var other_pos0_u002e_sroa_u002e_0_u002e_0_: f32;
    var pos0_a_u002e_sroa_u002e_0_u002e_0_: f32;
    var pos0_a_u002e_sroa_u002e_7_u002e_0_: f32;
    var pos0_a_u002e_sroa_u002e_10_u002e_0_: f32;
    var point_index_u002e_sroa_u002e_0_: u32;
    var dv_u002e_sroa_u002e_8_u002e_0_: f32;
    var dv_u002e_sroa_u002e_5_u002e_0_: f32;
    var dv_u002e_sroa_u002e_0_u002e_0_: f32;
    var k_u002e_sroa_u002e_0_u002e_0_: f32;
    var row_index_u002e_sroa_u002e_0_: u32;
    var ok_u002e_sroa_u002e_0_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_1_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_2_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_4_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_5_: f32;
    var q8_u002e_sroa_u002e_0_u002e_0_: f32;
    var q8_u002e_sroa_u002e_6_u002e_0_: f32;
    var q8_u002e_sroa_u002e_8_u002e_0_: f32;
    var q8_u002e_sroa_u002e_10_u002e_0_: f32;
    var c0_u002e_sroa_u002e_0_u002e_0_u002e_in: f32;
    var x_u002e_sroa_u002e_0_u002e_0_: u32;
    var x_u002e_sroa_u002e_0_u002e_0_1: u32;
    var ok_u002e_sroa_u002e_0_u002e_0_: f32;
    var sroa_u002e_0_u002e_0_: u32;
    var x_u002e_sroa_u002e_0_u002e_0_2: u32;
    var x_u002e_sroa_u002e_0_u002e_0_3: u32;
    var x_u002e_sroa_u002e_0_u002e_0_4: u32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_1_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_2_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_4_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_5_: f32;
    var pair_index_u002e_sroa_u002e_0_: u32;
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
        let _e256 = (_e251 | 1u);
        let _e259 = storage_0_6_[_e256];
        let _e261 = (_e251 | 2u);
        let _e264 = storage_0_6_[_e261];
        let _e269 = storage_0_6_[(_e251 | 4u)];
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
        let _e545 = storage_0_0_[(_e22 + 13u)];
        let _e550 = storage_0_0_[(_e22 + 32u)];
        let _e555 = storage_0_0_[(_e22 + 33u)];
        let _e560 = storage_0_0_[(_e22 + 14u)];
        let _e565 = storage_0_0_[(_e22 + 15u)];
        let _e570 = storage_0_0_[(_e22 + 24u)];
        let _e575 = storage_0_0_[(_e22 + 25u)];
        let _e580 = storage_0_0_[(_e22 + 26u)];
        let _e585 = storage_0_0_[(_e22 + 28u)];
        let _e590 = storage_0_0_[(_e22 + 29u)];
        let _e595 = storage_0_0_[(_e22 + 30u)];
        let _e600 = storage_0_0_[(_e22 + 31u)];
        let _e602 = u32(_e545);
        let _e604 = u32(_e555);
        let _e606 = (_e560 > 0.5f);
        let _e609 = uniform_struct_0_4_.f1_;
        let _e612 = uniform_struct_0_4_.f2_;
        if (_e604 == 0u) {
        } else {
            pair_index_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e656 = pair_index_u002e_sroa_u002e_0_;
                let _e660 = (((_e656 + u32(_e550)) * 12u) + _e609);
                let _e663 = storage_0_7_[_e660];
                let _e664 = u32(_e663);
                let _e669 = storage_0_7_[(_e660 + 1u)];
                let _e670 = u32(_e669);
                let _e671 = (_e664 == global_invocation_id.x);
                if (_e671 | (_e670 == global_invocation_id.x)) {
                    let _e678 = storage_0_7_[(_e660 + 2u)];
                    let _e683 = storage_0_7_[(_e660 + 3u)];
                    let _e688 = storage_0_7_[(_e660 + 4u)];
                    let _e693 = storage_0_7_[(_e660 + 5u)];
                    let _e698 = storage_0_7_[(_e660 + 6u)];
                    let _e703 = storage_0_7_[(_e660 + 7u)];
                    let _e708 = storage_0_7_[(_e660 + 8u)];
                    let _e713 = storage_0_7_[(_e660 + 9u)];
                    let _e714 = select(_e664, _e670, _e671);
                    let _e716 = (_e714 << 3u);
                    let _e719 = storage_0_6_[_e716];
                    let _e724 = storage_0_6_[(_e716 | 1u)];
                    let _e729 = storage_0_6_[(_e716 | 2u)];
                    let _e734 = storage_0_6_[(_e716 | 4u)];
                    let _e739 = storage_0_6_[(_e716 | 5u)];
                    let _e744 = storage_0_6_[(_e716 | 6u)];
                    let _e749 = storage_0_6_[(_e716 | 7u)];
                    let _e751 = (_e714 * 36u);
                    let _e756 = storage_0_0_[(_e751 + 24u)];
                    let _e761 = storage_0_0_[(_e751 + 25u)];
                    let _e766 = storage_0_0_[(_e751 + 26u)];
                    let _e771 = storage_0_0_[(_e751 + 28u)];
                    let _e776 = storage_0_0_[(_e751 + 29u)];
                    let _e781 = storage_0_0_[(_e751 + 30u)];
                    let _e786 = storage_0_0_[(_e751 + 31u)];
                    let _e789 = select(-1f, 1f, _e671);
                    let _e791 = u32(_e713);
                    let _e792 = select(_e264, _e729, _e671);
                    let _e793 = select(_e259, _e724, _e671);
                    let _e794 = select(_e254, _e719, _e671);
                    let _e795 = select(_e719, _e254, _e671);
                    let _e796 = select(_e724, _e259, _e671);
                    let _e797 = select(_e729, _e264, _e671);
                    if _e671 {
                        other_q0_u002e_sroa_u002e_0_u002e_2_ = _e771;
                        other_q0_u002e_sroa_u002e_7_u002e_2_ = _e776;
                        other_q0_u002e_sroa_u002e_12_u002e_2_ = _e781;
                        other_q0_u002e_sroa_u002e_17_u002e_2_ = _e786;
                        q_a_u002e_sroa_u002e_0_u002e_0_ = _e269;
                        q_a_u002e_sroa_u002e_6_u002e_0_ = _e274;
                        q_a_u002e_sroa_u002e_7_u002e_0_ = _e279;
                        q_a_u002e_sroa_u002e_8_u002e_0_ = _e284;
                        q0_a_u002e_sroa_u002e_0_u002e_0_ = _e585;
                        q0_a_u002e_sroa_u002e_7_u002e_0_ = _e590;
                        q0_a_u002e_sroa_u002e_8_u002e_0_ = _e595;
                        q0_a_u002e_sroa_u002e_9_u002e_0_ = _e600;
                        q_b_u002e_sroa_u002e_0_u002e_0_ = _e734;
                        q_b_u002e_sroa_u002e_6_u002e_0_ = _e739;
                        q_b_u002e_sroa_u002e_7_u002e_0_ = _e744;
                        q_b_u002e_sroa_u002e_8_u002e_0_ = _e749;
                        other_pos0_u002e_sroa_u002e_11_u002e_0_ = _e766;
                        other_pos0_u002e_sroa_u002e_8_u002e_0_ = _e761;
                        other_pos0_u002e_sroa_u002e_0_u002e_0_ = _e756;
                        pos0_a_u002e_sroa_u002e_0_u002e_0_ = _e570;
                        pos0_a_u002e_sroa_u002e_7_u002e_0_ = _e575;
                        pos0_a_u002e_sroa_u002e_10_u002e_0_ = _e580;
                    } else {
                        other_q0_u002e_sroa_u002e_0_u002e_2_ = _e585;
                        other_q0_u002e_sroa_u002e_7_u002e_2_ = _e590;
                        other_q0_u002e_sroa_u002e_12_u002e_2_ = _e595;
                        other_q0_u002e_sroa_u002e_17_u002e_2_ = _e600;
                        q_a_u002e_sroa_u002e_0_u002e_0_ = _e734;
                        q_a_u002e_sroa_u002e_6_u002e_0_ = _e739;
                        q_a_u002e_sroa_u002e_7_u002e_0_ = _e744;
                        q_a_u002e_sroa_u002e_8_u002e_0_ = _e749;
                        q0_a_u002e_sroa_u002e_0_u002e_0_ = _e771;
                        q0_a_u002e_sroa_u002e_7_u002e_0_ = _e776;
                        q0_a_u002e_sroa_u002e_8_u002e_0_ = _e781;
                        q0_a_u002e_sroa_u002e_9_u002e_0_ = _e786;
                        q_b_u002e_sroa_u002e_0_u002e_0_ = _e269;
                        q_b_u002e_sroa_u002e_6_u002e_0_ = _e274;
                        q_b_u002e_sroa_u002e_7_u002e_0_ = _e279;
                        q_b_u002e_sroa_u002e_8_u002e_0_ = _e284;
                        other_pos0_u002e_sroa_u002e_11_u002e_0_ = _e580;
                        other_pos0_u002e_sroa_u002e_8_u002e_0_ = _e575;
                        other_pos0_u002e_sroa_u002e_0_u002e_0_ = _e570;
                        pos0_a_u002e_sroa_u002e_0_u002e_0_ = _e756;
                        pos0_a_u002e_sroa_u002e_7_u002e_0_ = _e761;
                        pos0_a_u002e_sroa_u002e_10_u002e_0_ = _e766;
                    }
                    let _e843 = other_q0_u002e_sroa_u002e_0_u002e_2_;
                    let _e845 = other_q0_u002e_sroa_u002e_7_u002e_2_;
                    let _e847 = other_q0_u002e_sroa_u002e_12_u002e_2_;
                    let _e849 = other_q0_u002e_sroa_u002e_17_u002e_2_;
                    let _e851 = q_a_u002e_sroa_u002e_0_u002e_0_;
                    let _e853 = q_a_u002e_sroa_u002e_6_u002e_0_;
                    let _e855 = q_a_u002e_sroa_u002e_7_u002e_0_;
                    let _e857 = q_a_u002e_sroa_u002e_8_u002e_0_;
                    let _e859 = q0_a_u002e_sroa_u002e_0_u002e_0_;
                    let _e861 = q0_a_u002e_sroa_u002e_7_u002e_0_;
                    let _e863 = q0_a_u002e_sroa_u002e_8_u002e_0_;
                    let _e865 = q0_a_u002e_sroa_u002e_9_u002e_0_;
                    let _e867 = q_b_u002e_sroa_u002e_0_u002e_0_;
                    let _e869 = q_b_u002e_sroa_u002e_6_u002e_0_;
                    let _e871 = q_b_u002e_sroa_u002e_7_u002e_0_;
                    let _e873 = q_b_u002e_sroa_u002e_8_u002e_0_;
                    let _e875 = other_pos0_u002e_sroa_u002e_11_u002e_0_;
                    let _e877 = other_pos0_u002e_sroa_u002e_8_u002e_0_;
                    let _e879 = other_pos0_u002e_sroa_u002e_0_u002e_0_;
                    let _e881 = pos0_a_u002e_sroa_u002e_0_u002e_0_;
                    let _e883 = pos0_a_u002e_sroa_u002e_7_u002e_0_;
                    let _e885 = pos0_a_u002e_sroa_u002e_10_u002e_0_;
                    if (_e791 == 0u) {
                    } else {
                        let _e895 = (_e714 == _e664);
                        let _e898 = select(1f, -1f, _e671);
                        let _e912 = ((_e855 * _e861) + (((_e851 * _e865) - (_e857 * _e859)) - (_e853 * _e863)));
                        let _e919 = ((((_e851 * _e863) - (_e857 * _e861)) + (_e853 * _e865)) - (_e855 * _e859));
                        let _e926 = ((_e855 * _e865) + ((_e853 * _e859) + ((_e851 * -(_e861)) - (_e857 * _e863))));
                        let _e935 = (((_e855 * _e863) + ((_e853 * _e861) + ((_e851 * _e859) + (_e857 * _e865)))) < 0f);
                        let _e939 = select(_e926, -(_e926), _e935);
                        let _e940 = select(_e919, -(_e919), _e935);
                        let _e941 = select(_e912, -(_e912), _e935);
                        let _e942 = (_e795 - _e881);
                        let _e943 = (_e796 - _e883);
                        let _e944 = (_e797 - _e885);
                        let _e945 = (_e794 - _e879);
                        let _e946 = (_e793 - _e877);
                        let _e947 = (_e792 - _e875);
                        let _e952 = (_e789 * _e678);
                        let _e953 = (_e789 * _e683);
                        let _e954 = (_e789 * _e688);
                        let _e962 = ((_e855 * _e861) + (((_e851 * _e865) - (_e857 * _e859)) - (_e853 * _e863)));
                        let _e969 = ((((_e851 * _e863) - (_e857 * _e861)) + (_e853 * _e865)) - (_e855 * _e859));
                        let _e976 = ((_e855 * _e865) + ((_e853 * _e859) + ((_e851 * -(_e861)) - (_e857 * _e863))));
                        let _e985 = (((_e855 * _e863) + ((_e853 * _e861) + ((_e851 * _e859) + (_e857 * _e865)))) < 0f);
                        let _e989 = select(_e976, -(_e976), _e985);
                        let _e990 = select(_e969, -(_e969), _e985);
                        let _e991 = select(_e962, -(_e962), _e985);
                        let _e1007 = (_e789 * _e678);
                        let _e1008 = (_e789 * _e683);
                        let _e1009 = (_e789 * _e688);
                        let _e1017 = ((_e871 * _e845) + (((_e867 * _e849) - (_e873 * _e843)) - (_e869 * _e847)));
                        let _e1024 = ((((_e867 * _e847) - (_e873 * _e845)) + (_e869 * _e849)) - (_e871 * _e843));
                        let _e1031 = ((_e871 * _e849) + ((_e869 * _e843) + ((_e867 * -(_e845)) - (_e873 * _e847))));
                        let _e1040 = (((_e871 * _e847) + ((_e869 * _e845) + ((_e867 * _e843) + (_e873 * _e849)))) < 0f);
                        let _e1044 = select(_e1031, -(_e1031), _e1040);
                        let _e1045 = select(_e1024, -(_e1024), _e1040);
                        let _e1046 = select(_e1017, -(_e1017), _e1040);
                        let _e1054 = ((_e871 * _e845) + (((_e867 * _e849) - (_e873 * _e843)) - (_e869 * _e847)));
                        let _e1061 = ((((_e867 * _e847) - (_e873 * _e845)) + (_e869 * _e849)) - (_e871 * _e843));
                        let _e1068 = ((_e871 * _e849) + ((_e869 * _e843) + ((_e867 * -(_e845)) - (_e873 * _e847))));
                        let _e1077 = (((_e871 * _e847) + ((_e869 * _e845) + ((_e867 * _e843) + (_e873 * _e849)))) < 0f);
                        let _e1081 = select(_e1068, -(_e1068), _e1077);
                        let _e1082 = select(_e1061, -(_e1061), _e1077);
                        let _e1083 = select(_e1054, -(_e1054), _e1077);
                        point_index_u002e_sroa_u002e_0_ = 0u;
                        loop {
                            let _e1087 = point_index_u002e_sroa_u002e_0_;
                            let _e1091 = (((_e1087 + u32(_e708)) << 4u) + _e612);
                            let _e1094 = storage_0_7_[_e1091];
                            let _e1099 = storage_0_7_[(_e1091 + 1u)];
                            let _e1104 = storage_0_7_[(_e1091 + 2u)];
                            let _e1109 = storage_0_7_[(_e1091 + 3u)];
                            let _e1114 = storage_0_7_[(_e1091 + 4u)];
                            let _e1119 = storage_0_7_[(_e1091 + 5u)];
                            let _e1124 = storage_0_7_[(_e1091 + 6u)];
                            let _e1129 = storage_0_7_[(_e1091 + 7u)];
                            let _e1134 = storage_0_7_[(_e1091 + 8u)];
                            let _e1139 = storage_0_7_[(_e1091 + 9u)];
                            let _e1144 = storage_0_7_[(_e1091 + 10u)];
                            let _e1149 = storage_0_7_[(_e1091 + 11u)];
                            let _e1155 = select(_e1119, _e1104, _e671);
                            let _e1156 = select(_e1114, _e1099, _e671);
                            let _e1157 = select(_e1109, _e1094, _e671);
                            let _e1160 = storage_0_0_[(_e751 + 14u)];
                            let _e1162 = (_e1160 > 0.5f);
                            let _e1165 = storage_0_0_[(_e751 + 15u)];
                            if _e1162 {
                                other_world_u002e_sroa_u002e_13_u002e_1_ = (_e789 * (_e688 * _e1165));
                                other_world_u002e_sroa_u002e_9_u002e_1_ = (_e789 * (_e683 * _e1165));
                                other_world_u002e_sroa_u002e_0_u002e_1_ = (_e789 * (_e678 * _e1165));
                            } else {
                                let _e1175 = select(_e1109, _e1094, _e895);
                                let _e1176 = select(_e1114, _e1099, _e895);
                                let _e1177 = select(_e1119, _e1104, _e895);
                                let _e1182 = ((_e1175 * _e749) + ((_e1177 * _e739) - (_e1176 * _e744)));
                                let _e1187 = ((_e1176 * _e749) + ((_e1175 * _e744) - (_e1177 * _e734)));
                                let _e1192 = ((_e1177 * _e749) + ((_e1176 * _e734) - (_e1175 * _e739)));
                                other_world_u002e_sroa_u002e_13_u002e_1_ = (_e1177 + (((_e734 * _e1187) - (_e739 * _e1182)) * 2f));
                                other_world_u002e_sroa_u002e_9_u002e_1_ = (_e1176 + (((_e744 * _e1182) - (_e734 * _e1192)) * 2f));
                                other_world_u002e_sroa_u002e_0_u002e_1_ = (_e1175 + (((_e739 * _e1192) - (_e744 * _e1187)) * 2f));
                            }
                            let _e1215 = other_world_u002e_sroa_u002e_13_u002e_1_;
                            let _e1217 = other_world_u002e_sroa_u002e_9_u002e_1_;
                            let _e1219 = other_world_u002e_sroa_u002e_0_u002e_1_;
                            if _e606 {
                                my_world_u002e_sroa_u002e_0_u002e_0_ = (_e898 * (_e565 * _e678));
                                my_world_u002e_sroa_u002e_7_u002e_0_ = (_e898 * (_e565 * _e683));
                                my_world_u002e_sroa_u002e_10_u002e_0_ = (_e898 * (_e565 * _e688));
                            } else {
                                let _e1227 = ((_e1157 * _e284) + ((_e1155 * _e274) - (_e1156 * _e279)));
                                let _e1232 = ((_e1156 * _e284) + ((_e1157 * _e279) - (_e1155 * _e269)));
                                let _e1237 = ((_e1155 * _e284) + ((_e1156 * _e269) - (_e1157 * _e274)));
                                my_world_u002e_sroa_u002e_0_u002e_0_ = (_e1157 + (((_e274 * _e1237) - (_e279 * _e1232)) * 2f));
                                my_world_u002e_sroa_u002e_7_u002e_0_ = (_e1156 + (((_e279 * _e1227) - (_e269 * _e1237)) * 2f));
                                my_world_u002e_sroa_u002e_10_u002e_0_ = (_e1155 + (((_e269 * _e1232) - (_e274 * _e1227)) * 2f));
                            }
                            let _e1260 = my_world_u002e_sroa_u002e_0_u002e_0_;
                            let _e1262 = my_world_u002e_sroa_u002e_7_u002e_0_;
                            let _e1264 = my_world_u002e_sroa_u002e_10_u002e_0_;
                            let _e1265 = select(_e1264, _e1215, _e671);
                            let _e1266 = select(_e1262, _e1217, _e671);
                            let _e1267 = select(_e1260, _e1219, _e671);
                            let _e1268 = select(_e1219, _e1260, _e671);
                            let _e1269 = select(_e1217, _e1262, _e671);
                            let _e1270 = select(_e1215, _e1264, _e671);
                            if !((_e703 <= 0f)) {
                                let _e1272 = length(vec3<f32>(_e991, _e990, _e989));
                                if (_e1272 < 0.000000001f) {
                                    spin_a_u002e_sroa_u002e_0_u002e_5_ = 0f;
                                    spin_a_u002e_sroa_u002e_5_u002e_5_ = 0f;
                                    spin_a_u002e_sroa_u002e_7_u002e_5_ = 0f;
                                } else {
                                    let _e1289 = ((1.5707964f - acos(select(_e1272, 1f, (_e1272 > 1f)))) * 2f);
                                    spin_a_u002e_sroa_u002e_0_u002e_5_ = ((_e991 * _e1289) / _e1272);
                                    spin_a_u002e_sroa_u002e_5_u002e_5_ = ((_e990 * _e1289) / _e1272);
                                    spin_a_u002e_sroa_u002e_7_u002e_5_ = ((_e989 * _e1289) / _e1272);
                                }
                                let _e1300 = spin_a_u002e_sroa_u002e_0_u002e_5_;
                                let _e1302 = spin_a_u002e_sroa_u002e_5_u002e_5_;
                                let _e1304 = spin_a_u002e_sroa_u002e_7_u002e_5_;
                                let _e1306 = length(vec3<f32>(_e1083, _e1082, _e1081));
                                if (_e1306 < 0.000000001f) {
                                    spin_b_u002e_sroa_u002e_5_u002e_5_ = 0f;
                                    spin_b_u002e_sroa_u002e_7_u002e_5_ = 0f;
                                    spin_b_u002e_sroa_u002e_0_u002e_5_ = 0f;
                                } else {
                                    let _e1323 = ((1.5707964f - acos(select(_e1306, 1f, (_e1306 > 1f)))) * 2f);
                                    spin_b_u002e_sroa_u002e_5_u002e_5_ = ((_e1082 * _e1323) / _e1306);
                                    spin_b_u002e_sroa_u002e_7_u002e_5_ = ((_e1081 * _e1323) / _e1306);
                                    spin_b_u002e_sroa_u002e_0_u002e_5_ = ((_e1083 * _e1323) / _e1306);
                                }
                                let _e1334 = spin_b_u002e_sroa_u002e_5_u002e_5_;
                                let _e1336 = spin_b_u002e_sroa_u002e_7_u002e_5_;
                                let _e1338 = spin_b_u002e_sroa_u002e_0_u002e_5_;
                                let _e1359 = dot(vec3<f32>(((_e688 * _e1269) - (_e683 * _e1270)), ((_e678 * _e1270) - (_e688 * _e1268)), ((_e683 * _e1268) - (_e678 * _e1269))), vec3<f32>(_e1300, _e1302, _e1304));
                                let _e1362 = dot(vec3<f32>(((_e688 * _e1266) - (_e683 * _e1265)), ((_e678 * _e1265) - (_e688 * _e1267)), ((_e683 * _e1267) - (_e678 * _e1266))), vec3<f32>(_e1338, _e1334, _e1336));
                                let _e1382 = (dot(vec3<f32>(_e678, _e683, _e688), vec3<f32>((((_e795 - _e881) + (_e678 * _e1359)) - ((_e794 - _e879) + (_e678 * _e1362))), (((_e796 - _e883) + (_e683 * _e1359)) - ((_e793 - _e877) + (_e683 * _e1362))), (((_e797 - _e885) + (_e688 * _e1359)) - ((_e792 - _e875) + (_e688 * _e1362))))) + 0f);
                                let _e1385 = storage_0_0_[(_e751 + 4u)];
                                let _e1388 = storage_0_0_[(_e751 + 5u)];
                                let _e1391 = storage_0_0_[(_e751 + 6u)];
                                let _e1394 = storage_0_0_[(_e22 + 4u)];
                                let _e1397 = storage_0_0_[(_e22 + 5u)];
                                let _e1400 = storage_0_0_[(_e22 + 6u)];
                                if _e671 {
                                    dv_u002e_sroa_u002e_8_u002e_0_ = (_e1391 - _e1400);
                                    dv_u002e_sroa_u002e_5_u002e_0_ = (_e1388 - _e1397);
                                    dv_u002e_sroa_u002e_0_u002e_0_ = (_e1385 - _e1394);
                                } else {
                                    dv_u002e_sroa_u002e_8_u002e_0_ = (_e1400 - _e1391);
                                    dv_u002e_sroa_u002e_5_u002e_0_ = (_e1397 - _e1388);
                                    dv_u002e_sroa_u002e_0_u002e_0_ = (_e1394 - _e1385);
                                }
                                let _e1414 = dv_u002e_sroa_u002e_8_u002e_0_;
                                let _e1416 = dv_u002e_sroa_u002e_5_u002e_0_;
                                let _e1418 = dv_u002e_sroa_u002e_0_u002e_0_;
                                let _e1421 = dot(vec3<f32>(_e1418, _e1416, _e1414), vec3<f32>(_e678, _e683, _e688));
                                if (_e703 > (_e33 * select(0f, _e1421, (_e1421 > 0f)))) {
                                } else {
                                    if !((abs(_e1382) >= 0.0000001f)) {
                                    } else {
                                        let _e1434 = storage_0_0_[_e35];
                                        let _e1437 = storage_0_0_[(_e751 | 3u)];
                                        let _e1438 = (_e1434 + _e1437);
                                        let _e1444 = select(0f, (1f / _e1438), (_e1438 > 0.000000001f));
                                        if (_e1444 > 0f) {
                                            let _e1450 = (((_e1444 * 2f) / _e446) / f32(_e791));
                                            let _e1454 = select(_e1450, 10000000000f, (_e1450 > 10000000000f));
                                            let _e1455 = (_e1382 * _e1454);
                                            let _e1459 = select(_e1455, 0f, (_e1455 > 0f));
                                            na[0u] = bitcast<u32>(_e1007);
                                            na[(0u + 1u)] = bitcast<u32>(_e1008);
                                            na[(0u + 2u)] = bitcast<u32>(_e1009);
                                            let _e1471 = ((_e1009 * _e1262) - (_e1008 * _e1264));
                                            let _e1474 = ((_e1007 * _e1264) - (_e1009 * _e1260));
                                            let _e1477 = ((_e1008 * _e1260) - (_e1007 * _e1262));
                                            ta[0u] = bitcast<u32>(_e1471);
                                            ta[(0u + 1u)] = bitcast<u32>(_e1474);
                                            ta[(0u + 2u)] = bitcast<u32>(_e1477);
                                            x_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                                            loop {
                                                let _e1490 = x_u002e_sroa_u002e_0_u002e_0_2;
                                                let _e1494 = ta[(0u + _e1490)];
                                                let _e1496 = (_e1454 * bitcast<f32>(_e1494));
                                                let _e1501 = (0u + ((_e1490 * 24u) / 4u));
                                                let _e1503 = (_e1501 + 18u);
                                                let _e1507 = na[(0u + _e1490)];
                                                let _e1509 = (_e1454 * bitcast<f32>(_e1507));
                                                let _e1514 = (0u + ((_e1490 * 24u) / 4u));
                                                let _e1517 = h[_e1514];
                                                h[_e1514] = bitcast<u32>(((_e1509 * _e1007) + bitcast<f32>(_e1517)));
                                                let _e1525 = (_e1501 + 21u);
                                                let _e1528 = h[_e1525];
                                                h[_e1525] = bitcast<u32>(((_e1496 * _e1471) + bitcast<f32>(_e1528)));
                                                let _e1536 = (_e1514 + 3u);
                                                let _e1539 = h[_e1536];
                                                h[_e1536] = bitcast<u32>(((_e1509 * _e1471) + bitcast<f32>(_e1539)));
                                                let _e1548 = h[_e1503];
                                                h[_e1503] = bitcast<u32>(((_e1007 * _e1496) + bitcast<f32>(_e1548)));
                                                let _e1556 = (_e1514 + 1u);
                                                let _e1559 = h[_e1556];
                                                h[_e1556] = bitcast<u32>(((_e1509 * _e1008) + bitcast<f32>(_e1559)));
                                                let _e1567 = (_e1501 + 22u);
                                                let _e1570 = h[_e1567];
                                                h[_e1567] = bitcast<u32>(((_e1496 * _e1474) + bitcast<f32>(_e1570)));
                                                let _e1578 = (_e1514 + 4u);
                                                let _e1581 = h[_e1578];
                                                h[_e1578] = bitcast<u32>(((_e1509 * _e1474) + bitcast<f32>(_e1581)));
                                                let _e1589 = (_e1501 + 19u);
                                                let _e1592 = h[_e1589];
                                                h[_e1589] = bitcast<u32>(((_e1008 * _e1496) + bitcast<f32>(_e1592)));
                                                let _e1600 = (_e1514 + 2u);
                                                let _e1603 = h[_e1600];
                                                h[_e1600] = bitcast<u32>(((_e1509 * _e1009) + bitcast<f32>(_e1603)));
                                                let _e1611 = (_e1501 + 23u);
                                                let _e1614 = h[_e1611];
                                                h[_e1611] = bitcast<u32>(((_e1496 * _e1477) + bitcast<f32>(_e1614)));
                                                let _e1622 = (_e1514 + 5u);
                                                let _e1625 = h[_e1622];
                                                h[_e1622] = bitcast<u32>(((_e1509 * _e1477) + bitcast<f32>(_e1625)));
                                                let _e1633 = (_e1501 + 20u);
                                                let _e1636 = h[_e1633];
                                                h[_e1633] = bitcast<u32>(((_e1009 * _e1496) + bitcast<f32>(_e1636)));
                                                let _e1646 = na[(0u + _e1490)];
                                                let _e1649 = (0u + _e1490);
                                                let _e1652 = b[_e1649];
                                                b[_e1649] = bitcast<u32>((bitcast<f32>(_e1652) + (_e1459 * bitcast<f32>(_e1646))));
                                                let _e1661 = ta[(0u + _e1490)];
                                                let _e1665 = (_e1649 + 3u);
                                                let _e1668 = b[_e1665];
                                                b[_e1665] = bitcast<u32>((bitcast<f32>(_e1668) + (_e1459 * bitcast<f32>(_e1661))));
                                                let _e1675 = (_e1490 + 1u);
                                                if (_e1675 == 3u) {
                                                    break;
                                                } else {
                                                    x_u002e_sroa_u002e_0_u002e_0_2 = _e1675;
                                                    continue;
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                if (_e606 | _e1162) {
                                    c0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e703;
                                } else {
                                    let _e1685 = ((_e865 * _e1094) + ((_e861 * _e1104) - (_e863 * _e1099)));
                                    let _e1690 = ((_e865 * _e1099) + ((_e863 * _e1094) - (_e859 * _e1104)));
                                    let _e1695 = (((_e859 * _e1099) - (_e861 * _e1094)) + (_e865 * _e1104));
                                    let _e1718 = (((_e1119 * _e845) - (_e1114 * _e847)) + (_e1109 * _e849));
                                    let _e1723 = (((_e1109 * _e847) - (_e1119 * _e843)) + (_e1114 * _e849));
                                    let _e1728 = (((_e1114 * _e843) - (_e1109 * _e845)) + (_e1119 * _e849));
                                    c0_u002e_sroa_u002e_0_u002e_0_u002e_in = dot(vec3<f32>(_e678, _e683, _e688), vec3<f32>((((_e881 + (_e1094 + (((_e861 * _e1695) - (_e863 * _e1690)) * 2f))) - _e879) - (_e1109 + (((_e845 * _e1728) - (_e847 * _e1723)) * 2f))), (((_e883 + (_e1099 + (((_e863 * _e1685) - (_e859 * _e1695)) * 2f))) - _e877) - (_e1114 + (((_e847 * _e1718) - (_e843 * _e1728)) * 2f))), (((_e885 + (_e1104 + (((_e859 * _e1690) - (_e861 * _e1685)) * 2f))) - _e875) - (_e1119 + (((_e843 * _e1723) - (_e845 * _e1718)) * 2f)))));
                                }
                                let _e1761 = c0_u002e_sroa_u002e_0_u002e_0_u002e_in;
                                let _e1765 = length(vec3<f32>(_e941, _e940, _e939));
                                if (_e1765 < 0.000000001f) {
                                    spin_a_u002e_sroa_u002e_0_u002e_5_1 = 0f;
                                    spin_a_u002e_sroa_u002e_5_u002e_5_1 = 0f;
                                    spin_a_u002e_sroa_u002e_7_u002e_5_1 = 0f;
                                } else {
                                    let _e1782 = ((1.5707964f - acos(select(_e1765, 1f, (_e1765 > 1f)))) * 2f);
                                    spin_a_u002e_sroa_u002e_0_u002e_5_1 = ((_e941 * _e1782) / _e1765);
                                    spin_a_u002e_sroa_u002e_5_u002e_5_1 = ((_e940 * _e1782) / _e1765);
                                    spin_a_u002e_sroa_u002e_7_u002e_5_1 = ((_e939 * _e1782) / _e1765);
                                }
                                let _e1793 = spin_a_u002e_sroa_u002e_0_u002e_5_1;
                                let _e1795 = spin_a_u002e_sroa_u002e_5_u002e_5_1;
                                let _e1797 = spin_a_u002e_sroa_u002e_7_u002e_5_1;
                                let _e1799 = length(vec3<f32>(_e1046, _e1045, _e1044));
                                if (_e1799 < 0.000000001f) {
                                    spin_b_u002e_sroa_u002e_0_u002e_5_1 = 0f;
                                    spin_b_u002e_sroa_u002e_5_u002e_5_1 = 0f;
                                    spin_b_u002e_sroa_u002e_7_u002e_5_1 = 0f;
                                } else {
                                    let _e1816 = ((1.5707964f - acos(select(_e1799, 1f, (_e1799 > 1f)))) * 2f);
                                    spin_b_u002e_sroa_u002e_0_u002e_5_1 = ((_e1046 * _e1816) / _e1799);
                                    spin_b_u002e_sroa_u002e_5_u002e_5_1 = ((_e1045 * _e1816) / _e1799);
                                    spin_b_u002e_sroa_u002e_7_u002e_5_1 = ((_e1044 * _e1816) / _e1799);
                                }
                                let _e1827 = spin_b_u002e_sroa_u002e_0_u002e_5_1;
                                let _e1829 = spin_b_u002e_sroa_u002e_5_u002e_5_1;
                                let _e1831 = spin_b_u002e_sroa_u002e_7_u002e_5_1;
                                let _e1852 = dot(vec3<f32>(((_e688 * _e1269) - (_e683 * _e1270)), ((_e678 * _e1270) - (_e688 * _e1268)), ((_e683 * _e1268) - (_e678 * _e1269))), vec3<f32>(_e1793, _e1795, _e1797));
                                let _e1855 = dot(vec3<f32>(((_e688 * _e1266) - (_e683 * _e1265)), ((_e678 * _e1265) - (_e688 * _e1267)), ((_e683 * _e1267) - (_e678 * _e1266))), vec3<f32>(_e1827, _e1829, _e1831));
                                let _e1876 = (((_e1761 + 0.01f) * 0.00999999f) + dot(vec3<f32>(_e678, _e683, _e688), vec3<f32>(((_e942 + (_e678 * _e1852)) - (_e945 + (_e678 * _e1855))), ((_e943 + (_e683 * _e1852)) - (_e946 + (_e683 * _e1855))), ((_e944 + (_e688 * _e1852)) - (_e947 + (_e688 * _e1855))))));
                                let _e1879 = (abs(_e678) < 0.9f);
                                let _e1882 = select(1f, 0f, _e1879);
                                let _e1885 = select(0f, 1f, _e1879);
                                let _e1887 = ((_e683 * 0f) - (_e688 * _e1882));
                                let _e1889 = ((_e688 * _e1885) - (_e678 * 0f));
                                let _e1892 = ((_e678 * _e1882) - (_e683 * _e1885));
                                let _e1894 = length(vec3<f32>(_e1887, _e1889, _e1892));
                                if (_e1894 > 0.000000001f) {
                                    t1_u002e_sroa_u002e_0_u002e_0_ = (_e1887 / _e1894);
                                    t1_u002e_sroa_u002e_5_u002e_0_ = (_e1889 / _e1894);
                                    t1_u002e_sroa_u002e_9_u002e_0_ = (_e1892 / _e1894);
                                } else {
                                    t1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                    t1_u002e_sroa_u002e_5_u002e_0_ = 0f;
                                    t1_u002e_sroa_u002e_9_u002e_0_ = 1f;
                                }
                                let _e1910 = t1_u002e_sroa_u002e_0_u002e_0_;
                                let _e1912 = t1_u002e_sroa_u002e_5_u002e_0_;
                                let _e1914 = t1_u002e_sroa_u002e_9_u002e_0_;
                                let _e1917 = ((_e688 * _e1912) - (_e683 * _e1914));
                                let _e1920 = ((_e678 * _e1914) - (_e688 * _e1910));
                                let _e1923 = ((_e683 * _e1910) - (_e678 * _e1912));
                                let _e1937 = (dot(vec3<f32>(((_e795 + _e1268) - (_e794 + _e1267)), ((_e796 + _e1269) - (_e793 + _e1266)), ((_e797 + _e1270) - (_e792 + _e1265))), vec3<f32>(_e678, _e683, _e688)) * 0.5f);
                                let _e1938 = (_e678 * _e1937);
                                let _e1939 = (_e1268 - _e1938);
                                let _e1940 = (_e683 * _e1937);
                                let _e1941 = (_e1269 - _e1940);
                                let _e1942 = (_e688 * _e1937);
                                let _e1943 = (_e1270 - _e1942);
                                let _e1944 = (_e1267 + _e1938);
                                let _e1945 = (_e1266 + _e1940);
                                let _e1946 = (_e1265 + _e1942);
                                let _e1947 = select(_e1944, _e1939, _e671);
                                let _e1948 = select(_e1945, _e1941, _e671);
                                let _e1949 = select(_e1946, _e1943, _e671);
                                let _e1951 = length(vec3<f32>(_e941, _e940, _e939));
                                if (_e1951 < 0.000000001f) {
                                    spin_a_u002e_sroa_u002e_0_u002e_5_2 = 0f;
                                    spin_a_u002e_sroa_u002e_5_u002e_5_2 = 0f;
                                    spin_a_u002e_sroa_u002e_7_u002e_5_2 = 0f;
                                } else {
                                    let _e1968 = ((1.5707964f - acos(select(_e1951, 1f, (_e1951 > 1f)))) * 2f);
                                    spin_a_u002e_sroa_u002e_0_u002e_5_2 = ((_e941 * _e1968) / _e1951);
                                    spin_a_u002e_sroa_u002e_5_u002e_5_2 = ((_e940 * _e1968) / _e1951);
                                    spin_a_u002e_sroa_u002e_7_u002e_5_2 = ((_e939 * _e1968) / _e1951);
                                }
                                let _e1979 = spin_a_u002e_sroa_u002e_0_u002e_5_2;
                                let _e1981 = spin_a_u002e_sroa_u002e_5_u002e_5_2;
                                let _e1983 = spin_a_u002e_sroa_u002e_7_u002e_5_2;
                                let _e1985 = length(vec3<f32>(_e1046, _e1045, _e1044));
                                if (_e1985 < 0.000000001f) {
                                    spin_b_u002e_sroa_u002e_0_u002e_5_2 = 0f;
                                    spin_b_u002e_sroa_u002e_5_u002e_5_2 = 0f;
                                    spin_b_u002e_sroa_u002e_7_u002e_5_2 = 0f;
                                } else {
                                    let _e2002 = ((1.5707964f - acos(select(_e1985, 1f, (_e1985 > 1f)))) * 2f);
                                    spin_b_u002e_sroa_u002e_0_u002e_5_2 = ((_e1046 * _e2002) / _e1985);
                                    spin_b_u002e_sroa_u002e_5_u002e_5_2 = ((_e1045 * _e2002) / _e1985);
                                    spin_b_u002e_sroa_u002e_7_u002e_5_2 = ((_e1044 * _e2002) / _e1985);
                                }
                                let _e2013 = spin_b_u002e_sroa_u002e_0_u002e_5_2;
                                let _e2015 = spin_b_u002e_sroa_u002e_5_u002e_5_2;
                                let _e2017 = spin_b_u002e_sroa_u002e_7_u002e_5_2;
                                let _e2038 = dot(vec3<f32>(((_e1914 * _e1941) - (_e1912 * _e1943)), ((_e1910 * _e1943) - (_e1914 * _e1939)), ((_e1912 * _e1939) - (_e1910 * _e1941))), vec3<f32>(_e1979, _e1981, _e1983));
                                let _e2041 = dot(vec3<f32>(((_e1914 * _e1945) - (_e1912 * _e1946)), ((_e1910 * _e1946) - (_e1914 * _e1944)), ((_e1912 * _e1944) - (_e1910 * _e1945))), vec3<f32>(_e2013, _e2015, _e2017));
                                let _e2061 = (dot(vec3<f32>(_e1910, _e1912, _e1914), vec3<f32>(((_e942 + (_e1910 * _e2038)) - (_e945 + (_e1910 * _e2041))), ((_e943 + (_e1912 * _e2038)) - (_e946 + (_e1912 * _e2041))), ((_e944 + (_e1914 * _e2038)) - (_e947 + (_e1914 * _e2041))))) + 0f);
                                let _e2063 = length(vec3<f32>(_e941, _e940, _e939));
                                if (_e2063 < 0.000000001f) {
                                    spin_a_u002e_sroa_u002e_0_u002e_5_3 = 0f;
                                    spin_a_u002e_sroa_u002e_5_u002e_5_3 = 0f;
                                    spin_a_u002e_sroa_u002e_7_u002e_5_3 = 0f;
                                } else {
                                    let _e2080 = ((1.5707964f - acos(select(_e2063, 1f, (_e2063 > 1f)))) * 2f);
                                    spin_a_u002e_sroa_u002e_0_u002e_5_3 = ((_e941 * _e2080) / _e2063);
                                    spin_a_u002e_sroa_u002e_5_u002e_5_3 = ((_e940 * _e2080) / _e2063);
                                    spin_a_u002e_sroa_u002e_7_u002e_5_3 = ((_e939 * _e2080) / _e2063);
                                }
                                let _e2091 = spin_a_u002e_sroa_u002e_0_u002e_5_3;
                                let _e2093 = spin_a_u002e_sroa_u002e_5_u002e_5_3;
                                let _e2095 = spin_a_u002e_sroa_u002e_7_u002e_5_3;
                                let _e2097 = length(vec3<f32>(_e1046, _e1045, _e1044));
                                if (_e2097 < 0.000000001f) {
                                    spin_b_u002e_sroa_u002e_0_u002e_5_3 = 0f;
                                    spin_b_u002e_sroa_u002e_5_u002e_5_3 = 0f;
                                    spin_b_u002e_sroa_u002e_7_u002e_5_3 = 0f;
                                } else {
                                    let _e2114 = ((1.5707964f - acos(select(_e2097, 1f, (_e2097 > 1f)))) * 2f);
                                    spin_b_u002e_sroa_u002e_0_u002e_5_3 = ((_e1046 * _e2114) / _e2097);
                                    spin_b_u002e_sroa_u002e_5_u002e_5_3 = ((_e1045 * _e2114) / _e2097);
                                    spin_b_u002e_sroa_u002e_7_u002e_5_3 = ((_e1044 * _e2114) / _e2097);
                                }
                                let _e2125 = spin_b_u002e_sroa_u002e_0_u002e_5_3;
                                let _e2127 = spin_b_u002e_sroa_u002e_5_u002e_5_3;
                                let _e2129 = spin_b_u002e_sroa_u002e_7_u002e_5_3;
                                let _e2150 = dot(vec3<f32>(((_e1923 * _e1941) - (_e1920 * _e1943)), ((_e1917 * _e1943) - (_e1923 * _e1939)), ((_e1920 * _e1939) - (_e1917 * _e1941))), vec3<f32>(_e2091, _e2093, _e2095));
                                let _e2153 = dot(vec3<f32>(((_e1923 * _e1945) - (_e1920 * _e1946)), ((_e1917 * _e1946) - (_e1923 * _e1944)), ((_e1920 * _e1944) - (_e1917 * _e1945))), vec3<f32>(_e2125, _e2127, _e2129));
                                let _e2173 = (dot(vec3<f32>(_e1917, _e1920, _e1923), vec3<f32>(((_e942 + (_e1917 * _e2150)) - (_e945 + (_e1917 * _e2153))), ((_e943 + (_e1920 * _e2150)) - (_e946 + (_e1920 * _e2153))), ((_e944 + (_e1923 * _e2150)) - (_e947 + (_e1923 * _e2153))))) + 0f);
                                let _e2175 = (_e1124 + (_e1139 * _e1876));
                                let _e2179 = select(_e2175, 0f, (_e2175 > 0f));
                                let _e2181 = (_e1129 + (_e1144 * _e2061));
                                let _e2183 = (_e1134 + (_e1149 * _e2173));
                                let _e2185 = (_e693 * abs(_e2179));
                                let _e2187 = (_e698 * abs(_e2179));
                                if ((_e2185 <= 0f) | (_e2187 <= 0f)) {
                                    if (_e2185 > 0f) {
                                        t1_u002e_sroa_u002e_0_u002e_0_1 = min(max(_e2181, -(_e2185)), _e2185);
                                    } else {
                                        t1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    }
                                    let _e2202 = t1_u002e_sroa_u002e_0_u002e_0_1;
                                    if (_e2187 > 0f) {
                                        f_u002e_sroa_u002e_5_u002e_0_ = _e2202;
                                        f_u002e_sroa_u002e_8_u002e_0_ = min(max(_e2183, -(_e2187)), _e2187);
                                    } else {
                                        f_u002e_sroa_u002e_5_u002e_0_ = _e2202;
                                        f_u002e_sroa_u002e_8_u002e_0_ = 0f;
                                    }
                                } else {
                                    let _e2213 = (_e2181 / _e2185);
                                    let _e2214 = (_e2183 / _e2187);
                                    let _e2217 = ((_e2213 * _e2213) + (_e2214 * _e2214));
                                    if (_e2217 > 1f) {
                                        k_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e2217));
                                    } else {
                                        k_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                    }
                                    let _e2227 = k_u002e_sroa_u002e_0_u002e_0_;
                                    f_u002e_sroa_u002e_5_u002e_0_ = (_e2181 * _e2227);
                                    f_u002e_sroa_u002e_8_u002e_0_ = (_e2183 * _e2227);
                                }
                                let _e2233 = f_u002e_sroa_u002e_5_u002e_0_;
                                let _e2235 = f_u002e_sroa_u002e_8_u002e_0_;
                                if (!((((_e2179 <= _e2179) && (0f <= 0f)) && (_e2179 == 0f))) | (abs(_e1876) >= 0.0000001f)) {
                                    na_1[0u] = bitcast<u32>(_e952);
                                    na_1[(0u + 1u)] = bitcast<u32>(_e953);
                                    na_1[(0u + 2u)] = bitcast<u32>(_e954);
                                    let _e2258 = ((_e954 * _e1262) - (_e953 * _e1264));
                                    let _e2261 = ((_e952 * _e1264) - (_e954 * _e1260));
                                    let _e2264 = ((_e953 * _e1260) - (_e952 * _e1262));
                                    ta_1[0u] = bitcast<u32>(_e2258);
                                    ta_1[(0u + 1u)] = bitcast<u32>(_e2261);
                                    ta_1[(0u + 2u)] = bitcast<u32>(_e2264);
                                    x_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                                    loop {
                                        let _e2277 = x_u002e_sroa_u002e_0_u002e_0_3;
                                        let _e2281 = ta_1[(0u + _e2277)];
                                        let _e2283 = (_e1139 * bitcast<f32>(_e2281));
                                        let _e2288 = (0u + ((_e2277 * 24u) / 4u));
                                        let _e2290 = (_e2288 + 18u);
                                        let _e2294 = na_1[(0u + _e2277)];
                                        let _e2296 = (_e1139 * bitcast<f32>(_e2294));
                                        let _e2301 = (0u + ((_e2277 * 24u) / 4u));
                                        let _e2304 = h[_e2301];
                                        h[_e2301] = bitcast<u32>(((_e2296 * _e952) + bitcast<f32>(_e2304)));
                                        let _e2312 = (_e2288 + 21u);
                                        let _e2315 = h[_e2312];
                                        h[_e2312] = bitcast<u32>(((_e2283 * _e2258) + bitcast<f32>(_e2315)));
                                        let _e2323 = (_e2301 + 3u);
                                        let _e2326 = h[_e2323];
                                        h[_e2323] = bitcast<u32>(((_e2296 * _e2258) + bitcast<f32>(_e2326)));
                                        let _e2335 = h[_e2290];
                                        h[_e2290] = bitcast<u32>(((_e952 * _e2283) + bitcast<f32>(_e2335)));
                                        let _e2343 = (_e2301 + 1u);
                                        let _e2346 = h[_e2343];
                                        h[_e2343] = bitcast<u32>(((_e2296 * _e953) + bitcast<f32>(_e2346)));
                                        let _e2354 = (_e2288 + 22u);
                                        let _e2357 = h[_e2354];
                                        h[_e2354] = bitcast<u32>(((_e2283 * _e2261) + bitcast<f32>(_e2357)));
                                        let _e2365 = (_e2301 + 4u);
                                        let _e2368 = h[_e2365];
                                        h[_e2365] = bitcast<u32>(((_e2296 * _e2261) + bitcast<f32>(_e2368)));
                                        let _e2376 = (_e2288 + 19u);
                                        let _e2379 = h[_e2376];
                                        h[_e2376] = bitcast<u32>(((_e953 * _e2283) + bitcast<f32>(_e2379)));
                                        let _e2387 = (_e2301 + 2u);
                                        let _e2390 = h[_e2387];
                                        h[_e2387] = bitcast<u32>(((_e2296 * _e954) + bitcast<f32>(_e2390)));
                                        let _e2398 = (_e2288 + 23u);
                                        let _e2401 = h[_e2398];
                                        h[_e2398] = bitcast<u32>(((_e2283 * _e2264) + bitcast<f32>(_e2401)));
                                        let _e2409 = (_e2301 + 5u);
                                        let _e2412 = h[_e2409];
                                        h[_e2409] = bitcast<u32>(((_e2296 * _e2264) + bitcast<f32>(_e2412)));
                                        let _e2420 = (_e2288 + 20u);
                                        let _e2423 = h[_e2420];
                                        h[_e2420] = bitcast<u32>(((_e954 * _e2283) + bitcast<f32>(_e2423)));
                                        let _e2433 = na_1[(0u + _e2277)];
                                        let _e2436 = (0u + _e2277);
                                        let _e2439 = b[_e2436];
                                        b[_e2436] = bitcast<u32>((bitcast<f32>(_e2439) + (_e2179 * bitcast<f32>(_e2433))));
                                        let _e2448 = ta_1[(0u + _e2277)];
                                        let _e2452 = (_e2436 + 3u);
                                        let _e2455 = b[_e2452];
                                        b[_e2452] = bitcast<u32>((bitcast<f32>(_e2455) + (_e2179 * bitcast<f32>(_e2448))));
                                        let _e2462 = (_e2277 + 1u);
                                        if (_e2462 == 3u) {
                                            break;
                                        } else {
                                            x_u002e_sroa_u002e_0_u002e_0_3 = _e2462;
                                            continue;
                                        }
                                    }
                                }
                                if (!((((_e2233 <= _e2233) && (0f <= 0f)) && (_e2233 == 0f))) | (abs(_e2061) >= 0.0000001f)) {
                                    let _e2477 = (_e789 * _e1910);
                                    let _e2478 = (_e789 * _e1912);
                                    let _e2479 = (_e789 * _e1914);
                                    na_2[0u] = bitcast<u32>(_e2477);
                                    na_2[(0u + 1u)] = bitcast<u32>(_e2478);
                                    na_2[(0u + 2u)] = bitcast<u32>(_e2479);
                                    let _e2491 = ((_e2479 * _e1948) - (_e2478 * _e1949));
                                    let _e2494 = ((_e2477 * _e1949) - (_e2479 * _e1947));
                                    let _e2497 = ((_e2478 * _e1947) - (_e2477 * _e1948));
                                    ta_2[0u] = bitcast<u32>(_e2491);
                                    ta_2[(0u + 1u)] = bitcast<u32>(_e2494);
                                    ta_2[(0u + 2u)] = bitcast<u32>(_e2497);
                                    x_u002e_sroa_u002e_0_u002e_0_4 = 0u;
                                    loop {
                                        let _e2510 = x_u002e_sroa_u002e_0_u002e_0_4;
                                        let _e2514 = ta_2[(0u + _e2510)];
                                        let _e2516 = (_e1144 * bitcast<f32>(_e2514));
                                        let _e2521 = (0u + ((_e2510 * 24u) / 4u));
                                        let _e2523 = (_e2521 + 18u);
                                        let _e2527 = na_2[(0u + _e2510)];
                                        let _e2529 = (_e1144 * bitcast<f32>(_e2527));
                                        let _e2534 = (0u + ((_e2510 * 24u) / 4u));
                                        let _e2537 = h[_e2534];
                                        h[_e2534] = bitcast<u32>(((_e2529 * _e2477) + bitcast<f32>(_e2537)));
                                        let _e2545 = (_e2521 + 21u);
                                        let _e2548 = h[_e2545];
                                        h[_e2545] = bitcast<u32>(((_e2516 * _e2491) + bitcast<f32>(_e2548)));
                                        let _e2556 = (_e2534 + 3u);
                                        let _e2559 = h[_e2556];
                                        h[_e2556] = bitcast<u32>(((_e2529 * _e2491) + bitcast<f32>(_e2559)));
                                        let _e2568 = h[_e2523];
                                        h[_e2523] = bitcast<u32>(((_e2477 * _e2516) + bitcast<f32>(_e2568)));
                                        let _e2576 = (_e2534 + 1u);
                                        let _e2579 = h[_e2576];
                                        h[_e2576] = bitcast<u32>(((_e2529 * _e2478) + bitcast<f32>(_e2579)));
                                        let _e2587 = (_e2521 + 22u);
                                        let _e2590 = h[_e2587];
                                        h[_e2587] = bitcast<u32>(((_e2516 * _e2494) + bitcast<f32>(_e2590)));
                                        let _e2598 = (_e2534 + 4u);
                                        let _e2601 = h[_e2598];
                                        h[_e2598] = bitcast<u32>(((_e2529 * _e2494) + bitcast<f32>(_e2601)));
                                        let _e2609 = (_e2521 + 19u);
                                        let _e2612 = h[_e2609];
                                        h[_e2609] = bitcast<u32>(((_e2478 * _e2516) + bitcast<f32>(_e2612)));
                                        let _e2620 = (_e2534 + 2u);
                                        let _e2623 = h[_e2620];
                                        h[_e2620] = bitcast<u32>(((_e2529 * _e2479) + bitcast<f32>(_e2623)));
                                        let _e2631 = (_e2521 + 23u);
                                        let _e2634 = h[_e2631];
                                        h[_e2631] = bitcast<u32>(((_e2516 * _e2497) + bitcast<f32>(_e2634)));
                                        let _e2642 = (_e2534 + 5u);
                                        let _e2645 = h[_e2642];
                                        h[_e2642] = bitcast<u32>(((_e2529 * _e2497) + bitcast<f32>(_e2645)));
                                        let _e2653 = (_e2521 + 20u);
                                        let _e2656 = h[_e2653];
                                        h[_e2653] = bitcast<u32>(((_e2479 * _e2516) + bitcast<f32>(_e2656)));
                                        let _e2666 = na_2[(0u + _e2510)];
                                        let _e2669 = (0u + _e2510);
                                        let _e2672 = b[_e2669];
                                        b[_e2669] = bitcast<u32>((bitcast<f32>(_e2672) + (_e2233 * bitcast<f32>(_e2666))));
                                        let _e2681 = ta_2[(0u + _e2510)];
                                        let _e2685 = (_e2669 + 3u);
                                        let _e2688 = b[_e2685];
                                        b[_e2685] = bitcast<u32>((bitcast<f32>(_e2688) + (_e2233 * bitcast<f32>(_e2681))));
                                        let _e2695 = (_e2510 + 1u);
                                        if (_e2695 == 3u) {
                                            break;
                                        } else {
                                            x_u002e_sroa_u002e_0_u002e_0_4 = _e2695;
                                            continue;
                                        }
                                    }
                                }
                                if (!((((_e2235 <= _e2235) && (0f <= 0f)) && (_e2235 == 0f))) | (abs(_e2173) >= 0.0000001f)) {
                                    let _e2710 = (_e789 * _e1917);
                                    let _e2711 = (_e789 * _e1920);
                                    let _e2712 = (_e789 * _e1923);
                                    na_3[0u] = bitcast<u32>(_e2710);
                                    na_3[(0u + 1u)] = bitcast<u32>(_e2711);
                                    na_3[(0u + 2u)] = bitcast<u32>(_e2712);
                                    let _e2724 = ((_e2712 * _e1948) - (_e2711 * _e1949));
                                    let _e2727 = ((_e2710 * _e1949) - (_e2712 * _e1947));
                                    let _e2730 = ((_e2711 * _e1947) - (_e2710 * _e1948));
                                    ta_3[0u] = bitcast<u32>(_e2724);
                                    ta_3[(0u + 1u)] = bitcast<u32>(_e2727);
                                    ta_3[(0u + 2u)] = bitcast<u32>(_e2730);
                                    x_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                    loop {
                                        let _e2743 = x_u002e_sroa_u002e_0_u002e_0_;
                                        let _e2747 = ta_3[(0u + _e2743)];
                                        let _e2749 = (_e1149 * bitcast<f32>(_e2747));
                                        let _e2754 = (0u + ((_e2743 * 24u) / 4u));
                                        let _e2756 = (_e2754 + 18u);
                                        let _e2760 = na_3[(0u + _e2743)];
                                        let _e2762 = (_e1149 * bitcast<f32>(_e2760));
                                        let _e2767 = (0u + ((_e2743 * 24u) / 4u));
                                        let _e2770 = h[_e2767];
                                        h[_e2767] = bitcast<u32>(((_e2762 * _e2710) + bitcast<f32>(_e2770)));
                                        let _e2778 = (_e2754 + 21u);
                                        let _e2781 = h[_e2778];
                                        h[_e2778] = bitcast<u32>(((_e2749 * _e2724) + bitcast<f32>(_e2781)));
                                        let _e2789 = (_e2767 + 3u);
                                        let _e2792 = h[_e2789];
                                        h[_e2789] = bitcast<u32>(((_e2762 * _e2724) + bitcast<f32>(_e2792)));
                                        let _e2801 = h[_e2756];
                                        h[_e2756] = bitcast<u32>(((_e2710 * _e2749) + bitcast<f32>(_e2801)));
                                        let _e2809 = (_e2767 + 1u);
                                        let _e2812 = h[_e2809];
                                        h[_e2809] = bitcast<u32>(((_e2762 * _e2711) + bitcast<f32>(_e2812)));
                                        let _e2820 = (_e2754 + 22u);
                                        let _e2823 = h[_e2820];
                                        h[_e2820] = bitcast<u32>(((_e2749 * _e2727) + bitcast<f32>(_e2823)));
                                        let _e2831 = (_e2767 + 4u);
                                        let _e2834 = h[_e2831];
                                        h[_e2831] = bitcast<u32>(((_e2762 * _e2727) + bitcast<f32>(_e2834)));
                                        let _e2842 = (_e2754 + 19u);
                                        let _e2845 = h[_e2842];
                                        h[_e2842] = bitcast<u32>(((_e2711 * _e2749) + bitcast<f32>(_e2845)));
                                        let _e2853 = (_e2767 + 2u);
                                        let _e2856 = h[_e2853];
                                        h[_e2853] = bitcast<u32>(((_e2762 * _e2712) + bitcast<f32>(_e2856)));
                                        let _e2864 = (_e2754 + 23u);
                                        let _e2867 = h[_e2864];
                                        h[_e2864] = bitcast<u32>(((_e2749 * _e2730) + bitcast<f32>(_e2867)));
                                        let _e2875 = (_e2767 + 5u);
                                        let _e2878 = h[_e2875];
                                        h[_e2875] = bitcast<u32>(((_e2762 * _e2730) + bitcast<f32>(_e2878)));
                                        let _e2886 = (_e2754 + 20u);
                                        let _e2889 = h[_e2886];
                                        h[_e2886] = bitcast<u32>(((_e2712 * _e2749) + bitcast<f32>(_e2889)));
                                        let _e2899 = na_3[(0u + _e2743)];
                                        let _e2902 = (0u + _e2743);
                                        let _e2905 = b[_e2902];
                                        b[_e2902] = bitcast<u32>((bitcast<f32>(_e2905) + (_e2235 * bitcast<f32>(_e2899))));
                                        let _e2914 = ta_3[(0u + _e2743)];
                                        let _e2918 = (_e2902 + 3u);
                                        let _e2921 = b[_e2918];
                                        b[_e2918] = bitcast<u32>((bitcast<f32>(_e2921) + (_e2235 * bitcast<f32>(_e2914))));
                                        let _e2928 = (_e2743 + 1u);
                                        if (_e2928 == 3u) {
                                            break;
                                        } else {
                                            x_u002e_sroa_u002e_0_u002e_0_ = _e2928;
                                            continue;
                                        }
                                    }
                                }
                            }
                            let _e2933 = (_e1087 + 1u);
                            if (_e2933 == _e791) {
                                break;
                            } else {
                                point_index_u002e_sroa_u002e_0_ = _e2933;
                                continue;
                            }
                        }
                    }
                }
                let _e2937 = (_e656 + 1u);
                if (_e2937 == _e604) {
                    break;
                } else {
                    pair_index_u002e_sroa_u002e_0_ = _e2937;
                    continue;
                }
            }
        }
        if (_e602 == 0u) {
        } else {
            let _e2951 = (0u + 21u);
            let _e2953 = (0u + 22u);
            let _e2955 = (0u + 23u);
            let _e2957 = (0u + 3u);
            let _e2959 = (0u + 27u);
            let _e2961 = (0u + 28u);
            let _e2963 = (0u + 29u);
            let _e2965 = (0u + 4u);
            let _e2967 = (0u + 33u);
            let _e2969 = (0u + 34u);
            let _e2971 = (0u + 35u);
            let _e2973 = (0u + 5u);
            row_index_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e2977 = row_index_u002e_sroa_u002e_0_;
                let _e2980 = ((_e2977 + u32(_e540)) * 12u);
                let _e2985 = storage_0_1_[(_e2980 + 8u)];
                let _e2988 = storage_0_1_[_e2980];
                let _e2989 = (_e2985 * _e2988);
                let _e2994 = storage_0_1_[(_e2980 | 1u)];
                let _e2995 = (_e2985 * _e2994);
                let _e3000 = storage_0_1_[(_e2980 | 2u)];
                let _e3001 = (_e2985 * _e3000);
                na_4[0u] = bitcast<u32>(_e2989);
                na_4[(0u + 1u)] = bitcast<u32>(_e2995);
                na_4[(0u + 2u)] = bitcast<u32>(_e3001);
                let _e3015 = storage_0_1_[(_e2980 + 4u)];
                let _e3020 = storage_0_1_[(_e2980 + 5u)];
                let _e3025 = storage_0_1_[(_e2980 + 6u)];
                let _e3028 = ((_e3001 * _e3020) - (_e2995 * _e3025));
                let _e3031 = ((_e2989 * _e3025) - (_e3001 * _e3015));
                let _e3034 = ((_e2995 * _e3015) - (_e2989 * _e3020));
                ta_4[0u] = bitcast<u32>(_e3028);
                ta_4[(0u + 1u)] = bitcast<u32>(_e3031);
                ta_4[(0u + 2u)] = bitcast<u32>(_e3034);
                let _e3048 = storage_0_1_[(_e2980 | 3u)];
                let _e3053 = storage_0_1_[(_e2980 + 7u)];
                let _e3058 = storage_0_1_[(_e2980 + 9u)];
                if (_e3058 > 0.5f) {
                    let _e3061 = (_e3048 * _e2989);
                    let _e3064 = h[_e2951];
                    h[_e2951] = bitcast<u32>((bitcast<f32>(_e3064) + (_e3061 * _e2989)));
                    let _e3073 = h[_e2953];
                    h[_e2953] = bitcast<u32>((bitcast<f32>(_e3073) + (_e3061 * _e2995)));
                    let _e3082 = h[_e2955];
                    h[_e2955] = bitcast<u32>((bitcast<f32>(_e3082) + (_e3061 * _e3001)));
                    let _e3092 = b[_e2957];
                    b[_e2957] = bitcast<u32>((bitcast<f32>(_e3092) + (_e3053 * _e2989)));
                    let _e3098 = (_e3048 * _e2995);
                    let _e3101 = h[_e2959];
                    h[_e2959] = bitcast<u32>((bitcast<f32>(_e3101) + (_e3098 * _e2989)));
                    let _e3110 = h[_e2961];
                    h[_e2961] = bitcast<u32>((bitcast<f32>(_e3110) + (_e3098 * _e2995)));
                    let _e3119 = h[_e2963];
                    h[_e2963] = bitcast<u32>((bitcast<f32>(_e3119) + (_e3098 * _e3001)));
                    let _e3129 = b[_e2965];
                    b[_e2965] = bitcast<u32>((bitcast<f32>(_e3129) + (_e3053 * _e2995)));
                    let _e3135 = (_e3048 * _e3001);
                    let _e3138 = h[_e2967];
                    h[_e2967] = bitcast<u32>((bitcast<f32>(_e3138) + (_e3135 * _e2989)));
                    let _e3147 = h[_e2969];
                    h[_e2969] = bitcast<u32>((bitcast<f32>(_e3147) + (_e3135 * _e2995)));
                    let _e3156 = h[_e2971];
                    h[_e2971] = bitcast<u32>((bitcast<f32>(_e3156) + (_e3135 * _e3001)));
                    let _e3166 = b[_e2973];
                    b[_e2973] = bitcast<u32>((bitcast<f32>(_e3166) + (_e3053 * _e3001)));
                } else {
                    x_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                    loop {
                        let _e3175 = x_u002e_sroa_u002e_0_u002e_0_1;
                        let _e3179 = ta_4[(0u + _e3175)];
                        let _e3181 = (_e3048 * bitcast<f32>(_e3179));
                        let _e3186 = (0u + ((_e3175 * 24u) / 4u));
                        let _e3188 = (_e3186 + 18u);
                        let _e3192 = na_4[(0u + _e3175)];
                        let _e3194 = (_e3048 * bitcast<f32>(_e3192));
                        let _e3199 = (0u + ((_e3175 * 24u) / 4u));
                        let _e3202 = h[_e3199];
                        h[_e3199] = bitcast<u32>(((_e3194 * _e2989) + bitcast<f32>(_e3202)));
                        let _e3210 = (_e3186 + 21u);
                        let _e3213 = h[_e3210];
                        h[_e3210] = bitcast<u32>(((_e3181 * _e3028) + bitcast<f32>(_e3213)));
                        let _e3221 = (_e3199 + 3u);
                        let _e3224 = h[_e3221];
                        h[_e3221] = bitcast<u32>(((_e3194 * _e3028) + bitcast<f32>(_e3224)));
                        let _e3233 = h[_e3188];
                        h[_e3188] = bitcast<u32>(((_e2989 * _e3181) + bitcast<f32>(_e3233)));
                        let _e3241 = (_e3199 + 1u);
                        let _e3244 = h[_e3241];
                        h[_e3241] = bitcast<u32>(((_e3194 * _e2995) + bitcast<f32>(_e3244)));
                        let _e3252 = (_e3186 + 22u);
                        let _e3255 = h[_e3252];
                        h[_e3252] = bitcast<u32>(((_e3181 * _e3031) + bitcast<f32>(_e3255)));
                        let _e3263 = (_e3199 + 4u);
                        let _e3266 = h[_e3263];
                        h[_e3263] = bitcast<u32>(((_e3194 * _e3031) + bitcast<f32>(_e3266)));
                        let _e3274 = (_e3186 + 19u);
                        let _e3277 = h[_e3274];
                        h[_e3274] = bitcast<u32>(((_e2995 * _e3181) + bitcast<f32>(_e3277)));
                        let _e3285 = (_e3199 + 2u);
                        let _e3288 = h[_e3285];
                        h[_e3285] = bitcast<u32>(((_e3194 * _e3001) + bitcast<f32>(_e3288)));
                        let _e3296 = (_e3186 + 23u);
                        let _e3299 = h[_e3296];
                        h[_e3296] = bitcast<u32>(((_e3181 * _e3034) + bitcast<f32>(_e3299)));
                        let _e3307 = (_e3199 + 5u);
                        let _e3310 = h[_e3307];
                        h[_e3307] = bitcast<u32>(((_e3194 * _e3034) + bitcast<f32>(_e3310)));
                        let _e3318 = (_e3186 + 20u);
                        let _e3321 = h[_e3318];
                        h[_e3318] = bitcast<u32>(((_e3001 * _e3181) + bitcast<f32>(_e3321)));
                        let _e3331 = na_4[(0u + _e3175)];
                        let _e3334 = (0u + _e3175);
                        let _e3337 = b[_e3334];
                        b[_e3334] = bitcast<u32>((bitcast<f32>(_e3337) + (_e3053 * bitcast<f32>(_e3331))));
                        let _e3346 = ta_4[(0u + _e3175)];
                        let _e3350 = (_e3334 + 3u);
                        let _e3353 = b[_e3350];
                        b[_e3350] = bitcast<u32>((bitcast<f32>(_e3353) + (_e3053 * bitcast<f32>(_e3346))));
                        let _e3360 = (_e3175 + 1u);
                        if (_e3360 == 3u) {
                            break;
                        } else {
                            x_u002e_sroa_u002e_0_u002e_0_1 = _e3360;
                            continue;
                        }
                    }
                }
                let _e3365 = (_e2977 + 1u);
                if (_e3365 == _e602) {
                    break;
                } else {
                    row_index_u002e_sroa_u002e_0_ = _e3365;
                    continue;
                }
            }
        }
        let _e3370 = b[0u];
        let _e3371 = bitcast<f32>(_e3370);
        let _e3377 = b[(0u + 1u)];
        let _e3383 = b[(0u + 2u)];
        let _e3389 = b[(0u + 3u)];
        let _e3395 = b[(0u + 4u)];
        let _e3401 = b[(0u + 5u)];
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
            let _e3634 = ok_u002e_sroa_u002e_0_u002e_0_;
            let _e3636 = sroa_u002e_0_u002e_0_;
            let _e3639 = (_e3636 * 24u);
            let _e3642 = (0u + (_e3639 / 4u));
            let _e3645 = (0u + (_e3639 / 4u));
            let _e3646 = (0u + _e3636);
            let _e3649 = ((0u + _e3636) + (_e3639 / 4u));
            let _e3652 = (0u + (_e3639 / 4u));
            let _e3655 = h[_e3642];
            let _e3656 = bitcast<f32>(_e3655);
            let _e3658 = (_e3636 == 0u);
            if _e3658 {
                d[_e3646] = bitcast<u32>(_e3656);
                l[_e3649] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_ = select(0f, _e3634, !((_e3656 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_ = _e3634;
            }
            let _e3674 = ok_u002e_sroa_u002e_0_u002e_3_;
            if _e3658 {
            } else {
                let _e3677 = d[0u];
                l[_e3652] = bitcast<u32>((_e3656 / bitcast<f32>(_e3677)));
            }
            if (_e3636 == 0u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e3674;
            } else {
                let _e3690 = h[(_e3642 + 1u)];
                let _e3694 = l[_e3645];
                let _e3698 = d[0u];
                let _e3703 = l[(0u + 6u)];
                let _e3706 = (bitcast<f32>(_e3690) - ((bitcast<f32>(_e3694) * bitcast<f32>(_e3698)) * bitcast<f32>(_e3703)));
                let _e3708 = (_e3636 == 1u);
                if _e3708 {
                    d[_e3646] = bitcast<u32>(_e3706);
                    l[_e3649] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_1_ = select(0f, _e3674, !((_e3706 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_1_ = _e3674;
                }
                let _e3724 = ok_u002e_sroa_u002e_0_u002e_3_u002e_1_;
                if _e3708 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e3724;
                } else {
                    let _e3728 = d[(0u + 1u)];
                    l[(_e3652 + 1u)] = bitcast<u32>((_e3706 / bitcast<f32>(_e3728)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e3724;
                }
            }
            let _e3738 = ok_u002e_sroa_u002e_0_u002e_2_u002e_1_;
            if (_e3636 < 2u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e3738;
            } else {
                let _e3746 = h[(_e3642 + 2u)];
                let _e3750 = l[_e3645];
                let _e3754 = d[0u];
                let _e3759 = l[(0u + 12u)];
                let _e3767 = l[(_e3645 + 1u)];
                let _e3771 = d[(0u + 1u)];
                let _e3776 = l[(0u + 13u)];
                let _e3779 = ((bitcast<f32>(_e3746) - ((bitcast<f32>(_e3750) * bitcast<f32>(_e3754)) * bitcast<f32>(_e3759))) - ((bitcast<f32>(_e3767) * bitcast<f32>(_e3771)) * bitcast<f32>(_e3776)));
                let _e3781 = (_e3636 == 2u);
                if _e3781 {
                    d[_e3646] = bitcast<u32>(_e3779);
                    l[_e3649] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_2_ = select(0f, _e3738, !((_e3779 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_2_ = _e3738;
                }
                let _e3797 = ok_u002e_sroa_u002e_0_u002e_3_u002e_2_;
                if _e3781 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e3797;
                } else {
                    let _e3801 = d[(0u + 2u)];
                    l[(_e3652 + 2u)] = bitcast<u32>((_e3779 / bitcast<f32>(_e3801)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e3797;
                }
            }
            let _e3811 = ok_u002e_sroa_u002e_0_u002e_2_u002e_2_;
            if (_e3636 < 3u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e3811;
            } else {
                let _e3819 = h[(_e3642 + 3u)];
                let _e3823 = l[_e3645];
                let _e3827 = d[0u];
                let _e3832 = l[(0u + 18u)];
                let _e3840 = l[(_e3645 + 1u)];
                let _e3844 = d[(0u + 1u)];
                let _e3849 = l[(0u + 19u)];
                let _e3857 = l[(_e3645 + 2u)];
                let _e3861 = d[(0u + 2u)];
                let _e3866 = l[(0u + 20u)];
                let _e3869 = (((bitcast<f32>(_e3819) - ((bitcast<f32>(_e3823) * bitcast<f32>(_e3827)) * bitcast<f32>(_e3832))) - ((bitcast<f32>(_e3840) * bitcast<f32>(_e3844)) * bitcast<f32>(_e3849))) - ((bitcast<f32>(_e3857) * bitcast<f32>(_e3861)) * bitcast<f32>(_e3866)));
                let _e3871 = (_e3636 == 3u);
                if _e3871 {
                    d[_e3646] = bitcast<u32>(_e3869);
                    l[_e3649] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_3_ = select(0f, _e3811, !((_e3869 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_3_ = _e3811;
                }
                let _e3887 = ok_u002e_sroa_u002e_0_u002e_3_u002e_3_;
                if _e3871 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e3887;
                } else {
                    let _e3891 = d[(0u + 3u)];
                    l[(_e3652 + 3u)] = bitcast<u32>((_e3869 / bitcast<f32>(_e3891)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e3887;
                }
            }
            let _e3901 = ok_u002e_sroa_u002e_0_u002e_2_u002e_3_;
            if (_e3636 < 4u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e3901;
            } else {
                let _e3909 = h[(_e3642 + 4u)];
                let _e3913 = l[_e3645];
                let _e3917 = d[0u];
                let _e3922 = l[(0u + 24u)];
                let _e3930 = l[(_e3645 + 1u)];
                let _e3934 = d[(0u + 1u)];
                let _e3939 = l[(0u + 25u)];
                let _e3947 = l[(_e3645 + 2u)];
                let _e3951 = d[(0u + 2u)];
                let _e3956 = l[(0u + 26u)];
                let _e3964 = l[(_e3645 + 3u)];
                let _e3968 = d[(0u + 3u)];
                let _e3973 = l[(0u + 27u)];
                let _e3976 = ((((bitcast<f32>(_e3909) - ((bitcast<f32>(_e3913) * bitcast<f32>(_e3917)) * bitcast<f32>(_e3922))) - ((bitcast<f32>(_e3930) * bitcast<f32>(_e3934)) * bitcast<f32>(_e3939))) - ((bitcast<f32>(_e3947) * bitcast<f32>(_e3951)) * bitcast<f32>(_e3956))) - ((bitcast<f32>(_e3964) * bitcast<f32>(_e3968)) * bitcast<f32>(_e3973)));
                let _e3978 = (_e3636 == 4u);
                if _e3978 {
                    d[_e3646] = bitcast<u32>(_e3976);
                    l[_e3649] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_4_ = select(0f, _e3901, !((_e3976 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_4_ = _e3901;
                }
                let _e3994 = ok_u002e_sroa_u002e_0_u002e_3_u002e_4_;
                if _e3978 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e3994;
                } else {
                    let _e3998 = d[(0u + 4u)];
                    l[(_e3652 + 4u)] = bitcast<u32>((_e3976 / bitcast<f32>(_e3998)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e3994;
                }
            }
            let _e4008 = ok_u002e_sroa_u002e_0_u002e_2_u002e_4_;
            if (_e3636 < 5u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e4008;
            } else {
                let _e4016 = h[(_e3642 + 5u)];
                let _e4020 = l[_e3645];
                let _e4024 = d[0u];
                let _e4029 = l[(0u + 30u)];
                let _e4037 = l[(_e3645 + 1u)];
                let _e4041 = d[(0u + 1u)];
                let _e4046 = l[(0u + 31u)];
                let _e4054 = l[(_e3645 + 2u)];
                let _e4058 = d[(0u + 2u)];
                let _e4063 = l[(0u + 32u)];
                let _e4071 = l[(_e3645 + 3u)];
                let _e4075 = d[(0u + 3u)];
                let _e4080 = l[(0u + 33u)];
                let _e4088 = l[(_e3645 + 4u)];
                let _e4092 = d[(0u + 4u)];
                let _e4097 = l[(0u + 34u)];
                let _e4100 = (((((bitcast<f32>(_e4016) - ((bitcast<f32>(_e4020) * bitcast<f32>(_e4024)) * bitcast<f32>(_e4029))) - ((bitcast<f32>(_e4037) * bitcast<f32>(_e4041)) * bitcast<f32>(_e4046))) - ((bitcast<f32>(_e4054) * bitcast<f32>(_e4058)) * bitcast<f32>(_e4063))) - ((bitcast<f32>(_e4071) * bitcast<f32>(_e4075)) * bitcast<f32>(_e4080))) - ((bitcast<f32>(_e4088) * bitcast<f32>(_e4092)) * bitcast<f32>(_e4097)));
                let _e4102 = (_e3636 == 5u);
                if _e4102 {
                    d[_e3646] = bitcast<u32>(_e4100);
                    l[_e3649] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_5_ = select(0f, _e4008, !((_e4100 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_5_ = _e4008;
                }
                let _e4118 = ok_u002e_sroa_u002e_0_u002e_3_u002e_5_;
                if _e4102 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e4118;
                } else {
                    let _e4122 = d[(0u + 5u)];
                    l[(_e3652 + 5u)] = bitcast<u32>((_e4100 / bitcast<f32>(_e4122)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e4118;
                }
            }
            let _e4132 = ok_u002e_sroa_u002e_0_u002e_2_u002e_5_;
            out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e4132;
            let _e4135 = (_e3636 + 1u);
            if (_e4135 == 6u) {
                break;
            } else {
                ok_u002e_sroa_u002e_0_u002e_0_ = _e4132;
                sroa_u002e_0_u002e_0_ = _e4135;
                continue;
            }
        }
        let _e4141 = out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_;
        let _e4144 = d[0u];
        let _e4150 = l[(0u + 6u)];
        let _e4153 = ((_e3371 * bitcast<f32>(_e4150)) - bitcast<f32>(_e3377));
        let _e4158 = d[(0u + 1u)];
        let _e4164 = l[(0u + 12u)];
        let _e4172 = l[(0u + 13u)];
        let _e4175 = (((_e3371 * bitcast<f32>(_e4164)) - bitcast<f32>(_e3383)) - (bitcast<f32>(_e4172) * _e4153));
        let _e4180 = d[(0u + 2u)];
        let _e4186 = l[(0u + 18u)];
        let _e4194 = l[(0u + 19u)];
        let _e4202 = l[(0u + 20u)];
        let _e4205 = ((((_e3371 * bitcast<f32>(_e4186)) - bitcast<f32>(_e3389)) - (bitcast<f32>(_e4194) * _e4153)) - (bitcast<f32>(_e4202) * _e4175));
        let _e4210 = d[(0u + 3u)];
        let _e4217 = l[(0u + 24u)];
        let _e4225 = l[(0u + 25u)];
        let _e4233 = l[(0u + 26u)];
        let _e4241 = l[(0u + 27u)];
        let _e4244 = (((((_e3371 * bitcast<f32>(_e4217)) - bitcast<f32>(_e3395)) - (bitcast<f32>(_e4225) * _e4153)) - (bitcast<f32>(_e4233) * _e4175)) - (bitcast<f32>(_e4241) * _e4205));
        let _e4249 = d[(0u + 4u)];
        let _e4256 = l[(0u + 30u)];
        let _e4264 = l[(0u + 31u)];
        let _e4272 = l[(0u + 32u)];
        let _e4280 = l[(0u + 33u)];
        let _e4288 = l[(0u + 34u)];
        let _e4296 = d[(0u + 5u)];
        let _e4298 = (((((((_e3371 * bitcast<f32>(_e4256)) - bitcast<f32>(_e3401)) - (bitcast<f32>(_e4264) * _e4153)) - (bitcast<f32>(_e4272) * _e4175)) - (bitcast<f32>(_e4280) * _e4205)) - (bitcast<f32>(_e4288) * _e4244)) / bitcast<f32>(_e4296));
        let _e4303 = l[(0u + 34u)];
        let _e4306 = ((_e4244 / bitcast<f32>(_e4249)) - (bitcast<f32>(_e4303) * _e4298));
        let _e4311 = l[(0u + 27u)];
        let _e4319 = l[(0u + 33u)];
        let _e4322 = (((_e4205 / bitcast<f32>(_e4210)) - (bitcast<f32>(_e4311) * _e4306)) - (bitcast<f32>(_e4319) * _e4298));
        let _e4327 = l[(0u + 20u)];
        let _e4333 = l[(0u + 26u)];
        let _e4339 = l[(0u + 32u)];
        let _e4345 = l[(0u + 13u)];
        let _e4351 = l[(0u + 19u)];
        let _e4357 = l[(0u + 25u)];
        let _e4363 = l[(0u + 31u)];
        let _e4369 = l[(0u + 6u)];
        let _e4375 = l[(0u + 12u)];
        let _e4381 = l[(0u + 18u)];
        let _e4387 = l[(0u + 24u)];
        let _e4393 = l[(0u + 30u)];
        if (_e4141 > 0.5f) {
            let _e4405 = ((((_e4175 / bitcast<f32>(_e4180)) - (bitcast<f32>(_e4327) * _e4322)) - (bitcast<f32>(_e4333) * _e4306)) - (bitcast<f32>(_e4339) * _e4298));
            let _e4413 = (((((_e4153 / bitcast<f32>(_e4158)) - (bitcast<f32>(_e4345) * _e4405)) - (bitcast<f32>(_e4351) * _e4322)) - (bitcast<f32>(_e4357) * _e4306)) - (bitcast<f32>(_e4363) * _e4298));
            let _e4423 = ((((((-(_e3371) / bitcast<f32>(_e4144)) - (bitcast<f32>(_e4369) * _e4413)) - (bitcast<f32>(_e4375) * _e4405)) - (bitcast<f32>(_e4381) * _e4322)) - (bitcast<f32>(_e4387) * _e4306)) - (bitcast<f32>(_e4393) * _e4298));
            storage_0_2_[_e251] = _e4423;
            storage_0_2_[_e256] = _e4413;
            storage_0_2_[_e261] = _e4405;
            let _e4431 = (_e251 | 4u);
            storage_0_2_[_e4431] = _e4322;
            storage_0_2_[(_e251 | 5u)] = _e4306;
            storage_0_2_[(_e251 | 6u)] = _e4298;
            storage_0_3_[global_invocation_id.x] = 1f;
            let _e4447 = storage_0_6_[_e251];
            storage_0_6_[_e251] = (_e4423 + _e4447);
            let _e4453 = storage_0_6_[_e256];
            storage_0_6_[_e256] = (_e4413 + _e4453);
            let _e4459 = storage_0_6_[_e261];
            storage_0_6_[_e261] = (_e4405 + _e4459);
            let _e4465 = storage_0_6_[_e4431];
            let _e4470 = storage_0_6_[(_e251 | 5u)];
            let _e4475 = storage_0_6_[(_e251 | 6u)];
            let _e4480 = storage_0_6_[(_e251 | 7u)];
            let _e4482 = length(vec3<f32>(_e4322, _e4306, _e4298));
            if (_e4482 < 0.000000001f) {
                q8_u002e_sroa_u002e_0_u002e_0_ = _e4465;
                q8_u002e_sroa_u002e_6_u002e_0_ = _e4470;
                q8_u002e_sroa_u002e_8_u002e_0_ = _e4475;
                q8_u002e_sroa_u002e_10_u002e_0_ = _e4480;
            } else {
                let _e4490 = (_e4482 * 0.5f);
                let _e4492 = (sin(_e4490) / _e4482);
                let _e4493 = cos(_e4490);
                let _e4494 = (_e4322 * _e4492);
                let _e4495 = (_e4306 * _e4492);
                let _e4496 = (_e4298 * _e4492);
                let _e4503 = ((((_e4493 * _e4465) + (_e4494 * _e4480)) + (_e4495 * _e4475)) - (_e4496 * _e4470));
                let _e4510 = ((_e4496 * _e4465) + ((_e4495 * _e4480) + ((_e4493 * _e4470) - (_e4494 * _e4475))));
                let _e4517 = ((_e4496 * _e4480) + (((_e4493 * _e4475) + (_e4494 * _e4470)) - (_e4495 * _e4465)));
                let _e4524 = ((((_e4493 * _e4480) - (_e4494 * _e4465)) - (_e4495 * _e4470)) - (_e4496 * _e4475));
                let _e4532 = sqrt((dot(vec2<f32>(_e4503, _e4503), vec2<f32>(_e4510, _e4510)) + dot(vec2<f32>(_e4517, _e4517), vec2<f32>(_e4524, _e4524))));
                if (_e4532 > 0.000000001f) {
                    q8_u002e_sroa_u002e_0_u002e_0_ = (_e4503 / _e4532);
                    q8_u002e_sroa_u002e_6_u002e_0_ = (_e4510 / _e4532);
                    q8_u002e_sroa_u002e_8_u002e_0_ = (_e4517 / _e4532);
                    q8_u002e_sroa_u002e_10_u002e_0_ = (_e4524 / _e4532);
                } else {
                    q8_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    q8_u002e_sroa_u002e_6_u002e_0_ = 0f;
                    q8_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    q8_u002e_sroa_u002e_10_u002e_0_ = 1f;
                }
            }
            let _e4552 = q8_u002e_sroa_u002e_0_u002e_0_;
            let _e4554 = q8_u002e_sroa_u002e_6_u002e_0_;
            let _e4556 = q8_u002e_sroa_u002e_8_u002e_0_;
            let _e4558 = q8_u002e_sroa_u002e_10_u002e_0_;
            storage_0_6_[_e4431] = _e4552;
            storage_0_6_[(_e251 | 5u)] = _e4554;
            storage_0_6_[(_e251 | 6u)] = _e4556;
            storage_0_6_[(_e251 | 7u)] = _e4558;
        }
        if !((_e4141 <= 0.5f)) {
        } else {
            storage_0_2_[_e251] = 0f;
            storage_0_2_[_e256] = 0f;
            storage_0_2_[_e261] = 0f;
            storage_0_2_[(_e251 | 4u)] = 0f;
            storage_0_2_[(_e251 | 5u)] = 0f;
            storage_0_2_[(_e251 | 6u)] = 0f;
            storage_0_3_[global_invocation_id.x] = 0f;
        }
    } else {
        let _e4604 = (global_invocation_id.x << 3u);
        storage_0_2_[_e4604] = 0f;
        storage_0_2_[(_e4604 | 1u)] = 0f;
        storage_0_2_[(_e4604 | 2u)] = 0f;
        storage_0_2_[(_e4604 | 4u)] = 0f;
        storage_0_2_[(_e4604 | 5u)] = 0f;
        storage_0_2_[(_e4604 | 6u)] = 0f;
        storage_0_3_[global_invocation_id.x] = 0f;
    }
    return;
}
