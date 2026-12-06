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
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<f32>;
@group(0) @binding(3)
var<storage, read_write> storage_0_3_: array<f32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_multi(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var h_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_: f32;
    var spin_u002e_sroa_u002e_7_u002e_0_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_1_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_2_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_4_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_5_: f32;
    var ok_u002e_sroa_u002e_0_u002e_0_: f32;
    var sroa_u002e_0_u002e_0_: u32;
    var x_u002e_sroa_u002e_0_u002e_0_: u32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_1_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_2_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_4_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_5_: f32;
    var row_index_u002e_sroa_u002e_0_: u32;
    var q5_u002e_sroa_u002e_0_u002e_0_: f32;
    var q5_u002e_sroa_u002e_6_u002e_0_: f32;
    var q5_u002e_sroa_u002e_8_u002e_0_: f32;
    var q5_u002e_sroa_u002e_10_u002e_0_: f32;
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
    let _e14 = (global_invocation_id.x << 5u);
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
    let _e181 = (_e17 * _e17);
    let _e183 = (_e181 > 0.000000000001f);
    h[0u] = bitcast<u32>(_e37);
    let _e189 = storage_0_0_[_e14];
    h[(0u + 21u)] = bitcast<u32>(select(0f, (_e189 / _e181), _e183));
    h[(0u + 7u)] = bitcast<u32>(_e37);
    let _e207 = storage_0_0_[(_e14 | 1u)];
    h[(0u + 28u)] = bitcast<u32>(select(0f, (_e207 / _e181), _e183));
    h[(0u + 14u)] = bitcast<u32>(_e37);
    let _e225 = storage_0_0_[(_e14 | 2u)];
    h[(0u + 35u)] = bitcast<u32>(select(0f, (_e225 / _e181), _e183));
    let _e235 = (global_invocation_id.x << 3u);
    let _e238 = storage_0_6_[_e235];
    let _e240 = (_e235 | 1u);
    let _e243 = storage_0_6_[_e240];
    let _e245 = (_e235 | 2u);
    let _e248 = storage_0_6_[_e245];
    let _e253 = storage_0_6_[(_e235 | 4u)];
    let _e258 = storage_0_6_[(_e235 | 5u)];
    let _e263 = storage_0_6_[(_e235 | 6u)];
    let _e268 = storage_0_6_[(_e235 | 7u)];
    let _e273 = storage_0_0_[(_e14 | 16u)];
    let _e278 = storage_0_0_[(_e14 | 17u)];
    let _e283 = storage_0_0_[(_e14 | 18u)];
    let _e288 = storage_0_0_[(_e14 | 20u)];
    let _e293 = storage_0_0_[(_e14 | 21u)];
    let _e298 = storage_0_0_[(_e14 | 22u)];
    let _e303 = storage_0_0_[(_e14 | 23u)];
    b[0u] = 0u;
    b[(0u + 1u)] = 0u;
    b[(0u + 2u)] = 0u;
    b[(0u + 3u)] = 0u;
    b[(0u + 4u)] = 0u;
    b[(0u + 5u)] = 0u;
    b[0u] = bitcast<u32>((_e37 * (_e238 - _e273)));
    b[(0u + 1u)] = bitcast<u32>((_e37 * (_e243 - _e278)));
    b[(0u + 2u)] = bitcast<u32>((_e37 * (_e248 - _e283)));
    let _e353 = ((_e263 * _e293) + (((_e253 * _e303) - (_e268 * _e288)) - (_e258 * _e298)));
    let _e360 = ((((_e253 * _e298) - (_e268 * _e293)) + (_e258 * _e303)) - (_e263 * _e288));
    let _e367 = ((_e263 * _e303) + ((_e258 * _e288) + ((_e253 * -(_e293)) - (_e268 * _e298))));
    let _e376 = (((_e263 * _e298) + ((_e258 * _e293) + ((_e253 * _e288) + (_e268 * _e303)))) < 0f);
    let _e380 = select(_e367, -(_e367), _e376);
    let _e381 = select(_e360, -(_e360), _e376);
    let _e382 = select(_e353, -(_e353), _e376);
    let _e384 = length(vec3<f32>(_e382, _e381, _e380));
    if (_e384 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_7_u002e_0_ = 0f;
    } else {
        let _e401 = ((1.5707964f - acos(select(_e384, 1f, (_e384 > 1f)))) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_ = ((_e382 * _e401) / _e384);
        spin_u002e_sroa_u002e_5_u002e_0_ = ((_e381 * _e401) / _e384);
        spin_u002e_sroa_u002e_7_u002e_0_ = ((_e380 * _e401) / _e384);
    }
    let _e412 = spin_u002e_sroa_u002e_0_u002e_0_;
    let _e414 = spin_u002e_sroa_u002e_5_u002e_0_;
    let _e416 = spin_u002e_sroa_u002e_7_u002e_0_;
    let _e419 = storage_0_0_[_e14];
    let _e424 = storage_0_0_[(_e14 | 1u)];
    let _e429 = storage_0_0_[(_e14 | 2u)];
    let _e432 = (1f / (_e17 * _e17));
    let _e437 = (((_e263 * _e414) - (_e258 * _e416)) + (_e268 * _e412));
    let _e443 = ((_e268 * _e414) + ((_e253 * _e416) - (_e263 * _e412)));
    let _e449 = (_e429 * (_e416 + (((_e258 * _e437) - (_e253 * _e443)) * 2f)));
    let _e454 = ((_e268 * _e416) + ((_e258 * _e412) - (_e253 * _e414)));
    let _e461 = (_e424 * (_e414 + (((_e253 * _e454) - (_e263 * _e437)) * 2f)));
    let _e469 = (_e419 * (_e412 + (((_e263 * _e443) - (_e258 * _e454)) * 2f)));
    let _e473 = ((_e268 * _e461) + ((_e263 * _e469) - (_e253 * _e449)));
    let _e479 = ((_e268 * _e469) + ((_e258 * _e449) - (_e263 * _e461)));
    let _e490 = ((_e268 * _e449) + ((_e253 * _e461) - (_e258 * _e469)));
    b[(0u + 3u)] = bitcast<u32>((_e432 * (_e469 + (((_e258 * _e490) - (_e263 * _e473)) * 2f))));
    b[(0u + 4u)] = bitcast<u32>((_e432 * (_e461 + (((_e263 * _e479) - (_e253 * _e490)) * 2f))));
    b[(0u + 5u)] = bitcast<u32>((_e432 * (_e449 + (((_e253 * _e473) - (_e258 * _e479)) * 2f))));
    let _e524 = storage_0_0_[(_e14 | 12u)];
    let _e530 = storage_0_0_[(_e14 | 13u)];
    let _e531 = u32(_e530);
    if (_e531 == 0u) {
    } else {
        let _e543 = (0u + 21u);
        let _e545 = (0u + 22u);
        let _e547 = (0u + 23u);
        let _e549 = (0u + 3u);
        let _e551 = (0u + 27u);
        let _e553 = (0u + 28u);
        let _e555 = (0u + 29u);
        let _e557 = (0u + 4u);
        let _e559 = (0u + 33u);
        let _e561 = (0u + 34u);
        let _e563 = (0u + 35u);
        let _e565 = (0u + 5u);
        row_index_u002e_sroa_u002e_0_ = 0u;
        loop {
            let _e569 = row_index_u002e_sroa_u002e_0_;
            let _e572 = ((_e569 + u32(_e524)) * 12u);
            let _e577 = storage_0_1_[(_e572 + 8u)];
            let _e580 = storage_0_1_[_e572];
            let _e581 = (_e577 * _e580);
            let _e586 = storage_0_1_[(_e572 | 1u)];
            let _e587 = (_e577 * _e586);
            let _e592 = storage_0_1_[(_e572 | 2u)];
            let _e593 = (_e577 * _e592);
            na[0u] = bitcast<u32>(_e581);
            na[(0u + 1u)] = bitcast<u32>(_e587);
            na[(0u + 2u)] = bitcast<u32>(_e593);
            let _e607 = storage_0_1_[(_e572 + 4u)];
            let _e612 = storage_0_1_[(_e572 + 5u)];
            let _e617 = storage_0_1_[(_e572 + 6u)];
            let _e620 = ((_e593 * _e612) - (_e587 * _e617));
            let _e623 = ((_e581 * _e617) - (_e593 * _e607));
            let _e626 = ((_e587 * _e607) - (_e581 * _e612));
            ta[0u] = bitcast<u32>(_e620);
            ta[(0u + 1u)] = bitcast<u32>(_e623);
            ta[(0u + 2u)] = bitcast<u32>(_e626);
            let _e640 = storage_0_1_[(_e572 | 3u)];
            let _e645 = storage_0_1_[(_e572 + 7u)];
            let _e650 = storage_0_1_[(_e572 + 9u)];
            if (_e650 > 0.5f) {
                let _e653 = (_e640 * _e581);
                let _e656 = h[_e543];
                h[_e543] = bitcast<u32>((bitcast<f32>(_e656) + (_e653 * _e581)));
                let _e665 = h[_e545];
                h[_e545] = bitcast<u32>((bitcast<f32>(_e665) + (_e653 * _e587)));
                let _e674 = h[_e547];
                h[_e547] = bitcast<u32>((bitcast<f32>(_e674) + (_e653 * _e593)));
                let _e684 = b[_e549];
                b[_e549] = bitcast<u32>((bitcast<f32>(_e684) + (_e645 * _e581)));
                let _e690 = (_e640 * _e587);
                let _e693 = h[_e551];
                h[_e551] = bitcast<u32>((bitcast<f32>(_e693) + (_e690 * _e581)));
                let _e702 = h[_e553];
                h[_e553] = bitcast<u32>((bitcast<f32>(_e702) + (_e690 * _e587)));
                let _e711 = h[_e555];
                h[_e555] = bitcast<u32>((bitcast<f32>(_e711) + (_e690 * _e593)));
                let _e721 = b[_e557];
                b[_e557] = bitcast<u32>((bitcast<f32>(_e721) + (_e645 * _e587)));
                let _e727 = (_e640 * _e593);
                let _e730 = h[_e559];
                h[_e559] = bitcast<u32>((bitcast<f32>(_e730) + (_e727 * _e581)));
                let _e739 = h[_e561];
                h[_e561] = bitcast<u32>((bitcast<f32>(_e739) + (_e727 * _e587)));
                let _e748 = h[_e563];
                h[_e563] = bitcast<u32>((bitcast<f32>(_e748) + (_e727 * _e593)));
                let _e758 = b[_e565];
                b[_e565] = bitcast<u32>((bitcast<f32>(_e758) + (_e645 * _e593)));
            } else {
                x_u002e_sroa_u002e_0_u002e_0_ = 0u;
                loop {
                    let _e767 = x_u002e_sroa_u002e_0_u002e_0_;
                    let _e771 = ta[(0u + _e767)];
                    let _e773 = (_e640 * bitcast<f32>(_e771));
                    let _e778 = (0u + ((_e767 * 24u) / 4u));
                    let _e780 = (_e778 + 18u);
                    let _e784 = na[(0u + _e767)];
                    let _e786 = (_e640 * bitcast<f32>(_e784));
                    let _e791 = (0u + ((_e767 * 24u) / 4u));
                    let _e794 = h[_e791];
                    h[_e791] = bitcast<u32>(((_e786 * _e581) + bitcast<f32>(_e794)));
                    let _e802 = (_e778 + 21u);
                    let _e805 = h[_e802];
                    h[_e802] = bitcast<u32>(((_e773 * _e620) + bitcast<f32>(_e805)));
                    let _e813 = (_e791 + 3u);
                    let _e816 = h[_e813];
                    h[_e813] = bitcast<u32>(((_e786 * _e620) + bitcast<f32>(_e816)));
                    let _e825 = h[_e780];
                    h[_e780] = bitcast<u32>(((_e581 * _e773) + bitcast<f32>(_e825)));
                    let _e833 = (_e791 + 1u);
                    let _e836 = h[_e833];
                    h[_e833] = bitcast<u32>(((_e786 * _e587) + bitcast<f32>(_e836)));
                    let _e844 = (_e778 + 22u);
                    let _e847 = h[_e844];
                    h[_e844] = bitcast<u32>(((_e773 * _e623) + bitcast<f32>(_e847)));
                    let _e855 = (_e791 + 4u);
                    let _e858 = h[_e855];
                    h[_e855] = bitcast<u32>(((_e786 * _e623) + bitcast<f32>(_e858)));
                    let _e866 = (_e778 + 19u);
                    let _e869 = h[_e866];
                    h[_e866] = bitcast<u32>(((_e587 * _e773) + bitcast<f32>(_e869)));
                    let _e877 = (_e791 + 2u);
                    let _e880 = h[_e877];
                    h[_e877] = bitcast<u32>(((_e786 * _e593) + bitcast<f32>(_e880)));
                    let _e888 = (_e778 + 23u);
                    let _e891 = h[_e888];
                    h[_e888] = bitcast<u32>(((_e773 * _e626) + bitcast<f32>(_e891)));
                    let _e899 = (_e791 + 5u);
                    let _e902 = h[_e899];
                    h[_e899] = bitcast<u32>(((_e786 * _e626) + bitcast<f32>(_e902)));
                    let _e910 = (_e778 + 20u);
                    let _e913 = h[_e910];
                    h[_e910] = bitcast<u32>(((_e593 * _e773) + bitcast<f32>(_e913)));
                    let _e923 = na[(0u + _e767)];
                    let _e926 = (0u + _e767);
                    let _e929 = b[_e926];
                    b[_e926] = bitcast<u32>((bitcast<f32>(_e929) + (_e645 * bitcast<f32>(_e923))));
                    let _e938 = ta[(0u + _e767)];
                    let _e942 = (_e926 + 3u);
                    let _e945 = b[_e942];
                    b[_e942] = bitcast<u32>((bitcast<f32>(_e945) + (_e645 * bitcast<f32>(_e938))));
                    let _e952 = (_e767 + 1u);
                    if (_e952 == 3u) {
                        break;
                    } else {
                        x_u002e_sroa_u002e_0_u002e_0_ = _e952;
                        continue;
                    }
                }
            }
            let _e957 = (_e569 + 1u);
            if (_e957 == _e531) {
                break;
            } else {
                row_index_u002e_sroa_u002e_0_ = _e957;
                continue;
            }
        }
    }
    let _e962 = b[0u];
    let _e963 = bitcast<f32>(_e962);
    let _e969 = b[(0u + 1u)];
    let _e975 = b[(0u + 2u)];
    let _e981 = b[(0u + 3u)];
    let _e987 = b[(0u + 4u)];
    let _e993 = b[(0u + 5u)];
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
        let _e1226 = ok_u002e_sroa_u002e_0_u002e_0_;
        let _e1228 = sroa_u002e_0_u002e_0_;
        let _e1231 = (_e1228 * 24u);
        let _e1234 = (0u + (_e1231 / 4u));
        let _e1237 = (0u + (_e1231 / 4u));
        let _e1238 = (0u + _e1228);
        let _e1241 = ((0u + _e1228) + (_e1231 / 4u));
        let _e1244 = (0u + (_e1231 / 4u));
        let _e1247 = h[_e1234];
        let _e1248 = bitcast<f32>(_e1247);
        let _e1250 = (_e1228 == 0u);
        if _e1250 {
            d[_e1238] = bitcast<u32>(_e1248);
            l[_e1241] = bitcast<u32>(1f);
            ok_u002e_sroa_u002e_0_u002e_3_ = select(0f, _e1226, !((_e1248 <= 0.000000000001f)));
        } else {
            ok_u002e_sroa_u002e_0_u002e_3_ = _e1226;
        }
        let _e1266 = ok_u002e_sroa_u002e_0_u002e_3_;
        if _e1250 {
        } else {
            let _e1269 = d[0u];
            l[_e1244] = bitcast<u32>((_e1248 / bitcast<f32>(_e1269)));
        }
        if (_e1228 == 0u) {
            ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e1266;
        } else {
            let _e1282 = h[(_e1234 + 1u)];
            let _e1286 = l[_e1237];
            let _e1290 = d[0u];
            let _e1295 = l[(0u + 6u)];
            let _e1298 = (bitcast<f32>(_e1282) - ((bitcast<f32>(_e1286) * bitcast<f32>(_e1290)) * bitcast<f32>(_e1295)));
            let _e1300 = (_e1228 == 1u);
            if _e1300 {
                d[_e1238] = bitcast<u32>(_e1298);
                l[_e1241] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_u002e_1_ = select(0f, _e1266, !((_e1298 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_u002e_1_ = _e1266;
            }
            let _e1316 = ok_u002e_sroa_u002e_0_u002e_3_u002e_1_;
            if _e1300 {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e1316;
            } else {
                let _e1320 = d[(0u + 1u)];
                l[(_e1244 + 1u)] = bitcast<u32>((_e1298 / bitcast<f32>(_e1320)));
                ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e1316;
            }
        }
        let _e1330 = ok_u002e_sroa_u002e_0_u002e_2_u002e_1_;
        if (_e1228 < 2u) {
            ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e1330;
        } else {
            let _e1338 = h[(_e1234 + 2u)];
            let _e1342 = l[_e1237];
            let _e1346 = d[0u];
            let _e1351 = l[(0u + 12u)];
            let _e1359 = l[(_e1237 + 1u)];
            let _e1363 = d[(0u + 1u)];
            let _e1368 = l[(0u + 13u)];
            let _e1371 = ((bitcast<f32>(_e1338) - ((bitcast<f32>(_e1342) * bitcast<f32>(_e1346)) * bitcast<f32>(_e1351))) - ((bitcast<f32>(_e1359) * bitcast<f32>(_e1363)) * bitcast<f32>(_e1368)));
            let _e1373 = (_e1228 == 2u);
            if _e1373 {
                d[_e1238] = bitcast<u32>(_e1371);
                l[_e1241] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_u002e_2_ = select(0f, _e1330, !((_e1371 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_u002e_2_ = _e1330;
            }
            let _e1389 = ok_u002e_sroa_u002e_0_u002e_3_u002e_2_;
            if _e1373 {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e1389;
            } else {
                let _e1393 = d[(0u + 2u)];
                l[(_e1244 + 2u)] = bitcast<u32>((_e1371 / bitcast<f32>(_e1393)));
                ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e1389;
            }
        }
        let _e1403 = ok_u002e_sroa_u002e_0_u002e_2_u002e_2_;
        if (_e1228 < 3u) {
            ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e1403;
        } else {
            let _e1411 = h[(_e1234 + 3u)];
            let _e1415 = l[_e1237];
            let _e1419 = d[0u];
            let _e1424 = l[(0u + 18u)];
            let _e1432 = l[(_e1237 + 1u)];
            let _e1436 = d[(0u + 1u)];
            let _e1441 = l[(0u + 19u)];
            let _e1449 = l[(_e1237 + 2u)];
            let _e1453 = d[(0u + 2u)];
            let _e1458 = l[(0u + 20u)];
            let _e1461 = (((bitcast<f32>(_e1411) - ((bitcast<f32>(_e1415) * bitcast<f32>(_e1419)) * bitcast<f32>(_e1424))) - ((bitcast<f32>(_e1432) * bitcast<f32>(_e1436)) * bitcast<f32>(_e1441))) - ((bitcast<f32>(_e1449) * bitcast<f32>(_e1453)) * bitcast<f32>(_e1458)));
            let _e1463 = (_e1228 == 3u);
            if _e1463 {
                d[_e1238] = bitcast<u32>(_e1461);
                l[_e1241] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_u002e_3_ = select(0f, _e1403, !((_e1461 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_u002e_3_ = _e1403;
            }
            let _e1479 = ok_u002e_sroa_u002e_0_u002e_3_u002e_3_;
            if _e1463 {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e1479;
            } else {
                let _e1483 = d[(0u + 3u)];
                l[(_e1244 + 3u)] = bitcast<u32>((_e1461 / bitcast<f32>(_e1483)));
                ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e1479;
            }
        }
        let _e1493 = ok_u002e_sroa_u002e_0_u002e_2_u002e_3_;
        if (_e1228 < 4u) {
            ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e1493;
        } else {
            let _e1501 = h[(_e1234 + 4u)];
            let _e1505 = l[_e1237];
            let _e1509 = d[0u];
            let _e1514 = l[(0u + 24u)];
            let _e1522 = l[(_e1237 + 1u)];
            let _e1526 = d[(0u + 1u)];
            let _e1531 = l[(0u + 25u)];
            let _e1539 = l[(_e1237 + 2u)];
            let _e1543 = d[(0u + 2u)];
            let _e1548 = l[(0u + 26u)];
            let _e1556 = l[(_e1237 + 3u)];
            let _e1560 = d[(0u + 3u)];
            let _e1565 = l[(0u + 27u)];
            let _e1568 = ((((bitcast<f32>(_e1501) - ((bitcast<f32>(_e1505) * bitcast<f32>(_e1509)) * bitcast<f32>(_e1514))) - ((bitcast<f32>(_e1522) * bitcast<f32>(_e1526)) * bitcast<f32>(_e1531))) - ((bitcast<f32>(_e1539) * bitcast<f32>(_e1543)) * bitcast<f32>(_e1548))) - ((bitcast<f32>(_e1556) * bitcast<f32>(_e1560)) * bitcast<f32>(_e1565)));
            let _e1570 = (_e1228 == 4u);
            if _e1570 {
                d[_e1238] = bitcast<u32>(_e1568);
                l[_e1241] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_u002e_4_ = select(0f, _e1493, !((_e1568 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_u002e_4_ = _e1493;
            }
            let _e1586 = ok_u002e_sroa_u002e_0_u002e_3_u002e_4_;
            if _e1570 {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e1586;
            } else {
                let _e1590 = d[(0u + 4u)];
                l[(_e1244 + 4u)] = bitcast<u32>((_e1568 / bitcast<f32>(_e1590)));
                ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e1586;
            }
        }
        let _e1600 = ok_u002e_sroa_u002e_0_u002e_2_u002e_4_;
        if (_e1228 < 5u) {
            ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e1600;
        } else {
            let _e1608 = h[(_e1234 + 5u)];
            let _e1612 = l[_e1237];
            let _e1616 = d[0u];
            let _e1621 = l[(0u + 30u)];
            let _e1629 = l[(_e1237 + 1u)];
            let _e1633 = d[(0u + 1u)];
            let _e1638 = l[(0u + 31u)];
            let _e1646 = l[(_e1237 + 2u)];
            let _e1650 = d[(0u + 2u)];
            let _e1655 = l[(0u + 32u)];
            let _e1663 = l[(_e1237 + 3u)];
            let _e1667 = d[(0u + 3u)];
            let _e1672 = l[(0u + 33u)];
            let _e1680 = l[(_e1237 + 4u)];
            let _e1684 = d[(0u + 4u)];
            let _e1689 = l[(0u + 34u)];
            let _e1692 = (((((bitcast<f32>(_e1608) - ((bitcast<f32>(_e1612) * bitcast<f32>(_e1616)) * bitcast<f32>(_e1621))) - ((bitcast<f32>(_e1629) * bitcast<f32>(_e1633)) * bitcast<f32>(_e1638))) - ((bitcast<f32>(_e1646) * bitcast<f32>(_e1650)) * bitcast<f32>(_e1655))) - ((bitcast<f32>(_e1663) * bitcast<f32>(_e1667)) * bitcast<f32>(_e1672))) - ((bitcast<f32>(_e1680) * bitcast<f32>(_e1684)) * bitcast<f32>(_e1689)));
            let _e1694 = (_e1228 == 5u);
            if _e1694 {
                d[_e1238] = bitcast<u32>(_e1692);
                l[_e1241] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_u002e_5_ = select(0f, _e1600, !((_e1692 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_u002e_5_ = _e1600;
            }
            let _e1710 = ok_u002e_sroa_u002e_0_u002e_3_u002e_5_;
            if _e1694 {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e1710;
            } else {
                let _e1714 = d[(0u + 5u)];
                l[(_e1244 + 5u)] = bitcast<u32>((_e1692 / bitcast<f32>(_e1714)));
                ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e1710;
            }
        }
        let _e1724 = ok_u002e_sroa_u002e_0_u002e_2_u002e_5_;
        out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e1724;
        let _e1727 = (_e1228 + 1u);
        if (_e1727 == 6u) {
            break;
        } else {
            ok_u002e_sroa_u002e_0_u002e_0_ = _e1724;
            sroa_u002e_0_u002e_0_ = _e1727;
            continue;
        }
    }
    let _e1733 = out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_;
    let _e1736 = d[0u];
    let _e1742 = l[(0u + 6u)];
    let _e1745 = ((_e963 * bitcast<f32>(_e1742)) - bitcast<f32>(_e969));
    let _e1750 = d[(0u + 1u)];
    let _e1756 = l[(0u + 12u)];
    let _e1764 = l[(0u + 13u)];
    let _e1767 = (((_e963 * bitcast<f32>(_e1756)) - bitcast<f32>(_e975)) - (bitcast<f32>(_e1764) * _e1745));
    let _e1772 = d[(0u + 2u)];
    let _e1778 = l[(0u + 18u)];
    let _e1786 = l[(0u + 19u)];
    let _e1794 = l[(0u + 20u)];
    let _e1797 = ((((_e963 * bitcast<f32>(_e1778)) - bitcast<f32>(_e981)) - (bitcast<f32>(_e1786) * _e1745)) - (bitcast<f32>(_e1794) * _e1767));
    let _e1802 = d[(0u + 3u)];
    let _e1809 = l[(0u + 24u)];
    let _e1817 = l[(0u + 25u)];
    let _e1825 = l[(0u + 26u)];
    let _e1833 = l[(0u + 27u)];
    let _e1836 = (((((_e963 * bitcast<f32>(_e1809)) - bitcast<f32>(_e987)) - (bitcast<f32>(_e1817) * _e1745)) - (bitcast<f32>(_e1825) * _e1767)) - (bitcast<f32>(_e1833) * _e1797));
    let _e1841 = d[(0u + 4u)];
    let _e1848 = l[(0u + 30u)];
    let _e1856 = l[(0u + 31u)];
    let _e1864 = l[(0u + 32u)];
    let _e1872 = l[(0u + 33u)];
    let _e1880 = l[(0u + 34u)];
    let _e1888 = d[(0u + 5u)];
    let _e1890 = (((((((_e963 * bitcast<f32>(_e1848)) - bitcast<f32>(_e993)) - (bitcast<f32>(_e1856) * _e1745)) - (bitcast<f32>(_e1864) * _e1767)) - (bitcast<f32>(_e1872) * _e1797)) - (bitcast<f32>(_e1880) * _e1836)) / bitcast<f32>(_e1888));
    let _e1895 = l[(0u + 34u)];
    let _e1898 = ((_e1836 / bitcast<f32>(_e1841)) - (bitcast<f32>(_e1895) * _e1890));
    let _e1903 = l[(0u + 27u)];
    let _e1911 = l[(0u + 33u)];
    let _e1914 = (((_e1797 / bitcast<f32>(_e1802)) - (bitcast<f32>(_e1903) * _e1898)) - (bitcast<f32>(_e1911) * _e1890));
    let _e1919 = l[(0u + 20u)];
    let _e1925 = l[(0u + 26u)];
    let _e1931 = l[(0u + 32u)];
    let _e1937 = l[(0u + 13u)];
    let _e1943 = l[(0u + 19u)];
    let _e1949 = l[(0u + 25u)];
    let _e1955 = l[(0u + 31u)];
    let _e1961 = l[(0u + 6u)];
    let _e1967 = l[(0u + 12u)];
    let _e1973 = l[(0u + 18u)];
    let _e1979 = l[(0u + 24u)];
    let _e1985 = l[(0u + 30u)];
    if (_e1733 > 0.5f) {
        let _e1997 = ((((_e1767 / bitcast<f32>(_e1772)) - (bitcast<f32>(_e1919) * _e1914)) - (bitcast<f32>(_e1925) * _e1898)) - (bitcast<f32>(_e1931) * _e1890));
        let _e2005 = (((((_e1745 / bitcast<f32>(_e1750)) - (bitcast<f32>(_e1937) * _e1997)) - (bitcast<f32>(_e1943) * _e1914)) - (bitcast<f32>(_e1949) * _e1898)) - (bitcast<f32>(_e1955) * _e1890));
        let _e2015 = ((((((-(_e963) / bitcast<f32>(_e1736)) - (bitcast<f32>(_e1961) * _e2005)) - (bitcast<f32>(_e1967) * _e1997)) - (bitcast<f32>(_e1973) * _e1914)) - (bitcast<f32>(_e1979) * _e1898)) - (bitcast<f32>(_e1985) * _e1890));
        storage_0_2_[_e235] = _e2015;
        storage_0_2_[_e240] = _e2005;
        storage_0_2_[_e245] = _e1997;
        let _e2023 = (_e235 | 4u);
        storage_0_2_[_e2023] = _e1914;
        storage_0_2_[(_e235 | 5u)] = _e1898;
        storage_0_2_[(_e235 | 6u)] = _e1890;
        storage_0_3_[global_invocation_id.x] = 1f;
        let _e2039 = storage_0_6_[_e235];
        storage_0_6_[_e235] = (_e2015 + _e2039);
        let _e2045 = storage_0_6_[_e240];
        storage_0_6_[_e240] = (_e2005 + _e2045);
        let _e2051 = storage_0_6_[_e245];
        storage_0_6_[_e245] = (_e1997 + _e2051);
        let _e2057 = storage_0_6_[_e2023];
        let _e2062 = storage_0_6_[(_e235 | 5u)];
        let _e2067 = storage_0_6_[(_e235 | 6u)];
        let _e2072 = storage_0_6_[(_e235 | 7u)];
        let _e2074 = length(vec3<f32>(_e1914, _e1898, _e1890));
        if (_e2074 < 0.000000001f) {
            q5_u002e_sroa_u002e_0_u002e_0_ = _e2057;
            q5_u002e_sroa_u002e_6_u002e_0_ = _e2062;
            q5_u002e_sroa_u002e_8_u002e_0_ = _e2067;
            q5_u002e_sroa_u002e_10_u002e_0_ = _e2072;
        } else {
            let _e2082 = (_e2074 * 0.5f);
            let _e2084 = (sin(_e2082) / _e2074);
            let _e2085 = cos(_e2082);
            let _e2086 = (_e1914 * _e2084);
            let _e2087 = (_e1898 * _e2084);
            let _e2088 = (_e1890 * _e2084);
            let _e2095 = ((((_e2085 * _e2057) + (_e2086 * _e2072)) + (_e2087 * _e2067)) - (_e2088 * _e2062));
            let _e2102 = ((_e2088 * _e2057) + ((_e2087 * _e2072) + ((_e2085 * _e2062) - (_e2086 * _e2067))));
            let _e2109 = ((_e2088 * _e2072) + (((_e2085 * _e2067) + (_e2086 * _e2062)) - (_e2087 * _e2057)));
            let _e2116 = ((((_e2085 * _e2072) - (_e2086 * _e2057)) - (_e2087 * _e2062)) - (_e2088 * _e2067));
            let _e2124 = sqrt((dot(vec2<f32>(_e2095, _e2095), vec2<f32>(_e2102, _e2102)) + dot(vec2<f32>(_e2109, _e2109), vec2<f32>(_e2116, _e2116))));
            if (_e2124 > 0.000000001f) {
                q5_u002e_sroa_u002e_0_u002e_0_ = (_e2095 / _e2124);
                q5_u002e_sroa_u002e_6_u002e_0_ = (_e2102 / _e2124);
                q5_u002e_sroa_u002e_8_u002e_0_ = (_e2109 / _e2124);
                q5_u002e_sroa_u002e_10_u002e_0_ = (_e2116 / _e2124);
            } else {
                q5_u002e_sroa_u002e_0_u002e_0_ = 0f;
                q5_u002e_sroa_u002e_6_u002e_0_ = 0f;
                q5_u002e_sroa_u002e_8_u002e_0_ = 0f;
                q5_u002e_sroa_u002e_10_u002e_0_ = 1f;
            }
        }
        let _e2144 = q5_u002e_sroa_u002e_0_u002e_0_;
        let _e2146 = q5_u002e_sroa_u002e_6_u002e_0_;
        let _e2148 = q5_u002e_sroa_u002e_8_u002e_0_;
        let _e2150 = q5_u002e_sroa_u002e_10_u002e_0_;
        storage_0_6_[_e2023] = _e2144;
        storage_0_6_[(_e235 | 5u)] = _e2146;
        storage_0_6_[(_e235 | 6u)] = _e2148;
        storage_0_6_[(_e235 | 7u)] = _e2150;
    }
    if !((_e1733 <= 0.5f)) {
    } else {
        storage_0_2_[_e235] = 0f;
        storage_0_2_[_e240] = 0f;
        storage_0_2_[_e245] = 0f;
        storage_0_2_[(_e235 | 4u)] = 0f;
        storage_0_2_[(_e235 | 5u)] = 0f;
        storage_0_2_[(_e235 | 6u)] = 0f;
        storage_0_3_[global_invocation_id.x] = 0f;
    }
    return;
}
