struct FloatPair {
    x: f32,
    y: f32,
}

struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: f32,
    f2_: u32,
}

@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;
var<private> opaque_zero: u32 = 0u;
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

fn _RNvCs_29ornis_gpu_shaders_cross_crate10split_pair(z: f32) -> FloatPair {
    var _0_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _0_u002e_sroa_u002e_6_u002e_0_: f32;

    let _e1 = bitcast<u32>(z);
    let _e5 = ((_e1 >> 23u) & 255u);
    let _e7 = (_e5 + 4294967169u);
    if (_e5 > 149u) {
        if (((_e1 & 8388607u) == 0u) | (_e7 != 128u)) {
        } else {
            _0_u002e_sroa_u002e_6_u002e_0_ = z;
            _0_u002e_sroa_u002e_0_u002e_0_1 = z;
            let _e20 = _0_u002e_sroa_u002e_6_u002e_0_;
            let _e22 = _0_u002e_sroa_u002e_0_u002e_0_1;
            return FloatPair(FloatPair(_e22, 0f).x, _e20);
        }
        _0_u002e_sroa_u002e_6_u002e_0_ = z;
        _0_u002e_sroa_u002e_0_u002e_0_1 = bitcast<f32>((_e1 & 2147483648u));
    } else {
        if (_e5 < 127u) {
            _0_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>((_e1 & 2147483648u));
            _0_u002e_sroa_u002e_0_u002e_0_1 = z;
        } else {
            if (((8388607u >> _e7) & _e1) == 0u) {
                _0_u002e_sroa_u002e_6_u002e_0_ = z;
                _0_u002e_sroa_u002e_0_u002e_0_1 = bitcast<f32>((_e1 & 2147483648u));
            } else {
                let _e54 = bitcast<f32>((bitcast<u32>((bitcast<i32>(4286578688u) >> _e7)) & _e1));
                _0_u002e_sroa_u002e_6_u002e_0_ = _e54;
                _0_u002e_sroa_u002e_0_u002e_0_1 = (z - _e54);
            }
        }
    }
    let _e59 = _0_u002e_sroa_u002e_6_u002e_0_;
    let _e61 = _0_u002e_sroa_u002e_0_u002e_0_1;
    return FloatPair(FloatPair(_e61, 0f).x, _e59);
}

fn _RNvNtNtCs_4libm4math8copysign9copysignf(x_2: f32, y: f32) -> f32 {
    return bitcast<f32>(((bitcast<u32>(x_2) & ~(2147483648u)) | (bitcast<u32>(y) & 2147483648u)));
}

@compute @workgroup_size(64, 1, 1)
fn cs_main(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var epil_u002e_iter: u32;
    var fmod_u002e_divisor: u32;
    var fmod_u002e_remainder: u32;
    var fmod_u002e_shift: u32;
    var ix_u002e_sroa_u002e_0_u002e_0_: u32;
    var k_u002e_sroa_u002e_0_u002e_0_: u32;
    var niter: u32;
    var out_u002e_10_: f32;
    var out_u002e_8_: f32;
    var out_u002e_9_: u32;
    var sroa_u002e_0_u002e_05_: u32;
    var sroa_u002e_0_u002e_05_u002e_epil: u32;
    var sroa_u002e_0_u002e_05_u002e_epil_u002e_init: u32;
    var total_u002e_sroa_u002e_0_u002e_06_: f32;
    var total_u002e_sroa_u002e_0_u002e_06_u002e_epil: f32;
    var total_u002e_sroa_u002e_0_u002e_06_u002e_epil_u002e_init: f32;
    var total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;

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
    let _e47 = _RNvCs_29ornis_gpu_shaders_cross_crate10split_pair(_e21);
    let _e52 = ((_e47.y * 2f) - _e47.x);
    if (_e32 == 0u) {
        total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
    } else {
        let _e58 = (_e32 & 3u);
        if (_e32 < 4u) {
            total_u002e_sroa_u002e_0_u002e_06_u002e_epil_u002e_init = 0f;
            sroa_u002e_0_u002e_05_u002e_epil_u002e_init = 0u;
            let _e66 = total_u002e_sroa_u002e_0_u002e_06_u002e_epil_u002e_init;
            let _e68 = sroa_u002e_0_u002e_05_u002e_epil_u002e_init;
            total_u002e_sroa_u002e_0_u002e_06_u002e_epil = _e66;
            sroa_u002e_0_u002e_05_u002e_epil = _e68;
            epil_u002e_iter = 0u;
            loop {
                let _e76 = total_u002e_sroa_u002e_0_u002e_06_u002e_epil;
                let _e78 = sroa_u002e_0_u002e_05_u002e_epil;
                let _e80 = epil_u002e_iter;
                let _e83 = (_e76 + (_e29 * f32(_e78)));
                out_u002e_10_ = _e83;
                let _e88 = (_e80 + 1u);
                if (_e88 == _e58) {
                    total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e83;
                    break;
                } else {
                    total_u002e_sroa_u002e_0_u002e_06_u002e_epil = _e83;
                    sroa_u002e_0_u002e_05_u002e_epil = (_e78 + 1u);
                    epil_u002e_iter = _e88;
                    continue;
                }
            }
        } else {
            total_u002e_sroa_u002e_0_u002e_06_ = 0f;
            sroa_u002e_0_u002e_05_ = 0u;
            niter = 0u;
            loop {
                let _e105 = total_u002e_sroa_u002e_0_u002e_06_;
                let _e107 = sroa_u002e_0_u002e_05_;
                let _e109 = niter;
                let _e127 = ((((_e105 + (_e29 * f32(_e107))) + (_e29 * f32((_e107 | 1u)))) + (_e29 * f32((_e107 | 2u)))) + (_e29 * f32((_e107 | 3u))));
                out_u002e_8_ = _e127;
                let _e130 = (_e107 + 4u);
                out_u002e_9_ = _e130;
                let _e133 = (_e109 + 4u);
                if (_e133 == (_e32 & 4294967292u)) {
                    break;
                } else {
                    total_u002e_sroa_u002e_0_u002e_06_ = _e127;
                    sroa_u002e_0_u002e_05_ = _e130;
                    niter = _e133;
                    continue;
                }
            }
            let _e139 = out_u002e_8_;
            let _e141 = out_u002e_9_;
            if (_e58 == 0u) {
                total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e139;
            } else {
                total_u002e_sroa_u002e_0_u002e_06_u002e_epil_u002e_init = _e139;
                sroa_u002e_0_u002e_05_u002e_epil_u002e_init = _e141;
                let _e150 = total_u002e_sroa_u002e_0_u002e_06_u002e_epil_u002e_init;
                let _e152 = sroa_u002e_0_u002e_05_u002e_epil_u002e_init;
                total_u002e_sroa_u002e_0_u002e_06_u002e_epil = _e150;
                sroa_u002e_0_u002e_05_u002e_epil = _e152;
                epil_u002e_iter = 0u;
                loop {
                    let _e160 = total_u002e_sroa_u002e_0_u002e_06_u002e_epil;
                    let _e162 = sroa_u002e_0_u002e_05_u002e_epil;
                    let _e164 = epil_u002e_iter;
                    let _e167 = (_e160 + (_e29 * f32(_e162)));
                    out_u002e_10_ = _e167;
                    let _e172 = (_e164 + 1u);
                    if (_e172 == _e58) {
                        total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e167;
                        break;
                    } else {
                        total_u002e_sroa_u002e_0_u002e_06_u002e_epil = _e167;
                        sroa_u002e_0_u002e_05_u002e_epil = (_e162 + 1u);
                        epil_u002e_iter = _e172;
                        continue;
                    }
                }
            }
        }
    }
    let _e179 = total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e181 = (_e33 * 0.5f);
    let _e188 = (_e52 + 2f);
    let _e190 = bitcast<u32>(_e188);
    if (bitcast<i32>(_e190) > bitcast<i32>(8388607u)) {
        if (_e190 > 2139095039u) {
            _0_u002e_sroa_u002e_0_u002e_0_ = _e188;
        } else {
            if (_e190 == 1065353216u) {
                _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            } else {
                ix_u002e_sroa_u002e_0_u002e_0_ = _e190;
                k_u002e_sroa_u002e_0_u002e_0_ = 4294967169u;
                let _e210 = ix_u002e_sroa_u002e_0_u002e_0_;
                let _e212 = k_u002e_sroa_u002e_0_u002e_0_;
                let _e214 = (_e210 + 4913933u);
                let _e224 = (bitcast<f32>(((_e214 & 8388607u) + 1060439283u)) + -1f);
                let _e227 = (_e224 / (_e224 + 2f));
                let _e228 = (_e227 * _e227);
                let _e229 = (_e228 * _e228);
                let _e243 = (_e224 * (_e224 * 0.5f));
                let _e245 = f32(bitcast<i32>(((_e214 >> 23u) + _e212)));
                _0_u002e_sroa_u002e_0_u002e_0_ = ((_e245 * 0.6931381f) + (_e224 + (((_e245 * 0.000009058001f) + (_e227 * (_e243 + ((_e228 * ((_e229 * 0.28498787f) + 0.6666666f)) + (_e229 * ((_e229 * 0.24279079f) + 0.40000972f)))))) - _e243)));
            }
        }
    } else {
        if (_e188 == 0f) {
            _0_u002e_sroa_u002e_0_u002e_0_ = (-1f / (_e188 * _e188));
        } else {
            if (bitcast<i32>(_e190) > bitcast<i32>(4294967295u)) {
                ix_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>((_e188 * 33554432f));
                k_u002e_sroa_u002e_0_u002e_0_ = 4294967144u;
                let _e270 = ix_u002e_sroa_u002e_0_u002e_0_;
                let _e272 = k_u002e_sroa_u002e_0_u002e_0_;
                let _e274 = (_e270 + 4913933u);
                let _e284 = (bitcast<f32>(((_e274 & 8388607u) + 1060439283u)) + -1f);
                let _e287 = (_e284 / (_e284 + 2f));
                let _e288 = (_e287 * _e287);
                let _e289 = (_e288 * _e288);
                let _e303 = (_e284 * (_e284 * 0.5f));
                let _e305 = f32(bitcast<i32>(((_e274 >> 23u) + _e272)));
                _0_u002e_sroa_u002e_0_u002e_0_ = ((_e305 * 0.6931381f) + (_e284 + (((_e305 * 0.000009058001f) + (_e287 * (_e303 + ((_e288 * ((_e289 * 0.28498787f) + 0.6666666f)) + (_e289 * ((_e289 * 0.24279079f) + 0.40000972f)))))) - _e303)));
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = ((_e188 - _e188) / 0f);
            }
        }
    }
    let _e322 = _0_u002e_sroa_u002e_0_u002e_0_;
    let _e323 = sqrt(_e188);
    let _e326 = -(_e188);
    let _e327 = f32(_e32);
    let _e329 = (_e327 == floor(_e327));
    let _e336 = pow(abs(_e326), _e327);
    let _e338 = (_e326 < 0f);
    let _e345 = opaque_zero;
    let _e355 = opaque_zero;
    let _e364 = (_e40 + 1f);
    let _e368 = bitcast<u32>(_e364);
    let _e371 = (_e368 & 2147483647u);
    let _e372 = (bitcast<u32>(2f) & 2147483647u);
    let _e379 = (_e371 & 2139095040u);
    let _e380 = (_e372 & 2139095040u);
    let _e381 = (_e379 >= 8388608u);
    let _e382 = (_e380 >= 8388608u);
    let _e388 = select(_e372, ((_e372 & 8388607u) | 8388608u), _e382);
    let _e394 = ((_e380 >> 23u) - select(0u, 1u, _e382));
    let _e398 = (_e372 == 2139095040u);
    let _e404 = (((_e371 >= 2139095040u) || ((_e372 >= 2139095040u) && !(_e398))) || (_e372 == 0u));
    let _e406 = (_e398 || (_e371 < _e372));
    fmod_u002e_shift = select((((_e379 >> 23u) - select(0u, 1u, _e381)) - _e394), 0u, (_e404 || _e406));
    fmod_u002e_remainder = (select(_e371, ((_e371 & 8388607u) | 8388608u), _e381) % _e388);
    fmod_u002e_divisor = _e388;
    loop {
        let _e416 = fmod_u002e_shift;
        if (_e416 == 0u) {
            break;
        } else {
            let _e420 = min(_e416, 7u);
            let _e422 = fmod_u002e_remainder;
            let _e424 = fmod_u002e_divisor;
            fmod_u002e_remainder = ((_e422 << _e420) % _e424);
            fmod_u002e_shift = (_e416 - _e420);
        }
    }
    let _e433 = fmod_u002e_remainder;
    let _e448 = opaque_zero;
    storage_0_2_[global_invocation_id.x] = (((((((exp(_e26) + ((((floor((_e40 + 0.5f)) + _e46) + _e52) + _e179) + ((sin(_e181) + cos(_e181)) + tan(_e181)))) + _e322) + _e323) + pow(_e323, 0.5f)) + select(select(select(_e336, select(_e336, -(_e336), (fract((abs(_e327) * 0.5f)) == 0.5f)), (_e338 && _e329)), bitcast<f32>((_e345 ^ 2143289344u)), (_e338 && !(_e329))), bitcast<f32>((_e355 ^ 2139095040u)), ((_e326 == 0f) && (_e327 < 0f)))) + atan2(_e16, (_e11 + 3f))) + select(select(bitcast<f32>((bitcast<u32>((f32(_e433) * bitcast<f32>(select(((_e394 - 22u) << 23u), (1u << _e394), (_e394 < 23u))))) | (_e368 & 2147483648u))), _e364, _e406), bitcast<f32>((_e448 ^ 2143289344u)), _e404));
    return;
}
