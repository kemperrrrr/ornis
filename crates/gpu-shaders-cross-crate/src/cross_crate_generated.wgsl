struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: f32,
    f2_: u32,
}

@group(0) @binding(1) 
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(0) 
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(2) 
var<storage, read_write> storage_0_2_: array<f32>;

fn _RNvCs_14ornis_gpu_wave10smoothstep(edge0_: f32, edge1_: f32, x: f32) -> f32 {
    let _e5 = ((x - edge0_) / (edge1_ - edge0_));
    let _e9 = select(_e5, 0f, (_e5 < 0f));
    let _e13 = select(_e9, 1f, (_e9 > 1f));
    return ((_e13 * _e13) * (3f - (_e13 * 2f)));
}

fn _RNvCs_14ornis_gpu_wave4wave(x_1: f32, phase: f32) -> f32 {
    let _e5 = ((x_1 + 1f) * 0.5f);
    let _e9 = select(_e5, 0f, (_e5 < 0f));
    let _e13 = select(_e9, 1f, (_e9 > 1f));
    return (phase + (((_e13 * _e13) * (3f - (_e13 * 2f))) * 0.5f));
}

fn _RNvNtNtCs_4libm4math8copysign9copysignf(x_2: f32, y: f32) -> f32 {
    return bitcast<f32>(((bitcast<u32>(x_2) & ~(2147483648u)) | (bitcast<u32>(y) & 2147483648u)));
}

@compute @workgroup_size(64, 1, 1) 
fn cs_main(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var ix_u002e_sroa_u002e_0_u002e_0_: u32;
    var k_u002e_sroa_u002e_0_u002e_0_: u32;
    var total_u002e_sroa_u002e_0_u002e_06_: f32;
    var sroa_u002e_0_u002e_05_: u32;
    var niter: u32;
    var total_u002e_sroa_u002e_0_u002e_06_u002e_epil: f32;
    var sroa_u002e_0_u002e_05_u002e_epil: u32;
    var epil_u002e_iter: u32;
    var total_u002e_sroa_u002e_0_u002e_06_u002e_epil_u002e_init: f32;
    var sroa_u002e_0_u002e_05_u002e_epil_u002e_init: u32;
    var out_u002e_10_: f32;
    var out_u002e_8_: f32;
    var out_u002e_9_: u32;
    var fmod_u002e_shift: u32;
    var fmod_u002e_remainder: u32;
    var fmod_u002e_divisor: u32;

    if (global_invocation_id.x < (arrayLength((&storage_0_1_)) >> 2u)) {
    } else {
        return;
    }
    let _e8 = (global_invocation_id.x << 2u);
    let _e11 = storage_0_1_[_e8];
    let _e16 = storage_0_1_[(_e8 | 1u)];
    let _e21 = storage_0_1_[(_e8 | 2u)];
    let _e26 = storage_0_1_[(_e8 | 3u)];
    let _e29 = uniform_struct_0_0_.f1_;
    let _e32 = uniform_struct_0_0_.f2_;
    let _e33 = _RNvCs_14ornis_gpu_wave4wave(_e11, _e26);
    let _e38 = _RNvCs_14ornis_gpu_wave10smoothstep((_e16 + -1f), (_e16 + 1f), _e21);
    let _e40 = (_e33 * 4f);
    let _e46 = _RNvNtNtCs_4libm4math8copysign9copysignf(_e38, (_e21 + -0.25f));
    let _e47 = abs(_e21);
    if (_e32 == 0u) {
        total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
    } else {
        let _e53 = (_e32 & 3u);
        if (_e32 < 4u) {
            total_u002e_sroa_u002e_0_u002e_06_u002e_epil_u002e_init = 0f;
            sroa_u002e_0_u002e_05_u002e_epil_u002e_init = 0u;
            let _e61 = total_u002e_sroa_u002e_0_u002e_06_u002e_epil_u002e_init;
            let _e63 = sroa_u002e_0_u002e_05_u002e_epil_u002e_init;
            total_u002e_sroa_u002e_0_u002e_06_u002e_epil = _e61;
            sroa_u002e_0_u002e_05_u002e_epil = _e63;
            epil_u002e_iter = 0u;
            loop {
                let _e71 = total_u002e_sroa_u002e_0_u002e_06_u002e_epil;
                let _e73 = sroa_u002e_0_u002e_05_u002e_epil;
                let _e75 = epil_u002e_iter;
                let _e78 = (_e71 + (_e29 * f32(_e73)));
                out_u002e_10_ = _e78;
                let _e83 = (_e75 + 1u);
                if (_e83 == _e53) {
                    total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e78;
                    break;
                } else {
                    total_u002e_sroa_u002e_0_u002e_06_u002e_epil = _e78;
                    sroa_u002e_0_u002e_05_u002e_epil = (_e73 + 1u);
                    epil_u002e_iter = _e83;
                    continue;
                }
            }
        } else {
            total_u002e_sroa_u002e_0_u002e_06_ = 0f;
            sroa_u002e_0_u002e_05_ = 0u;
            niter = 0u;
            loop {
                let _e100 = total_u002e_sroa_u002e_0_u002e_06_;
                let _e102 = sroa_u002e_0_u002e_05_;
                let _e104 = niter;
                let _e122 = ((((_e100 + (_e29 * f32(_e102))) + (_e29 * f32((_e102 | 1u)))) + (_e29 * f32((_e102 | 2u)))) + (_e29 * f32((_e102 | 3u))));
                out_u002e_8_ = _e122;
                let _e125 = (_e102 + 4u);
                out_u002e_9_ = _e125;
                let _e128 = (_e104 + 4u);
                if (_e128 == (_e32 & 4294967292u)) {
                    break;
                } else {
                    total_u002e_sroa_u002e_0_u002e_06_ = _e122;
                    sroa_u002e_0_u002e_05_ = _e125;
                    niter = _e128;
                    continue;
                }
            }
            let _e134 = out_u002e_8_;
            let _e136 = out_u002e_9_;
            if (_e53 == 0u) {
                total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e134;
            } else {
                total_u002e_sroa_u002e_0_u002e_06_u002e_epil_u002e_init = _e134;
                sroa_u002e_0_u002e_05_u002e_epil_u002e_init = _e136;
                let _e145 = total_u002e_sroa_u002e_0_u002e_06_u002e_epil_u002e_init;
                let _e147 = sroa_u002e_0_u002e_05_u002e_epil_u002e_init;
                total_u002e_sroa_u002e_0_u002e_06_u002e_epil = _e145;
                sroa_u002e_0_u002e_05_u002e_epil = _e147;
                epil_u002e_iter = 0u;
                loop {
                    let _e155 = total_u002e_sroa_u002e_0_u002e_06_u002e_epil;
                    let _e157 = sroa_u002e_0_u002e_05_u002e_epil;
                    let _e159 = epil_u002e_iter;
                    let _e162 = (_e155 + (_e29 * f32(_e157)));
                    out_u002e_10_ = _e162;
                    let _e167 = (_e159 + 1u);
                    if (_e167 == _e53) {
                        total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e162;
                        break;
                    } else {
                        total_u002e_sroa_u002e_0_u002e_06_u002e_epil = _e162;
                        sroa_u002e_0_u002e_05_u002e_epil = (_e157 + 1u);
                        epil_u002e_iter = _e167;
                        continue;
                    }
                }
            }
        }
    }
    let _e174 = total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e176 = (_e33 * 0.5f);
    let _e183 = (_e47 + 2f);
    let _e185 = bitcast<u32>(_e183);
    if (bitcast<i32>(_e185) > bitcast<i32>(8388607u)) {
        if (_e185 > 2139095039u) {
            _0_u002e_sroa_u002e_0_u002e_0_ = _e183;
        } else {
            if (_e185 == 1065353216u) {
                _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            } else {
                ix_u002e_sroa_u002e_0_u002e_0_ = _e185;
                k_u002e_sroa_u002e_0_u002e_0_ = 4294967169u;
                let _e205 = ix_u002e_sroa_u002e_0_u002e_0_;
                let _e207 = k_u002e_sroa_u002e_0_u002e_0_;
                let _e209 = (_e205 + 4913933u);
                let _e219 = (bitcast<f32>(((_e209 & 8388607u) + 1060439283u)) + -1f);
                let _e222 = (_e219 / (_e219 + 2f));
                let _e223 = (_e222 * _e222);
                let _e224 = (_e223 * _e223);
                let _e238 = (_e219 * (_e219 * 0.5f));
                let _e240 = f32(bitcast<i32>(((_e209 >> 23u) + _e207)));
                _0_u002e_sroa_u002e_0_u002e_0_ = ((_e240 * 0.6931381f) + (_e219 + (((_e240 * 0.000009058001f) + (_e222 * (_e238 + ((_e223 * ((_e224 * 0.28498787f) + 0.6666666f)) + (_e224 * ((_e224 * 0.24279079f) + 0.40000972f)))))) - _e238)));
            }
        }
    } else {
        if (_e183 == 0f) {
            _0_u002e_sroa_u002e_0_u002e_0_ = (-1f / (_e183 * _e183));
        } else {
            if (bitcast<i32>(_e185) > bitcast<i32>(4294967295u)) {
                ix_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>((_e183 * 33554432f));
                k_u002e_sroa_u002e_0_u002e_0_ = 4294967144u;
                let _e265 = ix_u002e_sroa_u002e_0_u002e_0_;
                let _e267 = k_u002e_sroa_u002e_0_u002e_0_;
                let _e269 = (_e265 + 4913933u);
                let _e279 = (bitcast<f32>(((_e269 & 8388607u) + 1060439283u)) + -1f);
                let _e282 = (_e279 / (_e279 + 2f));
                let _e283 = (_e282 * _e282);
                let _e284 = (_e283 * _e283);
                let _e298 = (_e279 * (_e279 * 0.5f));
                let _e300 = f32(bitcast<i32>(((_e269 >> 23u) + _e267)));
                _0_u002e_sroa_u002e_0_u002e_0_ = ((_e300 * 0.6931381f) + (_e279 + (((_e300 * 0.000009058001f) + (_e282 * (_e298 + ((_e283 * ((_e284 * 0.28498787f) + 0.6666666f)) + (_e284 * ((_e284 * 0.24279079f) + 0.40000972f)))))) - _e298)));
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = ((_e183 - _e183) / 0f);
            }
        }
    }
    let _e317 = _0_u002e_sroa_u002e_0_u002e_0_;
    let _e318 = sqrt(_e183);
    let _e321 = -(_e183);
    let _e322 = f32(_e32);
    let _e324 = (_e322 == floor(_e322));
    let _e331 = pow(abs(_e321), _e322);
    let _e333 = (_e321 < 0f);
    let _e353 = (_e40 + 1f);
    let _e357 = bitcast<u32>(_e353);
    let _e360 = (_e357 & 2147483647u);
    let _e361 = (bitcast<u32>(2f) & 2147483647u);
    let _e368 = (_e360 & 2139095040u);
    let _e369 = (_e361 & 2139095040u);
    let _e370 = (_e368 >= 8388608u);
    let _e371 = (_e369 >= 8388608u);
    let _e377 = select(_e361, ((_e361 & 8388607u) | 8388608u), _e371);
    let _e383 = ((_e369 >> 23u) - select(0u, 1u, _e371));
    let _e387 = (_e361 == 2139095040u);
    let _e393 = (((_e360 >= 2139095040u) || ((_e361 >= 2139095040u) && !(_e387))) || (_e361 == 0u));
    let _e395 = (_e387 || (_e360 < _e361));
    fmod_u002e_shift = select((((_e368 >> 23u) - select(0u, 1u, _e370)) - _e383), 0u, (_e393 || _e395));
    fmod_u002e_remainder = (select(_e360, ((_e360 & 8388607u) | 8388608u), _e370) % _e377);
    fmod_u002e_divisor = _e377;
    loop {
        let _e405 = fmod_u002e_shift;
        if (_e405 == 0u) {
            break;
        } else {
            let _e409 = min(_e405, 7u);
            let _e411 = fmod_u002e_remainder;
            let _e413 = fmod_u002e_divisor;
            fmod_u002e_remainder = ((_e411 << _e409) % _e413);
            fmod_u002e_shift = (_e405 - _e409);
        }
    }
    let _e422 = fmod_u002e_remainder;
    storage_0_2_[global_invocation_id.x] = (((((((exp(_e26) + (((_e47 + (floor((_e40 + 0.5f)) + _e46)) + _e174) + ((sin(_e176) + cos(_e176)) + tan(_e176)))) + _e317) + _e318) + pow(_e318, 0.5f)) + select(select(select(_e331, select(_e331, -(_e331), (fract((abs(_e322) * 0.5f)) == 0.5f)), (_e333 && _e324)), bitcast<f32>(2143289344u), (_e333 && !(_e324))), bitcast<f32>(2139095040u), ((_e321 == 0f) && (_e322 < 0f)))) + atan2(_e16, (_e11 + 3f))) + select(select(bitcast<f32>((bitcast<u32>((f32(_e422) * bitcast<f32>(select(((_e383 - 22u) << 23u), (1u << _e383), (_e383 < 23u))))) | (_e357 & 2147483648u))), _e353, _e395), bitcast<f32>(2143289344u), _e393));
    return;
}
