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
    var spin_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_1: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_1: f32;
    var spin_u002e_sroa_u002e_7_u002e_0_: f32;
    var spin_u002e_sroa_u002e_7_u002e_0_1: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_1: f32;
    var t1_u002e_sroa_u002e_5_u002e_0_: f32;
    var t1_u002e_sroa_u002e_9_u002e_0_: f32;

    let _e5 = uniform_struct_0_4_.f0_;
    if (global_invocation_id.x < _e5) {
    } else {
        return;
    }
    let _e8 = (global_invocation_id.x * 12u);
    let _e13 = storage_0_7_[(_e8 + 10u)];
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
    let _e41 = storage_0_7_[(_e8 + 4u)];
    let _e43 = (_e20 * 36u);
    let _e45 = (_e20 << 3u);
    let _e48 = storage_0_6_[_e45];
    let _e53 = storage_0_6_[(_e45 | 1u)];
    let _e58 = storage_0_6_[(_e45 | 2u)];
    let _e63 = storage_0_0_[(_e43 + 24u)];
    let _e68 = storage_0_0_[(_e43 + 25u)];
    let _e73 = storage_0_0_[(_e43 + 26u)];
    let _e78 = storage_0_6_[(_e45 | 4u)];
    let _e83 = storage_0_6_[(_e45 | 5u)];
    let _e88 = storage_0_6_[(_e45 | 6u)];
    let _e93 = storage_0_6_[(_e45 | 7u)];
    let _e98 = storage_0_0_[(_e43 + 28u)];
    let _e103 = storage_0_0_[(_e43 + 29u)];
    let _e108 = storage_0_0_[(_e43 + 30u)];
    let _e113 = storage_0_0_[(_e43 + 31u)];
    let _e121 = ((_e88 * _e103) + (((_e78 * _e113) - (_e93 * _e98)) - (_e83 * _e108)));
    let _e128 = ((((_e78 * _e108) - (_e93 * _e103)) + (_e83 * _e113)) - (_e88 * _e98));
    let _e135 = ((_e88 * _e113) + ((_e83 * _e98) + ((_e78 * -(_e103)) - (_e93 * _e108))));
    let _e144 = (((_e88 * _e108) + ((_e83 * _e103) + ((_e78 * _e98) + (_e93 * _e113)))) < 0f);
    let _e148 = select(_e135, -(_e135), _e144);
    let _e149 = select(_e128, -(_e128), _e144);
    let _e150 = select(_e121, -(_e121), _e144);
    let _e152 = length(vec3<f32>(_e150, _e149, _e148));
    if (_e152 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_7_u002e_0_ = 0f;
    } else {
        let _e169 = ((1.5707964f - acos(select(_e152, 1f, (_e152 > 1f)))) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_ = ((_e150 * _e169) / _e152);
        spin_u002e_sroa_u002e_5_u002e_0_ = ((_e149 * _e169) / _e152);
        spin_u002e_sroa_u002e_7_u002e_0_ = ((_e148 * _e169) / _e152);
    }
    let _e180 = spin_u002e_sroa_u002e_0_u002e_0_;
    let _e182 = spin_u002e_sroa_u002e_5_u002e_0_;
    let _e184 = spin_u002e_sroa_u002e_7_u002e_0_;
    let _e189 = storage_0_0_[(_e43 + 14u)];
    let _e191 = (_e189 > 0.5f);
    let _e196 = storage_0_0_[(_e43 + 15u)];
    let _e198 = (_e26 * 36u);
    let _e200 = (_e26 << 3u);
    let _e203 = storage_0_6_[_e200];
    let _e208 = storage_0_6_[(_e200 | 1u)];
    let _e213 = storage_0_6_[(_e200 | 2u)];
    let _e218 = storage_0_0_[(_e198 + 24u)];
    let _e223 = storage_0_0_[(_e198 + 25u)];
    let _e228 = storage_0_0_[(_e198 + 26u)];
    let _e233 = storage_0_6_[(_e200 | 4u)];
    let _e238 = storage_0_6_[(_e200 | 5u)];
    let _e243 = storage_0_6_[(_e200 | 6u)];
    let _e248 = storage_0_6_[(_e200 | 7u)];
    let _e253 = storage_0_0_[(_e198 + 28u)];
    let _e258 = storage_0_0_[(_e198 + 29u)];
    let _e263 = storage_0_0_[(_e198 + 30u)];
    let _e268 = storage_0_0_[(_e198 + 31u)];
    let _e276 = ((_e243 * _e258) + (((_e233 * _e268) - (_e248 * _e253)) - (_e238 * _e263)));
    let _e283 = ((((_e233 * _e263) - (_e248 * _e258)) + (_e238 * _e268)) - (_e243 * _e253));
    let _e290 = ((_e243 * _e268) + ((_e238 * _e253) + ((_e233 * -(_e258)) - (_e248 * _e263))));
    let _e299 = (((_e243 * _e263) + ((_e238 * _e258) + ((_e233 * _e253) + (_e248 * _e268)))) < 0f);
    let _e303 = select(_e290, -(_e290), _e299);
    let _e304 = select(_e283, -(_e283), _e299);
    let _e305 = select(_e276, -(_e276), _e299);
    let _e307 = length(vec3<f32>(_e305, _e304, _e303));
    if (_e307 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_7_u002e_0_1 = 0f;
    } else {
        let _e324 = ((1.5707964f - acos(select(_e307, 1f, (_e307 > 1f)))) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_1 = ((_e305 * _e324) / _e307);
        spin_u002e_sroa_u002e_5_u002e_0_1 = ((_e304 * _e324) / _e307);
        spin_u002e_sroa_u002e_7_u002e_0_1 = ((_e303 * _e324) / _e307);
    }
    let _e335 = spin_u002e_sroa_u002e_0_u002e_0_1;
    let _e337 = spin_u002e_sroa_u002e_5_u002e_0_1;
    let _e339 = spin_u002e_sroa_u002e_7_u002e_0_1;
    let _e344 = storage_0_0_[(_e198 + 14u)];
    let _e346 = (_e344 > 0.5f);
    let _e351 = storage_0_0_[(_e198 + 15u)];
    let _e356 = storage_0_7_[(_e8 + 5u)];
    let _e361 = storage_0_7_[(_e8 + 6u)];
    let _e366 = storage_0_7_[(_e8 + 7u)];
    let _e369 = (abs(_e31) < 0.9f);
    let _e372 = select(1f, 0f, _e369);
    let _e375 = select(0f, 1f, _e369);
    let _e379 = ((_e36 * 0f) - (_e41 * _e372));
    let _e383 = ((_e41 * _e375) - (_e31 * 0f));
    let _e386 = ((_e31 * _e372) - (_e36 * _e375));
    let _e388 = length(vec3<f32>(_e379, _e383, _e386));
    if (_e388 > 0.000000001f) {
        t1_u002e_sroa_u002e_0_u002e_0_ = (_e379 / _e388);
        t1_u002e_sroa_u002e_5_u002e_0_ = (_e383 / _e388);
        t1_u002e_sroa_u002e_9_u002e_0_ = (_e386 / _e388);
    } else {
        t1_u002e_sroa_u002e_0_u002e_0_ = 0f;
        t1_u002e_sroa_u002e_5_u002e_0_ = 0f;
        t1_u002e_sroa_u002e_9_u002e_0_ = 1f;
    }
    let _e404 = t1_u002e_sroa_u002e_0_u002e_0_;
    let _e406 = t1_u002e_sroa_u002e_5_u002e_0_;
    let _e408 = t1_u002e_sroa_u002e_9_u002e_0_;
    let _e411 = ((_e41 * _e406) - (_e36 * _e408));
    let _e414 = ((_e31 * _e408) - (_e41 * _e404));
    let _e417 = ((_e36 * _e404) - (_e31 * _e406));
    let _e422 = storage_0_7_[(_e8 + 8u)];
    let _e428 = storage_0_7_[(_e8 + 9u)];
    let _e429 = u32(_e428);
    let _e432 = uniform_struct_0_4_.f2_;
    if (_e429 == 0u) {
        return;
    }
    let _e445 = (_e366 > 0f);
    let _e449 = (_e48 - _e63);
    let _e450 = (_e53 - _e68);
    let _e451 = (_e58 - _e73);
    let _e452 = (_e203 - _e218);
    let _e453 = (_e208 - _e223);
    let _e454 = (_e213 - _e228);
    let _e457 = (_e366 <= 0f);
    point_index_u002e_sroa_u002e_0_ = 0u;
    loop {
        let _e464 = point_index_u002e_sroa_u002e_0_;
        let _e468 = (((_e464 + u32(_e422)) << 4u) + _e432);
        let _e471 = storage_0_7_[_e468];
        let _e476 = storage_0_7_[(_e468 + 1u)];
        let _e481 = storage_0_7_[(_e468 + 2u)];
        let _e486 = storage_0_7_[(_e468 + 3u)];
        let _e491 = storage_0_7_[(_e468 + 4u)];
        let _e496 = storage_0_7_[(_e468 + 5u)];
        let _e498 = (_e468 + 6u);
        let _e501 = storage_0_7_[_e498];
        let _e506 = storage_0_7_[(_e468 + 7u)];
        let _e511 = storage_0_7_[(_e468 + 8u)];
        let _e513 = (_e468 + 9u);
        let _e516 = storage_0_7_[_e513];
        let _e521 = storage_0_7_[(_e468 + 10u)];
        let _e526 = storage_0_7_[(_e468 + 11u)];
        if _e191 {
            ra_w_u002e_sroa_u002e_0_u002e_0_ = (_e31 * -(_e196));
            ra_w_u002e_sroa_u002e_6_u002e_0_ = (_e36 * -(_e196));
            ra_w_u002e_sroa_u002e_9_u002e_0_ = (_e41 * -(_e196));
        } else {
            let _e534 = ((_e93 * _e471) + ((_e83 * _e481) - (_e88 * _e476)));
            let _e539 = ((_e93 * _e476) + ((_e88 * _e471) - (_e78 * _e481)));
            let _e544 = (((_e78 * _e476) - (_e83 * _e471)) + (_e93 * _e481));
            ra_w_u002e_sroa_u002e_0_u002e_0_ = (_e471 + (((_e83 * _e544) - (_e88 * _e539)) * 2f));
            ra_w_u002e_sroa_u002e_6_u002e_0_ = (_e476 + (((_e88 * _e534) - (_e78 * _e544)) * 2f));
            ra_w_u002e_sroa_u002e_9_u002e_0_ = (_e481 + (((_e78 * _e539) - (_e83 * _e534)) * 2f));
        }
        let _e567 = ra_w_u002e_sroa_u002e_0_u002e_0_;
        let _e569 = ra_w_u002e_sroa_u002e_6_u002e_0_;
        let _e571 = ra_w_u002e_sroa_u002e_9_u002e_0_;
        if _e346 {
            rb_w_u002e_sroa_u002e_0_u002e_0_ = (_e31 * _e351);
            rb_w_u002e_sroa_u002e_6_u002e_0_ = (_e36 * _e351);
            rb_w_u002e_sroa_u002e_9_u002e_0_ = (_e41 * _e351);
        } else {
            let _e579 = ((_e248 * _e486) + ((_e238 * _e496) - (_e243 * _e491)));
            let _e584 = ((_e248 * _e491) + ((_e243 * _e486) - (_e233 * _e496)));
            let _e589 = (((_e233 * _e491) - (_e238 * _e486)) + (_e248 * _e496));
            rb_w_u002e_sroa_u002e_0_u002e_0_ = (_e486 + (((_e238 * _e589) - (_e243 * _e584)) * 2f));
            rb_w_u002e_sroa_u002e_6_u002e_0_ = (_e491 + (((_e243 * _e579) - (_e233 * _e589)) * 2f));
            rb_w_u002e_sroa_u002e_9_u002e_0_ = (_e496 + (((_e233 * _e584) - (_e238 * _e579)) * 2f));
        }
        let _e612 = rb_w_u002e_sroa_u002e_0_u002e_0_;
        let _e614 = rb_w_u002e_sroa_u002e_6_u002e_0_;
        let _e616 = rb_w_u002e_sroa_u002e_9_u002e_0_;
        if (_e445 | (_e191 | _e346)) {
            _0_u002e_sroa_u002e_0_u002e_0_ = select((_e366 + 0.01f), 0f, _e445);
        } else {
            let _e622 = ((_e113 * _e471) + ((_e103 * _e481) - (_e108 * _e476)));
            let _e627 = ((_e113 * _e476) + ((_e108 * _e471) - (_e98 * _e481)));
            let _e632 = (((_e98 * _e476) - (_e103 * _e471)) + (_e113 * _e481));
            let _e655 = ((_e268 * _e486) + ((_e258 * _e496) - (_e263 * _e491)));
            let _e660 = ((_e268 * _e491) + ((_e263 * _e486) - (_e253 * _e496)));
            let _e665 = (((_e253 * _e491) - (_e258 * _e486)) + (_e268 * _e496));
            _0_u002e_sroa_u002e_0_u002e_0_ = (dot(vec3<f32>(_e31, _e36, _e41), vec3<f32>((((_e63 + (_e471 + (((_e103 * _e632) - (_e108 * _e627)) * 2f))) - _e218) - (_e486 + (((_e258 * _e665) - (_e263 * _e660)) * 2f))), (((_e68 + (_e476 + (((_e108 * _e622) - (_e98 * _e632)) * 2f))) - _e223) - (_e491 + (((_e263 * _e655) - (_e253 * _e665)) * 2f))), (((_e73 + (_e481 + (((_e98 * _e627) - (_e103 * _e622)) * 2f))) - _e228) - (_e496 + (((_e253 * _e660) - (_e258 * _e655)) * 2f))))) + 0.01f);
        }
        let _e700 = _0_u002e_sroa_u002e_0_u002e_0_;
        let _e721 = dot(vec3<f32>(((_e41 * _e569) - (_e36 * _e571)), ((_e31 * _e571) - (_e41 * _e567)), ((_e36 * _e567) - (_e31 * _e569))), vec3<f32>(_e180, _e182, _e184));
        let _e724 = dot(vec3<f32>(((_e41 * _e614) - (_e36 * _e616)), ((_e31 * _e616) - (_e41 * _e612)), ((_e36 * _e612) - (_e31 * _e614))), vec3<f32>(_e335, _e337, _e339));
        let _e745 = ((_e700 * 0.00999999f) + dot(vec3<f32>(_e31, _e36, _e41), vec3<f32>(((_e449 + (_e31 * _e721)) - (_e452 + (_e31 * _e724))), ((_e450 + (_e36 * _e721)) - (_e453 + (_e36 * _e724))), ((_e451 + (_e41 * _e721)) - (_e454 + (_e41 * _e724))))));
        let _e759 = (dot(vec3<f32>(((_e48 + _e567) - (_e203 + _e612)), ((_e53 + _e569) - (_e208 + _e614)), ((_e58 + _e571) - (_e213 + _e616))), vec3<f32>(_e31, _e36, _e41)) * 0.5f);
        let _e760 = (_e31 * _e759);
        let _e761 = (_e567 - _e760);
        let _e762 = (_e36 * _e759);
        let _e763 = (_e569 - _e762);
        let _e764 = (_e41 * _e759);
        let _e765 = (_e571 - _e764);
        let _e766 = (_e612 + _e760);
        let _e767 = (_e614 + _e762);
        let _e768 = (_e616 + _e764);
        let _e789 = dot(vec3<f32>(((_e408 * _e763) - (_e406 * _e765)), ((_e404 * _e765) - (_e408 * _e761)), ((_e406 * _e761) - (_e404 * _e763))), vec3<f32>(_e180, _e182, _e184));
        let _e792 = dot(vec3<f32>(((_e408 * _e767) - (_e406 * _e768)), ((_e404 * _e768) - (_e408 * _e766)), ((_e406 * _e766) - (_e404 * _e767))), vec3<f32>(_e335, _e337, _e339));
        let _e812 = (dot(vec3<f32>(_e404, _e406, _e408), vec3<f32>(((_e449 + (_e404 * _e789)) - (_e452 + (_e404 * _e792))), ((_e450 + (_e406 * _e789)) - (_e453 + (_e406 * _e792))), ((_e451 + (_e408 * _e789)) - (_e454 + (_e408 * _e792))))) + 0f);
        let _e833 = dot(vec3<f32>(((_e417 * _e763) - (_e414 * _e765)), ((_e411 * _e765) - (_e417 * _e761)), ((_e414 * _e761) - (_e411 * _e763))), vec3<f32>(_e180, _e182, _e184));
        let _e836 = dot(vec3<f32>(((_e417 * _e767) - (_e414 * _e768)), ((_e411 * _e768) - (_e417 * _e766)), ((_e414 * _e766) - (_e411 * _e767))), vec3<f32>(_e335, _e337, _e339));
        let _e856 = (dot(vec3<f32>(_e411, _e414, _e417), vec3<f32>(((_e449 + (_e411 * _e833)) - (_e452 + (_e411 * _e836))), ((_e450 + (_e414 * _e833)) - (_e453 + (_e414 * _e836))), ((_e451 + (_e417 * _e833)) - (_e454 + (_e417 * _e836))))) + 0f);
        let _e858 = (_e501 + (_e516 * _e745));
        let _e862 = select(_e858, 0f, (_e858 > 0f));
        let _e864 = (_e506 + (_e521 * _e812));
        let _e866 = (_e511 + (_e526 * _e856));
        let _e868 = (_e356 * abs(_e862));
        let _e870 = (_e361 * abs(_e862));
        if ((_e868 <= 0f) | (_e870 <= 0f)) {
            if (_e868 > 0f) {
                t1_u002e_sroa_u002e_0_u002e_0_1 = min(max(_e864, -(_e868)), _e868);
            } else {
                t1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            }
            let _e885 = t1_u002e_sroa_u002e_0_u002e_0_1;
            if (_e870 > 0f) {
                f_u002e_sroa_u002e_5_u002e_0_ = _e885;
                f_u002e_sroa_u002e_9_u002e_0_ = min(max(_e866, -(_e870)), _e870);
            } else {
                f_u002e_sroa_u002e_5_u002e_0_ = _e885;
                f_u002e_sroa_u002e_9_u002e_0_ = 0f;
            }
        } else {
            let _e896 = (_e864 / _e868);
            let _e897 = (_e866 / _e870);
            let _e900 = ((_e896 * _e896) + (_e897 * _e897));
            if (_e900 > 1f) {
                k_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e900));
            } else {
                k_u002e_sroa_u002e_0_u002e_0_ = 1f;
            }
            let _e910 = k_u002e_sroa_u002e_0_u002e_0_;
            f_u002e_sroa_u002e_5_u002e_0_ = (_e864 * _e910);
            f_u002e_sroa_u002e_9_u002e_0_ = (_e866 * _e910);
        }
        let _e916 = f_u002e_sroa_u002e_5_u002e_0_;
        let _e918 = f_u002e_sroa_u002e_9_u002e_0_;
        if !((sqrt(dot(vec2<f32>(_e864, _e864), vec2<f32>(_e866, _e866))) <= (max(_e356, _e361) * abs(_e862)))) {
            _57_u002e_sroa_u002e_0_u002e_0_ = 0f;
        } else {
            if (sqrt(dot(vec2<f32>(_e812, _e812), vec2<f32>(_e856, _e856))) < 0.00001f) {
                _57_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                _57_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        }
        let _e940 = _57_u002e_sroa_u002e_0_u002e_0_;
        storage_0_7_[(_e468 + 12u)] = _e940;
        if _e457 {
            if !((abs(_e745) >= 0.0000001f)) {
                pen_u002e_sroa_u002e_0_u002e_0_ = _e516;
                lam_u002e_sroa_u002e_0_u002e_0_ = _e501;
            } else {
                if (_e862 < 0f) {
                    pen_u002e_sroa_u002e_0_u002e_0_ = min((_e516 + (abs(_e745) * 10000f)), 10000000000f);
                    lam_u002e_sroa_u002e_0_u002e_0_ = _e862;
                } else {
                    pen_u002e_sroa_u002e_0_u002e_0_ = _e516;
                    lam_u002e_sroa_u002e_0_u002e_0_ = _e862;
                }
            }
        } else {
            pen_u002e_sroa_u002e_0_u002e_0_ = _e516;
            lam_u002e_sroa_u002e_0_u002e_0_ = _e501;
        }
        let _e966 = pen_u002e_sroa_u002e_0_u002e_0_;
        let _e968 = lam_u002e_sroa_u002e_0_u002e_0_;
        let _e970 = (_e356 * abs(_e862));
        let _e972 = (_e361 * abs(_e862));
        if ((_e970 > 0f) & (_e972 > 0f)) {
            let _e978 = (_e864 / _e970);
            let _e979 = (_e866 / _e972);
            if _e457 {
                if !((dot(vec2<f32>(_e978, _e978), vec2<f32>(_e979, _e979)) <= 1f)) {
                    pen_u002e_sroa_u002e_8_u002e_0_ = _e526;
                    pen_u002e_sroa_u002e_5_u002e_0_ = _e521;
                    lam_u002e_sroa_u002e_9_u002e_0_ = _e918;
                    lam_u002e_sroa_u002e_5_u002e_0_ = _e916;
                } else {
                    if !((abs(_e812) >= 0.0000001f)) {
                        pen_u002e_sroa_u002e_5_u002e_1_ = _e521;
                    } else {
                        pen_u002e_sroa_u002e_5_u002e_1_ = min((_e521 + (abs(_e812) * 10000f)), 10000000000f);
                    }
                    let _e1003 = pen_u002e_sroa_u002e_5_u002e_1_;
                    if !((abs(_e856) >= 0.0000001f)) {
                        pen_u002e_sroa_u002e_8_u002e_0_ = _e526;
                        pen_u002e_sroa_u002e_5_u002e_0_ = _e1003;
                        lam_u002e_sroa_u002e_9_u002e_0_ = _e918;
                        lam_u002e_sroa_u002e_5_u002e_0_ = _e916;
                    } else {
                        pen_u002e_sroa_u002e_8_u002e_0_ = min((_e526 + (abs(_e856) * 10000f)), 10000000000f);
                        pen_u002e_sroa_u002e_5_u002e_0_ = _e1003;
                        lam_u002e_sroa_u002e_9_u002e_0_ = _e918;
                        lam_u002e_sroa_u002e_5_u002e_0_ = _e916;
                    }
                }
            } else {
                pen_u002e_sroa_u002e_8_u002e_0_ = _e526;
                pen_u002e_sroa_u002e_5_u002e_0_ = _e521;
                lam_u002e_sroa_u002e_9_u002e_0_ = _e511;
                lam_u002e_sroa_u002e_5_u002e_0_ = _e506;
            }
        } else {
            if _e457 {
                pen_u002e_sroa_u002e_8_u002e_0_ = _e526;
                pen_u002e_sroa_u002e_5_u002e_0_ = _e521;
                lam_u002e_sroa_u002e_9_u002e_0_ = _e918;
                lam_u002e_sroa_u002e_5_u002e_0_ = _e916;
            } else {
                pen_u002e_sroa_u002e_8_u002e_0_ = _e526;
                pen_u002e_sroa_u002e_5_u002e_0_ = _e521;
                lam_u002e_sroa_u002e_9_u002e_0_ = _e511;
                lam_u002e_sroa_u002e_5_u002e_0_ = _e506;
            }
        }
        let _e1035 = pen_u002e_sroa_u002e_8_u002e_0_;
        let _e1037 = pen_u002e_sroa_u002e_5_u002e_0_;
        let _e1039 = lam_u002e_sroa_u002e_9_u002e_0_;
        let _e1041 = lam_u002e_sroa_u002e_5_u002e_0_;
        storage_0_7_[_e498] = _e968;
        storage_0_7_[_e513] = _e966;
        storage_0_7_[(_e468 + 7u)] = _e1041;
        storage_0_7_[(_e468 + 10u)] = _e1037;
        storage_0_7_[(_e468 + 8u)] = _e1039;
        storage_0_7_[(_e468 + 11u)] = _e1035;
        let _e1063 = (_e464 + 1u);
        if (_e1063 == _e429) {
            break;
        } else {
            point_index_u002e_sroa_u002e_0_ = _e1063;
            continue;
        }
    }
    return;
}
