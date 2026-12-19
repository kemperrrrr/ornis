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
    var _112_u002e_sink: f32;
    var _115_u002e_sink: f32;
    var axis0_u002e_sroa_u002e_0_u002e_0_: f32;
    var axis0_u002e_sroa_u002e_5_u002e_0_: f32;
    var axis0_u002e_sroa_u002e_7_u002e_0_: f32;
    var diff0_u002e_sroa_u002e_0_u002e_0_: f32;
    var diff0_u002e_sroa_u002e_5_u002e_0_: f32;
    var diff0_u002e_sroa_u002e_7_u002e_0_: f32;
    var diff_u002e_sroa_u002e_0_u002e_0_: f32;
    var diff_u002e_sroa_u002e_5_u002e_0_: f32;
    var diff_u002e_sroa_u002e_7_u002e_0_: f32;
    var dual: array<u32, 60>;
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
    let _e16 = (_e13 + (global_invocation_id.x * 44u));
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
    let _e723 = ((_e78 * _e307) + ((_e68 * _e317) - (_e73 * _e312)));
    let _e728 = ((_e78 * _e312) + ((_e73 * _e307) - (_e63 * _e317)));
    let _e733 = (((_e63 * _e312) - (_e68 * _e307)) + (_e78 * _e317));
    let _e739 = (_e307 + (((_e68 * _e733) - (_e73 * _e728)) * 2f));
    let _e745 = (_e312 + (((_e73 * _e723) - (_e63 * _e733)) * 2f));
    let _e751 = (_e317 + (((_e63 * _e728) - (_e68 * _e723)) * 2f));
    let _e756 = ((_e216 * _e322) + ((_e206 * _e332) - (_e211 * _e327)));
    let _e761 = ((_e216 * _e327) + ((_e211 * _e322) - (_e201 * _e332)));
    let _e766 = (((_e201 * _e327) - (_e206 * _e322)) + (_e216 * _e332));
    let _e772 = (_e322 + (((_e206 * _e766) - (_e211 * _e761)) * 2f));
    let _e778 = (_e327 + (((_e211 * _e756) - (_e201 * _e766)) * 2f));
    let _e784 = (_e332 + (((_e201 * _e761) - (_e206 * _e756)) * 2f));
    let _e789 = ((_e98 * _e307) + ((_e88 * _e317) - (_e93 * _e312)));
    let _e794 = ((_e98 * _e312) + ((_e93 * _e307) - (_e83 * _e317)));
    let _e799 = (((_e83 * _e312) - (_e88 * _e307)) + (_e98 * _e317));
    let _e805 = (_e307 + (((_e88 * _e799) - (_e93 * _e794)) * 2f));
    let _e811 = (_e312 + (((_e93 * _e789) - (_e83 * _e799)) * 2f));
    let _e817 = (_e317 + (((_e83 * _e794) - (_e88 * _e789)) * 2f));
    let _e822 = ((_e236 * _e322) + ((_e226 * _e332) - (_e231 * _e327)));
    let _e827 = ((_e236 * _e327) + ((_e231 * _e322) - (_e221 * _e332)));
    let _e832 = (((_e221 * _e327) - (_e226 * _e322)) + (_e236 * _e332));
    let _e838 = (_e322 + (((_e226 * _e832) - (_e231 * _e827)) * 2f));
    let _e844 = (_e327 + (((_e231 * _e822) - (_e221 * _e832)) * 2f));
    let _e850 = (_e332 + (((_e221 * _e827) - (_e226 * _e822)) * 2f));
    let _e855 = ((_e78 * _e337) + ((_e68 * _e347) - (_e73 * _e342)));
    let _e860 = ((_e78 * _e342) + ((_e73 * _e337) - (_e63 * _e347)));
    let _e865 = (((_e63 * _e342) - (_e68 * _e337)) + (_e78 * _e347));
    let _e871 = (_e337 + (((_e68 * _e865) - (_e73 * _e860)) * 2f));
    let _e877 = (_e342 + (((_e73 * _e855) - (_e63 * _e865)) * 2f));
    let _e883 = (_e347 + (((_e63 * _e860) - (_e68 * _e855)) * 2f));
    let _e888 = ((_e98 * _e337) + ((_e88 * _e347) - (_e93 * _e342)));
    let _e893 = ((_e98 * _e342) + ((_e93 * _e337) - (_e83 * _e347)));
    let _e898 = (((_e83 * _e342) - (_e88 * _e337)) + (_e98 * _e347));
    let _e904 = (_e337 + (((_e88 * _e898) - (_e93 * _e893)) * 2f));
    let _e910 = (_e342 + (((_e93 * _e888) - (_e83 * _e898)) * 2f));
    let _e916 = (_e347 + (((_e83 * _e893) - (_e88 * _e888)) * 2f));
    let _e918 = (_e373 == 1u);
    frames[0u] = bitcast<u32>(_e739);
    frames[(0u + 1u)] = bitcast<u32>(_e745);
    frames[(0u + 2u)] = bitcast<u32>(_e751);
    let _e945 = (0u + 3u);
    frames[_e945] = bitcast<u32>(_e772);
    frames[(0u + 4u)] = bitcast<u32>(_e778);
    frames[(0u + 5u)] = bitcast<u32>(_e784);
    let _e960 = (0u + 6u);
    frames[_e960] = bitcast<u32>(_e805);
    frames[(0u + 7u)] = bitcast<u32>(_e811);
    frames[(0u + 8u)] = bitcast<u32>(_e817);
    let _e975 = (0u + 9u);
    frames[_e975] = bitcast<u32>(_e838);
    frames[(0u + 10u)] = bitcast<u32>(_e844);
    frames[(0u + 11u)] = bitcast<u32>(_e850);
    let _e990 = (0u + 12u);
    frames[_e990] = bitcast<u32>(_e871);
    frames[(0u + 13u)] = bitcast<u32>(_e877);
    frames[(0u + 14u)] = bitcast<u32>(_e883);
    let _e1005 = (0u + 15u);
    frames[_e1005] = bitcast<u32>(_e904);
    frames[(0u + 16u)] = bitcast<u32>(_e910);
    frames[(0u + 17u)] = bitcast<u32>(_e916);
    frames[(0u + 18u)] = bitcast<u32>(select(0f, _e871, _e918));
    frames[(0u + 19u)] = bitcast<u32>(select(0f, _e877, _e918));
    frames[(0u + 20u)] = bitcast<u32>(select(0f, _e883, _e918));
    frames[(0u + 21u)] = bitcast<u32>(select(0f, _e904, _e918));
    frames[(0u + 22u)] = bitcast<u32>(select(0f, _e910, _e918));
    frames[(0u + 23u)] = bitcast<u32>(select(0f, _e916, _e918));
    let _e1050 = (_e16 + 17u);
    let _e1053 = storage_0_7_[_e1050];
    let _e1058 = storage_0_7_[(_e16 + 18u)];
    let _e1063 = storage_0_7_[(_e16 + 19u)];
    lam[0u] = bitcast<u32>(_e1053);
    lam[(0u + 1u)] = bitcast<u32>(_e1058);
    lam[(0u + 2u)] = bitcast<u32>(_e1063);
    let _e1078 = (_e16 + 20u);
    let _e1081 = storage_0_7_[_e1078];
    let _e1086 = storage_0_7_[(_e16 + 21u)];
    let _e1091 = storage_0_7_[(_e16 + 22u)];
    pen[0u] = bitcast<u32>(_e1081);
    pen[(0u + 1u)] = bitcast<u32>(_e1086);
    pen[(0u + 2u)] = bitcast<u32>(_e1091);
    if (_e373 == 3u) {
        let _e1111 = ((_e78 * _e378) + ((_e68 * _e388) - (_e73 * _e383)));
        let _e1116 = ((_e78 * _e383) + ((_e73 * _e378) - (_e63 * _e388)));
        let _e1121 = (((_e63 * _e383) - (_e68 * _e378)) + (_e78 * _e388));
        let _e1127 = (_e378 + (((_e68 * _e1121) - (_e73 * _e1116)) * 2f));
        let _e1133 = (_e383 + (((_e73 * _e1111) - (_e63 * _e1121)) * 2f));
        let _e1139 = (_e388 + (((_e63 * _e1116) - (_e68 * _e1111)) * 2f));
        let _e1141 = length(vec3<f32>(_e1127, _e1133, _e1139));
        if (_e1141 > 0.000000001f) {
            wa_u002e_sroa_u002e_0_u002e_0_1 = (_e1127 / _e1141);
            wa_u002e_sroa_u002e_7_u002e_0_ = (_e1133 / _e1141);
            wa_u002e_sroa_u002e_9_u002e_0_ = (_e1139 / _e1141);
        } else {
            wa_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            wa_u002e_sroa_u002e_7_u002e_0_ = 0f;
            wa_u002e_sroa_u002e_9_u002e_0_ = 1f;
        }
        let _e1157 = wa_u002e_sroa_u002e_0_u002e_0_1;
        let _e1159 = wa_u002e_sroa_u002e_7_u002e_0_;
        let _e1161 = wa_u002e_sroa_u002e_9_u002e_0_;
        let _e1164 = (abs(_e1157) < 0.9f);
        let _e1167 = select(0f, 1f, _e1164);
        let _e1170 = select(1f, 0f, _e1164);
        let _e1174 = ((_e1159 * 0f) - (_e1161 * _e1170));
        let _e1178 = ((_e1161 * _e1167) - (_e1157 * 0f));
        let _e1181 = ((_e1157 * _e1170) - (_e1159 * _e1167));
        let _e1183 = length(vec3<f32>(_e1174, _e1178, _e1181));
        if (_e1183 > 0.000000001f) {
            t1_u002e_sroa_u002e_0_u002e_0_ = (_e1174 / _e1183);
            t1_u002e_sroa_u002e_6_u002e_0_ = (_e1178 / _e1183);
            t1_u002e_sroa_u002e_9_u002e_0_ = (_e1181 / _e1183);
        } else {
            t1_u002e_sroa_u002e_0_u002e_0_ = 0f;
            t1_u002e_sroa_u002e_6_u002e_0_ = 0f;
            t1_u002e_sroa_u002e_9_u002e_0_ = 1f;
        }
        let _e1199 = t1_u002e_sroa_u002e_0_u002e_0_;
        let _e1201 = t1_u002e_sroa_u002e_6_u002e_0_;
        let _e1203 = t1_u002e_sroa_u002e_9_u002e_0_;
        let _e1221 = ((((_e33 + _e739) - _e171) - _e772) - ((((_e48 + _e805) - _e186) - _e838) * 0.99f));
        let _e1230 = ((((_e38 + _e745) - _e176) - _e778) - ((((_e53 + _e811) - _e191) - _e844) * 0.99f));
        let _e1239 = ((((_e43 + _e751) - _e181) - _e784) - ((((_e58 + _e817) - _e196) - _e850) * 0.99f));
        let _e1242 = dot(vec3<f32>(_e1199, _e1201, _e1203), vec3<f32>(_e1221, _e1230, _e1239));
        if !((abs(_e1242) >= 0.0000001f)) {
        } else {
            let _e1249 = pen[0u];
            let _e1250 = bitcast<f32>(_e1249);
            let _e1254 = lam[0u];
            lam[0u] = bitcast<u32>((bitcast<f32>(_e1254) + (_e1242 * _e1250)));
            pen[0u] = bitcast<u32>(min((_e1250 + (abs(_e1242) * 10000f)), 10000000000f));
        }
        let _e1271 = lam[0u];
        storage_0_7_[_e1050] = bitcast<f32>(_e1271);
        let _e1277 = pen[0u];
        storage_0_7_[_e1078] = bitcast<f32>(_e1277);
        let _e1283 = dot(vec3<f32>(((_e1161 * _e1201) - (_e1159 * _e1203)), ((_e1157 * _e1203) - (_e1161 * _e1199)), ((_e1159 * _e1199) - (_e1157 * _e1201))), vec3<f32>(_e1221, _e1230, _e1239));
        if !((abs(_e1283) >= 0.0000001f)) {
        } else {
            let _e1289 = (0u + 1u);
            let _e1292 = pen[_e1289];
            let _e1293 = bitcast<f32>(_e1292);
            let _e1296 = (0u + 1u);
            let _e1299 = lam[_e1296];
            lam[_e1296] = bitcast<u32>((bitcast<f32>(_e1299) + (_e1283 * _e1293)));
            pen[_e1289] = bitcast<u32>(min((_e1293 + (abs(_e1283) * 10000f)), 10000000000f));
        }
        let _e1320 = lam[(0u + 1u)];
        storage_0_7_[(_e16 + 18u)] = bitcast<f32>(_e1320);
        let _e1330 = pen[(0u + 1u)];
        storage_0_7_[(_e16 + 21u)] = bitcast<f32>(_e1330);
    } else {
        lane1_u002e_sroa_u002e_0_u002e_0_ = 0u;
        loop {
            let _e1345 = lane1_u002e_sroa_u002e_0_u002e_0_;
            let _e1349 = dual[((0u + 12u) + _e1345)];
            let _e1354 = frames[(0u + _e1345)];
            let _e1360 = dual[((0u + 29u) + _e1345)];
            let _e1366 = frames[(_e945 + _e1345)];
            let _e1368 = (((bitcast<f32>(_e1349) + bitcast<f32>(_e1354)) - bitcast<f32>(_e1360)) - bitcast<f32>(_e1366));
            let _e1372 = dual[((0u + 15u) + _e1345)];
            let _e1377 = frames[(_e960 + _e1345)];
            let _e1383 = dual[((0u + 32u) + _e1345)];
            let _e1389 = frames[(_e975 + _e1345)];
            let _e1391 = (((bitcast<f32>(_e1372) + bitcast<f32>(_e1377)) - bitcast<f32>(_e1383)) - bitcast<f32>(_e1389));
            if _e918 {
                let _e1395 = frames[(_e990 + _e1345)];
                let _e1401 = frames[(_e1005 + _e1345)];
                _115_u002e_sink = (_e1391 + bitcast<f32>(_e1401));
                _112_u002e_sink = (_e1368 + bitcast<f32>(_e1395));
            } else {
                _115_u002e_sink = _e1391;
                _112_u002e_sink = _e1368;
            }
            let _e1409 = _115_u002e_sink;
            let _e1411 = _112_u002e_sink;
            let _e1414 = (_e1411 - (_e1409 * 0.99f));
            if !((abs(_e1414) >= 0.0000001f)) {
            } else {
                let _e1419 = (0u + _e1345);
                let _e1422 = pen[_e1419];
                let _e1423 = bitcast<f32>(_e1422);
                let _e1425 = (0u + _e1345);
                let _e1428 = lam[_e1425];
                lam[_e1425] = bitcast<u32>((bitcast<f32>(_e1428) + (_e1414 * _e1423)));
                pen[_e1419] = bitcast<u32>(min((_e1423 + (abs(_e1414) * 10000f)), 10000000000f));
            }
            let _e1447 = lam[(0u + _e1345)];
            storage_0_7_[(_e1345 + _e1050)] = bitcast<f32>(_e1447);
            let _e1455 = pen[(0u + _e1345)];
            storage_0_7_[(_e1345 + _e1078)] = bitcast<f32>(_e1455);
            let _e1460 = (_e1345 + 1u);
            if (_e1460 == 3u) {
                break;
            } else {
                lane1_u002e_sroa_u002e_0_u002e_0_ = _e1460;
                continue;
            }
        }
    }
    if _e918 {
        let _e1470 = ((_e73 * _e206) + (((_e78 * _e201) - (_e63 * _e216)) - (_e68 * _e211)));
        let _e1477 = ((((_e78 * _e206) + (_e63 * _e211)) - (_e68 * _e216)) - (_e73 * _e201));
        let _e1484 = (((_e68 * _e201) + ((_e78 * _e211) - (_e63 * _e206))) - (_e73 * _e216));
        let _e1491 = ((_e73 * _e211) + ((_e68 * _e206) + ((_e63 * _e201) + (_e78 * _e216))));
        let _e1498 = ((_e93 * _e226) + (((_e98 * _e221) - (_e83 * _e236)) - (_e88 * _e231)));
        let _e1505 = ((((_e98 * _e226) + (_e83 * _e231)) - (_e88 * _e236)) - (_e93 * _e221));
        let _e1512 = (((_e88 * _e221) + ((_e98 * _e231) - (_e83 * _e226))) - (_e93 * _e236));
        let _e1519 = ((_e93 * _e231) + ((_e88 * _e226) + ((_e83 * _e221) + (_e98 * _e236))));
        let _e1520 = -(_e357);
        let _e1527 = ((_e1484 * _e357) + (((_e1470 * _e367) - (_e1491 * _e352)) - (_e1477 * _e362)));
        let _e1534 = ((((_e1470 * _e362) - (_e1491 * _e357)) + (_e1477 * _e367)) - (_e1484 * _e352));
        let _e1541 = ((_e1484 * _e367) + ((_e1477 * _e352) + ((_e1470 * _e1520) - (_e1491 * _e362))));
        let _e1548 = ((_e1484 * _e362) + ((_e1477 * _e357) + ((_e1470 * _e352) + (_e1491 * _e367))));
        let _e1550 = (_e1548 < 0f);
        let _e1554 = select(_e1541, -(_e1541), _e1550);
        let _e1555 = select(_e1534, -(_e1534), _e1550);
        let _e1556 = select(_e1527, -(_e1527), _e1550);
        let _e1558 = length(vec3<f32>(_e1556, _e1555, _e1554));
        if (_e1558 < 0.000000001f) {
            diff_u002e_sroa_u002e_0_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff_u002e_sroa_u002e_7_u002e_0_ = 0f;
        } else {
            let _e1570 = (atan2(_e1558, abs(_e1548)) * 2f);
            diff_u002e_sroa_u002e_0_u002e_0_ = ((_e1556 * _e1570) / _e1558);
            diff_u002e_sroa_u002e_5_u002e_0_ = ((_e1555 * _e1570) / _e1558);
            diff_u002e_sroa_u002e_7_u002e_0_ = ((_e1554 * _e1570) / _e1558);
        }
        let _e1581 = diff_u002e_sroa_u002e_0_u002e_0_;
        let _e1583 = diff_u002e_sroa_u002e_5_u002e_0_;
        let _e1585 = diff_u002e_sroa_u002e_7_u002e_0_;
        let _e1592 = ((_e1512 * _e357) + (((_e1498 * _e367) - (_e1519 * _e352)) - (_e1505 * _e362)));
        let _e1599 = ((((_e1498 * _e362) - (_e1519 * _e357)) + (_e1505 * _e367)) - (_e1512 * _e352));
        let _e1606 = ((_e1512 * _e367) + ((_e1505 * _e352) + ((_e1498 * _e1520) - (_e1519 * _e362))));
        let _e1613 = ((_e1512 * _e362) + ((_e1505 * _e357) + ((_e1498 * _e352) + (_e1519 * _e367))));
        let _e1615 = (_e1613 < 0f);
        let _e1619 = select(_e1606, -(_e1606), _e1615);
        let _e1620 = select(_e1599, -(_e1599), _e1615);
        let _e1621 = select(_e1592, -(_e1592), _e1615);
        let _e1623 = length(vec3<f32>(_e1621, _e1620, _e1619));
        if (_e1623 < 0.000000001f) {
            diff0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            diff0_u002e_sroa_u002e_5_u002e_0_ = 0f;
            diff0_u002e_sroa_u002e_7_u002e_0_ = 0f;
        } else {
            let _e1635 = (atan2(_e1623, abs(_e1613)) * 2f);
            diff0_u002e_sroa_u002e_0_u002e_0_ = (((_e1621 * _e1635) / _e1623) * 0.99f);
            diff0_u002e_sroa_u002e_5_u002e_0_ = (((_e1620 * _e1635) / _e1623) * 0.99f);
            diff0_u002e_sroa_u002e_7_u002e_0_ = (((_e1619 * _e1635) / _e1623) * 0.99f);
        }
        let _e1652 = diff0_u002e_sroa_u002e_0_u002e_0_;
        let _e1654 = diff0_u002e_sroa_u002e_5_u002e_0_;
        let _e1656 = diff0_u002e_sroa_u002e_7_u002e_0_;
        let _e1658 = (_e16 + 23u);
        let _e1661 = storage_0_7_[_e1658];
        let _e1666 = storage_0_7_[(_e16 + 24u)];
        let _e1671 = storage_0_7_[(_e16 + 25u)];
        let _e1673 = (_e16 + 26u);
        let _e1676 = storage_0_7_[_e1673];
        let _e1681 = storage_0_7_[(_e16 + 27u)];
        let _e1686 = storage_0_7_[(_e16 + 28u)];
        let _e1687 = (_e1581 - _e1652);
        if !((abs(_e1687) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_0_u002e_0_ = _e1661;
            pen_u002e_sroa_u002e_0_u002e_0_ = _e1676;
        } else {
            lam_u002e_sroa_u002e_0_u002e_0_ = (_e1661 + (_e1687 * _e1676));
            pen_u002e_sroa_u002e_0_u002e_0_ = min((_e1676 + (abs(_e1687) * 100f)), 10000000000f);
        }
        let _e1705 = lam_u002e_sroa_u002e_0_u002e_0_;
        let _e1707 = pen_u002e_sroa_u002e_0_u002e_0_;
        storage_0_7_[_e1658] = _e1705;
        storage_0_7_[_e1673] = _e1707;
        let _e1712 = (_e1583 - _e1654);
        if !((abs(_e1712) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_6_u002e_0_ = _e1666;
            pen_u002e_sroa_u002e_6_u002e_0_ = _e1681;
        } else {
            lam_u002e_sroa_u002e_6_u002e_0_ = (_e1666 + (_e1712 * _e1681));
            pen_u002e_sroa_u002e_6_u002e_0_ = min((_e1681 + (abs(_e1712) * 100f)), 10000000000f);
        }
        let _e1730 = lam_u002e_sroa_u002e_6_u002e_0_;
        let _e1732 = pen_u002e_sroa_u002e_6_u002e_0_;
        storage_0_7_[(_e16 + 24u)] = _e1730;
        storage_0_7_[(_e16 + 27u)] = _e1732;
        let _e1741 = (_e1585 - _e1656);
        if !((abs(_e1741) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_10_u002e_0_ = _e1671;
            pen_u002e_sroa_u002e_10_u002e_0_ = _e1686;
        } else {
            lam_u002e_sroa_u002e_10_u002e_0_ = (_e1671 + (_e1741 * _e1686));
            pen_u002e_sroa_u002e_10_u002e_0_ = min((_e1686 + (abs(_e1741) * 100f)), 10000000000f);
        }
        let _e1759 = lam_u002e_sroa_u002e_10_u002e_0_;
        let _e1761 = pen_u002e_sroa_u002e_10_u002e_0_;
        storage_0_7_[(_e16 + 25u)] = _e1759;
        storage_0_7_[(_e16 + 28u)] = _e1761;
    }
    if ((_e373 & 4294967294u) == 2u) {
        let _e1778 = ((_e78 * _e378) + ((_e68 * _e388) - (_e73 * _e383)));
        let _e1783 = ((_e78 * _e383) + ((_e73 * _e378) - (_e63 * _e388)));
        let _e1788 = (((_e63 * _e383) - (_e68 * _e378)) + (_e78 * _e388));
        let _e1811 = ((_e216 * _e393) + ((_e206 * _e403) - (_e211 * _e398)));
        let _e1816 = ((_e216 * _e398) + ((_e211 * _e393) - (_e201 * _e403)));
        let _e1821 = (((_e201 * _e398) - (_e206 * _e393)) + (_e216 * _e403));
        let _e1844 = ((_e98 * _e378) + ((_e88 * _e388) - (_e93 * _e383)));
        let _e1849 = ((_e98 * _e383) + ((_e93 * _e378) - (_e83 * _e388)));
        let _e1854 = (((_e83 * _e383) - (_e88 * _e378)) + (_e98 * _e388));
        let _e1860 = (_e378 + (((_e88 * _e1854) - (_e93 * _e1849)) * 2f));
        let _e1866 = (_e383 + (((_e93 * _e1844) - (_e83 * _e1854)) * 2f));
        let _e1872 = (_e388 + (((_e83 * _e1849) - (_e88 * _e1844)) * 2f));
        let _e1877 = ((_e236 * _e393) + ((_e226 * _e403) - (_e231 * _e398)));
        let _e1882 = ((_e236 * _e398) + ((_e231 * _e393) - (_e221 * _e403)));
        let _e1887 = (((_e221 * _e398) - (_e226 * _e393)) + (_e236 * _e403));
        let _e1908 = (abs(_e1860) < 0.9f);
        let _e1911 = select(0f, 1f, _e1908);
        let _e1914 = select(1f, 0f, _e1908);
        let _e1918 = ((_e1866 * 0f) - (_e1872 * _e1914));
        let _e1922 = ((_e1872 * _e1911) - (_e1860 * 0f));
        let _e1925 = ((_e1860 * _e1914) - (_e1866 * _e1911));
        let _e1927 = length(vec3<f32>(_e1918, _e1922, _e1925));
        if (_e1927 > 0.000000001f) {
            t1_u002e_sroa_u002e_0_u002e_0_1 = (_e1918 / _e1927);
            t1_u002e_sroa_u002e_6_u002e_0_1 = (_e1922 / _e1927);
            t1_u002e_sroa_u002e_9_u002e_0_1 = (_e1925 / _e1927);
        } else {
            t1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            t1_u002e_sroa_u002e_6_u002e_0_1 = 0f;
            t1_u002e_sroa_u002e_9_u002e_0_1 = 1f;
        }
        let _e1943 = t1_u002e_sroa_u002e_0_u002e_0_1;
        let _e1945 = t1_u002e_sroa_u002e_6_u002e_0_1;
        let _e1947 = t1_u002e_sroa_u002e_9_u002e_0_1;
        let _e1950 = ((_e1872 * _e1945) - (_e1866 * _e1947));
        let _e1953 = ((_e1860 * _e1947) - (_e1872 * _e1943));
        let _e1956 = ((_e1866 * _e1943) - (_e1860 * _e1945));
        let _e1958 = (_e16 + 23u);
        let _e1961 = storage_0_7_[_e1958];
        let _e1966 = storage_0_7_[(_e16 + 24u)];
        let _e1973 = (_e16 + 26u);
        let _e1976 = storage_0_7_[_e1973];
        let _e1981 = storage_0_7_[(_e16 + 27u)];
        let _e1987 = ((_e378 + (((_e68 * _e1788) - (_e73 * _e1783)) * 2f)) - (_e393 + (((_e206 * _e1821) - (_e211 * _e1816)) * 2f)));
        let _e1988 = ((_e383 + (((_e73 * _e1778) - (_e63 * _e1788)) * 2f)) - (_e398 + (((_e211 * _e1811) - (_e201 * _e1821)) * 2f)));
        let _e1989 = ((_e388 + (((_e63 * _e1783) - (_e68 * _e1778)) * 2f)) - (_e403 + (((_e201 * _e1816) - (_e206 * _e1811)) * 2f)));
        let _e1990 = (_e1860 - (_e393 + (((_e226 * _e1887) - (_e231 * _e1882)) * 2f)));
        let _e1991 = (_e1866 - (_e398 + (((_e231 * _e1877) - (_e221 * _e1887)) * 2f)));
        let _e1992 = (_e1872 - (_e403 + (((_e221 * _e1882) - (_e226 * _e1877)) * 2f)));
        let _e2001 = (dot(vec3<f32>(_e1943, _e1945, _e1947), vec3<f32>(_e1987, _e1988, _e1989)) - (dot(vec3<f32>(_e1943, _e1945, _e1947), vec3<f32>(_e1990, _e1991, _e1992)) * 0.99f));
        if !((abs(_e2001) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_0_u002e_0_1 = _e1961;
            pen_u002e_sroa_u002e_0_u002e_0_1 = _e1976;
        } else {
            lam_u002e_sroa_u002e_0_u002e_0_1 = ((_e2001 * _e1976) + _e1961);
            pen_u002e_sroa_u002e_0_u002e_0_1 = min((_e1976 + (abs(_e2001) * 100f)), 10000000000f);
        }
        let _e2019 = lam_u002e_sroa_u002e_0_u002e_0_1;
        let _e2021 = pen_u002e_sroa_u002e_0_u002e_0_1;
        storage_0_7_[_e1958] = _e2019;
        storage_0_7_[_e1973] = _e2021;
        let _e2034 = (dot(vec3<f32>(_e1950, _e1953, _e1956), vec3<f32>(_e1987, _e1988, _e1989)) - (dot(vec3<f32>(_e1950, _e1953, _e1956), vec3<f32>(_e1990, _e1991, _e1992)) * 0.99f));
        if !((abs(_e2034) >= 0.0000001f)) {
            lam_u002e_sroa_u002e_6_u002e_0_1 = _e1966;
            pen_u002e_sroa_u002e_6_u002e_0_1 = _e1981;
        } else {
            lam_u002e_sroa_u002e_6_u002e_0_1 = ((_e2034 * _e1981) + _e1966);
            pen_u002e_sroa_u002e_6_u002e_0_1 = min((_e1981 + (abs(_e2034) * 100f)), 10000000000f);
        }
        let _e2052 = lam_u002e_sroa_u002e_6_u002e_0_1;
        let _e2054 = pen_u002e_sroa_u002e_6_u002e_0_1;
        storage_0_7_[(_e16 + 24u)] = _e2052;
        storage_0_7_[(_e16 + 27u)] = _e2054;
    }
    if !((_e413 <= _e418)) {
    } else {
        switch _e373 {
            case 2u: {
                let _e2098 = (atan2(dot(vec3<f32>(((_e73 * _e206) + (((_e78 * _e201) - (_e63 * _e216)) - (_e68 * _e211))), ((((_e78 * _e206) + (_e63 * _e211)) - (_e68 * _e216)) - (_e73 * _e201)), (((_e68 * _e201) + ((_e78 * _e211) - (_e63 * _e206))) - (_e73 * _e216))), vec3<f32>(_e378, _e383, _e388)), ((_e73 * _e211) + ((_e68 * _e206) + ((_e63 * _e201) + (_e78 * _e216))))) * 2f);
                let _e2107 = ((_e2098 - (floor(((_e2098 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e408);
                let _e2115 = (_e2107 - (floor(((_e2107 + 3.1415927f) / 6.2831855f)) * 6.2831855f));
                let _e2119 = !((_e2115 <= (_e413 + 0.005f)));
                let _e2123 = !((_e2115 >= (_e418 + -0.005f)));
                if (_e2119 & _e2123) {
                    if (_e423 < 0f) {
                        state_u002e_sroa_u002e_0_u002e_0_1 = 1u;
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_1 = select(0u, 2u, (_e423 > 0f));
                    }
                } else {
                    state_u002e_sroa_u002e_0_u002e_0_1 = select(1u, select(2u, 0u, _e2123), _e2119);
                }
                let _e2142 = state_u002e_sroa_u002e_0_u002e_0_1;
                if (_e2142 == 0u) {
                    storage_0_7_[_e420] = 0f;
                } else {
                    let _e2149 = (_e2142 == 1u);
                    let _e2183 = (atan2(dot(vec3<f32>(((_e93 * _e226) + (((_e98 * _e221) - (_e83 * _e236)) - (_e88 * _e231))), ((((_e98 * _e226) + (_e83 * _e231)) - (_e88 * _e236)) - (_e93 * _e221)), (((_e88 * _e221) + ((_e98 * _e231) - (_e83 * _e226))) - (_e93 * _e236))), vec3<f32>(_e378, _e383, _e388)), ((_e93 * _e231) + ((_e88 * _e226) + ((_e83 * _e221) + (_e98 * _e236))))) * 2f);
                    let _e2192 = ((_e2183 - (floor(((_e2183 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e408);
                    let _e2201 = select(_e418, _e413, _e2149);
                    let _e2202 = ((_e2192 - (floor(((_e2192 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e2201);
                    if _e2149 {
                        violation_u002e_sroa_u002e_0_u002e_0_1 = min(_e2202, 0f);
                    } else {
                        violation_u002e_sroa_u002e_0_u002e_0_1 = max(_e2202, 0f);
                    }
                    let _e2210 = violation_u002e_sroa_u002e_0_u002e_0_1;
                    let _e2214 = ((_e2115 - _e2201) - (_e2210 * 0.99f));
                    if !((abs(_e2214) >= 0.0000001f)) {
                    } else {
                        let _e2220 = (_e16 + 28u);
                        let _e2223 = storage_0_7_[_e2220];
                        let _e2225 = (_e423 + (_e2214 * _e2223));
                        if _e2149 {
                            dual_u002e_sroa_u002e_0_u002e_0_ = min(_e2225, 0f);
                        } else {
                            dual_u002e_sroa_u002e_0_u002e_0_ = max(_e2225, 0f);
                        }
                        let _e2233 = dual_u002e_sroa_u002e_0_u002e_0_;
                        storage_0_7_[_e420] = _e2233;
                        storage_0_7_[_e2220] = min((_e2223 + (abs(_e2214) * 100f)), 10000f);
                    }
                }
            }
            case 3u: {
                let _e2248 = ((_e78 * _e378) + ((_e68 * _e388) - (_e73 * _e383)));
                let _e2253 = ((_e78 * _e383) + ((_e73 * _e378) - (_e63 * _e388)));
                let _e2258 = (((_e63 * _e383) - (_e68 * _e378)) + (_e78 * _e388));
                let _e2264 = (_e378 + (((_e68 * _e2258) - (_e73 * _e2253)) * 2f));
                let _e2270 = (_e383 + (((_e73 * _e2248) - (_e63 * _e2258)) * 2f));
                let _e2276 = (_e388 + (((_e63 * _e2253) - (_e68 * _e2248)) * 2f));
                let _e2278 = length(vec3<f32>(_e2264, _e2270, _e2276));
                if (_e2278 > 0.000000001f) {
                    wa_u002e_sroa_u002e_0_u002e_0_ = (_e2264 / _e2278);
                    wa_u002e_sroa_u002e_6_u002e_0_ = (_e2270 / _e2278);
                    wa_u002e_sroa_u002e_8_u002e_0_ = (_e2276 / _e2278);
                } else {
                    wa_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    wa_u002e_sroa_u002e_6_u002e_0_ = 0f;
                    wa_u002e_sroa_u002e_8_u002e_0_ = 1f;
                }
                let _e2294 = wa_u002e_sroa_u002e_0_u002e_0_;
                let _e2296 = wa_u002e_sroa_u002e_6_u002e_0_;
                let _e2298 = wa_u002e_sroa_u002e_8_u002e_0_;
                let _e2311 = (dot(vec3<f32>(_e2294, _e2296, _e2298), vec3<f32>((((_e171 + _e772) - _e33) - _e739), (((_e176 + _e778) - _e38) - _e745), (((_e181 + _e784) - _e43) - _e751))) - _e408);
                let _e2315 = !((_e2311 <= (_e413 + 0.002f)));
                let _e2319 = !((_e2311 >= (_e418 + -0.002f)));
                if (_e2315 & _e2319) {
                    if (_e423 < 0f) {
                        state_u002e_sroa_u002e_0_u002e_0_ = 1u;
                    } else {
                        state_u002e_sroa_u002e_0_u002e_0_ = select(0u, 2u, (_e423 > 0f));
                    }
                } else {
                    state_u002e_sroa_u002e_0_u002e_0_ = select(1u, select(2u, 0u, _e2319), _e2315);
                }
                let _e2338 = state_u002e_sroa_u002e_0_u002e_0_;
                if (_e2338 == 0u) {
                    storage_0_7_[_e420] = 0f;
                } else {
                    let _e2345 = (_e2338 == 1u);
                    let _e2350 = ((_e98 * _e378) + ((_e88 * _e388) - (_e93 * _e383)));
                    let _e2355 = ((_e98 * _e383) + ((_e93 * _e378) - (_e83 * _e388)));
                    let _e2360 = (((_e83 * _e383) - (_e88 * _e378)) + (_e98 * _e388));
                    let _e2366 = (_e378 + (((_e88 * _e2360) - (_e93 * _e2355)) * 2f));
                    let _e2372 = (_e383 + (((_e93 * _e2350) - (_e83 * _e2360)) * 2f));
                    let _e2378 = (_e388 + (((_e83 * _e2355) - (_e88 * _e2350)) * 2f));
                    let _e2380 = length(vec3<f32>(_e2366, _e2372, _e2378));
                    if (_e2380 > 0.000000001f) {
                        axis0_u002e_sroa_u002e_0_u002e_0_ = (_e2366 / _e2380);
                        axis0_u002e_sroa_u002e_5_u002e_0_ = (_e2372 / _e2380);
                        axis0_u002e_sroa_u002e_7_u002e_0_ = (_e2378 / _e2380);
                    } else {
                        axis0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        axis0_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        axis0_u002e_sroa_u002e_7_u002e_0_ = 1f;
                    }
                    let _e2396 = axis0_u002e_sroa_u002e_0_u002e_0_;
                    let _e2398 = axis0_u002e_sroa_u002e_5_u002e_0_;
                    let _e2400 = axis0_u002e_sroa_u002e_7_u002e_0_;
                    let _e2414 = select(_e418, _e413, _e2345);
                    let _e2415 = ((dot(vec3<f32>(_e2396, _e2398, _e2400), vec3<f32>((((_e186 + _e838) - _e48) - _e805), (((_e191 + _e844) - _e53) - _e811), (((_e196 + _e850) - _e58) - _e817))) - _e408) - _e2414);
                    if _e2345 {
                        violation_u002e_sroa_u002e_0_u002e_0_ = min(_e2415, 0f);
                    } else {
                        violation_u002e_sroa_u002e_0_u002e_0_ = max(_e2415, 0f);
                    }
                    let _e2423 = violation_u002e_sroa_u002e_0_u002e_0_;
                    let _e2427 = ((_e2311 - _e2414) - (_e2423 * 0.99f));
                    if !((abs(_e2427) >= 0.0000001f)) {
                    } else {
                        let _e2433 = (_e16 + 22u);
                        let _e2436 = storage_0_7_[_e2433];
                        let _e2438 = (_e423 + (_e2427 * _e2436));
                        if _e2345 {
                            dual2_u002e_sroa_u002e_0_u002e_0_ = min(_e2438, 0f);
                        } else {
                            dual2_u002e_sroa_u002e_0_u002e_0_ = max(_e2438, 0f);
                        }
                        let _e2446 = dual2_u002e_sroa_u002e_0_u002e_0_;
                        storage_0_7_[_e420] = _e2446;
                        storage_0_7_[_e2433] = min((_e2436 + (abs(_e2427) * 10000f)), 10000f);
                    }
                }
            }
            default: {
            }
        }
    }
    return;
}
