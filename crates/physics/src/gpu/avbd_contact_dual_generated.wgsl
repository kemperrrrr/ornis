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
fn cs_main_contact_dual(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_2: f32;
    var _57_u002e_sroa_u002e_0_u002e_0_: f32;
    var f_u002e_sroa_u002e_5_u002e_0_: f32;
    var f_u002e_sroa_u002e_9_u002e_0_: f32;
    var k_u002e_sroa_u002e_0_u002e_0_: f32;
    var lam_u002e_sroa_u002e_0_u002e_0_: f32;
    var lam_u002e_sroa_u002e_5_u002e_0_: f32;
    var lam_u002e_sroa_u002e_9_u002e_0_: f32;
    var pen_u002e_sroa_u002e_0_u002e_0_: f32;
    var pen_u002e_sroa_u002e_5_u002e_0_: f32;
    var pen_u002e_sroa_u002e_5_u002e_1_: f32;
    var pen_u002e_sroa_u002e_8_u002e_0_: f32;
    var point_index_u002e_sroa_u002e_0_: u32;
    var ra_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var ra_w_u002e_sroa_u002e_6_u002e_0_: f32;
    var ra_w_u002e_sroa_u002e_9_u002e_0_: f32;
    var rb_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var rb_w_u002e_sroa_u002e_6_u002e_0_: f32;
    var rb_w_u002e_sroa_u002e_9_u002e_0_: f32;
    var roll_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_1: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_1: f32;
    var spin_u002e_sroa_u002e_7_u002e_0_: f32;
    var spin_u002e_sroa_u002e_7_u002e_0_1: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e5 = uniform_struct_0_4_.f0_;
    if (global_invocation_id.x < _e5) {
    } else {
        return;
    }
    let _e8 = (global_invocation_id.x << 4u);
    let _e13 = storage_0_7_[(_e8 | 10u)];
    if !((_e13 <= 0.5f)) {
    } else {
        return;
    }
    let _e19 = storage_0_7_[_e8];
    let _e20 = u32(_e19);
    let _e25 = storage_0_7_[(_e8 | 1u)];
    let _e26 = u32(_e25);
    let _e31 = storage_0_7_[(_e8 | 2u)];
    let _e36 = storage_0_7_[(_e8 | 3u)];
    let _e41 = storage_0_7_[(_e8 | 4u)];
    let _e46 = storage_0_7_[(_e8 | 11u)];
    let _e51 = storage_0_7_[(_e8 | 12u)];
    let _e56 = storage_0_7_[(_e8 | 13u)];
    let _e58 = (_e20 * 40u);
    let _e60 = (_e20 << 3u);
    let _e63 = storage_0_6_[_e60];
    let _e68 = storage_0_6_[(_e60 | 1u)];
    let _e73 = storage_0_6_[(_e60 | 2u)];
    let _e78 = storage_0_0_[(_e58 + 24u)];
    let _e83 = storage_0_0_[(_e58 + 25u)];
    let _e88 = storage_0_0_[(_e58 + 26u)];
    let _e93 = storage_0_6_[(_e60 | 4u)];
    let _e98 = storage_0_6_[(_e60 | 5u)];
    let _e103 = storage_0_6_[(_e60 | 6u)];
    let _e108 = storage_0_6_[(_e60 | 7u)];
    let _e113 = storage_0_0_[(_e58 + 28u)];
    let _e118 = storage_0_0_[(_e58 + 29u)];
    let _e123 = storage_0_0_[(_e58 + 30u)];
    let _e128 = storage_0_0_[(_e58 + 31u)];
    let _e136 = ((_e103 * _e118) + (((_e93 * _e128) - (_e108 * _e113)) - (_e98 * _e123)));
    let _e143 = ((((_e93 * _e123) - (_e108 * _e118)) + (_e98 * _e128)) - (_e103 * _e113));
    let _e150 = ((_e103 * _e128) + ((_e98 * _e113) + ((_e93 * -(_e118)) - (_e108 * _e123))));
    let _e157 = ((_e103 * _e123) + ((_e98 * _e118) + ((_e93 * _e113) + (_e108 * _e128))));
    let _e159 = (_e157 < 0f);
    let _e163 = select(_e150, -(_e150), _e159);
    let _e164 = select(_e143, -(_e143), _e159);
    let _e165 = select(_e136, -(_e136), _e159);
    let _e167 = length(vec3<f32>(_e165, _e164, _e163));
    if (_e167 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_7_u002e_0_ = 0f;
    } else {
        let _e179 = (atan2(_e167, abs(_e157)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_ = ((_e165 * _e179) / _e167);
        spin_u002e_sroa_u002e_5_u002e_0_ = ((_e164 * _e179) / _e167);
        spin_u002e_sroa_u002e_7_u002e_0_ = ((_e163 * _e179) / _e167);
    }
    let _e190 = spin_u002e_sroa_u002e_0_u002e_0_;
    let _e192 = spin_u002e_sroa_u002e_5_u002e_0_;
    let _e194 = spin_u002e_sroa_u002e_7_u002e_0_;
    let _e199 = storage_0_0_[(_e58 + 14u)];
    let _e201 = (_e199 > 0.5f);
    let _e206 = storage_0_0_[(_e58 + 15u)];
    let _e208 = (_e26 * 40u);
    let _e210 = (_e26 << 3u);
    let _e213 = storage_0_6_[_e210];
    let _e218 = storage_0_6_[(_e210 | 1u)];
    let _e223 = storage_0_6_[(_e210 | 2u)];
    let _e228 = storage_0_0_[(_e208 + 24u)];
    let _e233 = storage_0_0_[(_e208 + 25u)];
    let _e238 = storage_0_0_[(_e208 + 26u)];
    let _e243 = storage_0_6_[(_e210 | 4u)];
    let _e248 = storage_0_6_[(_e210 | 5u)];
    let _e253 = storage_0_6_[(_e210 | 6u)];
    let _e258 = storage_0_6_[(_e210 | 7u)];
    let _e263 = storage_0_0_[(_e208 + 28u)];
    let _e268 = storage_0_0_[(_e208 + 29u)];
    let _e273 = storage_0_0_[(_e208 + 30u)];
    let _e278 = storage_0_0_[(_e208 + 31u)];
    let _e286 = ((_e253 * _e268) + (((_e243 * _e278) - (_e258 * _e263)) - (_e248 * _e273)));
    let _e293 = ((((_e243 * _e273) - (_e258 * _e268)) + (_e248 * _e278)) - (_e253 * _e263));
    let _e300 = ((_e253 * _e278) + ((_e248 * _e263) + ((_e243 * -(_e268)) - (_e258 * _e273))));
    let _e307 = ((_e253 * _e273) + ((_e248 * _e268) + ((_e243 * _e263) + (_e258 * _e278))));
    let _e309 = (_e307 < 0f);
    let _e313 = select(_e300, -(_e300), _e309);
    let _e314 = select(_e293, -(_e293), _e309);
    let _e315 = select(_e286, -(_e286), _e309);
    let _e317 = length(vec3<f32>(_e315, _e314, _e313));
    if (_e317 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_7_u002e_0_1 = 0f;
    } else {
        let _e329 = (atan2(_e317, abs(_e307)) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_1 = ((_e315 * _e329) / _e317);
        spin_u002e_sroa_u002e_5_u002e_0_1 = ((_e314 * _e329) / _e317);
        spin_u002e_sroa_u002e_7_u002e_0_1 = ((_e313 * _e329) / _e317);
    }
    let _e340 = spin_u002e_sroa_u002e_0_u002e_0_1;
    let _e342 = spin_u002e_sroa_u002e_5_u002e_0_1;
    let _e344 = spin_u002e_sroa_u002e_7_u002e_0_1;
    let _e349 = storage_0_0_[(_e208 + 14u)];
    let _e351 = (_e349 > 0.5f);
    let _e356 = storage_0_0_[(_e208 + 15u)];
    let _e361 = storage_0_7_[(_e8 | 5u)];
    let _e366 = storage_0_7_[(_e8 | 6u)];
    let _e371 = storage_0_7_[(_e8 | 14u)];
    let _e376 = storage_0_7_[(_e8 | 15u)];
    let _e381 = storage_0_7_[(_e8 | 7u)];
    let _e384 = ((_e41 * _e51) - (_e36 * _e56));
    let _e387 = ((_e31 * _e56) - (_e41 * _e46));
    let _e390 = ((_e36 * _e46) - (_e31 * _e51));
    let _e395 = storage_0_7_[(_e8 | 8u)];
    let _e401 = storage_0_7_[(_e8 | 9u)];
    let _e402 = u32(_e401);
    let _e405 = uniform_struct_0_4_.f2_;
    if (_e402 == 0u) {
        return;
    }
    let _e418 = (_e381 > 0f);
    let _e422 = (_e63 - _e78);
    let _e423 = (_e68 - _e83);
    let _e424 = (_e73 - _e88);
    let _e425 = (_e213 - _e228);
    let _e426 = (_e218 - _e233);
    let _e427 = (_e223 - _e238);
    let _e431 = !((_e381 <= 0f));
    let _e439 = (_e190 - _e340);
    let _e440 = (_e192 - _e342);
    let _e441 = (_e194 - _e344);
    point_index_u002e_sroa_u002e_0_ = 0u;
    loop {
        let _e455 = point_index_u002e_sroa_u002e_0_;
        let _e459 = (((_e455 + u32(_e395)) << 4u) + _e405);
        let _e462 = storage_0_7_[_e459];
        let _e467 = storage_0_7_[(_e459 + 1u)];
        let _e472 = storage_0_7_[(_e459 + 2u)];
        let _e477 = storage_0_7_[(_e459 + 3u)];
        let _e482 = storage_0_7_[(_e459 + 4u)];
        let _e487 = storage_0_7_[(_e459 + 5u)];
        let _e489 = (_e459 + 6u);
        let _e492 = storage_0_7_[_e489];
        let _e497 = storage_0_7_[(_e459 + 7u)];
        let _e502 = storage_0_7_[(_e459 + 8u)];
        let _e504 = (_e459 + 9u);
        let _e507 = storage_0_7_[_e504];
        let _e512 = storage_0_7_[(_e459 + 10u)];
        let _e517 = storage_0_7_[(_e459 + 11u)];
        if _e201 {
            ra_w_u002e_sroa_u002e_0_u002e_0_ = (_e31 * -(_e206));
            ra_w_u002e_sroa_u002e_6_u002e_0_ = (_e36 * -(_e206));
            ra_w_u002e_sroa_u002e_9_u002e_0_ = (_e41 * -(_e206));
        } else {
            let _e525 = ((_e108 * _e462) + ((_e98 * _e472) - (_e103 * _e467)));
            let _e530 = ((_e108 * _e467) + ((_e103 * _e462) - (_e93 * _e472)));
            let _e535 = (((_e93 * _e467) - (_e98 * _e462)) + (_e108 * _e472));
            ra_w_u002e_sroa_u002e_0_u002e_0_ = (_e462 + (((_e98 * _e535) - (_e103 * _e530)) * 2f));
            ra_w_u002e_sroa_u002e_6_u002e_0_ = (_e467 + (((_e103 * _e525) - (_e93 * _e535)) * 2f));
            ra_w_u002e_sroa_u002e_9_u002e_0_ = (_e472 + (((_e93 * _e530) - (_e98 * _e525)) * 2f));
        }
        let _e558 = ra_w_u002e_sroa_u002e_0_u002e_0_;
        let _e560 = ra_w_u002e_sroa_u002e_6_u002e_0_;
        let _e562 = ra_w_u002e_sroa_u002e_9_u002e_0_;
        if _e351 {
            rb_w_u002e_sroa_u002e_0_u002e_0_ = (_e31 * _e356);
            rb_w_u002e_sroa_u002e_6_u002e_0_ = (_e36 * _e356);
            rb_w_u002e_sroa_u002e_9_u002e_0_ = (_e41 * _e356);
        } else {
            let _e570 = ((_e258 * _e477) + ((_e248 * _e487) - (_e253 * _e482)));
            let _e575 = ((_e258 * _e482) + ((_e253 * _e477) - (_e243 * _e487)));
            let _e580 = (((_e243 * _e482) - (_e248 * _e477)) + (_e258 * _e487));
            rb_w_u002e_sroa_u002e_0_u002e_0_ = (_e477 + (((_e248 * _e580) - (_e253 * _e575)) * 2f));
            rb_w_u002e_sroa_u002e_6_u002e_0_ = (_e482 + (((_e253 * _e570) - (_e243 * _e580)) * 2f));
            rb_w_u002e_sroa_u002e_9_u002e_0_ = (_e487 + (((_e243 * _e575) - (_e248 * _e570)) * 2f));
        }
        let _e603 = rb_w_u002e_sroa_u002e_0_u002e_0_;
        let _e605 = rb_w_u002e_sroa_u002e_6_u002e_0_;
        let _e607 = rb_w_u002e_sroa_u002e_9_u002e_0_;
        if (_e418 | (_e201 | _e351)) {
            _0_u002e_sroa_u002e_0_u002e_0_1 = select((_e381 + 0.01f), 0f, _e418);
        } else {
            let _e613 = ((_e128 * _e462) + ((_e118 * _e472) - (_e123 * _e467)));
            let _e618 = ((_e128 * _e467) + ((_e123 * _e462) - (_e113 * _e472)));
            let _e623 = (((_e113 * _e467) - (_e118 * _e462)) + (_e128 * _e472));
            let _e646 = ((_e278 * _e477) + ((_e268 * _e487) - (_e273 * _e482)));
            let _e651 = ((_e278 * _e482) + ((_e273 * _e477) - (_e263 * _e487)));
            let _e656 = (((_e263 * _e482) - (_e268 * _e477)) + (_e278 * _e487));
            _0_u002e_sroa_u002e_0_u002e_0_1 = (dot(vec3<f32>(_e31, _e36, _e41), vec3<f32>((((_e78 + (_e462 + (((_e118 * _e623) - (_e123 * _e618)) * 2f))) - _e228) - (_e477 + (((_e268 * _e656) - (_e273 * _e651)) * 2f))), (((_e83 + (_e467 + (((_e123 * _e613) - (_e113 * _e623)) * 2f))) - _e233) - (_e482 + (((_e273 * _e646) - (_e263 * _e656)) * 2f))), (((_e88 + (_e472 + (((_e113 * _e618) - (_e118 * _e613)) * 2f))) - _e238) - (_e487 + (((_e263 * _e651) - (_e268 * _e646)) * 2f))))) + 0.01f);
        }
        let _e691 = _0_u002e_sroa_u002e_0_u002e_0_1;
        let _e712 = dot(vec3<f32>(((_e41 * _e560) - (_e36 * _e562)), ((_e31 * _e562) - (_e41 * _e558)), ((_e36 * _e558) - (_e31 * _e560))), vec3<f32>(_e190, _e192, _e194));
        let _e715 = dot(vec3<f32>(((_e41 * _e605) - (_e36 * _e607)), ((_e31 * _e607) - (_e41 * _e603)), ((_e36 * _e603) - (_e31 * _e605))), vec3<f32>(_e340, _e342, _e344));
        let _e736 = ((_e691 * 0.00999999f) + dot(vec3<f32>(_e31, _e36, _e41), vec3<f32>(((_e422 + (_e31 * _e712)) - (_e425 + (_e31 * _e715))), ((_e423 + (_e36 * _e712)) - (_e426 + (_e36 * _e715))), ((_e424 + (_e41 * _e712)) - (_e427 + (_e41 * _e715))))));
        let _e750 = (dot(vec3<f32>(((_e63 + _e558) - (_e213 + _e603)), ((_e68 + _e560) - (_e218 + _e605)), ((_e73 + _e562) - (_e223 + _e607))), vec3<f32>(_e31, _e36, _e41)) * 0.5f);
        let _e751 = (_e31 * _e750);
        let _e752 = (_e558 - _e751);
        let _e753 = (_e36 * _e750);
        let _e754 = (_e560 - _e753);
        let _e755 = (_e41 * _e750);
        let _e756 = (_e562 - _e755);
        let _e757 = (_e603 + _e751);
        let _e758 = (_e605 + _e753);
        let _e759 = (_e607 + _e755);
        let _e780 = dot(vec3<f32>(((_e56 * _e754) - (_e51 * _e756)), ((_e46 * _e756) - (_e56 * _e752)), ((_e51 * _e752) - (_e46 * _e754))), vec3<f32>(_e190, _e192, _e194));
        let _e783 = dot(vec3<f32>(((_e56 * _e758) - (_e51 * _e759)), ((_e46 * _e759) - (_e56 * _e757)), ((_e51 * _e757) - (_e46 * _e758))), vec3<f32>(_e340, _e342, _e344));
        let _e803 = (dot(vec3<f32>(_e46, _e51, _e56), vec3<f32>(((_e422 + (_e46 * _e780)) - (_e425 + (_e46 * _e783))), ((_e423 + (_e51 * _e780)) - (_e426 + (_e51 * _e783))), ((_e424 + (_e56 * _e780)) - (_e427 + (_e56 * _e783))))) + 0f);
        let _e824 = dot(vec3<f32>(((_e390 * _e754) - (_e387 * _e756)), ((_e384 * _e756) - (_e390 * _e752)), ((_e387 * _e752) - (_e384 * _e754))), vec3<f32>(_e190, _e192, _e194));
        let _e827 = dot(vec3<f32>(((_e390 * _e758) - (_e387 * _e759)), ((_e384 * _e759) - (_e390 * _e757)), ((_e387 * _e757) - (_e384 * _e758))), vec3<f32>(_e340, _e342, _e344));
        let _e847 = (dot(vec3<f32>(_e384, _e387, _e390), vec3<f32>(((_e422 + (_e384 * _e824)) - (_e425 + (_e384 * _e827))), ((_e423 + (_e387 * _e824)) - (_e426 + (_e387 * _e827))), ((_e424 + (_e390 * _e824)) - (_e427 + (_e390 * _e827))))) + 0f);
        let _e849 = (_e492 + (_e507 * _e736));
        let _e853 = select(_e849, 0f, (_e849 > 0f));
        let _e855 = (_e497 + (_e512 * _e803));
        let _e857 = (_e502 + (_e517 * _e847));
        let _e859 = (_e361 * abs(_e853));
        let _e861 = (_e366 * abs(_e853));
        if ((_e859 <= 0f) | (_e861 <= 0f)) {
            if (_e859 > 0f) {
                t1_u002e_sroa_u002e_0_u002e_0_ = min(max(_e855, -(_e859)), _e859);
            } else {
                t1_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e876 = t1_u002e_sroa_u002e_0_u002e_0_;
            if (_e861 > 0f) {
                f_u002e_sroa_u002e_5_u002e_0_ = _e876;
                f_u002e_sroa_u002e_9_u002e_0_ = min(max(_e857, -(_e861)), _e861);
            } else {
                f_u002e_sroa_u002e_5_u002e_0_ = _e876;
                f_u002e_sroa_u002e_9_u002e_0_ = 0f;
            }
        } else {
            let _e887 = (_e855 / _e859);
            let _e888 = (_e857 / _e861);
            let _e891 = ((_e887 * _e887) + (_e888 * _e888));
            if (_e891 > 1f) {
                k_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e891));
            } else {
                k_u002e_sroa_u002e_0_u002e_0_ = 1f;
            }
            let _e901 = k_u002e_sroa_u002e_0_u002e_0_;
            f_u002e_sroa_u002e_5_u002e_0_ = (_e855 * _e901);
            f_u002e_sroa_u002e_9_u002e_0_ = (_e857 * _e901);
        }
        let _e907 = f_u002e_sroa_u002e_5_u002e_0_;
        let _e909 = f_u002e_sroa_u002e_9_u002e_0_;
        if !((sqrt(dot(vec2<f32>(_e855, _e857), vec2<f32>(_e855, _e857))) <= (max(_e361, _e366) * abs(_e853)))) {
            _57_u002e_sroa_u002e_0_u002e_0_ = 0f;
        } else {
            if (sqrt(dot(vec2<f32>(_e803, _e847), vec2<f32>(_e803, _e847))) < 0.00001f) {
                _57_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                _57_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        }
        let _e931 = _57_u002e_sroa_u002e_0_u002e_0_;
        storage_0_7_[(_e459 + 12u)] = _e931;
        if _e431 {
            pen_u002e_sroa_u002e_0_u002e_0_ = _e507;
            lam_u002e_sroa_u002e_0_u002e_0_ = _e492;
        } else {
            if !((abs(_e736) >= 0.0000001f)) {
                pen_u002e_sroa_u002e_0_u002e_0_ = _e507;
                lam_u002e_sroa_u002e_0_u002e_0_ = _e492;
            } else {
                if (_e853 < 0f) {
                    pen_u002e_sroa_u002e_0_u002e_0_ = min((_e507 + (abs(_e736) * 10000f)), 10000000000f);
                    lam_u002e_sroa_u002e_0_u002e_0_ = _e853;
                } else {
                    pen_u002e_sroa_u002e_0_u002e_0_ = _e507;
                    lam_u002e_sroa_u002e_0_u002e_0_ = _e853;
                }
            }
        }
        let _e957 = pen_u002e_sroa_u002e_0_u002e_0_;
        let _e959 = lam_u002e_sroa_u002e_0_u002e_0_;
        let _e961 = (_e361 * abs(_e853));
        let _e963 = (_e366 * abs(_e853));
        if ((_e961 > 0f) & (_e963 > 0f)) {
            let _e969 = (_e855 / _e961);
            let _e970 = (_e857 / _e963);
            if _e431 {
                pen_u002e_sroa_u002e_8_u002e_0_ = _e517;
                pen_u002e_sroa_u002e_5_u002e_0_ = _e512;
                lam_u002e_sroa_u002e_9_u002e_0_ = _e502;
                lam_u002e_sroa_u002e_5_u002e_0_ = _e497;
            } else {
                if !((dot(vec2<f32>(_e969, _e970), vec2<f32>(_e969, _e970)) <= 1f)) {
                    pen_u002e_sroa_u002e_8_u002e_0_ = _e517;
                    pen_u002e_sroa_u002e_5_u002e_0_ = _e512;
                    lam_u002e_sroa_u002e_9_u002e_0_ = _e909;
                    lam_u002e_sroa_u002e_5_u002e_0_ = _e907;
                } else {
                    if !((abs(_e803) >= 0.0000001f)) {
                        pen_u002e_sroa_u002e_5_u002e_1_ = _e512;
                    } else {
                        pen_u002e_sroa_u002e_5_u002e_1_ = min((_e512 + (abs(_e803) * 10000f)), 10000000000f);
                    }
                    let _e998 = pen_u002e_sroa_u002e_5_u002e_1_;
                    if !((abs(_e847) >= 0.0000001f)) {
                        pen_u002e_sroa_u002e_8_u002e_0_ = _e517;
                        pen_u002e_sroa_u002e_5_u002e_0_ = _e998;
                        lam_u002e_sroa_u002e_9_u002e_0_ = _e909;
                        lam_u002e_sroa_u002e_5_u002e_0_ = _e907;
                    } else {
                        pen_u002e_sroa_u002e_8_u002e_0_ = min((_e517 + (abs(_e847) * 10000f)), 10000000000f);
                        pen_u002e_sroa_u002e_5_u002e_0_ = _e998;
                        lam_u002e_sroa_u002e_9_u002e_0_ = _e909;
                        lam_u002e_sroa_u002e_5_u002e_0_ = _e907;
                    }
                }
            }
        } else {
            if _e431 {
                pen_u002e_sroa_u002e_8_u002e_0_ = _e517;
                pen_u002e_sroa_u002e_5_u002e_0_ = _e512;
                lam_u002e_sroa_u002e_9_u002e_0_ = _e502;
                lam_u002e_sroa_u002e_5_u002e_0_ = _e497;
            } else {
                pen_u002e_sroa_u002e_8_u002e_0_ = _e517;
                pen_u002e_sroa_u002e_5_u002e_0_ = _e512;
                lam_u002e_sroa_u002e_9_u002e_0_ = _e909;
                lam_u002e_sroa_u002e_5_u002e_0_ = _e907;
            }
        }
        let _e1026 = pen_u002e_sroa_u002e_8_u002e_0_;
        let _e1028 = pen_u002e_sroa_u002e_5_u002e_0_;
        let _e1030 = lam_u002e_sroa_u002e_9_u002e_0_;
        let _e1032 = lam_u002e_sroa_u002e_5_u002e_0_;
        storage_0_7_[_e489] = _e959;
        storage_0_7_[_e504] = _e957;
        storage_0_7_[(_e459 + 7u)] = _e1032;
        storage_0_7_[(_e459 + 10u)] = _e1028;
        storage_0_7_[(_e459 + 8u)] = _e1030;
        storage_0_7_[(_e459 + 11u)] = _e1026;
        if (_e431 | (!((_e371 > 0f)) & !((_e376 > 0f)))) {
        } else {
            let _e1054 = (_e459 + 13u);
            let _e1057 = storage_0_7_[_e1054];
            let _e1062 = storage_0_7_[(_e459 + 14u)];
            let _e1067 = storage_0_7_[(_e459 + 15u)];
            let _e1068 = abs(_e959);
            if !((_e371 <= 0f)) {
                let _e1072 = (_e371 * _e1068);
                let _e1082 = (_e371 * _e1068);
                roll_u002e_sroa_u002e_0_u002e_0_ = min(max((_e1057 + (dot(vec3<f32>(_e439, _e440, _e441), vec3<f32>(_e46, _e51, _e56)) * 100f)), -(_e1072)), _e1072);
                _0_u002e_sroa_u002e_0_u002e_0_ = min(max((_e1062 + (dot(vec3<f32>(_e439, _e440, _e441), vec3<f32>(_e384, _e387, _e390)) * 100f)), -(_e1082)), _e1082);
            } else {
                roll_u002e_sroa_u002e_0_u002e_0_ = _e1057;
                _0_u002e_sroa_u002e_0_u002e_0_ = _e1062;
            }
            let _e1094 = roll_u002e_sroa_u002e_0_u002e_0_;
            let _e1096 = _0_u002e_sroa_u002e_0_u002e_0_;
            if !((_e376 <= 0f)) {
                let _e1100 = (_e376 * _e1068);
                _0_u002e_sroa_u002e_0_u002e_0_2 = min(max((_e1067 + (dot(vec3<f32>(_e439, _e440, _e441), vec3<f32>(_e31, _e36, _e41)) * 100f)), -(_e1100)), _e1100);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_2 = _e1067;
            }
            let _e1110 = _0_u002e_sroa_u002e_0_u002e_0_2;
            storage_0_7_[_e1054] = _e1094;
            storage_0_7_[(_e459 + 14u)] = _e1096;
            storage_0_7_[(_e459 + 15u)] = _e1110;
        }
        let _e1122 = (_e455 + 1u);
        if (_e1122 == _e402) {
            break;
        } else {
            point_index_u002e_sroa_u002e_0_ = _e1122;
            continue;
        }
    }
    return;
}
