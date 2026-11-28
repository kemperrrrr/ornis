struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: f32,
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
    let _e30 = _RNvCs2XXy5W5bNz9_14ornis_gpu_wave4wave(_e11, _e26);
    let _e35 = _RNvCs2XXy5W5bNz9_14ornis_gpu_wave10smoothstep((_e16 + -1f), (_e16 + 1f), _e21);
    let _e40 = _RNvNtNtCs2xIMOK3TZhz_4libm4math5floor6floorf(((_e30 * 4f) + 0.5f));
    let _e43 = _RNvNtNtCs2xIMOK3TZhz_4libm4math8copysign9copysignf(_e35, (_e21 + -0.25f));
    storage_0_2_[global_invocation_id.x] = (((_e29 * 2f) + (_e29 + ((_e29 * 0f) + 0f))) + (abs(_e21) + (_e40 + _e43)));
    return;
}
