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

fn _RNvCs2XXy5W5bNz9_14ornis_gpu_wave10smoothstep(edge0_: f32, edge1_: f32, x: f32) -> f32 {
    let _e5 = ((x - edge0_) / (edge1_ - edge0_));
    let _e9 = select(_e5, 0f, (_e5 < 0f));
    let _e13 = select(_e9, 1f, (_e9 > 1f));
    return ((_e13 * _e13) * (3f - (_e13 * 2f)));
}

fn _RNvCs2XXy5W5bNz9_14ornis_gpu_wave4wave(x_1: f32, phase: f32) -> f32 {
    let _e5 = ((x_1 + 1f) * 0.5f);
    let _e9 = select(_e5, 0f, (_e5 < 0f));
    let _e13 = select(_e9, 1f, (_e9 > 1f));
    return (phase + (((_e13 * _e13) * (3f - (_e13 * 2f))) * 0.5f));
}

fn _RNvNtNtCs2xIMOK3TZhz_4libm4math5floor6floorf(x_2: f32) -> f32 {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e1 = bitcast<u32>(x_2);
    let _e5 = ((_e1 >> 23u) & 255u);
    let _e7 = (_e5 + 4294967169u);
    if (_e5 > 149u) {
        _0_u002e_sroa_u002e_0_u002e_0_ = x_2;
        let _e12 = _0_u002e_sroa_u002e_0_u002e_0_;
        return _e12;
    }
    if (_e5 > 126u) {
        let _e16 = (8388607u >> _e7);
        if ((_e16 & _e1) == 0u) {
            _0_u002e_sroa_u002e_0_u002e_0_ = x_2;
            let _e22 = _0_u002e_sroa_u002e_0_u002e_0_;
            return _e22;
        }
        _0_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(((select(0u, _e16, (bitcast<i32>(_e1) < bitcast<i32>(0u))) + _e1) & bitcast<u32>((bitcast<i32>(4286578688u) >> _e7))));
    } else {
        if (bitcast<i32>(_e1) > bitcast<i32>(4294967295u)) {
            _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            let _e44 = _0_u002e_sroa_u002e_0_u002e_0_;
            return _e44;
        }
        _0_u002e_sroa_u002e_0_u002e_0_ = select(-1f, x_2, (x_2 == 0f));
    }
    let _e51 = _0_u002e_sroa_u002e_0_u002e_0_;
    return _e51;
}

fn _RNvNtNtCs2xIMOK3TZhz_4libm4math8copysign9copysignf(x_3: f32, y: f32) -> f32 {
    return bitcast<f32>(((bitcast<u32>(x_3) & ~(2147483648u)) | (bitcast<u32>(y) & 2147483648u)));
}

@compute @workgroup_size(64, 1, 1) 
fn cs_main(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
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
    let _e33 = _RNvCs2XXy5W5bNz9_14ornis_gpu_wave4wave(_e11, _e26);
    let _e38 = _RNvCs2XXy5W5bNz9_14ornis_gpu_wave10smoothstep((_e16 + -1f), (_e16 + 1f), _e21);
    let _e43 = _RNvNtNtCs2xIMOK3TZhz_4libm4math5floor6floorf(((_e33 * 4f) + 0.5f));
    let _e46 = _RNvNtNtCs2xIMOK3TZhz_4libm4math8copysign9copysignf(_e38, (_e21 + -0.25f));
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
    storage_0_2_[global_invocation_id.x] = ((abs(_e21) + (_e43 + _e46)) + _e174);
    return;
}
