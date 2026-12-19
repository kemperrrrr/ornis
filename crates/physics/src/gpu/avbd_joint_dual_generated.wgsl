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
    let _e129 = (((_e73 * _e93) + ((_e68 * _e88) + ((_e63 * _e83) + (_e78 * _e98)))) < 0f);
    let _e133 = select(_e120, -(_e120), _e129);
    let _e134 = select(_e113, -(_e113), _e129);
    let _e135 = select(_e106, -(_e106), _e129);
    let _e137 = length(vec3<f32>(_e135, _e134, _e133));
    if (_e137 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_ = 0f;
    } else {
        let _e154 = ((1.5707964f - acos(select(_e137, 1f, (_e137 > 1f)))) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_ = ((_e135 * _e154) / _e137);
        spin_u002e_sroa_u002e_5_u002e_0_ = ((_e134 * _e154) / _e137);
        spin_u002e_sroa_u002e_6_u002e_0_ = ((_e133 * _e154) / _e137);
    }
    let _e165 = spin_u002e_sroa_u002e_0_u002e_0_;
    let _e167 = spin_u002e_sroa_u002e_5_u002e_0_;
    let _e169 = spin_u002e_sroa_u002e_6_u002e_0_;
    let _e171 = (_e26 * 40u);
    let _e173 = (_e26 << 3u);
    let _e176 = storage_0_6_[_e173];
    let _e181 = storage_0_6_[(_e173 | 1u)];
    let _e186 = storage_0_6_[(_e173 | 2u)];
    let _e191 = storage_0_0_[(_e171 + 24u)];
    let _e196 = storage_0_0_[(_e171 + 25u)];
    let _e201 = storage_0_0_[(_e171 + 26u)];
    let _e206 = storage_0_6_[(_e173 | 4u)];
    let _e211 = storage_0_6_[(_e173 | 5u)];
    let _e216 = storage_0_6_[(_e173 | 6u)];
    let _e221 = storage_0_6_[(_e173 | 7u)];
    let _e226 = storage_0_0_[(_e171 + 28u)];
    let _e231 = storage_0_0_[(_e171 + 29u)];
    let _e236 = storage_0_0_[(_e171 + 30u)];
    let _e241 = storage_0_0_[(_e171 + 31u)];
    let _e249 = ((_e216 * _e231) + (((_e206 * _e241) - (_e221 * _e226)) - (_e211 * _e236)));
    let _e256 = ((((_e206 * _e236) - (_e221 * _e231)) + (_e211 * _e241)) - (_e216 * _e226));
    let _e263 = ((_e216 * _e241) + ((_e211 * _e226) + ((_e206 * -(_e231)) - (_e221 * _e236))));
    let _e272 = (((_e216 * _e236) + ((_e211 * _e231) + ((_e206 * _e226) + (_e221 * _e241)))) < 0f);
    let _e276 = select(_e263, -(_e263), _e272);
    let _e277 = select(_e256, -(_e256), _e272);
    let _e278 = select(_e249, -(_e249), _e272);
    let _e280 = length(vec3<f32>(_e278, _e277, _e276));
    if (_e280 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_1 = 0f;
    } else {
        let _e297 = ((1.5707964f - acos(select(_e280, 1f, (_e280 > 1f)))) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_1 = ((_e278 * _e297) / _e280);
        spin_u002e_sroa_u002e_5_u002e_0_1 = ((_e277 * _e297) / _e280);
        spin_u002e_sroa_u002e_6_u002e_0_1 = ((_e276 * _e297) / _e280);
    }
    let _e308 = spin_u002e_sroa_u002e_0_u002e_0_1;
    let _e310 = spin_u002e_sroa_u002e_5_u002e_0_1;
    let _e312 = spin_u002e_sroa_u002e_6_u002e_0_1;
    let _e317 = storage_0_7_[(_e16 + 4u)];
    let _e322 = storage_0_7_[(_e16 + 5u)];
    let _e327 = storage_0_7_[(_e16 + 6u)];
    let _e332 = storage_0_7_[(_e16 + 7u)];
    let _e337 = storage_0_7_[(_e16 + 8u)];
    let _e342 = storage_0_7_[(_e16 + 9u)];
    let _e347 = storage_0_7_[(_e16 + 10u)];
    let _e352 = storage_0_7_[(_e16 + 11u)];
    let _e357 = storage_0_7_[(_e16 + 12u)];
    let _e362 = storage_0_7_[(_e16 + 13u)];
    let _e367 = storage_0_7_[(_e16 + 14u)];
    let _e372 = storage_0_7_[(_e16 + 15u)];
    let _e377 = storage_0_7_[(_e16 + 16u)];
    let _e382 = storage_0_7_[(_e16 + 2u)];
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
    dual[(0u + 18u)] = bitcast<u32>(_e165);
    dual[(0u + 19u)] = bitcast<u32>(_e167);
    dual[(0u + 20u)] = bitcast<u32>(_e169);
    dual[(0u + 21u)] = bitcast<u32>(_e206);
    dual[(0u + 22u)] = bitcast<u32>(_e211);
    dual[(0u + 23u)] = bitcast<u32>(_e216);
    dual[(0u + 24u)] = bitcast<u32>(_e221);
    dual[(0u + 25u)] = bitcast<u32>(_e226);
    dual[(0u + 26u)] = bitcast<u32>(_e231);
    dual[(0u + 27u)] = bitcast<u32>(_e236);
    dual[(0u + 28u)] = bitcast<u32>(_e241);
    dual[(0u + 29u)] = bitcast<u32>(_e176);
    dual[(0u + 30u)] = bitcast<u32>(_e181);
    dual[(0u + 31u)] = bitcast<u32>(_e186);
    dual[(0u + 32u)] = bitcast<u32>(_e191);
    dual[(0u + 33u)] = bitcast<u32>(_e196);
    dual[(0u + 34u)] = bitcast<u32>(_e201);
    dual[(0u + 35u)] = bitcast<u32>(_e308);
    dual[(0u + 36u)] = bitcast<u32>(_e310);
    dual[(0u + 37u)] = bitcast<u32>(_e312);
    dual[(0u + 38u)] = _e20;
    dual[(0u + 39u)] = _e26;
    dual[(0u + 40u)] = bitcast<u32>(_e317);
    dual[(0u + 41u)] = bitcast<u32>(_e322);
    dual[(0u + 42u)] = bitcast<u32>(_e327);
    dual[(0u + 43u)] = bitcast<u32>(_e332);
    dual[(0u + 44u)] = bitcast<u32>(_e337);
    dual[(0u + 45u)] = bitcast<u32>(_e342);
    dual[(0u + 46u)] = bitcast<u32>(_e347);
    dual[(0u + 47u)] = bitcast<u32>(_e352);
    dual[(0u + 48u)] = bitcast<u32>(_e357);
    dual[0u] = bitcast<u32>(_e362);
    dual[(0u + 1u)] = bitcast<u32>(_e367);
    dual[(0u + 2u)] = bitcast<u32>(_e372);
    dual[(0u + 3u)] = bitcast<u32>(_e377);
    dual[(0u + 49u)] = bitcast<u32>(_e382);
    let _e633 = ((_e78 * _e317) + ((_e68 * _e327) - (_e73 * _e322)));
    let _e638 = ((_e78 * _e322) + ((_e73 * _e317) - (_e63 * _e327)));
    let _e643 = (((_e63 * _e322) - (_e68 * _e317)) + (_e78 * _e327));
    let _e666 = ((_e221 * _e332) + ((_e211 * _e342) - (_e216 * _e337)));
    let _e671 = ((_e221 * _e337) + ((_e216 * _e332) - (_e206 * _e342)));
    let _e676 = (((_e206 * _e337) - (_e211 * _e332)) + (_e221 * _e342));
    let _e699 = ((_e98 * _e317) + ((_e88 * _e327) - (_e93 * _e322)));
    let _e704 = ((_e98 * _e322) + ((_e93 * _e317) - (_e83 * _e327)));
    let _e709 = (((_e83 * _e322) - (_e88 * _e317)) + (_e98 * _e327));
    let _e732 = ((_e241 * _e332) + ((_e231 * _e342) - (_e236 * _e337)));
    let _e737 = ((_e241 * _e337) + ((_e236 * _e332) - (_e226 * _e342)));
    let _e742 = (((_e226 * _e337) - (_e231 * _e332)) + (_e241 * _e342));
    let _e765 = ((_e78 * _e347) + ((_e68 * _e357) - (_e73 * _e352)));
    let _e770 = ((_e78 * _e352) + ((_e73 * _e347) - (_e63 * _e357)));
    let _e775 = (((_e63 * _e352) - (_e68 * _e347)) + (_e78 * _e357));
    let _e781 = (_e347 + (((_e68 * _e775) - (_e73 * _e770)) * 2f));
    let _e787 = (_e352 + (((_e73 * _e765) - (_e63 * _e775)) * 2f));
    let _e793 = (_e357 + (((_e63 * _e770) - (_e68 * _e765)) * 2f));
    let _e798 = ((_e98 * _e347) + ((_e88 * _e357) - (_e93 * _e352)));
    let _e803 = ((_e98 * _e352) + ((_e93 * _e347) - (_e83 * _e357)));
    let _e808 = (((_e83 * _e352) - (_e88 * _e347)) + (_e98 * _e357));
    let _e814 = (_e347 + (((_e88 * _e808) - (_e93 * _e803)) * 2f));
    let _e820 = (_e352 + (((_e93 * _e798) - (_e83 * _e808)) * 2f));
    let _e826 = (_e357 + (((_e83 * _e803) - (_e88 * _e798)) * 2f));
    let _e828 = (_e382 > 0.5f);
    if _e828 {
        zero_u002e_sroa_u002e_8_u002e_0_ = _e826;
        zero_u002e_sroa_u002e_6_u002e_0_ = _e820;
        zero_u002e_sroa_u002e_0_u002e_0_ = _e814;
        _16_u002e_sroa_u002e_0_u002e_0_ = _e781;
        _16_u002e_sroa_u002e_5_u002e_0_ = _e787;
        _16_u002e_sroa_u002e_6_u002e_0_ = _e793;
    } else {
        zero_u002e_sroa_u002e_8_u002e_0_ = 0f;
        zero_u002e_sroa_u002e_6_u002e_0_ = 0f;
        zero_u002e_sroa_u002e_0_u002e_0_ = 0f;
        _16_u002e_sroa_u002e_0_u002e_0_ = 0f;
        _16_u002e_sroa_u002e_5_u002e_0_ = 0f;
        _16_u002e_sroa_u002e_6_u002e_0_ = 0f;
    }
    let _e848 = zero_u002e_sroa_u002e_8_u002e_0_;
    let _e850 = zero_u002e_sroa_u002e_6_u002e_0_;
    let _e852 = zero_u002e_sroa_u002e_0_u002e_0_;
    let _e854 = _16_u002e_sroa_u002e_0_u002e_0_;
    let _e856 = _16_u002e_sroa_u002e_5_u002e_0_;
    let _e858 = _16_u002e_sroa_u002e_6_u002e_0_;
    frames[0u] = bitcast<u32>((_e317 + (((_e68 * _e643) - (_e73 * _e638)) * 2f)));
    frames[(0u + 1u)] = bitcast<u32>((_e322 + (((_e73 * _e633) - (_e63 * _e643)) * 2f)));
    frames[(0u + 2u)] = bitcast<u32>((_e327 + (((_e63 * _e638) - (_e68 * _e633)) * 2f)));
    let _e873 = (0u + 3u);
    frames[_e873] = bitcast<u32>((_e332 + (((_e211 * _e676) - (_e216 * _e671)) * 2f)));
    frames[(0u + 4u)] = bitcast<u32>((_e337 + (((_e216 * _e666) - (_e206 * _e676)) * 2f)));
    frames[(0u + 5u)] = bitcast<u32>((_e342 + (((_e206 * _e671) - (_e211 * _e666)) * 2f)));
    let _e888 = (0u + 6u);
    frames[_e888] = bitcast<u32>((_e317 + (((_e88 * _e709) - (_e93 * _e704)) * 2f)));
    frames[(0u + 7u)] = bitcast<u32>((_e322 + (((_e93 * _e699) - (_e83 * _e709)) * 2f)));
    frames[(0u + 8u)] = bitcast<u32>((_e327 + (((_e83 * _e704) - (_e88 * _e699)) * 2f)));
    let _e903 = (0u + 9u);
    frames[_e903] = bitcast<u32>((_e332 + (((_e231 * _e742) - (_e236 * _e737)) * 2f)));
    frames[(0u + 10u)] = bitcast<u32>((_e337 + (((_e236 * _e732) - (_e226 * _e742)) * 2f)));
    frames[(0u + 11u)] = bitcast<u32>((_e342 + (((_e226 * _e737) - (_e231 * _e732)) * 2f)));
    let _e918 = (0u + 12u);
    frames[_e918] = bitcast<u32>(_e781);
    frames[(0u + 13u)] = bitcast<u32>(_e787);
    frames[(0u + 14u)] = bitcast<u32>(_e793);
    let _e933 = (0u + 15u);
    frames[_e933] = bitcast<u32>(_e814);
    frames[(0u + 16u)] = bitcast<u32>(_e820);
    frames[(0u + 17u)] = bitcast<u32>(_e826);
    frames[(0u + 18u)] = bitcast<u32>(_e854);
    frames[(0u + 19u)] = bitcast<u32>(_e856);
    frames[(0u + 20u)] = bitcast<u32>(_e858);
    frames[(0u + 21u)] = bitcast<u32>(_e852);
    frames[(0u + 22u)] = bitcast<u32>(_e850);
    frames[(0u + 23u)] = bitcast<u32>(_e848);
    let _e978 = (_e16 + 17u);
    let _e981 = storage_0_7_[_e978];
    let _e986 = storage_0_7_[(_e16 + 18u)];
    let _e991 = storage_0_7_[(_e16 + 19u)];
    lam[0u] = bitcast<u32>(_e981);
    lam[(0u + 1u)] = bitcast<u32>(_e986);
    lam[(0u + 2u)] = bitcast<u32>(_e991);
    let _e1006 = (_e16 + 20u);
    let _e1009 = storage_0_7_[_e1006];
    let _e1014 = storage_0_7_[(_e16 + 21u)];
    let _e1019 = storage_0_7_[(_e16 + 22u)];
    pen[0u] = bitcast<u32>(_e1009);
    pen[(0u + 1u)] = bitcast<u32>(_e1014);
    pen[(0u + 2u)] = bitcast<u32>(_e1019);
    lane_u002e_sroa_u002e_0_u002e_0_ = 0u;
    loop {
        let _e1044 = lane_u002e_sroa_u002e_0_u002e_0_;
        let _e1048 = dual[((0u + 12u) + _e1044)];
        let _e1053 = frames[(0u + _e1044)];
        let _e1059 = dual[((0u + 29u) + _e1044)];
        let _e1065 = frames[(_e873 + _e1044)];
        let _e1067 = (((bitcast<f32>(_e1048) + bitcast<f32>(_e1053)) - bitcast<f32>(_e1059)) - bitcast<f32>(_e1065));
        let _e1071 = dual[((0u + 15u) + _e1044)];
        let _e1076 = frames[(_e888 + _e1044)];
        let _e1082 = dual[((0u + 32u) + _e1044)];
        let _e1088 = frames[(_e903 + _e1044)];
        let _e1090 = (((bitcast<f32>(_e1071) + bitcast<f32>(_e1076)) - bitcast<f32>(_e1082)) - bitcast<f32>(_e1088));
        if _e828 {
            let _e1094 = frames[(_e918 + _e1044)];
            let _e1100 = frames[(_e933 + _e1044)];
            _35_u002e_sink = (_e1090 + bitcast<f32>(_e1100));
            _32_u002e_sink = (_e1067 + bitcast<f32>(_e1094));
        } else {
            _35_u002e_sink = _e1090;
            _32_u002e_sink = _e1067;
        }
        let _e1108 = _35_u002e_sink;
        let _e1110 = _32_u002e_sink;
        let _e1113 = (_e1110 - (_e1108 * 0.99f));
        if !((abs(_e1113) >= 0.0000001f)) {
        } else {
            let _e1118 = (0u + _e1044);
            let _e1121 = pen[_e1118];
            let _e1122 = bitcast<f32>(_e1121);
            let _e1124 = (0u + _e1044);
            let _e1127 = lam[_e1124];
            lam[_e1124] = bitcast<u32>((bitcast<f32>(_e1127) + (_e1113 * _e1122)));
            pen[_e1118] = bitcast<u32>(min((_e1122 + (abs(_e1113) * 10000f)), 10000000000f));
        }
        let _e1146 = lam[(0u + _e1044)];
        storage_0_7_[(_e1044 + _e978)] = bitcast<f32>(_e1146);
        let _e1154 = pen[(0u + _e1044)];
        storage_0_7_[(_e1044 + _e1006)] = bitcast<f32>(_e1154);
        let _e1159 = (_e1044 + 1u);
        if (_e1159 == 3u) {
            break;
        } else {
            lane_u002e_sroa_u002e_0_u002e_0_ = _e1159;
            continue;
        }
    }
    if !((_e382 <= 0.5f)) {
        let _e1172 = ((_e73 * _e211) + (((_e78 * _e206) - (_e63 * _e221)) - (_e68 * _e216)));
        let _e1179 = ((((_e78 * _e211) + (_e63 * _e216)) - (_e68 * _e221)) - (_e73 * _e206));
        let _e1186 = (((_e68 * _e206) + ((_e78 * _e216) - (_e63 * _e211))) - (_e73 * _e221));
        let _e1193 = ((_e73 * _e216) + ((_e68 * _e211) + ((_e63 * _e206) + (_e78 * _e221))));
        let _e1200 = ((_e93 * _e231) + (((_e98 * _e226) - (_e83 * _e241)) - (_e88 * _e236)));
        let _e1207 = ((((_e98 * _e231) + (_e83 * _e236)) - (_e88 * _e241)) - (_e93 * _e226));
        let _e1214 = (((_e88 * _e226) + ((_e98 * _e236) - (_e83 * _e231))) - (_e93 * _e241));
        let _e1221 = ((_e93 * _e236) + ((_e88 * _e231) + ((_e83 * _e226) + (_e98 * _e241))));
        let _e1222 = -(_e367);
        let _e1229 = ((_e1186 * _e367) + (((_e1172 * _e377) - (_e1193 * _e362)) - (_e1179 * _e372)));
        let _e1236 = ((((_e1172 * _e372) - (_e1193 * _e367)) + (_e1179 * _e377)) - (_e1186 * _e362));
        let _e1243 = ((_e1186 * _e377) + ((_e1179 * _e362) + ((_e1172 * _e1222) - (_e1193 * _e372))));
        let _e1252 = (((_e1186 * _e372) + ((_e1179 * _e367) + ((_e1172 * _e362) + (_e1193 * _e377)))) < 0f);
        let _e1256 = select(_e1243, -(_e1243), _e1252);
        let _e1257 = select(_e1236, -(_e1236), _e1252);
        let _e1258 = select(_e1229, -(_e1229), _e1252);
        let _e1260 = length(vec3<f32>(_e1258, _e1257, _e1256));
        if (_e1260 < 0.000000001f) {
            diff_u002e_sroa_u002e_0_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_7_u002e_0_ = 0f;
        } else {
            let _e1277 = ((1.5707964f - acos(select(_e1260, 1f, (_e1260 > 1f)))) * 2f);
            diff_u002e_sroa_u002e_0_u002e_0_ = ((_e1258 * _e1277) / _e1260);
            diff_u002e_sroa_u002e_5_u002e_0_ = ((_e1257 * _e1277) / _e1260);
            diff_u002e_sroa_u002e_7_u002e_0_ = ((_e1256 * _e1277) / _e1260);
        }
        let _e1288 = diff_u002e_sroa_u002e_0_u002e_0_;
        let _e1290 = diff_u002e_sroa_u002e_5_u002e_0_;
        let _e1292 = diff_u002e_sroa_u002e_7_u002e_0_;
        let _e1299 = ((_e1214 * _e367) + (((_e1200 * _e377) - (_e1221 * _e362)) - (_e1207 * _e372)));
        let _e1306 = ((((_e1200 * _e372) - (_e1221 * _e367)) + (_e1207 * _e377)) - (_e1214 * _e362));
        let _e1313 = ((_e1214 * _e377) + ((_e1207 * _e362) + ((_e1200 * _e1222) - (_e1221 * _e372))));
        let _e1322 = (((_e1214 * _e372) + ((_e1207 * _e367) + ((_e1200 * _e362) + (_e1221 * _e377)))) < 0f);
        let _e1326 = select(_e1313, -(_e1313), _e1322);
        let _e1327 = select(_e1306, -(_e1306), _e1322);
        let _e1328 = select(_e1299, -(_e1299), _e1322);
        let _e1330 = length(vec3<f32>(_e1328, _e1327, _e1326));
        if (_e1330 < 0.000000001f) {
            diff0_u002e_sroa_u002e_7_u002e_0_ = 0f;
            diff0_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff0_u002e_sroa_u002e_0_u002e_0_ = 0f;
        } else {
            let _e1347 = ((1.5707964f - acos(select(_e1330, 1f, (_e1330 > 1f)))) * 2f);
            diff0_u002e_sroa_u002e_7_u002e_0_ = (((_e1326 * _e1347) / _e1330) * 0.99f);
            diff0_u002e_sroa_u002e_5_u002e_0_ = (((_e1327 * _e1347) / _e1330) * 0.99f);
            diff0_u002e_sroa_u002e_0_u002e_0_ = (((_e1328 * _e1347) / _e1330) * 0.99f);
        }
        let _e1364 = diff0_u002e_sroa_u002e_7_u002e_0_;
        let _e1366 = diff0_u002e_sroa_u002e_5_u002e_0_;
        let _e1368 = diff0_u002e_sroa_u002e_0_u002e_0_;
        let _e1370 = (_e16 + 23u);
        let _e1373 = storage_0_7_[_e1370];
        let _e1378 = storage_0_7_[(_e16 + 24u)];
        let _e1383 = storage_0_7_[(_e16 + 25u)];
        let _e1385 = (_e16 + 26u);
        let _e1388 = storage_0_7_[_e1385];
        let _e1393 = storage_0_7_[(_e16 + 27u)];
        let _e1398 = storage_0_7_[(_e16 + 28u)];
        let _e1399 = (_e1288 - _e1368);
        if !((abs(_e1399) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_0_u002e_0_ = _e1373;
            pen_u002e_sroa_u002e_0_u002e_0_ = _e1388;
        } else {
            lam_u002e_sroa_u002e_0_u002e_0_ = (_e1373 + (_e1399 * _e1388));
            pen_u002e_sroa_u002e_0_u002e_0_ = min((_e1388 + (abs(_e1399) * 100f)), 10000000000f);
        }
        let _e1417 = lam_u002e_sroa_u002e_0_u002e_0_;
        let _e1419 = pen_u002e_sroa_u002e_0_u002e_0_;
        storage_0_7_[_e1370] = _e1417;
        storage_0_7_[_e1385] = _e1419;
        let _e1424 = (_e1290 - _e1366);
        if !((abs(_e1424) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_6_u002e_0_ = _e1378;
            pen_u002e_sroa_u002e_6_u002e_0_ = _e1393;
        } else {
            lam_u002e_sroa_u002e_6_u002e_0_ = (_e1378 + (_e1424 * _e1393));
            pen_u002e_sroa_u002e_6_u002e_0_ = min((_e1393 + (abs(_e1424) * 100f)), 10000000000f);
        }
        let _e1442 = lam_u002e_sroa_u002e_6_u002e_0_;
        let _e1444 = pen_u002e_sroa_u002e_6_u002e_0_;
        storage_0_7_[(_e16 + 24u)] = _e1442;
        storage_0_7_[(_e16 + 27u)] = _e1444;
        let _e1453 = (_e1292 - _e1364);
        if !((abs(_e1453) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_10_u002e_0_ = _e1383;
            pen_u002e_sroa_u002e_10_u002e_0_ = _e1398;
        } else {
            lam_u002e_sroa_u002e_10_u002e_0_ = (_e1383 + (_e1453 * _e1398));
            pen_u002e_sroa_u002e_10_u002e_0_ = min((_e1398 + (abs(_e1453) * 100f)), 10000000000f);
        }
        let _e1471 = lam_u002e_sroa_u002e_10_u002e_0_;
        let _e1473 = pen_u002e_sroa_u002e_10_u002e_0_;
        storage_0_7_[(_e16 + 25u)] = _e1471;
        storage_0_7_[(_e16 + 28u)] = _e1473;
    }
    return;
}
