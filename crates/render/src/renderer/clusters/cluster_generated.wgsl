struct UniformStruct1_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
}

struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
}

@group(0) @binding(1)
var<uniform> uniform_struct_0_1_: UniformStruct1_;
@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(2)
var<storage> storage_0_2_: array<f32>;
@group(0) @binding(5)
var<storage, read_write> atomic_storage_0_5_: array<atomic<u32>>;
@group(0) @binding(3)
var<storage, read_write> storage_0_3_: array<u32>;
@group(0) @binding(4)
var<storage, read_write> storage_0_4_: array<u32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_u002e_off0_: u32;
    var _15_u002e_sroa_u002e_0_u002e_1_: f32;
    var _15_u002e_sroa_u002e_10_u002e_1_: f32;
    var _15_u002e_sroa_u002e_8_u002e_1_: f32;
    var _15_u002e_sroa_u002e_9_u002e_1_: f32;
    var _9_u002e_sroa_u002e_0_u002e_1_: f32;
    var _9_u002e_sroa_u002e_10_u002e_1_: f32;
    var _9_u002e_sroa_u002e_8_u002e_1_: f32;
    var _9_u002e_sroa_u002e_9_u002e_1_: f32;
    var count_u002e_sroa_u002e_0_u002e_0_: u32;
    var count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: u32;
    var cursor_u002e_sroa_u002e_0_u002e_0_: u32;
    var cursor_u002e_sroa_u002e_0_u002e_1_: u32;
    var head_u002e_sroa_u002e_0_u002e_0_: u32;
    var head_u002e_sroa_u002e_0_u002e_0_1: u32;
    var out_u002e_spec_u002e_select: u32;
    var span_u002e_sroa_u002e_0_u002e_0_: u32;
    var z_lo_u002e_sroa_u002e_0_u002e_0_: f32;

    if (global_invocation_id.x > 3455u) {
        return;
    }
    let _e6 = uniform_struct_0_1_.f0_;
    let _e9 = uniform_struct_0_1_.f1_;
    let _e15 = (global_invocation_id.x / 144u);
    let _e19 = ((global_invocation_id.x << 1u) & 30u);
    let _e24 = ((f32(_e19) * 0.0625f) + -1f);
    let _e31 = ((f32((_e19 + 2u)) * 0.0625f) + -1f);
    let _e33 = (((global_invocation_id.x >> 4u) % 9u) << 1u);
    let _e38 = ((f32(_e33) / 9f) + -1f);
    let _e45 = ((f32((_e33 + 2u)) / 9f) + -1f);
    let _e49 = uniform_struct_0_0_.f0_.x;
    let _e53 = uniform_struct_0_0_.f1_.x;
    let _e57 = uniform_struct_0_0_.f2_.x;
    let _e61 = uniform_struct_0_0_.f3_.x;
    let _e65 = uniform_struct_0_0_.f0_.y;
    let _e69 = uniform_struct_0_0_.f1_.y;
    let _e73 = uniform_struct_0_0_.f2_.y;
    let _e77 = uniform_struct_0_0_.f3_.y;
    let _e81 = uniform_struct_0_0_.f0_.w;
    let _e85 = uniform_struct_0_0_.f1_.w;
    let _e89 = uniform_struct_0_0_.f2_.w;
    let _e93 = uniform_struct_0_0_.f3_.w;
    if (global_invocation_id.x < 144u) {
        z_lo_u002e_sroa_u002e_0_u002e_0_ = 0f;
    } else {
        z_lo_u002e_sroa_u002e_0_u002e_0_ = (exp(((f32((_e15 + 4294967295u)) / 23f) * 6.684612f)) * 0.5f);
    }
    let _e110 = z_lo_u002e_sroa_u002e_0_u002e_0_;
    if (global_invocation_id.x > 3311u) {
        _0_u002e_sroa_u002e_0_u002e_0_ = 1000000000f;
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_ = (exp(((f32(_e15) / 23f) * 6.684612f)) * 0.5f);
    }
    let _e125 = _0_u002e_sroa_u002e_0_u002e_0_;
    let _e127 = (_e49 - (_e24 * _e81));
    let _e129 = (_e53 - (_e24 * _e85));
    let _e131 = (_e57 - (_e24 * _e89));
    let _e133 = (_e61 - (_e24 * _e93));
    let _e135 = ((_e31 * _e81) - _e49);
    let _e137 = ((_e31 * _e85) - _e53);
    let _e139 = ((_e31 * _e89) - _e57);
    let _e141 = ((_e31 * _e93) - _e61);
    let _e143 = (_e65 - (_e38 * _e81));
    let _e145 = (_e69 - (_e38 * _e85));
    let _e147 = (_e73 - (_e38 * _e89));
    let _e149 = (_e77 - (_e38 * _e93));
    let _e151 = ((_e45 * _e81) - _e65);
    let _e153 = ((_e45 * _e85) - _e69);
    let _e155 = ((_e45 * _e89) - _e73);
    let _e157 = ((_e45 * _e93) - _e77);
    let _e158 = (_e93 - _e110);
    let _e159 = -(_e81);
    let _e160 = -(_e85);
    let _e161 = -(_e89);
    let _e162 = (_e125 - _e93);
    if (_e9 < _e6) {
        head_u002e_sroa_u002e_0_u002e_0_ = _e9;
        count_u002e_sroa_u002e_0_u002e_0_ = 0u;
        loop {
            let _e168 = head_u002e_sroa_u002e_0_u002e_0_;
            let _e170 = count_u002e_sroa_u002e_0_u002e_0_;
            let _e172 = (_e168 * 36u);
            let _e177 = storage_0_2_[(_e172 + 8u)];
            let _e182 = storage_0_2_[(_e172 + 9u)];
            let _e187 = storage_0_2_[(_e172 + 10u)];
            let _e192 = storage_0_2_[(_e172 + 16u)];
            let _e195 = storage_0_2_[_e172];
            if (_e195 < 2f) {
                _9_u002e_sroa_u002e_0_u002e_1_ = _e177;
                _9_u002e_sroa_u002e_8_u002e_1_ = _e182;
                _9_u002e_sroa_u002e_9_u002e_1_ = _e187;
                _9_u002e_sroa_u002e_10_u002e_1_ = _e192;
            } else {
                if !((_e195 >= 3f)) {
                    let _e209 = storage_0_2_[(_e172 + 18u)];
                    if (_e209 < 0.1f) {
                        _9_u002e_sroa_u002e_0_u002e_1_ = _e177;
                        _9_u002e_sroa_u002e_8_u002e_1_ = _e182;
                        _9_u002e_sroa_u002e_9_u002e_1_ = _e187;
                        _9_u002e_sroa_u002e_10_u002e_1_ = _e192;
                    } else {
                        let _e216 = (_e209 * _e209);
                        let _e224 = ((_e192 * (((1f - _e216) / _e216) + 1f)) * 0.5f);
                        let _e229 = storage_0_2_[(_e172 + 4u)];
                        let _e234 = storage_0_2_[(_e172 + 5u)];
                        let _e239 = storage_0_2_[(_e172 + 6u)];
                        let _e241 = length(vec3<f32>(_e229, _e234, _e239));
                        _9_u002e_sroa_u002e_0_u002e_1_ = (_e177 + (_e224 * (_e229 / _e241)));
                        _9_u002e_sroa_u002e_8_u002e_1_ = (_e182 + (_e224 * (_e234 / _e241)));
                        _9_u002e_sroa_u002e_9_u002e_1_ = (_e187 + (_e224 * (_e239 / _e241)));
                        _9_u002e_sroa_u002e_10_u002e_1_ = _e224;
                    }
                } else {
                    let _e261 = storage_0_2_[(_e172 + 17u)];
                    if (_e195 < 4f) {
                        let _e266 = storage_0_2_[(_e172 + 18u)];
                        _9_u002e_sroa_u002e_0_u002e_1_ = _e177;
                        _9_u002e_sroa_u002e_8_u002e_1_ = _e182;
                        _9_u002e_sroa_u002e_9_u002e_1_ = _e187;
                        _9_u002e_sroa_u002e_10_u002e_1_ = (_e192 + sqrt(((_e261 * _e261) + (_e266 * _e266))));
                    } else {
                        _9_u002e_sroa_u002e_0_u002e_1_ = _e177;
                        _9_u002e_sroa_u002e_8_u002e_1_ = _e182;
                        _9_u002e_sroa_u002e_9_u002e_1_ = _e187;
                        _9_u002e_sroa_u002e_10_u002e_1_ = (_e192 + _e261);
                    }
                }
            }
            let _e282 = _9_u002e_sroa_u002e_0_u002e_1_;
            let _e284 = _9_u002e_sroa_u002e_8_u002e_1_;
            let _e286 = _9_u002e_sroa_u002e_9_u002e_1_;
            let _e288 = _9_u002e_sroa_u002e_10_u002e_1_;
            if ((_e133 + dot(vec3<f32>(_e127, _e129, _e131), vec3<f32>(_e282, _e284, _e286))) < (_e288 * -(length(vec3<f32>(_e127, _e129, _e131))))) {
                _0_u002e_sroa_u002e_0_u002e_0_u002e_off0_ = 0u;
            } else {
                if ((_e141 + dot(vec3<f32>(_e135, _e137, _e139), vec3<f32>(_e282, _e284, _e286))) < (_e288 * -(length(vec3<f32>(_e135, _e137, _e139))))) {
                    _0_u002e_sroa_u002e_0_u002e_0_u002e_off0_ = 0u;
                } else {
                    if ((_e149 + dot(vec3<f32>(_e143, _e145, _e147), vec3<f32>(_e282, _e284, _e286))) < (_e288 * -(length(vec3<f32>(_e143, _e145, _e147))))) {
                        _0_u002e_sroa_u002e_0_u002e_0_u002e_off0_ = 0u;
                    } else {
                        if ((_e157 + dot(vec3<f32>(_e151, _e153, _e155), vec3<f32>(_e282, _e284, _e286))) < (_e288 * -(length(vec3<f32>(_e151, _e153, _e155))))) {
                            _0_u002e_sroa_u002e_0_u002e_0_u002e_off0_ = 0u;
                        } else {
                            if ((_e158 + dot(vec3<f32>(_e81, _e85, _e89), vec3<f32>(_e282, _e284, _e286))) < (_e288 * -(length(vec3<f32>(_e81, _e85, _e89))))) {
                                _0_u002e_sroa_u002e_0_u002e_0_u002e_off0_ = 0u;
                            } else {
                                _0_u002e_sroa_u002e_0_u002e_0_u002e_off0_ = select(0u, 1u, !(((_e162 + dot(vec3<f32>(_e159, _e160, _e161), vec3<f32>(_e282, _e284, _e286))) < (_e288 * -(length(vec3<f32>(_e159, _e160, _e161)))))));
                            }
                        }
                    }
                }
            }
            let _e359 = _0_u002e_sroa_u002e_0_u002e_0_u002e_off0_;
            let _e360 = (_e359 + _e170);
            out_u002e_spec_u002e_select = _e360;
            let _e363 = (_e168 + 1u);
            if (_e363 == _e6) {
                break;
            } else {
                head_u002e_sroa_u002e_0_u002e_0_ = _e363;
                count_u002e_sroa_u002e_0_u002e_0_ = _e360;
                continue;
            }
        }
        let _e368 = out_u002e_spec_u002e_select;
        count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = min(_e368, 128u);
    } else {
        count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0u;
    }
    let _e375 = count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e379 = atomicAdd((&atomic_storage_0_5_[0u]), _e375);
    if ((_e379 + _e375) > 442368u) {
        let _e388 = select((442368u - _e379), 0u, (_e379 > 442367u));
        let _e393 = atomicAdd((&atomic_storage_0_5_[1u]), (_e375 - _e388));
        span_u002e_sroa_u002e_0_u002e_0_ = _e388;
    } else {
        span_u002e_sroa_u002e_0_u002e_0_ = _e375;
    }
    let _e397 = span_u002e_sroa_u002e_0_u002e_0_;
    let _e399 = (global_invocation_id.x << 1u);
    storage_0_3_[_e399] = _e379;
    storage_0_3_[(_e399 | 1u)] = _e397;
    if ((_e9 >= _e6) | (_e397 == 0u)) {
        return;
    } else {
        head_u002e_sroa_u002e_0_u002e_0_1 = _e9;
        cursor_u002e_sroa_u002e_0_u002e_0_ = 0u;
    }
    loop {
        let _e414 = head_u002e_sroa_u002e_0_u002e_0_1;
        let _e416 = cursor_u002e_sroa_u002e_0_u002e_0_;
        let _e418 = (_e414 * 36u);
        let _e423 = storage_0_2_[(_e418 + 8u)];
        let _e428 = storage_0_2_[(_e418 + 9u)];
        let _e433 = storage_0_2_[(_e418 + 10u)];
        let _e438 = storage_0_2_[(_e418 + 16u)];
        let _e441 = storage_0_2_[_e418];
        if (_e441 < 2f) {
            _15_u002e_sroa_u002e_0_u002e_1_ = _e423;
            _15_u002e_sroa_u002e_8_u002e_1_ = _e428;
            _15_u002e_sroa_u002e_9_u002e_1_ = _e433;
            _15_u002e_sroa_u002e_10_u002e_1_ = _e438;
        } else {
            if !((_e441 >= 3f)) {
                let _e455 = storage_0_2_[(_e418 + 18u)];
                if (_e455 < 0.1f) {
                    _15_u002e_sroa_u002e_0_u002e_1_ = _e423;
                    _15_u002e_sroa_u002e_8_u002e_1_ = _e428;
                    _15_u002e_sroa_u002e_9_u002e_1_ = _e433;
                    _15_u002e_sroa_u002e_10_u002e_1_ = _e438;
                } else {
                    let _e462 = (_e455 * _e455);
                    let _e470 = ((_e438 * (((1f - _e462) / _e462) + 1f)) * 0.5f);
                    let _e475 = storage_0_2_[(_e418 + 4u)];
                    let _e480 = storage_0_2_[(_e418 + 5u)];
                    let _e485 = storage_0_2_[(_e418 + 6u)];
                    let _e487 = length(vec3<f32>(_e475, _e480, _e485));
                    _15_u002e_sroa_u002e_0_u002e_1_ = (_e423 + (_e470 * (_e475 / _e487)));
                    _15_u002e_sroa_u002e_8_u002e_1_ = (_e428 + (_e470 * (_e480 / _e487)));
                    _15_u002e_sroa_u002e_9_u002e_1_ = (_e433 + (_e470 * (_e485 / _e487)));
                    _15_u002e_sroa_u002e_10_u002e_1_ = _e470;
                }
            } else {
                let _e507 = storage_0_2_[(_e418 + 17u)];
                if (_e441 < 4f) {
                    let _e512 = storage_0_2_[(_e418 + 18u)];
                    _15_u002e_sroa_u002e_0_u002e_1_ = _e423;
                    _15_u002e_sroa_u002e_8_u002e_1_ = _e428;
                    _15_u002e_sroa_u002e_9_u002e_1_ = _e433;
                    _15_u002e_sroa_u002e_10_u002e_1_ = (_e438 + sqrt(((_e507 * _e507) + (_e512 * _e512))));
                } else {
                    _15_u002e_sroa_u002e_0_u002e_1_ = _e423;
                    _15_u002e_sroa_u002e_8_u002e_1_ = _e428;
                    _15_u002e_sroa_u002e_9_u002e_1_ = _e433;
                    _15_u002e_sroa_u002e_10_u002e_1_ = (_e438 + _e507);
                }
            }
        }
        let _e528 = _15_u002e_sroa_u002e_0_u002e_1_;
        let _e530 = _15_u002e_sroa_u002e_8_u002e_1_;
        let _e532 = _15_u002e_sroa_u002e_9_u002e_1_;
        let _e534 = _15_u002e_sroa_u002e_10_u002e_1_;
        if ((_e133 + dot(vec3<f32>(_e127, _e129, _e131), vec3<f32>(_e528, _e530, _e532))) < (_e534 * -(length(vec3<f32>(_e127, _e129, _e131))))) {
            cursor_u002e_sroa_u002e_0_u002e_1_ = _e416;
        } else {
            if ((_e141 + dot(vec3<f32>(_e135, _e137, _e139), vec3<f32>(_e528, _e530, _e532))) < (_e534 * -(length(vec3<f32>(_e135, _e137, _e139))))) {
                cursor_u002e_sroa_u002e_0_u002e_1_ = _e416;
            } else {
                if ((_e149 + dot(vec3<f32>(_e143, _e145, _e147), vec3<f32>(_e528, _e530, _e532))) < (_e534 * -(length(vec3<f32>(_e143, _e145, _e147))))) {
                    cursor_u002e_sroa_u002e_0_u002e_1_ = _e416;
                } else {
                    if ((_e157 + dot(vec3<f32>(_e151, _e153, _e155), vec3<f32>(_e528, _e530, _e532))) < (_e534 * -(length(vec3<f32>(_e151, _e153, _e155))))) {
                        cursor_u002e_sroa_u002e_0_u002e_1_ = _e416;
                    } else {
                        if ((_e158 + dot(vec3<f32>(_e81, _e85, _e89), vec3<f32>(_e528, _e530, _e532))) < (_e534 * -(length(vec3<f32>(_e81, _e85, _e89))))) {
                            cursor_u002e_sroa_u002e_0_u002e_1_ = _e416;
                        } else {
                            if ((_e162 + dot(vec3<f32>(_e159, _e160, _e161), vec3<f32>(_e528, _e530, _e532))) < (_e534 * -(length(vec3<f32>(_e159, _e160, _e161))))) {
                                cursor_u002e_sroa_u002e_0_u002e_1_ = _e416;
                            } else {
                                storage_0_4_[(_e416 + _e379)] = _e414;
                                cursor_u002e_sroa_u002e_0_u002e_1_ = (_e416 + 1u);
                            }
                        }
                    }
                }
            }
        }
        let _e602 = cursor_u002e_sroa_u002e_0_u002e_1_;
        let _e604 = (_e414 + 1u);
        if select((_e602 >= _e397), true, (_e604 >= _e6)) {
            break;
        } else {
            head_u002e_sroa_u002e_0_u002e_0_1 = _e604;
            cursor_u002e_sroa_u002e_0_u002e_0_ = _e602;
            continue;
        }
    }
    return;
}
