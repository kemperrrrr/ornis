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
@group(0) @binding(5)
var<uniform> uniform_struct_0_5_: UniformStruct1_;
@group(0) @binding(0)
var<storage> storage_0_0_: array<f32>;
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
    var my_world_u002e_sroa_u002e_6_u002e_0_: f32;
    var my_world_u002e_sroa_u002e_9_u002e_0_: f32;
    var other_world_u002e_sroa_u002e_0_u002e_1_: f32;
    var other_world_u002e_sroa_u002e_9_u002e_1_: f32;
    var other_world_u002e_sroa_u002e_12_u002e_1_: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_: f32;
    var t1_u002e_sroa_u002e_5_u002e_0_: f32;
    var t1_u002e_sroa_u002e_9_u002e_0_: f32;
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
    var spin_b_u002e_sroa_u002e_0_u002e_5_2: f32;
    var spin_b_u002e_sroa_u002e_5_u002e_5_2: f32;
    var spin_b_u002e_sroa_u002e_7_u002e_5_2: f32;
    var spin_a_u002e_sroa_u002e_0_u002e_5_2: f32;
    var spin_a_u002e_sroa_u002e_5_u002e_5_2: f32;
    var spin_a_u002e_sroa_u002e_7_u002e_5_2: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_: f32;
    var spin_u002e_sroa_u002e_7_u002e_0_: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_1: f32;
    var dv_u002e_sroa_u002e_0_u002e_0_: f32;
    var dv_u002e_sroa_u002e_5_u002e_0_: f32;
    var dv_u002e_sroa_u002e_8_u002e_0_: f32;
    var c0_u002e_sroa_u002e_0_u002e_0_u002e_in: f32;
    var k_u002e_sroa_u002e_0_u002e_0_: f32;
    var row_index_u002e_sroa_u002e_0_: u32;
    var ok_u002e_sroa_u002e_0_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_1_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_2_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_4_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_5_: f32;
    var q11_u002e_sroa_u002e_0_u002e_0_: f32;
    var q11_u002e_sroa_u002e_6_u002e_0_: f32;
    var q11_u002e_sroa_u002e_8_u002e_0_: f32;
    var q11_u002e_sroa_u002e_10_u002e_0_: f32;
    var x_u002e_sroa_u002e_0_u002e_0_: u32;
    var ok_u002e_sroa_u002e_0_u002e_0_: f32;
    var sroa_u002e_0_u002e_0_: u32;
    var x_u002e_sroa_u002e_0_u002e_0_1: u32;
    var x_u002e_sroa_u002e_0_u002e_0_2: u32;
    var x_u002e_sroa_u002e_0_u002e_0_3: u32;
    var x_u002e_sroa_u002e_0_u002e_0_4: u32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_1_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_2_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_4_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_5_: f32;
    var _0_u002e_0_: f32;
    var _0_u002e_0_1: f32;
    var _0_u002e_0_2: f32;
    var pair_index_u002e_sroa_u002e_0_: u32;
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
    let _e25 = uniform_struct_0_5_.f0_;
    let _e27 = (_e22 | 3u);
    let _e30 = storage_0_0_[_e27];
    if (_e30 > 0f) {
        let _e33 = (_e25 * _e25);
        if (_e33 > 0.000000000001f) {
            h_u002e_sroa_u002e_0_u002e_0_ = (1f / (_e30 * _e33));
        } else {
            h_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        h_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e45 = h_u002e_sroa_u002e_0_u002e_0_;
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
    let _e189 = (_e25 * _e25);
    let _e191 = (_e189 > 0.000000000001f);
    h[0u] = bitcast<u32>(_e45);
    let _e197 = storage_0_0_[_e22];
    h[(0u + 21u)] = bitcast<u32>(select(0f, (_e197 / _e189), _e191));
    h[(0u + 7u)] = bitcast<u32>(_e45);
    let _e215 = storage_0_0_[(_e22 | 1u)];
    h[(0u + 28u)] = bitcast<u32>(select(0f, (_e215 / _e189), _e191));
    h[(0u + 14u)] = bitcast<u32>(_e45);
    let _e233 = storage_0_0_[(_e22 | 2u)];
    h[(0u + 35u)] = bitcast<u32>(select(0f, (_e233 / _e189), _e191));
    let _e243 = (global_invocation_id.x << 3u);
    let _e246 = storage_0_6_[_e243];
    let _e248 = (_e243 | 1u);
    let _e251 = storage_0_6_[_e248];
    let _e253 = (_e243 | 2u);
    let _e256 = storage_0_6_[_e253];
    let _e261 = storage_0_6_[(_e243 | 4u)];
    let _e266 = storage_0_6_[(_e243 | 5u)];
    let _e271 = storage_0_6_[(_e243 | 6u)];
    let _e276 = storage_0_6_[(_e243 | 7u)];
    let _e281 = storage_0_0_[(_e22 + 16u)];
    let _e286 = storage_0_0_[(_e22 + 17u)];
    let _e291 = storage_0_0_[(_e22 + 18u)];
    let _e296 = storage_0_0_[(_e22 + 20u)];
    let _e301 = storage_0_0_[(_e22 + 21u)];
    let _e306 = storage_0_0_[(_e22 + 22u)];
    let _e311 = storage_0_0_[(_e22 + 23u)];
    b[0u] = 0u;
    b[(0u + 1u)] = 0u;
    b[(0u + 2u)] = 0u;
    b[(0u + 3u)] = 0u;
    b[(0u + 4u)] = 0u;
    b[(0u + 5u)] = 0u;
    b[0u] = bitcast<u32>((_e45 * (_e246 - _e281)));
    b[(0u + 1u)] = bitcast<u32>((_e45 * (_e251 - _e286)));
    b[(0u + 2u)] = bitcast<u32>((_e45 * (_e256 - _e291)));
    let _e361 = ((_e271 * _e301) + (((_e261 * _e311) - (_e276 * _e296)) - (_e266 * _e306)));
    let _e368 = ((((_e261 * _e306) - (_e276 * _e301)) + (_e266 * _e311)) - (_e271 * _e296));
    let _e375 = ((_e271 * _e311) + ((_e266 * _e296) + ((_e261 * -(_e301)) - (_e276 * _e306))));
    let _e384 = (((_e271 * _e306) + ((_e266 * _e301) + ((_e261 * _e296) + (_e276 * _e311)))) < 0f);
    let _e388 = select(_e375, -(_e375), _e384);
    let _e389 = select(_e368, -(_e368), _e384);
    let _e390 = select(_e361, -(_e361), _e384);
    let _e392 = length(vec3<f32>(_e390, _e389, _e388));
    if (_e392 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_7_u002e_0_ = 0f;
    } else {
        let _e409 = ((1.5707964f - acos(select(_e392, 1f, (_e392 > 1f)))) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_ = ((_e390 * _e409) / _e392);
        spin_u002e_sroa_u002e_5_u002e_0_ = ((_e389 * _e409) / _e392);
        spin_u002e_sroa_u002e_7_u002e_0_ = ((_e388 * _e409) / _e392);
    }
    let _e420 = spin_u002e_sroa_u002e_0_u002e_0_;
    let _e422 = spin_u002e_sroa_u002e_5_u002e_0_;
    let _e424 = spin_u002e_sroa_u002e_7_u002e_0_;
    let _e427 = storage_0_0_[_e22];
    let _e432 = storage_0_0_[(_e22 | 1u)];
    let _e437 = storage_0_0_[(_e22 | 2u)];
    let _e438 = (_e25 * _e25);
    let _e440 = (1f / _e438);
    let _e445 = (((_e271 * _e422) - (_e266 * _e424)) + (_e276 * _e420));
    let _e451 = ((_e276 * _e422) + ((_e261 * _e424) - (_e271 * _e420)));
    let _e457 = (_e437 * (_e424 + (((_e266 * _e445) - (_e261 * _e451)) * 2f)));
    let _e462 = ((_e276 * _e424) + ((_e266 * _e420) - (_e261 * _e422)));
    let _e469 = (_e432 * (_e422 + (((_e261 * _e462) - (_e271 * _e445)) * 2f)));
    let _e477 = (_e427 * (_e420 + (((_e271 * _e451) - (_e266 * _e462)) * 2f)));
    let _e481 = ((_e276 * _e469) + ((_e271 * _e477) - (_e261 * _e457)));
    let _e487 = ((_e276 * _e477) + ((_e266 * _e457) - (_e271 * _e469)));
    let _e498 = ((_e276 * _e457) + ((_e261 * _e469) - (_e266 * _e477)));
    b[(0u + 3u)] = bitcast<u32>((_e440 * (_e477 + (((_e266 * _e498) - (_e271 * _e481)) * 2f))));
    b[(0u + 4u)] = bitcast<u32>((_e440 * (_e469 + (((_e271 * _e487) - (_e261 * _e498)) * 2f))));
    b[(0u + 5u)] = bitcast<u32>((_e440 * (_e457 + (((_e261 * _e481) - (_e266 * _e487)) * 2f))));
    let _e532 = storage_0_0_[(_e22 + 12u)];
    let _e537 = storage_0_0_[(_e22 + 13u)];
    let _e542 = storage_0_0_[(_e22 + 32u)];
    let _e547 = storage_0_0_[(_e22 + 33u)];
    let _e552 = storage_0_0_[(_e22 + 14u)];
    let _e557 = storage_0_0_[(_e22 + 15u)];
    let _e562 = storage_0_0_[(_e22 + 24u)];
    let _e567 = storage_0_0_[(_e22 + 25u)];
    let _e572 = storage_0_0_[(_e22 + 26u)];
    let _e577 = storage_0_0_[(_e22 + 28u)];
    let _e582 = storage_0_0_[(_e22 + 29u)];
    let _e587 = storage_0_0_[(_e22 + 30u)];
    let _e592 = storage_0_0_[(_e22 + 31u)];
    let _e594 = u32(_e537);
    let _e596 = u32(_e547);
    let _e598 = (_e552 > 0.5f);
    let _e601 = uniform_struct_0_4_.f1_;
    let _e604 = uniform_struct_0_4_.f2_;
    if (_e596 == 0u) {
    } else {
        let _e607 = (_e246 - _e562);
        let _e608 = (_e251 - _e567);
        let _e609 = (_e256 - _e572);
        let _e658 = ((_e271 * _e582) + (((_e261 * _e592) - (_e276 * _e577)) - (_e266 * _e587)));
        let _e665 = ((((_e261 * _e587) - (_e276 * _e582)) + (_e266 * _e592)) - (_e271 * _e577));
        let _e672 = ((_e271 * _e592) + ((_e266 * _e577) + ((_e261 * -(_e582)) - (_e276 * _e587))));
        let _e681 = (((_e271 * _e587) + ((_e266 * _e582) + ((_e261 * _e577) + (_e276 * _e592)))) < 0f);
        let _e685 = select(_e672, -(_e672), _e681);
        let _e686 = select(_e665, -(_e665), _e681);
        let _e687 = select(_e658, -(_e658), _e681);
        pair_index_u002e_sroa_u002e_0_ = 0u;
        loop {
            let _e691 = pair_index_u002e_sroa_u002e_0_;
            let _e695 = (((_e691 + u32(_e542)) * 12u) + _e601);
            let _e698 = storage_0_7_[_e695];
            let _e699 = u32(_e698);
            let _e704 = storage_0_7_[(_e695 + 1u)];
            let _e705 = u32(_e704);
            let _e706 = (_e699 == global_invocation_id.x);
            if (_e706 | (_e705 == global_invocation_id.x)) {
                let _e713 = storage_0_7_[(_e695 + 2u)];
                let _e718 = storage_0_7_[(_e695 + 3u)];
                let _e723 = storage_0_7_[(_e695 + 4u)];
                let _e728 = storage_0_7_[(_e695 + 5u)];
                let _e733 = storage_0_7_[(_e695 + 6u)];
                let _e738 = storage_0_7_[(_e695 + 7u)];
                let _e743 = storage_0_7_[(_e695 + 8u)];
                let _e748 = storage_0_7_[(_e695 + 9u)];
                let _e749 = select(_e699, _e705, _e706);
                let _e751 = (_e749 << 3u);
                let _e754 = storage_0_6_[_e751];
                let _e759 = storage_0_6_[(_e751 | 1u)];
                let _e764 = storage_0_6_[(_e751 | 2u)];
                let _e769 = storage_0_6_[(_e751 | 4u)];
                let _e774 = storage_0_6_[(_e751 | 5u)];
                let _e779 = storage_0_6_[(_e751 | 6u)];
                let _e784 = storage_0_6_[(_e751 | 7u)];
                let _e787 = select(-1f, 1f, _e706);
                let _e789 = u32(_e748);
                if (_e789 == 0u) {
                } else {
                    let _e801 = (_e749 * 36u);
                    let _e805 = (_e801 + 15u);
                    let _e808 = select(1f, -1f, _e706);
                    let _e811 = select(1f, -1f, _e706);
                    let _e838 = (_e787 * _e713);
                    let _e839 = (_e787 * _e718);
                    let _e840 = (_e787 * _e723);
                    let _e850 = (_e787 * _e713);
                    let _e851 = (_e787 * _e718);
                    let _e852 = (_e787 * _e723);
                    point_index_u002e_sroa_u002e_0_ = 0u;
                    loop {
                        let _e868 = point_index_u002e_sroa_u002e_0_;
                        let _e872 = (((_e868 + u32(_e743)) << 4u) + _e604);
                        let _e875 = storage_0_7_[_e872];
                        let _e880 = storage_0_7_[(_e872 + 1u)];
                        let _e885 = storage_0_7_[(_e872 + 2u)];
                        let _e890 = storage_0_7_[(_e872 + 3u)];
                        let _e895 = storage_0_7_[(_e872 + 4u)];
                        let _e900 = storage_0_7_[(_e872 + 5u)];
                        let _e905 = storage_0_7_[(_e872 + 6u)];
                        let _e910 = storage_0_7_[(_e872 + 7u)];
                        let _e915 = storage_0_7_[(_e872 + 8u)];
                        let _e920 = storage_0_7_[(_e872 + 9u)];
                        let _e925 = storage_0_7_[(_e872 + 10u)];
                        let _e930 = storage_0_7_[(_e872 + 11u)];
                        let _e936 = select(_e890, _e875, _e706);
                        let _e937 = select(_e895, _e880, _e706);
                        let _e938 = select(_e900, _e885, _e706);
                        if (_e749 == _e699) {
                            let _e941 = storage_0_0_[((_e749 * 36u) + 14u)];
                            let _e946 = storage_0_0_[_e805];
                            if (_e941 > 0.5f) {
                                other_world_u002e_sroa_u002e_0_u002e_1_ = (_e808 * (_e713 * _e946));
                                other_world_u002e_sroa_u002e_9_u002e_1_ = (_e808 * (_e718 * _e946));
                                other_world_u002e_sroa_u002e_12_u002e_1_ = (_e808 * (_e723 * _e946));
                            } else {
                                _0_u002e_0_ = _e875;
                                _0_u002e_0_1 = _e880;
                                _0_u002e_0_2 = _e885;
                                let _e960 = _0_u002e_0_;
                                let _e962 = _0_u002e_0_1;
                                let _e964 = _0_u002e_0_2;
                                let _e969 = (((_e964 * _e774) - (_e962 * _e779)) + (_e960 * _e784));
                                let _e974 = (((_e960 * _e779) - (_e964 * _e769)) + (_e962 * _e784));
                                let _e979 = (((_e962 * _e769) - (_e960 * _e774)) + (_e964 * _e784));
                                other_world_u002e_sroa_u002e_0_u002e_1_ = (_e960 + (((_e774 * _e979) - (_e779 * _e974)) * 2f));
                                other_world_u002e_sroa_u002e_9_u002e_1_ = (_e962 + (((_e779 * _e969) - (_e769 * _e979)) * 2f));
                                other_world_u002e_sroa_u002e_12_u002e_1_ = (_e964 + (((_e769 * _e974) - (_e774 * _e969)) * 2f));
                            }
                        } else {
                            _0_u002e_0_ = _e890;
                            _0_u002e_0_1 = _e895;
                            _0_u002e_0_2 = _e900;
                            let _e1008 = _0_u002e_0_;
                            let _e1010 = _0_u002e_0_1;
                            let _e1012 = _0_u002e_0_2;
                            let _e1017 = (((_e1012 * _e774) - (_e1010 * _e779)) + (_e1008 * _e784));
                            let _e1022 = (((_e1008 * _e779) - (_e1012 * _e769)) + (_e1010 * _e784));
                            let _e1027 = (((_e1010 * _e769) - (_e1008 * _e774)) + (_e1012 * _e784));
                            other_world_u002e_sroa_u002e_0_u002e_1_ = (_e1008 + (((_e774 * _e1027) - (_e779 * _e1022)) * 2f));
                            other_world_u002e_sroa_u002e_9_u002e_1_ = (_e1010 + (((_e779 * _e1017) - (_e769 * _e1027)) * 2f));
                            other_world_u002e_sroa_u002e_12_u002e_1_ = (_e1012 + (((_e769 * _e1022) - (_e774 * _e1017)) * 2f));
                        }
                        let _e1050 = other_world_u002e_sroa_u002e_0_u002e_1_;
                        let _e1052 = other_world_u002e_sroa_u002e_9_u002e_1_;
                        let _e1054 = other_world_u002e_sroa_u002e_12_u002e_1_;
                        if _e598 {
                            my_world_u002e_sroa_u002e_0_u002e_0_ = (_e811 * (_e557 * _e713));
                            my_world_u002e_sroa_u002e_6_u002e_0_ = (_e811 * (_e557 * _e718));
                            my_world_u002e_sroa_u002e_9_u002e_0_ = (_e811 * (_e557 * _e723));
                        } else {
                            let _e1062 = (((_e938 * _e266) - (_e937 * _e271)) + (_e936 * _e276));
                            let _e1067 = (((_e936 * _e271) - (_e938 * _e261)) + (_e937 * _e276));
                            let _e1072 = (((_e937 * _e261) - (_e936 * _e266)) + (_e938 * _e276));
                            my_world_u002e_sroa_u002e_0_u002e_0_ = (_e936 + (((_e266 * _e1072) - (_e271 * _e1067)) * 2f));
                            my_world_u002e_sroa_u002e_6_u002e_0_ = (_e937 + (((_e271 * _e1062) - (_e261 * _e1072)) * 2f));
                            my_world_u002e_sroa_u002e_9_u002e_0_ = (_e938 + (((_e261 * _e1067) - (_e266 * _e1062)) * 2f));
                        }
                        let _e1095 = my_world_u002e_sroa_u002e_0_u002e_0_;
                        let _e1097 = my_world_u002e_sroa_u002e_6_u002e_0_;
                        let _e1099 = my_world_u002e_sroa_u002e_9_u002e_0_;
                        let _e1100 = select(_e1095, _e1050, _e706);
                        let _e1101 = select(_e1097, _e1052, _e706);
                        let _e1102 = select(_e1099, _e1054, _e706);
                        let _e1103 = select(_e1050, _e1095, _e706);
                        let _e1104 = select(_e1052, _e1097, _e706);
                        let _e1105 = select(_e1054, _e1099, _e706);
                        if !((_e738 <= 0f)) {
                            let _e1108 = storage_0_0_[(_e801 + 4u)];
                            let _e1111 = storage_0_0_[(_e801 + 5u)];
                            let _e1114 = storage_0_0_[(_e801 + 6u)];
                            let _e1117 = storage_0_0_[(_e22 + 4u)];
                            let _e1120 = storage_0_0_[(_e22 + 5u)];
                            let _e1123 = storage_0_0_[(_e22 + 6u)];
                            if _e706 {
                                dv_u002e_sroa_u002e_0_u002e_0_ = (_e1108 - _e1117);
                                dv_u002e_sroa_u002e_5_u002e_0_ = (_e1111 - _e1120);
                                dv_u002e_sroa_u002e_8_u002e_0_ = (_e1114 - _e1123);
                            } else {
                                dv_u002e_sroa_u002e_0_u002e_0_ = (_e1117 - _e1108);
                                dv_u002e_sroa_u002e_5_u002e_0_ = (_e1120 - _e1111);
                                dv_u002e_sroa_u002e_8_u002e_0_ = (_e1123 - _e1114);
                            }
                            let _e1137 = dv_u002e_sroa_u002e_0_u002e_0_;
                            let _e1139 = dv_u002e_sroa_u002e_5_u002e_0_;
                            let _e1141 = dv_u002e_sroa_u002e_8_u002e_0_;
                            let _e1144 = dot(vec3<f32>(_e1137, _e1139, _e1141), vec3<f32>(_e713, _e718, _e723));
                            if !(((_e738 - (_e25 * select(0f, _e1144, (_e1144 > 0f)))) <= 0f)) {
                            } else {
                                let _e1156 = dot(vec3<f32>(_e713, _e718, _e723), vec3<f32>((_e246 - _e562), (_e251 - _e567), (_e256 - _e572)));
                                if !((abs(_e1156) >= 0.0000001f)) {
                                } else {
                                    let _e1163 = storage_0_0_[_e27];
                                    let _e1166 = storage_0_0_[(_e801 | 3u)];
                                    let _e1167 = (_e1163 + _e1166);
                                    let _e1173 = select(0f, (1f / _e1167), (_e1167 > 0.000000001f));
                                    if (_e1173 > 0f) {
                                        let _e1179 = (((_e1173 * 2f) / _e438) / f32(_e789));
                                        let _e1183 = select(_e1179, 10000000000f, (_e1179 > 10000000000f));
                                        let _e1184 = (_e1156 * _e1183);
                                        let _e1188 = select(_e1184, 0f, (_e1184 > 0f));
                                        na[0u] = bitcast<u32>(_e850);
                                        na[(0u + 1u)] = bitcast<u32>(_e851);
                                        na[(0u + 2u)] = bitcast<u32>(_e852);
                                        let _e1200 = ((_e852 * _e1097) - (_e851 * _e1099));
                                        let _e1203 = ((_e850 * _e1099) - (_e852 * _e1095));
                                        let _e1206 = ((_e851 * _e1095) - (_e850 * _e1097));
                                        ta[0u] = bitcast<u32>(_e1200);
                                        ta[(0u + 1u)] = bitcast<u32>(_e1203);
                                        ta[(0u + 2u)] = bitcast<u32>(_e1206);
                                        x_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                        loop {
                                            let _e1219 = x_u002e_sroa_u002e_0_u002e_0_1;
                                            let _e1223 = ta[(0u + _e1219)];
                                            let _e1225 = (_e1183 * bitcast<f32>(_e1223));
                                            let _e1230 = (0u + ((_e1219 * 24u) / 4u));
                                            let _e1232 = (_e1230 + 18u);
                                            let _e1236 = na[(0u + _e1219)];
                                            let _e1238 = (_e1183 * bitcast<f32>(_e1236));
                                            let _e1243 = (0u + ((_e1219 * 24u) / 4u));
                                            let _e1246 = h[_e1243];
                                            h[_e1243] = bitcast<u32>(((_e1238 * _e850) + bitcast<f32>(_e1246)));
                                            let _e1254 = (_e1230 + 21u);
                                            let _e1257 = h[_e1254];
                                            h[_e1254] = bitcast<u32>(((_e1225 * _e1200) + bitcast<f32>(_e1257)));
                                            let _e1265 = (_e1243 + 3u);
                                            let _e1268 = h[_e1265];
                                            h[_e1265] = bitcast<u32>(((_e1238 * _e1200) + bitcast<f32>(_e1268)));
                                            let _e1277 = h[_e1232];
                                            h[_e1232] = bitcast<u32>(((_e850 * _e1225) + bitcast<f32>(_e1277)));
                                            let _e1285 = (_e1243 + 1u);
                                            let _e1288 = h[_e1285];
                                            h[_e1285] = bitcast<u32>(((_e1238 * _e851) + bitcast<f32>(_e1288)));
                                            let _e1296 = (_e1230 + 22u);
                                            let _e1299 = h[_e1296];
                                            h[_e1296] = bitcast<u32>(((_e1225 * _e1203) + bitcast<f32>(_e1299)));
                                            let _e1307 = (_e1243 + 4u);
                                            let _e1310 = h[_e1307];
                                            h[_e1307] = bitcast<u32>(((_e1238 * _e1203) + bitcast<f32>(_e1310)));
                                            let _e1318 = (_e1230 + 19u);
                                            let _e1321 = h[_e1318];
                                            h[_e1318] = bitcast<u32>(((_e851 * _e1225) + bitcast<f32>(_e1321)));
                                            let _e1329 = (_e1243 + 2u);
                                            let _e1332 = h[_e1329];
                                            h[_e1329] = bitcast<u32>(((_e1238 * _e852) + bitcast<f32>(_e1332)));
                                            let _e1340 = (_e1230 + 23u);
                                            let _e1343 = h[_e1340];
                                            h[_e1340] = bitcast<u32>(((_e1225 * _e1206) + bitcast<f32>(_e1343)));
                                            let _e1351 = (_e1243 + 5u);
                                            let _e1354 = h[_e1351];
                                            h[_e1351] = bitcast<u32>(((_e1238 * _e1206) + bitcast<f32>(_e1354)));
                                            let _e1362 = (_e1230 + 20u);
                                            let _e1365 = h[_e1362];
                                            h[_e1362] = bitcast<u32>(((_e852 * _e1225) + bitcast<f32>(_e1365)));
                                            let _e1375 = na[(0u + _e1219)];
                                            let _e1378 = (0u + _e1219);
                                            let _e1381 = b[_e1378];
                                            b[_e1378] = bitcast<u32>((bitcast<f32>(_e1381) + (_e1188 * bitcast<f32>(_e1375))));
                                            let _e1390 = ta[(0u + _e1219)];
                                            let _e1394 = (_e1378 + 3u);
                                            let _e1397 = b[_e1394];
                                            b[_e1394] = bitcast<u32>((bitcast<f32>(_e1397) + (_e1188 * bitcast<f32>(_e1390))));
                                            let _e1404 = (_e1219 + 1u);
                                            if (_e1404 == 3u) {
                                                break;
                                            } else {
                                                x_u002e_sroa_u002e_0_u002e_0_1 = _e1404;
                                                continue;
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            if _e598 {
                                c0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e738;
                            } else {
                                let _e1411 = storage_0_0_[(_e801 + 14u)];
                                if (_e1411 > 0.5f) {
                                    c0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e738;
                                } else {
                                    let _e1417 = storage_0_0_[(_e801 + 24u)];
                                    let _e1420 = storage_0_0_[(_e801 + 25u)];
                                    let _e1423 = storage_0_0_[(_e801 + 26u)];
                                    let _e1426 = storage_0_0_[(_e801 + 28u)];
                                    let _e1429 = storage_0_0_[(_e801 + 29u)];
                                    let _e1432 = storage_0_0_[(_e801 + 30u)];
                                    let _e1435 = storage_0_0_[(_e801 + 31u)];
                                    let _e1440 = (((_e885 * _e582) - (_e880 * _e587)) + (_e875 * _e592));
                                    let _e1445 = (((_e875 * _e587) - (_e885 * _e577)) + (_e880 * _e592));
                                    let _e1450 = (((_e880 * _e577) - (_e875 * _e582)) + (_e885 * _e592));
                                    let _e1476 = (((_e900 * _e1429) - (_e895 * _e1432)) + (_e890 * _e1435));
                                    let _e1481 = (((_e890 * _e1432) - (_e900 * _e1426)) + (_e895 * _e1435));
                                    let _e1486 = (((_e895 * _e1426) - (_e890 * _e1429)) + (_e900 * _e1435));
                                    c0_u002e_sroa_u002e_0_u002e_0_u002e_in = dot(vec3<f32>(_e713, _e718, _e723), vec3<f32>((((_e562 + (_e875 + (((_e582 * _e1450) - (_e587 * _e1445)) * 2f))) - _e1417) - (_e890 + (((_e1429 * _e1486) - (_e1432 * _e1481)) * 2f))), (((_e567 + (_e880 + (((_e587 * _e1440) - (_e577 * _e1450)) * 2f))) - _e1420) - (_e895 + (((_e1432 * _e1476) - (_e1426 * _e1486)) * 2f))), (((_e572 + (_e885 + (((_e577 * _e1445) - (_e582 * _e1440)) * 2f))) - _e1423) - (_e900 + (((_e1426 * _e1481) - (_e1429 * _e1476)) * 2f)))));
                                }
                            }
                            let _e1516 = c0_u002e_sroa_u002e_0_u002e_0_u002e_in;
                            let _e1521 = (abs(_e713) < 0.9f);
                            let _e1524 = select(1f, 0f, _e1521);
                            let _e1527 = select(0f, 1f, _e1521);
                            let _e1529 = ((_e718 * 0f) - (_e723 * _e1524));
                            let _e1531 = ((_e723 * _e1527) - (_e713 * 0f));
                            let _e1534 = ((_e713 * _e1524) - (_e718 * _e1527));
                            let _e1536 = length(vec3<f32>(_e1529, _e1531, _e1534));
                            if (_e1536 > 0.000000001f) {
                                t1_u002e_sroa_u002e_0_u002e_0_ = (_e1529 / _e1536);
                                t1_u002e_sroa_u002e_5_u002e_0_ = (_e1531 / _e1536);
                                t1_u002e_sroa_u002e_9_u002e_0_ = (_e1534 / _e1536);
                            } else {
                                t1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                t1_u002e_sroa_u002e_5_u002e_0_ = 0f;
                                t1_u002e_sroa_u002e_9_u002e_0_ = 1f;
                            }
                            let _e1552 = t1_u002e_sroa_u002e_0_u002e_0_;
                            let _e1554 = t1_u002e_sroa_u002e_5_u002e_0_;
                            let _e1556 = t1_u002e_sroa_u002e_9_u002e_0_;
                            let _e1571 = storage_0_0_[(_e801 + 24u)];
                            let _e1574 = storage_0_0_[(_e801 + 25u)];
                            let _e1577 = storage_0_0_[(_e801 + 26u)];
                            let _e1580 = storage_0_0_[(_e801 + 28u)];
                            let _e1583 = storage_0_0_[(_e801 + 29u)];
                            let _e1586 = storage_0_0_[(_e801 + 30u)];
                            let _e1589 = storage_0_0_[(_e801 + 31u)];
                            let _e1592 = ((_e723 * _e1554) - (_e718 * _e1556));
                            let _e1595 = ((_e713 * _e1556) - (_e723 * _e1552));
                            let _e1598 = ((_e718 * _e1552) - (_e713 * _e1554));
                            let _e1600 = (dot(vec3<f32>(((_e246 + _e1103) - (_e754 + _e1100)), ((_e251 + _e1104) - (_e759 + _e1101)), ((_e256 + _e1105) - (_e764 + _e1102))), vec3<f32>(_e713, _e718, _e723)) * 0.5f);
                            let _e1601 = (_e713 * _e1600);
                            let _e1602 = (_e1103 - _e1601);
                            let _e1603 = (_e718 * _e1600);
                            let _e1604 = (_e1104 - _e1603);
                            let _e1605 = (_e723 * _e1600);
                            let _e1606 = (_e1105 - _e1605);
                            let _e1607 = (_e1100 + _e1601);
                            let _e1608 = (_e1101 + _e1603);
                            let _e1609 = (_e1102 + _e1605);
                            let _e1610 = select(_e1607, _e1602, _e706);
                            let _e1611 = select(_e1608, _e1604, _e706);
                            let _e1612 = select(_e1609, _e1606, _e706);
                            let _e1614 = length(vec3<f32>(_e687, _e686, _e685));
                            if (_e1614 < 0.000000001f) {
                                spin_a_u002e_sroa_u002e_0_u002e_5_ = 0f;
                                spin_a_u002e_sroa_u002e_5_u002e_5_ = 0f;
                                spin_a_u002e_sroa_u002e_7_u002e_5_ = 0f;
                            } else {
                                let _e1631 = ((1.5707964f - acos(select(_e1614, 1f, (_e1614 > 1f)))) * 2f);
                                spin_a_u002e_sroa_u002e_0_u002e_5_ = ((_e687 * _e1631) / _e1614);
                                spin_a_u002e_sroa_u002e_5_u002e_5_ = ((_e686 * _e1631) / _e1614);
                                spin_a_u002e_sroa_u002e_7_u002e_5_ = ((_e685 * _e1631) / _e1614);
                            }
                            let _e1642 = spin_a_u002e_sroa_u002e_0_u002e_5_;
                            let _e1644 = spin_a_u002e_sroa_u002e_5_u002e_5_;
                            let _e1646 = spin_a_u002e_sroa_u002e_7_u002e_5_;
                            let _e1654 = ((_e779 * _e1583) + (((_e769 * _e1589) - (_e784 * _e1580)) - (_e774 * _e1586)));
                            let _e1661 = ((((_e769 * _e1586) - (_e784 * _e1583)) + (_e774 * _e1589)) - (_e779 * _e1580));
                            let _e1668 = ((_e779 * _e1589) + ((_e774 * _e1580) + ((_e769 * -(_e1583)) - (_e784 * _e1586))));
                            let _e1677 = (((_e779 * _e1586) + ((_e774 * _e1583) + ((_e769 * _e1580) + (_e784 * _e1589)))) < 0f);
                            let _e1681 = select(_e1668, -(_e1668), _e1677);
                            let _e1682 = select(_e1661, -(_e1661), _e1677);
                            let _e1683 = select(_e1654, -(_e1654), _e1677);
                            let _e1685 = length(vec3<f32>(_e1683, _e1682, _e1681));
                            if (_e1685 < 0.000000001f) {
                                spin_b_u002e_sroa_u002e_0_u002e_5_ = 0f;
                                spin_b_u002e_sroa_u002e_5_u002e_5_ = 0f;
                                spin_b_u002e_sroa_u002e_7_u002e_5_ = 0f;
                            } else {
                                let _e1702 = ((1.5707964f - acos(select(_e1685, 1f, (_e1685 > 1f)))) * 2f);
                                spin_b_u002e_sroa_u002e_0_u002e_5_ = ((_e1683 * _e1702) / _e1685);
                                spin_b_u002e_sroa_u002e_5_u002e_5_ = ((_e1682 * _e1702) / _e1685);
                                spin_b_u002e_sroa_u002e_7_u002e_5_ = ((_e1681 * _e1702) / _e1685);
                            }
                            let _e1713 = spin_b_u002e_sroa_u002e_0_u002e_5_;
                            let _e1715 = spin_b_u002e_sroa_u002e_5_u002e_5_;
                            let _e1717 = spin_b_u002e_sroa_u002e_7_u002e_5_;
                            let _e1738 = dot(vec3<f32>(((_e1556 * _e1604) - (_e1554 * _e1606)), ((_e1552 * _e1606) - (_e1556 * _e1602)), ((_e1554 * _e1602) - (_e1552 * _e1604))), vec3<f32>(_e1642, _e1644, _e1646));
                            let _e1741 = dot(vec3<f32>(((_e1556 * _e1608) - (_e1554 * _e1609)), ((_e1552 * _e1609) - (_e1556 * _e1607)), ((_e1554 * _e1607) - (_e1552 * _e1608))), vec3<f32>(_e1713, _e1715, _e1717));
                            let _e1748 = (_e754 - _e1571);
                            let _e1751 = (_e759 - _e1574);
                            let _e1754 = (_e764 - _e1577);
                            let _e1764 = (dot(vec3<f32>(_e1552, _e1554, _e1556), vec3<f32>(((_e607 + (_e1552 * _e1738)) - (_e1748 + (_e1552 * _e1741))), ((_e608 + (_e1554 * _e1738)) - (_e1751 + (_e1554 * _e1741))), ((_e609 + (_e1556 * _e1738)) - (_e1754 + (_e1556 * _e1741))))) + 0f);
                            let _e1766 = length(vec3<f32>(_e687, _e686, _e685));
                            if (_e1766 < 0.000000001f) {
                                spin_a_u002e_sroa_u002e_0_u002e_5_1 = 0f;
                                spin_a_u002e_sroa_u002e_5_u002e_5_1 = 0f;
                                spin_a_u002e_sroa_u002e_7_u002e_5_1 = 0f;
                            } else {
                                let _e1783 = ((1.5707964f - acos(select(_e1766, 1f, (_e1766 > 1f)))) * 2f);
                                spin_a_u002e_sroa_u002e_0_u002e_5_1 = ((_e687 * _e1783) / _e1766);
                                spin_a_u002e_sroa_u002e_5_u002e_5_1 = ((_e686 * _e1783) / _e1766);
                                spin_a_u002e_sroa_u002e_7_u002e_5_1 = ((_e685 * _e1783) / _e1766);
                            }
                            let _e1794 = spin_a_u002e_sroa_u002e_0_u002e_5_1;
                            let _e1796 = spin_a_u002e_sroa_u002e_5_u002e_5_1;
                            let _e1798 = spin_a_u002e_sroa_u002e_7_u002e_5_1;
                            let _e1800 = length(vec3<f32>(_e1683, _e1682, _e1681));
                            if (_e1800 < 0.000000001f) {
                                spin_b_u002e_sroa_u002e_0_u002e_5_1 = 0f;
                                spin_b_u002e_sroa_u002e_5_u002e_5_1 = 0f;
                                spin_b_u002e_sroa_u002e_7_u002e_5_1 = 0f;
                            } else {
                                let _e1817 = ((1.5707964f - acos(select(_e1800, 1f, (_e1800 > 1f)))) * 2f);
                                spin_b_u002e_sroa_u002e_0_u002e_5_1 = ((_e1683 * _e1817) / _e1800);
                                spin_b_u002e_sroa_u002e_5_u002e_5_1 = ((_e1682 * _e1817) / _e1800);
                                spin_b_u002e_sroa_u002e_7_u002e_5_1 = ((_e1681 * _e1817) / _e1800);
                            }
                            let _e1828 = spin_b_u002e_sroa_u002e_0_u002e_5_1;
                            let _e1830 = spin_b_u002e_sroa_u002e_5_u002e_5_1;
                            let _e1832 = spin_b_u002e_sroa_u002e_7_u002e_5_1;
                            let _e1853 = dot(vec3<f32>(((_e1598 * _e1604) - (_e1595 * _e1606)), ((_e1592 * _e1606) - (_e1598 * _e1602)), ((_e1595 * _e1602) - (_e1592 * _e1604))), vec3<f32>(_e1794, _e1796, _e1798));
                            let _e1856 = dot(vec3<f32>(((_e1598 * _e1608) - (_e1595 * _e1609)), ((_e1592 * _e1609) - (_e1598 * _e1607)), ((_e1595 * _e1607) - (_e1592 * _e1608))), vec3<f32>(_e1828, _e1830, _e1832));
                            let _e1876 = (dot(vec3<f32>(_e1592, _e1595, _e1598), vec3<f32>(((_e607 + (_e1592 * _e1853)) - (_e1748 + (_e1592 * _e1856))), ((_e608 + (_e1595 * _e1853)) - (_e1751 + (_e1595 * _e1856))), ((_e609 + (_e1598 * _e1853)) - (_e1754 + (_e1598 * _e1856))))) + 0f);
                            let _e1878 = length(vec3<f32>(_e687, _e686, _e685));
                            if (_e1878 < 0.000000001f) {
                                spin_a_u002e_sroa_u002e_0_u002e_5_2 = 0f;
                                spin_a_u002e_sroa_u002e_5_u002e_5_2 = 0f;
                                spin_a_u002e_sroa_u002e_7_u002e_5_2 = 0f;
                            } else {
                                let _e1895 = ((1.5707964f - acos(select(_e1878, 1f, (_e1878 > 1f)))) * 2f);
                                spin_a_u002e_sroa_u002e_0_u002e_5_2 = ((_e687 * _e1895) / _e1878);
                                spin_a_u002e_sroa_u002e_5_u002e_5_2 = ((_e686 * _e1895) / _e1878);
                                spin_a_u002e_sroa_u002e_7_u002e_5_2 = ((_e685 * _e1895) / _e1878);
                            }
                            let _e1906 = spin_a_u002e_sroa_u002e_0_u002e_5_2;
                            let _e1908 = spin_a_u002e_sroa_u002e_5_u002e_5_2;
                            let _e1910 = spin_a_u002e_sroa_u002e_7_u002e_5_2;
                            let _e1912 = length(vec3<f32>(_e1683, _e1682, _e1681));
                            if (_e1912 < 0.000000001f) {
                                spin_b_u002e_sroa_u002e_0_u002e_5_2 = 0f;
                                spin_b_u002e_sroa_u002e_5_u002e_5_2 = 0f;
                                spin_b_u002e_sroa_u002e_7_u002e_5_2 = 0f;
                            } else {
                                let _e1929 = ((1.5707964f - acos(select(_e1912, 1f, (_e1912 > 1f)))) * 2f);
                                spin_b_u002e_sroa_u002e_0_u002e_5_2 = ((_e1683 * _e1929) / _e1912);
                                spin_b_u002e_sroa_u002e_5_u002e_5_2 = ((_e1682 * _e1929) / _e1912);
                                spin_b_u002e_sroa_u002e_7_u002e_5_2 = ((_e1681 * _e1929) / _e1912);
                            }
                            let _e1940 = spin_b_u002e_sroa_u002e_0_u002e_5_2;
                            let _e1942 = spin_b_u002e_sroa_u002e_5_u002e_5_2;
                            let _e1944 = spin_b_u002e_sroa_u002e_7_u002e_5_2;
                            let _e1965 = dot(vec3<f32>(((_e723 * _e1104) - (_e718 * _e1105)), ((_e713 * _e1105) - (_e723 * _e1103)), ((_e718 * _e1103) - (_e713 * _e1104))), vec3<f32>(_e1906, _e1908, _e1910));
                            let _e1968 = dot(vec3<f32>(((_e723 * _e1101) - (_e718 * _e1102)), ((_e713 * _e1102) - (_e723 * _e1100)), ((_e718 * _e1100) - (_e713 * _e1101))), vec3<f32>(_e1940, _e1942, _e1944));
                            let _e1989 = (((_e1516 + 0.01f) * 0.00999999f) + dot(vec3<f32>(_e713, _e718, _e723), vec3<f32>(((_e607 + (_e713 * _e1965)) - (_e1748 + (_e713 * _e1968))), ((_e608 + (_e718 * _e1965)) - (_e1751 + (_e718 * _e1968))), ((_e609 + (_e723 * _e1965)) - (_e1754 + (_e723 * _e1968))))));
                            let _e1991 = (_e905 + (_e920 * _e1989));
                            let _e1995 = select(_e1991, 0f, (_e1991 > 0f));
                            let _e1997 = (_e910 + (_e925 * _e1764));
                            let _e1999 = (_e915 + (_e930 * _e1876));
                            let _e2001 = (_e728 * abs(_e1995));
                            let _e2003 = (_e733 * abs(_e1995));
                            if ((_e2001 <= 0f) | (_e2003 <= 0f)) {
                                if (_e2001 > 0f) {
                                    t1_u002e_sroa_u002e_0_u002e_0_1 = min(max(_e1997, -(_e2001)), _e2001);
                                } else {
                                    t1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                }
                                let _e2018 = t1_u002e_sroa_u002e_0_u002e_0_1;
                                if (_e2003 > 0f) {
                                    f_u002e_sroa_u002e_5_u002e_0_ = _e2018;
                                    f_u002e_sroa_u002e_8_u002e_0_ = min(max(_e1999, -(_e2003)), _e2003);
                                } else {
                                    f_u002e_sroa_u002e_5_u002e_0_ = _e2018;
                                    f_u002e_sroa_u002e_8_u002e_0_ = 0f;
                                }
                            } else {
                                let _e2029 = (_e1997 / _e2001);
                                let _e2030 = (_e1999 / _e2003);
                                let _e2033 = ((_e2029 * _e2029) + (_e2030 * _e2030));
                                if (_e2033 > 1f) {
                                    k_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e2033));
                                } else {
                                    k_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                }
                                let _e2043 = k_u002e_sroa_u002e_0_u002e_0_;
                                f_u002e_sroa_u002e_5_u002e_0_ = (_e1997 * _e2043);
                                f_u002e_sroa_u002e_8_u002e_0_ = (_e1999 * _e2043);
                            }
                            let _e2049 = f_u002e_sroa_u002e_5_u002e_0_;
                            let _e2051 = f_u002e_sroa_u002e_8_u002e_0_;
                            if (!((((_e1995 <= _e1995) && (0f <= 0f)) && (_e1995 == 0f))) | (abs(_e1989) >= 0.0000001f)) {
                                na_1[0u] = bitcast<u32>(_e838);
                                na_1[(0u + 1u)] = bitcast<u32>(_e839);
                                na_1[(0u + 2u)] = bitcast<u32>(_e840);
                                let _e2074 = ((_e840 * _e1097) - (_e839 * _e1099));
                                let _e2077 = ((_e838 * _e1099) - (_e840 * _e1095));
                                let _e2080 = ((_e839 * _e1095) - (_e838 * _e1097));
                                ta_1[0u] = bitcast<u32>(_e2074);
                                ta_1[(0u + 1u)] = bitcast<u32>(_e2077);
                                ta_1[(0u + 2u)] = bitcast<u32>(_e2080);
                                x_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                                loop {
                                    let _e2093 = x_u002e_sroa_u002e_0_u002e_0_2;
                                    let _e2097 = ta_1[(0u + _e2093)];
                                    let _e2099 = (_e920 * bitcast<f32>(_e2097));
                                    let _e2104 = (0u + ((_e2093 * 24u) / 4u));
                                    let _e2106 = (_e2104 + 18u);
                                    let _e2110 = na_1[(0u + _e2093)];
                                    let _e2112 = (_e920 * bitcast<f32>(_e2110));
                                    let _e2117 = (0u + ((_e2093 * 24u) / 4u));
                                    let _e2120 = h[_e2117];
                                    h[_e2117] = bitcast<u32>(((_e2112 * _e838) + bitcast<f32>(_e2120)));
                                    let _e2128 = (_e2104 + 21u);
                                    let _e2131 = h[_e2128];
                                    h[_e2128] = bitcast<u32>(((_e2099 * _e2074) + bitcast<f32>(_e2131)));
                                    let _e2139 = (_e2117 + 3u);
                                    let _e2142 = h[_e2139];
                                    h[_e2139] = bitcast<u32>(((_e2112 * _e2074) + bitcast<f32>(_e2142)));
                                    let _e2151 = h[_e2106];
                                    h[_e2106] = bitcast<u32>(((_e838 * _e2099) + bitcast<f32>(_e2151)));
                                    let _e2159 = (_e2117 + 1u);
                                    let _e2162 = h[_e2159];
                                    h[_e2159] = bitcast<u32>(((_e2112 * _e839) + bitcast<f32>(_e2162)));
                                    let _e2170 = (_e2104 + 22u);
                                    let _e2173 = h[_e2170];
                                    h[_e2170] = bitcast<u32>(((_e2099 * _e2077) + bitcast<f32>(_e2173)));
                                    let _e2181 = (_e2117 + 4u);
                                    let _e2184 = h[_e2181];
                                    h[_e2181] = bitcast<u32>(((_e2112 * _e2077) + bitcast<f32>(_e2184)));
                                    let _e2192 = (_e2104 + 19u);
                                    let _e2195 = h[_e2192];
                                    h[_e2192] = bitcast<u32>(((_e839 * _e2099) + bitcast<f32>(_e2195)));
                                    let _e2203 = (_e2117 + 2u);
                                    let _e2206 = h[_e2203];
                                    h[_e2203] = bitcast<u32>(((_e2112 * _e840) + bitcast<f32>(_e2206)));
                                    let _e2214 = (_e2104 + 23u);
                                    let _e2217 = h[_e2214];
                                    h[_e2214] = bitcast<u32>(((_e2099 * _e2080) + bitcast<f32>(_e2217)));
                                    let _e2225 = (_e2117 + 5u);
                                    let _e2228 = h[_e2225];
                                    h[_e2225] = bitcast<u32>(((_e2112 * _e2080) + bitcast<f32>(_e2228)));
                                    let _e2236 = (_e2104 + 20u);
                                    let _e2239 = h[_e2236];
                                    h[_e2236] = bitcast<u32>(((_e840 * _e2099) + bitcast<f32>(_e2239)));
                                    let _e2249 = na_1[(0u + _e2093)];
                                    let _e2252 = (0u + _e2093);
                                    let _e2255 = b[_e2252];
                                    b[_e2252] = bitcast<u32>((bitcast<f32>(_e2255) + (_e1995 * bitcast<f32>(_e2249))));
                                    let _e2264 = ta_1[(0u + _e2093)];
                                    let _e2268 = (_e2252 + 3u);
                                    let _e2271 = b[_e2268];
                                    b[_e2268] = bitcast<u32>((bitcast<f32>(_e2271) + (_e1995 * bitcast<f32>(_e2264))));
                                    let _e2278 = (_e2093 + 1u);
                                    if (_e2278 == 3u) {
                                        break;
                                    } else {
                                        x_u002e_sroa_u002e_0_u002e_0_2 = _e2278;
                                        continue;
                                    }
                                }
                            }
                            if (!((((_e2049 <= _e2049) && (0f <= 0f)) && (_e2049 == 0f))) | (abs(_e1764) >= 0.0000001f)) {
                                let _e2293 = (_e787 * _e1552);
                                let _e2294 = (_e787 * _e1554);
                                let _e2295 = (_e787 * _e1556);
                                na_2[0u] = bitcast<u32>(_e2293);
                                na_2[(0u + 1u)] = bitcast<u32>(_e2294);
                                na_2[(0u + 2u)] = bitcast<u32>(_e2295);
                                let _e2307 = ((_e2295 * _e1611) - (_e2294 * _e1612));
                                let _e2310 = ((_e2293 * _e1612) - (_e2295 * _e1610));
                                let _e2313 = ((_e2294 * _e1610) - (_e2293 * _e1611));
                                ta_2[0u] = bitcast<u32>(_e2307);
                                ta_2[(0u + 1u)] = bitcast<u32>(_e2310);
                                ta_2[(0u + 2u)] = bitcast<u32>(_e2313);
                                x_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                                loop {
                                    let _e2326 = x_u002e_sroa_u002e_0_u002e_0_3;
                                    let _e2330 = ta_2[(0u + _e2326)];
                                    let _e2332 = (_e925 * bitcast<f32>(_e2330));
                                    let _e2337 = (0u + ((_e2326 * 24u) / 4u));
                                    let _e2339 = (_e2337 + 18u);
                                    let _e2343 = na_2[(0u + _e2326)];
                                    let _e2345 = (_e925 * bitcast<f32>(_e2343));
                                    let _e2350 = (0u + ((_e2326 * 24u) / 4u));
                                    let _e2353 = h[_e2350];
                                    h[_e2350] = bitcast<u32>(((_e2345 * _e2293) + bitcast<f32>(_e2353)));
                                    let _e2361 = (_e2337 + 21u);
                                    let _e2364 = h[_e2361];
                                    h[_e2361] = bitcast<u32>(((_e2332 * _e2307) + bitcast<f32>(_e2364)));
                                    let _e2372 = (_e2350 + 3u);
                                    let _e2375 = h[_e2372];
                                    h[_e2372] = bitcast<u32>(((_e2345 * _e2307) + bitcast<f32>(_e2375)));
                                    let _e2384 = h[_e2339];
                                    h[_e2339] = bitcast<u32>(((_e2293 * _e2332) + bitcast<f32>(_e2384)));
                                    let _e2392 = (_e2350 + 1u);
                                    let _e2395 = h[_e2392];
                                    h[_e2392] = bitcast<u32>(((_e2345 * _e2294) + bitcast<f32>(_e2395)));
                                    let _e2403 = (_e2337 + 22u);
                                    let _e2406 = h[_e2403];
                                    h[_e2403] = bitcast<u32>(((_e2332 * _e2310) + bitcast<f32>(_e2406)));
                                    let _e2414 = (_e2350 + 4u);
                                    let _e2417 = h[_e2414];
                                    h[_e2414] = bitcast<u32>(((_e2345 * _e2310) + bitcast<f32>(_e2417)));
                                    let _e2425 = (_e2337 + 19u);
                                    let _e2428 = h[_e2425];
                                    h[_e2425] = bitcast<u32>(((_e2294 * _e2332) + bitcast<f32>(_e2428)));
                                    let _e2436 = (_e2350 + 2u);
                                    let _e2439 = h[_e2436];
                                    h[_e2436] = bitcast<u32>(((_e2345 * _e2295) + bitcast<f32>(_e2439)));
                                    let _e2447 = (_e2337 + 23u);
                                    let _e2450 = h[_e2447];
                                    h[_e2447] = bitcast<u32>(((_e2332 * _e2313) + bitcast<f32>(_e2450)));
                                    let _e2458 = (_e2350 + 5u);
                                    let _e2461 = h[_e2458];
                                    h[_e2458] = bitcast<u32>(((_e2345 * _e2313) + bitcast<f32>(_e2461)));
                                    let _e2469 = (_e2337 + 20u);
                                    let _e2472 = h[_e2469];
                                    h[_e2469] = bitcast<u32>(((_e2295 * _e2332) + bitcast<f32>(_e2472)));
                                    let _e2482 = na_2[(0u + _e2326)];
                                    let _e2485 = (0u + _e2326);
                                    let _e2488 = b[_e2485];
                                    b[_e2485] = bitcast<u32>((bitcast<f32>(_e2488) + (_e2049 * bitcast<f32>(_e2482))));
                                    let _e2497 = ta_2[(0u + _e2326)];
                                    let _e2501 = (_e2485 + 3u);
                                    let _e2504 = b[_e2501];
                                    b[_e2501] = bitcast<u32>((bitcast<f32>(_e2504) + (_e2049 * bitcast<f32>(_e2497))));
                                    let _e2511 = (_e2326 + 1u);
                                    if (_e2511 == 3u) {
                                        break;
                                    } else {
                                        x_u002e_sroa_u002e_0_u002e_0_3 = _e2511;
                                        continue;
                                    }
                                }
                            }
                            if (!((((_e2051 <= _e2051) && (0f <= 0f)) && (_e2051 == 0f))) | (abs(_e1876) >= 0.0000001f)) {
                                let _e2526 = (_e787 * _e1592);
                                let _e2527 = (_e787 * _e1595);
                                let _e2528 = (_e787 * _e1598);
                                na_3[0u] = bitcast<u32>(_e2526);
                                na_3[(0u + 1u)] = bitcast<u32>(_e2527);
                                na_3[(0u + 2u)] = bitcast<u32>(_e2528);
                                let _e2540 = ((_e2528 * _e1611) - (_e2527 * _e1612));
                                let _e2543 = ((_e2526 * _e1612) - (_e2528 * _e1610));
                                let _e2546 = ((_e2527 * _e1610) - (_e2526 * _e1611));
                                ta_3[0u] = bitcast<u32>(_e2540);
                                ta_3[(0u + 1u)] = bitcast<u32>(_e2543);
                                ta_3[(0u + 2u)] = bitcast<u32>(_e2546);
                                x_u002e_sroa_u002e_0_u002e_0_4 = 0u;
                                loop {
                                    let _e2559 = x_u002e_sroa_u002e_0_u002e_0_4;
                                    let _e2563 = ta_3[(0u + _e2559)];
                                    let _e2565 = (_e930 * bitcast<f32>(_e2563));
                                    let _e2570 = (0u + ((_e2559 * 24u) / 4u));
                                    let _e2572 = (_e2570 + 18u);
                                    let _e2576 = na_3[(0u + _e2559)];
                                    let _e2578 = (_e930 * bitcast<f32>(_e2576));
                                    let _e2583 = (0u + ((_e2559 * 24u) / 4u));
                                    let _e2586 = h[_e2583];
                                    h[_e2583] = bitcast<u32>(((_e2578 * _e2526) + bitcast<f32>(_e2586)));
                                    let _e2594 = (_e2570 + 21u);
                                    let _e2597 = h[_e2594];
                                    h[_e2594] = bitcast<u32>(((_e2565 * _e2540) + bitcast<f32>(_e2597)));
                                    let _e2605 = (_e2583 + 3u);
                                    let _e2608 = h[_e2605];
                                    h[_e2605] = bitcast<u32>(((_e2578 * _e2540) + bitcast<f32>(_e2608)));
                                    let _e2617 = h[_e2572];
                                    h[_e2572] = bitcast<u32>(((_e2526 * _e2565) + bitcast<f32>(_e2617)));
                                    let _e2625 = (_e2583 + 1u);
                                    let _e2628 = h[_e2625];
                                    h[_e2625] = bitcast<u32>(((_e2578 * _e2527) + bitcast<f32>(_e2628)));
                                    let _e2636 = (_e2570 + 22u);
                                    let _e2639 = h[_e2636];
                                    h[_e2636] = bitcast<u32>(((_e2565 * _e2543) + bitcast<f32>(_e2639)));
                                    let _e2647 = (_e2583 + 4u);
                                    let _e2650 = h[_e2647];
                                    h[_e2647] = bitcast<u32>(((_e2578 * _e2543) + bitcast<f32>(_e2650)));
                                    let _e2658 = (_e2570 + 19u);
                                    let _e2661 = h[_e2658];
                                    h[_e2658] = bitcast<u32>(((_e2527 * _e2565) + bitcast<f32>(_e2661)));
                                    let _e2669 = (_e2583 + 2u);
                                    let _e2672 = h[_e2669];
                                    h[_e2669] = bitcast<u32>(((_e2578 * _e2528) + bitcast<f32>(_e2672)));
                                    let _e2680 = (_e2570 + 23u);
                                    let _e2683 = h[_e2680];
                                    h[_e2680] = bitcast<u32>(((_e2565 * _e2546) + bitcast<f32>(_e2683)));
                                    let _e2691 = (_e2583 + 5u);
                                    let _e2694 = h[_e2691];
                                    h[_e2691] = bitcast<u32>(((_e2578 * _e2546) + bitcast<f32>(_e2694)));
                                    let _e2702 = (_e2570 + 20u);
                                    let _e2705 = h[_e2702];
                                    h[_e2702] = bitcast<u32>(((_e2528 * _e2565) + bitcast<f32>(_e2705)));
                                    let _e2715 = na_3[(0u + _e2559)];
                                    let _e2718 = (0u + _e2559);
                                    let _e2721 = b[_e2718];
                                    b[_e2718] = bitcast<u32>((bitcast<f32>(_e2721) + (_e2051 * bitcast<f32>(_e2715))));
                                    let _e2730 = ta_3[(0u + _e2559)];
                                    let _e2734 = (_e2718 + 3u);
                                    let _e2737 = b[_e2734];
                                    b[_e2734] = bitcast<u32>((bitcast<f32>(_e2737) + (_e2051 * bitcast<f32>(_e2730))));
                                    let _e2744 = (_e2559 + 1u);
                                    if (_e2744 == 3u) {
                                        break;
                                    } else {
                                        x_u002e_sroa_u002e_0_u002e_0_4 = _e2744;
                                        continue;
                                    }
                                }
                            }
                        }
                        let _e2749 = (_e868 + 1u);
                        if (_e2749 == _e789) {
                            break;
                        } else {
                            point_index_u002e_sroa_u002e_0_ = _e2749;
                            continue;
                        }
                    }
                }
            }
            let _e2753 = (_e691 + 1u);
            if (_e2753 == _e596) {
                break;
            } else {
                pair_index_u002e_sroa_u002e_0_ = _e2753;
                continue;
            }
        }
    }
    if (_e594 == 0u) {
    } else {
        let _e2767 = (0u + 21u);
        let _e2769 = (0u + 22u);
        let _e2771 = (0u + 23u);
        let _e2773 = (0u + 3u);
        let _e2775 = (0u + 27u);
        let _e2777 = (0u + 28u);
        let _e2779 = (0u + 29u);
        let _e2781 = (0u + 4u);
        let _e2783 = (0u + 33u);
        let _e2785 = (0u + 34u);
        let _e2787 = (0u + 35u);
        let _e2789 = (0u + 5u);
        row_index_u002e_sroa_u002e_0_ = 0u;
        loop {
            let _e2793 = row_index_u002e_sroa_u002e_0_;
            let _e2796 = ((_e2793 + u32(_e532)) * 12u);
            let _e2801 = storage_0_1_[(_e2796 + 8u)];
            let _e2804 = storage_0_1_[_e2796];
            let _e2805 = (_e2801 * _e2804);
            let _e2810 = storage_0_1_[(_e2796 | 1u)];
            let _e2811 = (_e2801 * _e2810);
            let _e2816 = storage_0_1_[(_e2796 | 2u)];
            let _e2817 = (_e2801 * _e2816);
            na_4[0u] = bitcast<u32>(_e2805);
            na_4[(0u + 1u)] = bitcast<u32>(_e2811);
            na_4[(0u + 2u)] = bitcast<u32>(_e2817);
            let _e2831 = storage_0_1_[(_e2796 + 4u)];
            let _e2836 = storage_0_1_[(_e2796 + 5u)];
            let _e2841 = storage_0_1_[(_e2796 + 6u)];
            let _e2844 = ((_e2817 * _e2836) - (_e2811 * _e2841));
            let _e2847 = ((_e2805 * _e2841) - (_e2817 * _e2831));
            let _e2850 = ((_e2811 * _e2831) - (_e2805 * _e2836));
            ta_4[0u] = bitcast<u32>(_e2844);
            ta_4[(0u + 1u)] = bitcast<u32>(_e2847);
            ta_4[(0u + 2u)] = bitcast<u32>(_e2850);
            let _e2864 = storage_0_1_[(_e2796 | 3u)];
            let _e2869 = storage_0_1_[(_e2796 + 7u)];
            let _e2874 = storage_0_1_[(_e2796 + 9u)];
            if (_e2874 > 0.5f) {
                let _e2877 = (_e2864 * _e2805);
                let _e2880 = h[_e2767];
                h[_e2767] = bitcast<u32>((bitcast<f32>(_e2880) + (_e2877 * _e2805)));
                let _e2889 = h[_e2769];
                h[_e2769] = bitcast<u32>((bitcast<f32>(_e2889) + (_e2877 * _e2811)));
                let _e2898 = h[_e2771];
                h[_e2771] = bitcast<u32>((bitcast<f32>(_e2898) + (_e2877 * _e2817)));
                let _e2908 = b[_e2773];
                b[_e2773] = bitcast<u32>((bitcast<f32>(_e2908) + (_e2869 * _e2805)));
                let _e2914 = (_e2864 * _e2811);
                let _e2917 = h[_e2775];
                h[_e2775] = bitcast<u32>((bitcast<f32>(_e2917) + (_e2914 * _e2805)));
                let _e2926 = h[_e2777];
                h[_e2777] = bitcast<u32>((bitcast<f32>(_e2926) + (_e2914 * _e2811)));
                let _e2935 = h[_e2779];
                h[_e2779] = bitcast<u32>((bitcast<f32>(_e2935) + (_e2914 * _e2817)));
                let _e2945 = b[_e2781];
                b[_e2781] = bitcast<u32>((bitcast<f32>(_e2945) + (_e2869 * _e2811)));
                let _e2951 = (_e2864 * _e2817);
                let _e2954 = h[_e2783];
                h[_e2783] = bitcast<u32>((bitcast<f32>(_e2954) + (_e2951 * _e2805)));
                let _e2963 = h[_e2785];
                h[_e2785] = bitcast<u32>((bitcast<f32>(_e2963) + (_e2951 * _e2811)));
                let _e2972 = h[_e2787];
                h[_e2787] = bitcast<u32>((bitcast<f32>(_e2972) + (_e2951 * _e2817)));
                let _e2982 = b[_e2789];
                b[_e2789] = bitcast<u32>((bitcast<f32>(_e2982) + (_e2869 * _e2817)));
            } else {
                x_u002e_sroa_u002e_0_u002e_0_ = 0u;
                loop {
                    let _e2991 = x_u002e_sroa_u002e_0_u002e_0_;
                    let _e2995 = ta_4[(0u + _e2991)];
                    let _e2997 = (_e2864 * bitcast<f32>(_e2995));
                    let _e3002 = (0u + ((_e2991 * 24u) / 4u));
                    let _e3004 = (_e3002 + 18u);
                    let _e3008 = na_4[(0u + _e2991)];
                    let _e3010 = (_e2864 * bitcast<f32>(_e3008));
                    let _e3015 = (0u + ((_e2991 * 24u) / 4u));
                    let _e3018 = h[_e3015];
                    h[_e3015] = bitcast<u32>(((_e3010 * _e2805) + bitcast<f32>(_e3018)));
                    let _e3026 = (_e3002 + 21u);
                    let _e3029 = h[_e3026];
                    h[_e3026] = bitcast<u32>(((_e2997 * _e2844) + bitcast<f32>(_e3029)));
                    let _e3037 = (_e3015 + 3u);
                    let _e3040 = h[_e3037];
                    h[_e3037] = bitcast<u32>(((_e3010 * _e2844) + bitcast<f32>(_e3040)));
                    let _e3049 = h[_e3004];
                    h[_e3004] = bitcast<u32>(((_e2805 * _e2997) + bitcast<f32>(_e3049)));
                    let _e3057 = (_e3015 + 1u);
                    let _e3060 = h[_e3057];
                    h[_e3057] = bitcast<u32>(((_e3010 * _e2811) + bitcast<f32>(_e3060)));
                    let _e3068 = (_e3002 + 22u);
                    let _e3071 = h[_e3068];
                    h[_e3068] = bitcast<u32>(((_e2997 * _e2847) + bitcast<f32>(_e3071)));
                    let _e3079 = (_e3015 + 4u);
                    let _e3082 = h[_e3079];
                    h[_e3079] = bitcast<u32>(((_e3010 * _e2847) + bitcast<f32>(_e3082)));
                    let _e3090 = (_e3002 + 19u);
                    let _e3093 = h[_e3090];
                    h[_e3090] = bitcast<u32>(((_e2811 * _e2997) + bitcast<f32>(_e3093)));
                    let _e3101 = (_e3015 + 2u);
                    let _e3104 = h[_e3101];
                    h[_e3101] = bitcast<u32>(((_e3010 * _e2817) + bitcast<f32>(_e3104)));
                    let _e3112 = (_e3002 + 23u);
                    let _e3115 = h[_e3112];
                    h[_e3112] = bitcast<u32>(((_e2997 * _e2850) + bitcast<f32>(_e3115)));
                    let _e3123 = (_e3015 + 5u);
                    let _e3126 = h[_e3123];
                    h[_e3123] = bitcast<u32>(((_e3010 * _e2850) + bitcast<f32>(_e3126)));
                    let _e3134 = (_e3002 + 20u);
                    let _e3137 = h[_e3134];
                    h[_e3134] = bitcast<u32>(((_e2817 * _e2997) + bitcast<f32>(_e3137)));
                    let _e3147 = na_4[(0u + _e2991)];
                    let _e3150 = (0u + _e2991);
                    let _e3153 = b[_e3150];
                    b[_e3150] = bitcast<u32>((bitcast<f32>(_e3153) + (_e2869 * bitcast<f32>(_e3147))));
                    let _e3162 = ta_4[(0u + _e2991)];
                    let _e3166 = (_e3150 + 3u);
                    let _e3169 = b[_e3166];
                    b[_e3166] = bitcast<u32>((bitcast<f32>(_e3169) + (_e2869 * bitcast<f32>(_e3162))));
                    let _e3176 = (_e2991 + 1u);
                    if (_e3176 == 3u) {
                        break;
                    } else {
                        x_u002e_sroa_u002e_0_u002e_0_ = _e3176;
                        continue;
                    }
                }
            }
            let _e3181 = (_e2793 + 1u);
            if (_e3181 == _e594) {
                break;
            } else {
                row_index_u002e_sroa_u002e_0_ = _e3181;
                continue;
            }
        }
    }
    let _e3186 = b[0u];
    let _e3187 = bitcast<f32>(_e3186);
    let _e3193 = b[(0u + 1u)];
    let _e3199 = b[(0u + 2u)];
    let _e3205 = b[(0u + 3u)];
    let _e3211 = b[(0u + 4u)];
    let _e3217 = b[(0u + 5u)];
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
        let _e3450 = ok_u002e_sroa_u002e_0_u002e_0_;
        let _e3452 = sroa_u002e_0_u002e_0_;
        let _e3455 = (_e3452 * 24u);
        let _e3458 = (0u + (_e3455 / 4u));
        let _e3461 = (0u + (_e3455 / 4u));
        let _e3462 = (0u + _e3452);
        let _e3465 = ((0u + _e3452) + (_e3455 / 4u));
        let _e3468 = (0u + (_e3455 / 4u));
        let _e3471 = h[_e3458];
        let _e3472 = bitcast<f32>(_e3471);
        let _e3474 = (_e3452 == 0u);
        if _e3474 {
            d[_e3462] = bitcast<u32>(_e3472);
            l[_e3465] = bitcast<u32>(1f);
            ok_u002e_sroa_u002e_0_u002e_3_ = select(0f, _e3450, !((_e3472 <= 0.000000000001f)));
        } else {
            ok_u002e_sroa_u002e_0_u002e_3_ = _e3450;
        }
        let _e3490 = ok_u002e_sroa_u002e_0_u002e_3_;
        if _e3474 {
        } else {
            let _e3493 = d[0u];
            l[_e3468] = bitcast<u32>((_e3472 / bitcast<f32>(_e3493)));
        }
        if (_e3452 == 0u) {
            ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e3490;
        } else {
            let _e3506 = h[(_e3458 + 1u)];
            let _e3510 = l[_e3461];
            let _e3514 = d[0u];
            let _e3519 = l[(0u + 6u)];
            let _e3522 = (bitcast<f32>(_e3506) - ((bitcast<f32>(_e3510) * bitcast<f32>(_e3514)) * bitcast<f32>(_e3519)));
            let _e3524 = (_e3452 == 1u);
            if _e3524 {
                d[_e3462] = bitcast<u32>(_e3522);
                l[_e3465] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_u002e_1_ = select(0f, _e3490, !((_e3522 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_u002e_1_ = _e3490;
            }
            let _e3540 = ok_u002e_sroa_u002e_0_u002e_3_u002e_1_;
            if _e3524 {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e3540;
            } else {
                let _e3544 = d[(0u + 1u)];
                l[(_e3468 + 1u)] = bitcast<u32>((_e3522 / bitcast<f32>(_e3544)));
                ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e3540;
            }
        }
        let _e3554 = ok_u002e_sroa_u002e_0_u002e_2_u002e_1_;
        if (_e3452 < 2u) {
            ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e3554;
        } else {
            let _e3562 = h[(_e3458 + 2u)];
            let _e3566 = l[_e3461];
            let _e3570 = d[0u];
            let _e3575 = l[(0u + 12u)];
            let _e3583 = l[(_e3461 + 1u)];
            let _e3587 = d[(0u + 1u)];
            let _e3592 = l[(0u + 13u)];
            let _e3595 = ((bitcast<f32>(_e3562) - ((bitcast<f32>(_e3566) * bitcast<f32>(_e3570)) * bitcast<f32>(_e3575))) - ((bitcast<f32>(_e3583) * bitcast<f32>(_e3587)) * bitcast<f32>(_e3592)));
            let _e3597 = (_e3452 == 2u);
            if _e3597 {
                d[_e3462] = bitcast<u32>(_e3595);
                l[_e3465] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_u002e_2_ = select(0f, _e3554, !((_e3595 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_u002e_2_ = _e3554;
            }
            let _e3613 = ok_u002e_sroa_u002e_0_u002e_3_u002e_2_;
            if _e3597 {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e3613;
            } else {
                let _e3617 = d[(0u + 2u)];
                l[(_e3468 + 2u)] = bitcast<u32>((_e3595 / bitcast<f32>(_e3617)));
                ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e3613;
            }
        }
        let _e3627 = ok_u002e_sroa_u002e_0_u002e_2_u002e_2_;
        if (_e3452 < 3u) {
            ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e3627;
        } else {
            let _e3635 = h[(_e3458 + 3u)];
            let _e3639 = l[_e3461];
            let _e3643 = d[0u];
            let _e3648 = l[(0u + 18u)];
            let _e3656 = l[(_e3461 + 1u)];
            let _e3660 = d[(0u + 1u)];
            let _e3665 = l[(0u + 19u)];
            let _e3673 = l[(_e3461 + 2u)];
            let _e3677 = d[(0u + 2u)];
            let _e3682 = l[(0u + 20u)];
            let _e3685 = (((bitcast<f32>(_e3635) - ((bitcast<f32>(_e3639) * bitcast<f32>(_e3643)) * bitcast<f32>(_e3648))) - ((bitcast<f32>(_e3656) * bitcast<f32>(_e3660)) * bitcast<f32>(_e3665))) - ((bitcast<f32>(_e3673) * bitcast<f32>(_e3677)) * bitcast<f32>(_e3682)));
            let _e3687 = (_e3452 == 3u);
            if _e3687 {
                d[_e3462] = bitcast<u32>(_e3685);
                l[_e3465] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_u002e_3_ = select(0f, _e3627, !((_e3685 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_u002e_3_ = _e3627;
            }
            let _e3703 = ok_u002e_sroa_u002e_0_u002e_3_u002e_3_;
            if _e3687 {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e3703;
            } else {
                let _e3707 = d[(0u + 3u)];
                l[(_e3468 + 3u)] = bitcast<u32>((_e3685 / bitcast<f32>(_e3707)));
                ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e3703;
            }
        }
        let _e3717 = ok_u002e_sroa_u002e_0_u002e_2_u002e_3_;
        if (_e3452 < 4u) {
            ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e3717;
        } else {
            let _e3725 = h[(_e3458 + 4u)];
            let _e3729 = l[_e3461];
            let _e3733 = d[0u];
            let _e3738 = l[(0u + 24u)];
            let _e3746 = l[(_e3461 + 1u)];
            let _e3750 = d[(0u + 1u)];
            let _e3755 = l[(0u + 25u)];
            let _e3763 = l[(_e3461 + 2u)];
            let _e3767 = d[(0u + 2u)];
            let _e3772 = l[(0u + 26u)];
            let _e3780 = l[(_e3461 + 3u)];
            let _e3784 = d[(0u + 3u)];
            let _e3789 = l[(0u + 27u)];
            let _e3792 = ((((bitcast<f32>(_e3725) - ((bitcast<f32>(_e3729) * bitcast<f32>(_e3733)) * bitcast<f32>(_e3738))) - ((bitcast<f32>(_e3746) * bitcast<f32>(_e3750)) * bitcast<f32>(_e3755))) - ((bitcast<f32>(_e3763) * bitcast<f32>(_e3767)) * bitcast<f32>(_e3772))) - ((bitcast<f32>(_e3780) * bitcast<f32>(_e3784)) * bitcast<f32>(_e3789)));
            let _e3794 = (_e3452 == 4u);
            if _e3794 {
                d[_e3462] = bitcast<u32>(_e3792);
                l[_e3465] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_u002e_4_ = select(0f, _e3717, !((_e3792 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_u002e_4_ = _e3717;
            }
            let _e3810 = ok_u002e_sroa_u002e_0_u002e_3_u002e_4_;
            if _e3794 {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e3810;
            } else {
                let _e3814 = d[(0u + 4u)];
                l[(_e3468 + 4u)] = bitcast<u32>((_e3792 / bitcast<f32>(_e3814)));
                ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e3810;
            }
        }
        let _e3824 = ok_u002e_sroa_u002e_0_u002e_2_u002e_4_;
        if (_e3452 < 5u) {
            ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e3824;
        } else {
            let _e3832 = h[(_e3458 + 5u)];
            let _e3836 = l[_e3461];
            let _e3840 = d[0u];
            let _e3845 = l[(0u + 30u)];
            let _e3853 = l[(_e3461 + 1u)];
            let _e3857 = d[(0u + 1u)];
            let _e3862 = l[(0u + 31u)];
            let _e3870 = l[(_e3461 + 2u)];
            let _e3874 = d[(0u + 2u)];
            let _e3879 = l[(0u + 32u)];
            let _e3887 = l[(_e3461 + 3u)];
            let _e3891 = d[(0u + 3u)];
            let _e3896 = l[(0u + 33u)];
            let _e3904 = l[(_e3461 + 4u)];
            let _e3908 = d[(0u + 4u)];
            let _e3913 = l[(0u + 34u)];
            let _e3916 = (((((bitcast<f32>(_e3832) - ((bitcast<f32>(_e3836) * bitcast<f32>(_e3840)) * bitcast<f32>(_e3845))) - ((bitcast<f32>(_e3853) * bitcast<f32>(_e3857)) * bitcast<f32>(_e3862))) - ((bitcast<f32>(_e3870) * bitcast<f32>(_e3874)) * bitcast<f32>(_e3879))) - ((bitcast<f32>(_e3887) * bitcast<f32>(_e3891)) * bitcast<f32>(_e3896))) - ((bitcast<f32>(_e3904) * bitcast<f32>(_e3908)) * bitcast<f32>(_e3913)));
            let _e3918 = (_e3452 == 5u);
            if _e3918 {
                d[_e3462] = bitcast<u32>(_e3916);
                l[_e3465] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_u002e_5_ = select(0f, _e3824, !((_e3916 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_u002e_5_ = _e3824;
            }
            let _e3934 = ok_u002e_sroa_u002e_0_u002e_3_u002e_5_;
            if _e3918 {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e3934;
            } else {
                let _e3938 = d[(0u + 5u)];
                l[(_e3468 + 5u)] = bitcast<u32>((_e3916 / bitcast<f32>(_e3938)));
                ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e3934;
            }
        }
        let _e3948 = ok_u002e_sroa_u002e_0_u002e_2_u002e_5_;
        out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e3948;
        let _e3951 = (_e3452 + 1u);
        if (_e3951 == 6u) {
            break;
        } else {
            ok_u002e_sroa_u002e_0_u002e_0_ = _e3948;
            sroa_u002e_0_u002e_0_ = _e3951;
            continue;
        }
    }
    let _e3957 = out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_;
    let _e3960 = d[0u];
    let _e3966 = l[(0u + 6u)];
    let _e3969 = ((_e3187 * bitcast<f32>(_e3966)) - bitcast<f32>(_e3193));
    let _e3974 = d[(0u + 1u)];
    let _e3980 = l[(0u + 12u)];
    let _e3988 = l[(0u + 13u)];
    let _e3991 = (((_e3187 * bitcast<f32>(_e3980)) - bitcast<f32>(_e3199)) - (bitcast<f32>(_e3988) * _e3969));
    let _e3996 = d[(0u + 2u)];
    let _e4002 = l[(0u + 18u)];
    let _e4010 = l[(0u + 19u)];
    let _e4018 = l[(0u + 20u)];
    let _e4021 = ((((_e3187 * bitcast<f32>(_e4002)) - bitcast<f32>(_e3205)) - (bitcast<f32>(_e4010) * _e3969)) - (bitcast<f32>(_e4018) * _e3991));
    let _e4026 = d[(0u + 3u)];
    let _e4033 = l[(0u + 24u)];
    let _e4041 = l[(0u + 25u)];
    let _e4049 = l[(0u + 26u)];
    let _e4057 = l[(0u + 27u)];
    let _e4060 = (((((_e3187 * bitcast<f32>(_e4033)) - bitcast<f32>(_e3211)) - (bitcast<f32>(_e4041) * _e3969)) - (bitcast<f32>(_e4049) * _e3991)) - (bitcast<f32>(_e4057) * _e4021));
    let _e4065 = d[(0u + 4u)];
    let _e4072 = l[(0u + 30u)];
    let _e4080 = l[(0u + 31u)];
    let _e4088 = l[(0u + 32u)];
    let _e4096 = l[(0u + 33u)];
    let _e4104 = l[(0u + 34u)];
    let _e4112 = d[(0u + 5u)];
    let _e4114 = (((((((_e3187 * bitcast<f32>(_e4072)) - bitcast<f32>(_e3217)) - (bitcast<f32>(_e4080) * _e3969)) - (bitcast<f32>(_e4088) * _e3991)) - (bitcast<f32>(_e4096) * _e4021)) - (bitcast<f32>(_e4104) * _e4060)) / bitcast<f32>(_e4112));
    let _e4119 = l[(0u + 34u)];
    let _e4122 = ((_e4060 / bitcast<f32>(_e4065)) - (bitcast<f32>(_e4119) * _e4114));
    let _e4127 = l[(0u + 27u)];
    let _e4135 = l[(0u + 33u)];
    let _e4138 = (((_e4021 / bitcast<f32>(_e4026)) - (bitcast<f32>(_e4127) * _e4122)) - (bitcast<f32>(_e4135) * _e4114));
    let _e4143 = l[(0u + 20u)];
    let _e4149 = l[(0u + 26u)];
    let _e4155 = l[(0u + 32u)];
    let _e4161 = l[(0u + 13u)];
    let _e4167 = l[(0u + 19u)];
    let _e4173 = l[(0u + 25u)];
    let _e4179 = l[(0u + 31u)];
    let _e4185 = l[(0u + 6u)];
    let _e4191 = l[(0u + 12u)];
    let _e4197 = l[(0u + 18u)];
    let _e4203 = l[(0u + 24u)];
    let _e4209 = l[(0u + 30u)];
    if (_e3957 > 0.5f) {
        let _e4221 = ((((_e3991 / bitcast<f32>(_e3996)) - (bitcast<f32>(_e4143) * _e4138)) - (bitcast<f32>(_e4149) * _e4122)) - (bitcast<f32>(_e4155) * _e4114));
        let _e4229 = (((((_e3969 / bitcast<f32>(_e3974)) - (bitcast<f32>(_e4161) * _e4221)) - (bitcast<f32>(_e4167) * _e4138)) - (bitcast<f32>(_e4173) * _e4122)) - (bitcast<f32>(_e4179) * _e4114));
        let _e4239 = ((((((-(_e3187) / bitcast<f32>(_e3960)) - (bitcast<f32>(_e4185) * _e4229)) - (bitcast<f32>(_e4191) * _e4221)) - (bitcast<f32>(_e4197) * _e4138)) - (bitcast<f32>(_e4203) * _e4122)) - (bitcast<f32>(_e4209) * _e4114));
        storage_0_2_[_e243] = _e4239;
        storage_0_2_[_e248] = _e4229;
        storage_0_2_[_e253] = _e4221;
        let _e4247 = (_e243 | 4u);
        storage_0_2_[_e4247] = _e4138;
        storage_0_2_[(_e243 | 5u)] = _e4122;
        storage_0_2_[(_e243 | 6u)] = _e4114;
        storage_0_3_[global_invocation_id.x] = 1f;
        let _e4263 = storage_0_6_[_e243];
        storage_0_6_[_e243] = (_e4239 + _e4263);
        let _e4269 = storage_0_6_[_e248];
        storage_0_6_[_e248] = (_e4229 + _e4269);
        let _e4275 = storage_0_6_[_e253];
        storage_0_6_[_e253] = (_e4221 + _e4275);
        let _e4281 = storage_0_6_[_e4247];
        let _e4286 = storage_0_6_[(_e243 | 5u)];
        let _e4291 = storage_0_6_[(_e243 | 6u)];
        let _e4296 = storage_0_6_[(_e243 | 7u)];
        let _e4298 = length(vec3<f32>(_e4138, _e4122, _e4114));
        if (_e4298 < 0.000000001f) {
            q11_u002e_sroa_u002e_0_u002e_0_ = _e4281;
            q11_u002e_sroa_u002e_6_u002e_0_ = _e4286;
            q11_u002e_sroa_u002e_8_u002e_0_ = _e4291;
            q11_u002e_sroa_u002e_10_u002e_0_ = _e4296;
        } else {
            let _e4306 = (_e4298 * 0.5f);
            let _e4308 = (sin(_e4306) / _e4298);
            let _e4309 = cos(_e4306);
            let _e4310 = (_e4138 * _e4308);
            let _e4311 = (_e4122 * _e4308);
            let _e4312 = (_e4114 * _e4308);
            let _e4319 = ((((_e4309 * _e4281) + (_e4310 * _e4296)) + (_e4311 * _e4291)) - (_e4312 * _e4286));
            let _e4326 = ((_e4312 * _e4281) + ((_e4311 * _e4296) + ((_e4309 * _e4286) - (_e4310 * _e4291))));
            let _e4333 = ((_e4312 * _e4296) + (((_e4309 * _e4291) + (_e4310 * _e4286)) - (_e4311 * _e4281)));
            let _e4340 = ((((_e4309 * _e4296) - (_e4310 * _e4281)) - (_e4311 * _e4286)) - (_e4312 * _e4291));
            let _e4348 = sqrt((dot(vec2<f32>(_e4319, _e4319), vec2<f32>(_e4326, _e4326)) + dot(vec2<f32>(_e4333, _e4333), vec2<f32>(_e4340, _e4340))));
            if (_e4348 > 0.000000001f) {
                q11_u002e_sroa_u002e_0_u002e_0_ = (_e4319 / _e4348);
                q11_u002e_sroa_u002e_6_u002e_0_ = (_e4326 / _e4348);
                q11_u002e_sroa_u002e_8_u002e_0_ = (_e4333 / _e4348);
                q11_u002e_sroa_u002e_10_u002e_0_ = (_e4340 / _e4348);
            } else {
                q11_u002e_sroa_u002e_0_u002e_0_ = 0f;
                q11_u002e_sroa_u002e_6_u002e_0_ = 0f;
                q11_u002e_sroa_u002e_8_u002e_0_ = 0f;
                q11_u002e_sroa_u002e_10_u002e_0_ = 1f;
            }
        }
        let _e4368 = q11_u002e_sroa_u002e_0_u002e_0_;
        let _e4370 = q11_u002e_sroa_u002e_6_u002e_0_;
        let _e4372 = q11_u002e_sroa_u002e_8_u002e_0_;
        let _e4374 = q11_u002e_sroa_u002e_10_u002e_0_;
        storage_0_6_[_e4247] = _e4368;
        storage_0_6_[(_e243 | 5u)] = _e4370;
        storage_0_6_[(_e243 | 6u)] = _e4372;
        storage_0_6_[(_e243 | 7u)] = _e4374;
    }
    if !((_e3957 <= 0.5f)) {
    } else {
        storage_0_2_[_e243] = 0f;
        storage_0_2_[_e248] = 0f;
        storage_0_2_[_e253] = 0f;
        storage_0_2_[(_e243 | 4u)] = 0f;
        storage_0_2_[(_e243 | 5u)] = 0f;
        storage_0_2_[(_e243 | 6u)] = 0f;
        storage_0_3_[global_invocation_id.x] = 0f;
    }
    return;
}
