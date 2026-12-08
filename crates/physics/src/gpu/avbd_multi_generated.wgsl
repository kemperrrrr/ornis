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
    var my_world_u002e_sroa_u002e_9_u002e_0_: f32;
    var my_world_u002e_sroa_u002e_6_u002e_0_: f32;
    var my_world_u002e_sroa_u002e_0_u002e_0_: f32;
    var other_world_u002e_sroa_u002e_18_u002e_1_: f32;
    var other_world_u002e_sroa_u002e_12_u002e_1_: f32;
    var other_world_u002e_sroa_u002e_0_u002e_1_: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_: f32;
    var t1_u002e_sroa_u002e_5_u002e_0_: f32;
    var t1_u002e_sroa_u002e_9_u002e_0_: f32;
    var spin_b_u002e_sroa_u002e_5_u002e_6_: f32;
    var spin_b_u002e_sroa_u002e_7_u002e_6_: f32;
    var spin_b_u002e_sroa_u002e_0_u002e_6_: f32;
    var spin_a_u002e_sroa_u002e_0_u002e_6_: f32;
    var spin_a_u002e_sroa_u002e_5_u002e_6_: f32;
    var spin_a_u002e_sroa_u002e_7_u002e_6_: f32;
    var spin_b_u002e_sroa_u002e_0_u002e_6_1: f32;
    var spin_b_u002e_sroa_u002e_5_u002e_6_1: f32;
    var spin_b_u002e_sroa_u002e_7_u002e_6_1: f32;
    var spin_a_u002e_sroa_u002e_0_u002e_6_1: f32;
    var spin_a_u002e_sroa_u002e_5_u002e_6_1: f32;
    var spin_a_u002e_sroa_u002e_7_u002e_6_1: f32;
    var spin_b_u002e_sroa_u002e_0_u002e_6_2: f32;
    var spin_b_u002e_sroa_u002e_5_u002e_6_2: f32;
    var spin_b_u002e_sroa_u002e_7_u002e_6_2: f32;
    var spin_a_u002e_sroa_u002e_0_u002e_6_2: f32;
    var spin_a_u002e_sroa_u002e_5_u002e_6_2: f32;
    var spin_a_u002e_sroa_u002e_7_u002e_6_2: f32;
    var spin_b_u002e_sroa_u002e_0_u002e_6_3: f32;
    var spin_b_u002e_sroa_u002e_5_u002e_6_3: f32;
    var spin_b_u002e_sroa_u002e_7_u002e_6_3: f32;
    var spin_a_u002e_sroa_u002e_0_u002e_6_3: f32;
    var spin_a_u002e_sroa_u002e_5_u002e_6_3: f32;
    var spin_a_u002e_sroa_u002e_7_u002e_6_3: f32;
    var spin_b_u002e_sroa_u002e_0_u002e_5_: f32;
    var spin_b_u002e_sroa_u002e_5_u002e_5_: f32;
    var spin_b_u002e_sroa_u002e_7_u002e_5_: f32;
    var spin_a_u002e_sroa_u002e_0_u002e_5_: f32;
    var spin_a_u002e_sroa_u002e_5_u002e_5_: f32;
    var spin_a_u002e_sroa_u002e_7_u002e_5_: f32;
    var spin_b_u002e_sroa_u002e_0_u002e_5_1: f32;
    var spin_b_u002e_sroa_u002e_5_u002e_5_1: f32;
    var spin_b_u002e_sroa_u002e_7_u002e_5_1: f32;
    var spin_a_u002e_sroa_u002e_0_u002e_5_1: f32;
    var spin_a_u002e_sroa_u002e_5_u002e_5_1: f32;
    var spin_a_u002e_sroa_u002e_7_u002e_5_1: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_: f32;
    var spin_u002e_sroa_u002e_7_u002e_0_: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _0_u002e_3_u002e_0_u002e_3_: f32;
    var _0_u002e_2_u002e_0_u002e_2_: f32;
    var _0_u002e_1_u002e_0_u002e_1_: f32;
    var _0_u002e_0_: f32;
    var _0_u002e_3_u002e_0_u002e_3_1: f32;
    var _0_u002e_2_u002e_0_u002e_2_1: f32;
    var _0_u002e_1_u002e_0_u002e_1_1: f32;
    var _0_u002e_0_1: f32;
    var _179_u002e_275_: f32;
    var _176_u002e_272_: f32;
    var _173_u002e_269_: f32;
    var _269_u002e_173_: f32;
    var _272_u002e_176_: f32;
    var _275_u002e_179_: f32;
    var q_a_u002e_sroa_u002e_0_u002e_0_u002e_in_u002e_sroa_u002e_speculated: f32;
    var q_a_u002e_sroa_u002e_3_u002e_0_: f32;
    var q_a_u002e_sroa_u002e_4_u002e_0_: f32;
    var q_a_u002e_sroa_u002e_5_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_0_u002e_0_u002e_in_u002e_sroa_u002e_speculated: f32;
    var q_b_u002e_sroa_u002e_3_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_4_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_5_u002e_0_: f32;
    var point_index_u002e_sroa_u002e_0_: u32;
    var _0_u002e_sink3154_: f32;
    var _0_u002e_sink3152_: f32;
    var r_side_u002e_sroa_u002e_6_u002e_0_: f32;
    var r_side_u002e_sroa_u002e_0_u002e_0_: f32;
    var r_side_u002e_sroa_u002e_10_u002e_0_: f32;
    var r_side_u002e_sroa_u002e_6_u002e_1_: f32;
    var r_side_u002e_sroa_u002e_0_u002e_1_: f32;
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
    var cn_u002e_sroa_u002e_0_u002e_1_: f32;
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
                    let _e792 = select(_e719, _e254, _e671);
                    let _e793 = select(_e264, _e729, _e671);
                    let _e794 = select(_e259, _e724, _e671);
                    let _e795 = select(_e254, _e719, _e671);
                    let _e796 = select(_e724, _e259, _e671);
                    let _e797 = select(_e729, _e264, _e671);
                    if _e671 {
                        _0_u002e_3_u002e_0_u002e_3_ = _e600;
                        _0_u002e_2_u002e_0_u002e_2_ = _e595;
                        _0_u002e_1_u002e_0_u002e_1_ = _e590;
                        _0_u002e_0_ = _e585;
                        _0_u002e_3_u002e_0_u002e_3_1 = _e786;
                        _0_u002e_2_u002e_0_u002e_2_1 = _e781;
                        _0_u002e_1_u002e_0_u002e_1_1 = _e776;
                        _0_u002e_0_1 = _e771;
                        _179_u002e_275_ = _e580;
                        _176_u002e_272_ = _e575;
                        _173_u002e_269_ = _e570;
                        _269_u002e_173_ = _e756;
                        _272_u002e_176_ = _e761;
                        _275_u002e_179_ = _e766;
                        q_a_u002e_sroa_u002e_0_u002e_0_u002e_in_u002e_sroa_u002e_speculated = _e269;
                        q_a_u002e_sroa_u002e_3_u002e_0_ = _e274;
                        q_a_u002e_sroa_u002e_4_u002e_0_ = _e279;
                        q_a_u002e_sroa_u002e_5_u002e_0_ = _e284;
                        q_b_u002e_sroa_u002e_0_u002e_0_u002e_in_u002e_sroa_u002e_speculated = _e734;
                        q_b_u002e_sroa_u002e_3_u002e_0_ = _e739;
                        q_b_u002e_sroa_u002e_4_u002e_0_ = _e744;
                        q_b_u002e_sroa_u002e_5_u002e_0_ = _e749;
                    } else {
                        _0_u002e_3_u002e_0_u002e_3_ = _e786;
                        _0_u002e_2_u002e_0_u002e_2_ = _e781;
                        _0_u002e_1_u002e_0_u002e_1_ = _e776;
                        _0_u002e_0_ = _e771;
                        _0_u002e_3_u002e_0_u002e_3_1 = _e600;
                        _0_u002e_2_u002e_0_u002e_2_1 = _e595;
                        _0_u002e_1_u002e_0_u002e_1_1 = _e590;
                        _0_u002e_0_1 = _e585;
                        _179_u002e_275_ = _e766;
                        _176_u002e_272_ = _e761;
                        _173_u002e_269_ = _e756;
                        _269_u002e_173_ = _e570;
                        _272_u002e_176_ = _e575;
                        _275_u002e_179_ = _e580;
                        q_a_u002e_sroa_u002e_0_u002e_0_u002e_in_u002e_sroa_u002e_speculated = _e734;
                        q_a_u002e_sroa_u002e_3_u002e_0_ = _e739;
                        q_a_u002e_sroa_u002e_4_u002e_0_ = _e744;
                        q_a_u002e_sroa_u002e_5_u002e_0_ = _e749;
                        q_b_u002e_sroa_u002e_0_u002e_0_u002e_in_u002e_sroa_u002e_speculated = _e269;
                        q_b_u002e_sroa_u002e_3_u002e_0_ = _e274;
                        q_b_u002e_sroa_u002e_4_u002e_0_ = _e279;
                        q_b_u002e_sroa_u002e_5_u002e_0_ = _e284;
                    }
                    let _e843 = _0_u002e_3_u002e_0_u002e_3_;
                    let _e845 = _0_u002e_2_u002e_0_u002e_2_;
                    let _e847 = _0_u002e_1_u002e_0_u002e_1_;
                    let _e849 = _0_u002e_0_;
                    let _e851 = _0_u002e_3_u002e_0_u002e_3_1;
                    let _e853 = _0_u002e_2_u002e_0_u002e_2_1;
                    let _e855 = _0_u002e_1_u002e_0_u002e_1_1;
                    let _e857 = _0_u002e_0_1;
                    let _e859 = _179_u002e_275_;
                    let _e861 = _176_u002e_272_;
                    let _e863 = _173_u002e_269_;
                    let _e865 = _269_u002e_173_;
                    let _e867 = _272_u002e_176_;
                    let _e869 = _275_u002e_179_;
                    let _e871 = q_a_u002e_sroa_u002e_0_u002e_0_u002e_in_u002e_sroa_u002e_speculated;
                    let _e873 = q_a_u002e_sroa_u002e_3_u002e_0_;
                    let _e875 = q_a_u002e_sroa_u002e_4_u002e_0_;
                    let _e877 = q_a_u002e_sroa_u002e_5_u002e_0_;
                    let _e879 = q_b_u002e_sroa_u002e_0_u002e_0_u002e_in_u002e_sroa_u002e_speculated;
                    let _e881 = q_b_u002e_sroa_u002e_3_u002e_0_;
                    let _e883 = q_b_u002e_sroa_u002e_4_u002e_0_;
                    let _e885 = q_b_u002e_sroa_u002e_5_u002e_0_;
                    let _e893 = storage_0_0_[(_e751 + 14u)];
                    let _e895 = (_e893 > 0.5f);
                    let _e900 = storage_0_0_[(_e751 + 15u)];
                    let _e905 = storage_0_0_[(_e751 + 4u)];
                    let _e910 = storage_0_0_[(_e751 + 5u)];
                    let _e915 = storage_0_0_[(_e751 + 6u)];
                    let _e918 = storage_0_0_[(_e22 + 4u)];
                    let _e921 = storage_0_0_[(_e22 + 5u)];
                    let _e924 = storage_0_0_[(_e22 + 6u)];
                    let _e933 = storage_0_0_[_e35];
                    let _e938 = storage_0_0_[(_e751 | 3u)];
                    let _e939 = (_e933 + _e938);
                    let _e942 = (abs(_e678) < 0.9f);
                    let _e945 = select(1f, 0f, _e942);
                    let _e948 = select(0f, 1f, _e942);
                    let _e952 = ((_e683 * 0f) - (_e688 * _e945));
                    let _e956 = ((_e688 * _e948) - (_e678 * 0f));
                    let _e959 = ((_e678 * _e945) - (_e683 * _e948));
                    let _e961 = length(vec3<f32>(_e952, _e956, _e959));
                    if (_e961 > 0.000000001f) {
                        t1_u002e_sroa_u002e_0_u002e_0_ = (_e952 / _e961);
                        t1_u002e_sroa_u002e_5_u002e_0_ = (_e956 / _e961);
                        t1_u002e_sroa_u002e_9_u002e_0_ = (_e959 / _e961);
                    } else {
                        t1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        t1_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        t1_u002e_sroa_u002e_9_u002e_0_ = 1f;
                    }
                    let _e977 = t1_u002e_sroa_u002e_0_u002e_0_;
                    let _e979 = t1_u002e_sroa_u002e_5_u002e_0_;
                    let _e981 = t1_u002e_sroa_u002e_9_u002e_0_;
                    let _e984 = ((_e688 * _e979) - (_e683 * _e981));
                    let _e987 = ((_e678 * _e981) - (_e688 * _e977));
                    let _e990 = ((_e683 * _e977) - (_e678 * _e979));
                    if (_e791 == 0u) {
                    } else {
                        let _e993 = (_e714 == _e664);
                        let _e1002 = select(1f, -1f, _e671);
                        let _e1017 = ((_e875 * _e847) + (((_e871 * _e843) - (_e877 * _e849)) - (_e873 * _e845)));
                        let _e1024 = ((((_e871 * _e845) - (_e877 * _e847)) + (_e873 * _e843)) - (_e875 * _e849));
                        let _e1031 = ((_e875 * _e843) + ((_e873 * _e849) + ((_e871 * -(_e847)) - (_e877 * _e845))));
                        let _e1040 = (((_e875 * _e845) + ((_e873 * _e847) + ((_e871 * _e849) + (_e877 * _e843)))) < 0f);
                        let _e1044 = select(_e1031, -(_e1031), _e1040);
                        let _e1045 = select(_e1024, -(_e1024), _e1040);
                        let _e1046 = select(_e1017, -(_e1017), _e1040);
                        let _e1054 = ((_e883 * _e855) + (((_e879 * _e851) - (_e885 * _e857)) - (_e881 * _e853)));
                        let _e1061 = ((((_e879 * _e853) - (_e885 * _e855)) + (_e881 * _e851)) - (_e883 * _e857));
                        let _e1068 = ((_e883 * _e851) + ((_e881 * _e857) + ((_e879 * -(_e855)) - (_e885 * _e853))));
                        let _e1077 = (((_e883 * _e853) + ((_e881 * _e855) + ((_e879 * _e857) + (_e885 * _e851)))) < 0f);
                        let _e1081 = select(_e1068, -(_e1068), _e1077);
                        let _e1082 = select(_e1061, -(_e1061), _e1077);
                        let _e1083 = select(_e1054, -(_e1054), _e1077);
                        let _e1097 = ((_e875 * _e847) + (((_e871 * _e843) - (_e877 * _e849)) - (_e873 * _e845)));
                        let _e1104 = ((((_e871 * _e845) - (_e877 * _e847)) + (_e873 * _e843)) - (_e875 * _e849));
                        let _e1111 = ((_e875 * _e843) + ((_e873 * _e849) + ((_e871 * -(_e847)) - (_e877 * _e845))));
                        let _e1120 = (((_e875 * _e845) + ((_e873 * _e847) + ((_e871 * _e849) + (_e877 * _e843)))) < 0f);
                        let _e1124 = select(_e1111, -(_e1111), _e1120);
                        let _e1125 = select(_e1104, -(_e1104), _e1120);
                        let _e1126 = select(_e1097, -(_e1097), _e1120);
                        let _e1134 = ((_e883 * _e855) + (((_e879 * _e851) - (_e885 * _e857)) - (_e881 * _e853)));
                        let _e1141 = ((((_e879 * _e853) - (_e885 * _e855)) + (_e881 * _e851)) - (_e883 * _e857));
                        let _e1148 = ((_e883 * _e851) + ((_e881 * _e857) + ((_e879 * -(_e855)) - (_e885 * _e853))));
                        let _e1157 = (((_e883 * _e853) + ((_e881 * _e855) + ((_e879 * _e857) + (_e885 * _e851)))) < 0f);
                        let _e1161 = select(_e1148, -(_e1148), _e1157);
                        let _e1162 = select(_e1141, -(_e1141), _e1157);
                        let _e1163 = select(_e1134, -(_e1134), _e1157);
                        let _e1177 = ((_e875 * _e847) + (((_e871 * _e843) - (_e877 * _e849)) - (_e873 * _e845)));
                        let _e1184 = ((((_e871 * _e845) - (_e877 * _e847)) + (_e873 * _e843)) - (_e875 * _e849));
                        let _e1191 = ((_e875 * _e843) + ((_e873 * _e849) + ((_e871 * -(_e847)) - (_e877 * _e845))));
                        let _e1200 = (((_e875 * _e845) + ((_e873 * _e847) + ((_e871 * _e849) + (_e877 * _e843)))) < 0f);
                        let _e1204 = select(_e1191, -(_e1191), _e1200);
                        let _e1205 = select(_e1184, -(_e1184), _e1200);
                        let _e1206 = select(_e1177, -(_e1177), _e1200);
                        let _e1214 = ((_e883 * _e855) + (((_e879 * _e851) - (_e885 * _e857)) - (_e881 * _e853)));
                        let _e1221 = ((((_e879 * _e853) - (_e885 * _e855)) + (_e881 * _e851)) - (_e883 * _e857));
                        let _e1228 = ((_e883 * _e851) + ((_e881 * _e857) + ((_e879 * -(_e855)) - (_e885 * _e853))));
                        let _e1237 = (((_e883 * _e853) + ((_e881 * _e855) + ((_e879 * _e857) + (_e885 * _e851)))) < 0f);
                        let _e1241 = select(_e1228, -(_e1228), _e1237);
                        let _e1242 = select(_e1221, -(_e1221), _e1237);
                        let _e1243 = select(_e1214, -(_e1214), _e1237);
                        let _e1244 = (_e792 - _e863);
                        let _e1245 = (_e796 - _e861);
                        let _e1246 = (_e797 - _e859);
                        let _e1247 = (_e795 - _e865);
                        let _e1248 = (_e794 - _e867);
                        let _e1249 = (_e793 - _e869);
                        let _e1250 = (_e789 * _e678);
                        let _e1251 = (_e789 * _e683);
                        let _e1252 = (_e789 * _e688);
                        let _e1253 = (_e789 * _e977);
                        let _e1254 = (_e789 * _e979);
                        let _e1255 = (_e789 * _e981);
                        let _e1256 = (_e789 * _e984);
                        let _e1257 = (_e789 * _e987);
                        let _e1258 = (_e789 * _e990);
                        let _e1266 = ((_e875 * _e847) + (((_e871 * _e843) - (_e877 * _e849)) - (_e873 * _e845)));
                        let _e1273 = ((((_e871 * _e845) - (_e877 * _e847)) + (_e873 * _e843)) - (_e875 * _e849));
                        let _e1280 = ((_e875 * _e843) + ((_e873 * _e849) + ((_e871 * -(_e847)) - (_e877 * _e845))));
                        let _e1289 = (((_e875 * _e845) + ((_e873 * _e847) + ((_e871 * _e849) + (_e877 * _e843)))) < 0f);
                        let _e1293 = select(_e1280, -(_e1280), _e1289);
                        let _e1294 = select(_e1273, -(_e1273), _e1289);
                        let _e1295 = select(_e1266, -(_e1266), _e1289);
                        let _e1303 = ((_e883 * _e855) + (((_e879 * _e851) - (_e885 * _e857)) - (_e881 * _e853)));
                        let _e1310 = ((((_e879 * _e853) - (_e885 * _e855)) + (_e881 * _e851)) - (_e883 * _e857));
                        let _e1317 = ((_e883 * _e851) + ((_e881 * _e857) + ((_e879 * -(_e855)) - (_e885 * _e853))));
                        let _e1326 = (((_e883 * _e853) + ((_e881 * _e855) + ((_e879 * _e857) + (_e885 * _e851)))) < 0f);
                        let _e1330 = select(_e1317, -(_e1317), _e1326);
                        let _e1331 = select(_e1310, -(_e1310), _e1326);
                        let _e1332 = select(_e1303, -(_e1303), _e1326);
                        let _e1340 = ((_e875 * _e847) + (((_e871 * _e843) - (_e877 * _e849)) - (_e873 * _e845)));
                        let _e1347 = ((((_e871 * _e845) - (_e877 * _e847)) + (_e873 * _e843)) - (_e875 * _e849));
                        let _e1354 = ((_e875 * _e843) + ((_e873 * _e849) + ((_e871 * -(_e847)) - (_e877 * _e845))));
                        let _e1363 = (((_e875 * _e845) + ((_e873 * _e847) + ((_e871 * _e849) + (_e877 * _e843)))) < 0f);
                        let _e1367 = select(_e1354, -(_e1354), _e1363);
                        let _e1368 = select(_e1347, -(_e1347), _e1363);
                        let _e1369 = select(_e1340, -(_e1340), _e1363);
                        let _e1377 = ((_e883 * _e855) + (((_e879 * _e851) - (_e885 * _e857)) - (_e881 * _e853)));
                        let _e1384 = ((((_e879 * _e853) - (_e885 * _e855)) + (_e881 * _e851)) - (_e883 * _e857));
                        let _e1391 = ((_e883 * _e851) + ((_e881 * _e857) + ((_e879 * -(_e855)) - (_e885 * _e853))));
                        let _e1400 = (((_e883 * _e853) + ((_e881 * _e855) + ((_e879 * _e857) + (_e885 * _e851)))) < 0f);
                        let _e1404 = select(_e1391, -(_e1391), _e1400);
                        let _e1405 = select(_e1384, -(_e1384), _e1400);
                        let _e1406 = select(_e1377, -(_e1377), _e1400);
                        let _e1419 = ((((1f / _e939) * 2f) / _e446) / f32(_e791));
                        let _e1423 = select(_e1419, 10000000000f, (_e1419 > 10000000000f));
                        let _e1424 = (_e789 * _e678);
                        let _e1425 = (_e789 * _e683);
                        let _e1426 = (_e789 * _e688);
                        point_index_u002e_sroa_u002e_0_ = 0u;
                        loop {
                            let _e1436 = point_index_u002e_sroa_u002e_0_;
                            let _e1440 = (((_e1436 + u32(_e708)) << 4u) + _e612);
                            let _e1443 = storage_0_7_[_e1440];
                            let _e1448 = storage_0_7_[(_e1440 + 1u)];
                            let _e1453 = storage_0_7_[(_e1440 + 2u)];
                            let _e1458 = storage_0_7_[(_e1440 + 3u)];
                            let _e1463 = storage_0_7_[(_e1440 + 4u)];
                            let _e1468 = storage_0_7_[(_e1440 + 5u)];
                            let _e1473 = storage_0_7_[(_e1440 + 6u)];
                            let _e1478 = storage_0_7_[(_e1440 + 7u)];
                            let _e1483 = storage_0_7_[(_e1440 + 8u)];
                            let _e1488 = storage_0_7_[(_e1440 + 9u)];
                            let _e1493 = storage_0_7_[(_e1440 + 10u)];
                            let _e1498 = storage_0_7_[(_e1440 + 11u)];
                            let _e1499 = select(_e1468, _e1453, _e671);
                            let _e1500 = select(_e1463, _e1448, _e671);
                            let _e1501 = select(_e1458, _e1443, _e671);
                            if _e895 {
                                other_world_u002e_sroa_u002e_18_u002e_1_ = (_e789 * (_e688 * _e900));
                                other_world_u002e_sroa_u002e_12_u002e_1_ = (_e789 * (_e683 * _e900));
                                other_world_u002e_sroa_u002e_0_u002e_1_ = (_e789 * (_e678 * _e900));
                            } else {
                                let _e1505 = select(_e1458, _e1443, _e993);
                                let _e1506 = select(_e1463, _e1448, _e993);
                                let _e1507 = select(_e1468, _e1453, _e993);
                                let _e1512 = ((_e1505 * _e749) + ((_e1507 * _e739) - (_e1506 * _e744)));
                                let _e1517 = ((_e1506 * _e749) + ((_e1505 * _e744) - (_e1507 * _e734)));
                                let _e1522 = ((_e1507 * _e749) + ((_e1506 * _e734) - (_e1505 * _e739)));
                                other_world_u002e_sroa_u002e_18_u002e_1_ = (_e1507 + (((_e734 * _e1517) - (_e739 * _e1512)) * 2f));
                                other_world_u002e_sroa_u002e_12_u002e_1_ = (_e1506 + (((_e744 * _e1512) - (_e734 * _e1522)) * 2f));
                                other_world_u002e_sroa_u002e_0_u002e_1_ = (_e1505 + (((_e739 * _e1522) - (_e744 * _e1517)) * 2f));
                            }
                            let _e1545 = other_world_u002e_sroa_u002e_18_u002e_1_;
                            let _e1547 = other_world_u002e_sroa_u002e_12_u002e_1_;
                            let _e1549 = other_world_u002e_sroa_u002e_0_u002e_1_;
                            if _e606 {
                                my_world_u002e_sroa_u002e_9_u002e_0_ = (_e1002 * (_e565 * _e688));
                                my_world_u002e_sroa_u002e_6_u002e_0_ = (_e1002 * (_e565 * _e683));
                                my_world_u002e_sroa_u002e_0_u002e_0_ = (_e1002 * (_e565 * _e678));
                            } else {
                                let _e1557 = ((_e1501 * _e284) + ((_e1499 * _e274) - (_e1500 * _e279)));
                                let _e1562 = ((_e1500 * _e284) + ((_e1501 * _e279) - (_e1499 * _e269)));
                                let _e1567 = ((_e1499 * _e284) + ((_e1500 * _e269) - (_e1501 * _e274)));
                                my_world_u002e_sroa_u002e_9_u002e_0_ = (_e1499 + (((_e269 * _e1562) - (_e274 * _e1557)) * 2f));
                                my_world_u002e_sroa_u002e_6_u002e_0_ = (_e1500 + (((_e279 * _e1557) - (_e269 * _e1567)) * 2f));
                                my_world_u002e_sroa_u002e_0_u002e_0_ = (_e1501 + (((_e274 * _e1567) - (_e279 * _e1562)) * 2f));
                            }
                            let _e1590 = my_world_u002e_sroa_u002e_9_u002e_0_;
                            let _e1592 = my_world_u002e_sroa_u002e_6_u002e_0_;
                            let _e1594 = my_world_u002e_sroa_u002e_0_u002e_0_;
                            let _e1595 = select(_e1590, _e1545, _e671);
                            let _e1596 = select(_e1592, _e1547, _e671);
                            let _e1597 = select(_e1594, _e1549, _e671);
                            let _e1598 = select(_e1549, _e1594, _e671);
                            let _e1599 = select(_e1547, _e1592, _e671);
                            let _e1600 = select(_e1545, _e1590, _e671);
                            if !((_e703 <= 0f)) {
                                if _e671 {
                                    let _e1602 = length(vec3<f32>(_e1369, _e1368, _e1367));
                                    if (_e1602 < 0.000000001f) {
                                        spin_a_u002e_sroa_u002e_0_u002e_6_1 = 0f;
                                        spin_a_u002e_sroa_u002e_5_u002e_6_1 = 0f;
                                        spin_a_u002e_sroa_u002e_7_u002e_6_1 = 0f;
                                    } else {
                                        let _e1619 = ((1.5707964f - acos(select(_e1602, 1f, (_e1602 > 1f)))) * 2f);
                                        spin_a_u002e_sroa_u002e_0_u002e_6_1 = ((_e1369 * _e1619) / _e1602);
                                        spin_a_u002e_sroa_u002e_5_u002e_6_1 = ((_e1368 * _e1619) / _e1602);
                                        spin_a_u002e_sroa_u002e_7_u002e_6_1 = ((_e1367 * _e1619) / _e1602);
                                    }
                                    let _e1630 = spin_a_u002e_sroa_u002e_0_u002e_6_1;
                                    let _e1632 = spin_a_u002e_sroa_u002e_5_u002e_6_1;
                                    let _e1634 = spin_a_u002e_sroa_u002e_7_u002e_6_1;
                                    let _e1636 = length(vec3<f32>(_e1406, _e1405, _e1404));
                                    if (_e1636 < 0.000000001f) {
                                        spin_b_u002e_sroa_u002e_0_u002e_6_1 = 0f;
                                        spin_b_u002e_sroa_u002e_5_u002e_6_1 = 0f;
                                        spin_b_u002e_sroa_u002e_7_u002e_6_1 = 0f;
                                    } else {
                                        let _e1653 = ((1.5707964f - acos(select(_e1636, 1f, (_e1636 > 1f)))) * 2f);
                                        spin_b_u002e_sroa_u002e_0_u002e_6_1 = ((_e1406 * _e1653) / _e1636);
                                        spin_b_u002e_sroa_u002e_5_u002e_6_1 = ((_e1405 * _e1653) / _e1636);
                                        spin_b_u002e_sroa_u002e_7_u002e_6_1 = ((_e1404 * _e1653) / _e1636);
                                    }
                                    let _e1664 = spin_b_u002e_sroa_u002e_0_u002e_6_1;
                                    let _e1666 = spin_b_u002e_sroa_u002e_5_u002e_6_1;
                                    let _e1668 = spin_b_u002e_sroa_u002e_7_u002e_6_1;
                                    _0_u002e_sink3154_ = dot(vec3<f32>(((_e688 * _e1599) - (_e683 * _e1600)), ((_e678 * _e1600) - (_e688 * _e1598)), ((_e683 * _e1598) - (_e678 * _e1599))), vec3<f32>(_e1630, _e1632, _e1634));
                                    _0_u002e_sink3152_ = dot(vec3<f32>(((_e688 * _e1596) - (_e683 * _e1595)), ((_e678 * _e1595) - (_e688 * _e1597)), ((_e683 * _e1597) - (_e678 * _e1596))), vec3<f32>(_e1664, _e1666, _e1668));
                                    r_side_u002e_sroa_u002e_6_u002e_0_ = _e1599;
                                    r_side_u002e_sroa_u002e_0_u002e_0_ = _e1598;
                                    r_side_u002e_sroa_u002e_10_u002e_0_ = _e1600;
                                } else {
                                    let _e1699 = length(vec3<f32>(_e1295, _e1294, _e1293));
                                    if (_e1699 < 0.000000001f) {
                                        spin_a_u002e_sroa_u002e_0_u002e_6_ = 0f;
                                        spin_a_u002e_sroa_u002e_5_u002e_6_ = 0f;
                                        spin_a_u002e_sroa_u002e_7_u002e_6_ = 0f;
                                    } else {
                                        let _e1716 = ((1.5707964f - acos(select(_e1699, 1f, (_e1699 > 1f)))) * 2f);
                                        spin_a_u002e_sroa_u002e_0_u002e_6_ = ((_e1295 * _e1716) / _e1699);
                                        spin_a_u002e_sroa_u002e_5_u002e_6_ = ((_e1294 * _e1716) / _e1699);
                                        spin_a_u002e_sroa_u002e_7_u002e_6_ = ((_e1293 * _e1716) / _e1699);
                                    }
                                    let _e1727 = spin_a_u002e_sroa_u002e_0_u002e_6_;
                                    let _e1729 = spin_a_u002e_sroa_u002e_5_u002e_6_;
                                    let _e1731 = spin_a_u002e_sroa_u002e_7_u002e_6_;
                                    let _e1733 = length(vec3<f32>(_e1332, _e1331, _e1330));
                                    if (_e1733 < 0.000000001f) {
                                        spin_b_u002e_sroa_u002e_5_u002e_6_ = 0f;
                                        spin_b_u002e_sroa_u002e_7_u002e_6_ = 0f;
                                        spin_b_u002e_sroa_u002e_0_u002e_6_ = 0f;
                                    } else {
                                        let _e1750 = ((1.5707964f - acos(select(_e1733, 1f, (_e1733 > 1f)))) * 2f);
                                        spin_b_u002e_sroa_u002e_5_u002e_6_ = ((_e1331 * _e1750) / _e1733);
                                        spin_b_u002e_sroa_u002e_7_u002e_6_ = ((_e1330 * _e1750) / _e1733);
                                        spin_b_u002e_sroa_u002e_0_u002e_6_ = ((_e1332 * _e1750) / _e1733);
                                    }
                                    let _e1761 = spin_b_u002e_sroa_u002e_5_u002e_6_;
                                    let _e1763 = spin_b_u002e_sroa_u002e_7_u002e_6_;
                                    let _e1765 = spin_b_u002e_sroa_u002e_0_u002e_6_;
                                    _0_u002e_sink3154_ = dot(vec3<f32>(((_e688 * _e1599) - (_e683 * _e1600)), ((_e678 * _e1600) - (_e688 * _e1598)), ((_e683 * _e1598) - (_e678 * _e1599))), vec3<f32>(_e1727, _e1729, _e1731));
                                    _0_u002e_sink3152_ = dot(vec3<f32>(((_e688 * _e1596) - (_e683 * _e1595)), ((_e678 * _e1595) - (_e688 * _e1597)), ((_e683 * _e1597) - (_e678 * _e1596))), vec3<f32>(_e1765, _e1761, _e1763));
                                    r_side_u002e_sroa_u002e_6_u002e_0_ = _e1596;
                                    r_side_u002e_sroa_u002e_0_u002e_0_ = _e1597;
                                    r_side_u002e_sroa_u002e_10_u002e_0_ = _e1595;
                                }
                                let _e1796 = _0_u002e_sink3154_;
                                let _e1798 = _0_u002e_sink3152_;
                                let _e1800 = r_side_u002e_sroa_u002e_6_u002e_0_;
                                let _e1802 = r_side_u002e_sroa_u002e_0_u002e_0_;
                                let _e1804 = r_side_u002e_sroa_u002e_10_u002e_0_;
                                let _e1824 = (dot(vec3<f32>(_e678, _e683, _e688), vec3<f32>((((_e792 - _e863) + (_e678 * _e1796)) - ((_e795 - _e865) + (_e678 * _e1798))), (((_e796 - _e861) + (_e683 * _e1796)) - ((_e794 - _e867) + (_e683 * _e1798))), (((_e797 - _e859) + (_e688 * _e1796)) - ((_e793 - _e869) + (_e688 * _e1798))))) + 0f);
                                let _e1827 = dot(vec3<f32>((select(_e918, _e905, _e671) - select(_e905, _e918, _e671)), (select(_e921, _e910, _e671) - select(_e910, _e921, _e671)), (select(_e924, _e915, _e671) - select(_e915, _e924, _e671))), vec3<f32>(_e678, _e683, _e688));
                                if (_e703 > (_e33 * select(0f, _e1827, (_e1827 > 0f)))) {
                                } else {
                                    if (!((_e939 <= 0.000000001f)) & !((abs(_e1824) < 0.0000001f))) {
                                        let _e1839 = (_e1423 * _e1824);
                                        let _e1843 = select(_e1839, 0f, (_e1839 > 0f));
                                        na[0u] = bitcast<u32>(_e1424);
                                        na[(0u + 1u)] = bitcast<u32>(_e1425);
                                        na[(0u + 2u)] = bitcast<u32>(_e1426);
                                        let _e1855 = ((_e1426 * _e1800) - (_e1425 * _e1804));
                                        let _e1858 = ((_e1424 * _e1804) - (_e1426 * _e1802));
                                        let _e1861 = ((_e1425 * _e1802) - (_e1424 * _e1800));
                                        ta[0u] = bitcast<u32>(_e1855);
                                        ta[(0u + 1u)] = bitcast<u32>(_e1858);
                                        ta[(0u + 2u)] = bitcast<u32>(_e1861);
                                        x_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                        loop {
                                            let _e1874 = x_u002e_sroa_u002e_0_u002e_0_;
                                            let _e1878 = ta[(0u + _e1874)];
                                            let _e1880 = (_e1423 * bitcast<f32>(_e1878));
                                            let _e1885 = (0u + ((_e1874 * 24u) / 4u));
                                            let _e1887 = (_e1885 + 18u);
                                            let _e1891 = na[(0u + _e1874)];
                                            let _e1893 = (_e1423 * bitcast<f32>(_e1891));
                                            let _e1898 = (0u + ((_e1874 * 24u) / 4u));
                                            let _e1901 = h[_e1898];
                                            h[_e1898] = bitcast<u32>(((_e1893 * _e1424) + bitcast<f32>(_e1901)));
                                            let _e1909 = (_e1885 + 21u);
                                            let _e1912 = h[_e1909];
                                            h[_e1909] = bitcast<u32>(((_e1880 * _e1855) + bitcast<f32>(_e1912)));
                                            let _e1920 = (_e1898 + 3u);
                                            let _e1923 = h[_e1920];
                                            h[_e1920] = bitcast<u32>(((_e1893 * _e1855) + bitcast<f32>(_e1923)));
                                            let _e1932 = h[_e1887];
                                            h[_e1887] = bitcast<u32>(((_e1424 * _e1880) + bitcast<f32>(_e1932)));
                                            let _e1940 = (_e1898 + 1u);
                                            let _e1943 = h[_e1940];
                                            h[_e1940] = bitcast<u32>(((_e1893 * _e1425) + bitcast<f32>(_e1943)));
                                            let _e1951 = (_e1885 + 22u);
                                            let _e1954 = h[_e1951];
                                            h[_e1951] = bitcast<u32>(((_e1880 * _e1858) + bitcast<f32>(_e1954)));
                                            let _e1962 = (_e1898 + 4u);
                                            let _e1965 = h[_e1962];
                                            h[_e1962] = bitcast<u32>(((_e1893 * _e1858) + bitcast<f32>(_e1965)));
                                            let _e1973 = (_e1885 + 19u);
                                            let _e1976 = h[_e1973];
                                            h[_e1973] = bitcast<u32>(((_e1425 * _e1880) + bitcast<f32>(_e1976)));
                                            let _e1984 = (_e1898 + 2u);
                                            let _e1987 = h[_e1984];
                                            h[_e1984] = bitcast<u32>(((_e1893 * _e1426) + bitcast<f32>(_e1987)));
                                            let _e1995 = (_e1885 + 23u);
                                            let _e1998 = h[_e1995];
                                            h[_e1995] = bitcast<u32>(((_e1880 * _e1861) + bitcast<f32>(_e1998)));
                                            let _e2006 = (_e1898 + 5u);
                                            let _e2009 = h[_e2006];
                                            h[_e2006] = bitcast<u32>(((_e1893 * _e1861) + bitcast<f32>(_e2009)));
                                            let _e2017 = (_e1885 + 20u);
                                            let _e2020 = h[_e2017];
                                            h[_e2017] = bitcast<u32>(((_e1426 * _e1880) + bitcast<f32>(_e2020)));
                                            let _e2030 = na[(0u + _e1874)];
                                            let _e2033 = (0u + _e1874);
                                            let _e2036 = b[_e2033];
                                            b[_e2033] = bitcast<u32>((bitcast<f32>(_e2036) + (_e1843 * bitcast<f32>(_e2030))));
                                            let _e2045 = ta[(0u + _e1874)];
                                            let _e2049 = (_e2033 + 3u);
                                            let _e2052 = b[_e2049];
                                            b[_e2049] = bitcast<u32>((bitcast<f32>(_e2052) + (_e1843 * bitcast<f32>(_e2045))));
                                            let _e2059 = (_e1874 + 1u);
                                            if (_e2059 == 3u) {
                                                break;
                                            } else {
                                                x_u002e_sroa_u002e_0_u002e_0_ = _e2059;
                                                continue;
                                            }
                                        }
                                    }
                                }
                            } else {
                                if (_e606 | _e895) {
                                    c0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e703;
                                } else {
                                    let _e2068 = ((_e843 * _e1443) + ((_e847 * _e1453) - (_e845 * _e1448)));
                                    let _e2073 = ((_e843 * _e1448) + ((_e845 * _e1443) - (_e849 * _e1453)));
                                    let _e2078 = (((_e849 * _e1448) - (_e847 * _e1443)) + (_e843 * _e1453));
                                    let _e2101 = (((_e1468 * _e855) - (_e1463 * _e853)) + (_e1458 * _e851));
                                    let _e2106 = (((_e1458 * _e853) - (_e1468 * _e857)) + (_e1463 * _e851));
                                    let _e2111 = (((_e1463 * _e857) - (_e1458 * _e855)) + (_e1468 * _e851));
                                    c0_u002e_sroa_u002e_0_u002e_0_u002e_in = dot(vec3<f32>(_e678, _e683, _e688), vec3<f32>((((_e863 + (_e1443 + (((_e847 * _e2078) - (_e845 * _e2073)) * 2f))) - _e865) - (_e1458 + (((_e855 * _e2111) - (_e853 * _e2106)) * 2f))), (((_e861 + (_e1448 + (((_e845 * _e2068) - (_e849 * _e2078)) * 2f))) - _e867) - (_e1463 + (((_e853 * _e2101) - (_e857 * _e2111)) * 2f))), (((_e859 + (_e1453 + (((_e849 * _e2073) - (_e847 * _e2068)) * 2f))) - _e869) - (_e1468 + (((_e857 * _e2106) - (_e855 * _e2101)) * 2f)))));
                                }
                                let _e2144 = c0_u002e_sroa_u002e_0_u002e_0_u002e_in;
                                let _e2146 = (_e2144 + 0.01f);
                                if _e671 {
                                    let _e2148 = length(vec3<f32>(_e1126, _e1125, _e1124));
                                    if (_e2148 < 0.000000001f) {
                                        spin_a_u002e_sroa_u002e_0_u002e_6_3 = 0f;
                                        spin_a_u002e_sroa_u002e_5_u002e_6_3 = 0f;
                                        spin_a_u002e_sroa_u002e_7_u002e_6_3 = 0f;
                                    } else {
                                        let _e2165 = ((1.5707964f - acos(select(_e2148, 1f, (_e2148 > 1f)))) * 2f);
                                        spin_a_u002e_sroa_u002e_0_u002e_6_3 = ((_e1126 * _e2165) / _e2148);
                                        spin_a_u002e_sroa_u002e_5_u002e_6_3 = ((_e1125 * _e2165) / _e2148);
                                        spin_a_u002e_sroa_u002e_7_u002e_6_3 = ((_e1124 * _e2165) / _e2148);
                                    }
                                    let _e2176 = spin_a_u002e_sroa_u002e_0_u002e_6_3;
                                    let _e2178 = spin_a_u002e_sroa_u002e_5_u002e_6_3;
                                    let _e2180 = spin_a_u002e_sroa_u002e_7_u002e_6_3;
                                    let _e2182 = length(vec3<f32>(_e1163, _e1162, _e1161));
                                    if (_e2182 < 0.000000001f) {
                                        spin_b_u002e_sroa_u002e_0_u002e_6_3 = 0f;
                                        spin_b_u002e_sroa_u002e_5_u002e_6_3 = 0f;
                                        spin_b_u002e_sroa_u002e_7_u002e_6_3 = 0f;
                                    } else {
                                        let _e2199 = ((1.5707964f - acos(select(_e2182, 1f, (_e2182 > 1f)))) * 2f);
                                        spin_b_u002e_sroa_u002e_0_u002e_6_3 = ((_e1163 * _e2199) / _e2182);
                                        spin_b_u002e_sroa_u002e_5_u002e_6_3 = ((_e1162 * _e2199) / _e2182);
                                        spin_b_u002e_sroa_u002e_7_u002e_6_3 = ((_e1161 * _e2199) / _e2182);
                                    }
                                    let _e2210 = spin_b_u002e_sroa_u002e_0_u002e_6_3;
                                    let _e2212 = spin_b_u002e_sroa_u002e_5_u002e_6_3;
                                    let _e2214 = spin_b_u002e_sroa_u002e_7_u002e_6_3;
                                    let _e2235 = dot(vec3<f32>(((_e688 * _e1599) - (_e683 * _e1600)), ((_e678 * _e1600) - (_e688 * _e1598)), ((_e683 * _e1598) - (_e678 * _e1599))), vec3<f32>(_e2176, _e2178, _e2180));
                                    let _e2238 = dot(vec3<f32>(((_e688 * _e1596) - (_e683 * _e1595)), ((_e678 * _e1595) - (_e688 * _e1597)), ((_e683 * _e1597) - (_e678 * _e1596))), vec3<f32>(_e2210, _e2212, _e2214));
                                    let _e2273 = (dot(vec3<f32>(((_e792 + _e1598) - (_e795 + _e1597)), ((_e796 + _e1599) - (_e794 + _e1596)), ((_e797 + _e1600) - (_e793 + _e1595))), vec3<f32>(_e678, _e683, _e688)) * 0.5f);
                                    let _e2274 = (_e678 * _e2273);
                                    let _e2275 = (_e1598 - _e2274);
                                    let _e2276 = (_e683 * _e2273);
                                    let _e2277 = (_e1599 - _e2276);
                                    let _e2278 = (_e688 * _e2273);
                                    let _e2279 = (_e1600 - _e2278);
                                    r_side_u002e_sroa_u002e_6_u002e_1_ = _e1599;
                                    r_side_u002e_sroa_u002e_0_u002e_1_ = _e1598;
                                    r_side_u002e_sroa_u002e_10_u002e_1_ = _e1600;
                                    ra_f_u002e_sroa_u002e_0_u002e_0_ = _e2275;
                                    ra_f_u002e_sroa_u002e_8_u002e_0_ = _e2277;
                                    ra_f_u002e_sroa_u002e_11_u002e_0_ = _e2279;
                                    rb_f_u002e_sroa_u002e_0_u002e_0_ = (_e1597 + _e2274);
                                    rb_f_u002e_sroa_u002e_8_u002e_0_ = (_e1596 + _e2276);
                                    rb_f_u002e_sroa_u002e_11_u002e_0_ = (_e1595 + _e2278);
                                    r_side_f_u002e_sroa_u002e_0_u002e_0_ = _e2275;
                                    r_side_f_u002e_sroa_u002e_4_u002e_0_ = _e2277;
                                    r_side_f_u002e_sroa_u002e_7_u002e_0_ = _e2279;
                                    cn_u002e_sroa_u002e_0_u002e_1_ = ((_e2146 * 0.00999999f) + dot(vec3<f32>(_e678, _e683, _e688), vec3<f32>((((_e792 - _e863) + (_e678 * _e2235)) - ((_e795 - _e865) + (_e678 * _e2238))), (((_e796 - _e861) + (_e683 * _e2235)) - ((_e794 - _e867) + (_e683 * _e2238))), (((_e797 - _e859) + (_e688 * _e2235)) - ((_e793 - _e869) + (_e688 * _e2238))))));
                                } else {
                                    let _e2297 = length(vec3<f32>(_e1046, _e1045, _e1044));
                                    if (_e2297 < 0.000000001f) {
                                        spin_a_u002e_sroa_u002e_0_u002e_6_2 = 0f;
                                        spin_a_u002e_sroa_u002e_5_u002e_6_2 = 0f;
                                        spin_a_u002e_sroa_u002e_7_u002e_6_2 = 0f;
                                    } else {
                                        let _e2314 = ((1.5707964f - acos(select(_e2297, 1f, (_e2297 > 1f)))) * 2f);
                                        spin_a_u002e_sroa_u002e_0_u002e_6_2 = ((_e1046 * _e2314) / _e2297);
                                        spin_a_u002e_sroa_u002e_5_u002e_6_2 = ((_e1045 * _e2314) / _e2297);
                                        spin_a_u002e_sroa_u002e_7_u002e_6_2 = ((_e1044 * _e2314) / _e2297);
                                    }
                                    let _e2325 = spin_a_u002e_sroa_u002e_0_u002e_6_2;
                                    let _e2327 = spin_a_u002e_sroa_u002e_5_u002e_6_2;
                                    let _e2329 = spin_a_u002e_sroa_u002e_7_u002e_6_2;
                                    let _e2331 = length(vec3<f32>(_e1083, _e1082, _e1081));
                                    if (_e2331 < 0.000000001f) {
                                        spin_b_u002e_sroa_u002e_0_u002e_6_2 = 0f;
                                        spin_b_u002e_sroa_u002e_5_u002e_6_2 = 0f;
                                        spin_b_u002e_sroa_u002e_7_u002e_6_2 = 0f;
                                    } else {
                                        let _e2348 = ((1.5707964f - acos(select(_e2331, 1f, (_e2331 > 1f)))) * 2f);
                                        spin_b_u002e_sroa_u002e_0_u002e_6_2 = ((_e1083 * _e2348) / _e2331);
                                        spin_b_u002e_sroa_u002e_5_u002e_6_2 = ((_e1082 * _e2348) / _e2331);
                                        spin_b_u002e_sroa_u002e_7_u002e_6_2 = ((_e1081 * _e2348) / _e2331);
                                    }
                                    let _e2359 = spin_b_u002e_sroa_u002e_0_u002e_6_2;
                                    let _e2361 = spin_b_u002e_sroa_u002e_5_u002e_6_2;
                                    let _e2363 = spin_b_u002e_sroa_u002e_7_u002e_6_2;
                                    let _e2384 = dot(vec3<f32>(((_e688 * _e1599) - (_e683 * _e1600)), ((_e678 * _e1600) - (_e688 * _e1598)), ((_e683 * _e1598) - (_e678 * _e1599))), vec3<f32>(_e2325, _e2327, _e2329));
                                    let _e2387 = dot(vec3<f32>(((_e688 * _e1596) - (_e683 * _e1595)), ((_e678 * _e1595) - (_e688 * _e1597)), ((_e683 * _e1597) - (_e678 * _e1596))), vec3<f32>(_e2359, _e2361, _e2363));
                                    let _e2422 = (dot(vec3<f32>(((_e792 + _e1598) - (_e795 + _e1597)), ((_e796 + _e1599) - (_e794 + _e1596)), ((_e797 + _e1600) - (_e793 + _e1595))), vec3<f32>(_e678, _e683, _e688)) * 0.5f);
                                    let _e2423 = (_e678 * _e2422);
                                    let _e2425 = (_e683 * _e2422);
                                    let _e2427 = (_e688 * _e2422);
                                    let _e2429 = (_e1597 + _e2423);
                                    let _e2430 = (_e1596 + _e2425);
                                    let _e2431 = (_e1595 + _e2427);
                                    r_side_u002e_sroa_u002e_6_u002e_1_ = _e1596;
                                    r_side_u002e_sroa_u002e_0_u002e_1_ = _e1597;
                                    r_side_u002e_sroa_u002e_10_u002e_1_ = _e1595;
                                    ra_f_u002e_sroa_u002e_0_u002e_0_ = (_e1598 - _e2423);
                                    ra_f_u002e_sroa_u002e_8_u002e_0_ = (_e1599 - _e2425);
                                    ra_f_u002e_sroa_u002e_11_u002e_0_ = (_e1600 - _e2427);
                                    rb_f_u002e_sroa_u002e_0_u002e_0_ = _e2429;
                                    rb_f_u002e_sroa_u002e_8_u002e_0_ = _e2430;
                                    rb_f_u002e_sroa_u002e_11_u002e_0_ = _e2431;
                                    r_side_f_u002e_sroa_u002e_0_u002e_0_ = _e2429;
                                    r_side_f_u002e_sroa_u002e_4_u002e_0_ = _e2430;
                                    r_side_f_u002e_sroa_u002e_7_u002e_0_ = _e2431;
                                    cn_u002e_sroa_u002e_0_u002e_1_ = ((_e2146 * 0.00999999f) + dot(vec3<f32>(_e678, _e683, _e688), vec3<f32>((((_e792 - _e863) + (_e678 * _e2384)) - ((_e795 - _e865) + (_e678 * _e2387))), (((_e796 - _e861) + (_e683 * _e2384)) - ((_e794 - _e867) + (_e683 * _e2387))), (((_e797 - _e859) + (_e688 * _e2384)) - ((_e793 - _e869) + (_e688 * _e2387))))));
                                }
                                let _e2446 = r_side_u002e_sroa_u002e_6_u002e_1_;
                                let _e2448 = r_side_u002e_sroa_u002e_0_u002e_1_;
                                let _e2450 = r_side_u002e_sroa_u002e_10_u002e_1_;
                                let _e2452 = ra_f_u002e_sroa_u002e_0_u002e_0_;
                                let _e2454 = ra_f_u002e_sroa_u002e_8_u002e_0_;
                                let _e2456 = ra_f_u002e_sroa_u002e_11_u002e_0_;
                                let _e2458 = rb_f_u002e_sroa_u002e_0_u002e_0_;
                                let _e2460 = rb_f_u002e_sroa_u002e_8_u002e_0_;
                                let _e2462 = rb_f_u002e_sroa_u002e_11_u002e_0_;
                                let _e2464 = r_side_f_u002e_sroa_u002e_0_u002e_0_;
                                let _e2466 = r_side_f_u002e_sroa_u002e_4_u002e_0_;
                                let _e2468 = r_side_f_u002e_sroa_u002e_7_u002e_0_;
                                let _e2470 = cn_u002e_sroa_u002e_0_u002e_1_;
                                let _e2472 = length(vec3<f32>(_e1206, _e1205, _e1204));
                                if (_e2472 < 0.000000001f) {
                                    spin_a_u002e_sroa_u002e_0_u002e_5_ = 0f;
                                    spin_a_u002e_sroa_u002e_5_u002e_5_ = 0f;
                                    spin_a_u002e_sroa_u002e_7_u002e_5_ = 0f;
                                } else {
                                    let _e2489 = ((1.5707964f - acos(select(_e2472, 1f, (_e2472 > 1f)))) * 2f);
                                    spin_a_u002e_sroa_u002e_0_u002e_5_ = ((_e1206 * _e2489) / _e2472);
                                    spin_a_u002e_sroa_u002e_5_u002e_5_ = ((_e1205 * _e2489) / _e2472);
                                    spin_a_u002e_sroa_u002e_7_u002e_5_ = ((_e1204 * _e2489) / _e2472);
                                }
                                let _e2500 = spin_a_u002e_sroa_u002e_0_u002e_5_;
                                let _e2502 = spin_a_u002e_sroa_u002e_5_u002e_5_;
                                let _e2504 = spin_a_u002e_sroa_u002e_7_u002e_5_;
                                let _e2506 = length(vec3<f32>(_e1243, _e1242, _e1241));
                                if (_e2506 < 0.000000001f) {
                                    spin_b_u002e_sroa_u002e_0_u002e_5_ = 0f;
                                    spin_b_u002e_sroa_u002e_5_u002e_5_ = 0f;
                                    spin_b_u002e_sroa_u002e_7_u002e_5_ = 0f;
                                } else {
                                    let _e2523 = ((1.5707964f - acos(select(_e2506, 1f, (_e2506 > 1f)))) * 2f);
                                    spin_b_u002e_sroa_u002e_0_u002e_5_ = ((_e1243 * _e2523) / _e2506);
                                    spin_b_u002e_sroa_u002e_5_u002e_5_ = ((_e1242 * _e2523) / _e2506);
                                    spin_b_u002e_sroa_u002e_7_u002e_5_ = ((_e1241 * _e2523) / _e2506);
                                }
                                let _e2534 = spin_b_u002e_sroa_u002e_0_u002e_5_;
                                let _e2536 = spin_b_u002e_sroa_u002e_5_u002e_5_;
                                let _e2538 = spin_b_u002e_sroa_u002e_7_u002e_5_;
                                let _e2559 = dot(vec3<f32>(((_e981 * _e2454) - (_e979 * _e2456)), ((_e977 * _e2456) - (_e981 * _e2452)), ((_e979 * _e2452) - (_e977 * _e2454))), vec3<f32>(_e2500, _e2502, _e2504));
                                let _e2562 = dot(vec3<f32>(((_e981 * _e2460) - (_e979 * _e2462)), ((_e977 * _e2462) - (_e981 * _e2458)), ((_e979 * _e2458) - (_e977 * _e2460))), vec3<f32>(_e2534, _e2536, _e2538));
                                let _e2582 = (dot(vec3<f32>(_e977, _e979, _e981), vec3<f32>(((_e1244 + (_e977 * _e2559)) - (_e1247 + (_e977 * _e2562))), ((_e1245 + (_e979 * _e2559)) - (_e1248 + (_e979 * _e2562))), ((_e1246 + (_e981 * _e2559)) - (_e1249 + (_e981 * _e2562))))) + 0f);
                                let _e2584 = length(vec3<f32>(_e1206, _e1205, _e1204));
                                if (_e2584 < 0.000000001f) {
                                    spin_a_u002e_sroa_u002e_0_u002e_5_1 = 0f;
                                    spin_a_u002e_sroa_u002e_5_u002e_5_1 = 0f;
                                    spin_a_u002e_sroa_u002e_7_u002e_5_1 = 0f;
                                } else {
                                    let _e2601 = ((1.5707964f - acos(select(_e2584, 1f, (_e2584 > 1f)))) * 2f);
                                    spin_a_u002e_sroa_u002e_0_u002e_5_1 = ((_e1206 * _e2601) / _e2584);
                                    spin_a_u002e_sroa_u002e_5_u002e_5_1 = ((_e1205 * _e2601) / _e2584);
                                    spin_a_u002e_sroa_u002e_7_u002e_5_1 = ((_e1204 * _e2601) / _e2584);
                                }
                                let _e2612 = spin_a_u002e_sroa_u002e_0_u002e_5_1;
                                let _e2614 = spin_a_u002e_sroa_u002e_5_u002e_5_1;
                                let _e2616 = spin_a_u002e_sroa_u002e_7_u002e_5_1;
                                let _e2618 = length(vec3<f32>(_e1243, _e1242, _e1241));
                                if (_e2618 < 0.000000001f) {
                                    spin_b_u002e_sroa_u002e_0_u002e_5_1 = 0f;
                                    spin_b_u002e_sroa_u002e_5_u002e_5_1 = 0f;
                                    spin_b_u002e_sroa_u002e_7_u002e_5_1 = 0f;
                                } else {
                                    let _e2635 = ((1.5707964f - acos(select(_e2618, 1f, (_e2618 > 1f)))) * 2f);
                                    spin_b_u002e_sroa_u002e_0_u002e_5_1 = ((_e1243 * _e2635) / _e2618);
                                    spin_b_u002e_sroa_u002e_5_u002e_5_1 = ((_e1242 * _e2635) / _e2618);
                                    spin_b_u002e_sroa_u002e_7_u002e_5_1 = ((_e1241 * _e2635) / _e2618);
                                }
                                let _e2646 = spin_b_u002e_sroa_u002e_0_u002e_5_1;
                                let _e2648 = spin_b_u002e_sroa_u002e_5_u002e_5_1;
                                let _e2650 = spin_b_u002e_sroa_u002e_7_u002e_5_1;
                                let _e2671 = dot(vec3<f32>(((_e990 * _e2454) - (_e987 * _e2456)), ((_e984 * _e2456) - (_e990 * _e2452)), ((_e987 * _e2452) - (_e984 * _e2454))), vec3<f32>(_e2612, _e2614, _e2616));
                                let _e2674 = dot(vec3<f32>(((_e990 * _e2460) - (_e987 * _e2462)), ((_e984 * _e2462) - (_e990 * _e2458)), ((_e987 * _e2458) - (_e984 * _e2460))), vec3<f32>(_e2646, _e2648, _e2650));
                                let _e2694 = (dot(vec3<f32>(_e984, _e987, _e990), vec3<f32>(((_e1244 + (_e984 * _e2671)) - (_e1247 + (_e984 * _e2674))), ((_e1245 + (_e987 * _e2671)) - (_e1248 + (_e987 * _e2674))), ((_e1246 + (_e990 * _e2671)) - (_e1249 + (_e990 * _e2674))))) + 0f);
                                let _e2696 = (_e1473 + (_e1488 * _e2470));
                                let _e2700 = select(_e2696, 0f, (_e2696 > 0f));
                                let _e2702 = (_e1478 + (_e1493 * _e2582));
                                let _e2704 = (_e1483 + (_e1498 * _e2694));
                                let _e2706 = (_e693 * abs(_e2700));
                                let _e2708 = (_e698 * abs(_e2700));
                                if ((_e2706 <= 0f) | (_e2708 <= 0f)) {
                                    if (_e2706 > 0f) {
                                        t1_u002e_sroa_u002e_0_u002e_0_1 = min(max(_e2702, -(_e2706)), _e2706);
                                    } else {
                                        t1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    }
                                    let _e2723 = t1_u002e_sroa_u002e_0_u002e_0_1;
                                    if (_e2708 > 0f) {
                                        f_u002e_sroa_u002e_5_u002e_0_ = _e2723;
                                        f_u002e_sroa_u002e_8_u002e_0_ = min(max(_e2704, -(_e2708)), _e2708);
                                    } else {
                                        f_u002e_sroa_u002e_5_u002e_0_ = _e2723;
                                        f_u002e_sroa_u002e_8_u002e_0_ = 0f;
                                    }
                                } else {
                                    let _e2734 = (_e2702 / _e2706);
                                    let _e2735 = (_e2704 / _e2708);
                                    let _e2738 = ((_e2734 * _e2734) + (_e2735 * _e2735));
                                    if (_e2738 > 1f) {
                                        k_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e2738));
                                    } else {
                                        k_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                    }
                                    let _e2748 = k_u002e_sroa_u002e_0_u002e_0_;
                                    f_u002e_sroa_u002e_5_u002e_0_ = (_e2702 * _e2748);
                                    f_u002e_sroa_u002e_8_u002e_0_ = (_e2704 * _e2748);
                                }
                                let _e2754 = f_u002e_sroa_u002e_5_u002e_0_;
                                let _e2756 = f_u002e_sroa_u002e_8_u002e_0_;
                                if (!((((_e2700 <= _e2700) && (0f <= 0f)) && (_e2700 == 0f))) | (abs(_e2470) >= 0.0000001f)) {
                                    na_1[0u] = bitcast<u32>(_e1250);
                                    na_1[(0u + 1u)] = bitcast<u32>(_e1251);
                                    na_1[(0u + 2u)] = bitcast<u32>(_e1252);
                                    let _e2779 = ((_e1252 * _e2446) - (_e1251 * _e2450));
                                    let _e2782 = ((_e1250 * _e2450) - (_e1252 * _e2448));
                                    let _e2785 = ((_e1251 * _e2448) - (_e1250 * _e2446));
                                    ta_1[0u] = bitcast<u32>(_e2779);
                                    ta_1[(0u + 1u)] = bitcast<u32>(_e2782);
                                    ta_1[(0u + 2u)] = bitcast<u32>(_e2785);
                                    x_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    loop {
                                        let _e2798 = x_u002e_sroa_u002e_0_u002e_0_1;
                                        let _e2802 = ta_1[(0u + _e2798)];
                                        let _e2804 = (_e1488 * bitcast<f32>(_e2802));
                                        let _e2809 = (0u + ((_e2798 * 24u) / 4u));
                                        let _e2811 = (_e2809 + 18u);
                                        let _e2815 = na_1[(0u + _e2798)];
                                        let _e2817 = (_e1488 * bitcast<f32>(_e2815));
                                        let _e2822 = (0u + ((_e2798 * 24u) / 4u));
                                        let _e2825 = h[_e2822];
                                        h[_e2822] = bitcast<u32>(((_e2817 * _e1250) + bitcast<f32>(_e2825)));
                                        let _e2833 = (_e2809 + 21u);
                                        let _e2836 = h[_e2833];
                                        h[_e2833] = bitcast<u32>(((_e2804 * _e2779) + bitcast<f32>(_e2836)));
                                        let _e2844 = (_e2822 + 3u);
                                        let _e2847 = h[_e2844];
                                        h[_e2844] = bitcast<u32>(((_e2817 * _e2779) + bitcast<f32>(_e2847)));
                                        let _e2856 = h[_e2811];
                                        h[_e2811] = bitcast<u32>(((_e1250 * _e2804) + bitcast<f32>(_e2856)));
                                        let _e2864 = (_e2822 + 1u);
                                        let _e2867 = h[_e2864];
                                        h[_e2864] = bitcast<u32>(((_e2817 * _e1251) + bitcast<f32>(_e2867)));
                                        let _e2875 = (_e2809 + 22u);
                                        let _e2878 = h[_e2875];
                                        h[_e2875] = bitcast<u32>(((_e2804 * _e2782) + bitcast<f32>(_e2878)));
                                        let _e2886 = (_e2822 + 4u);
                                        let _e2889 = h[_e2886];
                                        h[_e2886] = bitcast<u32>(((_e2817 * _e2782) + bitcast<f32>(_e2889)));
                                        let _e2897 = (_e2809 + 19u);
                                        let _e2900 = h[_e2897];
                                        h[_e2897] = bitcast<u32>(((_e1251 * _e2804) + bitcast<f32>(_e2900)));
                                        let _e2908 = (_e2822 + 2u);
                                        let _e2911 = h[_e2908];
                                        h[_e2908] = bitcast<u32>(((_e2817 * _e1252) + bitcast<f32>(_e2911)));
                                        let _e2919 = (_e2809 + 23u);
                                        let _e2922 = h[_e2919];
                                        h[_e2919] = bitcast<u32>(((_e2804 * _e2785) + bitcast<f32>(_e2922)));
                                        let _e2930 = (_e2822 + 5u);
                                        let _e2933 = h[_e2930];
                                        h[_e2930] = bitcast<u32>(((_e2817 * _e2785) + bitcast<f32>(_e2933)));
                                        let _e2941 = (_e2809 + 20u);
                                        let _e2944 = h[_e2941];
                                        h[_e2941] = bitcast<u32>(((_e1252 * _e2804) + bitcast<f32>(_e2944)));
                                        let _e2954 = na_1[(0u + _e2798)];
                                        let _e2957 = (0u + _e2798);
                                        let _e2960 = b[_e2957];
                                        b[_e2957] = bitcast<u32>((bitcast<f32>(_e2960) + (_e2700 * bitcast<f32>(_e2954))));
                                        let _e2969 = ta_1[(0u + _e2798)];
                                        let _e2973 = (_e2957 + 3u);
                                        let _e2976 = b[_e2973];
                                        b[_e2973] = bitcast<u32>((bitcast<f32>(_e2976) + (_e2700 * bitcast<f32>(_e2969))));
                                        let _e2983 = (_e2798 + 1u);
                                        if (_e2983 == 3u) {
                                            break;
                                        } else {
                                            x_u002e_sroa_u002e_0_u002e_0_1 = _e2983;
                                            continue;
                                        }
                                    }
                                }
                                if (!((((_e2754 <= _e2754) && (0f <= 0f)) && (_e2754 == 0f))) | (abs(_e2582) >= 0.0000001f)) {
                                    na_2[0u] = bitcast<u32>(_e1253);
                                    na_2[(0u + 1u)] = bitcast<u32>(_e1254);
                                    na_2[(0u + 2u)] = bitcast<u32>(_e1255);
                                    let _e3009 = ((_e1255 * _e2466) - (_e1254 * _e2468));
                                    let _e3012 = ((_e1253 * _e2468) - (_e1255 * _e2464));
                                    let _e3015 = ((_e1254 * _e2464) - (_e1253 * _e2466));
                                    ta_2[0u] = bitcast<u32>(_e3009);
                                    ta_2[(0u + 1u)] = bitcast<u32>(_e3012);
                                    ta_2[(0u + 2u)] = bitcast<u32>(_e3015);
                                    x_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                                    loop {
                                        let _e3028 = x_u002e_sroa_u002e_0_u002e_0_2;
                                        let _e3032 = ta_2[(0u + _e3028)];
                                        let _e3034 = (_e1493 * bitcast<f32>(_e3032));
                                        let _e3039 = (0u + ((_e3028 * 24u) / 4u));
                                        let _e3041 = (_e3039 + 18u);
                                        let _e3045 = na_2[(0u + _e3028)];
                                        let _e3047 = (_e1493 * bitcast<f32>(_e3045));
                                        let _e3052 = (0u + ((_e3028 * 24u) / 4u));
                                        let _e3055 = h[_e3052];
                                        h[_e3052] = bitcast<u32>(((_e3047 * _e1253) + bitcast<f32>(_e3055)));
                                        let _e3063 = (_e3039 + 21u);
                                        let _e3066 = h[_e3063];
                                        h[_e3063] = bitcast<u32>(((_e3034 * _e3009) + bitcast<f32>(_e3066)));
                                        let _e3074 = (_e3052 + 3u);
                                        let _e3077 = h[_e3074];
                                        h[_e3074] = bitcast<u32>(((_e3047 * _e3009) + bitcast<f32>(_e3077)));
                                        let _e3086 = h[_e3041];
                                        h[_e3041] = bitcast<u32>(((_e1253 * _e3034) + bitcast<f32>(_e3086)));
                                        let _e3094 = (_e3052 + 1u);
                                        let _e3097 = h[_e3094];
                                        h[_e3094] = bitcast<u32>(((_e3047 * _e1254) + bitcast<f32>(_e3097)));
                                        let _e3105 = (_e3039 + 22u);
                                        let _e3108 = h[_e3105];
                                        h[_e3105] = bitcast<u32>(((_e3034 * _e3012) + bitcast<f32>(_e3108)));
                                        let _e3116 = (_e3052 + 4u);
                                        let _e3119 = h[_e3116];
                                        h[_e3116] = bitcast<u32>(((_e3047 * _e3012) + bitcast<f32>(_e3119)));
                                        let _e3127 = (_e3039 + 19u);
                                        let _e3130 = h[_e3127];
                                        h[_e3127] = bitcast<u32>(((_e1254 * _e3034) + bitcast<f32>(_e3130)));
                                        let _e3138 = (_e3052 + 2u);
                                        let _e3141 = h[_e3138];
                                        h[_e3138] = bitcast<u32>(((_e3047 * _e1255) + bitcast<f32>(_e3141)));
                                        let _e3149 = (_e3039 + 23u);
                                        let _e3152 = h[_e3149];
                                        h[_e3149] = bitcast<u32>(((_e3034 * _e3015) + bitcast<f32>(_e3152)));
                                        let _e3160 = (_e3052 + 5u);
                                        let _e3163 = h[_e3160];
                                        h[_e3160] = bitcast<u32>(((_e3047 * _e3015) + bitcast<f32>(_e3163)));
                                        let _e3171 = (_e3039 + 20u);
                                        let _e3174 = h[_e3171];
                                        h[_e3171] = bitcast<u32>(((_e1255 * _e3034) + bitcast<f32>(_e3174)));
                                        let _e3184 = na_2[(0u + _e3028)];
                                        let _e3187 = (0u + _e3028);
                                        let _e3190 = b[_e3187];
                                        b[_e3187] = bitcast<u32>((bitcast<f32>(_e3190) + (_e2754 * bitcast<f32>(_e3184))));
                                        let _e3199 = ta_2[(0u + _e3028)];
                                        let _e3203 = (_e3187 + 3u);
                                        let _e3206 = b[_e3203];
                                        b[_e3203] = bitcast<u32>((bitcast<f32>(_e3206) + (_e2754 * bitcast<f32>(_e3199))));
                                        let _e3213 = (_e3028 + 1u);
                                        if (_e3213 == 3u) {
                                            break;
                                        } else {
                                            x_u002e_sroa_u002e_0_u002e_0_2 = _e3213;
                                            continue;
                                        }
                                    }
                                }
                                if (!((((_e2756 <= _e2756) && (0f <= 0f)) && (_e2756 == 0f))) | (abs(_e2694) >= 0.0000001f)) {
                                    na_3[0u] = bitcast<u32>(_e1256);
                                    na_3[(0u + 1u)] = bitcast<u32>(_e1257);
                                    na_3[(0u + 2u)] = bitcast<u32>(_e1258);
                                    let _e3239 = ((_e1258 * _e2466) - (_e1257 * _e2468));
                                    let _e3242 = ((_e1256 * _e2468) - (_e1258 * _e2464));
                                    let _e3245 = ((_e1257 * _e2464) - (_e1256 * _e2466));
                                    ta_3[0u] = bitcast<u32>(_e3239);
                                    ta_3[(0u + 1u)] = bitcast<u32>(_e3242);
                                    ta_3[(0u + 2u)] = bitcast<u32>(_e3245);
                                    x_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                                    loop {
                                        let _e3258 = x_u002e_sroa_u002e_0_u002e_0_3;
                                        let _e3262 = ta_3[(0u + _e3258)];
                                        let _e3264 = (_e1498 * bitcast<f32>(_e3262));
                                        let _e3269 = (0u + ((_e3258 * 24u) / 4u));
                                        let _e3271 = (_e3269 + 18u);
                                        let _e3275 = na_3[(0u + _e3258)];
                                        let _e3277 = (_e1498 * bitcast<f32>(_e3275));
                                        let _e3282 = (0u + ((_e3258 * 24u) / 4u));
                                        let _e3285 = h[_e3282];
                                        h[_e3282] = bitcast<u32>(((_e3277 * _e1256) + bitcast<f32>(_e3285)));
                                        let _e3293 = (_e3269 + 21u);
                                        let _e3296 = h[_e3293];
                                        h[_e3293] = bitcast<u32>(((_e3264 * _e3239) + bitcast<f32>(_e3296)));
                                        let _e3304 = (_e3282 + 3u);
                                        let _e3307 = h[_e3304];
                                        h[_e3304] = bitcast<u32>(((_e3277 * _e3239) + bitcast<f32>(_e3307)));
                                        let _e3316 = h[_e3271];
                                        h[_e3271] = bitcast<u32>(((_e1256 * _e3264) + bitcast<f32>(_e3316)));
                                        let _e3324 = (_e3282 + 1u);
                                        let _e3327 = h[_e3324];
                                        h[_e3324] = bitcast<u32>(((_e3277 * _e1257) + bitcast<f32>(_e3327)));
                                        let _e3335 = (_e3269 + 22u);
                                        let _e3338 = h[_e3335];
                                        h[_e3335] = bitcast<u32>(((_e3264 * _e3242) + bitcast<f32>(_e3338)));
                                        let _e3346 = (_e3282 + 4u);
                                        let _e3349 = h[_e3346];
                                        h[_e3346] = bitcast<u32>(((_e3277 * _e3242) + bitcast<f32>(_e3349)));
                                        let _e3357 = (_e3269 + 19u);
                                        let _e3360 = h[_e3357];
                                        h[_e3357] = bitcast<u32>(((_e1257 * _e3264) + bitcast<f32>(_e3360)));
                                        let _e3368 = (_e3282 + 2u);
                                        let _e3371 = h[_e3368];
                                        h[_e3368] = bitcast<u32>(((_e3277 * _e1258) + bitcast<f32>(_e3371)));
                                        let _e3379 = (_e3269 + 23u);
                                        let _e3382 = h[_e3379];
                                        h[_e3379] = bitcast<u32>(((_e3264 * _e3245) + bitcast<f32>(_e3382)));
                                        let _e3390 = (_e3282 + 5u);
                                        let _e3393 = h[_e3390];
                                        h[_e3390] = bitcast<u32>(((_e3277 * _e3245) + bitcast<f32>(_e3393)));
                                        let _e3401 = (_e3269 + 20u);
                                        let _e3404 = h[_e3401];
                                        h[_e3401] = bitcast<u32>(((_e1258 * _e3264) + bitcast<f32>(_e3404)));
                                        let _e3414 = na_3[(0u + _e3258)];
                                        let _e3417 = (0u + _e3258);
                                        let _e3420 = b[_e3417];
                                        b[_e3417] = bitcast<u32>((bitcast<f32>(_e3420) + (_e2756 * bitcast<f32>(_e3414))));
                                        let _e3429 = ta_3[(0u + _e3258)];
                                        let _e3433 = (_e3417 + 3u);
                                        let _e3436 = b[_e3433];
                                        b[_e3433] = bitcast<u32>((bitcast<f32>(_e3436) + (_e2756 * bitcast<f32>(_e3429))));
                                        let _e3443 = (_e3258 + 1u);
                                        if (_e3443 == 3u) {
                                            break;
                                        } else {
                                            x_u002e_sroa_u002e_0_u002e_0_3 = _e3443;
                                            continue;
                                        }
                                    }
                                }
                            }
                            let _e3448 = (_e1436 + 1u);
                            if (_e3448 == _e791) {
                                break;
                            } else {
                                point_index_u002e_sroa_u002e_0_ = _e3448;
                                continue;
                            }
                        }
                    }
                }
                let _e3452 = (_e656 + 1u);
                if (_e3452 == _e604) {
                    break;
                } else {
                    pair_index_u002e_sroa_u002e_0_ = _e3452;
                    continue;
                }
            }
        }
        if (_e602 == 0u) {
        } else {
            let _e3466 = (0u + 21u);
            let _e3468 = (0u + 22u);
            let _e3470 = (0u + 23u);
            let _e3472 = (0u + 3u);
            let _e3474 = (0u + 27u);
            let _e3476 = (0u + 28u);
            let _e3478 = (0u + 29u);
            let _e3480 = (0u + 4u);
            let _e3482 = (0u + 33u);
            let _e3484 = (0u + 34u);
            let _e3486 = (0u + 35u);
            let _e3488 = (0u + 5u);
            row_index_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e3492 = row_index_u002e_sroa_u002e_0_;
                let _e3495 = ((_e3492 + u32(_e540)) * 12u);
                let _e3500 = storage_0_1_[(_e3495 + 8u)];
                let _e3503 = storage_0_1_[_e3495];
                let _e3504 = (_e3500 * _e3503);
                let _e3509 = storage_0_1_[(_e3495 | 1u)];
                let _e3510 = (_e3500 * _e3509);
                let _e3515 = storage_0_1_[(_e3495 | 2u)];
                let _e3516 = (_e3500 * _e3515);
                na_4[0u] = bitcast<u32>(_e3504);
                na_4[(0u + 1u)] = bitcast<u32>(_e3510);
                na_4[(0u + 2u)] = bitcast<u32>(_e3516);
                let _e3530 = storage_0_1_[(_e3495 + 4u)];
                let _e3535 = storage_0_1_[(_e3495 + 5u)];
                let _e3540 = storage_0_1_[(_e3495 + 6u)];
                let _e3543 = ((_e3516 * _e3535) - (_e3510 * _e3540));
                let _e3546 = ((_e3504 * _e3540) - (_e3516 * _e3530));
                let _e3549 = ((_e3510 * _e3530) - (_e3504 * _e3535));
                ta_4[0u] = bitcast<u32>(_e3543);
                ta_4[(0u + 1u)] = bitcast<u32>(_e3546);
                ta_4[(0u + 2u)] = bitcast<u32>(_e3549);
                let _e3563 = storage_0_1_[(_e3495 | 3u)];
                let _e3568 = storage_0_1_[(_e3495 + 7u)];
                let _e3573 = storage_0_1_[(_e3495 + 9u)];
                if (_e3573 > 0.5f) {
                    let _e3576 = (_e3563 * _e3504);
                    let _e3579 = h[_e3466];
                    h[_e3466] = bitcast<u32>((bitcast<f32>(_e3579) + (_e3576 * _e3504)));
                    let _e3588 = h[_e3468];
                    h[_e3468] = bitcast<u32>((bitcast<f32>(_e3588) + (_e3576 * _e3510)));
                    let _e3597 = h[_e3470];
                    h[_e3470] = bitcast<u32>((bitcast<f32>(_e3597) + (_e3576 * _e3516)));
                    let _e3607 = b[_e3472];
                    b[_e3472] = bitcast<u32>((bitcast<f32>(_e3607) + (_e3568 * _e3504)));
                    let _e3613 = (_e3563 * _e3510);
                    let _e3616 = h[_e3474];
                    h[_e3474] = bitcast<u32>((bitcast<f32>(_e3616) + (_e3613 * _e3504)));
                    let _e3625 = h[_e3476];
                    h[_e3476] = bitcast<u32>((bitcast<f32>(_e3625) + (_e3613 * _e3510)));
                    let _e3634 = h[_e3478];
                    h[_e3478] = bitcast<u32>((bitcast<f32>(_e3634) + (_e3613 * _e3516)));
                    let _e3644 = b[_e3480];
                    b[_e3480] = bitcast<u32>((bitcast<f32>(_e3644) + (_e3568 * _e3510)));
                    let _e3650 = (_e3563 * _e3516);
                    let _e3653 = h[_e3482];
                    h[_e3482] = bitcast<u32>((bitcast<f32>(_e3653) + (_e3650 * _e3504)));
                    let _e3662 = h[_e3484];
                    h[_e3484] = bitcast<u32>((bitcast<f32>(_e3662) + (_e3650 * _e3510)));
                    let _e3671 = h[_e3486];
                    h[_e3486] = bitcast<u32>((bitcast<f32>(_e3671) + (_e3650 * _e3516)));
                    let _e3681 = b[_e3488];
                    b[_e3488] = bitcast<u32>((bitcast<f32>(_e3681) + (_e3568 * _e3516)));
                } else {
                    x_u002e_sroa_u002e_0_u002e_0_4 = 0u;
                    loop {
                        let _e3690 = x_u002e_sroa_u002e_0_u002e_0_4;
                        let _e3694 = ta_4[(0u + _e3690)];
                        let _e3696 = (_e3563 * bitcast<f32>(_e3694));
                        let _e3701 = (0u + ((_e3690 * 24u) / 4u));
                        let _e3703 = (_e3701 + 18u);
                        let _e3707 = na_4[(0u + _e3690)];
                        let _e3709 = (_e3563 * bitcast<f32>(_e3707));
                        let _e3714 = (0u + ((_e3690 * 24u) / 4u));
                        let _e3717 = h[_e3714];
                        h[_e3714] = bitcast<u32>(((_e3709 * _e3504) + bitcast<f32>(_e3717)));
                        let _e3725 = (_e3701 + 21u);
                        let _e3728 = h[_e3725];
                        h[_e3725] = bitcast<u32>(((_e3696 * _e3543) + bitcast<f32>(_e3728)));
                        let _e3736 = (_e3714 + 3u);
                        let _e3739 = h[_e3736];
                        h[_e3736] = bitcast<u32>(((_e3709 * _e3543) + bitcast<f32>(_e3739)));
                        let _e3748 = h[_e3703];
                        h[_e3703] = bitcast<u32>(((_e3504 * _e3696) + bitcast<f32>(_e3748)));
                        let _e3756 = (_e3714 + 1u);
                        let _e3759 = h[_e3756];
                        h[_e3756] = bitcast<u32>(((_e3709 * _e3510) + bitcast<f32>(_e3759)));
                        let _e3767 = (_e3701 + 22u);
                        let _e3770 = h[_e3767];
                        h[_e3767] = bitcast<u32>(((_e3696 * _e3546) + bitcast<f32>(_e3770)));
                        let _e3778 = (_e3714 + 4u);
                        let _e3781 = h[_e3778];
                        h[_e3778] = bitcast<u32>(((_e3709 * _e3546) + bitcast<f32>(_e3781)));
                        let _e3789 = (_e3701 + 19u);
                        let _e3792 = h[_e3789];
                        h[_e3789] = bitcast<u32>(((_e3510 * _e3696) + bitcast<f32>(_e3792)));
                        let _e3800 = (_e3714 + 2u);
                        let _e3803 = h[_e3800];
                        h[_e3800] = bitcast<u32>(((_e3709 * _e3516) + bitcast<f32>(_e3803)));
                        let _e3811 = (_e3701 + 23u);
                        let _e3814 = h[_e3811];
                        h[_e3811] = bitcast<u32>(((_e3696 * _e3549) + bitcast<f32>(_e3814)));
                        let _e3822 = (_e3714 + 5u);
                        let _e3825 = h[_e3822];
                        h[_e3822] = bitcast<u32>(((_e3709 * _e3549) + bitcast<f32>(_e3825)));
                        let _e3833 = (_e3701 + 20u);
                        let _e3836 = h[_e3833];
                        h[_e3833] = bitcast<u32>(((_e3516 * _e3696) + bitcast<f32>(_e3836)));
                        let _e3846 = na_4[(0u + _e3690)];
                        let _e3849 = (0u + _e3690);
                        let _e3852 = b[_e3849];
                        b[_e3849] = bitcast<u32>((bitcast<f32>(_e3852) + (_e3568 * bitcast<f32>(_e3846))));
                        let _e3861 = ta_4[(0u + _e3690)];
                        let _e3865 = (_e3849 + 3u);
                        let _e3868 = b[_e3865];
                        b[_e3865] = bitcast<u32>((bitcast<f32>(_e3868) + (_e3568 * bitcast<f32>(_e3861))));
                        let _e3875 = (_e3690 + 1u);
                        if (_e3875 == 3u) {
                            break;
                        } else {
                            x_u002e_sroa_u002e_0_u002e_0_4 = _e3875;
                            continue;
                        }
                    }
                }
                let _e3880 = (_e3492 + 1u);
                if (_e3880 == _e602) {
                    break;
                } else {
                    row_index_u002e_sroa_u002e_0_ = _e3880;
                    continue;
                }
            }
        }
        let _e3885 = b[0u];
        let _e3886 = bitcast<f32>(_e3885);
        let _e3892 = b[(0u + 1u)];
        let _e3898 = b[(0u + 2u)];
        let _e3904 = b[(0u + 3u)];
        let _e3910 = b[(0u + 4u)];
        let _e3916 = b[(0u + 5u)];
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
            let _e4149 = ok_u002e_sroa_u002e_0_u002e_0_;
            let _e4151 = sroa_u002e_0_u002e_0_;
            let _e4154 = (_e4151 * 24u);
            let _e4157 = (0u + (_e4154 / 4u));
            let _e4160 = (0u + (_e4154 / 4u));
            let _e4161 = (0u + _e4151);
            let _e4164 = ((0u + _e4151) + (_e4154 / 4u));
            let _e4167 = (0u + (_e4154 / 4u));
            let _e4170 = h[_e4157];
            let _e4171 = bitcast<f32>(_e4170);
            let _e4173 = (_e4151 == 0u);
            if _e4173 {
                d[_e4161] = bitcast<u32>(_e4171);
                l[_e4164] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_ = select(0f, _e4149, !((_e4171 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_ = _e4149;
            }
            let _e4189 = ok_u002e_sroa_u002e_0_u002e_3_;
            if _e4173 {
            } else {
                let _e4192 = d[0u];
                l[_e4167] = bitcast<u32>((_e4171 / bitcast<f32>(_e4192)));
            }
            if (_e4151 == 0u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e4189;
            } else {
                let _e4205 = h[(_e4157 + 1u)];
                let _e4209 = l[_e4160];
                let _e4213 = d[0u];
                let _e4218 = l[(0u + 6u)];
                let _e4221 = (bitcast<f32>(_e4205) - ((bitcast<f32>(_e4209) * bitcast<f32>(_e4213)) * bitcast<f32>(_e4218)));
                let _e4223 = (_e4151 == 1u);
                if _e4223 {
                    d[_e4161] = bitcast<u32>(_e4221);
                    l[_e4164] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_1_ = select(0f, _e4189, !((_e4221 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_1_ = _e4189;
                }
                let _e4239 = ok_u002e_sroa_u002e_0_u002e_3_u002e_1_;
                if _e4223 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e4239;
                } else {
                    let _e4243 = d[(0u + 1u)];
                    l[(_e4167 + 1u)] = bitcast<u32>((_e4221 / bitcast<f32>(_e4243)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e4239;
                }
            }
            let _e4253 = ok_u002e_sroa_u002e_0_u002e_2_u002e_1_;
            if (_e4151 < 2u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e4253;
            } else {
                let _e4261 = h[(_e4157 + 2u)];
                let _e4265 = l[_e4160];
                let _e4269 = d[0u];
                let _e4274 = l[(0u + 12u)];
                let _e4282 = l[(_e4160 + 1u)];
                let _e4286 = d[(0u + 1u)];
                let _e4291 = l[(0u + 13u)];
                let _e4294 = ((bitcast<f32>(_e4261) - ((bitcast<f32>(_e4265) * bitcast<f32>(_e4269)) * bitcast<f32>(_e4274))) - ((bitcast<f32>(_e4282) * bitcast<f32>(_e4286)) * bitcast<f32>(_e4291)));
                let _e4296 = (_e4151 == 2u);
                if _e4296 {
                    d[_e4161] = bitcast<u32>(_e4294);
                    l[_e4164] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_2_ = select(0f, _e4253, !((_e4294 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_2_ = _e4253;
                }
                let _e4312 = ok_u002e_sroa_u002e_0_u002e_3_u002e_2_;
                if _e4296 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e4312;
                } else {
                    let _e4316 = d[(0u + 2u)];
                    l[(_e4167 + 2u)] = bitcast<u32>((_e4294 / bitcast<f32>(_e4316)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e4312;
                }
            }
            let _e4326 = ok_u002e_sroa_u002e_0_u002e_2_u002e_2_;
            if (_e4151 < 3u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e4326;
            } else {
                let _e4334 = h[(_e4157 + 3u)];
                let _e4338 = l[_e4160];
                let _e4342 = d[0u];
                let _e4347 = l[(0u + 18u)];
                let _e4355 = l[(_e4160 + 1u)];
                let _e4359 = d[(0u + 1u)];
                let _e4364 = l[(0u + 19u)];
                let _e4372 = l[(_e4160 + 2u)];
                let _e4376 = d[(0u + 2u)];
                let _e4381 = l[(0u + 20u)];
                let _e4384 = (((bitcast<f32>(_e4334) - ((bitcast<f32>(_e4338) * bitcast<f32>(_e4342)) * bitcast<f32>(_e4347))) - ((bitcast<f32>(_e4355) * bitcast<f32>(_e4359)) * bitcast<f32>(_e4364))) - ((bitcast<f32>(_e4372) * bitcast<f32>(_e4376)) * bitcast<f32>(_e4381)));
                let _e4386 = (_e4151 == 3u);
                if _e4386 {
                    d[_e4161] = bitcast<u32>(_e4384);
                    l[_e4164] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_3_ = select(0f, _e4326, !((_e4384 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_3_ = _e4326;
                }
                let _e4402 = ok_u002e_sroa_u002e_0_u002e_3_u002e_3_;
                if _e4386 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e4402;
                } else {
                    let _e4406 = d[(0u + 3u)];
                    l[(_e4167 + 3u)] = bitcast<u32>((_e4384 / bitcast<f32>(_e4406)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e4402;
                }
            }
            let _e4416 = ok_u002e_sroa_u002e_0_u002e_2_u002e_3_;
            if (_e4151 < 4u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e4416;
            } else {
                let _e4424 = h[(_e4157 + 4u)];
                let _e4428 = l[_e4160];
                let _e4432 = d[0u];
                let _e4437 = l[(0u + 24u)];
                let _e4445 = l[(_e4160 + 1u)];
                let _e4449 = d[(0u + 1u)];
                let _e4454 = l[(0u + 25u)];
                let _e4462 = l[(_e4160 + 2u)];
                let _e4466 = d[(0u + 2u)];
                let _e4471 = l[(0u + 26u)];
                let _e4479 = l[(_e4160 + 3u)];
                let _e4483 = d[(0u + 3u)];
                let _e4488 = l[(0u + 27u)];
                let _e4491 = ((((bitcast<f32>(_e4424) - ((bitcast<f32>(_e4428) * bitcast<f32>(_e4432)) * bitcast<f32>(_e4437))) - ((bitcast<f32>(_e4445) * bitcast<f32>(_e4449)) * bitcast<f32>(_e4454))) - ((bitcast<f32>(_e4462) * bitcast<f32>(_e4466)) * bitcast<f32>(_e4471))) - ((bitcast<f32>(_e4479) * bitcast<f32>(_e4483)) * bitcast<f32>(_e4488)));
                let _e4493 = (_e4151 == 4u);
                if _e4493 {
                    d[_e4161] = bitcast<u32>(_e4491);
                    l[_e4164] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_4_ = select(0f, _e4416, !((_e4491 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_4_ = _e4416;
                }
                let _e4509 = ok_u002e_sroa_u002e_0_u002e_3_u002e_4_;
                if _e4493 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e4509;
                } else {
                    let _e4513 = d[(0u + 4u)];
                    l[(_e4167 + 4u)] = bitcast<u32>((_e4491 / bitcast<f32>(_e4513)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e4509;
                }
            }
            let _e4523 = ok_u002e_sroa_u002e_0_u002e_2_u002e_4_;
            if (_e4151 < 5u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e4523;
            } else {
                let _e4531 = h[(_e4157 + 5u)];
                let _e4535 = l[_e4160];
                let _e4539 = d[0u];
                let _e4544 = l[(0u + 30u)];
                let _e4552 = l[(_e4160 + 1u)];
                let _e4556 = d[(0u + 1u)];
                let _e4561 = l[(0u + 31u)];
                let _e4569 = l[(_e4160 + 2u)];
                let _e4573 = d[(0u + 2u)];
                let _e4578 = l[(0u + 32u)];
                let _e4586 = l[(_e4160 + 3u)];
                let _e4590 = d[(0u + 3u)];
                let _e4595 = l[(0u + 33u)];
                let _e4603 = l[(_e4160 + 4u)];
                let _e4607 = d[(0u + 4u)];
                let _e4612 = l[(0u + 34u)];
                let _e4615 = (((((bitcast<f32>(_e4531) - ((bitcast<f32>(_e4535) * bitcast<f32>(_e4539)) * bitcast<f32>(_e4544))) - ((bitcast<f32>(_e4552) * bitcast<f32>(_e4556)) * bitcast<f32>(_e4561))) - ((bitcast<f32>(_e4569) * bitcast<f32>(_e4573)) * bitcast<f32>(_e4578))) - ((bitcast<f32>(_e4586) * bitcast<f32>(_e4590)) * bitcast<f32>(_e4595))) - ((bitcast<f32>(_e4603) * bitcast<f32>(_e4607)) * bitcast<f32>(_e4612)));
                let _e4617 = (_e4151 == 5u);
                if _e4617 {
                    d[_e4161] = bitcast<u32>(_e4615);
                    l[_e4164] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_5_ = select(0f, _e4523, !((_e4615 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_5_ = _e4523;
                }
                let _e4633 = ok_u002e_sroa_u002e_0_u002e_3_u002e_5_;
                if _e4617 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e4633;
                } else {
                    let _e4637 = d[(0u + 5u)];
                    l[(_e4167 + 5u)] = bitcast<u32>((_e4615 / bitcast<f32>(_e4637)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e4633;
                }
            }
            let _e4647 = ok_u002e_sroa_u002e_0_u002e_2_u002e_5_;
            out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e4647;
            let _e4650 = (_e4151 + 1u);
            if (_e4650 == 6u) {
                break;
            } else {
                ok_u002e_sroa_u002e_0_u002e_0_ = _e4647;
                sroa_u002e_0_u002e_0_ = _e4650;
                continue;
            }
        }
        let _e4656 = out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_;
        let _e4659 = d[0u];
        let _e4665 = l[(0u + 6u)];
        let _e4668 = ((_e3886 * bitcast<f32>(_e4665)) - bitcast<f32>(_e3892));
        let _e4673 = d[(0u + 1u)];
        let _e4679 = l[(0u + 12u)];
        let _e4687 = l[(0u + 13u)];
        let _e4690 = (((_e3886 * bitcast<f32>(_e4679)) - bitcast<f32>(_e3898)) - (bitcast<f32>(_e4687) * _e4668));
        let _e4695 = d[(0u + 2u)];
        let _e4701 = l[(0u + 18u)];
        let _e4709 = l[(0u + 19u)];
        let _e4717 = l[(0u + 20u)];
        let _e4720 = ((((_e3886 * bitcast<f32>(_e4701)) - bitcast<f32>(_e3904)) - (bitcast<f32>(_e4709) * _e4668)) - (bitcast<f32>(_e4717) * _e4690));
        let _e4725 = d[(0u + 3u)];
        let _e4732 = l[(0u + 24u)];
        let _e4740 = l[(0u + 25u)];
        let _e4748 = l[(0u + 26u)];
        let _e4756 = l[(0u + 27u)];
        let _e4759 = (((((_e3886 * bitcast<f32>(_e4732)) - bitcast<f32>(_e3910)) - (bitcast<f32>(_e4740) * _e4668)) - (bitcast<f32>(_e4748) * _e4690)) - (bitcast<f32>(_e4756) * _e4720));
        let _e4764 = d[(0u + 4u)];
        let _e4771 = l[(0u + 30u)];
        let _e4779 = l[(0u + 31u)];
        let _e4787 = l[(0u + 32u)];
        let _e4795 = l[(0u + 33u)];
        let _e4803 = l[(0u + 34u)];
        let _e4811 = d[(0u + 5u)];
        let _e4813 = (((((((_e3886 * bitcast<f32>(_e4771)) - bitcast<f32>(_e3916)) - (bitcast<f32>(_e4779) * _e4668)) - (bitcast<f32>(_e4787) * _e4690)) - (bitcast<f32>(_e4795) * _e4720)) - (bitcast<f32>(_e4803) * _e4759)) / bitcast<f32>(_e4811));
        let _e4818 = l[(0u + 34u)];
        let _e4821 = ((_e4759 / bitcast<f32>(_e4764)) - (bitcast<f32>(_e4818) * _e4813));
        let _e4826 = l[(0u + 27u)];
        let _e4834 = l[(0u + 33u)];
        let _e4837 = (((_e4720 / bitcast<f32>(_e4725)) - (bitcast<f32>(_e4826) * _e4821)) - (bitcast<f32>(_e4834) * _e4813));
        let _e4842 = l[(0u + 20u)];
        let _e4848 = l[(0u + 26u)];
        let _e4854 = l[(0u + 32u)];
        let _e4860 = l[(0u + 13u)];
        let _e4866 = l[(0u + 19u)];
        let _e4872 = l[(0u + 25u)];
        let _e4878 = l[(0u + 31u)];
        let _e4884 = l[(0u + 6u)];
        let _e4890 = l[(0u + 12u)];
        let _e4896 = l[(0u + 18u)];
        let _e4902 = l[(0u + 24u)];
        let _e4908 = l[(0u + 30u)];
        if (_e4656 > 0.5f) {
            let _e4920 = ((((_e4690 / bitcast<f32>(_e4695)) - (bitcast<f32>(_e4842) * _e4837)) - (bitcast<f32>(_e4848) * _e4821)) - (bitcast<f32>(_e4854) * _e4813));
            let _e4928 = (((((_e4668 / bitcast<f32>(_e4673)) - (bitcast<f32>(_e4860) * _e4920)) - (bitcast<f32>(_e4866) * _e4837)) - (bitcast<f32>(_e4872) * _e4821)) - (bitcast<f32>(_e4878) * _e4813));
            let _e4938 = ((((((-(_e3886) / bitcast<f32>(_e4659)) - (bitcast<f32>(_e4884) * _e4928)) - (bitcast<f32>(_e4890) * _e4920)) - (bitcast<f32>(_e4896) * _e4837)) - (bitcast<f32>(_e4902) * _e4821)) - (bitcast<f32>(_e4908) * _e4813));
            storage_0_2_[_e251] = _e4938;
            storage_0_2_[_e256] = _e4928;
            storage_0_2_[_e261] = _e4920;
            let _e4946 = (_e251 | 4u);
            storage_0_2_[_e4946] = _e4837;
            storage_0_2_[(_e251 | 5u)] = _e4821;
            storage_0_2_[(_e251 | 6u)] = _e4813;
            storage_0_3_[global_invocation_id.x] = 1f;
            let _e4962 = storage_0_6_[_e251];
            storage_0_6_[_e251] = (_e4938 + _e4962);
            let _e4968 = storage_0_6_[_e256];
            storage_0_6_[_e256] = (_e4928 + _e4968);
            let _e4974 = storage_0_6_[_e261];
            storage_0_6_[_e261] = (_e4920 + _e4974);
            let _e4980 = storage_0_6_[_e4946];
            let _e4985 = storage_0_6_[(_e251 | 5u)];
            let _e4990 = storage_0_6_[(_e251 | 6u)];
            let _e4995 = storage_0_6_[(_e251 | 7u)];
            let _e4997 = length(vec3<f32>(_e4837, _e4821, _e4813));
            if (_e4997 < 0.000000001f) {
                q8_u002e_sroa_u002e_0_u002e_0_ = _e4980;
                q8_u002e_sroa_u002e_6_u002e_0_ = _e4985;
                q8_u002e_sroa_u002e_8_u002e_0_ = _e4990;
                q8_u002e_sroa_u002e_10_u002e_0_ = _e4995;
            } else {
                let _e5005 = (_e4997 * 0.5f);
                let _e5007 = (sin(_e5005) / _e4997);
                let _e5008 = cos(_e5005);
                let _e5009 = (_e4837 * _e5007);
                let _e5010 = (_e4821 * _e5007);
                let _e5011 = (_e4813 * _e5007);
                let _e5018 = ((((_e5008 * _e4980) + (_e5009 * _e4995)) + (_e5010 * _e4990)) - (_e5011 * _e4985));
                let _e5025 = ((_e5011 * _e4980) + ((_e5010 * _e4995) + ((_e5008 * _e4985) - (_e5009 * _e4990))));
                let _e5032 = ((_e5011 * _e4995) + (((_e5008 * _e4990) + (_e5009 * _e4985)) - (_e5010 * _e4980)));
                let _e5039 = ((((_e5008 * _e4995) - (_e5009 * _e4980)) - (_e5010 * _e4985)) - (_e5011 * _e4990));
                let _e5047 = sqrt((dot(vec2<f32>(_e5018, _e5018), vec2<f32>(_e5025, _e5025)) + dot(vec2<f32>(_e5032, _e5032), vec2<f32>(_e5039, _e5039))));
                if (_e5047 > 0.000000001f) {
                    q8_u002e_sroa_u002e_0_u002e_0_ = (_e5018 / _e5047);
                    q8_u002e_sroa_u002e_6_u002e_0_ = (_e5025 / _e5047);
                    q8_u002e_sroa_u002e_8_u002e_0_ = (_e5032 / _e5047);
                    q8_u002e_sroa_u002e_10_u002e_0_ = (_e5039 / _e5047);
                } else {
                    q8_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    q8_u002e_sroa_u002e_6_u002e_0_ = 0f;
                    q8_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    q8_u002e_sroa_u002e_10_u002e_0_ = 1f;
                }
            }
            let _e5067 = q8_u002e_sroa_u002e_0_u002e_0_;
            let _e5069 = q8_u002e_sroa_u002e_6_u002e_0_;
            let _e5071 = q8_u002e_sroa_u002e_8_u002e_0_;
            let _e5073 = q8_u002e_sroa_u002e_10_u002e_0_;
            storage_0_6_[_e4946] = _e5067;
            storage_0_6_[(_e251 | 5u)] = _e5069;
            storage_0_6_[(_e251 | 6u)] = _e5071;
            storage_0_6_[(_e251 | 7u)] = _e5073;
        }
        if !((_e4656 <= 0.5f)) {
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
        let _e5119 = (global_invocation_id.x << 3u);
        storage_0_2_[_e5119] = 0f;
        storage_0_2_[(_e5119 | 1u)] = 0f;
        storage_0_2_[(_e5119 | 2u)] = 0f;
        storage_0_2_[(_e5119 | 4u)] = 0f;
        storage_0_2_[(_e5119 | 5u)] = 0f;
        storage_0_2_[(_e5119 | 6u)] = 0f;
        storage_0_3_[global_invocation_id.x] = 0f;
    }
    return;
}
