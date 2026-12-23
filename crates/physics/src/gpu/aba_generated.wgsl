@group(0) @binding(3)
var<storage, read_write> storage_0_3_: array<u32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<u32>;
@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<u32>;
@group(0) @binding(0)
var<storage> storage_0_0_: array<u32>;
@group(0) @binding(4)
var<storage, read_write> storage_0_4_: array<u32>;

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
    var rx_u002e_sroa_u002e_0_u002e_0_1: u32;
    var ry_u002e_sroa_u002e_0_u002e_0_1: u32;
    var rz_u002e_sroa_u002e_0_u002e_0_1: u32;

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
            rz_u002e_sroa_u002e_0_u002e_0_1 = bitcast<u32>((((_e88 * ((_e32 * _e48) - (_e34 * _e42))) + ((_e75 * _e54) + (_e36 * _e84))) + bitcast<f32>(_e108)));
            ry_u002e_sroa_u002e_0_u002e_0_1 = bitcast<u32>((((_e88 * ((_e36 * _e42) - (_e32 * _e54))) + ((_e75 * _e48) + (_e34 * _e84))) + bitcast<f32>(_e96)));
            rx_u002e_sroa_u002e_0_u002e_0_1 = bitcast<u32>((((_e88 * ((_e34 * _e54) - (_e36 * _e48))) + ((_e75 * _e42) + (_e32 * _e84))) + bitcast<f32>(_e80)));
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
            rz_u002e_sroa_u002e_0_u002e_0_1 = 0u;
            ry_u002e_sroa_u002e_0_u002e_0_1 = 0u;
            rx_u002e_sroa_u002e_0_u002e_0_1 = 0u;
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
            rz_u002e_sroa_u002e_0_u002e_0_1 = _e263;
            ry_u002e_sroa_u002e_0_u002e_0_1 = _e258;
            rx_u002e_sroa_u002e_0_u002e_0_1 = _e253;
            ew_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e247);
            ez_u002e_sroa_u002e_0_u002e_0_ = -(bitcast<f32>(_e240));
            ey_u002e_sroa_u002e_0_u002e_0_ = -(bitcast<f32>(_e233));
            ex_u002e_sroa_u002e_0_u002e_0_ = -(bitcast<f32>(_e226));
        }
    }
    let _e272 = rz_u002e_sroa_u002e_0_u002e_0_1;
    let _e274 = ry_u002e_sroa_u002e_0_u002e_0_1;
    let _e276 = rx_u002e_sroa_u002e_0_u002e_0_1;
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
    var c_u002e_sroa_u002e_0_: u32;
    var c_u002e_sroa_u002e_0_u002e_0_: f32;
    var col_u002e_sroa_u002e_0_: u32;
    var d0_u002e_sroa_u002e_0_u002e_0_: f32;
    var d1_u002e_sroa_u002e_0_u002e_0_: f32;
    var d2_u002e_sroa_u002e_0_u002e_0_: f32;
    var d3_u002e_sroa_u002e_0_u002e_0_: f32;
    var drive_damping_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var f0_u002e_sroa_u002e_0_u002e_0_: f32;
    var f0_u002e_sroa_u002e_0_u002e_1_: f32;
    var f1_u002e_sroa_u002e_0_u002e_0_: f32;
    var f1_u002e_sroa_u002e_0_u002e_1_: f32;
    var f2_u002e_sroa_u002e_0_u002e_0_: f32;
    var f2_u002e_sroa_u002e_0_u002e_1_: f32;
    var j0_u002e_sroa_u002e_0_u002e_0_: f32;
    var j1_u002e_sroa_u002e_0_u002e_0_: f32;
    var j2_u002e_sroa_u002e_0_u002e_0_: f32;
    var j3_u002e_sroa_u002e_0_u002e_0_: f32;
    var j4_u002e_sroa_u002e_0_u002e_0_: f32;
    var j5_u002e_sroa_u002e_0_u002e_0_: f32;
    var joint_u002e_sroa_u002e_0_u002e_07_: u32;
    var k1_u002e_sroa_u002e_0_: u32;
    var k_u002e_sroa_u002e_0_: u32;
    var k_u002e_sroa_u002e_0_1: u32;
    var k_u002e_sroa_u002e_0_u002e_066_: u32;
    var k_u002e_sroa_u002e_0_u002e_0_: f32;
    var kind_u002e_sroa_u002e_0_u002e_0_: u32;
    var lane1_u002e_sroa_u002e_0_: u32;
    var le0_u002e_sroa_u002e_0_u002e_0_: f32;
    var le1_u002e_sroa_u002e_0_u002e_0_: f32;
    var le2_u002e_sroa_u002e_0_u002e_0_: f32;
    var lqw_u002e_sroa_u002e_0_u002e_0_: f32;
    var lqx_u002e_sroa_u002e_0_u002e_0_: f32;
    var lqy_u002e_sroa_u002e_0_u002e_0_: f32;
    var lqz_u002e_sroa_u002e_0_u002e_0_: f32;
    var lx_u002e_sroa_u002e_0_u002e_0_: f32;
    var ly_u002e_sroa_u002e_0_u002e_0_: f32;
    var lz_u002e_sroa_u002e_0_u002e_0_: f32;
    var max_force_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var model_u002e_sroa_u002e_0_u002e_0_: u32;
    var n0_u002e_sroa_u002e_0_u002e_0_: f32;
    var n0_u002e_sroa_u002e_0_u002e_1_: f32;
    var n0_u002e_sroa_u002e_0_u002e_2_: f32;
    var n1_u002e_sroa_u002e_0_u002e_0_: f32;
    var n1_u002e_sroa_u002e_0_u002e_1_: f32;
    var n1_u002e_sroa_u002e_0_u002e_2_: f32;
    var n2_u002e_sroa_u002e_0_u002e_0_: f32;
    var n2_u002e_sroa_u002e_0_u002e_1_: f32;
    var n2_u002e_sroa_u002e_0_u002e_2_: f32;
    var nw_u002e_sroa_u002e_0_u002e_0_: u32;
    var nx_u002e_sroa_u002e_0_u002e_0_: u32;
    var ny_u002e_sroa_u002e_0_u002e_0_: u32;
    var nz_u002e_sroa_u002e_0_u002e_0_: u32;
    var out_u002e_109_: f32;
    var out_u002e_161_: f32;
    var out_u002e_162_: f32;
    var out_u002e_163_: f32;
    var out_u002e_164_: f32;
    var out_u002e_165_: f32;
    var out_u002e_166_: f32;
    var out_u002e_219_: f32;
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
    var r_u002e_sroa_u002e_0_u002e_017_: u32;
    var row_u002e_sroa_u002e_0_: u32;
    var rw_u002e_sroa_u002e_0_u002e_0_: f32;
    var rw_u002e_sroa_u002e_0_u002e_1_: f32;
    var rx_u002e_sroa_u002e_0_u002e_0_: f32;
    var rx_u002e_sroa_u002e_0_u002e_1_: f32;
    var ry_u002e_sroa_u002e_0_u002e_0_: f32;
    var ry_u002e_sroa_u002e_0_u002e_1_: f32;
    var rz_u002e_sroa_u002e_0_u002e_0_: f32;
    var rz_u002e_sroa_u002e_0_u002e_1_: f32;
    var slot_u002e_sroa_u002e_0_: u32;
    var slot_u002e_sroa_u002e_0_1: u32;
    var slot_u002e_sroa_u002e_0_2: u32;
    var slot_u002e_sroa_u002e_0_3: u32;
    var slot_u002e_sroa_u002e_0_u002e_092_: u32;
    var sroa_u002e_0_: u32;
    var sroa_u002e_0_1: u32;
    var sroa_u002e_0_u002e_079_: u32;
    var sroa_u002e_0_u002e_08_: u32;
    var step_u002e_sroa_u002e_0_: u32;
    var stiffness_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var sum7_u002e_sroa_u002e_0_: f32;
    var sum_u002e_sroa_u002e_0_: f32;
    var sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var target_pos_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var target_u002e_sroa_u002e_0_: u32;
    var tau_u002e_sroa_u002e_0_u002e_0_: f32;
    var tvel_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var tx_u002e_sroa_u002e_0_u002e_0_: f32;
    var tx_u002e_sroa_u002e_0_u002e_2_: f32;
    var ty_u002e_sroa_u002e_0_u002e_0_: f32;
    var ty_u002e_sroa_u002e_0_u002e_2_: f32;
    var tz_u002e_sroa_u002e_0_u002e_0_: f32;
    var tz_u002e_sroa_u002e_0_u002e_2_: f32;
    var u002e_sink: u32;
    var u002e_sink860_: u32;
    var unnamed: bool;
    var value_u002e_sroa_u002e_0_u002e_0_: f32;
    var value_u002e_sroa_u002e_0_u002e_0_1: f32;
    var value_u002e_sroa_u002e_0_u002e_0_2: f32;
    var weight_u002e_sroa_u002e_0_u002e_1_: f32;
    var wr0_u002e_sroa_u002e_0_: f32;
    var wr1_u002e_sroa_u002e_0_: f32;
    var wr2_u002e_sroa_u002e_0_: f32;
    var wr3_u002e_sroa_u002e_0_: f32;
    var wr4_u002e_sroa_u002e_0_: f32;
    var wr5_u002e_sroa_u002e_0_: f32;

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
        let _e31 = (_e29 * 73u);
        let _e36 = storage_0_1_[(_e31 + 1u)];
        if (_e36 == 1u) {
            let _e40 = (_e29 * 38u);
            let _e45 = storage_0_2_[(_e40 + 30u)];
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
                let _e141 = storage_0_2_[(_e40 + 26u)];
                let _e142 = bitcast<f32>(_e141);
                let _e147 = storage_0_2_[(_e40 + 27u)];
                let _e148 = bitcast<f32>(_e147);
                let _e153 = storage_0_2_[(_e40 + 28u)];
                let _e154 = bitcast<f32>(_e153);
                let _e159 = storage_0_2_[(_e40 + 29u)];
                let _e160 = bitcast<f32>(_e159);
                let _e196 = (atan2(((_e118 * ((_e135 * _e160) + (((_e131 * _e148) + (_e136 * _e154)) - (_e133 * _e142)))) + ((_e120 * ((_e135 * _e142) + (((_e136 * _e148) - (_e131 * _e154)) + (_e133 * _e160)))) + (_e122 * (((_e133 * _e154) + ((_e136 * _e142) + (_e131 * _e160))) - (_e135 * _e148))))), ((((_e136 * _e160) - (_e131 * _e142)) - (_e133 * _e148)) - (_e135 * _e154))) * 2f);
                if !((abs(_e196) <= 1e30f)) {
                } else {
                    if (((_e118 * _e118) + ((_e120 * _e120) + (_e122 * _e122))) > 0f) {
                        storage_0_2_[(_e40 + 18u)] = 1u;
                        storage_0_2_[(_e40 + 19u)] = 1u;
                        storage_0_2_[(_e40 + 20u)] = bitcast<u32>(_e196);
                        storage_0_2_[(_e40 + 21u)] = 0u;
                        let _e234 = storage_0_1_[(_e31 + 65u)];
                        storage_0_2_[(_e40 + 22u)] = _e234;
                        let _e243 = storage_0_1_[(_e31 + 66u)];
                        storage_0_2_[(_e40 + 23u)] = _e243;
                        let _e252 = storage_0_1_[(_e31 + 67u)];
                        storage_0_2_[(_e40 + 24u)] = _e252;
                        u002e_sink860_ = 25u;
                        let _e258 = u002e_sink860_;
                        storage_0_2_[(_e40 + _e258)] = 0u;
                    }
                }
            } else {
                u002e_sink860_ = 18u;
                let _e266 = u002e_sink860_;
                storage_0_2_[(_e40 + _e266)] = 0u;
            }
        }
        let _e272 = (_e29 + 1u);
        if (_e272 == _e7) {
            sroa_u002e_0_u002e_079_ = 0u;
            break;
        } else {
            sroa_u002e_0_ = _e272;
            continue;
        }
    }
    loop {
        let _e278 = sroa_u002e_0_u002e_079_;
        let _e280 = (_e278 * 73u);
        let _e282 = (_e278 * 38u);
        let _e287 = storage_0_1_[(_e280 + 1u)];
        if (_e287 == 1u) {
            let _e292 = storage_0_1_[_e280];
            if (_e292 == 4294967295u) {
            } else {
                let _e296 = (_e292 * 38u);
                let _e301 = storage_0_1_[(_e280 + 2u)];
                let _e307 = storage_0_1_[(_e280 + 3u)];
                let _e313 = storage_0_1_[(_e280 + 4u)];
                let _e319 = storage_0_2_[(_e296 + 5u)];
                let _e320 = bitcast<f32>(_e319);
                let _e325 = storage_0_2_[(_e296 + 6u)];
                let _e326 = bitcast<f32>(_e325);
                let _e331 = storage_0_2_[(_e296 + 7u)];
                let _e332 = bitcast<f32>(_e331);
                let _e337 = storage_0_2_[(_e296 + 8u)];
                let _e338 = bitcast<f32>(_e337);
                let _e343 = storage_0_2_[(_e282 + 5u)];
                let _e344 = bitcast<f32>(_e343);
                let _e349 = storage_0_2_[(_e282 + 6u)];
                let _e350 = bitcast<f32>(_e349);
                let _e355 = storage_0_2_[(_e282 + 7u)];
                let _e356 = bitcast<f32>(_e355);
                let _e361 = storage_0_2_[(_e282 + 8u)];
                let _e362 = bitcast<f32>(_e361);
                let _e398 = (atan2((((((_e326 * _e344) + ((_e338 * _e356) - (_e320 * _e350))) - (_e332 * _e362)) * bitcast<f32>(_e313)) + ((((((_e338 * _e350) + (_e320 * _e356)) - (_e326 * _e362)) - (_e332 * _e344)) * bitcast<f32>(_e307)) + (((_e332 * _e350) + (((_e338 * _e344) - (_e320 * _e362)) - (_e326 * _e356))) * bitcast<f32>(_e301)))), ((_e332 * _e356) + ((_e326 * _e350) + ((_e320 * _e344) + (_e338 * _e362))))) * 2f);
                let _e411 = storage_0_1_[(_e280 + 21u)];
                let _e416 = storage_0_2_[_e282];
                let _e417 = bitcast<f32>(_e416);
                let _e418 = (((_e398 - (floor(((_e398 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - bitcast<f32>(_e411)) - _e417);
                storage_0_2_[_e282] = bitcast<u32>(((_e418 - (floor(((_e418 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) + _e417));
            }
        }
        let _e432 = (_e278 + 1u);
        if (_e432 == _e7) {
            break;
        } else {
            sroa_u002e_0_u002e_079_ = _e432;
            continue;
        }
    }
    let _e437 = (_e11 + (_e7 * 92u));
    let _e439 = (_e11 + 18u);
    slot_u002e_sroa_u002e_0_ = 0u;
    loop {
        let _e453 = slot_u002e_sroa_u002e_0_;
        let _e457 = storage_0_0_[(_e453 + _e15)];
        let _e460 = ((_e457 * 92u) + _e11);
        let _e462 = (_e457 * 73u);
        let _e464 = (_e457 * 38u);
        _RNvNtCs_14ornis_gpu_avbd3aba9store_xup(_e460, _e462, _e464);
        _RNvNtCs_14ornis_gpu_avbd3aba14store_subspace(_e460, _e462);
        let _e467 = storage_0_1_[_e462];
        let _e469 = (_e467 != 4294967295u);
        _RNvNtCs_14ornis_gpu_avbd3aba18apply_motion_store(_e460, select(0u, ((_e467 * 92u) + _e439), _e469), select(0u, 1u, _e469), _e437);
        let _e482 = storage_0_1_[(_e462 + 1u)];
        let _e487 = storage_0_2_[(_e464 | 1u)];
        let _e488 = bitcast<f32>(_e487);
        if (_e482 == 2u) {
            let _e495 = storage_0_2_[(_e464 + 5u)];
            let _e496 = bitcast<f32>(_e495);
            let _e501 = storage_0_2_[(_e464 + 6u)];
            let _e502 = bitcast<f32>(_e501);
            let _e507 = storage_0_2_[(_e464 + 7u)];
            let _e508 = bitcast<f32>(_e507);
            let _e513 = storage_0_2_[(_e464 + 8u)];
            let _e514 = bitcast<f32>(_e513);
            let _e519 = storage_0_2_[(_e464 + 12u)];
            let _e520 = bitcast<f32>(_e519);
            let _e525 = storage_0_2_[(_e464 + 13u)];
            let _e526 = bitcast<f32>(_e525);
            let _e531 = storage_0_2_[(_e464 + 14u)];
            let _e532 = bitcast<f32>(_e531);
            let _e537 = storage_0_2_[(_e464 + 9u)];
            let _e538 = bitcast<f32>(_e537);
            let _e543 = storage_0_2_[(_e464 + 10u)];
            let _e544 = bitcast<f32>(_e543);
            let _e549 = storage_0_2_[(_e464 + 11u)];
            let _e550 = bitcast<f32>(_e549);
            let _e551 = (_e496 + _e496);
            let _e552 = (_e502 + _e502);
            let _e553 = (_e508 + _e508);
            let _e554 = (_e551 * _e496);
            let _e555 = (_e552 * _e496);
            let _e556 = (_e553 * _e496);
            let _e557 = (_e552 * _e502);
            let _e558 = (_e553 * _e502);
            let _e559 = (_e553 * _e508);
            let _e560 = (_e551 * _e514);
            let _e561 = (_e552 * _e514);
            let _e562 = (_e553 * _e514);
            let _e565 = (1f - (_e557 + _e559));
            let _e566 = (_e555 + _e562);
            let _e567 = (_e556 - _e561);
            let _e568 = (_e555 - _e562);
            let _e571 = (1f - (_e554 + _e559));
            let _e572 = (_e558 + _e560);
            let _e573 = (_e556 + _e561);
            let _e574 = (_e558 - _e560);
            let _e577 = (1f - (_e554 + _e557));
            storage_0_3_[(_e460 + 18u)] = bitcast<u32>(((_e567 * _e532) + ((_e566 * _e526) + (_e565 * _e520))));
            storage_0_3_[(_e460 + 19u)] = bitcast<u32>(((_e572 * _e532) + ((_e568 * _e520) + (_e571 * _e526))));
            storage_0_3_[(_e460 + 20u)] = bitcast<u32>((((_e573 * _e520) + (_e574 * _e526)) + (_e577 * _e532)));
            storage_0_3_[(_e460 + 21u)] = bitcast<u32>((((_e565 * _e538) + (_e566 * _e544)) + (_e567 * _e550)));
            storage_0_3_[(_e460 + 22u)] = bitcast<u32>((((_e568 * _e538) + (_e571 * _e544)) + (_e572 * _e550)));
            _135_u002e_5_u002e_sink = (((_e573 * _e538) + (_e574 * _e544)) + (_e577 * _e550));
        } else {
            let _e640 = storage_0_3_[(_e460 + 12u)];
            let _e644 = storage_0_3_[_e437];
            storage_0_3_[(_e460 + 18u)] = bitcast<u32>(((_e488 * bitcast<f32>(_e640)) + bitcast<f32>(_e644)));
            let _e655 = storage_0_3_[(_e460 + 13u)];
            let _e659 = storage_0_3_[(_e437 + 1u)];
            storage_0_3_[(_e460 + 19u)] = bitcast<u32>(((_e488 * bitcast<f32>(_e655)) + bitcast<f32>(_e659)));
            let _e672 = storage_0_3_[(_e460 + 14u)];
            let _e676 = storage_0_3_[(_e437 + 2u)];
            storage_0_3_[(_e460 + 20u)] = bitcast<u32>(((_e488 * bitcast<f32>(_e672)) + bitcast<f32>(_e676)));
            let _e689 = storage_0_3_[(_e460 + 15u)];
            let _e693 = storage_0_3_[(_e437 + 3u)];
            storage_0_3_[(_e460 + 21u)] = bitcast<u32>(((_e488 * bitcast<f32>(_e689)) + bitcast<f32>(_e693)));
            let _e706 = storage_0_3_[(_e460 + 16u)];
            let _e710 = storage_0_3_[(_e437 + 4u)];
            storage_0_3_[(_e460 + 22u)] = bitcast<u32>(((_e488 * bitcast<f32>(_e706)) + bitcast<f32>(_e710)));
            let _e723 = storage_0_3_[(_e460 + 17u)];
            let _e727 = storage_0_3_[(_e437 + 5u)];
            _135_u002e_5_u002e_sink = ((_e488 * bitcast<f32>(_e723)) + bitcast<f32>(_e727));
        }
        let _e733 = _135_u002e_5_u002e_sink;
        storage_0_3_[(_e460 + 23u)] = bitcast<u32>(_e733);
        let _e743 = storage_0_3_[(_e460 + 18u)];
        let _e744 = bitcast<f32>(_e743);
        let _e749 = storage_0_3_[(_e460 + 19u)];
        let _e750 = bitcast<f32>(_e749);
        let _e755 = storage_0_3_[(_e460 + 20u)];
        let _e756 = bitcast<f32>(_e755);
        let _e761 = storage_0_3_[(_e460 + 21u)];
        let _e762 = bitcast<f32>(_e761);
        let _e767 = storage_0_3_[(_e460 + 22u)];
        let _e768 = bitcast<f32>(_e767);
        let _e773 = storage_0_3_[(_e460 + 23u)];
        let _e774 = bitcast<f32>(_e773);
        if (_e482 == 1u) {
            let _e781 = storage_0_3_[(_e460 + 12u)];
            let _e788 = storage_0_3_[(_e460 + 13u)];
            let _e795 = storage_0_3_[(_e460 + 14u)];
            let _e802 = storage_0_3_[(_e460 + 15u)];
            let _e809 = storage_0_3_[(_e460 + 16u)];
            let _e816 = storage_0_3_[(_e460 + 17u)];
            j0_u002e_sroa_u002e_0_u002e_0_ = (_e488 * bitcast<f32>(_e781));
            j1_u002e_sroa_u002e_0_u002e_0_ = (_e488 * bitcast<f32>(_e788));
            j2_u002e_sroa_u002e_0_u002e_0_ = (_e488 * bitcast<f32>(_e795));
            j3_u002e_sroa_u002e_0_u002e_0_ = (_e488 * bitcast<f32>(_e802));
            j4_u002e_sroa_u002e_0_u002e_0_ = (_e488 * bitcast<f32>(_e809));
            j5_u002e_sroa_u002e_0_u002e_0_ = (_e488 * bitcast<f32>(_e816));
        } else {
            j0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            j1_u002e_sroa_u002e_0_u002e_0_ = 0f;
            j2_u002e_sroa_u002e_0_u002e_0_ = 0f;
            j3_u002e_sroa_u002e_0_u002e_0_ = 0f;
            j4_u002e_sroa_u002e_0_u002e_0_ = 0f;
            j5_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e838 = j0_u002e_sroa_u002e_0_u002e_0_;
        let _e840 = j1_u002e_sroa_u002e_0_u002e_0_;
        let _e842 = j2_u002e_sroa_u002e_0_u002e_0_;
        let _e844 = j3_u002e_sroa_u002e_0_u002e_0_;
        let _e846 = j4_u002e_sroa_u002e_0_u002e_0_;
        let _e848 = j5_u002e_sroa_u002e_0_u002e_0_;
        storage_0_3_[(_e460 + 24u)] = bitcast<u32>(((_e842 * _e750) - (_e840 * _e756)));
        storage_0_3_[(_e460 + 25u)] = bitcast<u32>(((_e838 * _e756) - (_e842 * _e744)));
        storage_0_3_[(_e460 + 26u)] = bitcast<u32>(((_e840 * _e744) - (_e838 * _e750)));
        storage_0_3_[(_e460 + 27u)] = bitcast<u32>((((_e842 * _e768) - (_e840 * _e774)) + ((_e848 * _e750) - (_e846 * _e756))));
        storage_0_3_[(_e460 + 28u)] = bitcast<u32>((((_e838 * _e774) - (_e842 * _e762)) + ((_e844 * _e756) - (_e848 * _e744))));
        storage_0_3_[(_e460 + 29u)] = bitcast<u32>((((_e840 * _e762) - (_e838 * _e768)) + ((_e846 * _e744) - (_e844 * _e750))));
        let _e913 = storage_0_1_[(_e462 + 27u)];
        let _e918 = storage_0_1_[(_e462 + 29u)];
        let _e923 = storage_0_1_[(_e462 + 30u)];
        let _e928 = storage_0_1_[(_e462 + 31u)];
        let _e933 = storage_0_2_[(_e464 + 5u)];
        let _e938 = storage_0_2_[(_e464 + 6u)];
        let _e943 = storage_0_2_[(_e464 + 7u)];
        let _e948 = storage_0_2_[(_e464 + 8u)];
        let _e952 = storage_0_0_[7u];
        let _e957 = storage_0_2_[(_e464 + 15u)];
        let _e962 = storage_0_2_[(_e464 + 32u)];
        let _e967 = storage_0_2_[(_e464 + 16u)];
        let _e972 = storage_0_2_[(_e464 + 33u)];
        let _e977 = storage_0_2_[(_e464 + 17u)];
        let _e982 = storage_0_2_[(_e464 + 34u)];
        let _e986 = storage_0_0_[4u];
        let _e990 = storage_0_0_[5u];
        let _e994 = storage_0_0_[6u];
        let _e999 = storage_0_2_[(_e464 + 35u)];
        let _e1004 = storage_0_2_[(_e464 + 36u)];
        let _e1009 = storage_0_2_[(_e464 + 37u)];
        let _e1011 = (_e460 + 30u);
        r_u002e_sroa_u002e_0_u002e_017_ = 0u;
        loop {
            let _e1015 = r_u002e_sroa_u002e_0_u002e_017_;
            let _e1018 = ((_e1015 * 6u) + _e1011);
            storage_0_3_[_e1018] = 0u;
            storage_0_3_[(_e1018 + 1u)] = 0u;
            storage_0_3_[(_e1018 + 2u)] = 0u;
            storage_0_3_[(_e1018 + 3u)] = 0u;
            storage_0_3_[(_e1018 + 4u)] = 0u;
            storage_0_3_[(_e1018 + 5u)] = 0u;
            let _e1048 = (_e1015 + 1u);
            if (_e1048 == 6u) {
                break;
            } else {
                r_u002e_sroa_u002e_0_u002e_017_ = _e1048;
                continue;
            }
        }
        let _e1052 = bitcast<f32>(_e913);
        let _e1056 = (_e744 * bitcast<f32>(_e918));
        let _e1057 = (_e750 * bitcast<f32>(_e923));
        let _e1058 = (_e756 * bitcast<f32>(_e928));
        let _e1059 = (_e762 * _e1052);
        let _e1060 = (_e768 * _e1052);
        let _e1061 = (_e774 * _e1052);
        let _e1092 = bitcast<f32>(_e933);
        let _e1093 = bitcast<f32>(_e938);
        let _e1094 = bitcast<f32>(_e943);
        let _e1095 = bitcast<f32>(_e948);
        let _e1096 = (_e1092 + _e1092);
        let _e1097 = (_e1093 + _e1093);
        let _e1098 = (_e1094 + _e1094);
        let _e1099 = (_e1096 * _e1092);
        let _e1100 = (_e1097 * _e1092);
        let _e1101 = (_e1098 * _e1092);
        let _e1102 = (_e1097 * _e1093);
        let _e1103 = (_e1098 * _e1093);
        let _e1104 = (_e1098 * _e1094);
        let _e1105 = (_e1096 * _e1095);
        let _e1106 = (_e1097 * _e1095);
        let _e1107 = (_e1098 * _e1095);
        let _e1110 = (1f - (_e1102 + _e1104));
        let _e1111 = (_e1100 + _e1107);
        let _e1112 = (_e1101 - _e1106);
        let _e1113 = (_e1100 - _e1107);
        let _e1116 = (1f - (_e1099 + _e1104));
        let _e1117 = (_e1103 + _e1105);
        let _e1118 = (_e1101 + _e1106);
        let _e1119 = (_e1103 - _e1105);
        let _e1122 = (1f - (_e1099 + _e1102));
        let _e1125 = (1f / bitcast<f32>(_e952));
        let _e1129 = ((_e1125 * bitcast<f32>(_e962)) + bitcast<f32>(_e957));
        let _e1133 = ((_e1125 * bitcast<f32>(_e972)) + bitcast<f32>(_e967));
        let _e1137 = ((_e1125 * bitcast<f32>(_e982)) + bitcast<f32>(_e977));
        let _e1144 = ((_e1052 * bitcast<f32>(_e986)) + (_e1125 * bitcast<f32>(_e999)));
        let _e1148 = ((_e1052 * bitcast<f32>(_e990)) + (_e1125 * bitcast<f32>(_e1004)));
        let _e1152 = ((_e1052 * bitcast<f32>(_e994)) + (_e1125 * bitcast<f32>(_e1009)));
        storage_0_3_[_e1011] = _e918;
        storage_0_3_[(_e460 + 37u)] = _e923;
        storage_0_3_[(_e460 + 44u)] = _e928;
        storage_0_3_[(_e460 + 51u)] = _e913;
        storage_0_3_[(_e460 + 58u)] = _e913;
        storage_0_3_[(_e460 + 65u)] = _e913;
        storage_0_3_[(_e460 + 66u)] = bitcast<u32>(((((_e1061 * _e768) - (_e1060 * _e774)) + ((_e1058 * _e750) - (_e1057 * _e756))) - (((_e1110 * _e1129) + (_e1111 * _e1133)) + (_e1112 * _e1137))));
        storage_0_3_[(_e460 + 67u)] = bitcast<u32>(((((_e1059 * _e774) - (_e1061 * _e762)) + ((_e1056 * _e756) - (_e1058 * _e744))) - (((_e1113 * _e1129) + (_e1116 * _e1133)) + (_e1117 * _e1137))));
        storage_0_3_[(_e460 + 68u)] = bitcast<u32>(((((_e1060 * _e762) - (_e1059 * _e768)) + ((_e1057 * _e744) - (_e1056 * _e750))) - (((_e1118 * _e1129) + (_e1119 * _e1133)) + (_e1122 * _e1137))));
        storage_0_3_[(_e460 + 69u)] = bitcast<u32>((((_e1061 * _e750) - (_e1060 * _e756)) - (((_e1110 * _e1144) + (_e1111 * _e1148)) + (_e1112 * _e1152))));
        storage_0_3_[(_e460 + 70u)] = bitcast<u32>((((_e1059 * _e756) - (_e1061 * _e744)) - (((_e1113 * _e1144) + (_e1116 * _e1148)) + (_e1117 * _e1152))));
        storage_0_3_[(_e460 + 71u)] = bitcast<u32>((((_e1060 * _e744) - (_e1059 * _e750)) - (((_e1118 * _e1144) + (_e1119 * _e1148)) + (_e1122 * _e1152))));
        let _e1242 = (_e453 + 1u);
        if (_e1242 == _e7) {
            break;
        } else {
            slot_u002e_sroa_u002e_0_ = _e1242;
            continue;
        }
    }
    let _e1247 = (_e20 > 0f);
    let _e1249 = (_e437 + 6u);
    let _e1251 = (_e437 + 9u);
    let _e1253 = (_e437 + 10u);
    let _e1255 = (_e437 + 11u);
    let _e1257 = (_e437 + 7u);
    let _e1259 = (_e437 + 8u);
    slot_u002e_sroa_u002e_0_1 = 0u;
    loop {
        let _e1263 = slot_u002e_sroa_u002e_0_1;
        let _e1269 = storage_0_0_[((_e15 + _e7) + (_e1263 ^ 4294967295u))];
        let _e1272 = ((_e1269 * 92u) + _e11);
        let _e1274 = (_e1269 * 73u);
        let _e1276 = (_e1269 * 38u);
        let _e1281 = storage_0_1_[(_e1274 + 1u)];
        if (_e1281 == 1u) {
            let _e1285 = (_e1272 + 30u);
            let _e1287 = (_e1272 + 12u);
            let _e1289 = (_e1272 + 72u);
            let _e1291 = (_e1272 + 13u);
            let _e1293 = (_e1272 + 14u);
            let _e1295 = (_e1272 + 15u);
            let _e1297 = (_e1272 + 16u);
            let _e1299 = (_e1272 + 17u);
            r_u002e_sroa_u002e_0_1 = 0u;
            loop {
                let _e1303 = r_u002e_sroa_u002e_0_1;
                let _e1306 = ((_e1303 * 6u) + _e1285);
                let _e1309 = storage_0_3_[_e1306];
                let _e1313 = storage_0_3_[_e1287];
                let _e1322 = storage_0_3_[(_e1306 + 1u)];
                let _e1326 = storage_0_3_[_e1291];
                let _e1334 = storage_0_3_[(_e1306 + 2u)];
                let _e1338 = storage_0_3_[_e1293];
                let _e1346 = storage_0_3_[(_e1306 + 3u)];
                let _e1350 = storage_0_3_[_e1295];
                let _e1358 = storage_0_3_[(_e1306 + 4u)];
                let _e1362 = storage_0_3_[_e1297];
                let _e1370 = storage_0_3_[(_e1306 + 5u)];
                let _e1374 = storage_0_3_[_e1299];
                storage_0_3_[(_e1303 + _e1289)] = bitcast<u32>((((((((bitcast<f32>(_e1309) * bitcast<f32>(_e1313)) + 0f) + (bitcast<f32>(_e1322) * bitcast<f32>(_e1326))) + (bitcast<f32>(_e1334) * bitcast<f32>(_e1338))) + (bitcast<f32>(_e1346) * bitcast<f32>(_e1350))) + (bitcast<f32>(_e1358) * bitcast<f32>(_e1362))) + (bitcast<f32>(_e1370) * bitcast<f32>(_e1374))));
                let _e1383 = (_e1303 + 1u);
                if (_e1383 == 6u) {
                    break;
                } else {
                    r_u002e_sroa_u002e_0_1 = _e1383;
                    continue;
                }
            }
            let _e1389 = storage_0_3_[_e1287];
            let _e1393 = storage_0_3_[_e1289];
            let _e1400 = storage_0_3_[_e1291];
            let _e1406 = storage_0_3_[(_e1272 + 73u)];
            let _e1412 = storage_0_3_[_e1293];
            let _e1418 = storage_0_3_[(_e1272 + 74u)];
            let _e1424 = storage_0_3_[_e1295];
            let _e1430 = storage_0_3_[(_e1272 + 75u)];
            let _e1436 = storage_0_3_[_e1297];
            let _e1442 = storage_0_3_[(_e1272 + 76u)];
            let _e1448 = storage_0_3_[_e1299];
            let _e1454 = storage_0_3_[(_e1272 + 77u)];
            let _e1457 = (((((((bitcast<f32>(_e1389) * bitcast<f32>(_e1393)) + 0f) + (bitcast<f32>(_e1400) * bitcast<f32>(_e1406))) + (bitcast<f32>(_e1412) * bitcast<f32>(_e1418))) + (bitcast<f32>(_e1424) * bitcast<f32>(_e1430))) + (bitcast<f32>(_e1436) * bitcast<f32>(_e1442))) + (bitcast<f32>(_e1448) * bitcast<f32>(_e1454)));
            let _e1461 = select(0.000000000001f, _e1457, (_e1457 > 0.000000000001f));
            let _e1464 = storage_0_2_[_e1276];
            let _e1465 = bitcast<f32>(_e1464);
            let _e1470 = storage_0_2_[(_e1276 | 1u)];
            let _e1471 = bitcast<f32>(_e1470);
            let _e1476 = storage_0_1_[(_e1274 + 22u)];
            let _e1482 = storage_0_1_[(_e1274 + 23u)];
            let _e1498 = ((_e1471 * -(bitcast<f32>(_e1476))) - ((1f - (2f / (exp(((_e1471 / 0.02f) * 2f)) + 1f))) * bitcast<f32>(_e1482)));
            let _e1503 = storage_0_2_[(_e1276 + 18u)];
            if (_e1503 == 0u) {
                let _e1510 = storage_0_1_[(_e1274 + 36u)];
                if (_e1510 == 0u) {
                    tau_u002e_sroa_u002e_0_u002e_0_ = _e1498;
                } else {
                    let _e1518 = storage_0_1_[(_e1274 + 37u)];
                    let _e1523 = storage_0_1_[(_e1274 + 38u)];
                    let _e1528 = storage_0_1_[(_e1274 + 39u)];
                    let _e1533 = storage_0_1_[(_e1274 + 40u)];
                    let _e1538 = storage_0_1_[(_e1274 + 41u)];
                    let _e1543 = storage_0_1_[(_e1274 + 42u)];
                    let _e1548 = storage_0_1_[(_e1274 + 43u)];
                    model_u002e_sroa_u002e_0_u002e_0_ = _e1548;
                    max_force_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1543;
                    drive_damping_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1538;
                    stiffness_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1533;
                    tvel_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1528;
                    target_pos_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1523;
                    kind_u002e_sroa_u002e_0_u002e_0_ = _e1518;
                    let _e1557 = model_u002e_sroa_u002e_0_u002e_0_;
                    let _e1559 = max_force_u002e_sroa_u002e_0_u002e_0_u002e_in;
                    let _e1561 = drive_damping_u002e_sroa_u002e_0_u002e_0_u002e_in;
                    let _e1563 = stiffness_u002e_sroa_u002e_0_u002e_0_u002e_in;
                    let _e1565 = tvel_u002e_sroa_u002e_0_u002e_0_u002e_in;
                    let _e1567 = target_pos_u002e_sroa_u002e_0_u002e_0_u002e_in;
                    let _e1569 = kind_u002e_sroa_u002e_0_u002e_0_;
                    let _e1570 = bitcast<f32>(_e1565);
                    let _e1571 = bitcast<f32>(_e1563);
                    let _e1572 = bitcast<f32>(_e1561);
                    let _e1573 = bitcast<f32>(_e1559);
                    let _e1575 = (1f / _e1461);
                    if (_e1569 == 0u) {
                        if _e1247 {
                            if ((_e1575 > 0f) & (_e1573 > 0f)) {
                                let _e1584 = ((_e1570 - _e1471) / _e1575);
                                let _e1586 = (_e20 * -(_e1573));
                                let _e1587 = (_e20 * _e1573);
                                let _e1589 = select(_e1584, _e1586, (_e1584 < _e1586));
                                tau_u002e_sroa_u002e_0_u002e_0_ = (_e1498 + (select(_e1589, _e1587, (_e1589 > _e1587)) / _e20));
                            } else {
                                tau_u002e_sroa_u002e_0_u002e_0_ = _e1498;
                            }
                        } else {
                            tau_u002e_sroa_u002e_0_u002e_0_ = _e1498;
                        }
                    } else {
                        if (_e1557 == 0u) {
                            if (_e1575 > 0f) {
                                let _e1605 = (1f / _e1575);
                                c_u002e_sroa_u002e_0_u002e_0_ = (_e1605 * _e1572);
                                k_u002e_sroa_u002e_0_u002e_0_ = (_e1605 * _e1571);
                            } else {
                                c_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                k_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        } else {
                            c_u002e_sroa_u002e_0_u002e_0_ = _e1572;
                            k_u002e_sroa_u002e_0_u002e_0_ = _e1571;
                        }
                        let _e1617 = c_u002e_sroa_u002e_0_u002e_0_;
                        let _e1619 = k_u002e_sroa_u002e_0_u002e_0_;
                        let _e1622 = (((_e1570 - _e1471) * _e1617) + ((bitcast<f32>(_e1567) - _e1465) * _e1619));
                        let _e1623 = -(_e1573);
                        let _e1625 = select(_e1622, _e1623, (_e1622 < _e1623));
                        tau_u002e_sroa_u002e_0_u002e_0_ = (_e1498 + select(_e1625, _e1573, (_e1625 > _e1573)));
                    }
                }
            } else {
                let _e1634 = storage_0_2_[(_e1276 + 19u)];
                let _e1639 = storage_0_2_[(_e1276 + 20u)];
                let _e1644 = storage_0_2_[(_e1276 + 21u)];
                let _e1649 = storage_0_2_[(_e1276 + 22u)];
                let _e1654 = storage_0_2_[(_e1276 + 23u)];
                let _e1659 = storage_0_2_[(_e1276 + 24u)];
                let _e1664 = storage_0_2_[(_e1276 + 25u)];
                model_u002e_sroa_u002e_0_u002e_0_ = _e1664;
                max_force_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1659;
                drive_damping_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1654;
                stiffness_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1649;
                tvel_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1644;
                target_pos_u002e_sroa_u002e_0_u002e_0_u002e_in = _e1639;
                kind_u002e_sroa_u002e_0_u002e_0_ = _e1634;
                let _e1673 = model_u002e_sroa_u002e_0_u002e_0_;
                let _e1675 = max_force_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1677 = drive_damping_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1679 = stiffness_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1681 = tvel_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1683 = target_pos_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e1685 = kind_u002e_sroa_u002e_0_u002e_0_;
                let _e1686 = bitcast<f32>(_e1681);
                let _e1687 = bitcast<f32>(_e1679);
                let _e1688 = bitcast<f32>(_e1677);
                let _e1689 = bitcast<f32>(_e1675);
                let _e1691 = (1f / _e1461);
                if (_e1685 == 0u) {
                    if _e1247 {
                        if ((_e1691 > 0f) & (_e1689 > 0f)) {
                            let _e1700 = ((_e1686 - _e1471) / _e1691);
                            let _e1702 = (_e20 * -(_e1689));
                            let _e1703 = (_e20 * _e1689);
                            let _e1705 = select(_e1700, _e1702, (_e1700 < _e1702));
                            tau_u002e_sroa_u002e_0_u002e_0_ = (_e1498 + (select(_e1705, _e1703, (_e1705 > _e1703)) / _e20));
                        } else {
                            tau_u002e_sroa_u002e_0_u002e_0_ = _e1498;
                        }
                    } else {
                        tau_u002e_sroa_u002e_0_u002e_0_ = _e1498;
                    }
                } else {
                    if (_e1673 == 0u) {
                        if (_e1691 > 0f) {
                            let _e1721 = (1f / _e1691);
                            c_u002e_sroa_u002e_0_u002e_0_ = (_e1721 * _e1688);
                            k_u002e_sroa_u002e_0_u002e_0_ = (_e1721 * _e1687);
                        } else {
                            c_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            k_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        }
                    } else {
                        c_u002e_sroa_u002e_0_u002e_0_ = _e1688;
                        k_u002e_sroa_u002e_0_u002e_0_ = _e1687;
                    }
                    let _e1733 = c_u002e_sroa_u002e_0_u002e_0_;
                    let _e1735 = k_u002e_sroa_u002e_0_u002e_0_;
                    let _e1738 = (((_e1686 - _e1471) * _e1733) + ((bitcast<f32>(_e1683) - _e1465) * _e1735));
                    let _e1739 = -(_e1689);
                    let _e1741 = select(_e1738, _e1739, (_e1738 < _e1739));
                    tau_u002e_sroa_u002e_0_u002e_0_ = (_e1498 + select(_e1741, _e1689, (_e1741 > _e1689)));
                }
            }
            let _e1747 = tau_u002e_sroa_u002e_0_u002e_0_;
            let _e1749 = (_e1272 + 66u);
            let _e1752 = storage_0_3_[_e1287];
            let _e1755 = storage_0_3_[_e1749];
            let _e1758 = storage_0_3_[_e1291];
            let _e1763 = storage_0_3_[(_e1272 + 67u)];
            let _e1766 = storage_0_3_[_e1293];
            let _e1771 = storage_0_3_[(_e1272 + 68u)];
            let _e1774 = storage_0_3_[_e1295];
            let _e1779 = storage_0_3_[(_e1272 + 69u)];
            let _e1782 = storage_0_3_[_e1297];
            let _e1787 = storage_0_3_[(_e1272 + 70u)];
            let _e1790 = storage_0_3_[_e1299];
            let _e1795 = storage_0_3_[(_e1272 + 71u)];
            r1_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e1799 = r1_u002e_sroa_u002e_0_;
                c2_u002e_sroa_u002e_0_ = 0u;
                loop {
                    let _e1807 = c2_u002e_sroa_u002e_0_;
                    let _e1808 = (((_e1799 * 6u) + _e1285) + _e1807);
                    let _e1811 = storage_0_3_[_e1808];
                    let _e1815 = storage_0_3_[(_e1799 + _e1289)];
                    let _e1820 = storage_0_3_[(_e1807 + _e1289)];
                    storage_0_3_[_e1808] = bitcast<u32>((bitcast<f32>(_e1811) - ((bitcast<f32>(_e1815) * bitcast<f32>(_e1820)) / _e1461)));
                    let _e1829 = (_e1807 + 1u);
                    if (_e1829 == 6u) {
                        break;
                    } else {
                        c2_u002e_sroa_u002e_0_ = _e1829;
                        continue;
                    }
                }
                let _e1834 = (_e1799 + 1u);
                if (_e1834 == 6u) {
                    break;
                } else {
                    r1_u002e_sroa_u002e_0_ = _e1834;
                    continue;
                }
            }
            r1_u002e_sroa_u002e_0_1 = 0u;
            loop {
                let _e1853 = r1_u002e_sroa_u002e_0_1;
                let _e1856 = ((_e1853 * 6u) + _e1285);
                let _e1859 = storage_0_3_[_e1856];
                let _e1863 = storage_0_3_[(_e1272 + 24u)];
                let _e1872 = storage_0_3_[(_e1856 + 1u)];
                let _e1876 = storage_0_3_[(_e1272 + 25u)];
                let _e1884 = storage_0_3_[(_e1856 + 2u)];
                let _e1888 = storage_0_3_[(_e1272 + 26u)];
                let _e1896 = storage_0_3_[(_e1856 + 3u)];
                let _e1900 = storage_0_3_[(_e1272 + 27u)];
                let _e1908 = storage_0_3_[(_e1856 + 4u)];
                let _e1912 = storage_0_3_[(_e1272 + 28u)];
                let _e1920 = storage_0_3_[(_e1856 + 5u)];
                let _e1924 = storage_0_3_[(_e1272 + 29u)];
                storage_0_3_[(_e1853 + _e437)] = bitcast<u32>((((((((bitcast<f32>(_e1859) * bitcast<f32>(_e1863)) + 0f) + (bitcast<f32>(_e1872) * bitcast<f32>(_e1876))) + (bitcast<f32>(_e1884) * bitcast<f32>(_e1888))) + (bitcast<f32>(_e1896) * bitcast<f32>(_e1900))) + (bitcast<f32>(_e1908) * bitcast<f32>(_e1912))) + (bitcast<f32>(_e1920) * bitcast<f32>(_e1924))));
                let _e1933 = (_e1853 + 1u);
                if (_e1933 == 6u) {
                    break;
                } else {
                    r1_u002e_sroa_u002e_0_1 = _e1933;
                    continue;
                }
            }
            let _e1962 = (_e1747 - (((((((bitcast<f32>(_e1752) * bitcast<f32>(_e1755)) + 0f) + (bitcast<f32>(_e1758) * bitcast<f32>(_e1763))) + (bitcast<f32>(_e1766) * bitcast<f32>(_e1771))) + (bitcast<f32>(_e1774) * bitcast<f32>(_e1779))) + (bitcast<f32>(_e1782) * bitcast<f32>(_e1787))) + (bitcast<f32>(_e1790) * bitcast<f32>(_e1795))));
            k_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e1967 = k_u002e_sroa_u002e_0_;
                let _e1968 = (_e1967 + _e1749);
                let _e1971 = storage_0_3_[_e1968];
                let _e1976 = storage_0_3_[(_e1967 + _e437)];
                let _e1982 = storage_0_3_[(_e1967 + _e1289)];
                storage_0_3_[_e1968] = bitcast<u32>(((bitcast<f32>(_e1971) + bitcast<f32>(_e1976)) + ((_e1962 / _e1461) * bitcast<f32>(_e1982))));
                let _e1990 = (_e1967 + 1u);
                if (_e1990 == 6u) {
                    break;
                } else {
                    k_u002e_sroa_u002e_0_ = _e1990;
                    continue;
                }
            }
            storage_0_3_[(_e1272 + 78u)] = bitcast<u32>(_e1461);
            storage_0_3_[(_e1272 + 79u)] = bitcast<u32>(_e1962);
        }
        let _e2006 = storage_0_1_[_e1274];
        if (_e2006 == 4294967295u) {
        } else {
            let _e2011 = ((_e2006 * 92u) + _e11);
            r5_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e2023 = r5_u002e_sroa_u002e_0_;
                c6_u002e_sroa_u002e_0_ = 0u;
                loop {
                    let _e2030 = c6_u002e_sroa_u002e_0_;
                    let _e2032 = (_e2030 < 3u);
                    sum7_u002e_sroa_u002e_0_ = 0f;
                    k1_u002e_sroa_u002e_0_ = 0u;
                    loop {
                        let _e2047 = sum7_u002e_sroa_u002e_0_;
                        let _e2049 = k1_u002e_sroa_u002e_0_;
                        let _e2050 = _RNvNtCs_14ornis_gpu_avbd3aba11xup_element(_e1272, _e2049, _e2023);
                        let _e2053 = ((_e1272 + 30u) + (_e2049 * 6u));
                        let _e2056 = storage_0_3_[_e2053];
                        if _e2032 {
                            let _e2060 = storage_0_3_[((_e2030 * 3u) + _e1272)];
                            value_u002e_sroa_u002e_0_u002e_0_2 = bitcast<f32>(_e2060);
                        } else {
                            value_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                        }
                        let _e2066 = value_u002e_sroa_u002e_0_u002e_0_2;
                        let _e2074 = storage_0_3_[(_e2053 + 1u)];
                        if _e2032 {
                            let _e2078 = storage_0_3_[((_e1272 + 1u) + (_e2030 * 3u))];
                            value_u002e_sroa_u002e_0_u002e_0_1 = bitcast<f32>(_e2078);
                        } else {
                            value_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        }
                        let _e2084 = value_u002e_sroa_u002e_0_u002e_0_1;
                        let _e2091 = storage_0_3_[(_e2053 + 2u)];
                        if _e2032 {
                            let _e2095 = storage_0_3_[((_e1272 + 2u) + (_e2030 * 3u))];
                            value_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e2095);
                        } else {
                            value_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        }
                        let _e2101 = value_u002e_sroa_u002e_0_u002e_0_;
                        let _e2108 = storage_0_3_[(_e2053 + 3u)];
                        let _e2110 = _RNvNtCs_14ornis_gpu_avbd3aba11xup_element(_e1272, 3u, _e2030);
                        let _e2118 = storage_0_3_[(_e2053 + 4u)];
                        let _e2120 = _RNvNtCs_14ornis_gpu_avbd3aba11xup_element(_e1272, 4u, _e2030);
                        let _e2128 = storage_0_3_[(_e2053 + 5u)];
                        let _e2130 = _RNvNtCs_14ornis_gpu_avbd3aba11xup_element(_e1272, 5u, _e2030);
                        let _e2135 = (_e2047 + (_e2050 * (((((((_e2066 * bitcast<f32>(_e2056)) + 0f) + (_e2084 * bitcast<f32>(_e2074))) + (_e2101 * bitcast<f32>(_e2091))) + (_e2110 * bitcast<f32>(_e2108))) + (_e2120 * bitcast<f32>(_e2118))) + (_e2130 * bitcast<f32>(_e2128)))));
                        out_u002e_109_ = _e2135;
                        let _e2138 = (_e2049 + 1u);
                        if (_e2138 == 6u) {
                            break;
                        } else {
                            sum7_u002e_sroa_u002e_0_ = _e2135;
                            k1_u002e_sroa_u002e_0_ = _e2138;
                            continue;
                        }
                    }
                    let _e2144 = out_u002e_109_;
                    let _e2145 = (((_e2011 + 30u) + (_e2023 * 6u)) + _e2030);
                    let _e2148 = storage_0_3_[_e2145];
                    storage_0_3_[_e2145] = bitcast<u32>((_e2144 + bitcast<f32>(_e2148)));
                    let _e2155 = (_e2030 + 1u);
                    if (_e2155 == 6u) {
                        break;
                    } else {
                        c6_u002e_sroa_u002e_0_ = _e2155;
                        continue;
                    }
                }
                let _e2160 = (_e2023 + 1u);
                if (_e2160 == 6u) {
                    break;
                } else {
                    r5_u002e_sroa_u002e_0_ = _e2160;
                    continue;
                }
            }
            let _e2168 = storage_0_3_[(_e1272 + 66u)];
            let _e2173 = storage_0_3_[(_e1272 + 67u)];
            let _e2178 = storage_0_3_[(_e1272 + 68u)];
            let _e2183 = storage_0_3_[(_e1272 + 69u)];
            let _e2188 = storage_0_3_[(_e1272 + 70u)];
            let _e2193 = storage_0_3_[(_e1272 + 71u)];
            let _e2198 = storage_0_3_[(_e1272 + 9u)];
            let _e2203 = storage_0_3_[(_e1272 + 10u)];
            let _e2208 = storage_0_3_[(_e1272 + 11u)];
            let _e2209 = bitcast<f32>(_e2193);
            let _e2210 = bitcast<f32>(_e2188);
            let _e2211 = bitcast<f32>(_e2183);
            let _e2214 = storage_0_3_[_e1272];
            let _e2216 = (_e1272 + 1u);
            let _e2219 = storage_0_3_[_e2216];
            let _e2221 = (_e1272 + 2u);
            let _e2224 = storage_0_3_[_e2221];
            storage_0_3_[_e1251] = bitcast<u32>((((_e2211 * bitcast<f32>(_e2214)) + (_e2210 * bitcast<f32>(_e2219))) + (_e2209 * bitcast<f32>(_e2224))));
            let _e2237 = (_e1272 + 3u);
            let _e2240 = storage_0_3_[_e2237];
            let _e2242 = (_e1272 + 4u);
            let _e2245 = storage_0_3_[_e2242];
            let _e2247 = (_e1272 + 5u);
            let _e2250 = storage_0_3_[_e2247];
            storage_0_3_[_e1253] = bitcast<u32>((((_e2211 * bitcast<f32>(_e2240)) + (_e2210 * bitcast<f32>(_e2245))) + (_e2209 * bitcast<f32>(_e2250))));
            let _e2263 = (_e1272 + 6u);
            let _e2266 = storage_0_3_[_e2263];
            let _e2268 = (_e1272 + 7u);
            let _e2271 = storage_0_3_[_e2268];
            let _e2273 = (_e1272 + 8u);
            let _e2276 = storage_0_3_[_e2273];
            storage_0_3_[_e1255] = bitcast<u32>((((_e2211 * bitcast<f32>(_e2266)) + (_e2210 * bitcast<f32>(_e2271))) + (_e2209 * bitcast<f32>(_e2276))));
            let _e2290 = storage_0_3_[_e1251];
            let _e2293 = storage_0_3_[_e1253];
            let _e2296 = storage_0_3_[_e1255];
            let _e2297 = bitcast<f32>(_e2203);
            let _e2298 = bitcast<f32>(_e2296);
            let _e2300 = bitcast<f32>(_e2208);
            let _e2301 = bitcast<f32>(_e2293);
            let _e2304 = bitcast<f32>(_e2290);
            let _e2306 = bitcast<f32>(_e2198);
            let _e2309 = bitcast<f32>(_e2168);
            let _e2310 = bitcast<f32>(_e2173);
            let _e2311 = bitcast<f32>(_e2178);
            let _e2314 = storage_0_3_[_e1272];
            let _e2317 = storage_0_3_[_e2216];
            let _e2320 = storage_0_3_[_e2221];
            storage_0_3_[_e1249] = bitcast<u32>((((_e2297 * _e2298) - (_e2300 * _e2301)) + (((_e2309 * bitcast<f32>(_e2314)) + (_e2310 * bitcast<f32>(_e2317))) + (_e2311 * bitcast<f32>(_e2320)))));
            let _e2335 = storage_0_3_[_e2237];
            let _e2338 = storage_0_3_[_e2242];
            let _e2341 = storage_0_3_[_e2247];
            storage_0_3_[_e1257] = bitcast<u32>((((_e2300 * _e2304) - (_e2306 * _e2298)) + (((_e2309 * bitcast<f32>(_e2335)) + (_e2310 * bitcast<f32>(_e2338))) + (_e2311 * bitcast<f32>(_e2341)))));
            let _e2356 = storage_0_3_[_e2263];
            let _e2359 = storage_0_3_[_e2268];
            let _e2362 = storage_0_3_[_e2273];
            storage_0_3_[_e1259] = bitcast<u32>((((_e2306 * _e2301) - (_e2297 * _e2304)) + (((_e2309 * bitcast<f32>(_e2356)) + (_e2310 * bitcast<f32>(_e2359))) + (_e2311 * bitcast<f32>(_e2362)))));
            let _e2379 = (_e2011 + 66u);
            let _e2382 = storage_0_3_[_e2379];
            let _e2386 = storage_0_3_[_e1249];
            storage_0_3_[_e2379] = bitcast<u32>((bitcast<f32>(_e2382) + bitcast<f32>(_e2386)));
            let _e2393 = (_e2011 + 67u);
            let _e2396 = storage_0_3_[_e2393];
            let _e2400 = storage_0_3_[_e1257];
            storage_0_3_[_e2393] = bitcast<u32>((bitcast<f32>(_e2396) + bitcast<f32>(_e2400)));
            let _e2407 = (_e2011 + 68u);
            let _e2410 = storage_0_3_[_e2407];
            let _e2414 = storage_0_3_[_e1259];
            storage_0_3_[_e2407] = bitcast<u32>((bitcast<f32>(_e2410) + bitcast<f32>(_e2414)));
            let _e2421 = (_e2011 + 69u);
            let _e2424 = storage_0_3_[_e2421];
            let _e2428 = storage_0_3_[_e1251];
            storage_0_3_[_e2421] = bitcast<u32>((bitcast<f32>(_e2424) + bitcast<f32>(_e2428)));
            let _e2435 = (_e2011 + 70u);
            let _e2438 = storage_0_3_[_e2435];
            let _e2442 = storage_0_3_[_e1253];
            storage_0_3_[_e2435] = bitcast<u32>((bitcast<f32>(_e2438) + bitcast<f32>(_e2442)));
            let _e2449 = (_e2011 + 71u);
            let _e2452 = storage_0_3_[_e2449];
            let _e2456 = storage_0_3_[_e1255];
            storage_0_3_[_e2449] = bitcast<u32>((bitcast<f32>(_e2452) + bitcast<f32>(_e2456)));
        }
        let _e2463 = (_e1263 + 1u);
        if (_e2463 == _e7) {
            break;
        } else {
            slot_u002e_sroa_u002e_0_1 = _e2463;
            continue;
        }
    }
    let _e2469 = (_e437 + 12u);
    let _e2471 = (_e437 + 13u);
    let _e2473 = (_e437 + 14u);
    let _e2475 = (_e437 + 15u);
    let _e2477 = (_e437 + 16u);
    let _e2479 = (_e437 + 17u);
    let _e2481 = (_e437 + 1u);
    let _e2483 = (_e437 + 2u);
    let _e2485 = (_e437 + 3u);
    let _e2487 = (_e437 + 4u);
    let _e2489 = (_e437 + 5u);
    slot_u002e_sroa_u002e_0_u002e_092_ = 0u;
    loop {
        let _e2495 = slot_u002e_sroa_u002e_0_u002e_092_;
        let _e2499 = storage_0_0_[(_e2495 + _e15)];
        let _e2502 = ((_e2499 * 92u) + _e11);
        let _e2504 = (_e2499 * 73u);
        let _e2506 = (_e2499 * 38u);
        let _e2509 = storage_0_1_[_e2504];
        let _e2511 = (_e2509 != 4294967295u);
        _RNvNtCs_14ornis_gpu_avbd3aba18apply_motion_store(_e2502, select(0u, ((_e11 + 86u) + (_e2509 * 92u)), _e2511), select(0u, 1u, _e2511), _e437);
        let _e2524 = storage_0_1_[(_e2504 + 1u)];
        switch _e2524 {
            case 1u: {
                let _e2529 = storage_0_3_[_e437];
                let _e2533 = storage_0_3_[(_e2502 + 24u)];
                storage_0_3_[_e1249] = bitcast<u32>((bitcast<f32>(_e2529) + bitcast<f32>(_e2533)));
                let _e2541 = storage_0_3_[_e2481];
                let _e2547 = storage_0_3_[(_e2502 + 25u)];
                storage_0_3_[_e1257] = bitcast<u32>((bitcast<f32>(_e2541) + bitcast<f32>(_e2547)));
                let _e2555 = storage_0_3_[_e2483];
                let _e2561 = storage_0_3_[(_e2502 + 26u)];
                storage_0_3_[_e1259] = bitcast<u32>((bitcast<f32>(_e2555) + bitcast<f32>(_e2561)));
                let _e2569 = storage_0_3_[_e2485];
                let _e2575 = storage_0_3_[(_e2502 + 27u)];
                storage_0_3_[_e1251] = bitcast<u32>((bitcast<f32>(_e2569) + bitcast<f32>(_e2575)));
                let _e2583 = storage_0_3_[_e2487];
                let _e2589 = storage_0_3_[(_e2502 + 28u)];
                storage_0_3_[_e1253] = bitcast<u32>((bitcast<f32>(_e2583) + bitcast<f32>(_e2589)));
                let _e2597 = storage_0_3_[_e2489];
                let _e2603 = storage_0_3_[(_e2502 + 29u)];
                storage_0_3_[_e1255] = bitcast<u32>((bitcast<f32>(_e2597) + bitcast<f32>(_e2603)));
                let _e2613 = storage_0_3_[(_e2502 + 72u)];
                let _e2617 = storage_0_3_[_e1249];
                let _e2626 = storage_0_3_[(_e2502 + 73u)];
                let _e2630 = storage_0_3_[_e1257];
                let _e2638 = storage_0_3_[(_e2502 + 74u)];
                let _e2642 = storage_0_3_[_e1259];
                let _e2650 = storage_0_3_[(_e2502 + 75u)];
                let _e2654 = storage_0_3_[_e1251];
                let _e2662 = storage_0_3_[(_e2502 + 76u)];
                let _e2666 = storage_0_3_[_e1253];
                let _e2674 = storage_0_3_[(_e2502 + 77u)];
                let _e2678 = storage_0_3_[_e1255];
                let _e2686 = storage_0_3_[(_e2502 + 79u)];
                let _e2693 = storage_0_3_[(_e2502 + 78u)];
                let _e2695 = ((bitcast<f32>(_e2686) - (((((((bitcast<f32>(_e2613) * bitcast<f32>(_e2617)) + 0f) + (bitcast<f32>(_e2626) * bitcast<f32>(_e2630))) + (bitcast<f32>(_e2638) * bitcast<f32>(_e2642))) + (bitcast<f32>(_e2650) * bitcast<f32>(_e2654))) + (bitcast<f32>(_e2662) * bitcast<f32>(_e2666))) + (bitcast<f32>(_e2674) * bitcast<f32>(_e2678)))) / bitcast<f32>(_e2693));
                storage_0_3_[(_e2502 + 80u)] = bitcast<u32>(_e2695);
                let _e2707 = storage_0_3_[_e1249];
                let _e2711 = storage_0_3_[(_e2502 + 12u)];
                storage_0_3_[(_e2502 + 86u)] = bitcast<u32>(((_e2695 * bitcast<f32>(_e2711)) + bitcast<f32>(_e2707)));
                let _e2720 = storage_0_3_[_e1257];
                let _e2726 = storage_0_3_[(_e2502 + 13u)];
                storage_0_3_[(_e2502 + 87u)] = bitcast<u32>(((_e2695 * bitcast<f32>(_e2726)) + bitcast<f32>(_e2720)));
                let _e2737 = storage_0_3_[_e1259];
                let _e2743 = storage_0_3_[(_e2502 + 14u)];
                storage_0_3_[(_e2502 + 88u)] = bitcast<u32>(((_e2695 * bitcast<f32>(_e2743)) + bitcast<f32>(_e2737)));
                let _e2754 = storage_0_3_[_e1251];
                let _e2760 = storage_0_3_[(_e2502 + 15u)];
                storage_0_3_[(_e2502 + 89u)] = bitcast<u32>(((_e2695 * bitcast<f32>(_e2760)) + bitcast<f32>(_e2754)));
                let _e2771 = storage_0_3_[_e1253];
                let _e2777 = storage_0_3_[(_e2502 + 16u)];
                storage_0_3_[(_e2502 + 90u)] = bitcast<u32>(((_e2695 * bitcast<f32>(_e2777)) + bitcast<f32>(_e2771)));
                let _e2788 = storage_0_3_[_e1255];
                let _e2794 = storage_0_3_[(_e2502 + 17u)];
                storage_0_3_[(_e2502 + 91u)] = bitcast<u32>(((_e2695 * bitcast<f32>(_e2794)) + bitcast<f32>(_e2788)));
            }
            case 2u: {
                let _e2807 = storage_0_2_[(_e2506 + 18u)];
                let _e2812 = storage_0_2_[(_e2506 + 19u)];
                if ((_e2807 != 0u) & ((_e2812 + 4294967295u) < 2u)) {
                    let _e2824 = storage_0_2_[(_e2506 + 22u)];
                    let _e2825 = bitcast<f32>(_e2824);
                    let _e2830 = storage_0_2_[(_e2506 + 23u)];
                    let _e2831 = bitcast<f32>(_e2830);
                    let _e2836 = storage_0_2_[(_e2506 + 24u)];
                    let _e2837 = bitcast<f32>(_e2836);
                    let _e2842 = storage_0_2_[(_e2506 + 25u)];
                    let _e2847 = storage_0_2_[(_e2506 + 5u)];
                    let _e2848 = bitcast<f32>(_e2847);
                    let _e2853 = storage_0_2_[(_e2506 + 6u)];
                    let _e2854 = bitcast<f32>(_e2853);
                    let _e2859 = storage_0_2_[(_e2506 + 7u)];
                    let _e2860 = bitcast<f32>(_e2859);
                    let _e2865 = storage_0_2_[(_e2506 + 8u)];
                    let _e2866 = bitcast<f32>(_e2865);
                    let _e2871 = storage_0_1_[(_e2504 + 51u)];
                    let _e2877 = storage_0_2_[(_e2506 + 2u)];
                    let _e2884 = storage_0_1_[(_e2504 + 52u)];
                    let _e2890 = storage_0_2_[(_e2506 + 3u)];
                    let _e2897 = storage_0_1_[(_e2504 + 53u)];
                    let _e2903 = storage_0_2_[(_e2506 + 4u)];
                    let _e2910 = storage_0_1_[(_e2504 + 54u)];
                    let _e2911 = bitcast<f32>(_e2910);
                    let _e2916 = storage_0_1_[(_e2504 + 55u)];
                    let _e2917 = bitcast<f32>(_e2916);
                    let _e2922 = storage_0_1_[(_e2504 + 56u)];
                    let _e2923 = bitcast<f32>(_e2922);
                    let _e2928 = storage_0_1_[(_e2504 + 57u)];
                    let _e2929 = bitcast<f32>(_e2928);
                    let _e2936 = ((_e2854 * _e2923) + (((_e2848 * _e2929) - (_e2866 * _e2911)) - (_e2860 * _e2917)));
                    let _e2943 = ((((_e2860 * _e2911) + (_e2854 * _e2929)) - (_e2866 * _e2917)) - (_e2848 * _e2923));
                    let _e2950 = (((_e2848 * _e2917) + ((_e2860 * _e2929) - (_e2854 * _e2911))) - (_e2866 * _e2923));
                    let _e2957 = ((_e2860 * _e2923) + ((_e2854 * _e2917) + ((_e2848 * _e2911) + (_e2866 * _e2929))));
                    if (_e2957 < 0f) {
                        d3_u002e_sroa_u002e_0_u002e_0_ = -(_e2957);
                        d2_u002e_sroa_u002e_0_u002e_0_ = -(_e2950);
                        d1_u002e_sroa_u002e_0_u002e_0_ = -(_e2943);
                        d0_u002e_sroa_u002e_0_u002e_0_ = -(_e2936);
                    } else {
                        d3_u002e_sroa_u002e_0_u002e_0_ = _e2957;
                        d2_u002e_sroa_u002e_0_u002e_0_ = _e2950;
                        d1_u002e_sroa_u002e_0_u002e_0_ = _e2943;
                        d0_u002e_sroa_u002e_0_u002e_0_ = _e2936;
                    }
                    let _e2973 = d3_u002e_sroa_u002e_0_u002e_0_;
                    let _e2975 = d2_u002e_sroa_u002e_0_u002e_0_;
                    let _e2977 = d1_u002e_sroa_u002e_0_u002e_0_;
                    let _e2979 = d0_u002e_sroa_u002e_0_u002e_0_;
                    let _e2983 = select(_e2973, -1f, (_e2973 < -1f));
                    let _e2988 = acos(select(_e2983, 1f, (_e2983 > 1f)));
                    if !((_e2988 >= 0.000001f)) {
                        le2_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        le1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        le0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    } else {
                        let _e3000 = sin(_e2988);
                        let _e3005 = ((_e2988 * 2f) / select(0.000000001f, _e3000, (_e3000 > 0.000000001f)));
                        le2_u002e_sroa_u002e_0_u002e_0_ = (_e2975 * _e3005);
                        le1_u002e_sroa_u002e_0_u002e_0_ = (_e2977 * _e3005);
                        le0_u002e_sroa_u002e_0_u002e_0_ = (_e2979 * _e3005);
                    }
                    let _e3013 = le2_u002e_sroa_u002e_0_u002e_0_;
                    let _e3015 = le1_u002e_sroa_u002e_0_u002e_0_;
                    let _e3017 = le0_u002e_sroa_u002e_0_u002e_0_;
                    let _e3032 = ((_e2929 * _e2929) - (((_e2911 * _e2911) + (_e2917 * _e2917)) + (_e2923 * _e2923)));
                    let _e3035 = (((_e3013 * _e2923) + ((_e3015 * _e2917) + (_e3017 * _e2911))) * 2f);
                    let _e3039 = (_e2929 * 2f);
                    let _e3062 = storage_0_2_[(_e2506 + 12u)];
                    let _e3068 = storage_0_2_[(_e2506 + 13u)];
                    let _e3074 = storage_0_2_[(_e2506 + 14u)];
                    let _e3080 = storage_0_2_[(_e2506 + 9u)];
                    let _e3086 = storage_0_2_[(_e2506 + 10u)];
                    let _e3092 = storage_0_2_[(_e2506 + 11u)];
                    let _e3094 = -(_e2825);
                    let _e3097 = ((((_e3039 * ((_e3013 * _e2917) - (_e3015 * _e2923))) + ((_e3032 * _e3017) + (_e3035 * _e2911))) * _e3094) - (_e2831 * bitcast<f32>(_e3062)));
                    let _e3100 = ((((_e3039 * ((_e3017 * _e2923) - (_e3013 * _e2911))) + ((_e3032 * _e3015) + (_e3035 * _e2917))) * _e3094) - (_e2831 * bitcast<f32>(_e3068)));
                    let _e3103 = ((((_e3039 * ((_e3015 * _e2911) - (_e3017 * _e2917))) + ((_e3032 * _e3013) + (_e3035 * _e2923))) * _e3094) - (_e2831 * bitcast<f32>(_e3074)));
                    let _e3106 = (((bitcast<f32>(_e2871) - bitcast<f32>(_e2877)) * _e2825) - (_e2831 * bitcast<f32>(_e3080)));
                    let _e3109 = (((bitcast<f32>(_e2884) - bitcast<f32>(_e2890)) * _e2825) - (_e2831 * bitcast<f32>(_e3086)));
                    let _e3112 = (((bitcast<f32>(_e2897) - bitcast<f32>(_e2903)) * _e2825) - (_e2831 * bitcast<f32>(_e3092)));
                    if (_e2842 == 0u) {
                        let _e3115 = -(_e2854);
                        let _e3130 = ((_e2866 * _e2866) - (((_e2848 * _e2848) + (_e2854 * _e2854)) + (_e2860 * _e2860)));
                        let _e3133 = ((((_e3100 * _e3115) - (_e3097 * _e2848)) - (_e3103 * _e2860)) * 2f);
                        let _e3137 = (_e2866 * 2f);
                        storage_0_3_[_e2469] = bitcast<u32>(((_e3137 * ((_e3100 * _e2860) - (_e3103 * _e2854))) + ((_e3130 * _e3097) - (_e3133 * _e2848))));
                        storage_0_3_[_e2471] = bitcast<u32>(((_e3137 * ((_e3103 * _e2848) - (_e3097 * _e2860))) + ((_e3130 * _e3100) - (_e3133 * _e2854))));
                        storage_0_3_[_e2473] = bitcast<u32>(((_e3137 * ((_e3097 * _e2854) - (_e3100 * _e2848))) + ((_e3130 * _e3103) - (_e3133 * _e2860))));
                        let _e3175 = ((((_e3109 * _e3115) - (_e3106 * _e2848)) - (_e3112 * _e2860)) * 2f);
                        storage_0_3_[_e2475] = bitcast<u32>(((_e3137 * ((_e3109 * _e2860) - (_e3112 * _e2854))) + ((_e3130 * _e3106) - (_e3175 * _e2848))));
                        storage_0_3_[_e2477] = bitcast<u32>(((_e3137 * ((_e3112 * _e2848) - (_e3106 * _e2860))) + ((_e3130 * _e3109) - (_e3175 * _e2854))));
                        storage_0_3_[_e2479] = bitcast<u32>(((_e3137 * ((_e3106 * _e2854) - (_e3109 * _e2848))) + ((_e3130 * _e3112) - (_e3175 * _e2860))));
                        wr0_u002e_sroa_u002e_0_ = 0f;
                        wr1_u002e_sroa_u002e_0_ = 0f;
                        wr2_u002e_sroa_u002e_0_ = 0f;
                        wr3_u002e_sroa_u002e_0_ = 0f;
                        wr4_u002e_sroa_u002e_0_ = 0f;
                        wr5_u002e_sroa_u002e_0_ = 0f;
                        c_u002e_sroa_u002e_0_ = 0u;
                        loop {
                            let _e3232 = wr0_u002e_sroa_u002e_0_;
                            let _e3234 = wr1_u002e_sroa_u002e_0_;
                            let _e3236 = wr2_u002e_sroa_u002e_0_;
                            let _e3238 = wr3_u002e_sroa_u002e_0_;
                            let _e3240 = wr4_u002e_sroa_u002e_0_;
                            let _e3242 = wr5_u002e_sroa_u002e_0_;
                            let _e3244 = c_u002e_sroa_u002e_0_;
                            let _e3248 = storage_0_3_[(_e3244 + _e2469)];
                            let _e3249 = bitcast<f32>(_e3248);
                            let _e3253 = storage_0_3_[((_e2502 + 30u) + _e3244)];
                            let _e3256 = (_e3232 + (_e3249 * bitcast<f32>(_e3253)));
                            out_u002e_161_ = _e3256;
                            let _e3261 = storage_0_3_[((_e2502 + 36u) + _e3244)];
                            let _e3264 = (_e3234 + (_e3249 * bitcast<f32>(_e3261)));
                            out_u002e_162_ = _e3264;
                            let _e3269 = storage_0_3_[((_e2502 + 42u) + _e3244)];
                            let _e3272 = (_e3236 + (_e3249 * bitcast<f32>(_e3269)));
                            out_u002e_163_ = _e3272;
                            let _e3277 = storage_0_3_[((_e2502 + 48u) + _e3244)];
                            let _e3280 = (_e3238 + (_e3249 * bitcast<f32>(_e3277)));
                            out_u002e_164_ = _e3280;
                            let _e3285 = storage_0_3_[((_e2502 + 54u) + _e3244)];
                            let _e3288 = (_e3240 + (_e3249 * bitcast<f32>(_e3285)));
                            out_u002e_165_ = _e3288;
                            let _e3293 = storage_0_3_[((_e2502 + 60u) + _e3244)];
                            let _e3296 = (_e3242 + (_e3249 * bitcast<f32>(_e3293)));
                            out_u002e_166_ = _e3296;
                            let _e3299 = (_e3244 + 1u);
                            if (_e3299 == 6u) {
                                break;
                            } else {
                                wr0_u002e_sroa_u002e_0_ = _e3256;
                                wr1_u002e_sroa_u002e_0_ = _e3264;
                                wr2_u002e_sroa_u002e_0_ = _e3272;
                                wr3_u002e_sroa_u002e_0_ = _e3280;
                                wr4_u002e_sroa_u002e_0_ = _e3288;
                                wr5_u002e_sroa_u002e_0_ = _e3296;
                                c_u002e_sroa_u002e_0_ = _e3299;
                                continue;
                            }
                        }
                        let _e3312 = out_u002e_161_;
                        let _e3314 = out_u002e_162_;
                        let _e3316 = out_u002e_163_;
                        let _e3318 = out_u002e_164_;
                        let _e3320 = out_u002e_165_;
                        let _e3322 = out_u002e_166_;
                        let _e3333 = (((_e3316 * _e2860) + ((_e3312 * _e2848) + (_e3314 * _e2854))) * 2f);
                        let _e3364 = (((_e3322 * _e2860) + ((_e3318 * _e2848) + (_e3320 * _e2854))) * 2f);
                        f2_u002e_sroa_u002e_0_u002e_0_ = ((_e3137 * ((_e3320 * _e2848) - (_e3318 * _e2854))) + ((_e3130 * _e3322) + (_e3364 * _e2860)));
                        f1_u002e_sroa_u002e_0_u002e_0_ = ((_e3137 * ((_e3318 * _e2860) - (_e3322 * _e2848))) + ((_e3130 * _e3320) + (_e3364 * _e2854)));
                        f0_u002e_sroa_u002e_0_u002e_0_ = ((_e3137 * ((_e3322 * _e2854) - (_e3320 * _e2860))) + ((_e3130 * _e3318) + (_e3364 * _e2848)));
                        n2_u002e_sroa_u002e_0_u002e_0_ = ((_e3137 * ((_e3314 * _e2848) - (_e3312 * _e2854))) + ((_e3130 * _e3316) + (_e3333 * _e2860)));
                        n1_u002e_sroa_u002e_0_u002e_0_ = ((_e3137 * ((_e3312 * _e2860) - (_e3316 * _e2848))) + ((_e3130 * _e3314) + (_e3333 * _e2854)));
                        n0_u002e_sroa_u002e_0_u002e_0_ = ((_e3137 * ((_e3316 * _e2854) - (_e3314 * _e2860))) + ((_e3130 * _e3312) + (_e3333 * _e2848)));
                    } else {
                        f2_u002e_sroa_u002e_0_u002e_0_ = _e3112;
                        f1_u002e_sroa_u002e_0_u002e_0_ = _e3109;
                        f0_u002e_sroa_u002e_0_u002e_0_ = _e3106;
                        n2_u002e_sroa_u002e_0_u002e_0_ = _e3103;
                        n1_u002e_sroa_u002e_0_u002e_0_ = _e3100;
                        n0_u002e_sroa_u002e_0_u002e_0_ = _e3097;
                    }
                    let _e3398 = f2_u002e_sroa_u002e_0_u002e_0_;
                    let _e3400 = f1_u002e_sroa_u002e_0_u002e_0_;
                    let _e3402 = f0_u002e_sroa_u002e_0_u002e_0_;
                    let _e3404 = n2_u002e_sroa_u002e_0_u002e_0_;
                    let _e3406 = n1_u002e_sroa_u002e_0_u002e_0_;
                    let _e3408 = n0_u002e_sroa_u002e_0_u002e_0_;
                    let _e3414 = sqrt(((_e3404 * _e3404) + ((_e3406 * _e3406) + (_e3408 * _e3408))));
                    if !((_e2837 <= 0f)) {
                        if (!((_e3414 > _e2837)) | !((abs(_e3414) <= 1e30f))) {
                            n2_u002e_sroa_u002e_0_u002e_1_ = _e3404;
                            n1_u002e_sroa_u002e_0_u002e_1_ = _e3406;
                            n0_u002e_sroa_u002e_0_u002e_1_ = _e3408;
                        } else {
                            let _e3428 = (_e2837 / _e3414);
                            n2_u002e_sroa_u002e_0_u002e_1_ = (_e3404 * _e3428);
                            n1_u002e_sroa_u002e_0_u002e_1_ = (_e3406 * _e3428);
                            n0_u002e_sroa_u002e_0_u002e_1_ = (_e3408 * _e3428);
                        }
                        let _e3436 = n2_u002e_sroa_u002e_0_u002e_1_;
                        let _e3438 = n1_u002e_sroa_u002e_0_u002e_1_;
                        let _e3440 = n0_u002e_sroa_u002e_0_u002e_1_;
                        let _e3446 = sqrt(((_e3398 * _e3398) + ((_e3400 * _e3400) + (_e3402 * _e3402))));
                        if (!((_e3446 > _e2837)) | !((abs(_e3446) <= 1e30f))) {
                            f2_u002e_sroa_u002e_0_u002e_1_ = _e3398;
                            f1_u002e_sroa_u002e_0_u002e_1_ = _e3400;
                            f0_u002e_sroa_u002e_0_u002e_1_ = _e3402;
                            n2_u002e_sroa_u002e_0_u002e_2_ = _e3436;
                            n1_u002e_sroa_u002e_0_u002e_2_ = _e3438;
                            n0_u002e_sroa_u002e_0_u002e_2_ = _e3440;
                        } else {
                            let _e3460 = (_e2837 / _e3446);
                            f2_u002e_sroa_u002e_0_u002e_1_ = (_e3398 * _e3460);
                            f1_u002e_sroa_u002e_0_u002e_1_ = (_e3400 * _e3460);
                            f0_u002e_sroa_u002e_0_u002e_1_ = (_e3402 * _e3460);
                            n2_u002e_sroa_u002e_0_u002e_2_ = _e3436;
                            n1_u002e_sroa_u002e_0_u002e_2_ = _e3438;
                            n0_u002e_sroa_u002e_0_u002e_2_ = _e3440;
                        }
                    } else {
                        f2_u002e_sroa_u002e_0_u002e_1_ = 0f;
                        f1_u002e_sroa_u002e_0_u002e_1_ = 0f;
                        f0_u002e_sroa_u002e_0_u002e_1_ = 0f;
                        n2_u002e_sroa_u002e_0_u002e_2_ = 0f;
                        n1_u002e_sroa_u002e_0_u002e_2_ = 0f;
                        n0_u002e_sroa_u002e_0_u002e_2_ = 0f;
                    }
                    let _e3489 = f2_u002e_sroa_u002e_0_u002e_1_;
                    let _e3491 = f1_u002e_sroa_u002e_0_u002e_1_;
                    let _e3493 = f0_u002e_sroa_u002e_0_u002e_1_;
                    let _e3495 = n2_u002e_sroa_u002e_0_u002e_2_;
                    let _e3497 = n1_u002e_sroa_u002e_0_u002e_2_;
                    let _e3499 = n0_u002e_sroa_u002e_0_u002e_2_;
                    let _e3500 = -(_e2854);
                    let _e3515 = ((_e2866 * _e2866) - (((_e2848 * _e2848) + (_e2854 * _e2854)) + (_e2860 * _e2860)));
                    let _e3518 = ((((_e3497 * _e3500) - (_e3499 * _e2848)) - (_e3495 * _e2860)) * 2f);
                    let _e3522 = (_e2866 * 2f);
                    storage_0_3_[_e2469] = bitcast<u32>(((_e3522 * ((_e3497 * _e2860) - (_e3495 * _e2854))) + ((_e3515 * _e3499) - (_e3518 * _e2848))));
                    storage_0_3_[_e2471] = bitcast<u32>(((_e3522 * ((_e3495 * _e2848) - (_e3499 * _e2860))) + ((_e3515 * _e3497) - (_e3518 * _e2854))));
                    storage_0_3_[_e2473] = bitcast<u32>(((_e3522 * ((_e3499 * _e2854) - (_e3497 * _e2848))) + ((_e3515 * _e3495) - (_e3518 * _e2860))));
                    let _e3560 = ((((_e3491 * _e3500) - (_e3493 * _e2848)) - (_e3489 * _e2860)) * 2f);
                    storage_0_3_[_e2475] = bitcast<u32>(((_e3522 * ((_e3491 * _e2860) - (_e3489 * _e2854))) + ((_e3515 * _e3493) - (_e3560 * _e2848))));
                    storage_0_3_[_e2477] = bitcast<u32>(((_e3522 * ((_e3489 * _e2848) - (_e3493 * _e2860))) + ((_e3515 * _e3491) - (_e3560 * _e2854))));
                    u002e_sink = bitcast<u32>(((_e3522 * ((_e3493 * _e2854) - (_e3491 * _e2848))) + ((_e3515 * _e3489) - (_e3560 * _e2860))));
                } else {
                    storage_0_3_[_e2469] = 0u;
                    storage_0_3_[_e2471] = 0u;
                    storage_0_3_[_e2473] = 0u;
                    storage_0_3_[_e2475] = 0u;
                    storage_0_3_[_e2477] = 0u;
                    u002e_sink = 0u;
                }
                let _e3607 = u002e_sink;
                storage_0_3_[_e2479] = _e3607;
                let _e3611 = (_e2502 + 30u);
                let _e3615 = (_e2502 + 80u);
                k_u002e_sroa_u002e_0_u002e_066_ = 0u;
                loop {
                    let _e3619 = k_u002e_sroa_u002e_0_u002e_066_;
                    let _e3622 = ((_e3619 * 6u) + _e3611);
                    let _e3625 = storage_0_3_[_e3622];
                    let _e3629 = storage_0_3_[_e437];
                    let _e3638 = storage_0_3_[(_e3622 + 1u)];
                    let _e3642 = storage_0_3_[_e2481];
                    let _e3650 = storage_0_3_[(_e3622 + 2u)];
                    let _e3654 = storage_0_3_[_e2483];
                    let _e3662 = storage_0_3_[(_e3622 + 3u)];
                    let _e3666 = storage_0_3_[_e2485];
                    let _e3674 = storage_0_3_[(_e3622 + 4u)];
                    let _e3678 = storage_0_3_[_e2487];
                    let _e3686 = storage_0_3_[(_e3622 + 5u)];
                    let _e3690 = storage_0_3_[_e2489];
                    let _e3697 = storage_0_3_[(_e3619 + _e2469)];
                    let _e3702 = storage_0_3_[((_e2502 + 66u) + _e3619)];
                    storage_0_3_[(_e3619 + _e3615)] = bitcast<u32>(((bitcast<f32>(_e3697) - bitcast<f32>(_e3702)) - (((((((bitcast<f32>(_e3625) * bitcast<f32>(_e3629)) + 0f) + (bitcast<f32>(_e3638) * bitcast<f32>(_e3642))) + (bitcast<f32>(_e3650) * bitcast<f32>(_e3654))) + (bitcast<f32>(_e3662) * bitcast<f32>(_e3666))) + (bitcast<f32>(_e3674) * bitcast<f32>(_e3678))) + (bitcast<f32>(_e3686) * bitcast<f32>(_e3690)))));
                    let _e3711 = (_e3619 + 1u);
                    if (_e3711 == 6u) {
                        r_u002e_sroa_u002e_0_ = 0u;
                        break;
                    } else {
                        k_u002e_sroa_u002e_0_u002e_066_ = _e3711;
                        continue;
                    }
                }
                loop {
                    let _e3732 = r_u002e_sroa_u002e_0_;
                    let _e3734 = (_e3732 * 7u);
                    let _e3735 = (_e3734 + _e2469);
                    let _e3738 = ((_e3732 * 6u) + _e3611);
                    let _e3741 = storage_0_3_[_e3738];
                    storage_0_3_[_e3735] = _e3741;
                    let _e3748 = storage_0_3_[(_e3738 + 1u)];
                    storage_0_3_[(_e3735 + 1u)] = _e3748;
                    let _e3757 = storage_0_3_[(_e3738 + 2u)];
                    storage_0_3_[(_e3735 + 2u)] = _e3757;
                    let _e3766 = storage_0_3_[(_e3738 + 3u)];
                    storage_0_3_[(_e3735 + 3u)] = _e3766;
                    let _e3775 = storage_0_3_[(_e3738 + 4u)];
                    storage_0_3_[(_e3735 + 4u)] = _e3775;
                    let _e3784 = storage_0_3_[(_e3738 + 5u)];
                    storage_0_3_[(_e3735 + 5u)] = _e3784;
                    let _e3792 = storage_0_3_[(_e3732 + _e3615)];
                    storage_0_3_[((_e437 + 18u) + _e3734)] = _e3792;
                    let _e3797 = (_e3732 + 1u);
                    if (_e3797 == 6u) {
                        col_u002e_sroa_u002e_0_ = 0u;
                        break;
                    } else {
                        r_u002e_sroa_u002e_0_ = _e3797;
                        continue;
                    }
                }
                loop {
                    let _e3804 = col_u002e_sroa_u002e_0_;
                    let _e3807 = ((_e3804 * 7u) + _e2469);
                    let _e3808 = (_e3807 + _e3804);
                    let _e3811 = storage_0_3_[_e3808];
                    let _e3813 = (_e3804 + 1u);
                    let _e3815 = (_e3804 < 5u);
                    if _e3815 {
                        let _e3816 = bitcast<f32>(_e3811);
                        best_u002e_sroa_u002e_0_ = select(_e3816, -(_e3816), (_e3816 < 0f));
                        row_u002e_sroa_u002e_0_ = _e3813;
                        pivot_u002e_sroa_u002e_0_ = _e3804;
                        loop {
                            let _e3826 = best_u002e_sroa_u002e_0_;
                            let _e3828 = row_u002e_sroa_u002e_0_;
                            let _e3830 = pivot_u002e_sroa_u002e_0_;
                            let _e3836 = storage_0_3_[((_e3804 + _e2469) + (_e3828 * 7u))];
                            let _e3837 = bitcast<f32>(_e3836);
                            let _e3841 = select(_e3837, -(_e3837), (_e3837 < 0f));
                            let _e3842 = (_e3841 > _e3826);
                            let _e3843 = select(_e3830, _e3828, _e3842);
                            out_u002e_pivot_u002e_sroa_u002e_0_u002e_1_ = _e3843;
                            let _e3847 = (_e3828 + 1u);
                            if (_e3847 == 6u) {
                                pivot_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3843;
                                break;
                            } else {
                                best_u002e_sroa_u002e_0_ = select(_e3826, _e3841, _e3842);
                                row_u002e_sroa_u002e_0_ = _e3847;
                                pivot_u002e_sroa_u002e_0_ = _e3843;
                                continue;
                            }
                        }
                    } else {
                        pivot_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3804;
                    }
                    let _e3858 = pivot_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                    if (_e3858 == _e3804) {
                    } else {
                        let _e3862 = ((_e3858 * 7u) + _e2469);
                        let _e3865 = storage_0_3_[_e3862];
                        let _e3868 = storage_0_3_[_e3807];
                        storage_0_3_[_e3862] = _e3868;
                        storage_0_3_[_e3807] = _e3865;
                        let _e3874 = (_e3862 + 1u);
                        let _e3877 = storage_0_3_[_e3874];
                        let _e3879 = (_e3807 + 1u);
                        let _e3882 = storage_0_3_[_e3879];
                        storage_0_3_[_e3874] = _e3882;
                        storage_0_3_[_e3879] = _e3877;
                        let _e3888 = (_e3862 + 2u);
                        let _e3891 = storage_0_3_[_e3888];
                        let _e3893 = (_e3807 + 2u);
                        let _e3896 = storage_0_3_[_e3893];
                        storage_0_3_[_e3888] = _e3896;
                        storage_0_3_[_e3893] = _e3891;
                        let _e3902 = (_e3862 + 3u);
                        let _e3905 = storage_0_3_[_e3902];
                        let _e3907 = (_e3807 + 3u);
                        let _e3910 = storage_0_3_[_e3907];
                        storage_0_3_[_e3902] = _e3910;
                        storage_0_3_[_e3907] = _e3905;
                        let _e3916 = (_e3862 + 4u);
                        let _e3919 = storage_0_3_[_e3916];
                        let _e3921 = (_e3807 + 4u);
                        let _e3924 = storage_0_3_[_e3921];
                        storage_0_3_[_e3916] = _e3924;
                        storage_0_3_[_e3921] = _e3919;
                        let _e3930 = (_e3862 + 5u);
                        let _e3933 = storage_0_3_[_e3930];
                        let _e3935 = (_e3807 + 5u);
                        let _e3938 = storage_0_3_[_e3935];
                        storage_0_3_[_e3930] = _e3938;
                        storage_0_3_[_e3935] = _e3933;
                        let _e3944 = (_e3862 + 6u);
                        let _e3947 = storage_0_3_[_e3944];
                        let _e3949 = (_e3807 + 6u);
                        let _e3952 = storage_0_3_[_e3949];
                        storage_0_3_[_e3944] = _e3952;
                        storage_0_3_[_e3949] = _e3947;
                    }
                    let _e3959 = storage_0_3_[_e3808];
                    let _e3960 = bitcast<f32>(_e3959);
                    if (_e3815 & (abs(_e3960) >= 0.000000000000000000000000000001f)) {
                        target_u002e_sroa_u002e_0_ = _e3813;
                        loop {
                            let _e3967 = target_u002e_sroa_u002e_0_;
                            let _e3970 = ((_e3967 * 7u) + _e2469);
                            let _e3974 = storage_0_3_[(_e3970 + _e3804)];
                            let _e3976 = (bitcast<f32>(_e3974) / _e3960);
                            if (_e3976 == 0f) {
                            } else {
                                lane1_u002e_sroa_u002e_0_ = _e3804;
                                loop {
                                    let _e3981 = lane1_u002e_sroa_u002e_0_;
                                    let _e3982 = (_e3981 + _e3970);
                                    let _e3985 = storage_0_3_[_e3982];
                                    let _e3990 = storage_0_3_[(_e3981 + _e3807)];
                                    storage_0_3_[_e3982] = bitcast<u32>((bitcast<f32>(_e3985) - (_e3976 * bitcast<f32>(_e3990))));
                                    let _e3998 = (_e3981 + 1u);
                                    if (_e3998 == 7u) {
                                        break;
                                    } else {
                                        lane1_u002e_sroa_u002e_0_ = _e3998;
                                        continue;
                                    }
                                }
                            }
                            let _e4005 = (_e3967 + 1u);
                            if (_e4005 == 6u) {
                                break;
                            } else {
                                target_u002e_sroa_u002e_0_ = _e4005;
                                continue;
                            }
                        }
                    }
                    if (_e3813 == 6u) {
                        step_u002e_sroa_u002e_0_ = 0u;
                        break;
                    } else {
                        col_u002e_sroa_u002e_0_ = _e3813;
                        continue;
                    }
                }
                loop {
                    let _e4017 = step_u002e_sroa_u002e_0_;
                    let _e4019 = (5u - _e4017);
                    let _e4022 = ((_e4019 * 7u) + _e2469);
                    let _e4027 = storage_0_3_[(_e4022 + 6u)];
                    let _e4028 = bitcast<f32>(_e4027);
                    if (_e4017 == 0u) {
                        sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4028;
                    } else {
                        sum_u002e_sroa_u002e_0_ = _e4028;
                        k_u002e_sroa_u002e_0_1 = (6u - _e4017);
                        loop {
                            let _e4037 = sum_u002e_sroa_u002e_0_;
                            let _e4039 = k_u002e_sroa_u002e_0_1;
                            let _e4043 = storage_0_3_[(_e4039 + _e4022)];
                            let _e4048 = storage_0_3_[(_e4039 + _e3615)];
                            let _e4051 = (_e4037 - (bitcast<f32>(_e4043) * bitcast<f32>(_e4048)));
                            out_u002e_219_ = _e4051;
                            if (_e4039 < 5u) {
                                sum_u002e_sroa_u002e_0_ = _e4051;
                                k_u002e_sroa_u002e_0_1 = (_e4039 + 1u);
                                continue;
                            } else {
                                sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4051;
                                break;
                            }
                        }
                    }
                    let _e4065 = sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                    let _e4069 = storage_0_3_[(_e4022 + _e4019)];
                    let _e4070 = bitcast<f32>(_e4069);
                    storage_0_3_[(_e4019 + _e3615)] = bitcast<u32>(select((_e4065 / _e4070), 0f, !((abs(_e4070) >= 0.000000000000000000000000000001f))));
                    let _e4083 = (_e4017 + 1u);
                    if (_e4083 == 6u) {
                        break;
                    } else {
                        step_u002e_sroa_u002e_0_ = _e4083;
                        continue;
                    }
                }
                let _e4093 = storage_0_3_[_e3615];
                let _e4097 = storage_0_3_[_e437];
                storage_0_3_[(_e2502 + 86u)] = bitcast<u32>((bitcast<f32>(_e4093) + bitcast<f32>(_e4097)));
                let _e4107 = storage_0_3_[(_e2502 + 81u)];
                let _e4111 = storage_0_3_[_e2481];
                storage_0_3_[(_e2502 + 87u)] = bitcast<u32>((bitcast<f32>(_e4107) + bitcast<f32>(_e4111)));
                let _e4123 = storage_0_3_[(_e2502 + 82u)];
                let _e4127 = storage_0_3_[_e2483];
                storage_0_3_[(_e2502 + 88u)] = bitcast<u32>((bitcast<f32>(_e4123) + bitcast<f32>(_e4127)));
                let _e4139 = storage_0_3_[(_e2502 + 83u)];
                let _e4143 = storage_0_3_[_e2485];
                storage_0_3_[(_e2502 + 89u)] = bitcast<u32>((bitcast<f32>(_e4139) + bitcast<f32>(_e4143)));
                let _e4155 = storage_0_3_[(_e2502 + 84u)];
                let _e4159 = storage_0_3_[_e2487];
                storage_0_3_[(_e2502 + 90u)] = bitcast<u32>((bitcast<f32>(_e4155) + bitcast<f32>(_e4159)));
                let _e4171 = storage_0_3_[(_e2502 + 85u)];
                let _e4175 = storage_0_3_[_e2489];
                storage_0_3_[(_e2502 + 91u)] = bitcast<u32>((bitcast<f32>(_e4171) + bitcast<f32>(_e4175)));
            }
            default: {
                let _e4189 = storage_0_3_[_e437];
                storage_0_3_[(_e2502 + 86u)] = _e4189;
                storage_0_3_[(_e2502 + 80u)] = _e4189;
                let _e4196 = storage_0_3_[_e2481];
                storage_0_3_[(_e2502 + 87u)] = _e4196;
                storage_0_3_[(_e2502 + 81u)] = _e4196;
                let _e4207 = storage_0_3_[_e2483];
                storage_0_3_[(_e2502 + 88u)] = _e4207;
                storage_0_3_[(_e2502 + 82u)] = _e4207;
                let _e4218 = storage_0_3_[_e2485];
                storage_0_3_[(_e2502 + 89u)] = _e4218;
                storage_0_3_[(_e2502 + 83u)] = _e4218;
                let _e4229 = storage_0_3_[_e2487];
                storage_0_3_[(_e2502 + 90u)] = _e4229;
                storage_0_3_[(_e2502 + 84u)] = _e4229;
                let _e4240 = storage_0_3_[_e2489];
                storage_0_3_[(_e2502 + 91u)] = _e4240;
                storage_0_3_[(_e2502 + 85u)] = _e4240;
            }
        }
        let _e4250 = (_e2495 + 1u);
        if (_e4250 == _e7) {
            sroa_u002e_0_1 = 0u;
            break;
        } else {
            slot_u002e_sroa_u002e_0_u002e_092_ = _e4250;
            continue;
        }
    }
    loop {
        let _e4258 = sroa_u002e_0_1;
        let _e4261 = ((_e4258 * 92u) + _e11);
        let _e4263 = (_e4258 * 73u);
        let _e4265 = (_e4258 * 38u);
        let _e4270 = storage_0_1_[(_e4263 + 1u)];
        switch _e4270 {
            case 1u: {
                let _e4272 = (_e4265 | 1u);
                let _e4275 = storage_0_2_[_e4272];
                let _e4281 = storage_0_3_[(_e4261 + 80u)];
                let _e4284 = ((_e20 * bitcast<f32>(_e4281)) + bitcast<f32>(_e4275));
                let _e4287 = storage_0_2_[_e4265];
                let _e4290 = ((_e4284 * _e20) + bitcast<f32>(_e4287));
                let _e4295 = storage_0_1_[(_e4263 + 24u)];
                if (_e4295 == 0u) {
                    q_u002e_sroa_u002e_0_u002e_0_ = _e4290;
                    qd_u002e_sroa_u002e_0_u002e_0_ = _e4284;
                } else {
                    let _e4304 = storage_0_1_[(_e4263 + 25u)];
                    let _e4305 = bitcast<f32>(_e4304);
                    let _e4310 = storage_0_1_[(_e4263 + 26u)];
                    let _e4311 = bitcast<f32>(_e4310);
                    if (_e4290 < _e4305) {
                        if (_e4284 < 0f) {
                            q_u002e_sroa_u002e_0_u002e_0_ = _e4305;
                            qd_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        } else {
                            q_u002e_sroa_u002e_0_u002e_0_ = _e4305;
                            qd_u002e_sroa_u002e_0_u002e_0_ = _e4284;
                        }
                    } else {
                        if (_e4290 > _e4311) {
                            if (_e4284 > 0f) {
                                q_u002e_sroa_u002e_0_u002e_0_ = _e4311;
                                qd_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            } else {
                                q_u002e_sroa_u002e_0_u002e_0_ = _e4311;
                                qd_u002e_sroa_u002e_0_u002e_0_ = _e4284;
                            }
                        } else {
                            q_u002e_sroa_u002e_0_u002e_0_ = _e4290;
                            qd_u002e_sroa_u002e_0_u002e_0_ = _e4284;
                        }
                    }
                }
                let _e4331 = q_u002e_sroa_u002e_0_u002e_0_;
                let _e4333 = qd_u002e_sroa_u002e_0_u002e_0_;
                storage_0_2_[_e4265] = bitcast<u32>(_e4331);
                storage_0_2_[_e4272] = bitcast<u32>(_e4333);
            }
            case 2u: {
                let _e4341 = (_e4265 + 5u);
                let _e4344 = storage_0_2_[_e4341];
                let _e4345 = bitcast<f32>(_e4344);
                let _e4347 = (_e4265 + 6u);
                let _e4350 = storage_0_2_[_e4347];
                let _e4351 = bitcast<f32>(_e4350);
                let _e4353 = (_e4265 + 7u);
                let _e4356 = storage_0_2_[_e4353];
                let _e4357 = bitcast<f32>(_e4356);
                let _e4359 = (_e4265 + 8u);
                let _e4362 = storage_0_2_[_e4359];
                let _e4363 = bitcast<f32>(_e4362);
                let _e4368 = storage_0_3_[(_e4261 + 80u)];
                let _e4369 = bitcast<f32>(_e4368);
                let _e4374 = storage_0_3_[(_e4261 + 81u)];
                let _e4375 = bitcast<f32>(_e4374);
                let _e4380 = storage_0_3_[(_e4261 + 82u)];
                let _e4381 = bitcast<f32>(_e4380);
                let _e4386 = storage_0_3_[(_e4261 + 83u)];
                let _e4387 = bitcast<f32>(_e4386);
                let _e4392 = storage_0_3_[(_e4261 + 84u)];
                let _e4393 = bitcast<f32>(_e4392);
                let _e4398 = storage_0_3_[(_e4261 + 85u)];
                let _e4399 = bitcast<f32>(_e4398);
                let _e4414 = ((_e4363 * _e4363) - (((_e4345 * _e4345) + (_e4351 * _e4351)) + (_e4357 * _e4357)));
                let _e4417 = ((((_e4345 * _e4369) + (_e4351 * _e4375)) + (_e4357 * _e4381)) * 2f);
                let _e4421 = (_e4363 * 2f);
                let _e4450 = ((((_e4345 * _e4387) + (_e4351 * _e4393)) + (_e4357 * _e4399)) * 2f);
                let _e4472 = (_e4265 + 12u);
                let _e4475 = storage_0_2_[_e4472];
                let _e4478 = ((((_e4421 * ((_e4351 * _e4381) - (_e4357 * _e4375))) + ((_e4414 * _e4369) + (_e4417 * _e4345))) * _e20) + bitcast<f32>(_e4475));
                let _e4480 = (_e4265 + 13u);
                let _e4483 = storage_0_2_[_e4480];
                let _e4486 = ((((_e4421 * ((_e4357 * _e4369) - (_e4345 * _e4381))) + ((_e4414 * _e4375) + (_e4417 * _e4351))) * _e20) + bitcast<f32>(_e4483));
                let _e4488 = (_e4265 + 14u);
                let _e4491 = storage_0_2_[_e4488];
                let _e4494 = ((((_e4421 * ((_e4345 * _e4375) - (_e4351 * _e4369))) + ((_e4414 * _e4381) + (_e4417 * _e4357))) * _e20) + bitcast<f32>(_e4491));
                let _e4496 = (_e4265 + 9u);
                let _e4499 = storage_0_2_[_e4496];
                let _e4502 = ((((_e4421 * ((_e4351 * _e4399) - (_e4357 * _e4393))) + ((_e4414 * _e4387) + (_e4450 * _e4345))) * _e20) + bitcast<f32>(_e4499));
                let _e4504 = (_e4265 + 10u);
                let _e4507 = storage_0_2_[_e4504];
                let _e4510 = ((((_e4421 * ((_e4357 * _e4387) - (_e4345 * _e4399))) + ((_e4414 * _e4393) + (_e4450 * _e4351))) * _e20) + bitcast<f32>(_e4507));
                let _e4512 = (_e4265 + 11u);
                let _e4515 = storage_0_2_[_e4512];
                let _e4518 = ((((_e4421 * ((_e4345 * _e4393) - (_e4351 * _e4387))) + ((_e4414 * _e4399) + (_e4450 * _e4357))) * _e20) + bitcast<f32>(_e4515));
                storage_0_2_[_e4472] = bitcast<u32>(_e4478);
                storage_0_2_[_e4480] = bitcast<u32>(_e4486);
                storage_0_2_[_e4488] = bitcast<u32>(_e4494);
                storage_0_2_[_e4496] = bitcast<u32>(_e4502);
                storage_0_2_[_e4504] = bitcast<u32>(_e4510);
                storage_0_2_[_e4512] = bitcast<u32>(_e4518);
                let _e4538 = (_e4265 + 2u);
                let _e4541 = storage_0_2_[_e4538];
                storage_0_2_[_e4538] = bitcast<u32>(((_e4502 * _e20) + bitcast<f32>(_e4541)));
                let _e4549 = (_e4265 + 3u);
                let _e4552 = storage_0_2_[_e4549];
                storage_0_2_[_e4549] = bitcast<u32>(((_e4510 * _e20) + bitcast<f32>(_e4552)));
                let _e4560 = (_e4265 + 4u);
                let _e4563 = storage_0_2_[_e4560];
                storage_0_2_[_e4560] = bitcast<u32>(((_e4518 * _e20) + bitcast<f32>(_e4563)));
                let _e4575 = sqrt(((_e4494 * _e4494) + ((_e4478 * _e4478) + (_e4486 * _e4486))));
                if !((_e4575 >= 0.000000000001f)) {
                    nw_u002e_sroa_u002e_0_u002e_0_ = _e4362;
                    nz_u002e_sroa_u002e_0_u002e_0_ = _e4356;
                    ny_u002e_sroa_u002e_0_u002e_0_ = _e4350;
                    nx_u002e_sroa_u002e_0_u002e_0_ = _e4344;
                } else {
                    let _e4584 = (1f / _e4575);
                    let _e4587 = ((_e4575 * _e20) * 0.5f);
                    let _e4588 = sin(_e4587);
                    let _e4589 = cos(_e4587);
                    let _e4591 = ((_e4478 * _e4584) * _e4588);
                    let _e4593 = ((_e4486 * _e4584) * _e4588);
                    let _e4595 = ((_e4494 * _e4584) * _e4588);
                    let _e4602 = (((_e4593 * _e4357) + ((_e4589 * _e4345) + (_e4591 * _e4363))) - (_e4595 * _e4351));
                    let _e4609 = ((_e4595 * _e4345) + ((_e4593 * _e4363) + ((_e4589 * _e4351) - (_e4591 * _e4357))));
                    let _e4616 = ((_e4595 * _e4363) + (((_e4589 * _e4357) + (_e4591 * _e4351)) - (_e4593 * _e4345)));
                    let _e4623 = ((((_e4589 * _e4363) - (_e4591 * _e4345)) - (_e4593 * _e4351)) - (_e4595 * _e4357));
                    let _e4631 = sqrt(((_e4623 * _e4623) + ((_e4616 * _e4616) + ((_e4602 * _e4602) + (_e4609 * _e4609)))));
                    nw_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>((_e4623 / _e4631));
                    nz_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>((_e4616 / _e4631));
                    ny_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>((_e4609 / _e4631));
                    nx_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>((_e4602 / _e4631));
                }
                let _e4645 = nw_u002e_sroa_u002e_0_u002e_0_;
                let _e4647 = nz_u002e_sroa_u002e_0_u002e_0_;
                let _e4649 = ny_u002e_sroa_u002e_0_u002e_0_;
                let _e4651 = nx_u002e_sroa_u002e_0_u002e_0_;
                storage_0_2_[_e4341] = _e4651;
                storage_0_2_[_e4347] = _e4649;
                storage_0_2_[_e4353] = _e4647;
                storage_0_2_[_e4359] = _e4645;
            }
            default: {
            }
        }
        let _e4661 = (_e4258 + 1u);
        if (_e4661 == _e7) {
            slot_u002e_sroa_u002e_0_3 = 0u;
            break;
        } else {
            sroa_u002e_0_1 = _e4661;
            continue;
        }
    }
    loop {
        let _e4683 = slot_u002e_sroa_u002e_0_3;
        let _e4687 = storage_0_0_[(_e4683 + _e15)];
        let _e4689 = (_e4687 * 73u);
        let _e4691 = (_e4687 * 38u);
        let _e4696 = storage_0_1_[(_e4689 + 1u)];
        let _e4699 = storage_0_1_[_e4689];
        if ((_e4696 == 2u) | (_e4699 == 4294967295u)) {
        } else {
            let _e4706 = (_e4699 * 38u);
            let _e4711 = storage_0_2_[(_e4706 + 2u)];
            let _e4717 = storage_0_2_[(_e4706 + 3u)];
            let _e4723 = storage_0_2_[(_e4706 + 4u)];
            let _e4729 = storage_0_2_[(_e4706 + 5u)];
            let _e4730 = bitcast<f32>(_e4729);
            let _e4735 = storage_0_2_[(_e4706 + 6u)];
            let _e4736 = bitcast<f32>(_e4735);
            let _e4741 = storage_0_2_[(_e4706 + 7u)];
            let _e4742 = bitcast<f32>(_e4741);
            let _e4747 = storage_0_2_[(_e4706 + 8u)];
            let _e4748 = bitcast<f32>(_e4747);
            let _e4751 = storage_0_2_[_e4691];
            if (_e4696 == 1u) {
                let _e4759 = storage_0_1_[(_e4689 + 2u)];
                let _e4765 = storage_0_1_[(_e4689 + 3u)];
                let _e4771 = storage_0_1_[(_e4689 + 4u)];
                let _e4774 = (bitcast<f32>(_e4751) * 0.5f);
                let _e4775 = sin(_e4774);
                let _e4776 = cos(_e4774);
                let _e4777 = (_e4775 * bitcast<f32>(_e4759));
                let _e4778 = (_e4775 * bitcast<f32>(_e4765));
                let _e4779 = (_e4775 * bitcast<f32>(_e4771));
                let _e4784 = storage_0_1_[(_e4689 + 12u)];
                let _e4785 = bitcast<f32>(_e4784);
                let _e4790 = storage_0_1_[(_e4689 + 13u)];
                let _e4791 = bitcast<f32>(_e4790);
                let _e4796 = storage_0_1_[(_e4689 + 14u)];
                let _e4797 = bitcast<f32>(_e4796);
                let _e4818 = ((_e4776 * _e4776) - ((_e4779 * _e4779) + ((_e4777 * _e4777) + (_e4778 * _e4778))));
                let _e4823 = storage_0_1_[(_e4689 + 9u)];
                let _e4827 = ((((_e4777 * _e4785) + (_e4778 * _e4791)) + (_e4779 * _e4797)) * 2f);
                let _e4831 = (_e4776 * 2f);
                let _e4839 = storage_0_1_[(_e4689 + 10u)];
                let _e4851 = storage_0_1_[(_e4689 + 11u)];
                let _e4863 = storage_0_1_[(_e4689 + 5u)];
                let _e4864 = bitcast<f32>(_e4863);
                let _e4869 = storage_0_1_[(_e4689 + 6u)];
                let _e4870 = bitcast<f32>(_e4869);
                let _e4875 = storage_0_1_[(_e4689 + 7u)];
                let _e4876 = bitcast<f32>(_e4875);
                let _e4881 = storage_0_1_[(_e4689 + 8u)];
                let _e4882 = bitcast<f32>(_e4881);
                lqw_u002e_sroa_u002e_0_u002e_0_ = ((((_e4776 * _e4882) - (_e4777 * _e4864)) - (_e4778 * _e4870)) - (_e4779 * _e4876));
                lqz_u002e_sroa_u002e_0_u002e_0_ = ((_e4779 * _e4882) + (((_e4777 * _e4870) + (_e4776 * _e4876)) - (_e4778 * _e4864)));
                lqy_u002e_sroa_u002e_0_u002e_0_ = ((_e4779 * _e4864) + (((_e4776 * _e4870) - (_e4777 * _e4876)) + (_e4778 * _e4882)));
                lqx_u002e_sroa_u002e_0_u002e_0_ = (((_e4778 * _e4876) + ((_e4776 * _e4864) + (_e4777 * _e4882))) - (_e4779 * _e4870));
                lz_u002e_sroa_u002e_0_u002e_0_ = (((_e4831 * ((_e4777 * _e4791) - (_e4778 * _e4785))) + ((_e4818 * _e4797) + (_e4779 * _e4827))) + bitcast<f32>(_e4851));
                ly_u002e_sroa_u002e_0_u002e_0_ = (((_e4831 * ((_e4779 * _e4785) - (_e4777 * _e4797))) + ((_e4818 * _e4791) + (_e4778 * _e4827))) + bitcast<f32>(_e4839));
                lx_u002e_sroa_u002e_0_u002e_0_ = (((_e4831 * ((_e4778 * _e4797) - (_e4779 * _e4791))) + ((_e4818 * _e4785) + (_e4777 * _e4827))) + bitcast<f32>(_e4823));
            } else {
                let _e4922 = storage_0_1_[(_e4689 + 44u)];
                let _e4928 = storage_0_1_[(_e4689 + 45u)];
                let _e4934 = storage_0_1_[(_e4689 + 46u)];
                let _e4940 = storage_0_1_[(_e4689 + 47u)];
                let _e4946 = storage_0_1_[(_e4689 + 48u)];
                let _e4952 = storage_0_1_[(_e4689 + 49u)];
                let _e4958 = storage_0_1_[(_e4689 + 50u)];
                lqw_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4958);
                lqz_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4952);
                lqy_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4946);
                lqx_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4940);
                lz_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4934);
                ly_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4928);
                lx_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4922);
            }
            let _e4968 = lqw_u002e_sroa_u002e_0_u002e_0_;
            let _e4970 = lqz_u002e_sroa_u002e_0_u002e_0_;
            let _e4972 = lqy_u002e_sroa_u002e_0_u002e_0_;
            let _e4974 = lqx_u002e_sroa_u002e_0_u002e_0_;
            let _e4976 = lz_u002e_sroa_u002e_0_u002e_0_;
            let _e4978 = ly_u002e_sroa_u002e_0_u002e_0_;
            let _e4980 = lx_u002e_sroa_u002e_0_u002e_0_;
            let _e5025 = ((_e4748 * _e4748) - (((_e4730 * _e4730) + (_e4736 * _e4736)) + (_e4742 * _e4742)));
            let _e5028 = (((_e4976 * _e4742) + ((_e4978 * _e4736) + (_e4980 * _e4730))) * 2f);
            let _e5032 = (_e4748 * 2f);
            storage_0_2_[(_e4691 + 2u)] = bitcast<u32>((((_e5032 * ((_e4976 * _e4736) - (_e4978 * _e4742))) + ((_e5025 * _e4980) + (_e5028 * _e4730))) + bitcast<f32>(_e4711)));
            storage_0_2_[(_e4691 + 3u)] = bitcast<u32>((((_e5032 * ((_e4980 * _e4742) - (_e4976 * _e4730))) + ((_e5025 * _e4978) + (_e5028 * _e4736))) + bitcast<f32>(_e4717)));
            storage_0_2_[(_e4691 + 4u)] = bitcast<u32>((((_e5032 * ((_e4978 * _e4730) - (_e4980 * _e4736))) + ((_e5025 * _e4976) + (_e5028 * _e4742))) + bitcast<f32>(_e4723)));
            storage_0_2_[(_e4691 + 5u)] = bitcast<u32>((((_e4970 * _e4736) + ((_e4968 * _e4730) + (_e4974 * _e4748))) - (_e4972 * _e4742)));
            storage_0_2_[(_e4691 + 6u)] = bitcast<u32>(((_e4974 * _e4742) + ((_e4968 * _e4736) + ((_e4972 * _e4748) - (_e4970 * _e4730)))));
            storage_0_2_[(_e4691 + 7u)] = bitcast<u32>(((_e4968 * _e4742) + (((_e4970 * _e4748) + (_e4972 * _e4730)) - (_e4974 * _e4736))));
            storage_0_2_[(_e4691 + 8u)] = bitcast<u32>(((((_e4968 * _e4748) - (_e4974 * _e4730)) - (_e4972 * _e4736)) - (_e4970 * _e4742)));
        }
        let _e5088 = (_e4683 + 1u);
        if (_e5088 == _e7) {
            slot_u002e_sroa_u002e_0_2 = 0u;
            break;
        } else {
            slot_u002e_sroa_u002e_0_3 = _e5088;
            continue;
        }
    }
    loop {
        let _e5094 = slot_u002e_sroa_u002e_0_2;
        let _e5098 = storage_0_0_[(_e5094 + _e15)];
        let _e5101 = ((_e5098 * 92u) + _e11);
        let _e5103 = (_e5098 * 73u);
        let _e5105 = (_e5098 * 38u);
        _RNvNtCs_14ornis_gpu_avbd3aba9store_xup(_e5101, _e5103, _e5105);
        _RNvNtCs_14ornis_gpu_avbd3aba14store_subspace(_e5101, _e5103);
        let _e5108 = storage_0_1_[_e5103];
        let _e5110 = (_e5108 != 4294967295u);
        _RNvNtCs_14ornis_gpu_avbd3aba18apply_motion_store(_e5101, select(0u, ((_e5108 * 92u) + _e439), _e5110), select(0u, 1u, _e5110), _e437);
        let _e5123 = storage_0_1_[(_e5103 + 1u)];
        let _e5128 = storage_0_2_[(_e5105 | 1u)];
        if (_e5123 == 2u) {
            let _e5135 = storage_0_2_[(_e5105 + 5u)];
            let _e5136 = bitcast<f32>(_e5135);
            let _e5141 = storage_0_2_[(_e5105 + 6u)];
            let _e5142 = bitcast<f32>(_e5141);
            let _e5147 = storage_0_2_[(_e5105 + 7u)];
            let _e5148 = bitcast<f32>(_e5147);
            let _e5153 = storage_0_2_[(_e5105 + 8u)];
            let _e5154 = bitcast<f32>(_e5153);
            let _e5159 = storage_0_2_[(_e5105 + 12u)];
            let _e5160 = bitcast<f32>(_e5159);
            let _e5165 = storage_0_2_[(_e5105 + 13u)];
            let _e5166 = bitcast<f32>(_e5165);
            let _e5171 = storage_0_2_[(_e5105 + 14u)];
            let _e5172 = bitcast<f32>(_e5171);
            let _e5177 = storage_0_2_[(_e5105 + 9u)];
            let _e5178 = bitcast<f32>(_e5177);
            let _e5183 = storage_0_2_[(_e5105 + 10u)];
            let _e5184 = bitcast<f32>(_e5183);
            let _e5189 = storage_0_2_[(_e5105 + 11u)];
            let _e5190 = bitcast<f32>(_e5189);
            let _e5191 = (_e5136 + _e5136);
            let _e5192 = (_e5142 + _e5142);
            let _e5193 = (_e5148 + _e5148);
            let _e5194 = (_e5191 * _e5136);
            let _e5195 = (_e5192 * _e5136);
            let _e5196 = (_e5193 * _e5136);
            let _e5197 = (_e5192 * _e5142);
            let _e5198 = (_e5193 * _e5142);
            let _e5199 = (_e5193 * _e5148);
            let _e5200 = (_e5191 * _e5154);
            let _e5201 = (_e5192 * _e5154);
            let _e5202 = (_e5193 * _e5154);
            let _e5205 = (1f - (_e5197 + _e5199));
            let _e5206 = (_e5195 + _e5202);
            let _e5207 = (_e5196 - _e5201);
            let _e5208 = (_e5195 - _e5202);
            let _e5211 = (1f - (_e5194 + _e5199));
            let _e5212 = (_e5198 + _e5200);
            let _e5213 = (_e5196 + _e5201);
            let _e5214 = (_e5198 - _e5200);
            let _e5217 = (1f - (_e5194 + _e5197));
            storage_0_3_[(_e5101 + 18u)] = bitcast<u32>(((_e5207 * _e5172) + ((_e5206 * _e5166) + (_e5205 * _e5160))));
            storage_0_3_[(_e5101 + 19u)] = bitcast<u32>(((_e5212 * _e5172) + ((_e5208 * _e5160) + (_e5211 * _e5166))));
            storage_0_3_[(_e5101 + 20u)] = bitcast<u32>((((_e5213 * _e5160) + (_e5214 * _e5166)) + (_e5217 * _e5172)));
            storage_0_3_[(_e5101 + 21u)] = bitcast<u32>((((_e5205 * _e5178) + (_e5206 * _e5184)) + (_e5207 * _e5190)));
            storage_0_3_[(_e5101 + 22u)] = bitcast<u32>((((_e5208 * _e5178) + (_e5211 * _e5184)) + (_e5212 * _e5190)));
            _135_u002e_5_u002e_sink_1 = (((_e5213 * _e5178) + (_e5214 * _e5184)) + (_e5217 * _e5190));
        } else {
            let _e5274 = bitcast<f32>(_e5128);
            let _e5281 = storage_0_3_[(_e5101 + 12u)];
            let _e5285 = storage_0_3_[_e437];
            storage_0_3_[(_e5101 + 18u)] = bitcast<u32>(((_e5274 * bitcast<f32>(_e5281)) + bitcast<f32>(_e5285)));
            let _e5296 = storage_0_3_[(_e5101 + 13u)];
            let _e5300 = storage_0_3_[_e2481];
            storage_0_3_[(_e5101 + 19u)] = bitcast<u32>(((_e5274 * bitcast<f32>(_e5296)) + bitcast<f32>(_e5300)));
            let _e5313 = storage_0_3_[(_e5101 + 14u)];
            let _e5317 = storage_0_3_[_e2483];
            storage_0_3_[(_e5101 + 20u)] = bitcast<u32>(((_e5274 * bitcast<f32>(_e5313)) + bitcast<f32>(_e5317)));
            let _e5330 = storage_0_3_[(_e5101 + 15u)];
            let _e5334 = storage_0_3_[_e2485];
            storage_0_3_[(_e5101 + 21u)] = bitcast<u32>(((_e5274 * bitcast<f32>(_e5330)) + bitcast<f32>(_e5334)));
            let _e5347 = storage_0_3_[(_e5101 + 16u)];
            let _e5351 = storage_0_3_[_e2487];
            storage_0_3_[(_e5101 + 22u)] = bitcast<u32>(((_e5274 * bitcast<f32>(_e5347)) + bitcast<f32>(_e5351)));
            let _e5364 = storage_0_3_[(_e5101 + 17u)];
            let _e5368 = storage_0_3_[_e2489];
            _135_u002e_5_u002e_sink_1 = ((_e5274 * bitcast<f32>(_e5364)) + bitcast<f32>(_e5368));
        }
        let _e5374 = _135_u002e_5_u002e_sink_1;
        storage_0_3_[(_e5101 + 23u)] = bitcast<u32>(_e5374);
        let _e5384 = storage_0_3_[(_e5101 + 18u)];
        let _e5385 = bitcast<f32>(_e5384);
        let _e5390 = storage_0_3_[(_e5101 + 19u)];
        let _e5391 = bitcast<f32>(_e5390);
        let _e5396 = storage_0_3_[(_e5101 + 20u)];
        let _e5397 = bitcast<f32>(_e5396);
        let _e5402 = storage_0_3_[(_e5101 + 21u)];
        let _e5403 = bitcast<f32>(_e5402);
        let _e5408 = storage_0_3_[(_e5101 + 22u)];
        let _e5409 = bitcast<f32>(_e5408);
        let _e5414 = storage_0_3_[(_e5101 + 23u)];
        let _e5415 = bitcast<f32>(_e5414);
        let _e5420 = storage_0_2_[(_e5105 + 5u)];
        let _e5421 = bitcast<f32>(_e5420);
        let _e5426 = storage_0_2_[(_e5105 + 6u)];
        let _e5427 = bitcast<f32>(_e5426);
        let _e5432 = storage_0_2_[(_e5105 + 7u)];
        let _e5433 = bitcast<f32>(_e5432);
        let _e5438 = storage_0_2_[(_e5105 + 8u)];
        let _e5439 = bitcast<f32>(_e5438);
        let _e5456 = ((_e5439 * _e5439) - (((_e5421 * _e5421) + (_e5427 * _e5427)) + (_e5433 * _e5433)));
        let _e5459 = ((((_e5385 * _e5421) + (_e5391 * _e5427)) + (_e5397 * _e5433)) * 2f);
        let _e5463 = (_e5439 * 2f);
        storage_0_2_[(_e5105 + 12u)] = bitcast<u32>(((_e5463 * ((_e5397 * _e5427) - (_e5391 * _e5433))) + ((_e5456 * _e5385) + (_e5459 * _e5421))));
        storage_0_2_[(_e5105 + 13u)] = bitcast<u32>(((_e5463 * ((_e5385 * _e5433) - (_e5397 * _e5421))) + ((_e5456 * _e5391) + (_e5459 * _e5427))));
        storage_0_2_[(_e5105 + 14u)] = bitcast<u32>(((((_e5391 * _e5421) - (_e5385 * _e5427)) * _e5463) + ((_e5456 * _e5397) + (_e5459 * _e5433))));
        let _e5507 = ((((_e5403 * _e5421) + (_e5409 * _e5427)) + (_e5415 * _e5433)) * 2f);
        storage_0_2_[(_e5105 + 9u)] = bitcast<u32>(((_e5463 * ((_e5415 * _e5427) - (_e5409 * _e5433))) + ((_e5456 * _e5403) + (_e5507 * _e5421))));
        storage_0_2_[(_e5105 + 10u)] = bitcast<u32>(((_e5463 * ((_e5403 * _e5433) - (_e5415 * _e5421))) + ((_e5456 * _e5409) + (_e5507 * _e5427))));
        storage_0_2_[(_e5105 + 11u)] = bitcast<u32>(((((_e5409 * _e5421) - (_e5403 * _e5427)) * _e5463) + ((_e5456 * _e5415) + (_e5507 * _e5433))));
        storage_0_2_[(_e5105 + 15u)] = 0u;
        storage_0_2_[(_e5105 + 32u)] = 0u;
        storage_0_2_[(_e5105 + 35u)] = 0u;
        storage_0_2_[(_e5105 + 16u)] = 0u;
        storage_0_2_[(_e5105 + 33u)] = 0u;
        storage_0_2_[(_e5105 + 36u)] = 0u;
        storage_0_2_[(_e5105 + 17u)] = 0u;
        storage_0_2_[(_e5105 + 34u)] = 0u;
        storage_0_2_[(_e5105 + 37u)] = 0u;
        let _e5587 = (_e5094 + 1u);
        if (_e5587 == _e7) {
            break;
        } else {
            slot_u002e_sroa_u002e_0_2 = _e5587;
            continue;
        }
    }
    let _e5593 = storage_0_0_[3u];
    if (_e5593 == 0u) {
        return;
    } else {
        joint_u002e_sroa_u002e_0_u002e_07_ = 0u;
    }
    loop {
        let _e5599 = joint_u002e_sroa_u002e_0_u002e_07_;
        let _e5601 = (_e5599 * 12u);
        storage_0_4_[_e5601] = 0u;
        storage_0_4_[(_e5601 | 1u)] = 0u;
        storage_0_4_[(_e5601 | 2u)] = 0u;
        storage_0_4_[(_e5601 | 3u)] = 0u;
        storage_0_4_[(_e5601 + 4u)] = 0u;
        storage_0_4_[(_e5601 + 5u)] = 0u;
        storage_0_4_[(_e5601 + 6u)] = 0u;
        storage_0_4_[(_e5601 + 7u)] = 1065353216u;
        storage_0_4_[(_e5601 + 8u)] = 0u;
        storage_0_4_[(_e5601 + 9u)] = 0u;
        storage_0_4_[(_e5601 + 10u)] = 0u;
        storage_0_4_[(_e5601 + 11u)] = 0u;
        let _e5661 = (_e5599 + 1u);
        if (_e5661 == _e5593) {
            sroa_u002e_0_u002e_08_ = 0u;
            break;
        } else {
            joint_u002e_sroa_u002e_0_u002e_07_ = _e5661;
            continue;
        }
    }
    loop {
        let _e5667 = sroa_u002e_0_u002e_08_;
        let _e5669 = (_e5667 * 73u);
        let _e5671 = (_e5669 + 72u);
        let _e5674 = storage_0_1_[_e5671];
        if (_e5674 == 4294967295u) {
        } else {
            let _e5678 = (_e5667 * 38u);
            let _e5681 = storage_0_1_[_e5671];
            let _e5686 = storage_0_2_[(_e5678 + 5u)];
            let _e5691 = storage_0_2_[(_e5678 + 6u)];
            let _e5696 = storage_0_2_[(_e5678 + 7u)];
            let _e5701 = storage_0_2_[(_e5678 + 8u)];
            let _e5702 = bitcast<f32>(_e5701);
            let _e5707 = storage_0_2_[(_e5678 + 2u)];
            let _e5708 = bitcast<f32>(_e5707);
            let _e5713 = storage_0_2_[(_e5678 + 3u)];
            let _e5714 = bitcast<f32>(_e5713);
            let _e5719 = storage_0_2_[(_e5678 + 4u)];
            let _e5720 = bitcast<f32>(_e5719);
            let _e5721 = bitcast<f32>(_e5686);
            let _e5722 = bitcast<f32>(_e5691);
            let _e5723 = bitcast<f32>(_e5696);
            let _e5728 = storage_0_1_[(_e5669 + 68u)];
            if (_e5728 == 4294967295u) {
                tz_u002e_sroa_u002e_0_u002e_0_ = _e5720;
                ty_u002e_sroa_u002e_0_u002e_0_ = _e5714;
                tx_u002e_sroa_u002e_0_u002e_0_ = _e5708;
                unnamed = false;
                rw_u002e_sroa_u002e_0_u002e_0_ = _e5702;
                rz_u002e_sroa_u002e_0_u002e_0_ = _e5723;
                ry_u002e_sroa_u002e_0_u002e_0_ = _e5722;
                rx_u002e_sroa_u002e_0_u002e_0_ = _e5721;
            } else {
                let _e5741 = (_e5728 * 38u);
                let _e5746 = storage_0_2_[(_e5741 + 5u)];
                let _e5751 = storage_0_2_[(_e5741 + 6u)];
                let _e5756 = storage_0_2_[(_e5741 + 7u)];
                let _e5761 = storage_0_2_[(_e5741 + 8u)];
                let _e5762 = bitcast<f32>(_e5761);
                let _e5767 = storage_0_2_[(_e5741 + 2u)];
                let _e5769 = (_e5708 - bitcast<f32>(_e5767));
                let _e5774 = storage_0_2_[(_e5741 + 3u)];
                let _e5776 = (_e5714 - bitcast<f32>(_e5774));
                let _e5781 = storage_0_2_[(_e5741 + 4u)];
                let _e5783 = (_e5720 - bitcast<f32>(_e5781));
                let _e5784 = bitcast<f32>(_e5746);
                let _e5785 = bitcast<f32>(_e5751);
                let _e5787 = bitcast<f32>(_e5756);
                let _e5802 = ((_e5762 * _e5762) - (((_e5784 * _e5784) + (_e5785 * _e5785)) + (_e5787 * _e5787)));
                let _e5805 = ((((_e5776 * -(_e5785)) - (_e5769 * _e5784)) - (_e5783 * _e5787)) * 2f);
                let _e5809 = (_e5762 * 2f);
                let _e5811 = ((_e5809 * ((_e5776 * _e5787) - (_e5783 * _e5785))) + ((_e5769 * _e5802) - (_e5805 * _e5784)));
                let _e5819 = ((_e5809 * ((_e5783 * _e5784) - (_e5769 * _e5787))) + ((_e5802 * _e5776) - (_e5805 * _e5785)));
                let _e5827 = ((_e5809 * ((_e5769 * _e5785) - (_e5776 * _e5784))) + ((_e5802 * _e5783) - (_e5805 * _e5787)));
                let _e5834 = ((_e5722 * _e5787) + (((_e5721 * _e5762) - (_e5702 * _e5784)) - (_e5723 * _e5785)));
                let _e5841 = ((((_e5723 * _e5784) + (_e5722 * _e5762)) - (_e5702 * _e5785)) - (_e5721 * _e5787));
                let _e5848 = (((_e5721 * _e5785) + ((_e5723 * _e5762) - (_e5722 * _e5784))) - (_e5702 * _e5787));
                let _e5855 = ((_e5723 * _e5787) + ((_e5722 * _e5785) + ((_e5721 * _e5784) + (_e5702 * _e5762))));
                let _e5860 = storage_0_1_[(_e5669 + 69u)];
                let _e5865 = storage_0_1_[(_e5669 + 70u)];
                let _e5870 = storage_0_1_[(_e5669 + 71u)];
                let _e5871 = bitcast<f32>(_e5860);
                if !((((_e5871 <= _e5871) && (0f <= 0f)) && (_e5871 == 0f))) {
                    let _e5879 = bitcast<f32>(_e5865);
                    if !((((_e5879 <= _e5879) && (0f <= 0f)) && (_e5879 == 0f))) {
                        let _e5887 = bitcast<f32>(_e5870);
                        if (!((abs(_e5887) <= 1e30f)) | (!((abs(_e5879) <= 1e30f)) | (!((abs(_e5871) <= 1e30f)) | (_e5887 == 0f)))) {
                            tz_u002e_sroa_u002e_0_u002e_0_ = _e5827;
                            ty_u002e_sroa_u002e_0_u002e_0_ = _e5819;
                            tx_u002e_sroa_u002e_0_u002e_0_ = _e5811;
                            unnamed = true;
                            rw_u002e_sroa_u002e_0_u002e_0_ = _e5855;
                            rz_u002e_sroa_u002e_0_u002e_0_ = _e5848;
                            ry_u002e_sroa_u002e_0_u002e_0_ = _e5841;
                            rx_u002e_sroa_u002e_0_u002e_0_ = _e5834;
                        } else {
                            tz_u002e_sroa_u002e_0_u002e_0_ = (_e5827 / _e5887);
                            ty_u002e_sroa_u002e_0_u002e_0_ = (_e5819 / _e5879);
                            tx_u002e_sroa_u002e_0_u002e_0_ = (_e5811 / _e5871);
                            unnamed = false;
                            rw_u002e_sroa_u002e_0_u002e_0_ = _e5855;
                            rz_u002e_sroa_u002e_0_u002e_0_ = _e5848;
                            ry_u002e_sroa_u002e_0_u002e_0_ = _e5841;
                            rx_u002e_sroa_u002e_0_u002e_0_ = _e5834;
                        }
                    } else {
                        tz_u002e_sroa_u002e_0_u002e_0_ = _e5827;
                        ty_u002e_sroa_u002e_0_u002e_0_ = _e5819;
                        tx_u002e_sroa_u002e_0_u002e_0_ = _e5811;
                        unnamed = true;
                        rw_u002e_sroa_u002e_0_u002e_0_ = _e5855;
                        rz_u002e_sroa_u002e_0_u002e_0_ = _e5848;
                        ry_u002e_sroa_u002e_0_u002e_0_ = _e5841;
                        rx_u002e_sroa_u002e_0_u002e_0_ = _e5834;
                    }
                } else {
                    tz_u002e_sroa_u002e_0_u002e_0_ = _e5827;
                    ty_u002e_sroa_u002e_0_u002e_0_ = _e5819;
                    tx_u002e_sroa_u002e_0_u002e_0_ = _e5811;
                    unnamed = true;
                    rw_u002e_sroa_u002e_0_u002e_0_ = _e5855;
                    rz_u002e_sroa_u002e_0_u002e_0_ = _e5848;
                    ry_u002e_sroa_u002e_0_u002e_0_ = _e5841;
                    rx_u002e_sroa_u002e_0_u002e_0_ = _e5834;
                }
            }
            let _e5945 = tz_u002e_sroa_u002e_0_u002e_0_;
            let _e5947 = ty_u002e_sroa_u002e_0_u002e_0_;
            let _e5949 = tx_u002e_sroa_u002e_0_u002e_0_;
            let _e5951 = unnamed;
            let _e5953 = rw_u002e_sroa_u002e_0_u002e_0_;
            let _e5955 = rz_u002e_sroa_u002e_0_u002e_0_;
            let _e5957 = ry_u002e_sroa_u002e_0_u002e_0_;
            let _e5959 = rx_u002e_sroa_u002e_0_u002e_0_;
            let _e5967 = !((abs(_e5949) <= 1e30f));
            let _e5971 = !((abs(_e5947) <= 1e30f));
            let _e5975 = !((abs(_e5945) <= 1e30f));
            let _e6010 = storage_0_2_[(_e5678 + 30u)];
            let _e6011 = bitcast<f32>(_e6010);
            let _e6019 = select(_e6011, 0f, (_e6011 < 0f));
            if (_e5951 | select(_e5967, true, select(_e5971, true, select(_e5975, true, select(!((abs(_e5959) <= 1e30f)), true, select(!((abs(_e5957) <= 1e30f)), true, select(!((abs(_e5955) <= 1e30f)), true, select(!((abs(_e5953) <= 1e30f)), true, select(_e5967, true, select(_e5971, true, _e5975)))))))))) {
                weight_u002e_sroa_u002e_0_u002e_1_ = 0f;
                tz_u002e_sroa_u002e_0_u002e_2_ = 0f;
                ty_u002e_sroa_u002e_0_u002e_2_ = 0f;
                tx_u002e_sroa_u002e_0_u002e_2_ = 0f;
                rw_u002e_sroa_u002e_0_u002e_1_ = 1f;
                rz_u002e_sroa_u002e_0_u002e_1_ = 0f;
                ry_u002e_sroa_u002e_0_u002e_1_ = 0f;
                rx_u002e_sroa_u002e_0_u002e_1_ = 0f;
            } else {
                weight_u002e_sroa_u002e_0_u002e_1_ = select(select(_e6019, 1f, (_e6019 > 1f)), 0f, !((abs(_e6011) <= 1e30f)));
                tz_u002e_sroa_u002e_0_u002e_2_ = _e5945;
                ty_u002e_sroa_u002e_0_u002e_2_ = _e5947;
                tx_u002e_sroa_u002e_0_u002e_2_ = _e5949;
                rw_u002e_sroa_u002e_0_u002e_1_ = _e5953;
                rz_u002e_sroa_u002e_0_u002e_1_ = _e5955;
                ry_u002e_sroa_u002e_0_u002e_1_ = _e5957;
                rx_u002e_sroa_u002e_0_u002e_1_ = _e5959;
            }
            let _e6052 = weight_u002e_sroa_u002e_0_u002e_1_;
            let _e6054 = tz_u002e_sroa_u002e_0_u002e_2_;
            let _e6056 = ty_u002e_sroa_u002e_0_u002e_2_;
            let _e6058 = tx_u002e_sroa_u002e_0_u002e_2_;
            let _e6060 = rw_u002e_sroa_u002e_0_u002e_1_;
            let _e6062 = rz_u002e_sroa_u002e_0_u002e_1_;
            let _e6064 = ry_u002e_sroa_u002e_0_u002e_1_;
            let _e6066 = rx_u002e_sroa_u002e_0_u002e_1_;
            let _e6068 = (_e5681 * 12u);
            storage_0_4_[_e6068] = bitcast<u32>(_e6058);
            storage_0_4_[(_e6068 | 1u)] = bitcast<u32>(_e6056);
            storage_0_4_[(_e6068 | 2u)] = bitcast<u32>(_e6054);
            storage_0_4_[(_e6068 + 4u)] = bitcast<u32>(_e6066);
            storage_0_4_[(_e6068 + 5u)] = bitcast<u32>(_e6064);
            storage_0_4_[(_e6068 + 6u)] = bitcast<u32>(_e6062);
            storage_0_4_[(_e6068 + 7u)] = bitcast<u32>(_e6060);
            storage_0_4_[(_e6068 + 8u)] = bitcast<u32>(_e6052);
        }
        let _e6108 = (_e5667 + 1u);
        if (_e6108 == _e7) {
            break;
        } else {
            sroa_u002e_0_u002e_08_ = _e6108;
            continue;
        }
    }
    return;
}
