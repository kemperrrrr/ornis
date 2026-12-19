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
    var _189_u002e_sink: f32;
    var _192_u002e_sink: f32;
    var axis0_u002e_sroa_u002e_0_u002e_0_: f32;
    var axis0_u002e_sroa_u002e_5_u002e_0_: f32;
    var axis0_u002e_sroa_u002e_7_u002e_0_: f32;
    var diff0_u002e_sroa_u002e_0_u002e_0_: f32;
    var diff0_u002e_sroa_u002e_5_u002e_0_: f32;
    var diff0_u002e_sroa_u002e_7_u002e_0_: f32;
    var diff_u002e_sroa_u002e_0_u002e_0_: f32;
    var diff_u002e_sroa_u002e_5_u002e_0_: f32;
    var diff_u002e_sroa_u002e_7_u002e_0_: f32;
    var dual: array<u32, 65>;
    var dual2_u002e_sroa_u002e_0_u002e_0_: f32;
    var dual_u002e_sroa_u002e_0_u002e_0_: f32;
    var frames: array<u32, 24>;
    var lam: array<u32, 3>;
    var lam_u002e_sroa_u002e_0_u002e_0_: f32;
    var lam_u002e_sroa_u002e_0_u002e_0_1: f32;
    var lam_u002e_sroa_u002e_10_u002e_0_: f32;
    var lam_u002e_sroa_u002e_6_u002e_0_: f32;
    var lam_u002e_sroa_u002e_6_u002e_0_1: f32;
    var lane1_u002e_sroa_u002e_0_u002e_0_: u32;
    var pen: array<u32, 3>;
    var pen_u002e_sroa_u002e_0_u002e_0_: f32;
    var pen_u002e_sroa_u002e_0_u002e_0_1: f32;
    var pen_u002e_sroa_u002e_10_u002e_0_: f32;
    var pen_u002e_sroa_u002e_6_u002e_0_: f32;
    var pen_u002e_sroa_u002e_6_u002e_0_1: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_1: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_1: f32;
    var spin_u002e_sroa_u002e_6_u002e_0_: f32;
    var spin_u002e_sroa_u002e_6_u002e_0_1: f32;
    var state_u002e_sroa_u002e_0_u002e_0_: u32;
    var state_u002e_sroa_u002e_0_u002e_0_1: u32;
    var t1_u002e_sroa_u002e_0_u002e_0_: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_1: f32;
    var t1_u002e_sroa_u002e_6_u002e_0_: f32;
    var t1_u002e_sroa_u002e_6_u002e_0_1: f32;
    var t1_u002e_sroa_u002e_9_u002e_0_: f32;
    var t1_u002e_sroa_u002e_9_u002e_0_1: f32;
    var u002e_sink: f32;
    var violation_u002e_sroa_u002e_0_u002e_0_: f32;
    var violation_u002e_sroa_u002e_0_u002e_0_1: f32;
    var wa_u002e_sroa_u002e_0_u002e_0_: f32;
    var wa_u002e_sroa_u002e_0_u002e_0_1: f32;
    var wa_u002e_sroa_u002e_6_u002e_0_: f32;
    var wa_u002e_sroa_u002e_7_u002e_0_: f32;
    var wa_u002e_sroa_u002e_8_u002e_0_: f32;
    var wa_u002e_sroa_u002e_9_u002e_0_: f32;

    let _e9 = uniform_struct_0_4_.f1_;
    if (global_invocation_id.x < _e9) {
    } else {
        return;
    }
    let _e13 = uniform_struct_0_4_.f3_;
    let _e16 = (_e13 + (global_invocation_id.x * 48u));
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
        spin_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_1 = 0f;
    } else {
        let _e149 = (atan2(_e137, abs(_e127)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_1 = ((_e135 * _e149) / _e137);
        spin_u002e_sroa_u002e_5_u002e_0_1 = ((_e134 * _e149) / _e137);
        spin_u002e_sroa_u002e_6_u002e_0_1 = ((_e133 * _e149) / _e137);
    }
    let _e160 = spin_u002e_sroa_u002e_0_u002e_0_1;
    let _e162 = spin_u002e_sroa_u002e_5_u002e_0_1;
    let _e164 = spin_u002e_sroa_u002e_6_u002e_0_1;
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
        spin_u002e_sroa_u002e_0_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_6_u002e_0_ = 0f;
    } else {
        let _e287 = (atan2(_e275, abs(_e265)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_ = ((_e273 * _e287) / _e275);
        spin_u002e_sroa_u002e_5_u002e_0_ = ((_e272 * _e287) / _e275);
        spin_u002e_sroa_u002e_6_u002e_0_ = ((_e271 * _e287) / _e275);
    }
    let _e298 = spin_u002e_sroa_u002e_0_u002e_0_;
    let _e300 = spin_u002e_sroa_u002e_5_u002e_0_;
    let _e302 = spin_u002e_sroa_u002e_6_u002e_0_;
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
    let _e373 = u32(_e372);
    let _e378 = storage_0_7_[(_e16 + 32u)];
    let _e383 = storage_0_7_[(_e16 + 33u)];
    let _e388 = storage_0_7_[(_e16 + 34u)];
    let _e393 = storage_0_7_[(_e16 + 35u)];
    let _e398 = storage_0_7_[(_e16 + 36u)];
    let _e403 = storage_0_7_[(_e16 + 37u)];
    let _e408 = storage_0_7_[(_e16 + 29u)];
    let _e413 = storage_0_7_[(_e16 + 30u)];
    let _e418 = storage_0_7_[(_e16 + 31u)];
    let _e420 = (_e16 + 42u);
    let _e423 = storage_0_7_[_e420];
    let _e428 = storage_0_7_[(_e16 + 44u)];
    let _e433 = storage_0_7_[(_e16 + 45u)];
    let _e438 = storage_0_7_[(_e16 + 46u)];
    let _e444 = storage_0_0_[(_e28 | 3u)];
    let _e449 = storage_0_0_[(_e166 | 3u)];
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
    dual[(0u + 49u)] = _e373;
    dual[(0u + 50u)] = bitcast<u32>(_e378);
    dual[(0u + 51u)] = bitcast<u32>(_e383);
    dual[(0u + 52u)] = bitcast<u32>(_e388);
    dual[(0u + 53u)] = bitcast<u32>(_e393);
    dual[(0u + 54u)] = bitcast<u32>(_e398);
    dual[(0u + 55u)] = bitcast<u32>(_e403);
    dual[(0u + 56u)] = bitcast<u32>(_e408);
    dual[(0u + 57u)] = bitcast<u32>(_e413);
    dual[(0u + 58u)] = bitcast<u32>(_e418);
    dual[(0u + 59u)] = bitcast<u32>(_e423);
    dual[(0u + 60u)] = bitcast<u32>(_e428);
    dual[(0u + 61u)] = bitcast<u32>(_e433);
    dual[(0u + 62u)] = u32(_e438);
    dual[(0u + 63u)] = bitcast<u32>(_e444);
    dual[(0u + 64u)] = bitcast<u32>(_e449);
    let _e773 = ((_e78 * _e307) + ((_e68 * _e317) - (_e73 * _e312)));
    let _e778 = ((_e78 * _e312) + ((_e73 * _e307) - (_e63 * _e317)));
    let _e783 = (((_e63 * _e312) - (_e68 * _e307)) + (_e78 * _e317));
    let _e789 = (_e307 + (((_e68 * _e783) - (_e73 * _e778)) * 2f));
    let _e795 = (_e312 + (((_e73 * _e773) - (_e63 * _e783)) * 2f));
    let _e801 = (_e317 + (((_e63 * _e778) - (_e68 * _e773)) * 2f));
    let _e806 = ((_e216 * _e322) + ((_e206 * _e332) - (_e211 * _e327)));
    let _e811 = ((_e216 * _e327) + ((_e211 * _e322) - (_e201 * _e332)));
    let _e816 = (((_e201 * _e327) - (_e206 * _e322)) + (_e216 * _e332));
    let _e822 = (_e322 + (((_e206 * _e816) - (_e211 * _e811)) * 2f));
    let _e828 = (_e327 + (((_e211 * _e806) - (_e201 * _e816)) * 2f));
    let _e834 = (_e332 + (((_e201 * _e811) - (_e206 * _e806)) * 2f));
    let _e839 = ((_e98 * _e307) + ((_e88 * _e317) - (_e93 * _e312)));
    let _e844 = ((_e98 * _e312) + ((_e93 * _e307) - (_e83 * _e317)));
    let _e849 = (((_e83 * _e312) - (_e88 * _e307)) + (_e98 * _e317));
    let _e855 = (_e307 + (((_e88 * _e849) - (_e93 * _e844)) * 2f));
    let _e861 = (_e312 + (((_e93 * _e839) - (_e83 * _e849)) * 2f));
    let _e867 = (_e317 + (((_e83 * _e844) - (_e88 * _e839)) * 2f));
    let _e872 = ((_e236 * _e322) + ((_e226 * _e332) - (_e231 * _e327)));
    let _e877 = ((_e236 * _e327) + ((_e231 * _e322) - (_e221 * _e332)));
    let _e882 = (((_e221 * _e327) - (_e226 * _e322)) + (_e236 * _e332));
    let _e888 = (_e322 + (((_e226 * _e882) - (_e231 * _e877)) * 2f));
    let _e894 = (_e327 + (((_e231 * _e872) - (_e221 * _e882)) * 2f));
    let _e900 = (_e332 + (((_e221 * _e877) - (_e226 * _e872)) * 2f));
    let _e905 = ((_e78 * _e337) + ((_e68 * _e347) - (_e73 * _e342)));
    let _e910 = ((_e78 * _e342) + ((_e73 * _e337) - (_e63 * _e347)));
    let _e915 = (((_e63 * _e342) - (_e68 * _e337)) + (_e78 * _e347));
    let _e921 = (_e337 + (((_e68 * _e915) - (_e73 * _e910)) * 2f));
    let _e927 = (_e342 + (((_e73 * _e905) - (_e63 * _e915)) * 2f));
    let _e933 = (_e347 + (((_e63 * _e910) - (_e68 * _e905)) * 2f));
    let _e938 = ((_e98 * _e337) + ((_e88 * _e347) - (_e93 * _e342)));
    let _e943 = ((_e98 * _e342) + ((_e93 * _e337) - (_e83 * _e347)));
    let _e948 = (((_e83 * _e342) - (_e88 * _e337)) + (_e98 * _e347));
    let _e954 = (_e337 + (((_e88 * _e948) - (_e93 * _e943)) * 2f));
    let _e960 = (_e342 + (((_e93 * _e938) - (_e83 * _e948)) * 2f));
    let _e966 = (_e347 + (((_e83 * _e943) - (_e88 * _e938)) * 2f));
    let _e968 = (_e373 == 1u);
    frames[0u] = bitcast<u32>(_e789);
    frames[(0u + 1u)] = bitcast<u32>(_e795);
    frames[(0u + 2u)] = bitcast<u32>(_e801);
    let _e995 = (0u + 3u);
    frames[_e995] = bitcast<u32>(_e822);
    frames[(0u + 4u)] = bitcast<u32>(_e828);
    frames[(0u + 5u)] = bitcast<u32>(_e834);
    let _e1010 = (0u + 6u);
    frames[_e1010] = bitcast<u32>(_e855);
    frames[(0u + 7u)] = bitcast<u32>(_e861);
    frames[(0u + 8u)] = bitcast<u32>(_e867);
    let _e1025 = (0u + 9u);
    frames[_e1025] = bitcast<u32>(_e888);
    frames[(0u + 10u)] = bitcast<u32>(_e894);
    frames[(0u + 11u)] = bitcast<u32>(_e900);
    let _e1040 = (0u + 12u);
    frames[_e1040] = bitcast<u32>(_e921);
    frames[(0u + 13u)] = bitcast<u32>(_e927);
    frames[(0u + 14u)] = bitcast<u32>(_e933);
    let _e1055 = (0u + 15u);
    frames[_e1055] = bitcast<u32>(_e954);
    frames[(0u + 16u)] = bitcast<u32>(_e960);
    frames[(0u + 17u)] = bitcast<u32>(_e966);
    frames[(0u + 18u)] = bitcast<u32>(select(0f, _e921, _e968));
    frames[(0u + 19u)] = bitcast<u32>(select(0f, _e927, _e968));
    frames[(0u + 20u)] = bitcast<u32>(select(0f, _e933, _e968));
    frames[(0u + 21u)] = bitcast<u32>(select(0f, _e954, _e968));
    frames[(0u + 22u)] = bitcast<u32>(select(0f, _e960, _e968));
    frames[(0u + 23u)] = bitcast<u32>(select(0f, _e966, _e968));
    let _e1100 = (_e16 + 17u);
    let _e1103 = storage_0_7_[_e1100];
    let _e1108 = storage_0_7_[(_e16 + 18u)];
    let _e1113 = storage_0_7_[(_e16 + 19u)];
    lam[0u] = bitcast<u32>(_e1103);
    lam[(0u + 1u)] = bitcast<u32>(_e1108);
    lam[(0u + 2u)] = bitcast<u32>(_e1113);
    let _e1128 = (_e16 + 20u);
    let _e1131 = storage_0_7_[_e1128];
    let _e1136 = storage_0_7_[(_e16 + 21u)];
    let _e1141 = storage_0_7_[(_e16 + 22u)];
    pen[0u] = bitcast<u32>(_e1131);
    pen[(0u + 1u)] = bitcast<u32>(_e1136);
    pen[(0u + 2u)] = bitcast<u32>(_e1141);
    switch _e373 {
        case 6u: {
        }
        case 4u, 5u: {
            let _e1174 = length(vec3<f32>((((_e33 + _e789) - _e171) - _e822), (((_e38 + _e795) - _e176) - _e828), (((_e43 + _e801) - _e181) - _e834)));
            let _e1176 = length(vec3<f32>((((_e48 + _e855) - _e186) - _e888), (((_e53 + _e861) - _e191) - _e894), (((_e58 + _e867) - _e196) - _e900)));
            if (_e373 == 5u) {
                if !((_e1174 <= _e408)) {
                    let _e1185 = ((_e1174 - _e408) - ((_e1176 - _e408) * 0.99f));
                    if !((abs(_e1185) >= 0.0000001f)) {
                    } else {
                        lam[0u] = bitcast<u32>(max((_e1103 + (_e1131 * _e1185)), 0f));
                        u002e_sink = min((_e1131 + (abs(_e1185) * 10000f)), 10000f);
                        let _e1205 = u002e_sink;
                        pen[0u] = bitcast<u32>(_e1205);
                    }
                    let _e1211 = lam[0u];
                    storage_0_7_[_e1100] = bitcast<f32>(_e1211);
                    let _e1217 = pen[0u];
                    storage_0_7_[_e1128] = bitcast<f32>(_e1217);
                } else {
                    storage_0_7_[_e1100] = 0f;
                }
            } else {
                let _e1228 = ((_e1174 - _e408) - ((_e1176 - _e408) * 0.99f));
                if !((abs(_e1228) >= 0.0000001f)) {
                } else {
                    lam[0u] = bitcast<u32>((_e1103 + (_e1131 * _e1228)));
                    u002e_sink = min((_e1131 + (abs(_e1228) * 10000f)), 10000000000f);
                    let _e1246 = u002e_sink;
                    pen[0u] = bitcast<u32>(_e1246);
                }
                let _e1252 = lam[0u];
                storage_0_7_[_e1100] = bitcast<f32>(_e1252);
                let _e1258 = pen[0u];
                storage_0_7_[_e1128] = bitcast<f32>(_e1258);
            }
        }
        case 3u: {
            let _e1266 = ((_e78 * _e378) + ((_e68 * _e388) - (_e73 * _e383)));
            let _e1271 = ((_e78 * _e383) + ((_e73 * _e378) - (_e63 * _e388)));
            let _e1276 = (((_e63 * _e383) - (_e68 * _e378)) + (_e78 * _e388));
            let _e1282 = (_e378 + (((_e68 * _e1276) - (_e73 * _e1271)) * 2f));
            let _e1288 = (_e383 + (((_e73 * _e1266) - (_e63 * _e1276)) * 2f));
            let _e1294 = (_e388 + (((_e63 * _e1271) - (_e68 * _e1266)) * 2f));
            let _e1296 = length(vec3<f32>(_e1282, _e1288, _e1294));
            if (_e1296 > 0.000000001f) {
                wa_u002e_sroa_u002e_0_u002e_0_1 = (_e1282 / _e1296);
                wa_u002e_sroa_u002e_7_u002e_0_ = (_e1288 / _e1296);
                wa_u002e_sroa_u002e_9_u002e_0_ = (_e1294 / _e1296);
            } else {
                wa_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                wa_u002e_sroa_u002e_7_u002e_0_ = 0f;
                wa_u002e_sroa_u002e_9_u002e_0_ = 1f;
            }
            let _e1312 = wa_u002e_sroa_u002e_0_u002e_0_1;
            let _e1314 = wa_u002e_sroa_u002e_7_u002e_0_;
            let _e1316 = wa_u002e_sroa_u002e_9_u002e_0_;
            let _e1319 = (abs(_e1312) < 0.9f);
            let _e1322 = select(0f, 1f, _e1319);
            let _e1325 = select(1f, 0f, _e1319);
            let _e1329 = ((_e1314 * 0f) - (_e1316 * _e1325));
            let _e1333 = ((_e1316 * _e1322) - (_e1312 * 0f));
            let _e1336 = ((_e1312 * _e1325) - (_e1314 * _e1322));
            let _e1338 = length(vec3<f32>(_e1329, _e1333, _e1336));
            if (_e1338 > 0.000000001f) {
                t1_u002e_sroa_u002e_0_u002e_0_ = (_e1329 / _e1338);
                t1_u002e_sroa_u002e_6_u002e_0_ = (_e1333 / _e1338);
                t1_u002e_sroa_u002e_9_u002e_0_ = (_e1336 / _e1338);
            } else {
                t1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                t1_u002e_sroa_u002e_6_u002e_0_ = 0f;
                t1_u002e_sroa_u002e_9_u002e_0_ = 1f;
            }
            let _e1354 = t1_u002e_sroa_u002e_0_u002e_0_;
            let _e1356 = t1_u002e_sroa_u002e_6_u002e_0_;
            let _e1358 = t1_u002e_sroa_u002e_9_u002e_0_;
            let _e1376 = ((((_e33 + _e789) - _e171) - _e822) - ((((_e48 + _e855) - _e186) - _e888) * 0.99f));
            let _e1385 = ((((_e38 + _e795) - _e176) - _e828) - ((((_e53 + _e861) - _e191) - _e894) * 0.99f));
            let _e1394 = ((((_e43 + _e801) - _e181) - _e834) - ((((_e58 + _e867) - _e196) - _e900) * 0.99f));
            let _e1397 = dot(vec3<f32>(_e1354, _e1356, _e1358), vec3<f32>(_e1376, _e1385, _e1394));
            if !((abs(_e1397) >= 0.0000001f)) {
            } else {
                let _e1404 = pen[0u];
                let _e1405 = bitcast<f32>(_e1404);
                let _e1409 = lam[0u];
                lam[0u] = bitcast<u32>((bitcast<f32>(_e1409) + (_e1397 * _e1405)));
                pen[0u] = bitcast<u32>(min((_e1405 + (abs(_e1397) * 10000f)), 10000000000f));
            }
            let _e1426 = lam[0u];
            storage_0_7_[_e1100] = bitcast<f32>(_e1426);
            let _e1432 = pen[0u];
            storage_0_7_[_e1128] = bitcast<f32>(_e1432);
            let _e1438 = dot(vec3<f32>(((_e1316 * _e1356) - (_e1314 * _e1358)), ((_e1312 * _e1358) - (_e1316 * _e1354)), ((_e1314 * _e1354) - (_e1312 * _e1356))), vec3<f32>(_e1376, _e1385, _e1394));
            if !((abs(_e1438) >= 0.0000001f)) {
            } else {
                let _e1444 = (0u + 1u);
                let _e1447 = pen[_e1444];
                let _e1448 = bitcast<f32>(_e1447);
                let _e1451 = (0u + 1u);
                let _e1454 = lam[_e1451];
                lam[_e1451] = bitcast<u32>((bitcast<f32>(_e1454) + (_e1438 * _e1448)));
                pen[_e1444] = bitcast<u32>(min((_e1448 + (abs(_e1438) * 10000f)), 10000000000f));
            }
            let _e1475 = lam[(0u + 1u)];
            storage_0_7_[(_e16 + 18u)] = bitcast<f32>(_e1475);
            let _e1485 = pen[(0u + 1u)];
            storage_0_7_[(_e16 + 21u)] = bitcast<f32>(_e1485);
        }
        default: {
            lane1_u002e_sroa_u002e_0_u002e_0_ = 0u;
            loop {
                let _e1500 = lane1_u002e_sroa_u002e_0_u002e_0_;
                let _e1504 = dual[((0u + 12u) + _e1500)];
                let _e1509 = frames[(0u + _e1500)];
                let _e1515 = dual[((0u + 29u) + _e1500)];
                let _e1521 = frames[(_e995 + _e1500)];
                let _e1523 = (((bitcast<f32>(_e1504) + bitcast<f32>(_e1509)) - bitcast<f32>(_e1515)) - bitcast<f32>(_e1521));
                let _e1527 = dual[((0u + 15u) + _e1500)];
                let _e1532 = frames[(_e1010 + _e1500)];
                let _e1538 = dual[((0u + 32u) + _e1500)];
                let _e1544 = frames[(_e1025 + _e1500)];
                let _e1546 = (((bitcast<f32>(_e1527) + bitcast<f32>(_e1532)) - bitcast<f32>(_e1538)) - bitcast<f32>(_e1544));
                if _e968 {
                    let _e1550 = frames[(_e1040 + _e1500)];
                    let _e1556 = frames[(_e1055 + _e1500)];
                    _192_u002e_sink = (_e1546 + bitcast<f32>(_e1556));
                    _189_u002e_sink = (_e1523 + bitcast<f32>(_e1550));
                } else {
                    _192_u002e_sink = _e1546;
                    _189_u002e_sink = _e1523;
                }
                let _e1564 = _192_u002e_sink;
                let _e1566 = _189_u002e_sink;
                let _e1569 = (_e1566 - (_e1564 * 0.99f));
                if !((abs(_e1569) >= 0.0000001f)) {
                } else {
                    let _e1574 = (0u + _e1500);
                    let _e1577 = pen[_e1574];
                    let _e1578 = bitcast<f32>(_e1577);
                    let _e1580 = (0u + _e1500);
                    let _e1583 = lam[_e1580];
                    lam[_e1580] = bitcast<u32>((bitcast<f32>(_e1583) + (_e1569 * _e1578)));
                    pen[_e1574] = bitcast<u32>(min((_e1578 + (abs(_e1569) * 10000f)), 10000000000f));
                }
                let _e1602 = lam[(0u + _e1500)];
                storage_0_7_[(_e1500 + _e1100)] = bitcast<f32>(_e1602);
                let _e1610 = pen[(0u + _e1500)];
                storage_0_7_[(_e1500 + _e1128)] = bitcast<f32>(_e1610);
                let _e1615 = (_e1500 + 1u);
                if (_e1615 == 3u) {
                    break;
                } else {
                    lane1_u002e_sroa_u002e_0_u002e_0_ = _e1615;
                    continue;
                }
            }
        }
    }
    if _e968 {
        let _e1625 = ((_e73 * _e206) + (((_e78 * _e201) - (_e63 * _e216)) - (_e68 * _e211)));
        let _e1632 = ((((_e78 * _e206) + (_e63 * _e211)) - (_e68 * _e216)) - (_e73 * _e201));
        let _e1639 = (((_e68 * _e201) + ((_e78 * _e211) - (_e63 * _e206))) - (_e73 * _e216));
        let _e1646 = ((_e73 * _e211) + ((_e68 * _e206) + ((_e63 * _e201) + (_e78 * _e216))));
        let _e1653 = ((_e93 * _e226) + (((_e98 * _e221) - (_e83 * _e236)) - (_e88 * _e231)));
        let _e1660 = ((((_e98 * _e226) + (_e83 * _e231)) - (_e88 * _e236)) - (_e93 * _e221));
        let _e1667 = (((_e88 * _e221) + ((_e98 * _e231) - (_e83 * _e226))) - (_e93 * _e236));
        let _e1674 = ((_e93 * _e231) + ((_e88 * _e226) + ((_e83 * _e221) + (_e98 * _e236))));
        let _e1675 = -(_e357);
        let _e1682 = ((_e1639 * _e357) + (((_e1625 * _e367) - (_e1646 * _e352)) - (_e1632 * _e362)));
        let _e1689 = ((((_e1625 * _e362) - (_e1646 * _e357)) + (_e1632 * _e367)) - (_e1639 * _e352));
        let _e1696 = ((_e1639 * _e367) + ((_e1632 * _e352) + ((_e1625 * _e1675) - (_e1646 * _e362))));
        let _e1703 = ((_e1639 * _e362) + ((_e1632 * _e357) + ((_e1625 * _e352) + (_e1646 * _e367))));
        let _e1705 = (_e1703 < 0f);
        let _e1709 = select(_e1696, -(_e1696), _e1705);
        let _e1710 = select(_e1689, -(_e1689), _e1705);
        let _e1711 = select(_e1682, -(_e1682), _e1705);
        let _e1713 = length(vec3<f32>(_e1711, _e1710, _e1709));
        if (_e1713 < 0.000000001f) {
            diff_u002e_sroa_u002e_0_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_7_u002e_0_ = 0f;
        } else {
            let _e1725 = (atan2(_e1713, abs(_e1703)) * 2f);
            diff_u002e_sroa_u002e_0_u002e_0_ = ((_e1711 * _e1725) / _e1713);
            diff_u002e_sroa_u002e_5_u002e_0_ = ((_e1710 * _e1725) / _e1713);
            diff_u002e_sroa_u002e_7_u002e_0_ = ((_e1709 * _e1725) / _e1713);
        }
        let _e1736 = diff_u002e_sroa_u002e_0_u002e_0_;
        let _e1738 = diff_u002e_sroa_u002e_5_u002e_0_;
        let _e1740 = diff_u002e_sroa_u002e_7_u002e_0_;
        let _e1747 = ((_e1667 * _e357) + (((_e1653 * _e367) - (_e1674 * _e352)) - (_e1660 * _e362)));
        let _e1754 = ((((_e1653 * _e362) - (_e1674 * _e357)) + (_e1660 * _e367)) - (_e1667 * _e352));
        let _e1761 = ((_e1667 * _e367) + ((_e1660 * _e352) + ((_e1653 * _e1675) - (_e1674 * _e362))));
        let _e1768 = ((_e1667 * _e362) + ((_e1660 * _e357) + ((_e1653 * _e352) + (_e1674 * _e367))));
        let _e1770 = (_e1768 < 0f);
        let _e1774 = select(_e1761, -(_e1761), _e1770);
        let _e1775 = select(_e1754, -(_e1754), _e1770);
        let _e1776 = select(_e1747, -(_e1747), _e1770);
        let _e1778 = length(vec3<f32>(_e1776, _e1775, _e1774));
        if (_e1778 < 0.000000001f) {
            diff0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            diff0_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff0_u002e_sroa_u002e_7_u002e_0_ = 0f;
        } else {
            let _e1790 = (atan2(_e1778, abs(_e1768)) * 2f);
            diff0_u002e_sroa_u002e_0_u002e_0_ = (((_e1776 * _e1790) / _e1778) * 0.99f);
            diff0_u002e_sroa_u002e_5_u002e_0_ = (((_e1775 * _e1790) / _e1778) * 0.99f);
            diff0_u002e_sroa_u002e_7_u002e_0_ = (((_e1774 * _e1790) / _e1778) * 0.99f);
        }
        let _e1807 = diff0_u002e_sroa_u002e_0_u002e_0_;
        let _e1809 = diff0_u002e_sroa_u002e_5_u002e_0_;
        let _e1811 = diff0_u002e_sroa_u002e_7_u002e_0_;
        let _e1813 = (_e16 + 23u);
        let _e1816 = storage_0_7_[_e1813];
        let _e1821 = storage_0_7_[(_e16 + 24u)];
        let _e1826 = storage_0_7_[(_e16 + 25u)];
        let _e1828 = (_e16 + 26u);
        let _e1831 = storage_0_7_[_e1828];
        let _e1836 = storage_0_7_[(_e16 + 27u)];
        let _e1841 = storage_0_7_[(_e16 + 28u)];
        let _e1842 = (_e1736 - _e1807);
        if !((abs(_e1842) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_0_u002e_0_ = _e1816;
            pen_u002e_sroa_u002e_0_u002e_0_ = _e1831;
        } else {
            lam_u002e_sroa_u002e_0_u002e_0_ = (_e1816 + (_e1842 * _e1831));
            pen_u002e_sroa_u002e_0_u002e_0_ = min((_e1831 + (abs(_e1842) * 100f)), 10000000000f);
        }
        let _e1860 = lam_u002e_sroa_u002e_0_u002e_0_;
        let _e1862 = pen_u002e_sroa_u002e_0_u002e_0_;
        storage_0_7_[_e1813] = _e1860;
        storage_0_7_[_e1828] = _e1862;
        let _e1867 = (_e1738 - _e1809);
        if !((abs(_e1867) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_6_u002e_0_ = _e1821;
            pen_u002e_sroa_u002e_6_u002e_0_ = _e1836;
        } else {
            lam_u002e_sroa_u002e_6_u002e_0_ = (_e1821 + (_e1867 * _e1836));
            pen_u002e_sroa_u002e_6_u002e_0_ = min((_e1836 + (abs(_e1867) * 100f)), 10000000000f);
        }
        let _e1885 = lam_u002e_sroa_u002e_6_u002e_0_;
        let _e1887 = pen_u002e_sroa_u002e_6_u002e_0_;
        storage_0_7_[(_e16 + 24u)] = _e1885;
        storage_0_7_[(_e16 + 27u)] = _e1887;
        let _e1896 = (_e1740 - _e1811);
        if !((abs(_e1896) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_10_u002e_0_ = _e1826;
            pen_u002e_sroa_u002e_10_u002e_0_ = _e1841;
        } else {
            lam_u002e_sroa_u002e_10_u002e_0_ = (_e1826 + (_e1896 * _e1841));
            pen_u002e_sroa_u002e_10_u002e_0_ = min((_e1841 + (abs(_e1896) * 100f)), 10000000000f);
        }
        let _e1914 = lam_u002e_sroa_u002e_10_u002e_0_;
        let _e1916 = pen_u002e_sroa_u002e_10_u002e_0_;
        storage_0_7_[(_e16 + 25u)] = _e1914;
        storage_0_7_[(_e16 + 28u)] = _e1916;
    }
    if ((_e373 & 4294967294u) == 2u) {
        let _e1933 = ((_e78 * _e378) + ((_e68 * _e388) - (_e73 * _e383)));
        let _e1938 = ((_e78 * _e383) + ((_e73 * _e378) - (_e63 * _e388)));
        let _e1943 = (((_e63 * _e383) - (_e68 * _e378)) + (_e78 * _e388));
        let _e1966 = ((_e216 * _e393) + ((_e206 * _e403) - (_e211 * _e398)));
        let _e1971 = ((_e216 * _e398) + ((_e211 * _e393) - (_e201 * _e403)));
        let _e1976 = (((_e201 * _e398) - (_e206 * _e393)) + (_e216 * _e403));
        let _e1999 = ((_e98 * _e378) + ((_e88 * _e388) - (_e93 * _e383)));
        let _e2004 = ((_e98 * _e383) + ((_e93 * _e378) - (_e83 * _e388)));
        let _e2009 = (((_e83 * _e383) - (_e88 * _e378)) + (_e98 * _e388));
        let _e2015 = (_e378 + (((_e88 * _e2009) - (_e93 * _e2004)) * 2f));
        let _e2021 = (_e383 + (((_e93 * _e1999) - (_e83 * _e2009)) * 2f));
        let _e2027 = (_e388 + (((_e83 * _e2004) - (_e88 * _e1999)) * 2f));
        let _e2032 = ((_e236 * _e393) + ((_e226 * _e403) - (_e231 * _e398)));
        let _e2037 = ((_e236 * _e398) + ((_e231 * _e393) - (_e221 * _e403)));
        let _e2042 = (((_e221 * _e398) - (_e226 * _e393)) + (_e236 * _e403));
        let _e2063 = (abs(_e2015) < 0.9f);
        let _e2066 = select(0f, 1f, _e2063);
        let _e2069 = select(1f, 0f, _e2063);
        let _e2073 = ((_e2021 * 0f) - (_e2027 * _e2069));
        let _e2077 = ((_e2027 * _e2066) - (_e2015 * 0f));
        let _e2080 = ((_e2015 * _e2069) - (_e2021 * _e2066));
        let _e2082 = length(vec3<f32>(_e2073, _e2077, _e2080));
        if (_e2082 > 0.000000001f) {
            t1_u002e_sroa_u002e_0_u002e_0_1 = (_e2073 / _e2082);
            t1_u002e_sroa_u002e_6_u002e_0_1 = (_e2077 / _e2082);
            t1_u002e_sroa_u002e_9_u002e_0_1 = (_e2080 / _e2082);
        } else {
            t1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            t1_u002e_sroa_u002e_6_u002e_0_1 = 0f;
            t1_u002e_sroa_u002e_9_u002e_0_1 = 1f;
        }
        let _e2098 = t1_u002e_sroa_u002e_0_u002e_0_1;
        let _e2100 = t1_u002e_sroa_u002e_6_u002e_0_1;
        let _e2102 = t1_u002e_sroa_u002e_9_u002e_0_1;
        let _e2105 = ((_e2027 * _e2100) - (_e2021 * _e2102));
        let _e2108 = ((_e2015 * _e2102) - (_e2027 * _e2098));
        let _e2111 = ((_e2021 * _e2098) - (_e2015 * _e2100));
        let _e2113 = (_e16 + 23u);
        let _e2116 = storage_0_7_[_e2113];
        let _e2121 = storage_0_7_[(_e16 + 24u)];
        let _e2128 = (_e16 + 26u);
        let _e2131 = storage_0_7_[_e2128];
        let _e2136 = storage_0_7_[(_e16 + 27u)];
        let _e2142 = ((_e378 + (((_e68 * _e1943) - (_e73 * _e1938)) * 2f)) - (_e393 + (((_e206 * _e1976) - (_e211 * _e1971)) * 2f)));
        let _e2143 = ((_e383 + (((_e73 * _e1933) - (_e63 * _e1943)) * 2f)) - (_e398 + (((_e211 * _e1966) - (_e201 * _e1976)) * 2f)));
        let _e2144 = ((_e388 + (((_e63 * _e1938) - (_e68 * _e1933)) * 2f)) - (_e403 + (((_e201 * _e1971) - (_e206 * _e1966)) * 2f)));
        let _e2145 = (_e2015 - (_e393 + (((_e226 * _e2042) - (_e231 * _e2037)) * 2f)));
        let _e2146 = (_e2021 - (_e398 + (((_e231 * _e2032) - (_e221 * _e2042)) * 2f)));
        let _e2147 = (_e2027 - (_e403 + (((_e221 * _e2037) - (_e226 * _e2032)) * 2f)));
        let _e2156 = (dot(vec3<f32>(_e2098, _e2100, _e2102), vec3<f32>(_e2142, _e2143, _e2144)) - (dot(vec3<f32>(_e2098, _e2100, _e2102), vec3<f32>(_e2145, _e2146, _e2147)) * 0.99f));
        if !((abs(_e2156) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_0_u002e_0_1 = _e2116;
            pen_u002e_sroa_u002e_0_u002e_0_1 = _e2131;
        } else {
            lam_u002e_sroa_u002e_0_u002e_0_1 = ((_e2156 * _e2131) + _e2116);
            pen_u002e_sroa_u002e_0_u002e_0_1 = min((_e2131 + (abs(_e2156) * 100f)), 10000000000f);
        }
        let _e2174 = lam_u002e_sroa_u002e_0_u002e_0_1;
        let _e2176 = pen_u002e_sroa_u002e_0_u002e_0_1;
        storage_0_7_[_e2113] = _e2174;
        storage_0_7_[_e2128] = _e2176;
        let _e2189 = (dot(vec3<f32>(_e2105, _e2108, _e2111), vec3<f32>(_e2142, _e2143, _e2144)) - (dot(vec3<f32>(_e2105, _e2108, _e2111), vec3<f32>(_e2145, _e2146, _e2147)) * 0.99f));
        if !((abs(_e2189) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_6_u002e_0_1 = _e2121;
            pen_u002e_sroa_u002e_6_u002e_0_1 = _e2136;
        } else {
            lam_u002e_sroa_u002e_6_u002e_0_1 = ((_e2189 * _e2136) + _e2121);
            pen_u002e_sroa_u002e_6_u002e_0_1 = min((_e2136 + (abs(_e2189) * 100f)), 10000000000f);
        }
        let _e2207 = lam_u002e_sroa_u002e_6_u002e_0_1;
        let _e2209 = pen_u002e_sroa_u002e_6_u002e_0_1;
        storage_0_7_[(_e16 + 24u)] = _e2207;
        storage_0_7_[(_e16 + 27u)] = _e2209;
    }
    if !((_e413 <= _e418)) {
    } else {
        switch _e373 {
            case 2u: {
                let _e2253 = (atan2(dot(vec3<f32>(((_e73 * _e206) + (((_e78 * _e201) - (_e63 * _e216)) - (_e68 * _e211))), ((((_e78 * _e206) + (_e63 * _e211)) - (_e68 * _e216)) - (_e73 * _e201)), (((_e68 * _e201) + ((_e78 * _e211) - (_e63 * _e206))) - (_e73 * _e216))), vec3<f32>(_e378, _e383, _e388)), ((_e73 * _e211) + ((_e68 * _e206) + ((_e63 * _e201) + (_e78 * _e216))))) * 2f);
                let _e2262 = ((_e2253 - (floor(((_e2253 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e408);
                let _e2270 = (_e2262 - (floor(((_e2262 + 3.1415927f) / 6.2831855f)) * 6.2831855f));
                let _e2274 = !((_e2270 <= (_e413 + 0.005f)));
                let _e2278 = !((_e2270 >= (_e418 + -0.005f)));
                if (_e2274 & _e2278) {
                    if (_e423 < 0f) {
                        state_u002e_sroa_u002e_0_u002e_0_1 = 1u;
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_1 = select(0u, 2u, (_e423 > 0f));
                    }
                } else {
                    state_u002e_sroa_u002e_0_u002e_0_1 = select(1u, select(2u, 0u, _e2278), _e2274);
                }
                let _e2297 = state_u002e_sroa_u002e_0_u002e_0_1;
                if (_e2297 == 0u) {
                    storage_0_7_[_e420] = 0f;
                } else {
                    let _e2304 = (_e2297 == 1u);
                    let _e2338 = (atan2(dot(vec3<f32>(((_e93 * _e226) + (((_e98 * _e221) - (_e83 * _e236)) - (_e88 * _e231))), ((((_e98 * _e226) + (_e83 * _e231)) - (_e88 * _e236)) - (_e93 * _e221)), (((_e88 * _e221) + ((_e98 * _e231) - (_e83 * _e226))) - (_e93 * _e236))), vec3<f32>(_e378, _e383, _e388)), ((_e93 * _e231) + ((_e88 * _e226) + ((_e83 * _e221) + (_e98 * _e236))))) * 2f);
                    let _e2347 = ((_e2338 - (floor(((_e2338 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e408);
                    let _e2356 = select(_e418, _e413, _e2304);
                    let _e2357 = ((_e2347 - (floor(((_e2347 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e2356);
                    if _e2304 {
                        violation_u002e_sroa_u002e_0_u002e_0_1 = min(_e2357, 0f);
                    } else {
                        violation_u002e_sroa_u002e_0_u002e_0_1 = max(_e2357, 0f);
                    }
                    let _e2365 = violation_u002e_sroa_u002e_0_u002e_0_1;
                    let _e2369 = ((_e2270 - _e2356) - (_e2365 * 0.99f));
                    if !((abs(_e2369) >= 0.0000001f)) {
                    } else {
                        let _e2375 = (_e16 + 28u);
                        let _e2378 = storage_0_7_[_e2375];
                        let _e2380 = (_e423 + (_e2369 * _e2378));
                        if _e2304 {
                            dual_u002e_sroa_u002e_0_u002e_0_ = min(_e2380, 0f);
                        } else {
                            dual_u002e_sroa_u002e_0_u002e_0_ = max(_e2380, 0f);
                        }
                        let _e2388 = dual_u002e_sroa_u002e_0_u002e_0_;
                        storage_0_7_[_e420] = _e2388;
                        storage_0_7_[_e2375] = min((_e2378 + (abs(_e2369) * 100f)), 10000f);
                    }
                }
            }
            case 3u: {
                let _e2403 = ((_e78 * _e378) + ((_e68 * _e388) - (_e73 * _e383)));
                let _e2408 = ((_e78 * _e383) + ((_e73 * _e378) - (_e63 * _e388)));
                let _e2413 = (((_e63 * _e383) - (_e68 * _e378)) + (_e78 * _e388));
                let _e2419 = (_e378 + (((_e68 * _e2413) - (_e73 * _e2408)) * 2f));
                let _e2425 = (_e383 + (((_e73 * _e2403) - (_e63 * _e2413)) * 2f));
                let _e2431 = (_e388 + (((_e63 * _e2408) - (_e68 * _e2403)) * 2f));
                let _e2433 = length(vec3<f32>(_e2419, _e2425, _e2431));
                if (_e2433 > 0.000000001f) {
                    wa_u002e_sroa_u002e_0_u002e_0_ = (_e2419 / _e2433);
                    wa_u002e_sroa_u002e_6_u002e_0_ = (_e2425 / _e2433);
                    wa_u002e_sroa_u002e_8_u002e_0_ = (_e2431 / _e2433);
                } else {
                    wa_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    wa_u002e_sroa_u002e_6_u002e_0_ = 0f;
                    wa_u002e_sroa_u002e_8_u002e_0_ = 1f;
                }
                let _e2449 = wa_u002e_sroa_u002e_0_u002e_0_;
                let _e2451 = wa_u002e_sroa_u002e_6_u002e_0_;
                let _e2453 = wa_u002e_sroa_u002e_8_u002e_0_;
                let _e2466 = (dot(vec3<f32>(_e2449, _e2451, _e2453), vec3<f32>((((_e171 + _e822) - _e33) - _e789), (((_e176 + _e828) - _e38) - _e795), (((_e181 + _e834) - _e43) - _e801))) - _e408);
                let _e2470 = !((_e2466 <= (_e413 + 0.002f)));
                let _e2474 = !((_e2466 >= (_e418 + -0.002f)));
                if (_e2470 & _e2474) {
                    if (_e423 < 0f) {
                        state_u002e_sroa_u002e_0_u002e_0_ = 1u;
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_ = select(0u, 2u, (_e423 > 0f));
                    }
                } else {
                    state_u002e_sroa_u002e_0_u002e_0_ = select(1u, select(2u, 0u, _e2474), _e2470);
                }
                let _e2493 = state_u002e_sroa_u002e_0_u002e_0_;
                if (_e2493 == 0u) {
                    storage_0_7_[_e420] = 0f;
                } else {
                    let _e2500 = (_e2493 == 1u);
                    let _e2505 = ((_e98 * _e378) + ((_e88 * _e388) - (_e93 * _e383)));
                    let _e2510 = ((_e98 * _e383) + ((_e93 * _e378) - (_e83 * _e388)));
                    let _e2515 = (((_e83 * _e383) - (_e88 * _e378)) + (_e98 * _e388));
                    let _e2521 = (_e378 + (((_e88 * _e2515) - (_e93 * _e2510)) * 2f));
                    let _e2527 = (_e383 + (((_e93 * _e2505) - (_e83 * _e2515)) * 2f));
                    let _e2533 = (_e388 + (((_e83 * _e2510) - (_e88 * _e2505)) * 2f));
                    let _e2535 = length(vec3<f32>(_e2521, _e2527, _e2533));
                    if (_e2535 > 0.000000001f) {
                        axis0_u002e_sroa_u002e_0_u002e_0_ = (_e2521 / _e2535);
                        axis0_u002e_sroa_u002e_5_u002e_0_ = (_e2527 / _e2535);
                        axis0_u002e_sroa_u002e_7_u002e_0_ = (_e2533 / _e2535);
                    } else {
                        axis0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        axis0_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        axis0_u002e_sroa_u002e_7_u002e_0_ = 1f;
                    }
                    let _e2551 = axis0_u002e_sroa_u002e_0_u002e_0_;
                    let _e2553 = axis0_u002e_sroa_u002e_5_u002e_0_;
                    let _e2555 = axis0_u002e_sroa_u002e_7_u002e_0_;
                    let _e2569 = select(_e418, _e413, _e2500);
                    let _e2570 = ((dot(vec3<f32>(_e2551, _e2553, _e2555), vec3<f32>((((_e186 + _e888) - _e48) - _e855), (((_e191 + _e894) - _e53) - _e861), (((_e196 + _e900) - _e58) - _e867))) - _e408) - _e2569);
                    if _e2500 {
                        violation_u002e_sroa_u002e_0_u002e_0_ = min(_e2570, 0f);
                    } else {
                        violation_u002e_sroa_u002e_0_u002e_0_ = max(_e2570, 0f);
                    }
                    let _e2578 = violation_u002e_sroa_u002e_0_u002e_0_;
                    let _e2582 = ((_e2466 - _e2569) - (_e2578 * 0.99f));
                    if !((abs(_e2582) >= 0.0000001f)) {
                    } else {
                        let _e2588 = (_e16 + 22u);
                        let _e2591 = storage_0_7_[_e2588];
                        let _e2593 = (_e423 + (_e2582 * _e2591));
                        if _e2500 {
                            dual2_u002e_sroa_u002e_0_u002e_0_ = min(_e2593, 0f);
                        } else {
                            dual2_u002e_sroa_u002e_0_u002e_0_ = max(_e2593, 0f);
                        }
                        let _e2601 = dual2_u002e_sroa_u002e_0_u002e_0_;
                        storage_0_7_[_e420] = _e2601;
                        storage_0_7_[_e2588] = min((_e2591 + (abs(_e2582) * 10000f)), 10000f);
                    }
                }
            }
            default: {
            }
        }
    }
    return;
}
