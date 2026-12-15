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
    var _44_u002e_sink: f32;
    var _47_u002e_sink: f32;
    var diff0_u002e_sroa_u002e_0_u002e_0_: f32;
    var diff0_u002e_sroa_u002e_5_u002e_0_: f32;
    var diff0_u002e_sroa_u002e_7_u002e_0_: f32;
    var diff_u002e_sroa_u002e_0_u002e_0_: f32;
    var diff_u002e_sroa_u002e_5_u002e_0_: f32;
    var diff_u002e_sroa_u002e_7_u002e_0_: f32;
    var dra: array<u32, 3>;
    var dra0_: array<u32, 3>;
    var dual: array<u32, 50>;
    var lam: array<u32, 3>;
    var lam_u002e_sroa_u002e_0_u002e_0_: f32;
    var lam_u002e_sroa_u002e_10_u002e_0_: f32;
    var lam_u002e_sroa_u002e_6_u002e_0_: f32;
    var lane_u002e_sroa_u002e_0_u002e_0_: u32;
    var pen: array<u32, 3>;
    var pen_u002e_sroa_u002e_0_u002e_0_: f32;
    var pen_u002e_sroa_u002e_10_u002e_0_: f32;
    var pen_u002e_sroa_u002e_6_u002e_0_: f32;
    var ra: array<u32, 3>;
    var ra0_: array<u32, 3>;
    var rb: array<u32, 3>;
    var rb0_: array<u32, 3>;
    var spin_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_1: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_1: f32;
    var spin_u002e_sroa_u002e_6_u002e_0_: f32;
    var spin_u002e_sroa_u002e_6_u002e_0_1: f32;

    let _e14 = uniform_struct_0_4_.f1_;
    if (global_invocation_id.x < _e14) {
    } else {
        return;
    }
    let _e18 = uniform_struct_0_4_.f3_;
    let _e21 = (_e18 + (global_invocation_id.x << 5u));
    let _e24 = storage_0_7_[_e21];
    let _e25 = u32(_e24);
    let _e30 = storage_0_7_[(_e21 + 1u)];
    let _e31 = u32(_e30);
    let _e33 = (_e25 * 36u);
    let _e35 = (_e25 << 3u);
    let _e38 = storage_0_6_[_e35];
    let _e43 = storage_0_6_[(_e35 | 1u)];
    let _e48 = storage_0_6_[(_e35 | 2u)];
    let _e53 = storage_0_0_[(_e33 + 24u)];
    let _e58 = storage_0_0_[(_e33 + 25u)];
    let _e63 = storage_0_0_[(_e33 + 26u)];
    let _e68 = storage_0_6_[(_e35 | 4u)];
    let _e73 = storage_0_6_[(_e35 | 5u)];
    let _e78 = storage_0_6_[(_e35 | 6u)];
    let _e83 = storage_0_6_[(_e35 | 7u)];
    let _e88 = storage_0_0_[(_e33 + 28u)];
    let _e93 = storage_0_0_[(_e33 + 29u)];
    let _e98 = storage_0_0_[(_e33 + 30u)];
    let _e103 = storage_0_0_[(_e33 + 31u)];
    let _e111 = ((_e78 * _e93) + (((_e68 * _e103) - (_e83 * _e88)) - (_e73 * _e98)));
    let _e118 = ((((_e68 * _e98) - (_e83 * _e93)) + (_e73 * _e103)) - (_e78 * _e88));
    let _e125 = ((_e78 * _e103) + ((_e73 * _e88) + ((_e68 * -(_e93)) - (_e83 * _e98))));
    let _e134 = (((_e78 * _e98) + ((_e73 * _e93) + ((_e68 * _e88) + (_e83 * _e103)))) < 0f);
    let _e138 = select(_e125, -(_e125), _e134);
    let _e139 = select(_e118, -(_e118), _e134);
    let _e140 = select(_e111, -(_e111), _e134);
    let _e142 = length(vec3<f32>(_e140, _e139, _e138));
    if (_e142 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_ = 0f;
    } else {
        let _e159 = ((1.5707964f - acos(select(_e142, 1f, (_e142 > 1f)))) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_ = ((_e140 * _e159) / _e142);
        spin_u002e_sroa_u002e_5_u002e_0_ = ((_e139 * _e159) / _e142);
        spin_u002e_sroa_u002e_6_u002e_0_ = ((_e138 * _e159) / _e142);
    }
    let _e170 = spin_u002e_sroa_u002e_0_u002e_0_;
    let _e172 = spin_u002e_sroa_u002e_5_u002e_0_;
    let _e174 = spin_u002e_sroa_u002e_6_u002e_0_;
    let _e176 = (_e31 * 36u);
    let _e178 = (_e31 << 3u);
    let _e181 = storage_0_6_[_e178];
    let _e186 = storage_0_6_[(_e178 | 1u)];
    let _e191 = storage_0_6_[(_e178 | 2u)];
    let _e196 = storage_0_0_[(_e176 + 24u)];
    let _e201 = storage_0_0_[(_e176 + 25u)];
    let _e206 = storage_0_0_[(_e176 + 26u)];
    let _e211 = storage_0_6_[(_e178 | 4u)];
    let _e216 = storage_0_6_[(_e178 | 5u)];
    let _e221 = storage_0_6_[(_e178 | 6u)];
    let _e226 = storage_0_6_[(_e178 | 7u)];
    let _e231 = storage_0_0_[(_e176 + 28u)];
    let _e236 = storage_0_0_[(_e176 + 29u)];
    let _e241 = storage_0_0_[(_e176 + 30u)];
    let _e246 = storage_0_0_[(_e176 + 31u)];
    let _e254 = ((_e221 * _e236) + (((_e211 * _e246) - (_e226 * _e231)) - (_e216 * _e241)));
    let _e261 = ((((_e211 * _e241) - (_e226 * _e236)) + (_e216 * _e246)) - (_e221 * _e231));
    let _e268 = ((_e221 * _e246) + ((_e216 * _e231) + ((_e211 * -(_e236)) - (_e226 * _e241))));
    let _e277 = (((_e221 * _e241) + ((_e216 * _e236) + ((_e211 * _e231) + (_e226 * _e246)))) < 0f);
    let _e281 = select(_e268, -(_e268), _e277);
    let _e282 = select(_e261, -(_e261), _e277);
    let _e283 = select(_e254, -(_e254), _e277);
    let _e285 = length(vec3<f32>(_e283, _e282, _e281));
    if (_e285 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_1 = 0f;
    } else {
        let _e302 = ((1.5707964f - acos(select(_e285, 1f, (_e285 > 1f)))) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_1 = ((_e283 * _e302) / _e285);
        spin_u002e_sroa_u002e_5_u002e_0_1 = ((_e282 * _e302) / _e285);
        spin_u002e_sroa_u002e_6_u002e_0_1 = ((_e281 * _e302) / _e285);
    }
    let _e313 = spin_u002e_sroa_u002e_0_u002e_0_1;
    let _e315 = spin_u002e_sroa_u002e_5_u002e_0_1;
    let _e317 = spin_u002e_sroa_u002e_6_u002e_0_1;
    let _e322 = storage_0_7_[(_e21 + 4u)];
    let _e327 = storage_0_7_[(_e21 + 5u)];
    let _e332 = storage_0_7_[(_e21 + 6u)];
    let _e337 = storage_0_7_[(_e21 + 7u)];
    let _e342 = storage_0_7_[(_e21 + 8u)];
    let _e347 = storage_0_7_[(_e21 + 9u)];
    let _e352 = storage_0_7_[(_e21 + 10u)];
    let _e357 = storage_0_7_[(_e21 + 11u)];
    let _e362 = storage_0_7_[(_e21 + 12u)];
    let _e367 = storage_0_7_[(_e21 + 13u)];
    let _e372 = storage_0_7_[(_e21 + 14u)];
    let _e377 = storage_0_7_[(_e21 + 15u)];
    let _e382 = storage_0_7_[(_e21 + 16u)];
    let _e387 = storage_0_7_[(_e21 + 2u)];
    dual[(0u + 4u)] = bitcast<u32>(_e68);
    dual[(0u + 5u)] = bitcast<u32>(_e73);
    dual[(0u + 6u)] = bitcast<u32>(_e78);
    dual[(0u + 7u)] = bitcast<u32>(_e83);
    dual[(0u + 8u)] = bitcast<u32>(_e88);
    dual[(0u + 9u)] = bitcast<u32>(_e93);
    dual[(0u + 10u)] = bitcast<u32>(_e98);
    dual[(0u + 11u)] = bitcast<u32>(_e103);
    dual[(0u + 12u)] = bitcast<u32>(_e38);
    dual[(0u + 13u)] = bitcast<u32>(_e43);
    dual[(0u + 14u)] = bitcast<u32>(_e48);
    dual[(0u + 15u)] = bitcast<u32>(_e53);
    dual[(0u + 16u)] = bitcast<u32>(_e58);
    dual[(0u + 17u)] = bitcast<u32>(_e63);
    dual[(0u + 18u)] = bitcast<u32>(_e170);
    dual[(0u + 19u)] = bitcast<u32>(_e172);
    dual[(0u + 20u)] = bitcast<u32>(_e174);
    dual[(0u + 21u)] = bitcast<u32>(_e211);
    dual[(0u + 22u)] = bitcast<u32>(_e216);
    dual[(0u + 23u)] = bitcast<u32>(_e221);
    dual[(0u + 24u)] = bitcast<u32>(_e226);
    dual[(0u + 25u)] = bitcast<u32>(_e231);
    dual[(0u + 26u)] = bitcast<u32>(_e236);
    dual[(0u + 27u)] = bitcast<u32>(_e241);
    dual[(0u + 28u)] = bitcast<u32>(_e246);
    dual[(0u + 29u)] = bitcast<u32>(_e181);
    dual[(0u + 30u)] = bitcast<u32>(_e186);
    dual[(0u + 31u)] = bitcast<u32>(_e191);
    dual[(0u + 32u)] = bitcast<u32>(_e196);
    dual[(0u + 33u)] = bitcast<u32>(_e201);
    dual[(0u + 34u)] = bitcast<u32>(_e206);
    dual[(0u + 35u)] = bitcast<u32>(_e313);
    dual[(0u + 36u)] = bitcast<u32>(_e315);
    dual[(0u + 37u)] = bitcast<u32>(_e317);
    dual[(0u + 38u)] = _e25;
    dual[(0u + 39u)] = _e31;
    dual[(0u + 40u)] = bitcast<u32>(_e322);
    dual[(0u + 41u)] = bitcast<u32>(_e327);
    dual[(0u + 42u)] = bitcast<u32>(_e332);
    dual[(0u + 43u)] = bitcast<u32>(_e337);
    dual[(0u + 44u)] = bitcast<u32>(_e342);
    dual[(0u + 45u)] = bitcast<u32>(_e347);
    dual[(0u + 46u)] = bitcast<u32>(_e352);
    dual[(0u + 47u)] = bitcast<u32>(_e357);
    dual[(0u + 48u)] = bitcast<u32>(_e362);
    dual[0u] = bitcast<u32>(_e367);
    dual[(0u + 1u)] = bitcast<u32>(_e372);
    dual[(0u + 2u)] = bitcast<u32>(_e377);
    dual[(0u + 3u)] = bitcast<u32>(_e382);
    dual[(0u + 49u)] = bitcast<u32>(_e387);
    let _e638 = ((_e83 * _e322) + ((_e73 * _e332) - (_e78 * _e327)));
    let _e643 = ((_e83 * _e327) + ((_e78 * _e322) - (_e68 * _e332)));
    let _e648 = (((_e68 * _e327) - (_e73 * _e322)) + (_e83 * _e332));
    ra[0u] = bitcast<u32>((_e322 + (((_e73 * _e648) - (_e78 * _e643)) * 2f)));
    ra[(0u + 1u)] = bitcast<u32>((_e327 + (((_e78 * _e638) - (_e68 * _e648)) * 2f)));
    ra[(0u + 2u)] = bitcast<u32>((_e332 + (((_e68 * _e643) - (_e73 * _e638)) * 2f)));
    let _e684 = ((_e226 * _e337) + ((_e216 * _e347) - (_e221 * _e342)));
    let _e689 = ((_e226 * _e342) + ((_e221 * _e337) - (_e211 * _e347)));
    let _e694 = (((_e211 * _e342) - (_e216 * _e337)) + (_e226 * _e347));
    rb[0u] = bitcast<u32>((_e337 + (((_e216 * _e694) - (_e221 * _e689)) * 2f)));
    rb[(0u + 1u)] = bitcast<u32>((_e342 + (((_e221 * _e684) - (_e211 * _e694)) * 2f)));
    rb[(0u + 2u)] = bitcast<u32>((_e347 + (((_e211 * _e689) - (_e216 * _e684)) * 2f)));
    let _e730 = ((_e103 * _e322) + ((_e93 * _e332) - (_e98 * _e327)));
    let _e735 = ((_e103 * _e327) + ((_e98 * _e322) - (_e88 * _e332)));
    let _e740 = (((_e88 * _e327) - (_e93 * _e322)) + (_e103 * _e332));
    ra0_[0u] = bitcast<u32>((_e322 + (((_e93 * _e740) - (_e98 * _e735)) * 2f)));
    ra0_[(0u + 1u)] = bitcast<u32>((_e327 + (((_e98 * _e730) - (_e88 * _e740)) * 2f)));
    ra0_[(0u + 2u)] = bitcast<u32>((_e332 + (((_e88 * _e735) - (_e93 * _e730)) * 2f)));
    let _e776 = ((_e246 * _e337) + ((_e236 * _e347) - (_e241 * _e342)));
    let _e781 = ((_e246 * _e342) + ((_e241 * _e337) - (_e231 * _e347)));
    let _e786 = (((_e231 * _e342) - (_e236 * _e337)) + (_e246 * _e347));
    rb0_[0u] = bitcast<u32>((_e337 + (((_e236 * _e786) - (_e241 * _e781)) * 2f)));
    rb0_[(0u + 1u)] = bitcast<u32>((_e342 + (((_e241 * _e776) - (_e231 * _e786)) * 2f)));
    rb0_[(0u + 2u)] = bitcast<u32>((_e347 + (((_e231 * _e781) - (_e236 * _e776)) * 2f)));
    let _e822 = ((_e83 * _e352) + ((_e73 * _e362) - (_e78 * _e357)));
    let _e827 = ((_e83 * _e357) + ((_e78 * _e352) - (_e68 * _e362)));
    let _e832 = (((_e68 * _e357) - (_e73 * _e352)) + (_e83 * _e362));
    dra[0u] = bitcast<u32>((_e352 + (((_e73 * _e832) - (_e78 * _e827)) * 2f)));
    dra[(0u + 1u)] = bitcast<u32>((_e357 + (((_e78 * _e822) - (_e68 * _e832)) * 2f)));
    dra[(0u + 2u)] = bitcast<u32>((_e362 + (((_e68 * _e827) - (_e73 * _e822)) * 2f)));
    let _e868 = ((_e103 * _e352) + ((_e93 * _e362) - (_e98 * _e357)));
    let _e873 = ((_e103 * _e357) + ((_e98 * _e352) - (_e88 * _e362)));
    let _e878 = (((_e88 * _e357) - (_e93 * _e352)) + (_e103 * _e362));
    dra0_[0u] = bitcast<u32>((_e352 + (((_e93 * _e878) - (_e98 * _e873)) * 2f)));
    dra0_[(0u + 1u)] = bitcast<u32>((_e357 + (((_e98 * _e868) - (_e88 * _e878)) * 2f)));
    dra0_[(0u + 2u)] = bitcast<u32>((_e362 + (((_e88 * _e873) - (_e93 * _e868)) * 2f)));
    let _e911 = (_e21 + 17u);
    let _e914 = storage_0_7_[_e911];
    let _e919 = storage_0_7_[(_e21 + 18u)];
    let _e924 = storage_0_7_[(_e21 + 19u)];
    lam[0u] = bitcast<u32>(_e914);
    lam[(0u + 1u)] = bitcast<u32>(_e919);
    lam[(0u + 2u)] = bitcast<u32>(_e924);
    let _e939 = (_e21 + 20u);
    let _e942 = storage_0_7_[_e939];
    let _e947 = storage_0_7_[(_e21 + 21u)];
    let _e952 = storage_0_7_[(_e21 + 22u)];
    pen[0u] = bitcast<u32>(_e942);
    pen[(0u + 1u)] = bitcast<u32>(_e947);
    pen[(0u + 2u)] = bitcast<u32>(_e952);
    lane_u002e_sroa_u002e_0_u002e_0_ = 0u;
    loop {
        let _e979 = lane_u002e_sroa_u002e_0_u002e_0_;
        let _e983 = dual[((0u + 12u) + _e979)];
        let _e988 = ra[(0u + _e979)];
        let _e994 = dual[((0u + 29u) + _e979)];
        let _e1000 = rb[(0u + _e979)];
        let _e1002 = (((bitcast<f32>(_e983) + bitcast<f32>(_e988)) - bitcast<f32>(_e994)) - bitcast<f32>(_e1000));
        let _e1006 = dual[((0u + 15u) + _e979)];
        let _e1011 = ra0_[(0u + _e979)];
        let _e1017 = dual[((0u + 32u) + _e979)];
        let _e1023 = rb0_[(0u + _e979)];
        let _e1025 = (((bitcast<f32>(_e1006) + bitcast<f32>(_e1011)) - bitcast<f32>(_e1017)) - bitcast<f32>(_e1023));
        if (_e387 > 0.5f) {
            let _e1029 = dra[(0u + _e979)];
            let _e1035 = dra0_[(0u + _e979)];
            _47_u002e_sink = (_e1025 + bitcast<f32>(_e1035));
            _44_u002e_sink = (_e1002 + bitcast<f32>(_e1029));
        } else {
            _47_u002e_sink = _e1025;
            _44_u002e_sink = _e1002;
        }
        let _e1043 = _47_u002e_sink;
        let _e1045 = _44_u002e_sink;
        let _e1048 = (_e1045 - (_e1043 * 0.99f));
        if !((abs(_e1048) >= 0.0000001f)) {
        } else {
            let _e1053 = (0u + _e979);
            let _e1056 = pen[_e1053];
            let _e1057 = bitcast<f32>(_e1056);
            let _e1059 = (0u + _e979);
            let _e1062 = lam[_e1059];
            lam[_e1059] = bitcast<u32>((bitcast<f32>(_e1062) + (_e1048 * _e1057)));
            pen[_e1053] = bitcast<u32>(min((_e1057 + (abs(_e1048) * 10000f)), 10000000000f));
        }
        let _e1081 = lam[(0u + _e979)];
        storage_0_7_[(_e979 + _e911)] = bitcast<f32>(_e1081);
        let _e1089 = pen[(0u + _e979)];
        storage_0_7_[(_e979 + _e939)] = bitcast<f32>(_e1089);
        let _e1094 = (_e979 + 1u);
        if (_e1094 == 3u) {
            break;
        } else {
            lane_u002e_sroa_u002e_0_u002e_0_ = _e1094;
            continue;
        }
    }
    if !((_e387 <= 0.5f)) {
        let _e1107 = ((_e78 * _e216) + (((_e83 * _e211) - (_e68 * _e226)) - (_e73 * _e221)));
        let _e1114 = ((((_e83 * _e216) + (_e68 * _e221)) - (_e73 * _e226)) - (_e78 * _e211));
        let _e1121 = (((_e73 * _e211) + ((_e83 * _e221) - (_e68 * _e216))) - (_e78 * _e226));
        let _e1128 = ((_e78 * _e221) + ((_e73 * _e216) + ((_e68 * _e211) + (_e83 * _e226))));
        let _e1135 = ((_e98 * _e236) + (((_e103 * _e231) - (_e88 * _e246)) - (_e93 * _e241)));
        let _e1142 = ((((_e103 * _e236) + (_e88 * _e241)) - (_e93 * _e246)) - (_e98 * _e231));
        let _e1149 = (((_e93 * _e231) + ((_e103 * _e241) - (_e88 * _e236))) - (_e98 * _e246));
        let _e1156 = ((_e98 * _e241) + ((_e93 * _e236) + ((_e88 * _e231) + (_e103 * _e246))));
        let _e1157 = -(_e372);
        let _e1164 = ((_e1121 * _e372) + (((_e1107 * _e382) - (_e1128 * _e367)) - (_e1114 * _e377)));
        let _e1171 = ((((_e1107 * _e377) - (_e1128 * _e372)) + (_e1114 * _e382)) - (_e1121 * _e367));
        let _e1178 = ((_e1121 * _e382) + ((_e1114 * _e367) + ((_e1107 * _e1157) - (_e1128 * _e377))));
        let _e1187 = (((_e1121 * _e377) + ((_e1114 * _e372) + ((_e1107 * _e367) + (_e1128 * _e382)))) < 0f);
        let _e1191 = select(_e1178, -(_e1178), _e1187);
        let _e1192 = select(_e1171, -(_e1171), _e1187);
        let _e1193 = select(_e1164, -(_e1164), _e1187);
        let _e1195 = length(vec3<f32>(_e1193, _e1192, _e1191));
        if (_e1195 < 0.000000001f) {
            diff_u002e_sroa_u002e_7_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_0_u002e_0_ = 0f;
        } else {
            let _e1212 = ((1.5707964f - acos(select(_e1195, 1f, (_e1195 > 1f)))) * 2f);
            diff_u002e_sroa_u002e_7_u002e_0_ = ((_e1191 * _e1212) / _e1195);
            diff_u002e_sroa_u002e_5_u002e_0_ = ((_e1192 * _e1212) / _e1195);
            diff_u002e_sroa_u002e_0_u002e_0_ = ((_e1193 * _e1212) / _e1195);
        }
        let _e1223 = diff_u002e_sroa_u002e_7_u002e_0_;
        let _e1225 = diff_u002e_sroa_u002e_5_u002e_0_;
        let _e1227 = diff_u002e_sroa_u002e_0_u002e_0_;
        let _e1234 = ((_e1149 * _e372) + (((_e1135 * _e382) - (_e1156 * _e367)) - (_e1142 * _e377)));
        let _e1241 = ((((_e1135 * _e377) - (_e1156 * _e372)) + (_e1142 * _e382)) - (_e1149 * _e367));
        let _e1248 = ((_e1149 * _e382) + ((_e1142 * _e367) + ((_e1135 * _e1157) - (_e1156 * _e377))));
        let _e1257 = (((_e1149 * _e377) + ((_e1142 * _e372) + ((_e1135 * _e367) + (_e1156 * _e382)))) < 0f);
        let _e1261 = select(_e1248, -(_e1248), _e1257);
        let _e1262 = select(_e1241, -(_e1241), _e1257);
        let _e1263 = select(_e1234, -(_e1234), _e1257);
        let _e1265 = length(vec3<f32>(_e1263, _e1262, _e1261));
        if (_e1265 < 0.000000001f) {
            diff0_u002e_sroa_u002e_7_u002e_0_ = 0f;
            diff0_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff0_u002e_sroa_u002e_0_u002e_0_ = 0f;
        } else {
            let _e1282 = ((1.5707964f - acos(select(_e1265, 1f, (_e1265 > 1f)))) * 2f);
            diff0_u002e_sroa_u002e_7_u002e_0_ = (((_e1261 * _e1282) / _e1265) * 0.99f);
            diff0_u002e_sroa_u002e_5_u002e_0_ = (((_e1262 * _e1282) / _e1265) * 0.99f);
            diff0_u002e_sroa_u002e_0_u002e_0_ = (((_e1263 * _e1282) / _e1265) * 0.99f);
        }
        let _e1299 = diff0_u002e_sroa_u002e_7_u002e_0_;
        let _e1301 = diff0_u002e_sroa_u002e_5_u002e_0_;
        let _e1303 = diff0_u002e_sroa_u002e_0_u002e_0_;
        let _e1305 = (_e21 + 23u);
        let _e1308 = storage_0_7_[_e1305];
        let _e1313 = storage_0_7_[(_e21 + 24u)];
        let _e1318 = storage_0_7_[(_e21 + 25u)];
        let _e1320 = (_e21 + 26u);
        let _e1323 = storage_0_7_[_e1320];
        let _e1328 = storage_0_7_[(_e21 + 27u)];
        let _e1333 = storage_0_7_[(_e21 + 28u)];
        let _e1334 = (_e1227 - _e1303);
        if !((abs(_e1334) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_0_u002e_0_ = _e1308;
            pen_u002e_sroa_u002e_0_u002e_0_ = _e1323;
        } else {
            lam_u002e_sroa_u002e_0_u002e_0_ = (_e1308 + (_e1334 * _e1323));
            pen_u002e_sroa_u002e_0_u002e_0_ = min((_e1323 + (abs(_e1334) * 100f)), 10000000000f);
        }
        let _e1352 = lam_u002e_sroa_u002e_0_u002e_0_;
        let _e1354 = pen_u002e_sroa_u002e_0_u002e_0_;
        storage_0_7_[_e1305] = _e1352;
        storage_0_7_[_e1320] = _e1354;
        let _e1359 = (_e1225 - _e1301);
        if !((abs(_e1359) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_6_u002e_0_ = _e1313;
            pen_u002e_sroa_u002e_6_u002e_0_ = _e1328;
        } else {
            lam_u002e_sroa_u002e_6_u002e_0_ = (_e1313 + (_e1359 * _e1328));
            pen_u002e_sroa_u002e_6_u002e_0_ = min((_e1328 + (abs(_e1359) * 100f)), 10000000000f);
        }
        let _e1377 = lam_u002e_sroa_u002e_6_u002e_0_;
        let _e1379 = pen_u002e_sroa_u002e_6_u002e_0_;
        storage_0_7_[(_e21 + 24u)] = _e1377;
        storage_0_7_[(_e21 + 27u)] = _e1379;
        let _e1388 = (_e1223 - _e1299);
        if !((abs(_e1388) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_10_u002e_0_ = _e1318;
            pen_u002e_sroa_u002e_10_u002e_0_ = _e1333;
        } else {
            lam_u002e_sroa_u002e_10_u002e_0_ = (_e1318 + (_e1388 * _e1333));
            pen_u002e_sroa_u002e_10_u002e_0_ = min((_e1333 + (abs(_e1388) * 100f)), 10000000000f);
        }
        let _e1406 = lam_u002e_sroa_u002e_10_u002e_0_;
        let _e1408 = pen_u002e_sroa_u002e_10_u002e_0_;
        storage_0_7_[(_e21 + 25u)] = _e1406;
        storage_0_7_[(_e21 + 28u)] = _e1408;
    }
    return;
}
