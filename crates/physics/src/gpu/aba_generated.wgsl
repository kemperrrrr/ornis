@group(0) @binding(3)
var<storage, read_write> storage_0_3_: array<u32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<u32>;
@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<u32>;
@group(0) @binding(0)
var<storage> storage_0_0_: array<u32>;

fn _RNvNtCs_14ornis_gpu_avbd3aba11xup_element(link: u32, row: u32, col: u32) -> f32 {
    var sk_u002e_sroa_u002e_0_u002e_0_: f32;
    var sk_u002e_sroa_u002e_0_u002e_0_u002e_1_: f32;
    var sk_u002e_sroa_u002e_0_u002e_0_u002e_2_: f32;
    var value_u002e_sroa_u002e_0_u002e_0_3: f32;

    let _e6 = (col < 3u);
    if (row < 3u) {
        if _e6 {
        } else {
            value_u002e_sroa_u002e_0_u002e_0_3 = 0f;
            let _e10 = value_u002e_sroa_u002e_0_u002e_0_3;
            return _e10;
        }
        let _e17 = storage_0_3_[((row + link) + (col * 3u))];
        value_u002e_sroa_u002e_0_u002e_0_3 = bitcast<f32>(_e17);
    } else {
        if _e6 {
            let _e24 = storage_0_3_[(link + 9u)];
            let _e25 = bitcast<f32>(_e24);
            let _e30 = storage_0_3_[(link + 10u)];
            let _e31 = bitcast<f32>(_e30);
            let _e36 = storage_0_3_[(link + 11u)];
            let _e37 = bitcast<f32>(_e36);
            let _e38 = (row + link);
            switch col {
                case 0u: {
                    sk_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
                case 1u: {
                    sk_u002e_sroa_u002e_0_u002e_0_ = -(_e37);
                }
                default: {
                    sk_u002e_sroa_u002e_0_u002e_0_ = _e31;
                }
            }
            let _e49 = sk_u002e_sroa_u002e_0_u002e_0_;
            let _e52 = storage_0_3_[(_e38 + 4294967293u)];
            switch col {
                case 0u: {
                    sk_u002e_sroa_u002e_0_u002e_0_u002e_1_ = _e37;
                }
                case 1u: {
                    sk_u002e_sroa_u002e_0_u002e_0_u002e_1_ = 0f;
                }
                default: {
                    sk_u002e_sroa_u002e_0_u002e_0_u002e_1_ = -(_e25);
                }
            }
            let _e62 = sk_u002e_sroa_u002e_0_u002e_0_u002e_1_;
            let _e65 = storage_0_3_[_e38];
            switch col {
                case 0u: {
                    sk_u002e_sroa_u002e_0_u002e_0_u002e_2_ = -(_e31);
                }
                case 1u: {
                    sk_u002e_sroa_u002e_0_u002e_0_u002e_2_ = _e25;
                }
                default: {
                    sk_u002e_sroa_u002e_0_u002e_0_u002e_2_ = 0f;
                }
            }
            let _e74 = sk_u002e_sroa_u002e_0_u002e_0_u002e_2_;
            let _e79 = storage_0_3_[(_e38 + 3u)];
            value_u002e_sroa_u002e_0_u002e_0_3 = -(((((_e49 * bitcast<f32>(_e52)) + 0f) + (_e62 * bitcast<f32>(_e65))) + (_e74 * bitcast<f32>(_e79))));
        } else {
            let _e93 = storage_0_3_[(((row + link) + 4294967284u) + (col * 3u))];
            value_u002e_sroa_u002e_0_u002e_0_3 = bitcast<f32>(_e93);
        }
    }
    let _e97 = value_u002e_sroa_u002e_0_u002e_0_3;
    return _e97;
}

fn _RNvNtCs_14ornis_gpu_avbd3aba14store_subspace(link_1: u32, cbase: u32) {
    var _0_u002e_1_: u32;
    var _0_u002e_3_: u32;
    var _0_u002e_5_: u32;

    let _e6 = storage_0_1_[(cbase + 1u)];
    let _e8 = (_e6 == 1u);
    let _e10 = (link_1 + 12u);
    if _e8 {
        let _e15 = storage_0_1_[(cbase + 15u)];
        storage_0_3_[_e10] = _e15;
        let _e22 = storage_0_1_[(cbase + 16u)];
        _0_u002e_1_ = _e22;
    } else {
        storage_0_3_[_e10] = 0u;
        _0_u002e_1_ = 0u;
    }
    let _e30 = _0_u002e_1_;
    storage_0_3_[(link_1 + 13u)] = _e30;
    if _e8 {
        let _e39 = storage_0_1_[(cbase + 17u)];
        storage_0_3_[(link_1 + 14u)] = _e39;
        let _e48 = storage_0_1_[(cbase + 18u)];
        _0_u002e_3_ = _e48;
    } else {
        storage_0_3_[(link_1 + 14u)] = 0u;
        _0_u002e_3_ = 0u;
    }
    let _e58 = _0_u002e_3_;
    storage_0_3_[(link_1 + 15u)] = _e58;
    if _e8 {
        let _e67 = storage_0_1_[(cbase + 19u)];
        storage_0_3_[(link_1 + 16u)] = _e67;
        let _e76 = storage_0_1_[(cbase + 20u)];
        _0_u002e_5_ = _e76;
    } else {
        storage_0_3_[(link_1 + 16u)] = 0u;
        _0_u002e_5_ = 0u;
    }
    let _e86 = _0_u002e_5_;
    storage_0_3_[(link_1 + 17u)] = _e86;
    return;
}

fn _RNvNtCs_14ornis_gpu_avbd3aba18apply_motion_store(link_2: u32, source: u32, has_source: u32, out: u32) {
    var l_u002e_sroa_u002e_0_u002e_0_: f32;
    var l_u002e_sroa_u002e_3_u002e_0_: f32;
    var l_u002e_sroa_u002e_6_u002e_0_: f32;
    var w_u002e_sroa_u002e_0_u002e_0_: f32;
    var w_u002e_sroa_u002e_4_u002e_0_: f32;
    var w_u002e_sroa_u002e_8_u002e_0_: f32;

    if (has_source == 0u) {
        l_u002e_sroa_u002e_6_u002e_0_ = 0f;
        l_u002e_sroa_u002e_3_u002e_0_ = 0f;
        l_u002e_sroa_u002e_0_u002e_0_ = 0f;
        w_u002e_sroa_u002e_8_u002e_0_ = 0f;
        w_u002e_sroa_u002e_4_u002e_0_ = 0f;
        w_u002e_sroa_u002e_0_u002e_0_ = 0f;
        let _e19 = l_u002e_sroa_u002e_6_u002e_0_;
        let _e21 = l_u002e_sroa_u002e_3_u002e_0_;
        let _e23 = l_u002e_sroa_u002e_0_u002e_0_;
        let _e25 = w_u002e_sroa_u002e_8_u002e_0_;
        let _e27 = w_u002e_sroa_u002e_4_u002e_0_;
        let _e29 = w_u002e_sroa_u002e_0_u002e_0_;
        let _e34 = storage_0_3_[(link_2 + 9u)];
        let _e39 = storage_0_3_[(link_2 + 10u)];
        let _e44 = storage_0_3_[(link_2 + 11u)];
        let _e45 = bitcast<f32>(_e39);
        let _e47 = bitcast<f32>(_e34);
        let _e50 = (_e19 + ((_e29 * _e45) - (_e27 * _e47)));
        let _e52 = bitcast<f32>(_e44);
        let _e55 = (_e21 + ((_e25 * _e47) - (_e29 * _e52)));
        let _e59 = (_e23 + ((_e27 * _e52) - (_e25 * _e45)));
        let _e68 = storage_0_3_[link_2];
        let _e69 = bitcast<f32>(_e68);
        let _e72 = storage_0_3_[(link_2 + 3u)];
        let _e73 = bitcast<f32>(_e72);
        let _e76 = storage_0_3_[(link_2 + 6u)];
        let _e77 = bitcast<f32>(_e76);
        storage_0_3_[out] = bitcast<u32>((((_e29 * _e69) + (_e27 * _e73)) + (_e25 * _e77)));
        storage_0_3_[(out + 3u)] = bitcast<u32>((((_e59 * _e69) + (_e55 * _e73)) + (_e50 * _e77)));
        let _e98 = storage_0_3_[(link_2 + 1u)];
        let _e99 = bitcast<f32>(_e98);
        let _e104 = storage_0_3_[(link_2 + 4u)];
        let _e105 = bitcast<f32>(_e104);
        let _e110 = storage_0_3_[(link_2 + 7u)];
        let _e111 = bitcast<f32>(_e110);
        storage_0_3_[(out + 1u)] = bitcast<u32>((((_e29 * _e99) + (_e27 * _e105)) + (_e25 * _e111)));
        storage_0_3_[(out + 4u)] = bitcast<u32>((((_e59 * _e99) + (_e55 * _e105)) + (_e50 * _e111)));
        let _e136 = storage_0_3_[(link_2 + 2u)];
        let _e137 = bitcast<f32>(_e136);
        let _e142 = storage_0_3_[(link_2 + 5u)];
        let _e143 = bitcast<f32>(_e142);
        let _e148 = storage_0_3_[(link_2 + 8u)];
        let _e149 = bitcast<f32>(_e148);
        storage_0_3_[(out + 2u)] = bitcast<u32>((((_e29 * _e137) + (_e27 * _e143)) + (_e25 * _e149)));
        storage_0_3_[(out + 5u)] = bitcast<u32>((((_e59 * _e137) + (_e55 * _e143)) + (_e50 * _e149)));
        return;
    }
    let _e172 = storage_0_3_[source];
    let _e177 = storage_0_3_[(source + 1u)];
    let _e182 = storage_0_3_[(source + 2u)];
    let _e187 = storage_0_3_[(source + 3u)];
    let _e192 = storage_0_3_[(source + 4u)];
    let _e197 = storage_0_3_[(source + 5u)];
    l_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e197);
    l_u002e_sroa_u002e_3_u002e_0_ = bitcast<f32>(_e192);
    l_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e187);
    w_u002e_sroa_u002e_8_u002e_0_ = bitcast<f32>(_e182);
    w_u002e_sroa_u002e_4_u002e_0_ = bitcast<f32>(_e177);
    w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e172);
    let _e211 = l_u002e_sroa_u002e_6_u002e_0_;
    let _e213 = l_u002e_sroa_u002e_3_u002e_0_;
    let _e215 = l_u002e_sroa_u002e_0_u002e_0_;
    let _e217 = w_u002e_sroa_u002e_8_u002e_0_;
    let _e219 = w_u002e_sroa_u002e_4_u002e_0_;
    let _e221 = w_u002e_sroa_u002e_0_u002e_0_;
    let _e226 = storage_0_3_[(link_2 + 9u)];
    let _e231 = storage_0_3_[(link_2 + 10u)];
    let _e236 = storage_0_3_[(link_2 + 11u)];
    let _e237 = bitcast<f32>(_e231);
    let _e239 = bitcast<f32>(_e226);
    let _e242 = (_e211 + ((_e221 * _e237) - (_e219 * _e239)));
    let _e244 = bitcast<f32>(_e236);
    let _e247 = (_e213 + ((_e217 * _e239) - (_e221 * _e244)));
    let _e251 = (_e215 + ((_e219 * _e244) - (_e217 * _e237)));
    let _e260 = storage_0_3_[link_2];
    let _e261 = bitcast<f32>(_e260);
    let _e264 = storage_0_3_[(link_2 + 3u)];
    let _e265 = bitcast<f32>(_e264);
    let _e268 = storage_0_3_[(link_2 + 6u)];
    let _e269 = bitcast<f32>(_e268);
    storage_0_3_[out] = bitcast<u32>((((_e221 * _e261) + (_e219 * _e265)) + (_e217 * _e269)));
    storage_0_3_[(out + 3u)] = bitcast<u32>((((_e251 * _e261) + (_e247 * _e265)) + (_e242 * _e269)));
    let _e290 = storage_0_3_[(link_2 + 1u)];
    let _e291 = bitcast<f32>(_e290);
    let _e296 = storage_0_3_[(link_2 + 4u)];
    let _e297 = bitcast<f32>(_e296);
    let _e302 = storage_0_3_[(link_2 + 7u)];
    let _e303 = bitcast<f32>(_e302);
    storage_0_3_[(out + 1u)] = bitcast<u32>((((_e221 * _e291) + (_e219 * _e297)) + (_e217 * _e303)));
    storage_0_3_[(out + 4u)] = bitcast<u32>((((_e251 * _e291) + (_e247 * _e297)) + (_e242 * _e303)));
    let _e328 = storage_0_3_[(link_2 + 2u)];
    let _e329 = bitcast<f32>(_e328);
    let _e334 = storage_0_3_[(link_2 + 5u)];
    let _e335 = bitcast<f32>(_e334);
    let _e340 = storage_0_3_[(link_2 + 8u)];
    let _e341 = bitcast<f32>(_e340);
    storage_0_3_[(out + 2u)] = bitcast<u32>((((_e221 * _e329) + (_e219 * _e335)) + (_e217 * _e341)));
    storage_0_3_[(out + 5u)] = bitcast<u32>((((_e251 * _e329) + (_e247 * _e335)) + (_e242 * _e341)));
    return;
}

fn _RNvNtCs_14ornis_gpu_avbd3aba9store_xup(link_3: u32, cbase_1: u32, sbase: u32) {
    var ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var rx_u002e_sroa_u002e_0_u002e_0_: u32;
    var ry_u002e_sroa_u002e_0_u002e_0_: u32;
    var rz_u002e_sroa_u002e_0_u002e_0_: u32;

    let _e7 = storage_0_1_[(cbase_1 + 1u)];
    let _e12 = storage_0_1_[(cbase_1 + 2u)];
    let _e17 = storage_0_1_[(cbase_1 + 3u)];
    let _e22 = storage_0_1_[(cbase_1 + 4u)];
    let _e25 = storage_0_2_[sbase];
    switch _e7 {
        case 1u: {
            let _e26 = bitcast<f32>(_e25);
            let _e28 = (_e26 * 0.5f);
            let _e29 = sin(_e28);
            let _e30 = cos(_e28);
            let _e31 = bitcast<f32>(_e12);
            let _e32 = (_e29 * _e31);
            let _e33 = bitcast<f32>(_e17);
            let _e34 = (_e29 * _e33);
            let _e35 = bitcast<f32>(_e22);
            let _e36 = (_e29 * _e35);
            let _e41 = storage_0_1_[(cbase_1 + 12u)];
            let _e42 = bitcast<f32>(_e41);
            let _e47 = storage_0_1_[(cbase_1 + 13u)];
            let _e48 = bitcast<f32>(_e47);
            let _e53 = storage_0_1_[(cbase_1 + 14u)];
            let _e54 = bitcast<f32>(_e53);
            let _e75 = ((_e30 * _e30) - ((_e36 * _e36) + ((_e32 * _e32) + (_e34 * _e34))));
            let _e80 = storage_0_1_[(cbase_1 + 9u)];
            let _e84 = ((((_e32 * _e42) + (_e34 * _e48)) + (_e36 * _e54)) * 2f);
            let _e88 = (_e30 * 2f);
            let _e96 = storage_0_1_[(cbase_1 + 10u)];
            let _e108 = storage_0_1_[(cbase_1 + 11u)];
            let _e117 = (_e26 * -0.5f);
            let _e118 = sin(_e117);
            let _e119 = cos(_e117);
            let _e124 = storage_0_1_[(cbase_1 + 5u)];
            let _e125 = bitcast<f32>(_e124);
            let _e130 = storage_0_1_[(cbase_1 + 6u)];
            let _e131 = bitcast<f32>(_e130);
            let _e136 = storage_0_1_[(cbase_1 + 7u)];
            let _e137 = bitcast<f32>(_e136);
            let _e142 = storage_0_1_[(cbase_1 + 8u)];
            let _e143 = bitcast<f32>(_e142);
            let _e144 = (_e118 * _e31);
            let _e148 = (_e118 * _e35);
            let _e151 = (_e118 * _e33);
            rz_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>((((_e88 * ((_e32 * _e48) - (_e34 * _e42))) + ((_e75 * _e54) + (_e36 * _e84))) + bitcast<f32>(_e108)));
            ry_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>((((_e88 * ((_e36 * _e42) - (_e32 * _e54))) + ((_e75 * _e48) + (_e34 * _e84))) + bitcast<f32>(_e96)));
            rx_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>((((_e88 * ((_e34 * _e54) - (_e36 * _e48))) + ((_e75 * _e42) + (_e32 * _e84))) + bitcast<f32>(_e80)));
            ew_u002e_sroa_u002e_0_u002e_0_ = ((_e148 * _e137) + ((_e151 * _e131) + ((_e144 * _e125) + (_e119 * _e143))));
            ez_u002e_sroa_u002e_0_u002e_0_ = (((_e144 * _e131) + ((_e148 * _e143) - (_e151 * _e125))) - (_e119 * _e137));
            ey_u002e_sroa_u002e_0_u002e_0_ = ((((_e148 * _e125) + (_e151 * _e143)) - (_e119 * _e131)) - (_e144 * _e137));
            ex_u002e_sroa_u002e_0_u002e_0_ = ((_e151 * _e137) + (((_e144 * _e143) - (_e119 * _e125)) - (_e148 * _e131)));
        }
        case 2u: {
            let _e189 = storage_0_2_[(sbase + 5u)];
            let _e195 = storage_0_2_[(sbase + 6u)];
            let _e201 = storage_0_2_[(sbase + 7u)];
            let _e207 = storage_0_2_[(sbase + 8u)];
            rz_u002e_sroa_u002e_0_u002e_0_ = 0u;
            ry_u002e_sroa_u002e_0_u002e_0_ = 0u;
            rx_u002e_sroa_u002e_0_u002e_0_ = 0u;
            ew_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e207);
            ez_u002e_sroa_u002e_0_u002e_0_ = -(bitcast<f32>(_e201));
            ey_u002e_sroa_u002e_0_u002e_0_ = -(bitcast<f32>(_e195));
            ex_u002e_sroa_u002e_0_u002e_0_ = -(bitcast<f32>(_e189));
        }
        default: {
            let _e226 = storage_0_1_[(cbase_1 + 47u)];
            let _e233 = storage_0_1_[(cbase_1 + 48u)];
            let _e240 = storage_0_1_[(cbase_1 + 49u)];
            let _e247 = storage_0_1_[(cbase_1 + 50u)];
            let _e253 = storage_0_1_[(cbase_1 + 44u)];
            let _e258 = storage_0_1_[(cbase_1 + 45u)];
            let _e263 = storage_0_1_[(cbase_1 + 46u)];
            rz_u002e_sroa_u002e_0_u002e_0_ = _e263;
            ry_u002e_sroa_u002e_0_u002e_0_ = _e258;
            rx_u002e_sroa_u002e_0_u002e_0_ = _e253;
            ew_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e247);
            ez_u002e_sroa_u002e_0_u002e_0_ = -(bitcast<f32>(_e240));
            ey_u002e_sroa_u002e_0_u002e_0_ = -(bitcast<f32>(_e233));
            ex_u002e_sroa_u002e_0_u002e_0_ = -(bitcast<f32>(_e226));
        }
    }
    let _e272 = rz_u002e_sroa_u002e_0_u002e_0_;
    let _e274 = ry_u002e_sroa_u002e_0_u002e_0_;
    let _e276 = rx_u002e_sroa_u002e_0_u002e_0_;
    let _e278 = ew_u002e_sroa_u002e_0_u002e_0_;
    let _e280 = ez_u002e_sroa_u002e_0_u002e_0_;
    let _e282 = ey_u002e_sroa_u002e_0_u002e_0_;
    let _e284 = ex_u002e_sroa_u002e_0_u002e_0_;
    let _e285 = (_e284 + _e284);
    let _e286 = (_e282 + _e282);
    let _e287 = (_e280 + _e280);
    let _e288 = (_e284 * _e285);
    let _e289 = (_e284 * _e286);
    let _e290 = (_e287 * _e284);
    let _e291 = (_e282 * _e286);
    let _e292 = (_e282 * _e287);
    let _e293 = (_e280 * _e287);
    let _e294 = (_e278 * _e285);
    let _e295 = (_e278 * _e286);
    let _e296 = (_e278 * _e287);
    storage_0_3_[link_3] = bitcast<u32>((1f - (_e293 + _e291)));
    storage_0_3_[(link_3 + 1u)] = bitcast<u32>((_e296 + _e289));
    storage_0_3_[(link_3 + 2u)] = bitcast<u32>((_e290 - _e295));
    storage_0_3_[(link_3 + 3u)] = bitcast<u32>((_e289 - _e296));
    storage_0_3_[(link_3 + 4u)] = bitcast<u32>((1f - (_e293 + _e288)));
    storage_0_3_[(link_3 + 5u)] = bitcast<u32>((_e292 + _e294));
    storage_0_3_[(link_3 + 6u)] = bitcast<u32>((_e290 + _e295));
    storage_0_3_[(link_3 + 7u)] = bitcast<u32>((_e292 - _e294));
    storage_0_3_[(link_3 + 8u)] = bitcast<u32>((1f - (_e291 + _e288)));
    storage_0_3_[(link_3 + 9u)] = _e276;
    storage_0_3_[(link_3 + 10u)] = _e274;
    storage_0_3_[(link_3 + 11u)] = _e272;
    return;
}

@compute @workgroup_size(1, 1, 1)
fn cs_main_chain(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var _135_u002e_5_u002e_sink: f32;
    var _135_u002e_5_u002e_sink_1: f32;
    var axn_u002e_sroa_u002e_0_u002e_0_: f32;
    var ayn_u002e_sroa_u002e_0_u002e_0_: f32;
    var azn_u002e_sroa_u002e_0_u002e_0_: f32;
    var best_u002e_sroa_u002e_0_: f32;
    var c2_u002e_sroa_u002e_0_: u32;
    var c6_u002e_sroa_u002e_0_: u32;
    var c_u002e_sroa_u002e_0_u002e_0_: f32;
    var col_u002e_sroa_u002e_0_: u32;
    var drive_damping_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var j0_u002e_sroa_u002e_0_u002e_0_: f32;
    var j1_u002e_sroa_u002e_0_u002e_0_: f32;
    var j2_u002e_sroa_u002e_0_u002e_0_: f32;
    var j3_u002e_sroa_u002e_0_u002e_0_: f32;
    var j4_u002e_sroa_u002e_0_u002e_0_: f32;
    var j5_u002e_sroa_u002e_0_u002e_0_: f32;
    var k1_u002e_sroa_u002e_0_: u32;
    var k3_u002e_sroa_u002e_0_: u32;
    var k_u002e_sroa_u002e_0_: u32;
    var k_u002e_sroa_u002e_0_1: u32;
    var k_u002e_sroa_u002e_0_u002e_0_: f32;
    var kind_u002e_sroa_u002e_0_u002e_0_: u32;
    var lane1_u002e_sroa_u002e_0_: u32;
    var lqw_u002e_sroa_u002e_0_u002e_0_: f32;
    var lqx_u002e_sroa_u002e_0_u002e_0_: f32;
    var lqy_u002e_sroa_u002e_0_u002e_0_: f32;
    var lqz_u002e_sroa_u002e_0_u002e_0_: f32;
    var lx_u002e_sroa_u002e_0_u002e_0_: f32;
    var ly_u002e_sroa_u002e_0_u002e_0_: f32;
    var lz_u002e_sroa_u002e_0_u002e_0_: f32;
    var max_force_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var model_u002e_sroa_u002e_0_u002e_0_: u32;
    var nw_u002e_sroa_u002e_0_u002e_0_: u32;
    var nx_u002e_sroa_u002e_0_u002e_0_: u32;
    var ny_u002e_sroa_u002e_0_u002e_0_: u32;
    var nz_u002e_sroa_u002e_0_u002e_0_: u32;
    var out_u002e_106_: f32;
    var out_u002e_130_: f32;
    var out_u002e_pivot_u002e_sroa_u002e_0_u002e_1_: u32;
    var pivot_u002e_sroa_u002e_0_: u32;
    var pivot_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: u32;
    var q_u002e_sroa_u002e_0_u002e_0_: f32;
    var qd_u002e_sroa_u002e_0_u002e_0_: f32;
    var r1_u002e_sroa_u002e_0_: u32;
    var r1_u002e_sroa_u002e_0_1: u32;
    var r5_u002e_sroa_u002e_0_: u32;
    var r_u002e_sroa_u002e_0_: u32;
    var r_u002e_sroa_u002e_0_1: u32;
    var r_u002e_sroa_u002e_0_2: u32;
    var row_u002e_sroa_u002e_0_: u32;
    var slot_u002e_sroa_u002e_0_: u32;
    var slot_u002e_sroa_u002e_0_1: u32;
    var slot_u002e_sroa_u002e_0_2: u32;
    var slot_u002e_sroa_u002e_0_3: u32;
    var slot_u002e_sroa_u002e_0_4: u32;
    var sroa_u002e_0_: u32;
    var sroa_u002e_0_1: u32;
    var step_u002e_sroa_u002e_0_: u32;
    var stiffness_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var sum7_u002e_sroa_u002e_0_: f32;
    var sum_u002e_sroa_u002e_0_: f32;
    var sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var target_pos_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var target_u002e_sroa_u002e_0_: u32;
    var tau_u002e_sroa_u002e_0_u002e_0_: f32;
    var tvel_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var u002e_sink: u32;
    var value_u002e_sroa_u002e_0_u002e_0_: f32;
    var value_u002e_sroa_u002e_0_u002e_0_1: f32;
    var value_u002e_sroa_u002e_0_u002e_0_2: f32;

    if (global_invocation_id.x == 0u) {
    } else {
        return;
    }
    let _e7 = storage_0_0_[0u];
    let _e11 = storage_0_0_[1u];
    let _e15 = storage_0_0_[2u];
    let _e19 = storage_0_0_[7u];
    let _e20 = bitcast<f32>(_e19);
    if ((_e7 == 0u) | (_e20 <= 0f)) {
        return;
    } else {
        sroa_u002e_0_ = 0u;
    }
    loop {
        let _e29 = sroa_u002e_0_;
        let _e31 = (_e29 * 68u);
        let _e36 = storage_0_1_[(_e31 | 1u)];
        if (_e36 == 1u) {
            let _e40 = (_e29 << 5u);
            let _e45 = storage_0_2_[(_e40 | 30u)];
            if !((bitcast<f32>(_e45) >= 1f)) {
                let _e54 = storage_0_1_[(_e31 + 61u)];
                let _e55 = bitcast<f32>(_e54);
                let _e60 = storage_0_1_[(_e31 + 62u)];
                let _e61 = bitcast<f32>(_e60);
                let _e66 = storage_0_1_[(_e31 + 63u)];
                let _e67 = bitcast<f32>(_e66);
                let _e72 = storage_0_1_[(_e31 + 64u)];
                let _e73 = bitcast<f32>(_e72);
                let _e78 = storage_0_1_[(_e31 + 58u)];
                let _e79 = bitcast<f32>(_e78);
                let _e84 = storage_0_1_[(_e31 + 59u)];
                let _e85 = bitcast<f32>(_e84);
                let _e90 = storage_0_1_[(_e31 + 60u)];
                let _e91 = bitcast<f32>(_e90);
                let _e97 = sqrt((((_e79 * _e79) + (_e85 * _e85)) + (_e91 * _e91)));
                if (!((_e97 > 0f)) | !((_e97 <= 1e30f))) {
                    azn_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    ayn_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    axn_u002e_sroa_u002e_0_u002e_0_ = 0f;
                } else {
                    azn_u002e_sroa_u002e_0_u002e_0_ = (_e91 / _e97);
                    ayn_u002e_sroa_u002e_0_u002e_0_ = (_e85 / _e97);
                    axn_u002e_sroa_u002e_0_u002e_0_ = (_e79 / _e97);
                }
                let _e118 = azn_u002e_sroa_u002e_0_u002e_0_;
                let _e120 = ayn_u002e_sroa_u002e_0_u002e_0_;
                let _e122 = axn_u002e_sroa_u002e_0_u002e_0_;
                let _e129 = ((((_e55 * _e55) + (_e61 * _e61)) + (_e67 * _e67)) + (_e73 * _e73));
                let _e131 = (-(_e55) / _e129);
                let _e133 = (-(_e61) / _e129);
                let _e135 = (-(_e67) / _e129);
                let _e136 = (_e73 / _e129);
                let _e141 = storage_0_2_[(_e40 | 26u)];
                let _e142 = bitcast<f32>(_e141);
                let _e147 = storage_0_2_[(_e40 | 27u)];
                let _e148 = bitcast<f32>(_e147);
                let _e153 = storage_0_2_[(_e40 | 28u)];
                let _e154 = bitcast<f32>(_e153);
                let _e159 = storage_0_2_[(_e40 | 29u)];
                let _e160 = bitcast<f32>(_e159);
                let _e196 = (atan2(((_e118 * ((_e135 * _e160) + (((_e131 * _e148) + (_e136 * _e154)) - (_e133 * _e142)))) + ((_e120 * ((_e135 * _e142) + (((_e136 * _e148) - (_e131 * _e154)) + (_e133 * _e160)))) + (_e122 * (((_e133 * _e154) + ((_e136 * _e142) + (_e131 * _e160))) - (_e135 * _e148))))), ((((_e136 * _e160) - (_e131 * _e142)) - (_e133 * _e148)) - (_e135 * _e154))) * 2f);
                if !((abs(_e196) <= 1e30f)) {
                } else {
                    if (((_e118 * _e118) + ((_e120 * _e120) + (_e122 * _e122))) > 0f) {
                        storage_0_2_[(_e40 | 18u)] = 1u;
                        storage_0_2_[(_e40 | 19u)] = 1u;
                        storage_0_2_[(_e40 | 20u)] = bitcast<u32>(_e196);
                        storage_0_2_[(_e40 | 21u)] = 0u;
                        let _e234 = storage_0_1_[(_e31 + 65u)];
                        storage_0_2_[(_e40 | 22u)] = _e234;
                        let _e243 = storage_0_1_[(_e31 + 66u)];
                        storage_0_2_[(_e40 | 23u)] = _e243;
                        let _e252 = storage_0_1_[(_e31 + 67u)];
                        storage_0_2_[(_e40 | 24u)] = _e252;
                        u002e_sink = 25u;
                        let _e258 = u002e_sink;
                        storage_0_2_[(_e40 | _e258)] = 0u;
                    }
                }
            } else {
                u002e_sink = 18u;
                let _e266 = u002e_sink;
                storage_0_2_[(_e40 | _e266)] = 0u;
            }
        }
        let _e272 = (_e29 + 1u);
        if (_e272 == _e7) {
            break;
        } else {
            sroa_u002e_0_ = _e272;
            continue;
        }
    }
    let _e277 = (_e11 + (_e7 * 92u));
    let _e279 = (_e11 + 18u);
    slot_u002e_sroa_u002e_0_ = 0u;
    loop {
        let _e293 = slot_u002e_sroa_u002e_0_;
        let _e297 = storage_0_0_[(_e293 + _e15)];
        let _e300 = ((_e297 * 92u) + _e11);
        let _e302 = (_e297 * 68u);
        let _e304 = (_e297 << 5u);
        _RNvNtCs_14ornis_gpu_avbd3aba9store_xup(_e300, _e302, _e304);
        _RNvNtCs_14ornis_gpu_avbd3aba14store_subspace(_e300, _e302);
        let _e307 = storage_0_1_[_e302];
        let _e309 = (_e307 != 4294967295u);
        _RNvNtCs_14ornis_gpu_avbd3aba18apply_motion_store(_e300, select(0u, ((_e307 * 92u) + _e279), _e309), select(0u, 1u, _e309), _e277);
        let _e322 = storage_0_1_[(_e302 | 1u)];
        let _e327 = storage_0_2_[(_e304 | 1u)];
        let _e328 = bitcast<f32>(_e327);
        if (_e322 == 2u) {
            let _e335 = storage_0_2_[(_e304 | 5u)];
            let _e336 = bitcast<f32>(_e335);
            let _e341 = storage_0_2_[(_e304 | 6u)];
            let _e342 = bitcast<f32>(_e341);
            let _e347 = storage_0_2_[(_e304 | 7u)];
            let _e348 = bitcast<f32>(_e347);
            let _e353 = storage_0_2_[(_e304 | 8u)];
            let _e354 = bitcast<f32>(_e353);
            let _e359 = storage_0_2_[(_e304 | 12u)];
            let _e360 = bitcast<f32>(_e359);
            let _e365 = storage_0_2_[(_e304 | 13u)];
            let _e366 = bitcast<f32>(_e365);
            let _e371 = storage_0_2_[(_e304 | 14u)];
            let _e372 = bitcast<f32>(_e371);
            let _e377 = storage_0_2_[(_e304 | 9u)];
            let _e378 = bitcast<f32>(_e377);
            let _e383 = storage_0_2_[(_e304 | 10u)];
            let _e384 = bitcast<f32>(_e383);
            let _e389 = storage_0_2_[(_e304 | 11u)];
            let _e390 = bitcast<f32>(_e389);
            let _e391 = (_e336 + _e336);
            let _e392 = (_e342 + _e342);
            let _e393 = (_e348 + _e348);
            let _e394 = (_e391 * _e336);
            let _e395 = (_e392 * _e336);
            let _e396 = (_e393 * _e336);
            let _e397 = (_e392 * _e342);
            let _e398 = (_e393 * _e342);
            let _e399 = (_e393 * _e348);
            let _e400 = (_e391 * _e354);
            let _e401 = (_e392 * _e354);
            let _e402 = (_e393 * _e354);
            let _e405 = (1f - (_e397 + _e399));
            let _e406 = (_e395 + _e402);
            let _e407 = (_e396 - _e401);
            let _e408 = (_e395 - _e402);
            let _e411 = (1f - (_e394 + _e399));
            let _e412 = (_e398 + _e400);
            let _e413 = (_e396 + _e401);
            let _e414 = (_e398 - _e400);
            let _e417 = (1f - (_e394 + _e397));
            storage_0_3_[(_e300 + 18u)] = bitcast<u32>(((_e407 * _e372) + ((_e406 * _e366) + (_e405 * _e360))));
            storage_0_3_[(_e300 + 19u)] = bitcast<u32>(((_e412 * _e372) + ((_e408 * _e360) + (_e411 * _e366))));
            storage_0_3_[(_e300 + 20u)] = bitcast<u32>((((_e413 * _e360) + (_e414 * _e366)) + (_e417 * _e372)));
            storage_0_3_[(_e300 + 21u)] = bitcast<u32>((((_e405 * _e378) + (_e406 * _e384)) + (_e407 * _e390)));
            storage_0_3_[(_e300 + 22u)] = bitcast<u32>((((_e408 * _e378) + (_e411 * _e384)) + (_e412 * _e390)));
            _135_u002e_5_u002e_sink = (((_e413 * _e378) + (_e414 * _e384)) + (_e417 * _e390));
        } else {
            let _e480 = storage_0_3_[(_e300 + 12u)];
            let _e484 = storage_0_3_[_e277];
            storage_0_3_[(_e300 + 18u)] = bitcast<u32>(((_e328 * bitcast<f32>(_e480)) + bitcast<f32>(_e484)));
            let _e495 = storage_0_3_[(_e300 + 13u)];
            let _e499 = storage_0_3_[(_e277 + 1u)];
            storage_0_3_[(_e300 + 19u)] = bitcast<u32>(((_e328 * bitcast<f32>(_e495)) + bitcast<f32>(_e499)));
            let _e512 = storage_0_3_[(_e300 + 14u)];
            let _e516 = storage_0_3_[(_e277 + 2u)];
            storage_0_3_[(_e300 + 20u)] = bitcast<u32>(((_e328 * bitcast<f32>(_e512)) + bitcast<f32>(_e516)));
            let _e529 = storage_0_3_[(_e300 + 15u)];
            let _e533 = storage_0_3_[(_e277 + 3u)];
            storage_0_3_[(_e300 + 21u)] = bitcast<u32>(((_e328 * bitcast<f32>(_e529)) + bitcast<f32>(_e533)));
            let _e546 = storage_0_3_[(_e300 + 16u)];
            let _e550 = storage_0_3_[(_e277 + 4u)];
            storage_0_3_[(_e300 + 22u)] = bitcast<u32>(((_e328 * bitcast<f32>(_e546)) + bitcast<f32>(_e550)));
            let _e563 = storage_0_3_[(_e300 + 17u)];
            let _e567 = storage_0_3_[(_e277 + 5u)];
            _135_u002e_5_u002e_sink = ((_e328 * bitcast<f32>(_e563)) + bitcast<f32>(_e567));
        }
        let _e573 = _135_u002e_5_u002e_sink;
        storage_0_3_[(_e300 + 23u)] = bitcast<u32>(_e573);
        let _e583 = storage_0_3_[(_e300 + 18u)];
        let _e584 = bitcast<f32>(_e583);
        let _e589 = storage_0_3_[(_e300 + 19u)];
        let _e590 = bitcast<f32>(_e589);
        let _e595 = storage_0_3_[(_e300 + 20u)];
        let _e596 = bitcast<f32>(_e595);
        let _e601 = storage_0_3_[(_e300 + 21u)];
        let _e602 = bitcast<f32>(_e601);
        let _e607 = storage_0_3_[(_e300 + 22u)];
        let _e608 = bitcast<f32>(_e607);
        let _e613 = storage_0_3_[(_e300 + 23u)];
        let _e614 = bitcast<f32>(_e613);
        if (_e322 == 1u) {
            let _e621 = storage_0_3_[(_e300 + 12u)];
            let _e628 = storage_0_3_[(_e300 + 13u)];
            let _e635 = storage_0_3_[(_e300 + 14u)];
            let _e642 = storage_0_3_[(_e300 + 15u)];
            let _e649 = storage_0_3_[(_e300 + 16u)];
            let _e656 = storage_0_3_[(_e300 + 17u)];
            j4_u002e_sroa_u002e_0_u002e_0_ = (_e328 * bitcast<f32>(_e649));
            j3_u002e_sroa_u002e_0_u002e_0_ = (_e328 * bitcast<f32>(_e642));
            j2_u002e_sroa_u002e_0_u002e_0_ = (_e328 * bitcast<f32>(_e635));
            j1_u002e_sroa_u002e_0_u002e_0_ = (_e328 * bitcast<f32>(_e628));
            j0_u002e_sroa_u002e_0_u002e_0_ = (_e328 * bitcast<f32>(_e621));
            j5_u002e_sroa_u002e_0_u002e_0_ = (_e328 * bitcast<f32>(_e656));
        } else {
            j4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            j3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            j2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            j1_u002e_sroa_u002e_0_u002e_0_ = 0f;
            j0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            j5_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e678 = j4_u002e_sroa_u002e_0_u002e_0_;
        let _e680 = j3_u002e_sroa_u002e_0_u002e_0_;
        let _e682 = j2_u002e_sroa_u002e_0_u002e_0_;
        let _e684 = j1_u002e_sroa_u002e_0_u002e_0_;
        let _e686 = j0_u002e_sroa_u002e_0_u002e_0_;
        let _e688 = j5_u002e_sroa_u002e_0_u002e_0_;
        storage_0_3_[(_e300 + 24u)] = bitcast<u32>(((_e682 * _e590) - (_e684 * _e596)));
        storage_0_3_[(_e300 + 25u)] = bitcast<u32>(((_e686 * _e596) - (_e682 * _e584)));
        storage_0_3_[(_e300 + 26u)] = bitcast<u32>(((_e684 * _e584) - (_e686 * _e590)));
        storage_0_3_[(_e300 + 27u)] = bitcast<u32>((((_e682 * _e608) - (_e684 * _e614)) + ((_e688 * _e590) - (_e678 * _e596))));
        storage_0_3_[(_e300 + 28u)] = bitcast<u32>((((_e686 * _e614) - (_e682 * _e602)) + ((_e680 * _e596) - (_e688 * _e584))));
        storage_0_3_[(_e300 + 29u)] = bitcast<u32>((((_e678 * _e584) - (_e680 * _e590)) + ((_e684 * _e602) - (_e686 * _e608))));
        let _e753 = storage_0_1_[(_e302 + 27u)];
        let _e758 = storage_0_1_[(_e302 + 29u)];
        let _e763 = storage_0_1_[(_e302 + 30u)];
        let _e768 = storage_0_1_[(_e302 + 31u)];
        let _e773 = storage_0_2_[(_e304 | 5u)];
        let _e778 = storage_0_2_[(_e304 | 6u)];
        let _e783 = storage_0_2_[(_e304 | 7u)];
        let _e788 = storage_0_2_[(_e304 | 8u)];
        let _e793 = storage_0_2_[(_e304 | 15u)];
        let _e798 = storage_0_2_[(_e304 | 16u)];
        let _e803 = storage_0_2_[(_e304 | 17u)];
        let _e807 = storage_0_0_[4u];
        let _e811 = storage_0_0_[5u];
        let _e815 = storage_0_0_[6u];
        let _e817 = (_e300 + 30u);
        r_u002e_sroa_u002e_0_1 = 0u;
        loop {
            let _e821 = r_u002e_sroa_u002e_0_1;
            let _e824 = ((_e821 * 6u) + _e817);
            storage_0_3_[_e824] = 0u;
            storage_0_3_[(_e824 + 1u)] = 0u;
            storage_0_3_[(_e824 + 2u)] = 0u;
            storage_0_3_[(_e824 + 3u)] = 0u;
            storage_0_3_[(_e824 + 4u)] = 0u;
            storage_0_3_[(_e824 + 5u)] = 0u;
            let _e854 = (_e821 + 1u);
            if (_e854 == 6u) {
                break;
            } else {
                r_u002e_sroa_u002e_0_1 = _e854;
                continue;
            }
        }
        let _e858 = bitcast<f32>(_e753);
        let _e862 = (_e584 * bitcast<f32>(_e758));
        let _e863 = (_e590 * bitcast<f32>(_e763));
        let _e864 = (_e596 * bitcast<f32>(_e768));
        let _e865 = (_e602 * _e858);
        let _e866 = (_e608 * _e858);
        let _e867 = (_e614 * _e858);
        let _e898 = bitcast<f32>(_e773);
        let _e899 = bitcast<f32>(_e778);
        let _e900 = bitcast<f32>(_e783);
        let _e901 = bitcast<f32>(_e788);
        let _e902 = (_e898 + _e898);
        let _e903 = (_e899 + _e899);
        let _e904 = (_e900 + _e900);
        let _e905 = (_e902 * _e898);
        let _e906 = (_e903 * _e898);
        let _e907 = (_e904 * _e898);
        let _e908 = (_e903 * _e899);
        let _e909 = (_e904 * _e899);
        let _e910 = (_e904 * _e900);
        let _e911 = (_e902 * _e901);
        let _e912 = (_e903 * _e901);
        let _e913 = (_e904 * _e901);
        let _e916 = (1f - (_e908 + _e910));
        let _e917 = (_e906 + _e913);
        let _e918 = (_e907 - _e912);
        let _e919 = (_e906 - _e913);
        let _e922 = (1f - (_e905 + _e910));
        let _e923 = (_e909 + _e911);
        let _e924 = (_e907 + _e912);
        let _e925 = (_e909 - _e911);
        let _e928 = (1f - (_e905 + _e908));
        let _e929 = bitcast<f32>(_e793);
        let _e930 = bitcast<f32>(_e798);
        let _e931 = bitcast<f32>(_e803);
        let _e935 = (_e858 * bitcast<f32>(_e807));
        let _e936 = (_e858 * bitcast<f32>(_e811));
        let _e937 = (_e858 * bitcast<f32>(_e815));
        storage_0_3_[_e817] = _e758;
        storage_0_3_[(_e300 + 37u)] = _e763;
        storage_0_3_[(_e300 + 44u)] = _e768;
        storage_0_3_[(_e300 + 51u)] = _e753;
        storage_0_3_[(_e300 + 58u)] = _e753;
        storage_0_3_[(_e300 + 65u)] = _e753;
        storage_0_3_[(_e300 + 66u)] = bitcast<u32>(((((_e867 * _e608) - (_e866 * _e614)) + ((_e864 * _e590) - (_e863 * _e596))) - ((_e918 * _e931) + ((_e917 * _e930) + (_e916 * _e929)))));
        storage_0_3_[(_e300 + 67u)] = bitcast<u32>(((((_e865 * _e614) - (_e867 * _e602)) + ((_e862 * _e596) - (_e864 * _e584))) - ((_e923 * _e931) + ((_e919 * _e929) + (_e922 * _e930)))));
        storage_0_3_[(_e300 + 68u)] = bitcast<u32>(((((_e866 * _e602) - (_e865 * _e608)) + ((_e863 * _e584) - (_e862 * _e590))) - (((_e924 * _e929) + (_e925 * _e930)) + (_e928 * _e931))));
        storage_0_3_[(_e300 + 69u)] = bitcast<u32>((((_e867 * _e590) - (_e866 * _e596)) - (((_e916 * _e935) + (_e917 * _e936)) + (_e918 * _e937))));
        storage_0_3_[(_e300 + 70u)] = bitcast<u32>((((_e865 * _e596) - (_e867 * _e584)) - (((_e919 * _e935) + (_e922 * _e936)) + (_e923 * _e937))));
        storage_0_3_[(_e300 + 71u)] = bitcast<u32>((((_e866 * _e584) - (_e865 * _e590)) - (((_e924 * _e935) + (_e925 * _e936)) + (_e928 * _e937))));
        let _e1027 = (_e293 + 1u);
        if (_e1027 == _e7) {
            break;
        } else {
            slot_u002e_sroa_u002e_0_ = _e1027;
            continue;
        }
    }
    let _e1032 = (_e20 > 0f);
    let _e1034 = (_e277 + 6u);
    let _e1036 = (_e277 + 9u);
    let _e1038 = (_e277 + 10u);
    let _e1040 = (_e277 + 11u);
    let _e1042 = (_e277 + 7u);
    let _e1044 = (_e277 + 8u);
    slot_u002e_sroa_u002e_0_1 = 0u;
    loop {
        let _e1048 = slot_u002e_sroa_u002e_0_1;
        let _e1054 = storage_0_0_[((_e15 + _e7) + (_e1048 ^ 4294967295u))];
        let _e1057 = ((_e1054 * 92u) + _e11);
        let _e1059 = (_e1054 * 68u);
        let _e1061 = (_e1054 << 5u);
        let _e1066 = storage_0_1_[(_e1059 | 1u)];
        if (_e1066 == 1u) {
            let _e1070 = (_e1057 + 30u);
            let _e1072 = (_e1057 + 12u);
            let _e1074 = (_e1057 + 72u);
            let _e1076 = (_e1057 + 13u);
            let _e1078 = (_e1057 + 14u);
            let _e1080 = (_e1057 + 15u);
            let _e1082 = (_e1057 + 16u);
            let _e1084 = (_e1057 + 17u);
            r_u002e_sroa_u002e_0_2 = 0u;
            loop {
                let _e1088 = r_u002e_sroa_u002e_0_2;
                let _e1091 = ((_e1088 * 6u) + _e1070);
                let _e1094 = storage_0_3_[_e1091];
                let _e1098 = storage_0_3_[_e1072];
                let _e1107 = storage_0_3_[(_e1091 + 1u)];
                let _e1111 = storage_0_3_[_e1076];
                let _e1119 = storage_0_3_[(_e1091 + 2u)];
                let _e1123 = storage_0_3_[_e1078];
                let _e1131 = storage_0_3_[(_e1091 + 3u)];
                let _e1135 = storage_0_3_[_e1080];
                let _e1143 = storage_0_3_[(_e1091 + 4u)];
                let _e1147 = storage_0_3_[_e1082];
                let _e1155 = storage_0_3_[(_e1091 + 5u)];
                let _e1159 = storage_0_3_[_e1084];
                storage_0_3_[(_e1088 + _e1074)] = bitcast<u32>((((((((bitcast<f32>(_e1094) * bitcast<f32>(_e1098)) + 0f) + (bitcast<f32>(_e1107) * bitcast<f32>(_e1111))) + (bitcast<f32>(_e1119) * bitcast<f32>(_e1123))) + (bitcast<f32>(_e1131) * bitcast<f32>(_e1135))) + (bitcast<f32>(_e1143) * bitcast<f32>(_e1147))) + (bitcast<f32>(_e1155) * bitcast<f32>(_e1159))));
                let _e1168 = (_e1088 + 1u);
                if (_e1168 == 6u) {
                    break;
                } else {
                    r_u002e_sroa_u002e_0_2 = _e1168;
                    continue;
                }
            }
            let _e1174 = storage_0_3_[_e1072];
            let _e1178 = storage_0_3_[_e1074];
            let _e1185 = storage_0_3_[_e1076];
            let _e1191 = storage_0_3_[(_e1057 + 73u)];
            let _e1197 = storage_0_3_[_e1078];
            let _e1203 = storage_0_3_[(_e1057 + 74u)];
            let _e1209 = storage_0_3_[_e1080];
            let _e1215 = storage_0_3_[(_e1057 + 75u)];
            let _e1221 = storage_0_3_[_e1082];
            let _e1227 = storage_0_3_[(_e1057 + 76u)];
            let _e1233 = storage_0_3_[_e1084];
            let _e1239 = storage_0_3_[(_e1057 + 77u)];
            let _e1242 = (((((((bitcast<f32>(_e1174) * bitcast<f32>(_e1178)) + 0f) + (bitcast<f32>(_e1185) * bitcast<f32>(_e1191))) + (bitcast<f32>(_e1197) * bitcast<f32>(_e1203))) + (bitcast<f32>(_e1209) * bitcast<f32>(_e1215))) + (bitcast<f32>(_e1221) * bitcast<f32>(_e1227))) + (bitcast<f32>(_e1233) * bitcast<f32>(_e1239)));
            let _e1246 = select(0.000000000001f, _e1242, (_e1242 > 0.000000000001f));
            let _e1249 = storage_0_2_[_e1061];
            let _e1250 = bitcast<f32>(_e1249);
            let _e1255 = storage_0_2_[(_e1061 | 1u)];
            let _e1256 = bitcast<f32>(_e1255);
            let _e1261 = storage_0_1_[(_e1059 + 22u)];
            let _e1267 = storage_0_1_[(_e1059 + 23u)];
            let _e1283 = ((_e1256 * -(bitcast<f32>(_e1261))) - ((1f - (2f / (exp(((_e1256 / 0.02f) * 2f)) + 1f))) * bitcast<f32>(_e1267)));
            let _e1288 = storage_0_2_[(_e1061 | 18u)];
            if (_e1288 == 0u) {
                let _e1295 = storage_0_1_[(_e1059 + 36u)];
                if (_e1295 == 0u) {
                    tau_u002e_sroa_u002e_0_u002e_0_ = _e1283;
                } else {
                    let _e1303 = storage_0_1_[(_e1059 + 37u)];
                    let _e1308 = storage_0_1_[(_e1059 + 38u)];
                    let _e1313 = storage_0_1_[(_e1059 + 39u)];
                    let _e1318 = storage_0_1_[(_e1059 + 40u)];
                    let _e1323 = storage_0_1_[(_e1059 + 41u)];
                    let _e1328 = storage_0_1_[(_e1059 + 42u)];
                    let _e1333 = storage_0_1_[(_e1059 + 43u)];
                    model_u002e_sroa_u002e_0_u002e_0_ = _e1333;
                    max_force_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1328;
                    drive_damping_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1323;
                    stiffness_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1318;
                    tvel_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1313;
                    target_pos_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1308;
                    kind_u002e_sroa_u002e_0_u002e_0_ = _e1303;
                    let _e1342 = model_u002e_sroa_u002e_0_u002e_0_;
                    let _e1344 = max_force_u002e_sroa_u002e_0_u002e_0_u002e_in;
                    let _e1346 = drive_damping_u002e_sroa_u002e_0_u002e_0_u002e_in;
                    let _e1348 = stiffness_u002e_sroa_u002e_0_u002e_0_u002e_in;
                    let _e1350 = tvel_u002e_sroa_u002e_0_u002e_0_u002e_in;
                    let _e1352 = target_pos_u002e_sroa_u002e_0_u002e_0_u002e_in;
                    let _e1354 = kind_u002e_sroa_u002e_0_u002e_0_;
                    let _e1355 = bitcast<f32>(_e1350);
                    let _e1356 = bitcast<f32>(_e1348);
                    let _e1357 = bitcast<f32>(_e1346);
                    let _e1358 = bitcast<f32>(_e1344);
                    let _e1360 = (1f / _e1246);
                    if (_e1354 == 0u) {
                        if _e1032 {
                            if ((_e1360 > 0f) & (_e1358 > 0f)) {
                                let _e1369 = ((_e1355 - _e1256) / _e1360);
                                let _e1371 = (_e20 * -(_e1358));
                                let _e1372 = (_e20 * _e1358);
                                let _e1374 = select(_e1369, _e1371, (_e1369 < _e1371));
                                tau_u002e_sroa_u002e_0_u002e_0_ = (_e1283 + (select(_e1374, _e1372, (_e1374 > _e1372)) / _e20));
                            } else {
                                tau_u002e_sroa_u002e_0_u002e_0_ = _e1283;
                            }
                        } else {
                            tau_u002e_sroa_u002e_0_u002e_0_ = _e1283;
                        }
                    } else {
                        if (_e1342 == 0u) {
                            if (_e1360 > 0f) {
                                let _e1390 = (1f / _e1360);
                                c_u002e_sroa_u002e_0_u002e_0_ = (_e1390 * _e1357);
                                k_u002e_sroa_u002e_0_u002e_0_ = (_e1390 * _e1356);
                            } else {
                                c_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                k_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        } else {
                            c_u002e_sroa_u002e_0_u002e_0_ = _e1357;
                            k_u002e_sroa_u002e_0_u002e_0_ = _e1356;
                        }
                        let _e1402 = c_u002e_sroa_u002e_0_u002e_0_;
                        let _e1404 = k_u002e_sroa_u002e_0_u002e_0_;
                        let _e1407 = (((_e1355 - _e1256) * _e1402) + ((bitcast<f32>(_e1352) - _e1250) * _e1404));
                        let _e1408 = -(_e1358);
                        let _e1410 = select(_e1407, _e1408, (_e1407 < _e1408));
                        tau_u002e_sroa_u002e_0_u002e_0_ = (_e1283 + select(_e1410, _e1358, (_e1410 > _e1358)));
                    }
                }
            } else {
                let _e1419 = storage_0_2_[(_e1061 | 19u)];
                let _e1424 = storage_0_2_[(_e1061 | 20u)];
                let _e1429 = storage_0_2_[(_e1061 | 21u)];
                let _e1434 = storage_0_2_[(_e1061 | 22u)];
                let _e1439 = storage_0_2_[(_e1061 | 23u)];
                let _e1444 = storage_0_2_[(_e1061 | 24u)];
                let _e1449 = storage_0_2_[(_e1061 | 25u)];
                model_u002e_sroa_u002e_0_u002e_0_ = _e1449;
                max_force_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1444;
                drive_damping_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1439;
                stiffness_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1434;
                tvel_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1429;
                target_pos_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1424;
                kind_u002e_sroa_u002e_0_u002e_0_ = _e1419;
                let _e1458 = model_u002e_sroa_u002e_0_u002e_0_;
                let _e1460 = max_force_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1462 = drive_damping_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1464 = stiffness_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1466 = tvel_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1468 = target_pos_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1470 = kind_u002e_sroa_u002e_0_u002e_0_;
                let _e1471 = bitcast<f32>(_e1466);
                let _e1472 = bitcast<f32>(_e1464);
                let _e1473 = bitcast<f32>(_e1462);
                let _e1474 = bitcast<f32>(_e1460);
                let _e1476 = (1f / _e1246);
                if (_e1470 == 0u) {
                    if _e1032 {
                        if ((_e1476 > 0f) & (_e1474 > 0f)) {
                            let _e1485 = ((_e1471 - _e1256) / _e1476);
                            let _e1487 = (_e20 * -(_e1474));
                            let _e1488 = (_e20 * _e1474);
                            let _e1490 = select(_e1485, _e1487, (_e1485 < _e1487));
                            tau_u002e_sroa_u002e_0_u002e_0_ = (_e1283 + (select(_e1490, _e1488, (_e1490 > _e1488)) / _e20));
                        } else {
                            tau_u002e_sroa_u002e_0_u002e_0_ = _e1283;
                        }
                    } else {
                        tau_u002e_sroa_u002e_0_u002e_0_ = _e1283;
                    }
                } else {
                    if (_e1458 == 0u) {
                        if (_e1476 > 0f) {
                            let _e1506 = (1f / _e1476);
                            c_u002e_sroa_u002e_0_u002e_0_ = (_e1506 * _e1473);
                            k_u002e_sroa_u002e_0_u002e_0_ = (_e1506 * _e1472);
                        } else {
                            c_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            k_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        }
                    } else {
                        c_u002e_sroa_u002e_0_u002e_0_ = _e1473;
                        k_u002e_sroa_u002e_0_u002e_0_ = _e1472;
                    }
                    let _e1518 = c_u002e_sroa_u002e_0_u002e_0_;
                    let _e1520 = k_u002e_sroa_u002e_0_u002e_0_;
                    let _e1523 = (((_e1471 - _e1256) * _e1518) + ((bitcast<f32>(_e1468) - _e1250) * _e1520));
                    let _e1524 = -(_e1474);
                    let _e1526 = select(_e1523, _e1524, (_e1523 < _e1524));
                    tau_u002e_sroa_u002e_0_u002e_0_ = (_e1283 + select(_e1526, _e1474, (_e1526 > _e1474)));
                }
            }
            let _e1532 = tau_u002e_sroa_u002e_0_u002e_0_;
            let _e1534 = (_e1057 + 66u);
            let _e1537 = storage_0_3_[_e1072];
            let _e1540 = storage_0_3_[_e1534];
            let _e1543 = storage_0_3_[_e1076];
            let _e1548 = storage_0_3_[(_e1057 + 67u)];
            let _e1551 = storage_0_3_[_e1078];
            let _e1556 = storage_0_3_[(_e1057 + 68u)];
            let _e1559 = storage_0_3_[_e1080];
            let _e1564 = storage_0_3_[(_e1057 + 69u)];
            let _e1567 = storage_0_3_[_e1082];
            let _e1572 = storage_0_3_[(_e1057 + 70u)];
            let _e1575 = storage_0_3_[_e1084];
            let _e1580 = storage_0_3_[(_e1057 + 71u)];
            r1_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e1584 = r1_u002e_sroa_u002e_0_;
                c2_u002e_sroa_u002e_0_ = 0u;
                loop {
                    let _e1592 = c2_u002e_sroa_u002e_0_;
                    let _e1593 = (((_e1584 * 6u) + _e1070) + _e1592);
                    let _e1596 = storage_0_3_[_e1593];
                    let _e1600 = storage_0_3_[(_e1584 + _e1074)];
                    let _e1605 = storage_0_3_[(_e1592 + _e1074)];
                    storage_0_3_[_e1593] = bitcast<u32>((bitcast<f32>(_e1596) - ((bitcast<f32>(_e1600) * bitcast<f32>(_e1605)) / _e1246)));
                    let _e1614 = (_e1592 + 1u);
                    if (_e1614 == 6u) {
                        break;
                    } else {
                        c2_u002e_sroa_u002e_0_ = _e1614;
                        continue;
                    }
                }
                let _e1619 = (_e1584 + 1u);
                if (_e1619 == 6u) {
                    break;
                } else {
                    r1_u002e_sroa_u002e_0_ = _e1619;
                    continue;
                }
            }
            r1_u002e_sroa_u002e_0_1 = 0u;
            loop {
                let _e1638 = r1_u002e_sroa_u002e_0_1;
                let _e1641 = ((_e1638 * 6u) + _e1070);
                let _e1644 = storage_0_3_[_e1641];
                let _e1648 = storage_0_3_[(_e1057 + 24u)];
                let _e1657 = storage_0_3_[(_e1641 + 1u)];
                let _e1661 = storage_0_3_[(_e1057 + 25u)];
                let _e1669 = storage_0_3_[(_e1641 + 2u)];
                let _e1673 = storage_0_3_[(_e1057 + 26u)];
                let _e1681 = storage_0_3_[(_e1641 + 3u)];
                let _e1685 = storage_0_3_[(_e1057 + 27u)];
                let _e1693 = storage_0_3_[(_e1641 + 4u)];
                let _e1697 = storage_0_3_[(_e1057 + 28u)];
                let _e1705 = storage_0_3_[(_e1641 + 5u)];
                let _e1709 = storage_0_3_[(_e1057 + 29u)];
                storage_0_3_[(_e1638 + _e277)] = bitcast<u32>((((((((bitcast<f32>(_e1644) * bitcast<f32>(_e1648)) + 0f) + (bitcast<f32>(_e1657) * bitcast<f32>(_e1661))) + (bitcast<f32>(_e1669) * bitcast<f32>(_e1673))) + (bitcast<f32>(_e1681) * bitcast<f32>(_e1685))) + (bitcast<f32>(_e1693) * bitcast<f32>(_e1697))) + (bitcast<f32>(_e1705) * bitcast<f32>(_e1709))));
                let _e1718 = (_e1638 + 1u);
                if (_e1718 == 6u) {
                    break;
                } else {
                    r1_u002e_sroa_u002e_0_1 = _e1718;
                    continue;
                }
            }
            let _e1747 = (_e1532 - (((((((bitcast<f32>(_e1537) * bitcast<f32>(_e1540)) + 0f) + (bitcast<f32>(_e1543) * bitcast<f32>(_e1548))) + (bitcast<f32>(_e1551) * bitcast<f32>(_e1556))) + (bitcast<f32>(_e1559) * bitcast<f32>(_e1564))) + (bitcast<f32>(_e1567) * bitcast<f32>(_e1572))) + (bitcast<f32>(_e1575) * bitcast<f32>(_e1580))));
            k_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e1752 = k_u002e_sroa_u002e_0_;
                let _e1753 = (_e1752 + _e1534);
                let _e1756 = storage_0_3_[_e1753];
                let _e1761 = storage_0_3_[(_e1752 + _e277)];
                let _e1767 = storage_0_3_[(_e1752 + _e1074)];
                storage_0_3_[_e1753] = bitcast<u32>(((bitcast<f32>(_e1756) + bitcast<f32>(_e1761)) + ((_e1747 / _e1246) * bitcast<f32>(_e1767))));
                let _e1775 = (_e1752 + 1u);
                if (_e1775 == 6u) {
                    break;
                } else {
                    k_u002e_sroa_u002e_0_ = _e1775;
                    continue;
                }
            }
            storage_0_3_[(_e1057 + 78u)] = bitcast<u32>(_e1246);
            storage_0_3_[(_e1057 + 79u)] = bitcast<u32>(_e1747);
        }
        let _e1791 = storage_0_1_[_e1059];
        if (_e1791 == 4294967295u) {
        } else {
            let _e1796 = ((_e1791 * 92u) + _e11);
            r5_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e1808 = r5_u002e_sroa_u002e_0_;
                c6_u002e_sroa_u002e_0_ = 0u;
                loop {
                    let _e1815 = c6_u002e_sroa_u002e_0_;
                    let _e1817 = (_e1815 < 3u);
                    sum7_u002e_sroa_u002e_0_ = 0f;
                    k1_u002e_sroa_u002e_0_ = 0u;
                    loop {
                        let _e1832 = sum7_u002e_sroa_u002e_0_;
                        let _e1834 = k1_u002e_sroa_u002e_0_;
                        let _e1835 = _RNvNtCs_14ornis_gpu_avbd3aba11xup_element(_e1057, _e1834, _e1808);
                        let _e1838 = ((_e1057 + 30u) + (_e1834 * 6u));
                        let _e1841 = storage_0_3_[_e1838];
                        if _e1817 {
                            let _e1845 = storage_0_3_[((_e1815 * 3u) + _e1057)];
                            value_u002e_sroa_u002e_0_u002e_0_2 = bitcast<f32>(_e1845);
                        } else {
                            value_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                        }
                        let _e1851 = value_u002e_sroa_u002e_0_u002e_0_2;
                        let _e1859 = storage_0_3_[(_e1838 + 1u)];
                        if _e1817 {
                            let _e1863 = storage_0_3_[((_e1057 + 1u) + (_e1815 * 3u))];
                            value_u002e_sroa_u002e_0_u002e_0_1 = bitcast<f32>(_e1863);
                        } else {
                            value_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        }
                        let _e1869 = value_u002e_sroa_u002e_0_u002e_0_1;
                        let _e1876 = storage_0_3_[(_e1838 + 2u)];
                        if _e1817 {
                            let _e1880 = storage_0_3_[((_e1057 + 2u) + (_e1815 * 3u))];
                            value_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1880);
                        } else {
                            value_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        }
                        let _e1886 = value_u002e_sroa_u002e_0_u002e_0_;
                        let _e1893 = storage_0_3_[(_e1838 + 3u)];
                        let _e1895 = _RNvNtCs_14ornis_gpu_avbd3aba11xup_element(_e1057, 3u, _e1815);
                        let _e1903 = storage_0_3_[(_e1838 + 4u)];
                        let _e1905 = _RNvNtCs_14ornis_gpu_avbd3aba11xup_element(_e1057, 4u, _e1815);
                        let _e1913 = storage_0_3_[(_e1838 + 5u)];
                        let _e1915 = _RNvNtCs_14ornis_gpu_avbd3aba11xup_element(_e1057, 5u, _e1815);
                        let _e1920 = (_e1832 + (_e1835 * (((((((_e1851 * bitcast<f32>(_e1841)) + 0f) + (_e1869 * bitcast<f32>(_e1859))) + (_e1886 * bitcast<f32>(_e1876))) + (_e1895 * bitcast<f32>(_e1893))) + (_e1905 * bitcast<f32>(_e1903))) + (_e1915 * bitcast<f32>(_e1913)))));
                        out_u002e_106_ = _e1920;
                        let _e1923 = (_e1834 + 1u);
                        if (_e1923 == 6u) {
                            break;
                        } else {
                            sum7_u002e_sroa_u002e_0_ = _e1920;
                            k1_u002e_sroa_u002e_0_ = _e1923;
                            continue;
                        }
                    }
                    let _e1929 = out_u002e_106_;
                    let _e1930 = (((_e1796 + 30u) + (_e1808 * 6u)) + _e1815);
                    let _e1933 = storage_0_3_[_e1930];
                    storage_0_3_[_e1930] = bitcast<u32>((_e1929 + bitcast<f32>(_e1933)));
                    let _e1940 = (_e1815 + 1u);
                    if (_e1940 == 6u) {
                        break;
                    } else {
                        c6_u002e_sroa_u002e_0_ = _e1940;
                        continue;
                    }
                }
                let _e1945 = (_e1808 + 1u);
                if (_e1945 == 6u) {
                    break;
                } else {
                    r5_u002e_sroa_u002e_0_ = _e1945;
                    continue;
                }
            }
            let _e1953 = storage_0_3_[(_e1057 + 66u)];
            let _e1958 = storage_0_3_[(_e1057 + 67u)];
            let _e1963 = storage_0_3_[(_e1057 + 68u)];
            let _e1968 = storage_0_3_[(_e1057 + 69u)];
            let _e1973 = storage_0_3_[(_e1057 + 70u)];
            let _e1978 = storage_0_3_[(_e1057 + 71u)];
            let _e1983 = storage_0_3_[(_e1057 + 9u)];
            let _e1988 = storage_0_3_[(_e1057 + 10u)];
            let _e1993 = storage_0_3_[(_e1057 + 11u)];
            let _e1994 = bitcast<f32>(_e1978);
            let _e1995 = bitcast<f32>(_e1973);
            let _e1996 = bitcast<f32>(_e1968);
            let _e1999 = storage_0_3_[_e1057];
            let _e2001 = (_e1057 + 1u);
            let _e2004 = storage_0_3_[_e2001];
            let _e2006 = (_e1057 + 2u);
            let _e2009 = storage_0_3_[_e2006];
            storage_0_3_[_e1036] = bitcast<u32>((((_e1996 * bitcast<f32>(_e1999)) + (_e1995 * bitcast<f32>(_e2004))) + (_e1994 * bitcast<f32>(_e2009))));
            let _e2022 = (_e1057 + 3u);
            let _e2025 = storage_0_3_[_e2022];
            let _e2027 = (_e1057 + 4u);
            let _e2030 = storage_0_3_[_e2027];
            let _e2032 = (_e1057 + 5u);
            let _e2035 = storage_0_3_[_e2032];
            storage_0_3_[_e1038] = bitcast<u32>((((_e1996 * bitcast<f32>(_e2025)) + (_e1995 * bitcast<f32>(_e2030))) + (_e1994 * bitcast<f32>(_e2035))));
            let _e2048 = (_e1057 + 6u);
            let _e2051 = storage_0_3_[_e2048];
            let _e2053 = (_e1057 + 7u);
            let _e2056 = storage_0_3_[_e2053];
            let _e2058 = (_e1057 + 8u);
            let _e2061 = storage_0_3_[_e2058];
            storage_0_3_[_e1040] = bitcast<u32>((((_e1996 * bitcast<f32>(_e2051)) + (_e1995 * bitcast<f32>(_e2056))) + (_e1994 * bitcast<f32>(_e2061))));
            let _e2075 = storage_0_3_[_e1036];
            let _e2078 = storage_0_3_[_e1038];
            let _e2081 = storage_0_3_[_e1040];
            let _e2082 = bitcast<f32>(_e1988);
            let _e2083 = bitcast<f32>(_e2081);
            let _e2085 = bitcast<f32>(_e1993);
            let _e2086 = bitcast<f32>(_e2078);
            let _e2089 = bitcast<f32>(_e2075);
            let _e2091 = bitcast<f32>(_e1983);
            let _e2094 = bitcast<f32>(_e1953);
            let _e2095 = bitcast<f32>(_e1958);
            let _e2096 = bitcast<f32>(_e1963);
            let _e2099 = storage_0_3_[_e1057];
            let _e2102 = storage_0_3_[_e2001];
            let _e2105 = storage_0_3_[_e2006];
            storage_0_3_[_e1034] = bitcast<u32>((((_e2082 * _e2083) - (_e2085 * _e2086)) + (((_e2094 * bitcast<f32>(_e2099)) + (_e2095 * bitcast<f32>(_e2102))) + (_e2096 * bitcast<f32>(_e2105)))));
            let _e2120 = storage_0_3_[_e2022];
            let _e2123 = storage_0_3_[_e2027];
            let _e2126 = storage_0_3_[_e2032];
            storage_0_3_[_e1042] = bitcast<u32>((((_e2085 * _e2089) - (_e2091 * _e2083)) + (((_e2094 * bitcast<f32>(_e2120)) + (_e2095 * bitcast<f32>(_e2123))) + (_e2096 * bitcast<f32>(_e2126)))));
            let _e2141 = storage_0_3_[_e2048];
            let _e2144 = storage_0_3_[_e2053];
            let _e2147 = storage_0_3_[_e2058];
            storage_0_3_[_e1044] = bitcast<u32>((((_e2091 * _e2086) - (_e2082 * _e2089)) + (((_e2094 * bitcast<f32>(_e2141)) + (_e2095 * bitcast<f32>(_e2144))) + (_e2096 * bitcast<f32>(_e2147)))));
            let _e2164 = (_e1796 + 66u);
            let _e2167 = storage_0_3_[_e2164];
            let _e2171 = storage_0_3_[_e1034];
            storage_0_3_[_e2164] = bitcast<u32>((bitcast<f32>(_e2167) + bitcast<f32>(_e2171)));
            let _e2178 = (_e1796 + 67u);
            let _e2181 = storage_0_3_[_e2178];
            let _e2185 = storage_0_3_[_e1042];
            storage_0_3_[_e2178] = bitcast<u32>((bitcast<f32>(_e2181) + bitcast<f32>(_e2185)));
            let _e2192 = (_e1796 + 68u);
            let _e2195 = storage_0_3_[_e2192];
            let _e2199 = storage_0_3_[_e1044];
            storage_0_3_[_e2192] = bitcast<u32>((bitcast<f32>(_e2195) + bitcast<f32>(_e2199)));
            let _e2206 = (_e1796 + 69u);
            let _e2209 = storage_0_3_[_e2206];
            let _e2213 = storage_0_3_[_e1036];
            storage_0_3_[_e2206] = bitcast<u32>((bitcast<f32>(_e2209) + bitcast<f32>(_e2213)));
            let _e2220 = (_e1796 + 70u);
            let _e2223 = storage_0_3_[_e2220];
            let _e2227 = storage_0_3_[_e1038];
            storage_0_3_[_e2220] = bitcast<u32>((bitcast<f32>(_e2223) + bitcast<f32>(_e2227)));
            let _e2234 = (_e1796 + 71u);
            let _e2237 = storage_0_3_[_e2234];
            let _e2241 = storage_0_3_[_e1040];
            storage_0_3_[_e2234] = bitcast<u32>((bitcast<f32>(_e2237) + bitcast<f32>(_e2241)));
        }
        let _e2248 = (_e1048 + 1u);
        if (_e2248 == _e7) {
            break;
        } else {
            slot_u002e_sroa_u002e_0_1 = _e2248;
            continue;
        }
    }
    let _e2254 = (_e277 + 12u);
    let _e2258 = (_e277 + 1u);
    let _e2260 = (_e277 + 2u);
    let _e2262 = (_e277 + 3u);
    let _e2264 = (_e277 + 4u);
    let _e2266 = (_e277 + 5u);
    slot_u002e_sroa_u002e_0_3 = 0u;
    loop {
        let _e2290 = slot_u002e_sroa_u002e_0_3;
        let _e2294 = storage_0_0_[(_e2290 + _e15)];
        let _e2297 = ((_e2294 * 92u) + _e11);
        let _e2299 = (_e2294 * 68u);
        let _e2302 = storage_0_1_[_e2299];
        let _e2304 = (_e2302 != 4294967295u);
        _RNvNtCs_14ornis_gpu_avbd3aba18apply_motion_store(_e2297, select(0u, ((_e11 + 86u) + (_e2302 * 92u)), _e2304), select(0u, 1u, _e2304), _e277);
        let _e2317 = storage_0_1_[(_e2299 | 1u)];
        switch _e2317 {
            case 1u: {
                let _e2322 = storage_0_3_[_e277];
                let _e2326 = storage_0_3_[(_e2297 + 24u)];
                storage_0_3_[_e1034] = bitcast<u32>((bitcast<f32>(_e2322) + bitcast<f32>(_e2326)));
                let _e2334 = storage_0_3_[(_e277 + 1u)];
                let _e2340 = storage_0_3_[(_e2297 + 25u)];
                storage_0_3_[_e1042] = bitcast<u32>((bitcast<f32>(_e2334) + bitcast<f32>(_e2340)));
                let _e2348 = storage_0_3_[(_e277 + 2u)];
                let _e2354 = storage_0_3_[(_e2297 + 26u)];
                storage_0_3_[_e1044] = bitcast<u32>((bitcast<f32>(_e2348) + bitcast<f32>(_e2354)));
                let _e2362 = storage_0_3_[(_e277 + 3u)];
                let _e2368 = storage_0_3_[(_e2297 + 27u)];
                storage_0_3_[_e1036] = bitcast<u32>((bitcast<f32>(_e2362) + bitcast<f32>(_e2368)));
                let _e2376 = storage_0_3_[(_e277 + 4u)];
                let _e2382 = storage_0_3_[(_e2297 + 28u)];
                storage_0_3_[_e1038] = bitcast<u32>((bitcast<f32>(_e2376) + bitcast<f32>(_e2382)));
                let _e2390 = storage_0_3_[(_e277 + 5u)];
                let _e2396 = storage_0_3_[(_e2297 + 29u)];
                storage_0_3_[_e1040] = bitcast<u32>((bitcast<f32>(_e2390) + bitcast<f32>(_e2396)));
                let _e2406 = storage_0_3_[(_e2297 + 72u)];
                let _e2410 = storage_0_3_[_e1034];
                let _e2419 = storage_0_3_[(_e2297 + 73u)];
                let _e2423 = storage_0_3_[_e1042];
                let _e2431 = storage_0_3_[(_e2297 + 74u)];
                let _e2435 = storage_0_3_[_e1044];
                let _e2443 = storage_0_3_[(_e2297 + 75u)];
                let _e2447 = storage_0_3_[_e1036];
                let _e2455 = storage_0_3_[(_e2297 + 76u)];
                let _e2459 = storage_0_3_[_e1038];
                let _e2467 = storage_0_3_[(_e2297 + 77u)];
                let _e2471 = storage_0_3_[_e1040];
                let _e2479 = storage_0_3_[(_e2297 + 79u)];
                let _e2486 = storage_0_3_[(_e2297 + 78u)];
                let _e2488 = ((bitcast<f32>(_e2479) - (((((((bitcast<f32>(_e2406) * bitcast<f32>(_e2410)) + 0f) + (bitcast<f32>(_e2419) * bitcast<f32>(_e2423))) + (bitcast<f32>(_e2431) * bitcast<f32>(_e2435))) + (bitcast<f32>(_e2443) * bitcast<f32>(_e2447))) + (bitcast<f32>(_e2455) * bitcast<f32>(_e2459))) + (bitcast<f32>(_e2467) * bitcast<f32>(_e2471)))) / bitcast<f32>(_e2486));
                storage_0_3_[(_e2297 + 80u)] = bitcast<u32>(_e2488);
                let _e2500 = storage_0_3_[_e1034];
                let _e2504 = storage_0_3_[(_e2297 + 12u)];
                storage_0_3_[(_e2297 + 86u)] = bitcast<u32>(((_e2488 * bitcast<f32>(_e2504)) + bitcast<f32>(_e2500)));
                let _e2513 = storage_0_3_[_e1042];
                let _e2519 = storage_0_3_[(_e2297 + 13u)];
                storage_0_3_[(_e2297 + 87u)] = bitcast<u32>(((_e2488 * bitcast<f32>(_e2519)) + bitcast<f32>(_e2513)));
                let _e2530 = storage_0_3_[_e1044];
                let _e2536 = storage_0_3_[(_e2297 + 14u)];
                storage_0_3_[(_e2297 + 88u)] = bitcast<u32>(((_e2488 * bitcast<f32>(_e2536)) + bitcast<f32>(_e2530)));
                let _e2547 = storage_0_3_[_e1036];
                let _e2553 = storage_0_3_[(_e2297 + 15u)];
                storage_0_3_[(_e2297 + 89u)] = bitcast<u32>(((_e2488 * bitcast<f32>(_e2553)) + bitcast<f32>(_e2547)));
                let _e2564 = storage_0_3_[_e1038];
                let _e2570 = storage_0_3_[(_e2297 + 16u)];
                storage_0_3_[(_e2297 + 90u)] = bitcast<u32>(((_e2488 * bitcast<f32>(_e2570)) + bitcast<f32>(_e2564)));
                let _e2581 = storage_0_3_[_e1040];
                let _e2587 = storage_0_3_[(_e2297 + 17u)];
                storage_0_3_[(_e2297 + 91u)] = bitcast<u32>(((_e2488 * bitcast<f32>(_e2587)) + bitcast<f32>(_e2581)));
            }
            case 2u: {
                let _e2597 = (_e2297 + 30u);
                let _e2601 = (_e2297 + 80u);
                k3_u002e_sroa_u002e_0_ = 0u;
                loop {
                    let _e2605 = k3_u002e_sroa_u002e_0_;
                    let _e2608 = ((_e2605 * 6u) + _e2597);
                    let _e2611 = storage_0_3_[_e2608];
                    let _e2615 = storage_0_3_[_e277];
                    let _e2624 = storage_0_3_[(_e2608 + 1u)];
                    let _e2628 = storage_0_3_[_e2258];
                    let _e2636 = storage_0_3_[(_e2608 + 2u)];
                    let _e2640 = storage_0_3_[_e2260];
                    let _e2648 = storage_0_3_[(_e2608 + 3u)];
                    let _e2652 = storage_0_3_[_e2262];
                    let _e2660 = storage_0_3_[(_e2608 + 4u)];
                    let _e2664 = storage_0_3_[_e2264];
                    let _e2672 = storage_0_3_[(_e2608 + 5u)];
                    let _e2676 = storage_0_3_[_e2266];
                    let _e2683 = storage_0_3_[((_e2297 + 66u) + _e2605)];
                    storage_0_3_[(_e2605 + _e2601)] = bitcast<u32>((-(bitcast<f32>(_e2683)) - (((((((bitcast<f32>(_e2611) * bitcast<f32>(_e2615)) + 0f) + (bitcast<f32>(_e2624) * bitcast<f32>(_e2628))) + (bitcast<f32>(_e2636) * bitcast<f32>(_e2640))) + (bitcast<f32>(_e2648) * bitcast<f32>(_e2652))) + (bitcast<f32>(_e2660) * bitcast<f32>(_e2664))) + (bitcast<f32>(_e2672) * bitcast<f32>(_e2676)))));
                    let _e2692 = (_e2605 + 1u);
                    if (_e2692 == 6u) {
                        r_u002e_sroa_u002e_0_ = 0u;
                        break;
                    } else {
                        k3_u002e_sroa_u002e_0_ = _e2692;
                        continue;
                    }
                }
                loop {
                    let _e2701 = r_u002e_sroa_u002e_0_;
                    let _e2703 = (_e2701 * 7u);
                    let _e2704 = (_e2703 + _e2254);
                    let _e2707 = ((_e2701 * 6u) + _e2597);
                    let _e2710 = storage_0_3_[_e2707];
                    storage_0_3_[_e2704] = _e2710;
                    let _e2717 = storage_0_3_[(_e2707 + 1u)];
                    storage_0_3_[(_e2704 + 1u)] = _e2717;
                    let _e2726 = storage_0_3_[(_e2707 + 2u)];
                    storage_0_3_[(_e2704 + 2u)] = _e2726;
                    let _e2735 = storage_0_3_[(_e2707 + 3u)];
                    storage_0_3_[(_e2704 + 3u)] = _e2735;
                    let _e2744 = storage_0_3_[(_e2707 + 4u)];
                    storage_0_3_[(_e2704 + 4u)] = _e2744;
                    let _e2753 = storage_0_3_[(_e2707 + 5u)];
                    storage_0_3_[(_e2704 + 5u)] = _e2753;
                    let _e2761 = storage_0_3_[(_e2701 + _e2601)];
                    storage_0_3_[((_e277 + 18u) + _e2703)] = _e2761;
                    let _e2766 = (_e2701 + 1u);
                    if (_e2766 == 6u) {
                        col_u002e_sroa_u002e_0_ = 0u;
                        break;
                    } else {
                        r_u002e_sroa_u002e_0_ = _e2766;
                        continue;
                    }
                }
                loop {
                    let _e2773 = col_u002e_sroa_u002e_0_;
                    let _e2776 = ((_e2773 * 7u) + _e2254);
                    let _e2777 = (_e2776 + _e2773);
                    let _e2780 = storage_0_3_[_e2777];
                    let _e2782 = (_e2773 + 1u);
                    let _e2784 = (_e2773 < 5u);
                    if _e2784 {
                        let _e2785 = bitcast<f32>(_e2780);
                        best_u002e_sroa_u002e_0_ = select(_e2785, -(_e2785), (_e2785 < 0f));
                        row_u002e_sroa_u002e_0_ = _e2782;
                        pivot_u002e_sroa_u002e_0_ = _e2773;
                        loop {
                            let _e2795 = best_u002e_sroa_u002e_0_;
                            let _e2797 = row_u002e_sroa_u002e_0_;
                            let _e2799 = pivot_u002e_sroa_u002e_0_;
                            let _e2805 = storage_0_3_[((_e2773 + _e2254) + (_e2797 * 7u))];
                            let _e2806 = bitcast<f32>(_e2805);
                            let _e2810 = select(_e2806, -(_e2806), (_e2806 < 0f));
                            let _e2811 = (_e2810 > _e2795);
                            let _e2812 = select(_e2799, _e2797, _e2811);
                            out_u002e_pivot_u002e_sroa_u002e_0_u002e_1_ = _e2812;
                            let _e2816 = (_e2797 + 1u);
                            if (_e2816 == 6u) {
                                pivot_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2812;
                                break;
                            } else {
                                best_u002e_sroa_u002e_0_ = select(_e2795, _e2810, _e2811);
                                row_u002e_sroa_u002e_0_ = _e2816;
                                pivot_u002e_sroa_u002e_0_ = _e2812;
                                continue;
                            }
                        }
                    } else {
                        pivot_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2773;
                    }
                    let _e2827 = pivot_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                    if (_e2827 == _e2773) {
                    } else {
                        let _e2831 = ((_e2827 * 7u) + _e2254);
                        let _e2834 = storage_0_3_[_e2831];
                        let _e2837 = storage_0_3_[_e2776];
                        storage_0_3_[_e2831] = _e2837;
                        storage_0_3_[_e2776] = _e2834;
                        let _e2843 = (_e2831 + 1u);
                        let _e2846 = storage_0_3_[_e2843];
                        let _e2848 = (_e2776 + 1u);
                        let _e2851 = storage_0_3_[_e2848];
                        storage_0_3_[_e2843] = _e2851;
                        storage_0_3_[_e2848] = _e2846;
                        let _e2857 = (_e2831 + 2u);
                        let _e2860 = storage_0_3_[_e2857];
                        let _e2862 = (_e2776 + 2u);
                        let _e2865 = storage_0_3_[_e2862];
                        storage_0_3_[_e2857] = _e2865;
                        storage_0_3_[_e2862] = _e2860;
                        let _e2871 = (_e2831 + 3u);
                        let _e2874 = storage_0_3_[_e2871];
                        let _e2876 = (_e2776 + 3u);
                        let _e2879 = storage_0_3_[_e2876];
                        storage_0_3_[_e2871] = _e2879;
                        storage_0_3_[_e2876] = _e2874;
                        let _e2885 = (_e2831 + 4u);
                        let _e2888 = storage_0_3_[_e2885];
                        let _e2890 = (_e2776 + 4u);
                        let _e2893 = storage_0_3_[_e2890];
                        storage_0_3_[_e2885] = _e2893;
                        storage_0_3_[_e2890] = _e2888;
                        let _e2899 = (_e2831 + 5u);
                        let _e2902 = storage_0_3_[_e2899];
                        let _e2904 = (_e2776 + 5u);
                        let _e2907 = storage_0_3_[_e2904];
                        storage_0_3_[_e2899] = _e2907;
                        storage_0_3_[_e2904] = _e2902;
                        let _e2913 = (_e2831 + 6u);
                        let _e2916 = storage_0_3_[_e2913];
                        let _e2918 = (_e2776 + 6u);
                        let _e2921 = storage_0_3_[_e2918];
                        storage_0_3_[_e2913] = _e2921;
                        storage_0_3_[_e2918] = _e2916;
                    }
                    let _e2928 = storage_0_3_[_e2777];
                    let _e2929 = bitcast<f32>(_e2928);
                    if (_e2784 & (abs(_e2929) >= 0.000000000000000000000000000001f)) {
                        target_u002e_sroa_u002e_0_ = _e2782;
                        loop {
                            let _e2936 = target_u002e_sroa_u002e_0_;
                            let _e2939 = ((_e2936 * 7u) + _e2254);
                            let _e2943 = storage_0_3_[(_e2939 + _e2773)];
                            let _e2945 = (bitcast<f32>(_e2943) / _e2929);
                            if (_e2945 == 0f) {
                            } else {
                                lane1_u002e_sroa_u002e_0_ = _e2773;
                                loop {
                                    let _e2950 = lane1_u002e_sroa_u002e_0_;
                                    let _e2951 = (_e2950 + _e2939);
                                    let _e2954 = storage_0_3_[_e2951];
                                    let _e2959 = storage_0_3_[(_e2950 + _e2776)];
                                    storage_0_3_[_e2951] = bitcast<u32>((bitcast<f32>(_e2954) - (_e2945 * bitcast<f32>(_e2959))));
                                    let _e2967 = (_e2950 + 1u);
                                    if (_e2967 == 7u) {
                                        break;
                                    } else {
                                        lane1_u002e_sroa_u002e_0_ = _e2967;
                                        continue;
                                    }
                                }
                            }
                            let _e2974 = (_e2936 + 1u);
                            if (_e2974 == 6u) {
                                break;
                            } else {
                                target_u002e_sroa_u002e_0_ = _e2974;
                                continue;
                            }
                        }
                    }
                    if (_e2782 == 6u) {
                        step_u002e_sroa_u002e_0_ = 0u;
                        break;
                    } else {
                        col_u002e_sroa_u002e_0_ = _e2782;
                        continue;
                    }
                }
                loop {
                    let _e2986 = step_u002e_sroa_u002e_0_;
                    let _e2988 = (5u - _e2986);
                    let _e2991 = ((_e2988 * 7u) + _e2254);
                    let _e2996 = storage_0_3_[(_e2991 + 6u)];
                    let _e2997 = bitcast<f32>(_e2996);
                    if (_e2986 == 0u) {
                        sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2997;
                    } else {
                        sum_u002e_sroa_u002e_0_ = _e2997;
                        k_u002e_sroa_u002e_0_1 = (6u - _e2986);
                        loop {
                            let _e3006 = sum_u002e_sroa_u002e_0_;
                            let _e3008 = k_u002e_sroa_u002e_0_1;
                            let _e3012 = storage_0_3_[(_e3008 + _e2991)];
                            let _e3017 = storage_0_3_[(_e3008 + _e2601)];
                            let _e3020 = (_e3006 - (bitcast<f32>(_e3012) * bitcast<f32>(_e3017)));
                            out_u002e_130_ = _e3020;
                            if (_e3008 < 5u) {
                                sum_u002e_sroa_u002e_0_ = _e3020;
                                k_u002e_sroa_u002e_0_1 = (_e3008 + 1u);
                                continue;
                            } else {
                                sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3020;
                                break;
                            }
                        }
                    }
                    let _e3034 = sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                    let _e3038 = storage_0_3_[(_e2991 + _e2988)];
                    let _e3039 = bitcast<f32>(_e3038);
                    storage_0_3_[(_e2988 + _e2601)] = bitcast<u32>(select((_e3034 / _e3039), 0f, !((abs(_e3039) >= 0.000000000000000000000000000001f))));
                    let _e3052 = (_e2986 + 1u);
                    if (_e3052 == 6u) {
                        break;
                    } else {
                        step_u002e_sroa_u002e_0_ = _e3052;
                        continue;
                    }
                }
                let _e3062 = storage_0_3_[_e2601];
                let _e3066 = storage_0_3_[_e277];
                storage_0_3_[(_e2297 + 86u)] = bitcast<u32>((bitcast<f32>(_e3062) + bitcast<f32>(_e3066)));
                let _e3076 = storage_0_3_[(_e2297 + 81u)];
                let _e3080 = storage_0_3_[_e2258];
                storage_0_3_[(_e2297 + 87u)] = bitcast<u32>((bitcast<f32>(_e3076) + bitcast<f32>(_e3080)));
                let _e3092 = storage_0_3_[(_e2297 + 82u)];
                let _e3096 = storage_0_3_[_e2260];
                storage_0_3_[(_e2297 + 88u)] = bitcast<u32>((bitcast<f32>(_e3092) + bitcast<f32>(_e3096)));
                let _e3108 = storage_0_3_[(_e2297 + 83u)];
                let _e3112 = storage_0_3_[_e2262];
                storage_0_3_[(_e2297 + 89u)] = bitcast<u32>((bitcast<f32>(_e3108) + bitcast<f32>(_e3112)));
                let _e3124 = storage_0_3_[(_e2297 + 84u)];
                let _e3128 = storage_0_3_[_e2264];
                storage_0_3_[(_e2297 + 90u)] = bitcast<u32>((bitcast<f32>(_e3124) + bitcast<f32>(_e3128)));
                let _e3140 = storage_0_3_[(_e2297 + 85u)];
                let _e3144 = storage_0_3_[_e2266];
                storage_0_3_[(_e2297 + 91u)] = bitcast<u32>((bitcast<f32>(_e3140) + bitcast<f32>(_e3144)));
            }
            default: {
                let _e3158 = storage_0_3_[_e277];
                storage_0_3_[(_e2297 + 86u)] = _e3158;
                storage_0_3_[(_e2297 + 80u)] = _e3158;
                let _e3165 = storage_0_3_[(_e277 + 1u)];
                storage_0_3_[(_e2297 + 87u)] = _e3165;
                storage_0_3_[(_e2297 + 81u)] = _e3165;
                let _e3176 = storage_0_3_[(_e277 + 2u)];
                storage_0_3_[(_e2297 + 88u)] = _e3176;
                storage_0_3_[(_e2297 + 82u)] = _e3176;
                let _e3187 = storage_0_3_[(_e277 + 3u)];
                storage_0_3_[(_e2297 + 89u)] = _e3187;
                storage_0_3_[(_e2297 + 83u)] = _e3187;
                let _e3198 = storage_0_3_[(_e277 + 4u)];
                storage_0_3_[(_e2297 + 90u)] = _e3198;
                storage_0_3_[(_e2297 + 84u)] = _e3198;
                let _e3209 = storage_0_3_[(_e277 + 5u)];
                storage_0_3_[(_e2297 + 91u)] = _e3209;
                storage_0_3_[(_e2297 + 85u)] = _e3209;
            }
        }
        let _e3219 = (_e2290 + 1u);
        if (_e3219 == _e7) {
            sroa_u002e_0_1 = 0u;
            break;
        } else {
            slot_u002e_sroa_u002e_0_3 = _e3219;
            continue;
        }
    }
    loop {
        let _e3227 = sroa_u002e_0_1;
        let _e3230 = ((_e3227 * 92u) + _e11);
        let _e3232 = (_e3227 * 68u);
        let _e3234 = (_e3227 << 5u);
        let _e3239 = storage_0_1_[(_e3232 | 1u)];
        switch _e3239 {
            case 1u: {
                let _e3241 = (_e3234 | 1u);
                let _e3244 = storage_0_2_[_e3241];
                let _e3250 = storage_0_3_[(_e3230 + 80u)];
                let _e3253 = ((_e20 * bitcast<f32>(_e3250)) + bitcast<f32>(_e3244));
                let _e3256 = storage_0_2_[_e3234];
                let _e3259 = ((_e3253 * _e20) + bitcast<f32>(_e3256));
                let _e3264 = storage_0_1_[(_e3232 + 24u)];
                if (_e3264 == 0u) {
                    q_u002e_sroa_u002e_0_u002e_0_ = _e3259;
                    qd_u002e_sroa_u002e_0_u002e_0_ = _e3253;
                } else {
                    let _e3273 = storage_0_1_[(_e3232 + 25u)];
                    let _e3274 = bitcast<f32>(_e3273);
                    let _e3279 = storage_0_1_[(_e3232 + 26u)];
                    let _e3280 = bitcast<f32>(_e3279);
                    if (_e3259 < _e3274) {
                        if (_e3253 < 0f) {
                            q_u002e_sroa_u002e_0_u002e_0_ = _e3274;
                            qd_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        } else {
                            q_u002e_sroa_u002e_0_u002e_0_ = _e3274;
                            qd_u002e_sroa_u002e_0_u002e_0_ = _e3253;
                        }
                    } else {
                        if (_e3259 > _e3280) {
                            if (_e3253 > 0f) {
                                q_u002e_sroa_u002e_0_u002e_0_ = _e3280;
                                qd_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            } else {
                                q_u002e_sroa_u002e_0_u002e_0_ = _e3280;
                                qd_u002e_sroa_u002e_0_u002e_0_ = _e3253;
                            }
                        } else {
                            q_u002e_sroa_u002e_0_u002e_0_ = _e3259;
                            qd_u002e_sroa_u002e_0_u002e_0_ = _e3253;
                        }
                    }
                }
                let _e3300 = q_u002e_sroa_u002e_0_u002e_0_;
                let _e3302 = qd_u002e_sroa_u002e_0_u002e_0_;
                storage_0_2_[_e3234] = bitcast<u32>(_e3300);
                storage_0_2_[_e3241] = bitcast<u32>(_e3302);
            }
            case 2u: {
                let _e3310 = (_e3234 | 5u);
                let _e3313 = storage_0_2_[_e3310];
                let _e3314 = bitcast<f32>(_e3313);
                let _e3316 = (_e3234 | 6u);
                let _e3319 = storage_0_2_[_e3316];
                let _e3320 = bitcast<f32>(_e3319);
                let _e3322 = (_e3234 | 7u);
                let _e3325 = storage_0_2_[_e3322];
                let _e3326 = bitcast<f32>(_e3325);
                let _e3328 = (_e3234 | 8u);
                let _e3331 = storage_0_2_[_e3328];
                let _e3332 = bitcast<f32>(_e3331);
                let _e3337 = storage_0_3_[(_e3230 + 80u)];
                let _e3338 = bitcast<f32>(_e3337);
                let _e3343 = storage_0_3_[(_e3230 + 81u)];
                let _e3344 = bitcast<f32>(_e3343);
                let _e3349 = storage_0_3_[(_e3230 + 82u)];
                let _e3350 = bitcast<f32>(_e3349);
                let _e3355 = storage_0_3_[(_e3230 + 83u)];
                let _e3356 = bitcast<f32>(_e3355);
                let _e3361 = storage_0_3_[(_e3230 + 84u)];
                let _e3362 = bitcast<f32>(_e3361);
                let _e3367 = storage_0_3_[(_e3230 + 85u)];
                let _e3368 = bitcast<f32>(_e3367);
                let _e3383 = ((_e3332 * _e3332) - (((_e3314 * _e3314) + (_e3320 * _e3320)) + (_e3326 * _e3326)));
                let _e3386 = ((((_e3314 * _e3338) + (_e3320 * _e3344)) + (_e3326 * _e3350)) * 2f);
                let _e3390 = (_e3332 * 2f);
                let _e3419 = ((((_e3314 * _e3356) + (_e3320 * _e3362)) + (_e3326 * _e3368)) * 2f);
                let _e3441 = (_e3234 | 12u);
                let _e3444 = storage_0_2_[_e3441];
                let _e3447 = ((((_e3390 * ((_e3320 * _e3350) - (_e3326 * _e3344))) + ((_e3383 * _e3338) + (_e3386 * _e3314))) * _e20) + bitcast<f32>(_e3444));
                let _e3449 = (_e3234 | 13u);
                let _e3452 = storage_0_2_[_e3449];
                let _e3455 = ((((_e3390 * ((_e3326 * _e3338) - (_e3314 * _e3350))) + ((_e3383 * _e3344) + (_e3386 * _e3320))) * _e20) + bitcast<f32>(_e3452));
                let _e3457 = (_e3234 | 14u);
                let _e3460 = storage_0_2_[_e3457];
                let _e3463 = ((((_e3390 * ((_e3314 * _e3344) - (_e3320 * _e3338))) + ((_e3383 * _e3350) + (_e3386 * _e3326))) * _e20) + bitcast<f32>(_e3460));
                let _e3465 = (_e3234 | 9u);
                let _e3468 = storage_0_2_[_e3465];
                let _e3471 = ((((_e3390 * ((_e3320 * _e3368) - (_e3326 * _e3362))) + ((_e3383 * _e3356) + (_e3419 * _e3314))) * _e20) + bitcast<f32>(_e3468));
                let _e3473 = (_e3234 | 10u);
                let _e3476 = storage_0_2_[_e3473];
                let _e3479 = ((((_e3390 * ((_e3326 * _e3356) - (_e3314 * _e3368))) + ((_e3383 * _e3362) + (_e3419 * _e3320))) * _e20) + bitcast<f32>(_e3476));
                let _e3481 = (_e3234 | 11u);
                let _e3484 = storage_0_2_[_e3481];
                let _e3487 = ((((_e3390 * ((_e3314 * _e3362) - (_e3320 * _e3356))) + ((_e3383 * _e3368) + (_e3419 * _e3326))) * _e20) + bitcast<f32>(_e3484));
                storage_0_2_[_e3441] = bitcast<u32>(_e3447);
                storage_0_2_[_e3449] = bitcast<u32>(_e3455);
                storage_0_2_[_e3457] = bitcast<u32>(_e3463);
                storage_0_2_[_e3465] = bitcast<u32>(_e3471);
                storage_0_2_[_e3473] = bitcast<u32>(_e3479);
                storage_0_2_[_e3481] = bitcast<u32>(_e3487);
                let _e3507 = (_e3234 | 2u);
                let _e3510 = storage_0_2_[_e3507];
                storage_0_2_[_e3507] = bitcast<u32>(((_e3471 * _e20) + bitcast<f32>(_e3510)));
                let _e3518 = (_e3234 | 3u);
                let _e3521 = storage_0_2_[_e3518];
                storage_0_2_[_e3518] = bitcast<u32>(((_e3479 * _e20) + bitcast<f32>(_e3521)));
                let _e3529 = (_e3234 | 4u);
                let _e3532 = storage_0_2_[_e3529];
                storage_0_2_[_e3529] = bitcast<u32>(((_e3487 * _e20) + bitcast<f32>(_e3532)));
                let _e3544 = sqrt(((_e3463 * _e3463) + ((_e3447 * _e3447) + (_e3455 * _e3455))));
                if !((_e3544 >= 0.000000000001f)) {
                    nw_u002e_sroa_u002e_0_u002e_0_ = _e3331;
                    nz_u002e_sroa_u002e_0_u002e_0_ = _e3325;
                    ny_u002e_sroa_u002e_0_u002e_0_ = _e3319;
                    nx_u002e_sroa_u002e_0_u002e_0_ = _e3313;
                } else {
                    let _e3553 = (1f / _e3544);
                    let _e3556 = ((_e3544 * _e20) * 0.5f);
                    let _e3557 = sin(_e3556);
                    let _e3558 = cos(_e3556);
                    let _e3560 = ((_e3447 * _e3553) * _e3557);
                    let _e3562 = ((_e3455 * _e3553) * _e3557);
                    let _e3564 = ((_e3463 * _e3553) * _e3557);
                    let _e3571 = (((_e3562 * _e3326) + ((_e3558 * _e3314) + (_e3560 * _e3332))) - (_e3564 * _e3320));
                    let _e3578 = ((_e3564 * _e3314) + ((_e3562 * _e3332) + ((_e3558 * _e3320) - (_e3560 * _e3326))));
                    let _e3585 = ((_e3564 * _e3332) + (((_e3558 * _e3326) + (_e3560 * _e3320)) - (_e3562 * _e3314)));
                    let _e3592 = ((((_e3558 * _e3332) - (_e3560 * _e3314)) - (_e3562 * _e3320)) - (_e3564 * _e3326));
                    let _e3600 = sqrt(((_e3592 * _e3592) + ((_e3585 * _e3585) + ((_e3571 * _e3571) + (_e3578 * _e3578)))));
                    nw_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>((_e3592 / _e3600));
                    nz_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>((_e3585 / _e3600));
                    ny_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>((_e3578 / _e3600));
                    nx_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>((_e3571 / _e3600));
                }
                let _e3614 = nw_u002e_sroa_u002e_0_u002e_0_;
                let _e3616 = nz_u002e_sroa_u002e_0_u002e_0_;
                let _e3618 = ny_u002e_sroa_u002e_0_u002e_0_;
                let _e3620 = nx_u002e_sroa_u002e_0_u002e_0_;
                storage_0_2_[_e3310] = _e3620;
                storage_0_2_[_e3316] = _e3618;
                storage_0_2_[_e3322] = _e3616;
                storage_0_2_[_e3328] = _e3614;
            }
            default: {
            }
        }
        let _e3630 = (_e3227 + 1u);
        if (_e3630 == _e7) {
            slot_u002e_sroa_u002e_0_4 = 0u;
            break;
        } else {
            sroa_u002e_0_1 = _e3630;
            continue;
        }
    }
    loop {
        let _e3640 = slot_u002e_sroa_u002e_0_4;
        let _e3644 = storage_0_0_[(_e3640 + _e15)];
        let _e3646 = (_e3644 * 68u);
        let _e3648 = (_e3644 << 5u);
        let _e3653 = storage_0_1_[(_e3646 | 1u)];
        let _e3656 = storage_0_1_[_e3646];
        if ((_e3653 == 2u) | (_e3656 == 4294967295u)) {
        } else {
            let _e3663 = (_e3656 << 5u);
            let _e3668 = storage_0_2_[(_e3663 | 2u)];
            let _e3674 = storage_0_2_[(_e3663 | 3u)];
            let _e3680 = storage_0_2_[(_e3663 | 4u)];
            let _e3686 = storage_0_2_[(_e3663 | 5u)];
            let _e3687 = bitcast<f32>(_e3686);
            let _e3692 = storage_0_2_[(_e3663 | 6u)];
            let _e3693 = bitcast<f32>(_e3692);
            let _e3698 = storage_0_2_[(_e3663 | 7u)];
            let _e3699 = bitcast<f32>(_e3698);
            let _e3704 = storage_0_2_[(_e3663 | 8u)];
            let _e3705 = bitcast<f32>(_e3704);
            let _e3708 = storage_0_2_[_e3648];
            if (_e3653 == 1u) {
                let _e3716 = storage_0_1_[(_e3646 | 2u)];
                let _e3722 = storage_0_1_[(_e3646 | 3u)];
                let _e3728 = storage_0_1_[(_e3646 + 4u)];
                let _e3731 = (bitcast<f32>(_e3708) * 0.5f);
                let _e3732 = sin(_e3731);
                let _e3733 = cos(_e3731);
                let _e3734 = (_e3732 * bitcast<f32>(_e3716));
                let _e3735 = (_e3732 * bitcast<f32>(_e3722));
                let _e3736 = (_e3732 * bitcast<f32>(_e3728));
                let _e3741 = storage_0_1_[(_e3646 + 12u)];
                let _e3742 = bitcast<f32>(_e3741);
                let _e3747 = storage_0_1_[(_e3646 + 13u)];
                let _e3748 = bitcast<f32>(_e3747);
                let _e3753 = storage_0_1_[(_e3646 + 14u)];
                let _e3754 = bitcast<f32>(_e3753);
                let _e3775 = ((_e3733 * _e3733) - ((_e3736 * _e3736) + ((_e3734 * _e3734) + (_e3735 * _e3735))));
                let _e3780 = storage_0_1_[(_e3646 + 9u)];
                let _e3784 = ((((_e3734 * _e3742) + (_e3735 * _e3748)) + (_e3736 * _e3754)) * 2f);
                let _e3788 = (_e3733 * 2f);
                let _e3796 = storage_0_1_[(_e3646 + 10u)];
                let _e3808 = storage_0_1_[(_e3646 + 11u)];
                let _e3820 = storage_0_1_[(_e3646 + 5u)];
                let _e3821 = bitcast<f32>(_e3820);
                let _e3826 = storage_0_1_[(_e3646 + 6u)];
                let _e3827 = bitcast<f32>(_e3826);
                let _e3832 = storage_0_1_[(_e3646 + 7u)];
                let _e3833 = bitcast<f32>(_e3832);
                let _e3838 = storage_0_1_[(_e3646 + 8u)];
                let _e3839 = bitcast<f32>(_e3838);
                lqw_u002e_sroa_u002e_0_u002e_0_ = ((((_e3733 * _e3839) - (_e3734 * _e3821)) - (_e3735 * _e3827)) - (_e3736 * _e3833));
                lqz_u002e_sroa_u002e_0_u002e_0_ = ((_e3736 * _e3839) + (((_e3734 * _e3827) + (_e3733 * _e3833)) - (_e3735 * _e3821)));
                lqy_u002e_sroa_u002e_0_u002e_0_ = ((_e3736 * _e3821) + (((_e3733 * _e3827) - (_e3734 * _e3833)) + (_e3735 * _e3839)));
                lqx_u002e_sroa_u002e_0_u002e_0_ = (((_e3735 * _e3833) + ((_e3733 * _e3821) + (_e3734 * _e3839))) - (_e3736 * _e3827));
                lz_u002e_sroa_u002e_0_u002e_0_ = (((_e3788 * ((_e3734 * _e3748) - (_e3735 * _e3742))) + ((_e3775 * _e3754) + (_e3736 * _e3784))) + bitcast<f32>(_e3808));
                ly_u002e_sroa_u002e_0_u002e_0_ = (((_e3788 * ((_e3736 * _e3742) - (_e3734 * _e3754))) + ((_e3775 * _e3748) + (_e3735 * _e3784))) + bitcast<f32>(_e3796));
                lx_u002e_sroa_u002e_0_u002e_0_ = (((_e3788 * ((_e3735 * _e3754) - (_e3736 * _e3748))) + ((_e3775 * _e3742) + (_e3734 * _e3784))) + bitcast<f32>(_e3780));
            } else {
                let _e3879 = storage_0_1_[(_e3646 + 44u)];
                let _e3885 = storage_0_1_[(_e3646 + 45u)];
                let _e3891 = storage_0_1_[(_e3646 + 46u)];
                let _e3897 = storage_0_1_[(_e3646 + 47u)];
                let _e3903 = storage_0_1_[(_e3646 + 48u)];
                let _e3909 = storage_0_1_[(_e3646 + 49u)];
                let _e3915 = storage_0_1_[(_e3646 + 50u)];
                lqw_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3915);
                lqz_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3909);
                lqy_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3903);
                lqx_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3897);
                lz_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3891);
                ly_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3885);
                lx_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3879);
            }
            let _e3925 = lqw_u002e_sroa_u002e_0_u002e_0_;
            let _e3927 = lqz_u002e_sroa_u002e_0_u002e_0_;
            let _e3929 = lqy_u002e_sroa_u002e_0_u002e_0_;
            let _e3931 = lqx_u002e_sroa_u002e_0_u002e_0_;
            let _e3933 = lz_u002e_sroa_u002e_0_u002e_0_;
            let _e3935 = ly_u002e_sroa_u002e_0_u002e_0_;
            let _e3937 = lx_u002e_sroa_u002e_0_u002e_0_;
            let _e3982 = ((_e3705 * _e3705) - (((_e3687 * _e3687) + (_e3693 * _e3693)) + (_e3699 * _e3699)));
            let _e3985 = (((_e3933 * _e3699) + ((_e3935 * _e3693) + (_e3937 * _e3687))) * 2f);
            let _e3989 = (_e3705 * 2f);
            storage_0_2_[(_e3648 | 2u)] = bitcast<u32>((((_e3989 * ((_e3933 * _e3693) - (_e3935 * _e3699))) + ((_e3982 * _e3937) + (_e3985 * _e3687))) + bitcast<f32>(_e3668)));
            storage_0_2_[(_e3648 | 3u)] = bitcast<u32>((((_e3989 * ((_e3937 * _e3699) - (_e3933 * _e3687))) + ((_e3982 * _e3935) + (_e3985 * _e3693))) + bitcast<f32>(_e3674)));
            storage_0_2_[(_e3648 | 4u)] = bitcast<u32>((((_e3989 * ((_e3935 * _e3687) - (_e3937 * _e3693))) + ((_e3982 * _e3933) + (_e3985 * _e3699))) + bitcast<f32>(_e3680)));
            storage_0_2_[(_e3648 | 5u)] = bitcast<u32>((((_e3927 * _e3693) + ((_e3925 * _e3687) + (_e3931 * _e3705))) - (_e3929 * _e3699)));
            storage_0_2_[(_e3648 | 6u)] = bitcast<u32>(((_e3931 * _e3699) + ((_e3925 * _e3693) + ((_e3929 * _e3705) - (_e3927 * _e3687)))));
            storage_0_2_[(_e3648 | 7u)] = bitcast<u32>(((_e3925 * _e3699) + (((_e3927 * _e3705) + (_e3929 * _e3687)) - (_e3931 * _e3693))));
            storage_0_2_[(_e3648 | 8u)] = bitcast<u32>(((((_e3925 * _e3705) - (_e3931 * _e3687)) - (_e3929 * _e3693)) - (_e3927 * _e3699)));
        }
        let _e4045 = (_e3640 + 1u);
        if (_e4045 == _e7) {
            break;
        } else {
            slot_u002e_sroa_u002e_0_4 = _e4045;
            continue;
        }
    }
    slot_u002e_sroa_u002e_0_2 = 0u;
    loop {
        let _e4061 = slot_u002e_sroa_u002e_0_2;
        let _e4065 = storage_0_0_[(_e4061 + _e15)];
        let _e4068 = ((_e4065 * 92u) + _e11);
        let _e4070 = (_e4065 * 68u);
        let _e4072 = (_e4065 << 5u);
        _RNvNtCs_14ornis_gpu_avbd3aba9store_xup(_e4068, _e4070, _e4072);
        _RNvNtCs_14ornis_gpu_avbd3aba14store_subspace(_e4068, _e4070);
        let _e4075 = storage_0_1_[_e4070];
        let _e4077 = (_e4075 != 4294967295u);
        _RNvNtCs_14ornis_gpu_avbd3aba18apply_motion_store(_e4068, select(0u, ((_e4075 * 92u) + _e279), _e4077), select(0u, 1u, _e4077), _e277);
        let _e4090 = storage_0_1_[(_e4070 | 1u)];
        let _e4095 = storage_0_2_[(_e4072 | 1u)];
        if (_e4090 == 2u) {
            let _e4102 = storage_0_2_[(_e4072 | 5u)];
            let _e4103 = bitcast<f32>(_e4102);
            let _e4108 = storage_0_2_[(_e4072 | 6u)];
            let _e4109 = bitcast<f32>(_e4108);
            let _e4114 = storage_0_2_[(_e4072 | 7u)];
            let _e4115 = bitcast<f32>(_e4114);
            let _e4120 = storage_0_2_[(_e4072 | 8u)];
            let _e4121 = bitcast<f32>(_e4120);
            let _e4126 = storage_0_2_[(_e4072 | 12u)];
            let _e4127 = bitcast<f32>(_e4126);
            let _e4132 = storage_0_2_[(_e4072 | 13u)];
            let _e4133 = bitcast<f32>(_e4132);
            let _e4138 = storage_0_2_[(_e4072 | 14u)];
            let _e4139 = bitcast<f32>(_e4138);
            let _e4144 = storage_0_2_[(_e4072 | 9u)];
            let _e4145 = bitcast<f32>(_e4144);
            let _e4150 = storage_0_2_[(_e4072 | 10u)];
            let _e4151 = bitcast<f32>(_e4150);
            let _e4156 = storage_0_2_[(_e4072 | 11u)];
            let _e4157 = bitcast<f32>(_e4156);
            let _e4158 = (_e4103 + _e4103);
            let _e4159 = (_e4109 + _e4109);
            let _e4160 = (_e4115 + _e4115);
            let _e4161 = (_e4158 * _e4103);
            let _e4162 = (_e4159 * _e4103);
            let _e4163 = (_e4160 * _e4103);
            let _e4164 = (_e4159 * _e4109);
            let _e4165 = (_e4160 * _e4109);
            let _e4166 = (_e4160 * _e4115);
            let _e4167 = (_e4158 * _e4121);
            let _e4168 = (_e4159 * _e4121);
            let _e4169 = (_e4160 * _e4121);
            let _e4172 = (1f - (_e4164 + _e4166));
            let _e4173 = (_e4162 + _e4169);
            let _e4174 = (_e4163 - _e4168);
            let _e4175 = (_e4162 - _e4169);
            let _e4178 = (1f - (_e4161 + _e4166));
            let _e4179 = (_e4165 + _e4167);
            let _e4180 = (_e4163 + _e4168);
            let _e4181 = (_e4165 - _e4167);
            let _e4184 = (1f - (_e4161 + _e4164));
            storage_0_3_[(_e4068 + 18u)] = bitcast<u32>(((_e4174 * _e4139) + ((_e4173 * _e4133) + (_e4172 * _e4127))));
            storage_0_3_[(_e4068 + 19u)] = bitcast<u32>(((_e4179 * _e4139) + ((_e4175 * _e4127) + (_e4178 * _e4133))));
            storage_0_3_[(_e4068 + 20u)] = bitcast<u32>((((_e4180 * _e4127) + (_e4181 * _e4133)) + (_e4184 * _e4139)));
            storage_0_3_[(_e4068 + 21u)] = bitcast<u32>((((_e4172 * _e4145) + (_e4173 * _e4151)) + (_e4174 * _e4157)));
            storage_0_3_[(_e4068 + 22u)] = bitcast<u32>((((_e4175 * _e4145) + (_e4178 * _e4151)) + (_e4179 * _e4157)));
            _135_u002e_5_u002e_sink_1 = (((_e4180 * _e4145) + (_e4181 * _e4151)) + (_e4184 * _e4157));
        } else {
            let _e4241 = bitcast<f32>(_e4095);
            let _e4248 = storage_0_3_[(_e4068 + 12u)];
            let _e4252 = storage_0_3_[_e277];
            storage_0_3_[(_e4068 + 18u)] = bitcast<u32>(((_e4241 * bitcast<f32>(_e4248)) + bitcast<f32>(_e4252)));
            let _e4263 = storage_0_3_[(_e4068 + 13u)];
            let _e4267 = storage_0_3_[(_e277 + 1u)];
            storage_0_3_[(_e4068 + 19u)] = bitcast<u32>(((_e4241 * bitcast<f32>(_e4263)) + bitcast<f32>(_e4267)));
            let _e4280 = storage_0_3_[(_e4068 + 14u)];
            let _e4284 = storage_0_3_[(_e277 + 2u)];
            storage_0_3_[(_e4068 + 20u)] = bitcast<u32>(((_e4241 * bitcast<f32>(_e4280)) + bitcast<f32>(_e4284)));
            let _e4297 = storage_0_3_[(_e4068 + 15u)];
            let _e4301 = storage_0_3_[(_e277 + 3u)];
            storage_0_3_[(_e4068 + 21u)] = bitcast<u32>(((_e4241 * bitcast<f32>(_e4297)) + bitcast<f32>(_e4301)));
            let _e4314 = storage_0_3_[(_e4068 + 16u)];
            let _e4318 = storage_0_3_[(_e277 + 4u)];
            storage_0_3_[(_e4068 + 22u)] = bitcast<u32>(((_e4241 * bitcast<f32>(_e4314)) + bitcast<f32>(_e4318)));
            let _e4331 = storage_0_3_[(_e4068 + 17u)];
            let _e4335 = storage_0_3_[(_e277 + 5u)];
            _135_u002e_5_u002e_sink_1 = ((_e4241 * bitcast<f32>(_e4331)) + bitcast<f32>(_e4335));
        }
        let _e4341 = _135_u002e_5_u002e_sink_1;
        storage_0_3_[(_e4068 + 23u)] = bitcast<u32>(_e4341);
        let _e4351 = storage_0_3_[(_e4068 + 18u)];
        let _e4352 = bitcast<f32>(_e4351);
        let _e4357 = storage_0_3_[(_e4068 + 19u)];
        let _e4358 = bitcast<f32>(_e4357);
        let _e4363 = storage_0_3_[(_e4068 + 20u)];
        let _e4364 = bitcast<f32>(_e4363);
        let _e4369 = storage_0_3_[(_e4068 + 21u)];
        let _e4370 = bitcast<f32>(_e4369);
        let _e4375 = storage_0_3_[(_e4068 + 22u)];
        let _e4376 = bitcast<f32>(_e4375);
        let _e4381 = storage_0_3_[(_e4068 + 23u)];
        let _e4382 = bitcast<f32>(_e4381);
        let _e4387 = storage_0_2_[(_e4072 | 5u)];
        let _e4388 = bitcast<f32>(_e4387);
        let _e4393 = storage_0_2_[(_e4072 | 6u)];
        let _e4394 = bitcast<f32>(_e4393);
        let _e4399 = storage_0_2_[(_e4072 | 7u)];
        let _e4400 = bitcast<f32>(_e4399);
        let _e4405 = storage_0_2_[(_e4072 | 8u)];
        let _e4406 = bitcast<f32>(_e4405);
        let _e4423 = ((_e4406 * _e4406) - (((_e4388 * _e4388) + (_e4394 * _e4394)) + (_e4400 * _e4400)));
        let _e4426 = ((((_e4352 * _e4388) + (_e4358 * _e4394)) + (_e4364 * _e4400)) * 2f);
        let _e4430 = (_e4406 * 2f);
        storage_0_2_[(_e4072 | 12u)] = bitcast<u32>(((_e4430 * ((_e4364 * _e4394) - (_e4358 * _e4400))) + ((_e4423 * _e4352) + (_e4426 * _e4388))));
        storage_0_2_[(_e4072 | 13u)] = bitcast<u32>(((_e4430 * ((_e4352 * _e4400) - (_e4364 * _e4388))) + ((_e4423 * _e4358) + (_e4426 * _e4394))));
        storage_0_2_[(_e4072 | 14u)] = bitcast<u32>(((((_e4358 * _e4388) - (_e4352 * _e4394)) * _e4430) + ((_e4423 * _e4364) + (_e4426 * _e4400))));
        let _e4474 = ((((_e4370 * _e4388) + (_e4376 * _e4394)) + (_e4382 * _e4400)) * 2f);
        storage_0_2_[(_e4072 | 9u)] = bitcast<u32>(((_e4430 * ((_e4382 * _e4394) - (_e4376 * _e4400))) + ((_e4423 * _e4370) + (_e4474 * _e4388))));
        storage_0_2_[(_e4072 | 10u)] = bitcast<u32>(((_e4430 * ((_e4370 * _e4400) - (_e4382 * _e4388))) + ((_e4423 * _e4376) + (_e4474 * _e4394))));
        storage_0_2_[(_e4072 | 11u)] = bitcast<u32>(((((_e4376 * _e4388) - (_e4370 * _e4394)) * _e4430) + ((_e4423 * _e4382) + (_e4474 * _e4400))));
        storage_0_2_[(_e4072 | 15u)] = 0u;
        storage_0_2_[(_e4072 | 16u)] = 0u;
        storage_0_2_[(_e4072 | 17u)] = 0u;
        let _e4524 = (_e4061 + 1u);
        if (_e4524 == _e7) {
            break;
        } else {
            slot_u002e_sroa_u002e_0_2 = _e4524;
            continue;
        }
    }
    return;
}
