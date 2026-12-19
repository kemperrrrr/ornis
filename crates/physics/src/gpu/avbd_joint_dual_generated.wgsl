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
    var _16_u002e_sroa_u002e_0_u002e_0_: f32;
    var _16_u002e_sroa_u002e_5_u002e_0_: f32;
    var _16_u002e_sroa_u002e_6_u002e_0_: f32;
    var _32_u002e_sink: f32;
    var _35_u002e_sink: f32;
    var diff0_u002e_sroa_u002e_0_u002e_0_: f32;
    var diff0_u002e_sroa_u002e_5_u002e_0_: f32;
    var diff0_u002e_sroa_u002e_7_u002e_0_: f32;
    var diff_u002e_sroa_u002e_0_u002e_0_: f32;
    var diff_u002e_sroa_u002e_5_u002e_0_: f32;
    var diff_u002e_sroa_u002e_7_u002e_0_: f32;
    var dual: array<u32, 50>;
    var frames: array<u32, 24>;
    var lam: array<u32, 3>;
    var lam_u002e_sroa_u002e_0_u002e_0_: f32;
    var lam_u002e_sroa_u002e_10_u002e_0_: f32;
    var lam_u002e_sroa_u002e_6_u002e_0_: f32;
    var lane_u002e_sroa_u002e_0_u002e_0_: u32;
    var pen: array<u32, 3>;
    var pen_u002e_sroa_u002e_0_u002e_0_: f32;
    var pen_u002e_sroa_u002e_10_u002e_0_: f32;
    var pen_u002e_sroa_u002e_6_u002e_0_: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_1: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_1: f32;
    var spin_u002e_sroa_u002e_6_u002e_0_: f32;
    var spin_u002e_sroa_u002e_6_u002e_0_1: f32;
    var zero_u002e_sroa_u002e_0_u002e_0_: f32;
    var zero_u002e_sroa_u002e_6_u002e_0_: f32;
    var zero_u002e_sroa_u002e_8_u002e_0_: f32;

    let _e9 = uniform_struct_0_4_.f1_;
    if (global_invocation_id.x < _e9) {
    } else {
        return;
    }
    let _e13 = uniform_struct_0_4_.f3_;
    let _e16 = (_e13 + (global_invocation_id.x << 5u));
    let _e19 = storage_0_7_[_e16];
    let _e20 = u32(_e19);
    let _e25 = storage_0_7_[(_e16 + 1u)];
    let _e26 = u32(_e25);
    let _e28 = (_e20 * 40u);
    let _e30 = (_e20 << 3u);
    let _e33 = storage_0_6_[_e30];
    let _e38 = storage_0_6_[(_e30 | 1u)];
    let _e43 = storage_0_6_[(_e30 | 2u)];
    let _e48 = storage_0_0_[(_e28 + 24u)];
    let _e53 = storage_0_0_[(_e28 + 25u)];
    let _e58 = storage_0_0_[(_e28 + 26u)];
    let _e63 = storage_0_6_[(_e30 | 4u)];
    let _e68 = storage_0_6_[(_e30 | 5u)];
    let _e73 = storage_0_6_[(_e30 | 6u)];
    let _e78 = storage_0_6_[(_e30 | 7u)];
    let _e83 = storage_0_0_[(_e28 + 28u)];
    let _e88 = storage_0_0_[(_e28 + 29u)];
    let _e93 = storage_0_0_[(_e28 + 30u)];
    let _e98 = storage_0_0_[(_e28 + 31u)];
    let _e106 = ((_e73 * _e88) + (((_e63 * _e98) - (_e78 * _e83)) - (_e68 * _e93)));
    let _e113 = ((((_e63 * _e93) - (_e78 * _e88)) + (_e68 * _e98)) - (_e73 * _e83));
    let _e120 = ((_e73 * _e98) + ((_e68 * _e83) + ((_e63 * -(_e88)) - (_e78 * _e93))));
    let _e127 = ((_e73 * _e93) + ((_e68 * _e88) + ((_e63 * _e83) + (_e78 * _e98))));
    let _e129 = (_e127 < 0f);
    let _e133 = select(_e120, -(_e120), _e129);
    let _e134 = select(_e113, -(_e113), _e129);
    let _e135 = select(_e106, -(_e106), _e129);
    let _e137 = length(vec3<f32>(_e135, _e134, _e133));
    if (_e137 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_ = 0f;
    } else {
        let _e149 = (atan2(_e137, abs(_e127)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_ = ((_e135 * _e149) / _e137);
        spin_u002e_sroa_u002e_5_u002e_0_ = ((_e134 * _e149) / _e137);
        spin_u002e_sroa_u002e_6_u002e_0_ = ((_e133 * _e149) / _e137);
    }
    let _e160 = spin_u002e_sroa_u002e_0_u002e_0_;
    let _e162 = spin_u002e_sroa_u002e_5_u002e_0_;
    let _e164 = spin_u002e_sroa_u002e_6_u002e_0_;
    let _e166 = (_e26 * 40u);
    let _e168 = (_e26 << 3u);
    let _e171 = storage_0_6_[_e168];
    let _e176 = storage_0_6_[(_e168 | 1u)];
    let _e181 = storage_0_6_[(_e168 | 2u)];
    let _e186 = storage_0_0_[(_e166 + 24u)];
    let _e191 = storage_0_0_[(_e166 + 25u)];
    let _e196 = storage_0_0_[(_e166 + 26u)];
    let _e201 = storage_0_6_[(_e168 | 4u)];
    let _e206 = storage_0_6_[(_e168 | 5u)];
    let _e211 = storage_0_6_[(_e168 | 6u)];
    let _e216 = storage_0_6_[(_e168 | 7u)];
    let _e221 = storage_0_0_[(_e166 + 28u)];
    let _e226 = storage_0_0_[(_e166 + 29u)];
    let _e231 = storage_0_0_[(_e166 + 30u)];
    let _e236 = storage_0_0_[(_e166 + 31u)];
    let _e244 = ((_e211 * _e226) + (((_e201 * _e236) - (_e216 * _e221)) - (_e206 * _e231)));
    let _e251 = ((((_e201 * _e231) - (_e216 * _e226)) + (_e206 * _e236)) - (_e211 * _e221));
    let _e258 = ((_e211 * _e236) + ((_e206 * _e221) + ((_e201 * -(_e226)) - (_e216 * _e231))));
    let _e265 = ((_e211 * _e231) + ((_e206 * _e226) + ((_e201 * _e221) + (_e216 * _e236))));
    let _e267 = (_e265 < 0f);
    let _e271 = select(_e258, -(_e258), _e267);
    let _e272 = select(_e251, -(_e251), _e267);
    let _e273 = select(_e244, -(_e244), _e267);
    let _e275 = length(vec3<f32>(_e273, _e272, _e271));
    if (_e275 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_1 = 0f;
    } else {
        let _e287 = (atan2(_e275, abs(_e265)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_1 = ((_e273 * _e287) / _e275);
        spin_u002e_sroa_u002e_5_u002e_0_1 = ((_e272 * _e287) / _e275);
        spin_u002e_sroa_u002e_6_u002e_0_1 = ((_e271 * _e287) / _e275);
    }
    let _e298 = spin_u002e_sroa_u002e_0_u002e_0_1;
    let _e300 = spin_u002e_sroa_u002e_5_u002e_0_1;
    let _e302 = spin_u002e_sroa_u002e_6_u002e_0_1;
    let _e307 = storage_0_7_[(_e16 + 4u)];
    let _e312 = storage_0_7_[(_e16 + 5u)];
    let _e317 = storage_0_7_[(_e16 + 6u)];
    let _e322 = storage_0_7_[(_e16 + 7u)];
    let _e327 = storage_0_7_[(_e16 + 8u)];
    let _e332 = storage_0_7_[(_e16 + 9u)];
    let _e337 = storage_0_7_[(_e16 + 10u)];
    let _e342 = storage_0_7_[(_e16 + 11u)];
    let _e347 = storage_0_7_[(_e16 + 12u)];
    let _e352 = storage_0_7_[(_e16 + 13u)];
    let _e357 = storage_0_7_[(_e16 + 14u)];
    let _e362 = storage_0_7_[(_e16 + 15u)];
    let _e367 = storage_0_7_[(_e16 + 16u)];
    let _e372 = storage_0_7_[(_e16 + 2u)];
    dual[(0u + 4u)] = bitcast<u32>(_e63);
    dual[(0u + 5u)] = bitcast<u32>(_e68);
    dual[(0u + 6u)] = bitcast<u32>(_e73);
    dual[(0u + 7u)] = bitcast<u32>(_e78);
    dual[(0u + 8u)] = bitcast<u32>(_e83);
    dual[(0u + 9u)] = bitcast<u32>(_e88);
    dual[(0u + 10u)] = bitcast<u32>(_e93);
    dual[(0u + 11u)] = bitcast<u32>(_e98);
    dual[(0u + 12u)] = bitcast<u32>(_e33);
    dual[(0u + 13u)] = bitcast<u32>(_e38);
    dual[(0u + 14u)] = bitcast<u32>(_e43);
    dual[(0u + 15u)] = bitcast<u32>(_e48);
    dual[(0u + 16u)] = bitcast<u32>(_e53);
    dual[(0u + 17u)] = bitcast<u32>(_e58);
    dual[(0u + 18u)] = bitcast<u32>(_e160);
    dual[(0u + 19u)] = bitcast<u32>(_e162);
    dual[(0u + 20u)] = bitcast<u32>(_e164);
    dual[(0u + 21u)] = bitcast<u32>(_e201);
    dual[(0u + 22u)] = bitcast<u32>(_e206);
    dual[(0u + 23u)] = bitcast<u32>(_e211);
    dual[(0u + 24u)] = bitcast<u32>(_e216);
    dual[(0u + 25u)] = bitcast<u32>(_e221);
    dual[(0u + 26u)] = bitcast<u32>(_e226);
    dual[(0u + 27u)] = bitcast<u32>(_e231);
    dual[(0u + 28u)] = bitcast<u32>(_e236);
    dual[(0u + 29u)] = bitcast<u32>(_e171);
    dual[(0u + 30u)] = bitcast<u32>(_e176);
    dual[(0u + 31u)] = bitcast<u32>(_e181);
    dual[(0u + 32u)] = bitcast<u32>(_e186);
    dual[(0u + 33u)] = bitcast<u32>(_e191);
    dual[(0u + 34u)] = bitcast<u32>(_e196);
    dual[(0u + 35u)] = bitcast<u32>(_e298);
    dual[(0u + 36u)] = bitcast<u32>(_e300);
    dual[(0u + 37u)] = bitcast<u32>(_e302);
    dual[(0u + 38u)] = _e20;
    dual[(0u + 39u)] = _e26;
    dual[(0u + 40u)] = bitcast<u32>(_e307);
    dual[(0u + 41u)] = bitcast<u32>(_e312);
    dual[(0u + 42u)] = bitcast<u32>(_e317);
    dual[(0u + 43u)] = bitcast<u32>(_e322);
    dual[(0u + 44u)] = bitcast<u32>(_e327);
    dual[(0u + 45u)] = bitcast<u32>(_e332);
    dual[(0u + 46u)] = bitcast<u32>(_e337);
    dual[(0u + 47u)] = bitcast<u32>(_e342);
    dual[(0u + 48u)] = bitcast<u32>(_e347);
    dual[0u] = bitcast<u32>(_e352);
    dual[(0u + 1u)] = bitcast<u32>(_e357);
    dual[(0u + 2u)] = bitcast<u32>(_e362);
    dual[(0u + 3u)] = bitcast<u32>(_e367);
    dual[(0u + 49u)] = bitcast<u32>(_e372);
    let _e623 = ((_e78 * _e307) + ((_e68 * _e317) - (_e73 * _e312)));
    let _e628 = ((_e78 * _e312) + ((_e73 * _e307) - (_e63 * _e317)));
    let _e633 = (((_e63 * _e312) - (_e68 * _e307)) + (_e78 * _e317));
    let _e656 = ((_e216 * _e322) + ((_e206 * _e332) - (_e211 * _e327)));
    let _e661 = ((_e216 * _e327) + ((_e211 * _e322) - (_e201 * _e332)));
    let _e666 = (((_e201 * _e327) - (_e206 * _e322)) + (_e216 * _e332));
    let _e689 = ((_e98 * _e307) + ((_e88 * _e317) - (_e93 * _e312)));
    let _e694 = ((_e98 * _e312) + ((_e93 * _e307) - (_e83 * _e317)));
    let _e699 = (((_e83 * _e312) - (_e88 * _e307)) + (_e98 * _e317));
    let _e722 = ((_e236 * _e322) + ((_e226 * _e332) - (_e231 * _e327)));
    let _e727 = ((_e236 * _e327) + ((_e231 * _e322) - (_e221 * _e332)));
    let _e732 = (((_e221 * _e327) - (_e226 * _e322)) + (_e236 * _e332));
    let _e755 = ((_e78 * _e337) + ((_e68 * _e347) - (_e73 * _e342)));
    let _e760 = ((_e78 * _e342) + ((_e73 * _e337) - (_e63 * _e347)));
    let _e765 = (((_e63 * _e342) - (_e68 * _e337)) + (_e78 * _e347));
    let _e771 = (_e337 + (((_e68 * _e765) - (_e73 * _e760)) * 2f));
    let _e777 = (_e342 + (((_e73 * _e755) - (_e63 * _e765)) * 2f));
    let _e783 = (_e347 + (((_e63 * _e760) - (_e68 * _e755)) * 2f));
    let _e788 = ((_e98 * _e337) + ((_e88 * _e347) - (_e93 * _e342)));
    let _e793 = ((_e98 * _e342) + ((_e93 * _e337) - (_e83 * _e347)));
    let _e798 = (((_e83 * _e342) - (_e88 * _e337)) + (_e98 * _e347));
    let _e804 = (_e337 + (((_e88 * _e798) - (_e93 * _e793)) * 2f));
    let _e810 = (_e342 + (((_e93 * _e788) - (_e83 * _e798)) * 2f));
    let _e816 = (_e347 + (((_e83 * _e793) - (_e88 * _e788)) * 2f));
    let _e818 = (_e372 > 0.5f);
    if _e818 {
        zero_u002e_sroa_u002e_8_u002e_0_ = _e816;
        zero_u002e_sroa_u002e_6_u002e_0_ = _e810;
        zero_u002e_sroa_u002e_0_u002e_0_ = _e804;
        _16_u002e_sroa_u002e_0_u002e_0_ = _e771;
        _16_u002e_sroa_u002e_5_u002e_0_ = _e777;
        _16_u002e_sroa_u002e_6_u002e_0_ = _e783;
    } else {
        zero_u002e_sroa_u002e_8_u002e_0_ = 0f;
        zero_u002e_sroa_u002e_6_u002e_0_ = 0f;
        zero_u002e_sroa_u002e_0_u002e_0_ = 0f;
        _16_u002e_sroa_u002e_0_u002e_0_ = 0f;
        _16_u002e_sroa_u002e_5_u002e_0_ = 0f;
        _16_u002e_sroa_u002e_6_u002e_0_ = 0f;
    }
    let _e838 = zero_u002e_sroa_u002e_8_u002e_0_;
    let _e840 = zero_u002e_sroa_u002e_6_u002e_0_;
    let _e842 = zero_u002e_sroa_u002e_0_u002e_0_;
    let _e844 = _16_u002e_sroa_u002e_0_u002e_0_;
    let _e846 = _16_u002e_sroa_u002e_5_u002e_0_;
    let _e848 = _16_u002e_sroa_u002e_6_u002e_0_;
    frames[0u] = bitcast<u32>((_e307 + (((_e68 * _e633) - (_e73 * _e628)) * 2f)));
    frames[(0u + 1u)] = bitcast<u32>((_e312 + (((_e73 * _e623) - (_e63 * _e633)) * 2f)));
    frames[(0u + 2u)] = bitcast<u32>((_e317 + (((_e63 * _e628) - (_e68 * _e623)) * 2f)));
    let _e863 = (0u + 3u);
    frames[_e863] = bitcast<u32>((_e322 + (((_e206 * _e666) - (_e211 * _e661)) * 2f)));
    frames[(0u + 4u)] = bitcast<u32>((_e327 + (((_e211 * _e656) - (_e201 * _e666)) * 2f)));
    frames[(0u + 5u)] = bitcast<u32>((_e332 + (((_e201 * _e661) - (_e206 * _e656)) * 2f)));
    let _e878 = (0u + 6u);
    frames[_e878] = bitcast<u32>((_e307 + (((_e88 * _e699) - (_e93 * _e694)) * 2f)));
    frames[(0u + 7u)] = bitcast<u32>((_e312 + (((_e93 * _e689) - (_e83 * _e699)) * 2f)));
    frames[(0u + 8u)] = bitcast<u32>((_e317 + (((_e83 * _e694) - (_e88 * _e689)) * 2f)));
    let _e893 = (0u + 9u);
    frames[_e893] = bitcast<u32>((_e322 + (((_e226 * _e732) - (_e231 * _e727)) * 2f)));
    frames[(0u + 10u)] = bitcast<u32>((_e327 + (((_e231 * _e722) - (_e221 * _e732)) * 2f)));
    frames[(0u + 11u)] = bitcast<u32>((_e332 + (((_e221 * _e727) - (_e226 * _e722)) * 2f)));
    let _e908 = (0u + 12u);
    frames[_e908] = bitcast<u32>(_e771);
    frames[(0u + 13u)] = bitcast<u32>(_e777);
    frames[(0u + 14u)] = bitcast<u32>(_e783);
    let _e923 = (0u + 15u);
    frames[_e923] = bitcast<u32>(_e804);
    frames[(0u + 16u)] = bitcast<u32>(_e810);
    frames[(0u + 17u)] = bitcast<u32>(_e816);
    frames[(0u + 18u)] = bitcast<u32>(_e844);
    frames[(0u + 19u)] = bitcast<u32>(_e846);
    frames[(0u + 20u)] = bitcast<u32>(_e848);
    frames[(0u + 21u)] = bitcast<u32>(_e842);
    frames[(0u + 22u)] = bitcast<u32>(_e840);
    frames[(0u + 23u)] = bitcast<u32>(_e838);
    let _e968 = (_e16 + 17u);
    let _e971 = storage_0_7_[_e968];
    let _e976 = storage_0_7_[(_e16 + 18u)];
    let _e981 = storage_0_7_[(_e16 + 19u)];
    lam[0u] = bitcast<u32>(_e971);
    lam[(0u + 1u)] = bitcast<u32>(_e976);
    lam[(0u + 2u)] = bitcast<u32>(_e981);
    let _e996 = (_e16 + 20u);
    let _e999 = storage_0_7_[_e996];
    let _e1004 = storage_0_7_[(_e16 + 21u)];
    let _e1009 = storage_0_7_[(_e16 + 22u)];
    pen[0u] = bitcast<u32>(_e999);
    pen[(0u + 1u)] = bitcast<u32>(_e1004);
    pen[(0u + 2u)] = bitcast<u32>(_e1009);
    lane_u002e_sroa_u002e_0_u002e_0_ = 0u;
    loop {
        let _e1034 = lane_u002e_sroa_u002e_0_u002e_0_;
        let _e1038 = dual[((0u + 12u) + _e1034)];
        let _e1043 = frames[(0u + _e1034)];
        let _e1049 = dual[((0u + 29u) + _e1034)];
        let _e1055 = frames[(_e863 + _e1034)];
        let _e1057 = (((bitcast<f32>(_e1038) + bitcast<f32>(_e1043)) - bitcast<f32>(_e1049)) - bitcast<f32>(_e1055));
        let _e1061 = dual[((0u + 15u) + _e1034)];
        let _e1066 = frames[(_e878 + _e1034)];
        let _e1072 = dual[((0u + 32u) + _e1034)];
        let _e1078 = frames[(_e893 + _e1034)];
        let _e1080 = (((bitcast<f32>(_e1061) + bitcast<f32>(_e1066)) - bitcast<f32>(_e1072)) - bitcast<f32>(_e1078));
        if _e818 {
            let _e1084 = frames[(_e908 + _e1034)];
            let _e1090 = frames[(_e923 + _e1034)];
            _35_u002e_sink = (_e1080 + bitcast<f32>(_e1090));
            _32_u002e_sink = (_e1057 + bitcast<f32>(_e1084));
        } else {
            _35_u002e_sink = _e1080;
            _32_u002e_sink = _e1057;
        }
        let _e1098 = _35_u002e_sink;
        let _e1100 = _32_u002e_sink;
        let _e1103 = (_e1100 - (_e1098 * 0.99f));
        if !((abs(_e1103) >= 0.0000001f)) {
        } else {
            let _e1108 = (0u + _e1034);
            let _e1111 = pen[_e1108];
            let _e1112 = bitcast<f32>(_e1111);
            let _e1114 = (0u + _e1034);
            let _e1117 = lam[_e1114];
            lam[_e1114] = bitcast<u32>((bitcast<f32>(_e1117) + (_e1103 * _e1112)));
            pen[_e1108] = bitcast<u32>(min((_e1112 + (abs(_e1103) * 10000f)), 10000000000f));
        }
        let _e1136 = lam[(0u + _e1034)];
        storage_0_7_[(_e1034 + _e968)] = bitcast<f32>(_e1136);
        let _e1144 = pen[(0u + _e1034)];
        storage_0_7_[(_e1034 + _e996)] = bitcast<f32>(_e1144);
        let _e1149 = (_e1034 + 1u);
        if (_e1149 == 3u) {
            break;
        } else {
            lane_u002e_sroa_u002e_0_u002e_0_ = _e1149;
            continue;
        }
    }
    if !((_e372 <= 0.5f)) {
        let _e1162 = ((_e73 * _e206) + (((_e78 * _e201) - (_e63 * _e216)) - (_e68 * _e211)));
        let _e1169 = ((((_e78 * _e206) + (_e63 * _e211)) - (_e68 * _e216)) - (_e73 * _e201));
        let _e1176 = (((_e68 * _e201) + ((_e78 * _e211) - (_e63 * _e206))) - (_e73 * _e216));
        let _e1183 = ((_e73 * _e211) + ((_e68 * _e206) + ((_e63 * _e201) + (_e78 * _e216))));
        let _e1190 = ((_e93 * _e226) + (((_e98 * _e221) - (_e83 * _e236)) - (_e88 * _e231)));
        let _e1197 = ((((_e98 * _e226) + (_e83 * _e231)) - (_e88 * _e236)) - (_e93 * _e221));
        let _e1204 = (((_e88 * _e221) + ((_e98 * _e231) - (_e83 * _e226))) - (_e93 * _e236));
        let _e1211 = ((_e93 * _e231) + ((_e88 * _e226) + ((_e83 * _e221) + (_e98 * _e236))));
        let _e1212 = -(_e357);
        let _e1219 = ((_e1176 * _e357) + (((_e1162 * _e367) - (_e1183 * _e352)) - (_e1169 * _e362)));
        let _e1226 = ((((_e1162 * _e362) - (_e1183 * _e357)) + (_e1169 * _e367)) - (_e1176 * _e352));
        let _e1233 = ((_e1176 * _e367) + ((_e1169 * _e352) + ((_e1162 * _e1212) - (_e1183 * _e362))));
        let _e1240 = ((_e1176 * _e362) + ((_e1169 * _e357) + ((_e1162 * _e352) + (_e1183 * _e367))));
        let _e1242 = (_e1240 < 0f);
        let _e1246 = select(_e1233, -(_e1233), _e1242);
        let _e1247 = select(_e1226, -(_e1226), _e1242);
        let _e1248 = select(_e1219, -(_e1219), _e1242);
        let _e1250 = length(vec3<f32>(_e1248, _e1247, _e1246));
        if (_e1250 < 0.000000001f) {
            diff_u002e_sroa_u002e_0_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_7_u002e_0_ = 0f;
        } else {
            let _e1262 = (atan2(_e1250, abs(_e1240)) * 2f);
            diff_u002e_sroa_u002e_0_u002e_0_ = ((_e1248 * _e1262) / _e1250);
            diff_u002e_sroa_u002e_5_u002e_0_ = ((_e1247 * _e1262) / _e1250);
            diff_u002e_sroa_u002e_7_u002e_0_ = ((_e1246 * _e1262) / _e1250);
        }
        let _e1273 = diff_u002e_sroa_u002e_0_u002e_0_;
        let _e1275 = diff_u002e_sroa_u002e_5_u002e_0_;
        let _e1277 = diff_u002e_sroa_u002e_7_u002e_0_;
        let _e1284 = ((_e1204 * _e357) + (((_e1190 * _e367) - (_e1211 * _e352)) - (_e1197 * _e362)));
        let _e1291 = ((((_e1190 * _e362) - (_e1211 * _e357)) + (_e1197 * _e367)) - (_e1204 * _e352));
        let _e1298 = ((_e1204 * _e367) + ((_e1197 * _e352) + ((_e1190 * _e1212) - (_e1211 * _e362))));
        let _e1305 = ((_e1204 * _e362) + ((_e1197 * _e357) + ((_e1190 * _e352) + (_e1211 * _e367))));
        let _e1307 = (_e1305 < 0f);
        let _e1311 = select(_e1298, -(_e1298), _e1307);
        let _e1312 = select(_e1291, -(_e1291), _e1307);
        let _e1313 = select(_e1284, -(_e1284), _e1307);
        let _e1315 = length(vec3<f32>(_e1313, _e1312, _e1311));
        if (_e1315 < 0.000000001f) {
            diff0_u002e_sroa_u002e_7_u002e_0_ = 0f;
            diff0_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff0_u002e_sroa_u002e_0_u002e_0_ = 0f;
        } else {
            let _e1327 = (atan2(_e1315, abs(_e1305)) * 2f);
            diff0_u002e_sroa_u002e_7_u002e_0_ = (((_e1311 * _e1327) / _e1315) * 0.99f);
            diff0_u002e_sroa_u002e_5_u002e_0_ = (((_e1312 * _e1327) / _e1315) * 0.99f);
            diff0_u002e_sroa_u002e_0_u002e_0_ = (((_e1313 * _e1327) / _e1315) * 0.99f);
        }
        let _e1344 = diff0_u002e_sroa_u002e_7_u002e_0_;
        let _e1346 = diff0_u002e_sroa_u002e_5_u002e_0_;
        let _e1348 = diff0_u002e_sroa_u002e_0_u002e_0_;
        let _e1350 = (_e16 + 23u);
        let _e1353 = storage_0_7_[_e1350];
        let _e1358 = storage_0_7_[(_e16 + 24u)];
        let _e1363 = storage_0_7_[(_e16 + 25u)];
        let _e1365 = (_e16 + 26u);
        let _e1368 = storage_0_7_[_e1365];
        let _e1373 = storage_0_7_[(_e16 + 27u)];
        let _e1378 = storage_0_7_[(_e16 + 28u)];
        let _e1379 = (_e1273 - _e1348);
        if !((abs(_e1379) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_0_u002e_0_ = _e1353;
            pen_u002e_sroa_u002e_0_u002e_0_ = _e1368;
        } else {
            lam_u002e_sroa_u002e_0_u002e_0_ = (_e1353 + (_e1379 * _e1368));
            pen_u002e_sroa_u002e_0_u002e_0_ = min((_e1368 + (abs(_e1379) * 100f)), 10000000000f);
        }
        let _e1397 = lam_u002e_sroa_u002e_0_u002e_0_;
        let _e1399 = pen_u002e_sroa_u002e_0_u002e_0_;
        storage_0_7_[_e1350] = _e1397;
        storage_0_7_[_e1365] = _e1399;
        let _e1404 = (_e1275 - _e1346);
        if !((abs(_e1404) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_6_u002e_0_ = _e1358;
            pen_u002e_sroa_u002e_6_u002e_0_ = _e1373;
        } else {
            lam_u002e_sroa_u002e_6_u002e_0_ = (_e1358 + (_e1404 * _e1373));
            pen_u002e_sroa_u002e_6_u002e_0_ = min((_e1373 + (abs(_e1404) * 100f)), 10000000000f);
        }
        let _e1422 = lam_u002e_sroa_u002e_6_u002e_0_;
        let _e1424 = pen_u002e_sroa_u002e_6_u002e_0_;
        storage_0_7_[(_e16 + 24u)] = _e1422;
        storage_0_7_[(_e16 + 27u)] = _e1424;
        let _e1433 = (_e1277 - _e1344);
        if !((abs(_e1433) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_10_u002e_0_ = _e1363;
            pen_u002e_sroa_u002e_10_u002e_0_ = _e1378;
        } else {
            lam_u002e_sroa_u002e_10_u002e_0_ = (_e1363 + (_e1433 * _e1378));
            pen_u002e_sroa_u002e_10_u002e_0_ = min((_e1378 + (abs(_e1433) * 100f)), 10000000000f);
        }
        let _e1451 = lam_u002e_sroa_u002e_10_u002e_0_;
        let _e1453 = pen_u002e_sroa_u002e_10_u002e_0_;
        storage_0_7_[(_e16 + 25u)] = _e1451;
        storage_0_7_[(_e16 + 28u)] = _e1453;
    }
    return;
}
