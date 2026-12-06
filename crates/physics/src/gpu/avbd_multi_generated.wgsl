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
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<f32>;
@group(0) @binding(3)
var<storage, read_write> storage_0_3_: array<f32>;
@group(0) @binding(6)
var<storage, read_write> storage_0_6_: array<f32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_multi(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var h_u002e_sroa_u002e_0_u002e_0_: f32;
    var q_u002e_sroa_u002e_0_u002e_0_: f32;
    var q_u002e_sroa_u002e_6_u002e_0_: f32;
    var q_u002e_sroa_u002e_9_u002e_0_: f32;
    var q_u002e_sroa_u002e_12_u002e_0_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_1_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_2_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_4_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_5_: f32;
    var row_index_u002e_sroa_u002e_0_: u32;
    var ok_u002e_sroa_u002e_0_u002e_0_: f32;
    var sroa_u002e_0_u002e_0_: u32;
    var x_u002e_sroa_u002e_0_u002e_0_: u32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_1_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_2_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_4_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_5_: f32;
    var d: array<u32, 6>;
    var l: array<u32, 36>;
    var ta: array<u32, 3>;
    var na: array<u32, 3>;
    var b: array<u32, 6>;
    var h: array<u32, 36>;
    var out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_: f32;

    let _e11 = uniform_struct_0_4_.f0_;
    if (global_invocation_id.x < _e11) {
    } else {
        return;
    }
    let _e14 = (global_invocation_id.x << 4u);
    let _e17 = uniform_struct_0_5_.f0_;
    let _e22 = storage_0_0_[(_e14 | 3u)];
    if (_e22 > 0f) {
        let _e25 = (_e17 * _e17);
        if (_e25 > 0.000000000001f) {
            h_u002e_sroa_u002e_0_u002e_0_ = (1f / (_e22 * _e25));
        } else {
            h_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        h_u002e_sroa_u002e_0_u002e_0_ = 0f;
    }
    let _e37 = h_u002e_sroa_u002e_0_u002e_0_;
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
    h[0u] = bitcast<u32>(_e37);
    h[(0u + 7u)] = bitcast<u32>(_e37);
    h[(0u + 14u)] = bitcast<u32>(_e37);
    let _e196 = storage_0_0_[_e14];
    let _e197 = (_e17 * _e17);
    let _e199 = (_e197 > 0.000000000001f);
    h[(0u + 21u)] = bitcast<u32>(select(0f, (_e196 / _e197), _e199));
    let _e212 = storage_0_0_[(_e14 | 1u)];
    h[(0u + 28u)] = bitcast<u32>(select(0f, (_e212 / _e197), _e199));
    let _e225 = storage_0_0_[(_e14 | 2u)];
    h[(0u + 35u)] = bitcast<u32>(select(0f, (_e225 / _e197), _e199));
    b[0u] = 0u;
    b[(0u + 1u)] = 0u;
    b[(0u + 2u)] = 0u;
    b[(0u + 3u)] = 0u;
    b[(0u + 4u)] = 0u;
    b[(0u + 5u)] = 0u;
    let _e261 = storage_0_0_[(_e14 | 4u)];
    b[0u] = bitcast<u32>(_e261);
    let _e269 = storage_0_0_[(_e14 | 5u)];
    b[(0u + 1u)] = bitcast<u32>(_e269);
    let _e279 = storage_0_0_[(_e14 | 6u)];
    b[(0u + 2u)] = bitcast<u32>(_e279);
    let _e289 = storage_0_0_[(_e14 | 8u)];
    b[(0u + 3u)] = bitcast<u32>(_e289);
    let _e299 = storage_0_0_[(_e14 | 9u)];
    b[(0u + 4u)] = bitcast<u32>(_e299);
    let _e309 = storage_0_0_[(_e14 | 10u)];
    b[(0u + 5u)] = bitcast<u32>(_e309);
    let _e319 = storage_0_0_[(_e14 | 12u)];
    let _e325 = storage_0_0_[(_e14 | 13u)];
    let _e326 = u32(_e325);
    if (_e326 == 0u) {
    } else {
        let _e338 = (0u + 21u);
        let _e340 = (0u + 22u);
        let _e342 = (0u + 23u);
        let _e344 = (0u + 3u);
        let _e346 = (0u + 27u);
        let _e348 = (0u + 28u);
        let _e350 = (0u + 29u);
        let _e352 = (0u + 4u);
        let _e354 = (0u + 33u);
        let _e356 = (0u + 34u);
        let _e358 = (0u + 35u);
        let _e360 = (0u + 5u);
        row_index_u002e_sroa_u002e_0_ = 0u;
        loop {
            let _e364 = row_index_u002e_sroa_u002e_0_;
            let _e367 = ((_e364 + u32(_e319)) * 12u);
            let _e372 = storage_0_1_[(_e367 + 8u)];
            let _e375 = storage_0_1_[_e367];
            let _e376 = (_e372 * _e375);
            let _e381 = storage_0_1_[(_e367 | 1u)];
            let _e382 = (_e372 * _e381);
            let _e387 = storage_0_1_[(_e367 | 2u)];
            let _e388 = (_e372 * _e387);
            na[0u] = bitcast<u32>(_e376);
            na[(0u + 1u)] = bitcast<u32>(_e382);
            na[(0u + 2u)] = bitcast<u32>(_e388);
            let _e402 = storage_0_1_[(_e367 + 4u)];
            let _e407 = storage_0_1_[(_e367 + 5u)];
            let _e412 = storage_0_1_[(_e367 + 6u)];
            let _e415 = ((_e388 * _e407) - (_e382 * _e412));
            let _e418 = ((_e376 * _e412) - (_e388 * _e402));
            let _e421 = ((_e382 * _e402) - (_e376 * _e407));
            ta[0u] = bitcast<u32>(_e415);
            ta[(0u + 1u)] = bitcast<u32>(_e418);
            ta[(0u + 2u)] = bitcast<u32>(_e421);
            let _e435 = storage_0_1_[(_e367 | 3u)];
            let _e440 = storage_0_1_[(_e367 + 7u)];
            let _e445 = storage_0_1_[(_e367 + 9u)];
            if (_e445 > 0.5f) {
                let _e448 = (_e435 * _e376);
                let _e451 = h[_e338];
                h[_e338] = bitcast<u32>((bitcast<f32>(_e451) + (_e448 * _e376)));
                let _e460 = h[_e340];
                h[_e340] = bitcast<u32>((bitcast<f32>(_e460) + (_e448 * _e382)));
                let _e469 = h[_e342];
                h[_e342] = bitcast<u32>((bitcast<f32>(_e469) + (_e448 * _e388)));
                let _e479 = b[_e344];
                b[_e344] = bitcast<u32>((bitcast<f32>(_e479) + (_e440 * _e376)));
                let _e485 = (_e435 * _e382);
                let _e488 = h[_e346];
                h[_e346] = bitcast<u32>((bitcast<f32>(_e488) + (_e485 * _e376)));
                let _e497 = h[_e348];
                h[_e348] = bitcast<u32>((bitcast<f32>(_e497) + (_e485 * _e382)));
                let _e506 = h[_e350];
                h[_e350] = bitcast<u32>((bitcast<f32>(_e506) + (_e485 * _e388)));
                let _e516 = b[_e352];
                b[_e352] = bitcast<u32>((bitcast<f32>(_e516) + (_e440 * _e382)));
                let _e522 = (_e435 * _e388);
                let _e525 = h[_e354];
                h[_e354] = bitcast<u32>((bitcast<f32>(_e525) + (_e522 * _e376)));
                let _e534 = h[_e356];
                h[_e356] = bitcast<u32>((bitcast<f32>(_e534) + (_e522 * _e382)));
                let _e543 = h[_e358];
                h[_e358] = bitcast<u32>((bitcast<f32>(_e543) + (_e522 * _e388)));
                let _e553 = b[_e360];
                b[_e360] = bitcast<u32>((bitcast<f32>(_e553) + (_e440 * _e388)));
            } else {
                x_u002e_sroa_u002e_0_u002e_0_ = 0u;
                loop {
                    let _e562 = x_u002e_sroa_u002e_0_u002e_0_;
                    let _e566 = ta[(0u + _e562)];
                    let _e568 = (_e435 * bitcast<f32>(_e566));
                    let _e573 = (0u + ((_e562 * 24u) / 4u));
                    let _e575 = (_e573 + 18u);
                    let _e579 = na[(0u + _e562)];
                    let _e581 = (_e435 * bitcast<f32>(_e579));
                    let _e586 = (0u + ((_e562 * 24u) / 4u));
                    let _e589 = h[_e586];
                    h[_e586] = bitcast<u32>(((_e581 * _e376) + bitcast<f32>(_e589)));
                    let _e597 = (_e573 + 21u);
                    let _e600 = h[_e597];
                    h[_e597] = bitcast<u32>(((_e568 * _e415) + bitcast<f32>(_e600)));
                    let _e608 = (_e586 + 3u);
                    let _e611 = h[_e608];
                    h[_e608] = bitcast<u32>(((_e581 * _e415) + bitcast<f32>(_e611)));
                    let _e620 = h[_e575];
                    h[_e575] = bitcast<u32>(((_e376 * _e568) + bitcast<f32>(_e620)));
                    let _e628 = (_e586 + 1u);
                    let _e631 = h[_e628];
                    h[_e628] = bitcast<u32>(((_e581 * _e382) + bitcast<f32>(_e631)));
                    let _e639 = (_e573 + 22u);
                    let _e642 = h[_e639];
                    h[_e639] = bitcast<u32>(((_e568 * _e418) + bitcast<f32>(_e642)));
                    let _e650 = (_e586 + 4u);
                    let _e653 = h[_e650];
                    h[_e650] = bitcast<u32>(((_e581 * _e418) + bitcast<f32>(_e653)));
                    let _e661 = (_e573 + 19u);
                    let _e664 = h[_e661];
                    h[_e661] = bitcast<u32>(((_e382 * _e568) + bitcast<f32>(_e664)));
                    let _e672 = (_e586 + 2u);
                    let _e675 = h[_e672];
                    h[_e672] = bitcast<u32>(((_e581 * _e388) + bitcast<f32>(_e675)));
                    let _e683 = (_e573 + 23u);
                    let _e686 = h[_e683];
                    h[_e683] = bitcast<u32>(((_e568 * _e421) + bitcast<f32>(_e686)));
                    let _e694 = (_e586 + 5u);
                    let _e697 = h[_e694];
                    h[_e694] = bitcast<u32>(((_e581 * _e421) + bitcast<f32>(_e697)));
                    let _e705 = (_e573 + 20u);
                    let _e708 = h[_e705];
                    h[_e705] = bitcast<u32>(((_e388 * _e568) + bitcast<f32>(_e708)));
                    let _e718 = na[(0u + _e562)];
                    let _e721 = (0u + _e562);
                    let _e724 = b[_e721];
                    b[_e721] = bitcast<u32>((bitcast<f32>(_e724) + (_e440 * bitcast<f32>(_e718))));
                    let _e733 = ta[(0u + _e562)];
                    let _e737 = (_e721 + 3u);
                    let _e740 = b[_e737];
                    b[_e737] = bitcast<u32>((bitcast<f32>(_e740) + (_e440 * bitcast<f32>(_e733))));
                    let _e747 = (_e562 + 1u);
                    if (_e747 == 3u) {
                        break;
                    } else {
                        x_u002e_sroa_u002e_0_u002e_0_ = _e747;
                        continue;
                    }
                }
            }
            let _e752 = (_e364 + 1u);
            if (_e752 == _e326) {
                break;
            } else {
                row_index_u002e_sroa_u002e_0_ = _e752;
                continue;
            }
        }
    }
    let _e757 = b[0u];
    let _e758 = bitcast<f32>(_e757);
    let _e764 = b[(0u + 1u)];
    let _e770 = b[(0u + 2u)];
    let _e776 = b[(0u + 3u)];
    let _e782 = b[(0u + 4u)];
    let _e788 = b[(0u + 5u)];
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
        let _e1021 = ok_u002e_sroa_u002e_0_u002e_0_;
        let _e1023 = sroa_u002e_0_u002e_0_;
        let _e1026 = (_e1023 * 24u);
        let _e1029 = (0u + (_e1026 / 4u));
        let _e1032 = (0u + (_e1026 / 4u));
        let _e1033 = (0u + _e1023);
        let _e1036 = ((0u + _e1023) + (_e1026 / 4u));
        let _e1039 = (0u + (_e1026 / 4u));
        let _e1042 = h[_e1029];
        let _e1043 = bitcast<f32>(_e1042);
        let _e1045 = (_e1023 == 0u);
        if _e1045 {
            d[_e1033] = bitcast<u32>(_e1043);
            l[_e1036] = bitcast<u32>(1f);
            ok_u002e_sroa_u002e_0_u002e_3_ = select(0f, _e1021, !((_e1043 <= 0.000000000001f)));
        } else {
            ok_u002e_sroa_u002e_0_u002e_3_ = _e1021;
        }
        let _e1061 = ok_u002e_sroa_u002e_0_u002e_3_;
        if _e1045 {
        } else {
            let _e1064 = d[0u];
            l[_e1039] = bitcast<u32>((_e1043 / bitcast<f32>(_e1064)));
        }
        if (_e1023 == 0u) {
            ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e1061;
        } else {
            let _e1077 = h[(_e1029 + 1u)];
            let _e1081 = l[_e1032];
            let _e1085 = d[0u];
            let _e1090 = l[(0u + 6u)];
            let _e1093 = (bitcast<f32>(_e1077) - ((bitcast<f32>(_e1081) * bitcast<f32>(_e1085)) * bitcast<f32>(_e1090)));
            let _e1095 = (_e1023 == 1u);
            if _e1095 {
                d[_e1033] = bitcast<u32>(_e1093);
                l[_e1036] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_u002e_1_ = select(0f, _e1061, !((_e1093 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_u002e_1_ = _e1061;
            }
            let _e1111 = ok_u002e_sroa_u002e_0_u002e_3_u002e_1_;
            if _e1095 {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e1111;
            } else {
                let _e1115 = d[(0u + 1u)];
                l[(_e1039 + 1u)] = bitcast<u32>((_e1093 / bitcast<f32>(_e1115)));
                ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e1111;
            }
        }
        let _e1125 = ok_u002e_sroa_u002e_0_u002e_2_u002e_1_;
        if (_e1023 < 2u) {
            ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e1125;
        } else {
            let _e1133 = h[(_e1029 + 2u)];
            let _e1137 = l[_e1032];
            let _e1141 = d[0u];
            let _e1146 = l[(0u + 12u)];
            let _e1154 = l[(_e1032 + 1u)];
            let _e1158 = d[(0u + 1u)];
            let _e1163 = l[(0u + 13u)];
            let _e1166 = ((bitcast<f32>(_e1133) - ((bitcast<f32>(_e1137) * bitcast<f32>(_e1141)) * bitcast<f32>(_e1146))) - ((bitcast<f32>(_e1154) * bitcast<f32>(_e1158)) * bitcast<f32>(_e1163)));
            let _e1168 = (_e1023 == 2u);
            if _e1168 {
                d[_e1033] = bitcast<u32>(_e1166);
                l[_e1036] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_u002e_2_ = select(0f, _e1125, !((_e1166 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_u002e_2_ = _e1125;
            }
            let _e1184 = ok_u002e_sroa_u002e_0_u002e_3_u002e_2_;
            if _e1168 {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e1184;
            } else {
                let _e1188 = d[(0u + 2u)];
                l[(_e1039 + 2u)] = bitcast<u32>((_e1166 / bitcast<f32>(_e1188)));
                ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e1184;
            }
        }
        let _e1198 = ok_u002e_sroa_u002e_0_u002e_2_u002e_2_;
        if (_e1023 < 3u) {
            ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e1198;
        } else {
            let _e1206 = h[(_e1029 + 3u)];
            let _e1210 = l[_e1032];
            let _e1214 = d[0u];
            let _e1219 = l[(0u + 18u)];
            let _e1227 = l[(_e1032 + 1u)];
            let _e1231 = d[(0u + 1u)];
            let _e1236 = l[(0u + 19u)];
            let _e1244 = l[(_e1032 + 2u)];
            let _e1248 = d[(0u + 2u)];
            let _e1253 = l[(0u + 20u)];
            let _e1256 = (((bitcast<f32>(_e1206) - ((bitcast<f32>(_e1210) * bitcast<f32>(_e1214)) * bitcast<f32>(_e1219))) - ((bitcast<f32>(_e1227) * bitcast<f32>(_e1231)) * bitcast<f32>(_e1236))) - ((bitcast<f32>(_e1244) * bitcast<f32>(_e1248)) * bitcast<f32>(_e1253)));
            let _e1258 = (_e1023 == 3u);
            if _e1258 {
                d[_e1033] = bitcast<u32>(_e1256);
                l[_e1036] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_u002e_3_ = select(0f, _e1198, !((_e1256 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_u002e_3_ = _e1198;
            }
            let _e1274 = ok_u002e_sroa_u002e_0_u002e_3_u002e_3_;
            if _e1258 {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e1274;
            } else {
                let _e1278 = d[(0u + 3u)];
                l[(_e1039 + 3u)] = bitcast<u32>((_e1256 / bitcast<f32>(_e1278)));
                ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e1274;
            }
        }
        let _e1288 = ok_u002e_sroa_u002e_0_u002e_2_u002e_3_;
        if (_e1023 < 4u) {
            ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e1288;
        } else {
            let _e1296 = h[(_e1029 + 4u)];
            let _e1300 = l[_e1032];
            let _e1304 = d[0u];
            let _e1309 = l[(0u + 24u)];
            let _e1317 = l[(_e1032 + 1u)];
            let _e1321 = d[(0u + 1u)];
            let _e1326 = l[(0u + 25u)];
            let _e1334 = l[(_e1032 + 2u)];
            let _e1338 = d[(0u + 2u)];
            let _e1343 = l[(0u + 26u)];
            let _e1351 = l[(_e1032 + 3u)];
            let _e1355 = d[(0u + 3u)];
            let _e1360 = l[(0u + 27u)];
            let _e1363 = ((((bitcast<f32>(_e1296) - ((bitcast<f32>(_e1300) * bitcast<f32>(_e1304)) * bitcast<f32>(_e1309))) - ((bitcast<f32>(_e1317) * bitcast<f32>(_e1321)) * bitcast<f32>(_e1326))) - ((bitcast<f32>(_e1334) * bitcast<f32>(_e1338)) * bitcast<f32>(_e1343))) - ((bitcast<f32>(_e1351) * bitcast<f32>(_e1355)) * bitcast<f32>(_e1360)));
            let _e1365 = (_e1023 == 4u);
            if _e1365 {
                d[_e1033] = bitcast<u32>(_e1363);
                l[_e1036] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_u002e_4_ = select(0f, _e1288, !((_e1363 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_u002e_4_ = _e1288;
            }
            let _e1381 = ok_u002e_sroa_u002e_0_u002e_3_u002e_4_;
            if _e1365 {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e1381;
            } else {
                let _e1385 = d[(0u + 4u)];
                l[(_e1039 + 4u)] = bitcast<u32>((_e1363 / bitcast<f32>(_e1385)));
                ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e1381;
            }
        }
        let _e1395 = ok_u002e_sroa_u002e_0_u002e_2_u002e_4_;
        if (_e1023 < 5u) {
            ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e1395;
        } else {
            let _e1403 = h[(_e1029 + 5u)];
            let _e1407 = l[_e1032];
            let _e1411 = d[0u];
            let _e1416 = l[(0u + 30u)];
            let _e1424 = l[(_e1032 + 1u)];
            let _e1428 = d[(0u + 1u)];
            let _e1433 = l[(0u + 31u)];
            let _e1441 = l[(_e1032 + 2u)];
            let _e1445 = d[(0u + 2u)];
            let _e1450 = l[(0u + 32u)];
            let _e1458 = l[(_e1032 + 3u)];
            let _e1462 = d[(0u + 3u)];
            let _e1467 = l[(0u + 33u)];
            let _e1475 = l[(_e1032 + 4u)];
            let _e1479 = d[(0u + 4u)];
            let _e1484 = l[(0u + 34u)];
            let _e1487 = (((((bitcast<f32>(_e1403) - ((bitcast<f32>(_e1407) * bitcast<f32>(_e1411)) * bitcast<f32>(_e1416))) - ((bitcast<f32>(_e1424) * bitcast<f32>(_e1428)) * bitcast<f32>(_e1433))) - ((bitcast<f32>(_e1441) * bitcast<f32>(_e1445)) * bitcast<f32>(_e1450))) - ((bitcast<f32>(_e1458) * bitcast<f32>(_e1462)) * bitcast<f32>(_e1467))) - ((bitcast<f32>(_e1475) * bitcast<f32>(_e1479)) * bitcast<f32>(_e1484)));
            let _e1489 = (_e1023 == 5u);
            if _e1489 {
                d[_e1033] = bitcast<u32>(_e1487);
                l[_e1036] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_u002e_5_ = select(0f, _e1395, !((_e1487 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_u002e_5_ = _e1395;
            }
            let _e1505 = ok_u002e_sroa_u002e_0_u002e_3_u002e_5_;
            if _e1489 {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e1505;
            } else {
                let _e1509 = d[(0u + 5u)];
                l[(_e1039 + 5u)] = bitcast<u32>((_e1487 / bitcast<f32>(_e1509)));
                ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e1505;
            }
        }
        let _e1519 = ok_u002e_sroa_u002e_0_u002e_2_u002e_5_;
        out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e1519;
        let _e1522 = (_e1023 + 1u);
        if (_e1522 == 6u) {
            break;
        } else {
            ok_u002e_sroa_u002e_0_u002e_0_ = _e1519;
            sroa_u002e_0_u002e_0_ = _e1522;
            continue;
        }
    }
    let _e1528 = out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_;
    let _e1531 = d[0u];
    let _e1537 = l[(0u + 6u)];
    let _e1540 = ((_e758 * bitcast<f32>(_e1537)) - bitcast<f32>(_e764));
    let _e1545 = d[(0u + 1u)];
    let _e1551 = l[(0u + 12u)];
    let _e1559 = l[(0u + 13u)];
    let _e1562 = (((_e758 * bitcast<f32>(_e1551)) - bitcast<f32>(_e770)) - (bitcast<f32>(_e1559) * _e1540));
    let _e1567 = d[(0u + 2u)];
    let _e1573 = l[(0u + 18u)];
    let _e1581 = l[(0u + 19u)];
    let _e1589 = l[(0u + 20u)];
    let _e1592 = ((((_e758 * bitcast<f32>(_e1573)) - bitcast<f32>(_e776)) - (bitcast<f32>(_e1581) * _e1540)) - (bitcast<f32>(_e1589) * _e1562));
    let _e1597 = d[(0u + 3u)];
    let _e1604 = l[(0u + 24u)];
    let _e1612 = l[(0u + 25u)];
    let _e1620 = l[(0u + 26u)];
    let _e1628 = l[(0u + 27u)];
    let _e1631 = (((((_e758 * bitcast<f32>(_e1604)) - bitcast<f32>(_e782)) - (bitcast<f32>(_e1612) * _e1540)) - (bitcast<f32>(_e1620) * _e1562)) - (bitcast<f32>(_e1628) * _e1592));
    let _e1636 = d[(0u + 4u)];
    let _e1643 = l[(0u + 30u)];
    let _e1651 = l[(0u + 31u)];
    let _e1659 = l[(0u + 32u)];
    let _e1667 = l[(0u + 33u)];
    let _e1675 = l[(0u + 34u)];
    let _e1683 = d[(0u + 5u)];
    let _e1685 = (((((((_e758 * bitcast<f32>(_e1643)) - bitcast<f32>(_e788)) - (bitcast<f32>(_e1651) * _e1540)) - (bitcast<f32>(_e1659) * _e1562)) - (bitcast<f32>(_e1667) * _e1592)) - (bitcast<f32>(_e1675) * _e1631)) / bitcast<f32>(_e1683));
    let _e1690 = l[(0u + 34u)];
    let _e1693 = ((_e1631 / bitcast<f32>(_e1636)) - (bitcast<f32>(_e1690) * _e1685));
    let _e1698 = l[(0u + 27u)];
    let _e1706 = l[(0u + 33u)];
    let _e1709 = (((_e1592 / bitcast<f32>(_e1597)) - (bitcast<f32>(_e1698) * _e1693)) - (bitcast<f32>(_e1706) * _e1685));
    let _e1714 = l[(0u + 20u)];
    let _e1720 = l[(0u + 26u)];
    let _e1726 = l[(0u + 32u)];
    let _e1732 = l[(0u + 13u)];
    let _e1738 = l[(0u + 19u)];
    let _e1744 = l[(0u + 25u)];
    let _e1750 = l[(0u + 31u)];
    let _e1756 = l[(0u + 6u)];
    let _e1762 = l[(0u + 12u)];
    let _e1768 = l[(0u + 18u)];
    let _e1774 = l[(0u + 24u)];
    let _e1780 = l[(0u + 30u)];
    let _e1783 = (global_invocation_id.x << 3u);
    if (_e1528 > 0.5f) {
        let _e1794 = ((((_e1562 / bitcast<f32>(_e1567)) - (bitcast<f32>(_e1714) * _e1709)) - (bitcast<f32>(_e1720) * _e1693)) - (bitcast<f32>(_e1726) * _e1685));
        let _e1802 = (((((_e1540 / bitcast<f32>(_e1545)) - (bitcast<f32>(_e1732) * _e1794)) - (bitcast<f32>(_e1738) * _e1709)) - (bitcast<f32>(_e1744) * _e1693)) - (bitcast<f32>(_e1750) * _e1685));
        let _e1812 = ((((((-(_e758) / bitcast<f32>(_e1531)) - (bitcast<f32>(_e1756) * _e1802)) - (bitcast<f32>(_e1762) * _e1794)) - (bitcast<f32>(_e1768) * _e1709)) - (bitcast<f32>(_e1774) * _e1693)) - (bitcast<f32>(_e1780) * _e1685));
        storage_0_2_[_e1783] = _e1812;
        let _e1816 = (_e1783 | 1u);
        storage_0_2_[_e1816] = _e1802;
        let _e1820 = (_e1783 | 2u);
        storage_0_2_[_e1820] = _e1794;
        let _e1824 = (_e1783 | 4u);
        storage_0_2_[_e1824] = _e1709;
        let _e1828 = (_e1783 | 5u);
        storage_0_2_[_e1828] = _e1693;
        let _e1832 = (_e1783 | 6u);
        storage_0_2_[_e1832] = _e1685;
        storage_0_3_[global_invocation_id.x] = 1f;
        let _e1840 = storage_0_6_[_e1783];
        storage_0_6_[_e1783] = (_e1812 + _e1840);
        let _e1846 = storage_0_6_[_e1816];
        storage_0_6_[_e1816] = (_e1802 + _e1846);
        let _e1852 = storage_0_6_[_e1820];
        storage_0_6_[_e1820] = (_e1794 + _e1852);
        let _e1858 = storage_0_6_[_e1824];
        let _e1861 = storage_0_6_[_e1828];
        let _e1864 = storage_0_6_[_e1832];
        let _e1866 = (_e1783 | 7u);
        let _e1869 = storage_0_6_[_e1866];
        let _e1871 = length(vec3<f32>(_e1709, _e1693, _e1685));
        if (_e1871 < 0.000000001f) {
            q_u002e_sroa_u002e_0_u002e_0_ = _e1858;
            q_u002e_sroa_u002e_6_u002e_0_ = _e1861;
            q_u002e_sroa_u002e_9_u002e_0_ = _e1864;
            q_u002e_sroa_u002e_12_u002e_0_ = _e1869;
        } else {
            let _e1879 = (_e1871 * 0.5f);
            let _e1881 = (sin(_e1879) / _e1871);
            let _e1882 = cos(_e1879);
            let _e1883 = (_e1709 * _e1881);
            let _e1884 = (_e1693 * _e1881);
            let _e1885 = (_e1685 * _e1881);
            let _e1892 = (((_e1864 * _e1884) + ((_e1858 * _e1882) + (_e1869 * _e1883))) - (_e1861 * _e1885));
            let _e1899 = ((_e1858 * _e1885) + ((_e1869 * _e1884) + ((_e1861 * _e1882) - (_e1864 * _e1883))));
            let _e1906 = ((_e1869 * _e1885) + (((_e1864 * _e1882) + (_e1861 * _e1883)) - (_e1858 * _e1884)));
            let _e1913 = ((((_e1869 * _e1882) - (_e1858 * _e1883)) - (_e1861 * _e1884)) - (_e1864 * _e1885));
            let _e1921 = sqrt((dot(vec2<f32>(_e1892, _e1892), vec2<f32>(_e1899, _e1899)) + dot(vec2<f32>(_e1906, _e1906), vec2<f32>(_e1913, _e1913))));
            if (_e1921 > 0.000000001f) {
                q_u002e_sroa_u002e_0_u002e_0_ = (_e1892 / _e1921);
                q_u002e_sroa_u002e_6_u002e_0_ = (_e1899 / _e1921);
                q_u002e_sroa_u002e_9_u002e_0_ = (_e1906 / _e1921);
                q_u002e_sroa_u002e_12_u002e_0_ = (_e1913 / _e1921);
            } else {
                q_u002e_sroa_u002e_0_u002e_0_ = 0f;
                q_u002e_sroa_u002e_6_u002e_0_ = 0f;
                q_u002e_sroa_u002e_9_u002e_0_ = 0f;
                q_u002e_sroa_u002e_12_u002e_0_ = 1f;
            }
        }
        let _e1941 = q_u002e_sroa_u002e_0_u002e_0_;
        let _e1943 = q_u002e_sroa_u002e_6_u002e_0_;
        let _e1945 = q_u002e_sroa_u002e_9_u002e_0_;
        let _e1947 = q_u002e_sroa_u002e_12_u002e_0_;
        storage_0_6_[_e1824] = _e1941;
        storage_0_6_[_e1828] = _e1943;
        storage_0_6_[_e1832] = _e1945;
        storage_0_6_[_e1866] = _e1947;
    }
    if !((_e1528 <= 0.5f)) {
    } else {
        storage_0_2_[_e1783] = 0f;
        storage_0_2_[(_e1783 | 1u)] = 0f;
        storage_0_2_[(_e1783 | 2u)] = 0f;
        storage_0_2_[(_e1783 | 4u)] = 0f;
        storage_0_2_[(_e1783 | 5u)] = 0f;
        storage_0_2_[(_e1783 | 6u)] = 0f;
        storage_0_3_[global_invocation_id.x] = 0f;
    }
    return;
}
