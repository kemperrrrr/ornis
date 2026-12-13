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
    var dual: array<u32, 48>;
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
    dual[(0u + 38u)] = bitcast<u32>(_e322);
    dual[(0u + 39u)] = bitcast<u32>(_e327);
    dual[(0u + 40u)] = bitcast<u32>(_e332);
    dual[(0u + 41u)] = bitcast<u32>(_e337);
    dual[(0u + 42u)] = bitcast<u32>(_e342);
    dual[(0u + 43u)] = bitcast<u32>(_e347);
    dual[(0u + 44u)] = bitcast<u32>(_e352);
    dual[(0u + 45u)] = bitcast<u32>(_e357);
    dual[(0u + 46u)] = bitcast<u32>(_e362);
    dual[0u] = bitcast<u32>(_e367);
    dual[(0u + 1u)] = bitcast<u32>(_e372);
    dual[(0u + 2u)] = bitcast<u32>(_e377);
    dual[(0u + 3u)] = bitcast<u32>(_e382);
    dual[(0u + 47u)] = bitcast<u32>(_e387);
    let _e630 = ((_e83 * _e322) + ((_e73 * _e332) - (_e78 * _e327)));
    let _e635 = ((_e83 * _e327) + ((_e78 * _e322) - (_e68 * _e332)));
    let _e640 = (((_e68 * _e327) - (_e73 * _e322)) + (_e83 * _e332));
    ra[0u] = bitcast<u32>((_e322 + (((_e73 * _e640) - (_e78 * _e635)) * 2f)));
    ra[(0u + 1u)] = bitcast<u32>((_e327 + (((_e78 * _e630) - (_e68 * _e640)) * 2f)));
    ra[(0u + 2u)] = bitcast<u32>((_e332 + (((_e68 * _e635) - (_e73 * _e630)) * 2f)));
    let _e676 = ((_e226 * _e337) + ((_e216 * _e347) - (_e221 * _e342)));
    let _e681 = ((_e226 * _e342) + ((_e221 * _e337) - (_e211 * _e347)));
    let _e686 = (((_e211 * _e342) - (_e216 * _e337)) + (_e226 * _e347));
    rb[0u] = bitcast<u32>((_e337 + (((_e216 * _e686) - (_e221 * _e681)) * 2f)));
    rb[(0u + 1u)] = bitcast<u32>((_e342 + (((_e221 * _e676) - (_e211 * _e686)) * 2f)));
    rb[(0u + 2u)] = bitcast<u32>((_e347 + (((_e211 * _e681) - (_e216 * _e676)) * 2f)));
    let _e722 = ((_e103 * _e322) + ((_e93 * _e332) - (_e98 * _e327)));
    let _e727 = ((_e103 * _e327) + ((_e98 * _e322) - (_e88 * _e332)));
    let _e732 = (((_e88 * _e327) - (_e93 * _e322)) + (_e103 * _e332));
    ra0_[0u] = bitcast<u32>((_e322 + (((_e93 * _e732) - (_e98 * _e727)) * 2f)));
    ra0_[(0u + 1u)] = bitcast<u32>((_e327 + (((_e98 * _e722) - (_e88 * _e732)) * 2f)));
    ra0_[(0u + 2u)] = bitcast<u32>((_e332 + (((_e88 * _e727) - (_e93 * _e722)) * 2f)));
    let _e768 = ((_e246 * _e337) + ((_e236 * _e347) - (_e241 * _e342)));
    let _e773 = ((_e246 * _e342) + ((_e241 * _e337) - (_e231 * _e347)));
    let _e778 = (((_e231 * _e342) - (_e236 * _e337)) + (_e246 * _e347));
    rb0_[0u] = bitcast<u32>((_e337 + (((_e236 * _e778) - (_e241 * _e773)) * 2f)));
    rb0_[(0u + 1u)] = bitcast<u32>((_e342 + (((_e241 * _e768) - (_e231 * _e778)) * 2f)));
    rb0_[(0u + 2u)] = bitcast<u32>((_e347 + (((_e231 * _e773) - (_e236 * _e768)) * 2f)));
    let _e814 = ((_e83 * _e352) + ((_e73 * _e362) - (_e78 * _e357)));
    let _e819 = ((_e83 * _e357) + ((_e78 * _e352) - (_e68 * _e362)));
    let _e824 = (((_e68 * _e357) - (_e73 * _e352)) + (_e83 * _e362));
    dra[0u] = bitcast<u32>((_e352 + (((_e73 * _e824) - (_e78 * _e819)) * 2f)));
    dra[(0u + 1u)] = bitcast<u32>((_e357 + (((_e78 * _e814) - (_e68 * _e824)) * 2f)));
    dra[(0u + 2u)] = bitcast<u32>((_e362 + (((_e68 * _e819) - (_e73 * _e814)) * 2f)));
    let _e860 = ((_e103 * _e352) + ((_e93 * _e362) - (_e98 * _e357)));
    let _e865 = ((_e103 * _e357) + ((_e98 * _e352) - (_e88 * _e362)));
    let _e870 = (((_e88 * _e357) - (_e93 * _e352)) + (_e103 * _e362));
    dra0_[0u] = bitcast<u32>((_e352 + (((_e93 * _e870) - (_e98 * _e865)) * 2f)));
    dra0_[(0u + 1u)] = bitcast<u32>((_e357 + (((_e98 * _e860) - (_e88 * _e870)) * 2f)));
    dra0_[(0u + 2u)] = bitcast<u32>((_e362 + (((_e88 * _e865) - (_e93 * _e860)) * 2f)));
    let _e903 = (_e21 + 17u);
    let _e906 = storage_0_7_[_e903];
    let _e911 = storage_0_7_[(_e21 + 18u)];
    let _e916 = storage_0_7_[(_e21 + 19u)];
    lam[0u] = bitcast<u32>(_e906);
    lam[(0u + 1u)] = bitcast<u32>(_e911);
    lam[(0u + 2u)] = bitcast<u32>(_e916);
    let _e931 = (_e21 + 20u);
    let _e934 = storage_0_7_[_e931];
    let _e939 = storage_0_7_[(_e21 + 21u)];
    let _e944 = storage_0_7_[(_e21 + 22u)];
    pen[0u] = bitcast<u32>(_e934);
    pen[(0u + 1u)] = bitcast<u32>(_e939);
    pen[(0u + 2u)] = bitcast<u32>(_e944);
    lane_u002e_sroa_u002e_0_u002e_0_ = 0u;
    loop {
        let _e971 = lane_u002e_sroa_u002e_0_u002e_0_;
        let _e975 = dual[((0u + 12u) + _e971)];
        let _e980 = ra[(0u + _e971)];
        let _e986 = dual[((0u + 29u) + _e971)];
        let _e992 = rb[(0u + _e971)];
        let _e994 = (((bitcast<f32>(_e975) + bitcast<f32>(_e980)) - bitcast<f32>(_e986)) - bitcast<f32>(_e992));
        let _e998 = dual[((0u + 15u) + _e971)];
        let _e1003 = ra0_[(0u + _e971)];
        let _e1009 = dual[((0u + 32u) + _e971)];
        let _e1015 = rb0_[(0u + _e971)];
        let _e1017 = (((bitcast<f32>(_e998) + bitcast<f32>(_e1003)) - bitcast<f32>(_e1009)) - bitcast<f32>(_e1015));
        if (_e387 > 0.5f) {
            let _e1021 = dra[(0u + _e971)];
            let _e1027 = dra0_[(0u + _e971)];
            _47_u002e_sink = (_e1017 + bitcast<f32>(_e1027));
            _44_u002e_sink = (_e994 + bitcast<f32>(_e1021));
        } else {
            _47_u002e_sink = _e1017;
            _44_u002e_sink = _e994;
        }
        let _e1035 = _47_u002e_sink;
        let _e1037 = _44_u002e_sink;
        let _e1040 = (_e1037 - (_e1035 * 0.99f));
        if !((abs(_e1040) >= 0.0000001f)) {
        } else {
            let _e1045 = (0u + _e971);
            let _e1048 = pen[_e1045];
            let _e1049 = bitcast<f32>(_e1048);
            let _e1051 = (0u + _e971);
            let _e1054 = lam[_e1051];
            lam[_e1051] = bitcast<u32>((bitcast<f32>(_e1054) + (_e1040 * _e1049)));
            pen[_e1045] = bitcast<u32>(min((_e1049 + (abs(_e1040) * 10000f)), 10000000000f));
        }
        let _e1073 = lam[(0u + _e971)];
        storage_0_7_[(_e971 + _e903)] = bitcast<f32>(_e1073);
        let _e1081 = pen[(0u + _e971)];
        storage_0_7_[(_e971 + _e931)] = bitcast<f32>(_e1081);
        let _e1086 = (_e971 + 1u);
        if (_e1086 == 3u) {
            break;
        } else {
            lane_u002e_sroa_u002e_0_u002e_0_ = _e1086;
            continue;
        }
    }
    if !((_e387 <= 0.5f)) {
        let _e1099 = ((_e78 * _e216) + (((_e83 * _e211) - (_e68 * _e226)) - (_e73 * _e221)));
        let _e1106 = ((((_e83 * _e216) + (_e68 * _e221)) - (_e73 * _e226)) - (_e78 * _e211));
        let _e1113 = (((_e73 * _e211) + ((_e83 * _e221) - (_e68 * _e216))) - (_e78 * _e226));
        let _e1120 = ((_e78 * _e221) + ((_e73 * _e216) + ((_e68 * _e211) + (_e83 * _e226))));
        let _e1127 = ((_e98 * _e236) + (((_e103 * _e231) - (_e88 * _e246)) - (_e93 * _e241)));
        let _e1134 = ((((_e103 * _e236) + (_e88 * _e241)) - (_e93 * _e246)) - (_e98 * _e231));
        let _e1141 = (((_e93 * _e231) + ((_e103 * _e241) - (_e88 * _e236))) - (_e98 * _e246));
        let _e1148 = ((_e98 * _e241) + ((_e93 * _e236) + ((_e88 * _e231) + (_e103 * _e246))));
        let _e1149 = -(_e372);
        let _e1156 = ((_e1113 * _e372) + (((_e1099 * _e382) - (_e1120 * _e367)) - (_e1106 * _e377)));
        let _e1163 = ((((_e1099 * _e377) - (_e1120 * _e372)) + (_e1106 * _e382)) - (_e1113 * _e367));
        let _e1170 = ((_e1113 * _e382) + ((_e1106 * _e367) + ((_e1099 * _e1149) - (_e1120 * _e377))));
        let _e1179 = (((_e1113 * _e377) + ((_e1106 * _e372) + ((_e1099 * _e367) + (_e1120 * _e382)))) < 0f);
        let _e1183 = select(_e1170, -(_e1170), _e1179);
        let _e1184 = select(_e1163, -(_e1163), _e1179);
        let _e1185 = select(_e1156, -(_e1156), _e1179);
        let _e1187 = length(vec3<f32>(_e1185, _e1184, _e1183));
        if (_e1187 < 0.000000001f) {
            diff_u002e_sroa_u002e_7_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_0_u002e_0_ = 0f;
        } else {
            let _e1204 = ((1.5707964f - acos(select(_e1187, 1f, (_e1187 > 1f)))) * 2f);
            diff_u002e_sroa_u002e_7_u002e_0_ = ((_e1183 * _e1204) / _e1187);
            diff_u002e_sroa_u002e_5_u002e_0_ = ((_e1184 * _e1204) / _e1187);
            diff_u002e_sroa_u002e_0_u002e_0_ = ((_e1185 * _e1204) / _e1187);
        }
        let _e1215 = diff_u002e_sroa_u002e_7_u002e_0_;
        let _e1217 = diff_u002e_sroa_u002e_5_u002e_0_;
        let _e1219 = diff_u002e_sroa_u002e_0_u002e_0_;
        let _e1226 = ((_e1141 * _e372) + (((_e1127 * _e382) - (_e1148 * _e367)) - (_e1134 * _e377)));
        let _e1233 = ((((_e1127 * _e377) - (_e1148 * _e372)) + (_e1134 * _e382)) - (_e1141 * _e367));
        let _e1240 = ((_e1141 * _e382) + ((_e1134 * _e367) + ((_e1127 * _e1149) - (_e1148 * _e377))));
        let _e1249 = (((_e1141 * _e377) + ((_e1134 * _e372) + ((_e1127 * _e367) + (_e1148 * _e382)))) < 0f);
        let _e1253 = select(_e1240, -(_e1240), _e1249);
        let _e1254 = select(_e1233, -(_e1233), _e1249);
        let _e1255 = select(_e1226, -(_e1226), _e1249);
        let _e1257 = length(vec3<f32>(_e1255, _e1254, _e1253));
        if (_e1257 < 0.000000001f) {
            diff0_u002e_sroa_u002e_7_u002e_0_ = 0f;
            diff0_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff0_u002e_sroa_u002e_0_u002e_0_ = 0f;
        } else {
            let _e1274 = ((1.5707964f - acos(select(_e1257, 1f, (_e1257 > 1f)))) * 2f);
            diff0_u002e_sroa_u002e_7_u002e_0_ = (((_e1253 * _e1274) / _e1257) * 0.99f);
            diff0_u002e_sroa_u002e_5_u002e_0_ = (((_e1254 * _e1274) / _e1257) * 0.99f);
            diff0_u002e_sroa_u002e_0_u002e_0_ = (((_e1255 * _e1274) / _e1257) * 0.99f);
        }
        let _e1291 = diff0_u002e_sroa_u002e_7_u002e_0_;
        let _e1293 = diff0_u002e_sroa_u002e_5_u002e_0_;
        let _e1295 = diff0_u002e_sroa_u002e_0_u002e_0_;
        let _e1297 = (_e21 + 23u);
        let _e1300 = storage_0_7_[_e1297];
        let _e1305 = storage_0_7_[(_e21 + 24u)];
        let _e1310 = storage_0_7_[(_e21 + 25u)];
        let _e1312 = (_e21 + 26u);
        let _e1315 = storage_0_7_[_e1312];
        let _e1320 = storage_0_7_[(_e21 + 27u)];
        let _e1325 = storage_0_7_[(_e21 + 28u)];
        let _e1326 = (_e1219 - _e1295);
        if !((abs(_e1326) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_0_u002e_0_ = _e1300;
            pen_u002e_sroa_u002e_0_u002e_0_ = _e1315;
        } else {
            lam_u002e_sroa_u002e_0_u002e_0_ = (_e1300 + (_e1326 * _e1315));
            pen_u002e_sroa_u002e_0_u002e_0_ = min((_e1315 + (abs(_e1326) * 100f)), 10000000000f);
        }
        let _e1344 = lam_u002e_sroa_u002e_0_u002e_0_;
        let _e1346 = pen_u002e_sroa_u002e_0_u002e_0_;
        storage_0_7_[_e1297] = _e1344;
        storage_0_7_[_e1312] = _e1346;
        let _e1351 = (_e1217 - _e1293);
        if !((abs(_e1351) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_6_u002e_0_ = _e1305;
            pen_u002e_sroa_u002e_6_u002e_0_ = _e1320;
        } else {
            lam_u002e_sroa_u002e_6_u002e_0_ = (_e1305 + (_e1351 * _e1320));
            pen_u002e_sroa_u002e_6_u002e_0_ = min((_e1320 + (abs(_e1351) * 100f)), 10000000000f);
        }
        let _e1369 = lam_u002e_sroa_u002e_6_u002e_0_;
        let _e1371 = pen_u002e_sroa_u002e_6_u002e_0_;
        storage_0_7_[(_e21 + 24u)] = _e1369;
        storage_0_7_[(_e21 + 27u)] = _e1371;
        let _e1380 = (_e1215 - _e1291);
        if !((abs(_e1380) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_10_u002e_0_ = _e1310;
            pen_u002e_sroa_u002e_10_u002e_0_ = _e1325;
        } else {
            lam_u002e_sroa_u002e_10_u002e_0_ = (_e1310 + (_e1380 * _e1325));
            pen_u002e_sroa_u002e_10_u002e_0_ = min((_e1325 + (abs(_e1380) * 100f)), 10000000000f);
        }
        let _e1398 = lam_u002e_sroa_u002e_10_u002e_0_;
        let _e1400 = pen_u002e_sroa_u002e_10_u002e_0_;
        storage_0_7_[(_e21 + 25u)] = _e1398;
        storage_0_7_[(_e21 + 28u)] = _e1400;
    }
    return;
}
