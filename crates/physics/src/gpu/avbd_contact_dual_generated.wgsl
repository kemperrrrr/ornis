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
    let _e159 = (((_e103 * _e123) + ((_e98 * _e118) + ((_e93 * _e113) + (_e108 * _e128)))) < 0f);
    let _e163 = select(_e150, -(_e150), _e159);
    let _e164 = select(_e143, -(_e143), _e159);
    let _e165 = select(_e136, -(_e136), _e159);
    let _e167 = length(vec3<f32>(_e165, _e164, _e163));
    if (_e167 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_ = 0f;
        spin_u002e_sroa_u002e_7_u002e_0_ = 0f;
    } else {
        let _e184 = ((1.5707964f - acos(select(_e167, 1f, (_e167 > 1f)))) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_ = ((_e165 * _e184) / _e167);
        spin_u002e_sroa_u002e_5_u002e_0_ = ((_e164 * _e184) / _e167);
        spin_u002e_sroa_u002e_7_u002e_0_ = ((_e163 * _e184) / _e167);
    }
    let _e195 = spin_u002e_sroa_u002e_0_u002e_0_;
    let _e197 = spin_u002e_sroa_u002e_5_u002e_0_;
    let _e199 = spin_u002e_sroa_u002e_7_u002e_0_;
    let _e204 = storage_0_0_[(_e58 + 14u)];
    let _e206 = (_e204 > 0.5f);
    let _e211 = storage_0_0_[(_e58 + 15u)];
    let _e213 = (_e26 * 40u);
    let _e215 = (_e26 << 3u);
    let _e218 = storage_0_6_[_e215];
    let _e223 = storage_0_6_[(_e215 | 1u)];
    let _e228 = storage_0_6_[(_e215 | 2u)];
    let _e233 = storage_0_0_[(_e213 + 24u)];
    let _e238 = storage_0_0_[(_e213 + 25u)];
    let _e243 = storage_0_0_[(_e213 + 26u)];
    let _e248 = storage_0_6_[(_e215 | 4u)];
    let _e253 = storage_0_6_[(_e215 | 5u)];
    let _e258 = storage_0_6_[(_e215 | 6u)];
    let _e263 = storage_0_6_[(_e215 | 7u)];
    let _e268 = storage_0_0_[(_e213 + 28u)];
    let _e273 = storage_0_0_[(_e213 + 29u)];
    let _e278 = storage_0_0_[(_e213 + 30u)];
    let _e283 = storage_0_0_[(_e213 + 31u)];
    let _e291 = ((_e258 * _e273) + (((_e248 * _e283) - (_e263 * _e268)) - (_e253 * _e278)));
    let _e298 = ((((_e248 * _e278) - (_e263 * _e273)) + (_e253 * _e283)) - (_e258 * _e268));
    let _e305 = ((_e258 * _e283) + ((_e253 * _e268) + ((_e248 * -(_e273)) - (_e263 * _e278))));
    let _e314 = (((_e258 * _e278) + ((_e253 * _e273) + ((_e248 * _e268) + (_e263 * _e283)))) < 0f);
    let _e318 = select(_e305, -(_e305), _e314);
    let _e319 = select(_e298, -(_e298), _e314);
    let _e320 = select(_e291, -(_e291), _e314);
    let _e322 = length(vec3<f32>(_e320, _e319, _e318));
    if (_e322 < 0.000000001f) {
        spin_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_5_u002e_0_1 = 0f;
        spin_u002e_sroa_u002e_7_u002e_0_1 = 0f;
    } else {
        let _e339 = ((1.5707964f - acos(select(_e322, 1f, (_e322 > 1f)))) * 2f);
        spin_u002e_sroa_u002e_0_u002e_0_1 = ((_e320 * _e339) / _e322);
        spin_u002e_sroa_u002e_5_u002e_0_1 = ((_e319 * _e339) / _e322);
        spin_u002e_sroa_u002e_7_u002e_0_1 = ((_e318 * _e339) / _e322);
    }
    let _e350 = spin_u002e_sroa_u002e_0_u002e_0_1;
    let _e352 = spin_u002e_sroa_u002e_5_u002e_0_1;
    let _e354 = spin_u002e_sroa_u002e_7_u002e_0_1;
    let _e359 = storage_0_0_[(_e213 + 14u)];
    let _e361 = (_e359 > 0.5f);
    let _e366 = storage_0_0_[(_e213 + 15u)];
    let _e371 = storage_0_7_[(_e8 | 5u)];
    let _e376 = storage_0_7_[(_e8 | 6u)];
    let _e381 = storage_0_7_[(_e8 | 14u)];
    let _e386 = storage_0_7_[(_e8 | 15u)];
    let _e391 = storage_0_7_[(_e8 | 7u)];
    let _e394 = ((_e41 * _e51) - (_e36 * _e56));
    let _e397 = ((_e31 * _e56) - (_e41 * _e46));
    let _e400 = ((_e36 * _e46) - (_e31 * _e51));
    let _e405 = storage_0_7_[(_e8 | 8u)];
    let _e411 = storage_0_7_[(_e8 | 9u)];
    let _e412 = u32(_e411);
    let _e415 = uniform_struct_0_4_.f2_;
    if (_e412 == 0u) {
        return;
    }
    let _e428 = (_e391 > 0f);
    let _e432 = (_e63 - _e78);
    let _e433 = (_e68 - _e83);
    let _e434 = (_e73 - _e88);
    let _e435 = (_e218 - _e233);
    let _e436 = (_e223 - _e238);
    let _e437 = (_e228 - _e243);
    let _e441 = !((_e391 <= 0f));
    let _e449 = (_e195 - _e350);
    let _e450 = (_e197 - _e352);
    let _e451 = (_e199 - _e354);
    point_index_u002e_sroa_u002e_0_ = 0u;
    loop {
        let _e465 = point_index_u002e_sroa_u002e_0_;
        let _e469 = (((_e465 + u32(_e405)) << 4u) + _e415);
        let _e472 = storage_0_7_[_e469];
        let _e477 = storage_0_7_[(_e469 + 1u)];
        let _e482 = storage_0_7_[(_e469 + 2u)];
        let _e487 = storage_0_7_[(_e469 + 3u)];
        let _e492 = storage_0_7_[(_e469 + 4u)];
        let _e497 = storage_0_7_[(_e469 + 5u)];
        let _e499 = (_e469 + 6u);
        let _e502 = storage_0_7_[_e499];
        let _e507 = storage_0_7_[(_e469 + 7u)];
        let _e512 = storage_0_7_[(_e469 + 8u)];
        let _e514 = (_e469 + 9u);
        let _e517 = storage_0_7_[_e514];
        let _e522 = storage_0_7_[(_e469 + 10u)];
        let _e527 = storage_0_7_[(_e469 + 11u)];
        if _e206 {
            ra_w_u002e_sroa_u002e_0_u002e_0_ = (_e31 * -(_e211));
            ra_w_u002e_sroa_u002e_6_u002e_0_ = (_e36 * -(_e211));
            ra_w_u002e_sroa_u002e_9_u002e_0_ = (_e41 * -(_e211));
        } else {
            let _e535 = ((_e108 * _e472) + ((_e98 * _e482) - (_e103 * _e477)));
            let _e540 = ((_e108 * _e477) + ((_e103 * _e472) - (_e93 * _e482)));
            let _e545 = (((_e93 * _e477) - (_e98 * _e472)) + (_e108 * _e482));
            ra_w_u002e_sroa_u002e_0_u002e_0_ = (_e472 + (((_e98 * _e545) - (_e103 * _e540)) * 2f));
            ra_w_u002e_sroa_u002e_6_u002e_0_ = (_e477 + (((_e103 * _e535) - (_e93 * _e545)) * 2f));
            ra_w_u002e_sroa_u002e_9_u002e_0_ = (_e482 + (((_e93 * _e540) - (_e98 * _e535)) * 2f));
        }
        let _e568 = ra_w_u002e_sroa_u002e_0_u002e_0_;
        let _e570 = ra_w_u002e_sroa_u002e_6_u002e_0_;
        let _e572 = ra_w_u002e_sroa_u002e_9_u002e_0_;
        if _e361 {
            rb_w_u002e_sroa_u002e_0_u002e_0_ = (_e31 * _e366);
            rb_w_u002e_sroa_u002e_6_u002e_0_ = (_e36 * _e366);
            rb_w_u002e_sroa_u002e_9_u002e_0_ = (_e41 * _e366);
        } else {
            let _e580 = ((_e263 * _e487) + ((_e253 * _e497) - (_e258 * _e492)));
            let _e585 = ((_e263 * _e492) + ((_e258 * _e487) - (_e248 * _e497)));
            let _e590 = (((_e248 * _e492) - (_e253 * _e487)) + (_e263 * _e497));
            rb_w_u002e_sroa_u002e_0_u002e_0_ = (_e487 + (((_e253 * _e590) - (_e258 * _e585)) * 2f));
            rb_w_u002e_sroa_u002e_6_u002e_0_ = (_e492 + (((_e258 * _e580) - (_e248 * _e590)) * 2f));
            rb_w_u002e_sroa_u002e_9_u002e_0_ = (_e497 + (((_e248 * _e585) - (_e253 * _e580)) * 2f));
        }
        let _e613 = rb_w_u002e_sroa_u002e_0_u002e_0_;
        let _e615 = rb_w_u002e_sroa_u002e_6_u002e_0_;
        let _e617 = rb_w_u002e_sroa_u002e_9_u002e_0_;
        if (_e428 | (_e206 | _e361)) {
            _0_u002e_sroa_u002e_0_u002e_0_1 = select((_e391 + 0.01f), 0f, _e428);
        } else {
            let _e623 = ((_e128 * _e472) + ((_e118 * _e482) - (_e123 * _e477)));
            let _e628 = ((_e128 * _e477) + ((_e123 * _e472) - (_e113 * _e482)));
            let _e633 = (((_e113 * _e477) - (_e118 * _e472)) + (_e128 * _e482));
            let _e656 = ((_e283 * _e487) + ((_e273 * _e497) - (_e278 * _e492)));
            let _e661 = ((_e283 * _e492) + ((_e278 * _e487) - (_e268 * _e497)));
            let _e666 = (((_e268 * _e492) - (_e273 * _e487)) + (_e283 * _e497));
            _0_u002e_sroa_u002e_0_u002e_0_1 = (dot(vec3<f32>(_e31, _e36, _e41), vec3<f32>((((_e78 + (_e472 + (((_e118 * _e633) - (_e123 * _e628)) * 2f))) - _e233) - (_e487 + (((_e273 * _e666) - (_e278 * _e661)) * 2f))), (((_e83 + (_e477 + (((_e123 * _e623) - (_e113 * _e633)) * 2f))) - _e238) - (_e492 + (((_e278 * _e656) - (_e268 * _e666)) * 2f))), (((_e88 + (_e482 + (((_e113 * _e628) - (_e118 * _e623)) * 2f))) - _e243) - (_e497 + (((_e268 * _e661) - (_e273 * _e656)) * 2f))))) + 0.01f);
        }
        let _e701 = _0_u002e_sroa_u002e_0_u002e_0_1;
        let _e722 = dot(vec3<f32>(((_e41 * _e570) - (_e36 * _e572)), ((_e31 * _e572) - (_e41 * _e568)), ((_e36 * _e568) - (_e31 * _e570))), vec3<f32>(_e195, _e197, _e199));
        let _e725 = dot(vec3<f32>(((_e41 * _e615) - (_e36 * _e617)), ((_e31 * _e617) - (_e41 * _e613)), ((_e36 * _e613) - (_e31 * _e615))), vec3<f32>(_e350, _e352, _e354));
        let _e746 = ((_e701 * 0.00999999f) + dot(vec3<f32>(_e31, _e36, _e41), vec3<f32>(((_e432 + (_e31 * _e722)) - (_e435 + (_e31 * _e725))), ((_e433 + (_e36 * _e722)) - (_e436 + (_e36 * _e725))), ((_e434 + (_e41 * _e722)) - (_e437 + (_e41 * _e725))))));
        let _e760 = (dot(vec3<f32>(((_e63 + _e568) - (_e218 + _e613)), ((_e68 + _e570) - (_e223 + _e615)), ((_e73 + _e572) - (_e228 + _e617))), vec3<f32>(_e31, _e36, _e41)) * 0.5f);
        let _e761 = (_e31 * _e760);
        let _e762 = (_e568 - _e761);
        let _e763 = (_e36 * _e760);
        let _e764 = (_e570 - _e763);
        let _e765 = (_e41 * _e760);
        let _e766 = (_e572 - _e765);
        let _e767 = (_e613 + _e761);
        let _e768 = (_e615 + _e763);
        let _e769 = (_e617 + _e765);
        let _e790 = dot(vec3<f32>(((_e56 * _e764) - (_e51 * _e766)), ((_e46 * _e766) - (_e56 * _e762)), ((_e51 * _e762) - (_e46 * _e764))), vec3<f32>(_e195, _e197, _e199));
        let _e793 = dot(vec3<f32>(((_e56 * _e768) - (_e51 * _e769)), ((_e46 * _e769) - (_e56 * _e767)), ((_e51 * _e767) - (_e46 * _e768))), vec3<f32>(_e350, _e352, _e354));
        let _e813 = (dot(vec3<f32>(_e46, _e51, _e56), vec3<f32>(((_e432 + (_e46 * _e790)) - (_e435 + (_e46 * _e793))), ((_e433 + (_e51 * _e790)) - (_e436 + (_e51 * _e793))), ((_e434 + (_e56 * _e790)) - (_e437 + (_e56 * _e793))))) + 0f);
        let _e834 = dot(vec3<f32>(((_e400 * _e764) - (_e397 * _e766)), ((_e394 * _e766) - (_e400 * _e762)), ((_e397 * _e762) - (_e394 * _e764))), vec3<f32>(_e195, _e197, _e199));
        let _e837 = dot(vec3<f32>(((_e400 * _e768) - (_e397 * _e769)), ((_e394 * _e769) - (_e400 * _e767)), ((_e397 * _e767) - (_e394 * _e768))), vec3<f32>(_e350, _e352, _e354));
        let _e857 = (dot(vec3<f32>(_e394, _e397, _e400), vec3<f32>(((_e432 + (_e394 * _e834)) - (_e435 + (_e394 * _e837))), ((_e433 + (_e397 * _e834)) - (_e436 + (_e397 * _e837))), ((_e434 + (_e400 * _e834)) - (_e437 + (_e400 * _e837))))) + 0f);
        let _e859 = (_e502 + (_e517 * _e746));
        let _e863 = select(_e859, 0f, (_e859 > 0f));
        let _e865 = (_e507 + (_e522 * _e813));
        let _e867 = (_e512 + (_e527 * _e857));
        let _e869 = (_e371 * abs(_e863));
        let _e871 = (_e376 * abs(_e863));
        if ((_e869 <= 0f) | (_e871 <= 0f)) {
            if (_e869 > 0f) {
                t1_u002e_sroa_u002e_0_u002e_0_ = min(max(_e865, -(_e869)), _e869);
            } else {
                t1_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e886 = t1_u002e_sroa_u002e_0_u002e_0_;
            if (_e871 > 0f) {
                f_u002e_sroa_u002e_5_u002e_0_ = _e886;
                f_u002e_sroa_u002e_9_u002e_0_ = min(max(_e867, -(_e871)), _e871);
            } else {
                f_u002e_sroa_u002e_5_u002e_0_ = _e886;
                f_u002e_sroa_u002e_9_u002e_0_ = 0f;
            }
        } else {
            let _e897 = (_e865 / _e869);
            let _e898 = (_e867 / _e871);
            let _e901 = ((_e897 * _e897) + (_e898 * _e898));
            if (_e901 > 1f) {
                k_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e901));
            } else {
                k_u002e_sroa_u002e_0_u002e_0_ = 1f;
            }
            let _e911 = k_u002e_sroa_u002e_0_u002e_0_;
            f_u002e_sroa_u002e_5_u002e_0_ = (_e865 * _e911);
            f_u002e_sroa_u002e_9_u002e_0_ = (_e867 * _e911);
        }
        let _e917 = f_u002e_sroa_u002e_5_u002e_0_;
        let _e919 = f_u002e_sroa_u002e_9_u002e_0_;
        if !((sqrt(dot(vec2<f32>(_e865, _e867), vec2<f32>(_e865, _e867))) <= (max(_e371, _e376) * abs(_e863)))) {
            _57_u002e_sroa_u002e_0_u002e_0_ = 0f;
        } else {
            if (sqrt(dot(vec2<f32>(_e813, _e857), vec2<f32>(_e813, _e857))) < 0.00001f) {
                _57_u002e_sroa_u002e_0_u002e_0_ = 1f;
            } else {
                _57_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        }
        let _e941 = _57_u002e_sroa_u002e_0_u002e_0_;
        storage_0_7_[(_e469 + 12u)] = _e941;
        if _e441 {
            pen_u002e_sroa_u002e_0_u002e_0_ = _e517;
            lam_u002e_sroa_u002e_0_u002e_0_ = _e502;
        } else {
            if !((abs(_e746) >= 0.0000001f)) {
                pen_u002e_sroa_u002e_0_u002e_0_ = _e517;
                lam_u002e_sroa_u002e_0_u002e_0_ = _e502;
            } else {
                if (_e863 < 0f) {
                    pen_u002e_sroa_u002e_0_u002e_0_ = min((_e517 + (abs(_e746) * 10000f)), 10000000000f);
                    lam_u002e_sroa_u002e_0_u002e_0_ = _e863;
                } else {
                    pen_u002e_sroa_u002e_0_u002e_0_ = _e517;
                    lam_u002e_sroa_u002e_0_u002e_0_ = _e863;
                }
            }
        }
        let _e967 = pen_u002e_sroa_u002e_0_u002e_0_;
        let _e969 = lam_u002e_sroa_u002e_0_u002e_0_;
        let _e971 = (_e371 * abs(_e863));
        let _e973 = (_e376 * abs(_e863));
        if ((_e971 > 0f) & (_e973 > 0f)) {
            let _e979 = (_e865 / _e971);
            let _e980 = (_e867 / _e973);
            if _e441 {
                pen_u002e_sroa_u002e_8_u002e_0_ = _e527;
                pen_u002e_sroa_u002e_5_u002e_0_ = _e522;
                lam_u002e_sroa_u002e_9_u002e_0_ = _e512;
                lam_u002e_sroa_u002e_5_u002e_0_ = _e507;
            } else {
                if !((dot(vec2<f32>(_e979, _e980), vec2<f32>(_e979, _e980)) <= 1f)) {
                    pen_u002e_sroa_u002e_8_u002e_0_ = _e527;
                    pen_u002e_sroa_u002e_5_u002e_0_ = _e522;
                    lam_u002e_sroa_u002e_9_u002e_0_ = _e919;
                    lam_u002e_sroa_u002e_5_u002e_0_ = _e917;
                } else {
                    if !((abs(_e813) >= 0.0000001f)) {
                        pen_u002e_sroa_u002e_5_u002e_1_ = _e522;
                    } else {
                        pen_u002e_sroa_u002e_5_u002e_1_ = min((_e522 + (abs(_e813) * 10000f)), 10000000000f);
                    }
                    let _e1008 = pen_u002e_sroa_u002e_5_u002e_1_;
                    if !((abs(_e857) >= 0.0000001f)) {
                        pen_u002e_sroa_u002e_8_u002e_0_ = _e527;
                        pen_u002e_sroa_u002e_5_u002e_0_ = _e1008;
                        lam_u002e_sroa_u002e_9_u002e_0_ = _e919;
                        lam_u002e_sroa_u002e_5_u002e_0_ = _e917;
                    } else {
                        pen_u002e_sroa_u002e_8_u002e_0_ = min((_e527 + (abs(_e857) * 10000f)), 10000000000f);
                        pen_u002e_sroa_u002e_5_u002e_0_ = _e1008;
                        lam_u002e_sroa_u002e_9_u002e_0_ = _e919;
                        lam_u002e_sroa_u002e_5_u002e_0_ = _e917;
                    }
                }
            }
        } else {
            if _e441 {
                pen_u002e_sroa_u002e_8_u002e_0_ = _e527;
                pen_u002e_sroa_u002e_5_u002e_0_ = _e522;
                lam_u002e_sroa_u002e_9_u002e_0_ = _e512;
                lam_u002e_sroa_u002e_5_u002e_0_ = _e507;
            } else {
                pen_u002e_sroa_u002e_8_u002e_0_ = _e527;
                pen_u002e_sroa_u002e_5_u002e_0_ = _e522;
                lam_u002e_sroa_u002e_9_u002e_0_ = _e919;
                lam_u002e_sroa_u002e_5_u002e_0_ = _e917;
            }
        }
        let _e1036 = pen_u002e_sroa_u002e_8_u002e_0_;
        let _e1038 = pen_u002e_sroa_u002e_5_u002e_0_;
        let _e1040 = lam_u002e_sroa_u002e_9_u002e_0_;
        let _e1042 = lam_u002e_sroa_u002e_5_u002e_0_;
        storage_0_7_[_e499] = _e969;
        storage_0_7_[_e514] = _e967;
        storage_0_7_[(_e469 + 7u)] = _e1042;
        storage_0_7_[(_e469 + 10u)] = _e1038;
        storage_0_7_[(_e469 + 8u)] = _e1040;
        storage_0_7_[(_e469 + 11u)] = _e1036;
        if (_e441 | (!((_e381 > 0f)) & !((_e386 > 0f)))) {
        } else {
            let _e1064 = (_e469 + 13u);
            let _e1067 = storage_0_7_[_e1064];
            let _e1072 = storage_0_7_[(_e469 + 14u)];
            let _e1077 = storage_0_7_[(_e469 + 15u)];
            let _e1078 = abs(_e969);
            if !((_e381 <= 0f)) {
                let _e1082 = (_e381 * _e1078);
                let _e1092 = (_e381 * _e1078);
                roll_u002e_sroa_u002e_0_u002e_0_ = min(max((_e1067 + (dot(vec3<f32>(_e449, _e450, _e451), vec3<f32>(_e46, _e51, _e56)) * 100f)), -(_e1082)), _e1082);
                _0_u002e_sroa_u002e_0_u002e_0_ = min(max((_e1072 + (dot(vec3<f32>(_e449, _e450, _e451), vec3<f32>(_e394, _e397, _e400)) * 100f)), -(_e1092)), _e1092);
            } else {
                roll_u002e_sroa_u002e_0_u002e_0_ = _e1067;
                _0_u002e_sroa_u002e_0_u002e_0_ = _e1072;
            }
            let _e1104 = roll_u002e_sroa_u002e_0_u002e_0_;
            let _e1106 = _0_u002e_sroa_u002e_0_u002e_0_;
            if !((_e386 <= 0f)) {
                let _e1110 = (_e386 * _e1078);
                _0_u002e_sroa_u002e_0_u002e_0_2 = min(max((_e1077 + (dot(vec3<f32>(_e449, _e450, _e451), vec3<f32>(_e31, _e36, _e41)) * 100f)), -(_e1110)), _e1110);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_2 = _e1077;
            }
            let _e1120 = _0_u002e_sroa_u002e_0_u002e_0_2;
            storage_0_7_[_e1064] = _e1104;
            storage_0_7_[(_e469 + 14u)] = _e1106;
            storage_0_7_[(_e469 + 15u)] = _e1120;
        }
        let _e1132 = (_e465 + 1u);
        if (_e1132 == _e412) {
            break;
        } else {
            point_index_u002e_sroa_u002e_0_ = _e1132;
            continue;
        }
    }
    return;
}
