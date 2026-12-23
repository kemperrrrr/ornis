struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: vec4<f32>,
    f5_: vec4<f32>,
    f6_: vec4<f32>,
    f7_: vec4<f32>,
    f8_: vec4<f32>,
    f9_: vec4<f32>,
    f10_: vec4<f32>,
    f11_: vec4<f32>,
    f12_: vec4<f32>,
    f13_: vec4<f32>,
    f14_: vec4<f32>,
    f15_: vec4<f32>,
    f16_: vec4<f32>,
    f17_: vec4<f32>,
    f18_: vec4<f32>,
    f19_: vec4<f32>,
    f20_: vec4<f32>,
    f21_: vec4<f32>,
    f22_: vec4<f32>,
    f23_: vec4<f32>,
    f24_: vec4<f32>,
    f25_: vec4<f32>,
    f26_: vec4<f32>,
    f27_: vec4<f32>,
    f28_: vec4<f32>,
    f29_: vec4<f32>,
    f30_: vec4<f32>,
    f31_: vec4<f32>,
    f32_: vec4<f32>,
    f33_: vec4<f32>,
    f34_: vec4<f32>,
    f35_: vec4<f32>,
    f36_: vec4<f32>,
    f37_: vec4<f32>,
    f38_: vec4<f32>,
    f39_: vec4<f32>,
}

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) o0_: vec2<f32>,
    @location(1) o1_: vec4<f32>,
    @location(2) o2_: vec4<f32>,
}

@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(3)
var<storage, read_write> atomic_storage_0_3_: array<atomic<u32>>;
@group(0) @binding(4)
var<storage, read_write> storage_0_4_: array<u32>;
@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<f32>;
var<private> opaque_zero: u32 = 0u;
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(6)
var tex_0_6_: texture_depth_multisampled_2d;
@group(0) @binding(7)
var tex_0_7_: texture_2d<f32>;
@group(0) @binding(8)
var sampler_0_8_: sampler;
@group(0) @binding(5)
var<storage> storage_0_5_: array<f32>;

@compute @workgroup_size(1, 1, 1)
fn cs_main_args(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var window_u002e_sroa_u002e_0_u002e_055_: u32;

    let _e9 = uniform_struct_0_0_.f1_.y;
    let _e22 = atomicAdd((&atomic_storage_0_3_[u32(_e9)]), 0u);
    let _e26 = uniform_struct_0_0_.f1_.x;
    let _e39 = u32(_e26);
    let _e47 = uniform_struct_0_0_.f27_.y;
    let _e60 = select(_e39, min((_e22 + bitcast<u32>(_e47)), _e39), (_e22 < _e39));
    let _e68 = uniform_struct_0_0_.f1_.y;
    let _e81 = atomicAdd((&atomic_storage_0_3_[u32(_e68)]), (_e60 - _e22));
    let _e89 = uniform_struct_0_0_.f7_.y;
    let _e98 = bitcast<u32>(_e89);
    storage_0_4_[0u] = 4u;
    storage_0_4_[1u] = _e60;
    storage_0_4_[2u] = 0u;
    storage_0_4_[3u] = 0u;
    storage_0_4_[4u] = _e98;
    storage_0_4_[5u] = _e60;
    storage_0_4_[6u] = 0u;
    storage_0_4_[7u] = 0u;
    storage_0_4_[8u] = 0u;
    let _e135 = uniform_struct_0_0_.f30_.x;
    let _e148 = bitcast<u32>(_e135);
    if (_e148 == 0u) {
        return;
    } else {
        let _e151 = (_e60 / _e148);
        let _e159 = (_e151 + select(0u, 1u, ((_e60 - (_e151 * _e148)) != 0u)));
        window_u002e_sroa_u002e_0_u002e_055_ = 0u;
        loop {
            let _e163 = window_u002e_sroa_u002e_0_u002e_055_;
            let _e164 = (_e163 * _e159);
            let _e169 = select(0u, min((_e60 - _e164), _e159), (_e164 < _e60));
            let _e171 = (_e163 * 9u);
            storage_0_4_[_e171] = 4u;
            storage_0_4_[(_e171 + 1u)] = _e169;
            storage_0_4_[(_e171 + 2u)] = 0u;
            storage_0_4_[(_e171 + 3u)] = _e164;
            storage_0_4_[(_e171 + 4u)] = _e98;
            storage_0_4_[(_e171 + 5u)] = _e169;
            storage_0_4_[(_e171 + 6u)] = 0u;
            storage_0_4_[(_e171 + 7u)] = 0u;
            storage_0_4_[(_e171 + 8u)] = _e164;
            let _e211 = (_e163 + 1u);
            if (_e211 == _e148) {
                break;
            } else {
                window_u002e_sroa_u002e_0_u002e_055_ = _e211;
                continue;
            }
        }
        return;
    }
}

@compute @workgroup_size(1, 1, 1)
fn cs_main_clear(@builtin(global_invocation_id) global_invocation_id_1: vec3<u32>) {
    let _e9 = uniform_struct_0_0_.f1_.y;
    let _e18 = u32(_e9);
    let _e22 = atomicAdd((&atomic_storage_0_3_[_e18]), 0u);
    let _e27 = atomicAdd((&atomic_storage_0_3_[_e18]), (0u - _e22));
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_pad(@builtin(global_invocation_id) global_invocation_id_2: vec3<u32>) {
    let _e9 = uniform_struct_0_0_.f1_.y;
    let _e22 = atomicAdd((&atomic_storage_0_3_[u32(_e9)]), 0u);
    let _e26 = uniform_struct_0_0_.f1_.x;
    let _e39 = u32(_e26);
    let _e41 = (min(_e22, _e39) + global_invocation_id_2.x);
    if (_e41 < _e39) {
    } else {
        return;
    }
    let _e44 = (_e41 * 55u);
    storage_0_2_[_e44] = 0f;
    storage_0_2_[(_e44 + 1u)] = 0f;
    storage_0_2_[(_e44 + 2u)] = 0f;
    storage_0_2_[(_e44 + 3u)] = 0f;
    storage_0_2_[(_e44 + 4u)] = 0f;
    storage_0_2_[(_e44 + 5u)] = 0f;
    storage_0_2_[(_e44 + 6u)] = 0f;
    storage_0_2_[(_e44 + 7u)] = 0f;
    storage_0_2_[(_e44 + 8u)] = 0f;
    storage_0_2_[(_e44 + 9u)] = 0f;
    storage_0_2_[(_e44 + 10u)] = 0f;
    storage_0_2_[(_e44 + 11u)] = 0f;
    storage_0_2_[(_e44 + 12u)] = 0f;
    storage_0_2_[(_e44 + 13u)] = 0f;
    storage_0_2_[(_e44 + 14u)] = 0f;
    storage_0_2_[(_e44 + 15u)] = 0f;
    storage_0_2_[(_e44 + 16u)] = 0f;
    storage_0_2_[(_e44 + 17u)] = 0f;
    let _e136 = opaque_zero;
    storage_0_2_[(_e44 + 18u)] = bitcast<f32>((_e136 ^ 4294967295u));
    storage_0_2_[(_e44 + 19u)] = 1e30f;
    storage_0_2_[(_e44 + 20u)] = 0f;
    storage_0_2_[(_e44 + 21u)] = 0f;
    storage_0_2_[(_e44 + 22u)] = 0f;
    storage_0_2_[(_e44 + 23u)] = 0f;
    storage_0_2_[(_e44 + 24u)] = 0f;
    storage_0_2_[(_e44 + 25u)] = 0f;
    storage_0_2_[(_e44 + 26u)] = 1f;
    storage_0_2_[(_e44 + 27u)] = 0f;
    storage_0_2_[(_e44 + 28u)] = 1f;
    storage_0_2_[(_e44 + 29u)] = 1f;
    storage_0_2_[(_e44 + 30u)] = 0f;
    storage_0_2_[(_e44 + 31u)] = 0f;
    storage_0_2_[(_e44 + 32u)] = 0f;
    storage_0_2_[(_e44 + 33u)] = 0f;
    storage_0_2_[(_e44 + 34u)] = 0f;
    storage_0_2_[(_e44 + 35u)] = 0f;
    storage_0_2_[(_e44 + 36u)] = 0f;
    storage_0_2_[(_e44 + 37u)] = 0f;
    storage_0_2_[(_e44 + 38u)] = 0f;
    storage_0_2_[(_e44 + 39u)] = 0f;
    storage_0_2_[(_e44 + 40u)] = 0f;
    storage_0_2_[(_e44 + 41u)] = 0f;
    storage_0_2_[(_e44 + 42u)] = 0f;
    storage_0_2_[(_e44 + 43u)] = 0f;
    storage_0_2_[(_e44 + 44u)] = 0f;
    storage_0_2_[(_e44 + 45u)] = 0f;
    storage_0_2_[(_e44 + 46u)] = 0f;
    storage_0_2_[(_e44 + 47u)] = 0f;
    storage_0_2_[(_e44 + 48u)] = 0f;
    storage_0_2_[(_e44 + 49u)] = 0f;
    storage_0_2_[(_e44 + 50u)] = 0f;
    storage_0_2_[(_e44 + 51u)] = 0f;
    storage_0_2_[(_e44 + 52u)] = 0f;
    storage_0_2_[(_e44 + 53u)] = 0f;
    storage_0_2_[(_e44 + 54u)] = 0f;
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_simulate(@builtin(global_invocation_id) global_invocation_id_3: vec3<u32>) {
    var _0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_1: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_2: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_3: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_4: u32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_48_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_48_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_48_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_10_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_7_u002e_0_: f32;
    var collided_u002e_sroa_u002e_10_u002e_1_: f32;
    var collided_u002e_sroa_u002e_11_u002e_1_: f32;
    var collided_u002e_sroa_u002e_12_u002e_1_: f32;
    var collided_u002e_sroa_u002e_13_u002e_1_: f32;
    var collided_u002e_sroa_u002e_16_u002e_1_: f32;
    var collided_u002e_sroa_u002e_17_u002e_1_: f32;
    var collided_u002e_sroa_u002e_18_u002e_1_: f32;
    var collided_u002e_sroa_u002e_21_u002e_1_: f32;
    var collided_u002e_sroa_u002e_22_u002e_1_: f32;
    var collided_u002e_sroa_u002e_23_u002e_1_: f32;
    var collided_u002e_sroa_u002e_27_u002e_1_: f32;
    var collided_u002e_sroa_u002e_31_u002e_1_: f32;
    var collided_u002e_sroa_u002e_34_u002e_1_: f32;
    var collided_u002e_sroa_u002e_37_u002e_1_: f32;
    var collided_u002e_sroa_u002e_40_u002e_1_: f32;
    var collided_u002e_sroa_u002e_43_u002e_1_: f32;
    var collided_u002e_sroa_u002e_46_u002e_1_: f32;
    var collided_u002e_sroa_u002e_49_u002e_1_: f32;
    var collided_u002e_sroa_u002e_52_u002e_1_: f32;
    var collided_u002e_sroa_u002e_55_u002e_1_: f32;
    var collided_u002e_sroa_u002e_58_u002e_1_: f32;
    var collided_u002e_sroa_u002e_64_u002e_1_: f32;
    var collided_u002e_sroa_u002e_67_u002e_1_: f32;
    var collided_u002e_sroa_u002e_70_u002e_1_: f32;
    var collided_u002e_sroa_u002e_73_u002e_1_: f32;
    var collided_u002e_sroa_u002e_76_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_0_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_10_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_11_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_12_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_0_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_10_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_11_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_12_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_8_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_9_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_0_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_10_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_11_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_12_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_8_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_9_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_10_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_11_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_12_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_8_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_9_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_16_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_8_u002e_1_: f32;
    var collided_u002e_sroa_u002e_79_u002e_sroa_u002e_9_u002e_1_: f32;
    var collided_u002e_sroa_u002e_8_u002e_1_: f32;
    var collided_u002e_sroa_u002e_9_u002e_1_: f32;
    var low_raw_u002e_sroa_u002e_0_u002e_1_: f32;
    var low_raw_u002e_sroa_u002e_0_u002e_1_1: f32;
    var low_u002e_sroa_u002e_0_u002e_2_: u32;
    var low_u002e_sroa_u002e_0_u002e_2_1: u32;
    var next: array<u32, 55>;
    var previous: array<u32, 55>;
    var recovered_u002e_sroa_u002e_0_u002e_1_: f32;
    var recovered_u002e_sroa_u002e_11_u002e_1_: f32;
    var recovered_u002e_sroa_u002e_9_u002e_1_: f32;
    var step_: array<u32, 22>;

    let _e8 = uniform_struct_0_0_.f0_.x;
    let _e24 = uniform_struct_0_0_.f4_.x;
    let _e28 = uniform_struct_0_0_.f4_.y;
    let _e32 = uniform_struct_0_0_.f4_.z;
    let _e40 = uniform_struct_0_0_.f5_.x;
    let _e44 = uniform_struct_0_0_.f5_.y;
    let _e48 = uniform_struct_0_0_.f5_.z;
    let _e56 = uniform_struct_0_0_.f2_.x;
    let _e72 = uniform_struct_0_0_.f24_.x;
    let _e76 = uniform_struct_0_0_.f24_.y;
    let _e80 = uniform_struct_0_0_.f24_.z;
    let _e84 = uniform_struct_0_0_.f24_.w;
    let _e88 = uniform_struct_0_0_.f25_.x;
    let _e92 = uniform_struct_0_0_.f25_.y;
    let _e96 = uniform_struct_0_0_.f25_.z;
    let _e100 = uniform_struct_0_0_.f25_.w;
    let _e104 = uniform_struct_0_0_.f19_.x;
    let _e108 = uniform_struct_0_0_.f19_.y;
    let _e112 = uniform_struct_0_0_.f19_.z;
    let _e116 = uniform_struct_0_0_.f19_.w;
    let _e120 = uniform_struct_0_0_.f20_.x;
    let _e124 = uniform_struct_0_0_.f20_.y;
    let _e140 = uniform_struct_0_0_.f1_.y;
    let _e158 = atomicAdd((&atomic_storage_0_3_[select(0u, 1u, (u32(_e140) == 0u))]), 0u);
    let _e162 = uniform_struct_0_0_.f1_.x;
    let _e175 = u32(_e162);
    if (global_invocation_id_3.x < min(_e158, _e175)) {
    } else {
        return;
    }
    let _e179 = (global_invocation_id_3.x * 55u);
    let _e182 = storage_0_1_[_e179];
    let _e187 = storage_0_1_[(_e179 + 1u)];
    let _e192 = storage_0_1_[(_e179 + 2u)];
    let _e197 = storage_0_1_[(_e179 + 3u)];
    let _e202 = storage_0_1_[(_e179 + 4u)];
    let _e207 = storage_0_1_[(_e179 + 5u)];
    let _e212 = storage_0_1_[(_e179 + 6u)];
    let _e217 = storage_0_1_[(_e179 + 7u)];
    let _e222 = storage_0_1_[(_e179 + 8u)];
    let _e227 = storage_0_1_[(_e179 + 9u)];
    let _e232 = storage_0_1_[(_e179 + 10u)];
    let _e237 = storage_0_1_[(_e179 + 11u)];
    let _e242 = storage_0_1_[(_e179 + 12u)];
    let _e247 = storage_0_1_[(_e179 + 13u)];
    let _e252 = storage_0_1_[(_e179 + 14u)];
    let _e257 = storage_0_1_[(_e179 + 15u)];
    let _e262 = storage_0_1_[(_e179 + 16u)];
    let _e267 = storage_0_1_[(_e179 + 17u)];
    let _e272 = storage_0_1_[(_e179 + 18u)];
    let _e277 = storage_0_1_[(_e179 + 19u)];
    let _e282 = storage_0_1_[(_e179 + 20u)];
    let _e287 = storage_0_1_[(_e179 + 21u)];
    let _e292 = storage_0_1_[(_e179 + 22u)];
    let _e297 = storage_0_1_[(_e179 + 23u)];
    let _e302 = storage_0_1_[(_e179 + 24u)];
    let _e307 = storage_0_1_[(_e179 + 25u)];
    let _e312 = storage_0_1_[(_e179 + 26u)];
    let _e317 = storage_0_1_[(_e179 + 27u)];
    let _e322 = storage_0_1_[(_e179 + 28u)];
    let _e327 = storage_0_1_[(_e179 + 29u)];
    let _e332 = storage_0_1_[(_e179 + 30u)];
    let _e337 = storage_0_1_[(_e179 + 31u)];
    let _e342 = storage_0_1_[(_e179 + 32u)];
    let _e347 = storage_0_1_[(_e179 + 33u)];
    let _e352 = storage_0_1_[(_e179 + 34u)];
    let _e357 = storage_0_1_[(_e179 + 35u)];
    let _e362 = storage_0_1_[(_e179 + 36u)];
    let _e367 = storage_0_1_[(_e179 + 37u)];
    let _e372 = storage_0_1_[(_e179 + 38u)];
    let _e377 = storage_0_1_[(_e179 + 39u)];
    let _e382 = storage_0_1_[(_e179 + 40u)];
    let _e387 = storage_0_1_[(_e179 + 41u)];
    let _e392 = storage_0_1_[(_e179 + 42u)];
    let _e397 = storage_0_1_[(_e179 + 43u)];
    let _e402 = storage_0_1_[(_e179 + 44u)];
    let _e407 = storage_0_1_[(_e179 + 45u)];
    let _e412 = storage_0_1_[(_e179 + 46u)];
    let _e417 = storage_0_1_[(_e179 + 47u)];
    let _e422 = storage_0_1_[(_e179 + 48u)];
    let _e427 = storage_0_1_[(_e179 + 49u)];
    let _e432 = storage_0_1_[(_e179 + 50u)];
    let _e437 = storage_0_1_[(_e179 + 51u)];
    let _e442 = storage_0_1_[(_e179 + 52u)];
    let _e447 = storage_0_1_[(_e179 + 53u)];
    let _e452 = storage_0_1_[(_e179 + 54u)];
    previous[(0u + 6u)] = bitcast<u32>(_e182);
    previous[(0u + 7u)] = bitcast<u32>(_e187);
    previous[(0u + 8u)] = bitcast<u32>(_e192);
    previous[(0u + 9u)] = bitcast<u32>(_e197);
    previous[(0u + 10u)] = bitcast<u32>(_e202);
    previous[(0u + 11u)] = bitcast<u32>(_e207);
    previous[(0u + 12u)] = bitcast<u32>(_e212);
    previous[(0u + 13u)] = bitcast<u32>(_e217);
    previous[(0u + 14u)] = bitcast<u32>(_e222);
    previous[(0u + 15u)] = bitcast<u32>(_e227);
    previous[(0u + 16u)] = bitcast<u32>(_e232);
    previous[(0u + 17u)] = bitcast<u32>(_e237);
    previous[(0u + 18u)] = bitcast<u32>(_e242);
    previous[(0u + 19u)] = bitcast<u32>(_e247);
    previous[(0u + 20u)] = bitcast<u32>(_e252);
    previous[(0u + 21u)] = bitcast<u32>(_e257);
    previous[(0u + 22u)] = bitcast<u32>(_e262);
    previous[(0u + 23u)] = bitcast<u32>(_e267);
    previous[(0u + 24u)] = bitcast<u32>(_e272);
    previous[(0u + 25u)] = bitcast<u32>(_e277);
    previous[(0u + 26u)] = bitcast<u32>(_e282);
    previous[(0u + 27u)] = bitcast<u32>(_e287);
    previous[(0u + 28u)] = bitcast<u32>(_e292);
    previous[(0u + 29u)] = bitcast<u32>(_e297);
    previous[0u] = bitcast<u32>(_e302);
    previous[(0u + 1u)] = bitcast<u32>(_e307);
    previous[(0u + 2u)] = bitcast<u32>(_e312);
    previous[(0u + 3u)] = bitcast<u32>(_e317);
    previous[(0u + 4u)] = bitcast<u32>(_e322);
    previous[(0u + 5u)] = bitcast<u32>(_e327);
    previous[(0u + 30u)] = bitcast<u32>(_e337);
    previous[(0u + 31u)] = bitcast<u32>(_e342);
    previous[(0u + 32u)] = bitcast<u32>(_e347);
    previous[(0u + 33u)] = bitcast<u32>(_e352);
    previous[(0u + 34u)] = bitcast<u32>(_e357);
    previous[(0u + 35u)] = bitcast<u32>(_e362);
    previous[(0u + 36u)] = bitcast<u32>(_e367);
    previous[(0u + 37u)] = bitcast<u32>(_e372);
    previous[(0u + 38u)] = bitcast<u32>(_e377);
    previous[(0u + 39u)] = bitcast<u32>(_e382);
    previous[(0u + 40u)] = bitcast<u32>(_e387);
    previous[(0u + 41u)] = bitcast<u32>(_e392);
    previous[(0u + 42u)] = bitcast<u32>(_e397);
    previous[(0u + 43u)] = bitcast<u32>(_e402);
    previous[(0u + 44u)] = bitcast<u32>(_e407);
    previous[(0u + 45u)] = bitcast<u32>(_e412);
    previous[(0u + 46u)] = bitcast<u32>(_e417);
    previous[(0u + 47u)] = bitcast<u32>(_e422);
    previous[(0u + 48u)] = bitcast<u32>(_e427);
    previous[(0u + 49u)] = bitcast<u32>(_e432);
    previous[(0u + 50u)] = bitcast<u32>(_e437);
    previous[(0u + 51u)] = bitcast<u32>(_e442);
    previous[(0u + 52u)] = bitcast<u32>(_e447);
    previous[(0u + 53u)] = bitcast<u32>(_e452);
    previous[(0u + 54u)] = bitcast<u32>(_e332);
    step_[(0u + 8u)] = bitcast<u32>(_e8);
    step_[(0u + 9u)] = bitcast<u32>(_e24);
    step_[(0u + 10u)] = bitcast<u32>(_e28);
    step_[(0u + 11u)] = bitcast<u32>(_e32);
    step_[(0u + 12u)] = bitcast<u32>(_e40);
    step_[(0u + 13u)] = bitcast<u32>(_e44);
    step_[(0u + 14u)] = bitcast<u32>(_e48);
    step_[(0u + 15u)] = bitcast<u32>(_e56);
    step_[0u] = u32(_e72);
    step_[(0u + 1u)] = bitcast<u32>(_e76);
    step_[(0u + 2u)] = bitcast<u32>(_e80);
    step_[(0u + 3u)] = bitcast<u32>(_e84);
    step_[(0u + 4u)] = bitcast<u32>(_e88);
    step_[(0u + 5u)] = bitcast<u32>(_e92);
    step_[(0u + 6u)] = bitcast<u32>(_e96);
    step_[(0u + 7u)] = bitcast<u32>(_e100);
    step_[(0u + 16u)] = bitcast<u32>(_e104);
    step_[(0u + 17u)] = bitcast<u32>(_e108);
    step_[(0u + 18u)] = bitcast<u32>(_e112);
    step_[(0u + 19u)] = bitcast<u32>(_e116);
    step_[(0u + 20u)] = bitcast<u32>(_e120);
    step_[(0u + 21u)] = bitcast<u32>(_e124);
    let _e838 = previous[(0u + 6u)];
    let _e839 = bitcast<f32>(_e838);
    let _e844 = previous[(0u + 7u)];
    let _e845 = bitcast<f32>(_e844);
    let _e850 = previous[(0u + 8u)];
    let _e851 = bitcast<f32>(_e850);
    let _e854 = step_[0u];
    let _e859 = step_[(0u + 1u)];
    let _e860 = bitcast<f32>(_e859);
    let _e865 = step_[(0u + 2u)];
    let _e866 = bitcast<f32>(_e865);
    let _e871 = step_[(0u + 3u)];
    let _e872 = bitcast<f32>(_e871);
    let _e877 = step_[(0u + 4u)];
    let _e878 = bitcast<f32>(_e877);
    let _e883 = step_[(0u + 5u)];
    let _e884 = bitcast<f32>(_e883);
    switch _e854 {
        case 1u: {
            let _e885 = (_e860 - _e839);
            let _e886 = (_e866 - _e845);
            let _e887 = (_e872 - _e851);
            let _e890 = dot(vec3<f32>(_e885, _e886, _e887), vec3<f32>(_e885, _e886, _e887));
            if !((_e890 <= 0.00000001f)) {
                let _e904 = ((_e878 * (1f / ((_e890 / (_e884 * _e884)) + 1f))) * (1f / sqrt(_e890)));
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (_e887 * _e904);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (_e886 * _e904);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (_e885 * _e904);
            } else {
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        }
        case 2u: {
            let _e921 = step_[(0u + 7u)];
            let _e922 = bitcast<f32>(_e921);
            let _e927 = step_[(0u + 6u)];
            let _e928 = bitcast<f32>(_e927);
            let _e929 = (_e839 - _e860);
            let _e930 = (_e845 - _e866);
            let _e931 = (_e851 - _e872);
            let _e950 = (_e878 * (1f / ((_e928 * (_e928 * dot(vec3<f32>(_e929, _e930, _e931), vec3<f32>(_e929, _e930, _e931)))) + 1f)));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (sin((_e922 + (_e929 * _e928))) * _e950);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (sin((_e922 + (_e931 * _e928))) * _e950);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (sin((_e922 + (_e930 * _e928))) * _e950);
        }
        default: {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    }
    let _e964 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_10_u002e_0_;
    let _e966 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_7_u002e_0_;
    let _e968 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_field_u002e_sroa_u002e_0_u002e_0_;
    let _e973 = step_[(0u + 9u)];
    let _e979 = step_[(0u + 10u)];
    let _e985 = step_[(0u + 11u)];
    let _e991 = step_[(0u + 12u)];
    let _e997 = step_[(0u + 13u)];
    let _e1003 = step_[(0u + 14u)];
    let _e1015 = previous[(0u + 9u)];
    let _e1016 = bitcast<f32>(_e1015);
    let _e1021 = step_[(0u + 15u)];
    let _e1022 = bitcast<f32>(_e1021);
    let _e1027 = step_[(0u + 8u)];
    let _e1028 = bitcast<f32>(_e1027);
    let _e1032 = (_e1016 + (_e1028 * ((_e968 + (bitcast<f32>(_e973) + bitcast<f32>(_e991))) - (_e1016 * _e1022))));
    let _e1037 = previous[(0u + 10u)];
    let _e1038 = bitcast<f32>(_e1037);
    let _e1042 = (_e1038 + (_e1028 * ((_e966 + (bitcast<f32>(_e979) + bitcast<f32>(_e997))) - (_e1022 * _e1038))));
    let _e1047 = previous[(0u + 11u)];
    let _e1048 = bitcast<f32>(_e1047);
    let _e1052 = (_e1048 + (_e1028 * ((_e964 + (bitcast<f32>(_e985) + bitcast<f32>(_e1003))) - (_e1022 * _e1048))));
    let _e1056 = (_e839 + (_e1028 * _e1032));
    let _e1057 = (_e845 + (_e1028 * _e1042));
    let _e1058 = (_e851 + (_e1028 * _e1052));
    let _e1063 = previous[(0u + 12u)];
    let _e1065 = (_e1028 + bitcast<f32>(_e1063));
    let _e1070 = previous[(0u + 13u)];
    let _e1076 = previous[(0u + 14u)];
    let _e1082 = previous[(0u + 15u)];
    let _e1088 = previous[(0u + 16u)];
    let _e1094 = previous[(0u + 17u)];
    let _e1100 = previous[(0u + 18u)];
    let _e1106 = previous[(0u + 19u)];
    let _e1112 = previous[(0u + 20u)];
    let _e1118 = previous[(0u + 21u)];
    let _e1124 = previous[(0u + 22u)];
    let _e1130 = previous[(0u + 23u)];
    let _e1136 = previous[(0u + 24u)];
    let _e1141 = step_[(0u + 16u)];
    let _e1147 = step_[(0u + 17u)];
    let _e1153 = step_[(0u + 18u)];
    let _e1159 = step_[(0u + 19u)];
    let _e1165 = step_[(0u + 20u)];
    let _e1171 = step_[(0u + 21u)];
    let _e1183 = previous[(0u + 26u)];
    let _e1189 = previous[(0u + 27u)];
    let _e1195 = previous[(0u + 28u)];
    let _e1201 = previous[(0u + 29u)];
    let _e1202 = bitcast<f32>(_e1201);
    let _e1212 = previous[(0u + 2u)];
    let _e1213 = bitcast<f32>(_e1212);
    if !((_e1213 <= 1f)) {
        let _e1221 = previous[(0u + 1u)];
        let _e1222 = bitcast<f32>(_e1221);
        let _e1227 = previous[(0u + 3u)];
        let _e1228 = bitcast<f32>(_e1227);
        let _e1230 = (_e1136 ^ 1603805692u);
        let _e1235 = (((_e1230 >> 16u) ^ _e1230) * 2146121005u);
        let _e1240 = (((_e1235 >> 15u) ^ _e1235) * 2221713035u);
        let _e1250 = ((f32(((_e1240 >> 24u) ^ (_e1240 >> 8u))) * 0.000000059604645f) + (_e1065 * _e1222));
        if (_e1228 == 1f) {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_48_u002e_sroa_u002e_0_u002e_0_ = min(floor(_e1250), (_e1213 + -1f));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_48_u002e_sroa_u002e_5_u002e_0_ = _e1222;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_48_u002e_sroa_u002e_7_u002e_0_ = _e1228;
        } else {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_48_u002e_sroa_u002e_0_u002e_0_ = min(floor((_e1213 * fract((_e1250 / _e1213)))), (_e1213 + -1f));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_48_u002e_sroa_u002e_5_u002e_0_ = _e1222;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_48_u002e_sroa_u002e_7_u002e_0_ = _e1228;
        }
    } else {
        let _e1272 = previous[0u];
        let _e1278 = previous[(0u + 1u)];
        let _e1284 = previous[(0u + 3u)];
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_48_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1272);
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_48_u002e_sroa_u002e_5_u002e_0_ = bitcast<f32>(_e1278);
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_48_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e1284);
    }
    let _e1290 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_48_u002e_sroa_u002e_0_u002e_0_;
    let _e1292 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_48_u002e_sroa_u002e_5_u002e_0_;
    let _e1294 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_267_u002e_48_u002e_sroa_u002e_7_u002e_0_;
    let _e1299 = previous[(0u + 5u)];
    let _e1305 = previous[(0u + 4u)];
    let _e1311 = (0u + 30u);
    let _e1313 = (0u + 30u);
    let _e1316 = previous[_e1311];
    next[_e1313] = _e1316;
    let _e1323 = previous[(_e1311 + 1u)];
    next[(_e1313 + 1u)] = _e1323;
    let _e1332 = previous[(_e1311 + 2u)];
    next[(_e1313 + 2u)] = _e1332;
    let _e1341 = previous[(_e1311 + 3u)];
    next[(_e1313 + 3u)] = _e1341;
    let _e1350 = previous[(_e1311 + 4u)];
    next[(_e1313 + 4u)] = _e1350;
    let _e1359 = previous[(_e1311 + 5u)];
    next[(_e1313 + 5u)] = _e1359;
    let _e1368 = previous[(_e1311 + 6u)];
    next[(_e1313 + 6u)] = _e1368;
    let _e1377 = previous[(_e1311 + 7u)];
    next[(_e1313 + 7u)] = _e1377;
    let _e1386 = previous[(_e1311 + 8u)];
    next[(_e1313 + 8u)] = _e1386;
    let _e1395 = previous[(_e1311 + 9u)];
    next[(_e1313 + 9u)] = _e1395;
    let _e1404 = previous[(_e1311 + 10u)];
    next[(_e1313 + 10u)] = _e1404;
    let _e1413 = previous[(_e1311 + 11u)];
    next[(_e1313 + 11u)] = _e1413;
    let _e1422 = previous[(_e1311 + 12u)];
    next[(_e1313 + 12u)] = _e1422;
    let _e1431 = previous[(_e1311 + 13u)];
    next[(_e1313 + 13u)] = _e1431;
    let _e1440 = previous[(_e1311 + 14u)];
    next[(_e1313 + 14u)] = _e1440;
    let _e1449 = previous[(_e1311 + 15u)];
    next[(_e1313 + 15u)] = _e1449;
    let _e1458 = previous[(_e1311 + 16u)];
    next[(_e1313 + 16u)] = _e1458;
    let _e1467 = previous[(_e1311 + 17u)];
    next[(_e1313 + 17u)] = _e1467;
    let _e1476 = previous[(_e1311 + 18u)];
    next[(_e1313 + 18u)] = _e1476;
    let _e1485 = previous[(_e1311 + 19u)];
    next[(_e1313 + 19u)] = _e1485;
    let _e1494 = previous[(_e1311 + 20u)];
    next[(_e1313 + 20u)] = _e1494;
    let _e1503 = previous[(_e1311 + 21u)];
    next[(_e1313 + 21u)] = _e1503;
    let _e1512 = previous[(_e1311 + 22u)];
    next[(_e1313 + 22u)] = _e1512;
    let _e1521 = previous[(_e1311 + 23u)];
    next[(_e1313 + 23u)] = _e1521;
    let _e1530 = previous[(_e1311 + 24u)];
    next[(_e1313 + 24u)] = _e1530;
    next[(0u + 6u)] = bitcast<u32>(_e1056);
    next[(0u + 7u)] = bitcast<u32>(_e1057);
    next[(0u + 8u)] = bitcast<u32>(_e1058);
    next[(0u + 9u)] = bitcast<u32>(_e1032);
    next[(0u + 10u)] = bitcast<u32>(_e1042);
    next[(0u + 11u)] = bitcast<u32>(_e1052);
    next[(0u + 12u)] = bitcast<u32>(_e1065);
    next[(0u + 13u)] = bitcast<u32>(bitcast<f32>(_e1070));
    next[(0u + 14u)] = bitcast<u32>(bitcast<f32>(_e1076));
    next[(0u + 15u)] = bitcast<u32>(bitcast<f32>(_e1082));
    next[(0u + 16u)] = bitcast<u32>(bitcast<f32>(_e1088));
    next[(0u + 17u)] = bitcast<u32>(bitcast<f32>(_e1094));
    next[(0u + 18u)] = bitcast<u32>(bitcast<f32>(_e1100));
    next[(0u + 19u)] = bitcast<u32>(bitcast<f32>(_e1106));
    next[(0u + 20u)] = bitcast<u32>(bitcast<f32>(_e1112));
    next[(0u + 21u)] = bitcast<u32>(bitcast<f32>(_e1118));
    next[(0u + 22u)] = bitcast<u32>(bitcast<f32>(_e1124));
    next[(0u + 23u)] = bitcast<u32>(bitcast<f32>(_e1130));
    next[(0u + 24u)] = _e1136;
    next[(0u + 25u)] = bitcast<u32>(-(dot(vec3<f32>((_e1056 - bitcast<f32>(_e1141)), (_e1057 - bitcast<f32>(_e1147)), (_e1058 - bitcast<f32>(_e1153))), vec3<f32>(bitcast<f32>(_e1159), bitcast<f32>(_e1165), bitcast<f32>(_e1171)))));
    next[(0u + 26u)] = bitcast<u32>(bitcast<f32>(_e1183));
    next[(0u + 27u)] = bitcast<u32>(bitcast<f32>(_e1189));
    next[(0u + 28u)] = bitcast<u32>((fract(((bitcast<f32>(_e1195) + (_e1028 * _e1202)) / 6.2831855f)) * 6.2831855f));
    next[(0u + 29u)] = bitcast<u32>(_e1202);
    next[0u] = bitcast<u32>(_e1290);
    next[(0u + 1u)] = bitcast<u32>(_e1292);
    next[(0u + 2u)] = bitcast<u32>(_e1213);
    next[(0u + 3u)] = bitcast<u32>(_e1294);
    next[(0u + 4u)] = bitcast<u32>(bitcast<f32>(_e1305));
    next[(0u + 5u)] = bitcast<u32>(bitcast<f32>(_e1299));
    let _e1685 = uniform_struct_0_0_.f23_.x;
    let _e1689 = uniform_struct_0_0_.f23_.y;
    let _e1693 = uniform_struct_0_0_.f23_.z;
    if (_e1685 == 0f) {
        let _e1704 = next[(0u + 1u)];
        let _e1710 = next[(0u + 2u)];
        let _e1716 = next[(0u + 3u)];
        let _e1722 = next[(0u + 4u)];
        let _e1728 = next[(0u + 5u)];
        let _e1734 = next[(0u + 6u)];
        let _e1740 = next[(0u + 7u)];
        let _e1746 = next[(0u + 8u)];
        let _e1752 = next[(0u + 9u)];
        let _e1758 = next[(0u + 10u)];
        let _e1764 = next[(0u + 11u)];
        let _e1770 = next[(0u + 12u)];
        let _e1776 = next[(0u + 13u)];
        let _e1782 = next[(0u + 14u)];
        let _e1788 = next[(0u + 15u)];
        let _e1794 = next[(0u + 16u)];
        let _e1800 = next[(0u + 17u)];
        let _e1806 = next[(0u + 18u)];
        let _e1812 = next[(0u + 19u)];
        let _e1818 = next[(0u + 20u)];
        let _e1824 = next[(0u + 21u)];
        let _e1830 = next[(0u + 22u)];
        let _e1836 = next[(0u + 23u)];
        let _e1842 = next[(0u + 24u)];
        let _e1848 = next[(0u + 25u)];
        let _e1854 = next[(0u + 26u)];
        let _e1860 = next[(0u + 27u)];
        let _e1866 = next[(0u + 28u)];
        let _e1872 = next[(0u + 29u)];
        let _e1878 = next[(0u + 30u)];
        let _e1884 = next[(0u + 31u)];
        let _e1890 = next[(0u + 32u)];
        let _e1896 = next[(0u + 33u)];
        let _e1902 = next[(0u + 34u)];
        let _e1908 = next[(0u + 35u)];
        let _e1914 = next[(0u + 36u)];
        let _e1920 = next[(0u + 37u)];
        let _e1926 = next[(0u + 38u)];
        let _e1932 = next[(0u + 39u)];
        let _e1938 = next[(0u + 40u)];
        let _e1944 = next[(0u + 41u)];
        let _e1950 = next[(0u + 42u)];
        let _e1956 = next[(0u + 43u)];
        let _e1962 = next[(0u + 44u)];
        let _e1968 = next[(0u + 45u)];
        let _e1974 = next[(0u + 46u)];
        let _e1980 = next[(0u + 47u)];
        let _e1986 = next[(0u + 48u)];
        let _e1992 = next[(0u + 49u)];
        let _e1998 = next[(0u + 50u)];
        let _e2004 = next[(0u + 51u)];
        let _e2010 = next[(0u + 52u)];
        let _e2016 = next[(0u + 53u)];
        let _e2022 = next[(0u + 54u)];
        _0_ = bitcast<f32>(_e1842);
        collided_u002e_sroa_u002e_58_u002e_1_ = bitcast<f32>(_e1836);
        collided_u002e_sroa_u002e_55_u002e_1_ = bitcast<f32>(_e1830);
        collided_u002e_sroa_u002e_52_u002e_1_ = bitcast<f32>(_e1824);
        collided_u002e_sroa_u002e_49_u002e_1_ = bitcast<f32>(_e1818);
        collided_u002e_sroa_u002e_46_u002e_1_ = bitcast<f32>(_e1812);
        collided_u002e_sroa_u002e_43_u002e_1_ = bitcast<f32>(_e1806);
        collided_u002e_sroa_u002e_40_u002e_1_ = bitcast<f32>(_e1800);
        collided_u002e_sroa_u002e_37_u002e_1_ = bitcast<f32>(_e1794);
        collided_u002e_sroa_u002e_34_u002e_1_ = bitcast<f32>(_e1788);
        collided_u002e_sroa_u002e_31_u002e_1_ = bitcast<f32>(_e1782);
        collided_u002e_sroa_u002e_27_u002e_1_ = bitcast<f32>(_e1776);
        collided_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e1770);
        collided_u002e_sroa_u002e_22_u002e_1_ = bitcast<f32>(_e1764);
        collided_u002e_sroa_u002e_21_u002e_1_ = bitcast<f32>(_e1758);
        collided_u002e_sroa_u002e_18_u002e_1_ = bitcast<f32>(_e1752);
        collided_u002e_sroa_u002e_17_u002e_1_ = bitcast<f32>(_e1746);
        collided_u002e_sroa_u002e_16_u002e_1_ = bitcast<f32>(_e1740);
        collided_u002e_sroa_u002e_13_u002e_1_ = bitcast<f32>(_e1734);
        collided_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e1728);
        collided_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e1722);
        collided_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e1716);
        collided_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e1710);
        collided_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e1704);
        collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e1848);
        collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e1854);
        collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e1860);
        collided_u002e_sroa_u002e_73_u002e_1_ = bitcast<f32>(_e1866);
        collided_u002e_sroa_u002e_76_u002e_1_ = bitcast<f32>(_e1872);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e1878);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e1884);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e1890);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e1896);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e1902);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e1908);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_16_u002e_1_ = bitcast<f32>(_e2022);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e1914);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e1920);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e1926);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e1932);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e1938);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e1944);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e1950);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e1956);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e1962);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e1968);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e1974);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e1980);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e1986);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e1992);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e1998);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e2004);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e2010);
        collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e2016);
    } else {
        let _e2082 = next[(0u + 6u)];
        let _e2083 = bitcast<f32>(_e2082);
        let _e2088 = next[(0u + 7u)];
        let _e2089 = bitcast<f32>(_e2088);
        let _e2094 = next[(0u + 8u)];
        let _e2095 = bitcast<f32>(_e2094);
        let _e2099 = uniform_struct_0_0_.f11_.x;
        let _e2104 = uniform_struct_0_0_.f12_.x;
        let _e2110 = uniform_struct_0_0_.f13_.x;
        let _e2116 = uniform_struct_0_0_.f14_.x;
        let _e2121 = uniform_struct_0_0_.f11_.y;
        let _e2126 = uniform_struct_0_0_.f12_.y;
        let _e2132 = uniform_struct_0_0_.f13_.y;
        let _e2138 = uniform_struct_0_0_.f14_.y;
        let _e2143 = uniform_struct_0_0_.f11_.w;
        let _e2148 = uniform_struct_0_0_.f12_.w;
        let _e2154 = uniform_struct_0_0_.f13_.w;
        let _e2160 = uniform_struct_0_0_.f14_.w;
        let _e2161 = (_e2160 + (((_e2083 * _e2143) + (_e2089 * _e2148)) + (_e2095 * _e2154)));
        let _e2167 = select(0f, (1f / _e2161), (_e2161 > 0.000001f));
        let _e2168 = ((_e2116 + (((_e2083 * _e2099) + (_e2089 * _e2104)) + (_e2095 * _e2110))) * _e2167);
        let _e2169 = ((_e2138 + (((_e2083 * _e2121) + (_e2089 * _e2126)) + (_e2095 * _e2132))) * _e2167);
        let _e2171 = textureDimensions(tex_0_6_);
        let _e2178 = f32(_e2171.x);
        let _e2179 = (((_e2168 * 0.5f) + 0.5f) * _e2178);
        if ((_e2171.x != 0u) & !((_e2179 <= 0f))) {
            if (_e2179 < _e2178) {
                _0_u002e_sroa_u002e_0_u002e_0_2 = u32(_e2179);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_2 = (_e2171.x + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_2 = 0u;
        }
        let _e2195 = _0_u002e_sroa_u002e_0_u002e_0_2;
        let _e2200 = f32(_e2171.y);
        let _e2201 = ((0.5f - (_e2169 * 0.5f)) * _e2200);
        if ((_e2171.y != 0u) & !((_e2201 <= 0f))) {
            if (_e2201 < _e2200) {
                _0_u002e_sroa_u002e_0_u002e_0_4 = u32(_e2201);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_4 = (_e2171.y + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_4 = 0u;
        }
        let _e2217 = _0_u002e_sroa_u002e_0_u002e_0_4;
        if (_e2167 == 0f) {
            _0_u002e_sroa_u002e_0_u002e_0_ = -1f;
        } else {
            let _e2227 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2195), bitcast<i32>(_e2217)), 0u);
            if !((_e2227 >= 1f)) {
                let _e2234 = uniform_struct_0_0_.f15_.w;
                let _e2239 = uniform_struct_0_0_.f16_.w;
                let _e2245 = uniform_struct_0_0_.f17_.w;
                let _e2251 = uniform_struct_0_0_.f18_.w;
                let _e2252 = (_e2251 + (((_e2168 * _e2234) + (_e2169 * _e2239)) + (_e2227 * _e2245)));
                let _e2256 = select(0.000001f, _e2252, (_e2252 > 0.000001f));
                let _e2260 = uniform_struct_0_0_.f15_.x;
                let _e2265 = uniform_struct_0_0_.f16_.x;
                let _e2271 = uniform_struct_0_0_.f17_.x;
                let _e2277 = uniform_struct_0_0_.f18_.x;
                let _e2283 = uniform_struct_0_0_.f15_.y;
                let _e2288 = uniform_struct_0_0_.f16_.y;
                let _e2294 = uniform_struct_0_0_.f17_.y;
                let _e2300 = uniform_struct_0_0_.f18_.y;
                let _e2306 = uniform_struct_0_0_.f15_.z;
                let _e2311 = uniform_struct_0_0_.f16_.z;
                let _e2317 = uniform_struct_0_0_.f17_.z;
                let _e2323 = uniform_struct_0_0_.f18_.z;
                let _e2329 = uniform_struct_0_0_.f19_.x;
                let _e2333 = uniform_struct_0_0_.f19_.y;
                let _e2337 = uniform_struct_0_0_.f19_.z;
                let _e2341 = uniform_struct_0_0_.f19_.w;
                let _e2345 = uniform_struct_0_0_.f20_.x;
                let _e2349 = uniform_struct_0_0_.f20_.y;
                _0_u002e_sroa_u002e_0_u002e_0_ = dot(vec3<f32>((((_e2277 + (((_e2168 * _e2260) + (_e2169 * _e2265)) + (_e2227 * _e2271))) / _e2256) - _e2329), (((_e2300 + (((_e2168 * _e2283) + (_e2169 * _e2288)) + (_e2227 * _e2294))) / _e2256) - _e2333), (((_e2323 + (((_e2168 * _e2306) + (_e2169 * _e2311)) + (_e2227 * _e2317))) / _e2256) - _e2337)), vec3<f32>(_e2341, _e2345, _e2349));
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = -1f;
            }
        }
        let _e2368 = _0_u002e_sroa_u002e_0_u002e_0_;
        if !((_e2368 <= 0f)) {
            let _e2375 = uniform_struct_0_0_.f19_.x;
            let _e2379 = uniform_struct_0_0_.f19_.y;
            let _e2383 = uniform_struct_0_0_.f19_.z;
            let _e2387 = uniform_struct_0_0_.f19_.w;
            let _e2391 = uniform_struct_0_0_.f20_.x;
            let _e2395 = uniform_struct_0_0_.f20_.y;
            let _e2407 = uniform_struct_0_0_.f19_.x;
            let _e2411 = uniform_struct_0_0_.f19_.y;
            let _e2415 = uniform_struct_0_0_.f19_.z;
            let _e2419 = uniform_struct_0_0_.f19_.w;
            let _e2423 = uniform_struct_0_0_.f20_.x;
            let _e2427 = uniform_struct_0_0_.f20_.y;
            let _e2441 = dot(vec3<f32>((_e2083 - _e2407), (_e2089 - _e2411), (_e2095 - _e2415)), vec3<f32>(_e2419, _e2423, _e2427));
            if !((_e2441 <= _e2368)) {
                if (_e1685 == 1f) {
                    let _e2450 = next[(0u + 9u)];
                    let _e2456 = next[(0u + 10u)];
                    let _e2462 = next[(0u + 11u)];
                    let _e2468 = next[(0u + 12u)];
                    let _e2469 = bitcast<f32>(_e2468);
                    let _e2474 = next[(0u + 25u)];
                    let _e2480 = next[(0u + 14u)];
                    let _e2486 = next[(0u + 15u)];
                    let _e2492 = next[(0u + 16u)];
                    let _e2498 = next[(0u + 17u)];
                    let _e2504 = next[(0u + 18u)];
                    let _e2510 = next[(0u + 19u)];
                    let _e2516 = next[(0u + 20u)];
                    let _e2522 = next[(0u + 21u)];
                    let _e2528 = next[(0u + 22u)];
                    let _e2534 = next[(0u + 23u)];
                    let _e2540 = next[(0u + 24u)];
                    let _e2546 = next[(0u + 26u)];
                    let _e2552 = next[(0u + 27u)];
                    let _e2558 = next[(0u + 28u)];
                    let _e2564 = next[(0u + 29u)];
                    let _e2570 = next[(0u + 30u)];
                    let _e2576 = next[(0u + 31u)];
                    let _e2582 = next[(0u + 32u)];
                    let _e2588 = next[(0u + 33u)];
                    let _e2594 = next[(0u + 34u)];
                    let _e2600 = next[(0u + 35u)];
                    let _e2606 = next[(0u + 36u)];
                    let _e2612 = next[(0u + 37u)];
                    let _e2618 = next[(0u + 38u)];
                    let _e2624 = next[(0u + 39u)];
                    let _e2630 = next[(0u + 40u)];
                    let _e2636 = next[(0u + 41u)];
                    let _e2642 = next[(0u + 42u)];
                    let _e2648 = next[(0u + 43u)];
                    let _e2654 = next[(0u + 44u)];
                    let _e2660 = next[(0u + 45u)];
                    let _e2666 = next[(0u + 46u)];
                    let _e2672 = next[(0u + 47u)];
                    let _e2678 = next[(0u + 48u)];
                    let _e2684 = next[(0u + 49u)];
                    let _e2690 = next[(0u + 50u)];
                    let _e2696 = next[(0u + 51u)];
                    let _e2702 = next[(0u + 52u)];
                    let _e2708 = next[(0u + 53u)];
                    let _e2714 = next[(0u + 54u)];
                    let _e2720 = next[(0u + 1u)];
                    let _e2726 = next[(0u + 2u)];
                    let _e2732 = next[(0u + 3u)];
                    let _e2738 = next[(0u + 4u)];
                    let _e2744 = next[(0u + 5u)];
                    _0_ = bitcast<f32>(_e2540);
                    collided_u002e_sroa_u002e_58_u002e_1_ = bitcast<f32>(_e2534);
                    collided_u002e_sroa_u002e_55_u002e_1_ = bitcast<f32>(_e2528);
                    collided_u002e_sroa_u002e_52_u002e_1_ = bitcast<f32>(_e2522);
                    collided_u002e_sroa_u002e_49_u002e_1_ = bitcast<f32>(_e2516);
                    collided_u002e_sroa_u002e_46_u002e_1_ = bitcast<f32>(_e2510);
                    collided_u002e_sroa_u002e_43_u002e_1_ = bitcast<f32>(_e2504);
                    collided_u002e_sroa_u002e_40_u002e_1_ = bitcast<f32>(_e2498);
                    collided_u002e_sroa_u002e_37_u002e_1_ = bitcast<f32>(_e2492);
                    collided_u002e_sroa_u002e_34_u002e_1_ = bitcast<f32>(_e2486);
                    collided_u002e_sroa_u002e_31_u002e_1_ = bitcast<f32>(_e2480);
                    collided_u002e_sroa_u002e_27_u002e_1_ = _e2469;
                    collided_u002e_sroa_u002e_23_u002e_1_ = _e2469;
                    collided_u002e_sroa_u002e_22_u002e_1_ = bitcast<f32>(_e2462);
                    collided_u002e_sroa_u002e_21_u002e_1_ = bitcast<f32>(_e2456);
                    collided_u002e_sroa_u002e_18_u002e_1_ = bitcast<f32>(_e2450);
                    collided_u002e_sroa_u002e_17_u002e_1_ = _e2095;
                    collided_u002e_sroa_u002e_16_u002e_1_ = _e2089;
                    collided_u002e_sroa_u002e_13_u002e_1_ = _e2083;
                    collided_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e2744);
                    collided_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e2738);
                    collided_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e2732);
                    collided_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e2726);
                    collided_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e2720);
                    collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e2474);
                    collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e2546);
                    collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e2552);
                    collided_u002e_sroa_u002e_73_u002e_1_ = bitcast<f32>(_e2558);
                    collided_u002e_sroa_u002e_76_u002e_1_ = bitcast<f32>(_e2564);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e2570);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e2576);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e2582);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e2588);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e2594);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e2600);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_16_u002e_1_ = bitcast<f32>(_e2714);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e2606);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e2612);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e2618);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e2624);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e2630);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e2636);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e2642);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e2648);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e2654);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e2660);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e2666);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e2672);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e2678);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e2684);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e2690);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e2696);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e2702);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e2708);
                } else {
                    let _e2815 = uniform_struct_0_0_.f19_.w;
                    let _e2819 = uniform_struct_0_0_.f20_.x;
                    let _e2823 = uniform_struct_0_0_.f20_.y;
                    let _e2835 = uniform_struct_0_0_.f11_.x;
                    let _e2840 = uniform_struct_0_0_.f12_.x;
                    let _e2846 = uniform_struct_0_0_.f13_.x;
                    let _e2852 = uniform_struct_0_0_.f14_.x;
                    let _e2857 = uniform_struct_0_0_.f11_.y;
                    let _e2862 = uniform_struct_0_0_.f12_.y;
                    let _e2868 = uniform_struct_0_0_.f13_.y;
                    let _e2874 = uniform_struct_0_0_.f14_.y;
                    let _e2879 = uniform_struct_0_0_.f11_.w;
                    let _e2884 = uniform_struct_0_0_.f12_.w;
                    let _e2890 = uniform_struct_0_0_.f13_.w;
                    let _e2896 = uniform_struct_0_0_.f14_.w;
                    let _e2897 = (_e2896 + (((_e2083 * _e2879) + (_e2089 * _e2884)) + (_e2095 * _e2890)));
                    let _e2903 = select(0f, (1f / _e2897), (_e2897 > 0.000001f));
                    let _e2907 = textureDimensions(tex_0_6_);
                    let _e2914 = f32(_e2907.x);
                    let _e2915 = (((((_e2852 + (((_e2083 * _e2835) + (_e2089 * _e2840)) + (_e2095 * _e2846))) * _e2903) * 0.5f) + 0.5f) * _e2914);
                    if ((_e2907.x != 0u) & !((_e2915 <= 0f))) {
                        if (_e2915 < _e2914) {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = u32(_e2915);
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = (_e2907.x + 4294967295u);
                        }
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                    }
                    let _e2931 = _0_u002e_sroa_u002e_0_u002e_0_1;
                    let _e2936 = f32(_e2907.y);
                    let _e2937 = ((0.5f - (((_e2874 + (((_e2083 * _e2857) + (_e2089 * _e2862)) + (_e2095 * _e2868))) * _e2903) * 0.5f)) * _e2936);
                    if ((_e2907.y != 0u) & !((_e2937 <= 0f))) {
                        if (_e2937 < _e2936) {
                            _0_u002e_sroa_u002e_0_u002e_0_3 = u32(_e2937);
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_3 = (_e2907.y + 4294967295u);
                        }
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                    }
                    let _e2953 = _0_u002e_sroa_u002e_0_u002e_0_3;
                    if (_e2903 == 0f) {
                        recovered_u002e_sroa_u002e_0_u002e_1_ = _e2815;
                        recovered_u002e_sroa_u002e_9_u002e_1_ = _e2819;
                        recovered_u002e_sroa_u002e_11_u002e_1_ = _e2823;
                    } else {
                        let _e2960 = textureDimensions(tex_0_6_);
                        let _e2967 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2931), bitcast<i32>(_e2953)), 0u);
                        if !((_e2967 >= 1f)) {
                            let _e2971 = f32(_e2931);
                            let _e2976 = u32(max((_e2971 + -1f), 0f));
                            let _e2983 = u32(min((_e2971 + 1f), (f32(_e2960.x) + -1f)));
                            let _e2984 = f32(_e2953);
                            let _e2989 = u32(max((_e2984 + -1f), 0f));
                            let _e2996 = u32(min((_e2984 + 1f), (f32(_e2960.y) + -1f)));
                            let _e3002 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2976), bitcast<i32>(_e2953)), 0u);
                            let _e3007 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2983), bitcast<i32>(_e2953)), 0u);
                            let _e3014 = !((_e3002 < 1f));
                            if (_e3014 | !((_e3007 < 1f))) {
                                low_raw_u002e_sroa_u002e_0_u002e_1_1 = select(_e3002, _e3007, _e3014);
                                low_u002e_sroa_u002e_0_u002e_2_1 = select(_e2976, _e2983, _e3014);
                            } else {
                                let _e3023 = (abs((_e3002 - _e2967)) < abs((_e3007 - _e2967)));
                                let _e3024 = select(_e2983, _e2976, _e3023);
                                if _e3023 {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e3002;
                                    low_u002e_sroa_u002e_0_u002e_2_1 = _e3024;
                                } else {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e3007;
                                    low_u002e_sroa_u002e_0_u002e_2_1 = _e3024;
                                }
                            }
                            let _e3030 = low_raw_u002e_sroa_u002e_0_u002e_1_1;
                            let _e3032 = low_u002e_sroa_u002e_0_u002e_2_1;
                            let _e3037 = select(0f, 1f, (_e3030 < 1f));
                            let _e3043 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2931), bitcast<i32>(_e2989)), 0u);
                            let _e3048 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2931), bitcast<i32>(_e2996)), 0u);
                            let _e3055 = !((_e3043 < 1f));
                            if (_e3055 | !((_e3048 < 1f))) {
                                low_raw_u002e_sroa_u002e_0_u002e_1_ = select(_e3043, _e3048, _e3055);
                                low_u002e_sroa_u002e_0_u002e_2_ = select(_e2989, _e2996, _e3055);
                            } else {
                                let _e3064 = (abs((_e3043 - _e2967)) < abs((_e3048 - _e2967)));
                                let _e3065 = select(_e2996, _e2989, _e3064);
                                if _e3064 {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_ = _e3043;
                                    low_u002e_sroa_u002e_0_u002e_2_ = _e3065;
                                } else {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_ = _e3048;
                                    low_u002e_sroa_u002e_0_u002e_2_ = _e3065;
                                }
                            }
                            let _e3071 = low_raw_u002e_sroa_u002e_0_u002e_1_;
                            let _e3073 = low_u002e_sroa_u002e_0_u002e_2_;
                            let _e3078 = select(0f, 1f, (_e3071 < 1f));
                            let _e3080 = textureDimensions(tex_0_6_);
                            let _e3088 = (_e2971 + 0.5f);
                            let _e3093 = (((_e3088 / f32(bitcast<i32>(_e3080.x))) * 2f) + -1f);
                            let _e3095 = (_e2984 + 0.5f);
                            let _e3100 = (1f - ((_e3095 / f32(bitcast<i32>(_e3080.y))) * 2f));
                            let _e3104 = uniform_struct_0_0_.f15_.w;
                            let _e3109 = uniform_struct_0_0_.f16_.w;
                            let _e3115 = uniform_struct_0_0_.f17_.w;
                            let _e3121 = uniform_struct_0_0_.f18_.w;
                            let _e3122 = (_e3121 + ((_e2967 * _e3115) + ((_e3104 * _e3093) + (_e3109 * _e3100))));
                            let _e3126 = select(0.000001f, _e3122, (_e3122 > 0.000001f));
                            let _e3130 = uniform_struct_0_0_.f15_.x;
                            let _e3135 = uniform_struct_0_0_.f16_.x;
                            let _e3141 = uniform_struct_0_0_.f17_.x;
                            let _e3147 = uniform_struct_0_0_.f18_.x;
                            let _e3149 = ((_e3147 + (((_e3093 * _e3130) + (_e3100 * _e3135)) + (_e2967 * _e3141))) / _e3126);
                            let _e3153 = uniform_struct_0_0_.f15_.y;
                            let _e3158 = uniform_struct_0_0_.f16_.y;
                            let _e3164 = uniform_struct_0_0_.f17_.y;
                            let _e3170 = uniform_struct_0_0_.f18_.y;
                            let _e3172 = ((_e3170 + (((_e3093 * _e3153) + (_e3100 * _e3158)) + (_e2967 * _e3164))) / _e3126);
                            let _e3176 = uniform_struct_0_0_.f15_.z;
                            let _e3181 = uniform_struct_0_0_.f16_.z;
                            let _e3187 = uniform_struct_0_0_.f17_.z;
                            let _e3193 = uniform_struct_0_0_.f18_.z;
                            let _e3195 = ((_e3193 + (((_e3093 * _e3176) + (_e3100 * _e3181)) + (_e2967 * _e3187))) / _e3126);
                            let _e3209 = ((((f32(_e3032) + 0.5f) / f32(bitcast<i32>(_e3080.x))) * 2f) + -1f);
                            let _e3214 = (1f - ((_e3095 / f32(bitcast<i32>(_e3080.y))) * 2f));
                            let _e3218 = uniform_struct_0_0_.f15_.w;
                            let _e3223 = uniform_struct_0_0_.f16_.w;
                            let _e3229 = uniform_struct_0_0_.f17_.w;
                            let _e3235 = uniform_struct_0_0_.f18_.w;
                            let _e3236 = (_e3235 + ((_e3030 * _e3229) + ((_e3218 * _e3209) + (_e3223 * _e3214))));
                            let _e3240 = select(0.000001f, _e3236, (_e3236 > 0.000001f));
                            let _e3244 = uniform_struct_0_0_.f15_.x;
                            let _e3249 = uniform_struct_0_0_.f16_.x;
                            let _e3255 = uniform_struct_0_0_.f17_.x;
                            let _e3261 = uniform_struct_0_0_.f18_.x;
                            let _e3267 = uniform_struct_0_0_.f15_.y;
                            let _e3272 = uniform_struct_0_0_.f16_.y;
                            let _e3278 = uniform_struct_0_0_.f17_.y;
                            let _e3284 = uniform_struct_0_0_.f18_.y;
                            let _e3290 = uniform_struct_0_0_.f15_.z;
                            let _e3295 = uniform_struct_0_0_.f16_.z;
                            let _e3301 = uniform_struct_0_0_.f17_.z;
                            let _e3307 = uniform_struct_0_0_.f18_.z;
                            let _e3320 = (((_e3088 / f32(bitcast<i32>(_e3080.x))) * 2f) + -1f);
                            let _e3328 = (1f - (((f32(_e3073) + 0.5f) / f32(bitcast<i32>(_e3080.y))) * 2f));
                            let _e3332 = uniform_struct_0_0_.f15_.w;
                            let _e3337 = uniform_struct_0_0_.f16_.w;
                            let _e3343 = uniform_struct_0_0_.f17_.w;
                            let _e3349 = uniform_struct_0_0_.f18_.w;
                            let _e3350 = (_e3349 + ((_e3071 * _e3343) + ((_e3332 * _e3320) + (_e3337 * _e3328))));
                            let _e3354 = select(0.000001f, _e3350, (_e3350 > 0.000001f));
                            let _e3358 = uniform_struct_0_0_.f15_.x;
                            let _e3363 = uniform_struct_0_0_.f16_.x;
                            let _e3369 = uniform_struct_0_0_.f17_.x;
                            let _e3375 = uniform_struct_0_0_.f18_.x;
                            let _e3381 = uniform_struct_0_0_.f15_.y;
                            let _e3386 = uniform_struct_0_0_.f16_.y;
                            let _e3392 = uniform_struct_0_0_.f17_.y;
                            let _e3398 = uniform_struct_0_0_.f18_.y;
                            let _e3404 = uniform_struct_0_0_.f15_.z;
                            let _e3409 = uniform_struct_0_0_.f16_.z;
                            let _e3415 = uniform_struct_0_0_.f17_.z;
                            let _e3421 = uniform_struct_0_0_.f18_.z;
                            let _e3427 = (_e3037 * (((_e3261 + (((_e3209 * _e3244) + (_e3214 * _e3249)) + (_e3030 * _e3255))) / _e3240) - _e3149));
                            let _e3428 = (_e3037 * (((_e3284 + (((_e3209 * _e3267) + (_e3214 * _e3272)) + (_e3030 * _e3278))) / _e3240) - _e3172));
                            let _e3429 = (_e3037 * (((_e3307 + (((_e3209 * _e3290) + (_e3214 * _e3295)) + (_e3030 * _e3301))) / _e3240) - _e3195));
                            let _e3433 = (_e3078 * (((_e3375 + (((_e3320 * _e3358) + (_e3328 * _e3363)) + (_e3071 * _e3369))) / _e3354) - _e3149));
                            let _e3434 = (_e3078 * (((_e3398 + (((_e3320 * _e3381) + (_e3328 * _e3386)) + (_e3071 * _e3392))) / _e3354) - _e3172));
                            let _e3435 = (_e3078 * (((_e3421 + (((_e3320 * _e3404) + (_e3328 * _e3409)) + (_e3071 * _e3415))) / _e3354) - _e3195));
                            let _e3452 = (((cross(vec3<f32>(_e3427, _e3428, _e3429), vec3<f32>(_e3433, _e3434, _e3435)).x * cross(vec3<f32>(_e3427, _e3428, _e3429), vec3<f32>(_e3433, _e3434, _e3435)).x) + (cross(vec3<f32>(_e3427, _e3428, _e3429), vec3<f32>(_e3433, _e3434, _e3435)).y * cross(vec3<f32>(_e3427, _e3428, _e3429), vec3<f32>(_e3433, _e3434, _e3435)).y)) + (cross(vec3<f32>(_e3427, _e3428, _e3429), vec3<f32>(_e3433, _e3434, _e3435)).z * cross(vec3<f32>(_e3427, _e3428, _e3429), vec3<f32>(_e3433, _e3434, _e3435)).z));
                            if (_e3452 > 0.000000000000000000000000000001f) {
                                let _e3457 = (1f / sqrt(_e3452));
                                recovered_u002e_sroa_u002e_0_u002e_1_ = (cross(vec3<f32>(_e3427, _e3428, _e3429), vec3<f32>(_e3433, _e3434, _e3435)).x * _e3457);
                                recovered_u002e_sroa_u002e_9_u002e_1_ = (cross(vec3<f32>(_e3427, _e3428, _e3429), vec3<f32>(_e3433, _e3434, _e3435)).y * _e3457);
                                recovered_u002e_sroa_u002e_11_u002e_1_ = (cross(vec3<f32>(_e3427, _e3428, _e3429), vec3<f32>(_e3433, _e3434, _e3435)).z * _e3457);
                            } else {
                                recovered_u002e_sroa_u002e_0_u002e_1_ = _e2815;
                                recovered_u002e_sroa_u002e_9_u002e_1_ = _e2819;
                                recovered_u002e_sroa_u002e_11_u002e_1_ = _e2823;
                            }
                        } else {
                            recovered_u002e_sroa_u002e_0_u002e_1_ = _e2815;
                            recovered_u002e_sroa_u002e_9_u002e_1_ = _e2819;
                            recovered_u002e_sroa_u002e_11_u002e_1_ = _e2823;
                        }
                    }
                    let _e3471 = recovered_u002e_sroa_u002e_0_u002e_1_;
                    let _e3473 = recovered_u002e_sroa_u002e_9_u002e_1_;
                    let _e3475 = recovered_u002e_sroa_u002e_11_u002e_1_;
                    let _e3480 = (dot(vec3<f32>(_e3471, _e3473, _e3475), vec3<f32>(_e2387, _e2391, _e2395)) > 0f);
                    let _e3484 = select(_e3471, -(_e3471), _e3480);
                    let _e3485 = select(_e3473, -(_e3473), _e3480);
                    let _e3486 = select(_e3475, -(_e3475), _e3480);
                    let _e3491 = ((_e2441 - _e2368) * dot(vec3<f32>(_e2387, _e2391, _e2395), vec3<f32>(_e3484, _e3485, _e3486)));
                    let _e3496 = select(0f, -(_e3491), (_e3491 < 0f));
                    let _e3500 = select(1f, _e3496, (_e3496 < 1f));
                    let _e3504 = (_e2083 + (_e3484 * _e3500));
                    let _e3505 = (_e2089 + (_e3485 * _e3500));
                    let _e3506 = (_e2095 + (_e3486 * _e3500));
                    let _e3511 = next[(0u + 9u)];
                    let _e3512 = bitcast<f32>(_e3511);
                    let _e3517 = next[(0u + 10u)];
                    let _e3518 = bitcast<f32>(_e3517);
                    let _e3523 = next[(0u + 11u)];
                    let _e3524 = bitcast<f32>(_e3523);
                    let _e3527 = dot(vec3<f32>(_e3512, _e3518, _e3524), vec3<f32>(_e3484, _e3485, _e3486));
                    let _e3539 = (1f - _e1693);
                    let _e3543 = (_e1689 * select(0f, _e3527, (_e3527 < 0f)));
                    let _e3554 = next[(0u + 13u)];
                    let _e3567 = next[(0u + 12u)];
                    let _e3573 = next[(0u + 14u)];
                    let _e3579 = next[(0u + 15u)];
                    let _e3585 = next[(0u + 16u)];
                    let _e3591 = next[(0u + 17u)];
                    let _e3597 = next[(0u + 18u)];
                    let _e3603 = next[(0u + 19u)];
                    let _e3609 = next[(0u + 20u)];
                    let _e3615 = next[(0u + 21u)];
                    let _e3621 = next[(0u + 22u)];
                    let _e3627 = next[(0u + 23u)];
                    let _e3633 = next[(0u + 24u)];
                    let _e3639 = next[(0u + 26u)];
                    let _e3645 = next[(0u + 27u)];
                    let _e3651 = next[(0u + 28u)];
                    let _e3657 = next[(0u + 29u)];
                    let _e3663 = next[(0u + 30u)];
                    let _e3669 = next[(0u + 31u)];
                    let _e3675 = next[(0u + 32u)];
                    let _e3681 = next[(0u + 33u)];
                    let _e3687 = next[(0u + 34u)];
                    let _e3693 = next[(0u + 35u)];
                    let _e3699 = next[(0u + 36u)];
                    let _e3705 = next[(0u + 37u)];
                    let _e3711 = next[(0u + 38u)];
                    let _e3717 = next[(0u + 39u)];
                    let _e3723 = next[(0u + 40u)];
                    let _e3729 = next[(0u + 41u)];
                    let _e3735 = next[(0u + 42u)];
                    let _e3741 = next[(0u + 43u)];
                    let _e3747 = next[(0u + 44u)];
                    let _e3753 = next[(0u + 45u)];
                    let _e3759 = next[(0u + 46u)];
                    let _e3765 = next[(0u + 47u)];
                    let _e3771 = next[(0u + 48u)];
                    let _e3777 = next[(0u + 49u)];
                    let _e3783 = next[(0u + 50u)];
                    let _e3789 = next[(0u + 51u)];
                    let _e3795 = next[(0u + 52u)];
                    let _e3801 = next[(0u + 53u)];
                    let _e3807 = next[(0u + 54u)];
                    let _e3813 = next[(0u + 1u)];
                    let _e3819 = next[(0u + 2u)];
                    let _e3825 = next[(0u + 3u)];
                    let _e3831 = next[(0u + 4u)];
                    let _e3837 = next[(0u + 5u)];
                    _0_ = bitcast<f32>(_e3633);
                    collided_u002e_sroa_u002e_58_u002e_1_ = bitcast<f32>(_e3627);
                    collided_u002e_sroa_u002e_55_u002e_1_ = bitcast<f32>(_e3621);
                    collided_u002e_sroa_u002e_52_u002e_1_ = bitcast<f32>(_e3615);
                    collided_u002e_sroa_u002e_49_u002e_1_ = bitcast<f32>(_e3609);
                    collided_u002e_sroa_u002e_46_u002e_1_ = bitcast<f32>(_e3603);
                    collided_u002e_sroa_u002e_43_u002e_1_ = bitcast<f32>(_e3597);
                    collided_u002e_sroa_u002e_40_u002e_1_ = bitcast<f32>(_e3591);
                    collided_u002e_sroa_u002e_37_u002e_1_ = bitcast<f32>(_e3585);
                    collided_u002e_sroa_u002e_34_u002e_1_ = bitcast<f32>(_e3579);
                    collided_u002e_sroa_u002e_31_u002e_1_ = bitcast<f32>(_e3573);
                    collided_u002e_sroa_u002e_27_u002e_1_ = bitcast<f32>(_e3554);
                    collided_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e3567);
                    collided_u002e_sroa_u002e_22_u002e_1_ = ((_e3539 * (_e3524 - (_e3486 * _e3527))) - (_e3486 * _e3543));
                    collided_u002e_sroa_u002e_21_u002e_1_ = ((_e3539 * (_e3518 - (_e3485 * _e3527))) - (_e3485 * _e3543));
                    collided_u002e_sroa_u002e_18_u002e_1_ = ((_e3539 * (_e3512 - (_e3484 * _e3527))) - (_e3484 * _e3543));
                    collided_u002e_sroa_u002e_17_u002e_1_ = _e3506;
                    collided_u002e_sroa_u002e_16_u002e_1_ = _e3505;
                    collided_u002e_sroa_u002e_13_u002e_1_ = _e3504;
                    collided_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e3837);
                    collided_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e3831);
                    collided_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e3825);
                    collided_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e3819);
                    collided_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e3813);
                    collided_u002e_sroa_u002e_64_u002e_1_ = -(dot(vec3<f32>((_e3504 - _e2375), (_e3505 - _e2379), (_e3506 - _e2383)), vec3<f32>(_e2387, _e2391, _e2395)));
                    collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e3639);
                    collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e3645);
                    collided_u002e_sroa_u002e_73_u002e_1_ = bitcast<f32>(_e3651);
                    collided_u002e_sroa_u002e_76_u002e_1_ = bitcast<f32>(_e3657);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e3663);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e3669);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e3675);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e3681);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e3687);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e3693);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_16_u002e_1_ = bitcast<f32>(_e3807);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e3699);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e3705);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e3711);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e3717);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e3723);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e3729);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e3735);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e3741);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e3747);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e3753);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e3759);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e3765);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e3771);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e3777);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e3783);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e3789);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e3795);
                    collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e3801);
                }
            } else {
                let _e3897 = next[(0u + 1u)];
                let _e3903 = next[(0u + 2u)];
                let _e3909 = next[(0u + 3u)];
                let _e3915 = next[(0u + 4u)];
                let _e3921 = next[(0u + 5u)];
                let _e3927 = next[(0u + 7u)];
                let _e3933 = next[(0u + 8u)];
                let _e3939 = next[(0u + 9u)];
                let _e3945 = next[(0u + 10u)];
                let _e3951 = next[(0u + 11u)];
                let _e3957 = next[(0u + 12u)];
                let _e3963 = next[(0u + 13u)];
                let _e3969 = next[(0u + 14u)];
                let _e3975 = next[(0u + 15u)];
                let _e3981 = next[(0u + 16u)];
                let _e3987 = next[(0u + 17u)];
                let _e3993 = next[(0u + 18u)];
                let _e3999 = next[(0u + 19u)];
                let _e4005 = next[(0u + 20u)];
                let _e4011 = next[(0u + 21u)];
                let _e4017 = next[(0u + 22u)];
                let _e4023 = next[(0u + 23u)];
                let _e4029 = next[(0u + 24u)];
                let _e4035 = next[(0u + 25u)];
                let _e4041 = next[(0u + 26u)];
                let _e4047 = next[(0u + 27u)];
                let _e4053 = next[(0u + 28u)];
                let _e4059 = next[(0u + 29u)];
                let _e4065 = next[(0u + 30u)];
                let _e4071 = next[(0u + 31u)];
                let _e4077 = next[(0u + 32u)];
                let _e4083 = next[(0u + 33u)];
                let _e4089 = next[(0u + 34u)];
                let _e4095 = next[(0u + 35u)];
                let _e4101 = next[(0u + 36u)];
                let _e4107 = next[(0u + 37u)];
                let _e4113 = next[(0u + 38u)];
                let _e4119 = next[(0u + 39u)];
                let _e4125 = next[(0u + 40u)];
                let _e4131 = next[(0u + 41u)];
                let _e4137 = next[(0u + 42u)];
                let _e4143 = next[(0u + 43u)];
                let _e4149 = next[(0u + 44u)];
                let _e4155 = next[(0u + 45u)];
                let _e4161 = next[(0u + 46u)];
                let _e4167 = next[(0u + 47u)];
                let _e4173 = next[(0u + 48u)];
                let _e4179 = next[(0u + 49u)];
                let _e4185 = next[(0u + 50u)];
                let _e4191 = next[(0u + 51u)];
                let _e4197 = next[(0u + 52u)];
                let _e4203 = next[(0u + 53u)];
                let _e4209 = next[(0u + 54u)];
                _0_ = bitcast<f32>(_e4029);
                collided_u002e_sroa_u002e_58_u002e_1_ = bitcast<f32>(_e4023);
                collided_u002e_sroa_u002e_55_u002e_1_ = bitcast<f32>(_e4017);
                collided_u002e_sroa_u002e_52_u002e_1_ = bitcast<f32>(_e4011);
                collided_u002e_sroa_u002e_49_u002e_1_ = bitcast<f32>(_e4005);
                collided_u002e_sroa_u002e_46_u002e_1_ = bitcast<f32>(_e3999);
                collided_u002e_sroa_u002e_43_u002e_1_ = bitcast<f32>(_e3993);
                collided_u002e_sroa_u002e_40_u002e_1_ = bitcast<f32>(_e3987);
                collided_u002e_sroa_u002e_37_u002e_1_ = bitcast<f32>(_e3981);
                collided_u002e_sroa_u002e_34_u002e_1_ = bitcast<f32>(_e3975);
                collided_u002e_sroa_u002e_31_u002e_1_ = bitcast<f32>(_e3969);
                collided_u002e_sroa_u002e_27_u002e_1_ = bitcast<f32>(_e3963);
                collided_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e3957);
                collided_u002e_sroa_u002e_22_u002e_1_ = bitcast<f32>(_e3951);
                collided_u002e_sroa_u002e_21_u002e_1_ = bitcast<f32>(_e3945);
                collided_u002e_sroa_u002e_18_u002e_1_ = bitcast<f32>(_e3939);
                collided_u002e_sroa_u002e_17_u002e_1_ = bitcast<f32>(_e3933);
                collided_u002e_sroa_u002e_16_u002e_1_ = bitcast<f32>(_e3927);
                collided_u002e_sroa_u002e_13_u002e_1_ = _e2083;
                collided_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e3921);
                collided_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e3915);
                collided_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e3909);
                collided_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e3903);
                collided_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e3897);
                collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e4035);
                collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e4041);
                collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e4047);
                collided_u002e_sroa_u002e_73_u002e_1_ = bitcast<f32>(_e4053);
                collided_u002e_sroa_u002e_76_u002e_1_ = bitcast<f32>(_e4059);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e4065);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e4071);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e4077);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e4083);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e4089);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e4095);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_16_u002e_1_ = bitcast<f32>(_e4209);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e4101);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e4107);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e4113);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e4119);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e4125);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e4131);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e4137);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e4143);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e4149);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e4155);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e4161);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e4167);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e4173);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e4179);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e4185);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e4191);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e4197);
                collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e4203);
            }
        } else {
            let _e4269 = next[(0u + 1u)];
            let _e4275 = next[(0u + 2u)];
            let _e4281 = next[(0u + 3u)];
            let _e4287 = next[(0u + 4u)];
            let _e4293 = next[(0u + 5u)];
            let _e4299 = next[(0u + 7u)];
            let _e4305 = next[(0u + 8u)];
            let _e4311 = next[(0u + 9u)];
            let _e4317 = next[(0u + 10u)];
            let _e4323 = next[(0u + 11u)];
            let _e4329 = next[(0u + 12u)];
            let _e4335 = next[(0u + 13u)];
            let _e4341 = next[(0u + 14u)];
            let _e4347 = next[(0u + 15u)];
            let _e4353 = next[(0u + 16u)];
            let _e4359 = next[(0u + 17u)];
            let _e4365 = next[(0u + 18u)];
            let _e4371 = next[(0u + 19u)];
            let _e4377 = next[(0u + 20u)];
            let _e4383 = next[(0u + 21u)];
            let _e4389 = next[(0u + 22u)];
            let _e4395 = next[(0u + 23u)];
            let _e4401 = next[(0u + 24u)];
            let _e4407 = next[(0u + 25u)];
            let _e4413 = next[(0u + 26u)];
            let _e4419 = next[(0u + 27u)];
            let _e4425 = next[(0u + 28u)];
            let _e4431 = next[(0u + 29u)];
            let _e4437 = next[(0u + 30u)];
            let _e4443 = next[(0u + 31u)];
            let _e4449 = next[(0u + 32u)];
            let _e4455 = next[(0u + 33u)];
            let _e4461 = next[(0u + 34u)];
            let _e4467 = next[(0u + 35u)];
            let _e4473 = next[(0u + 36u)];
            let _e4479 = next[(0u + 37u)];
            let _e4485 = next[(0u + 38u)];
            let _e4491 = next[(0u + 39u)];
            let _e4497 = next[(0u + 40u)];
            let _e4503 = next[(0u + 41u)];
            let _e4509 = next[(0u + 42u)];
            let _e4515 = next[(0u + 43u)];
            let _e4521 = next[(0u + 44u)];
            let _e4527 = next[(0u + 45u)];
            let _e4533 = next[(0u + 46u)];
            let _e4539 = next[(0u + 47u)];
            let _e4545 = next[(0u + 48u)];
            let _e4551 = next[(0u + 49u)];
            let _e4557 = next[(0u + 50u)];
            let _e4563 = next[(0u + 51u)];
            let _e4569 = next[(0u + 52u)];
            let _e4575 = next[(0u + 53u)];
            let _e4581 = next[(0u + 54u)];
            _0_ = bitcast<f32>(_e4401);
            collided_u002e_sroa_u002e_58_u002e_1_ = bitcast<f32>(_e4395);
            collided_u002e_sroa_u002e_55_u002e_1_ = bitcast<f32>(_e4389);
            collided_u002e_sroa_u002e_52_u002e_1_ = bitcast<f32>(_e4383);
            collided_u002e_sroa_u002e_49_u002e_1_ = bitcast<f32>(_e4377);
            collided_u002e_sroa_u002e_46_u002e_1_ = bitcast<f32>(_e4371);
            collided_u002e_sroa_u002e_43_u002e_1_ = bitcast<f32>(_e4365);
            collided_u002e_sroa_u002e_40_u002e_1_ = bitcast<f32>(_e4359);
            collided_u002e_sroa_u002e_37_u002e_1_ = bitcast<f32>(_e4353);
            collided_u002e_sroa_u002e_34_u002e_1_ = bitcast<f32>(_e4347);
            collided_u002e_sroa_u002e_31_u002e_1_ = bitcast<f32>(_e4341);
            collided_u002e_sroa_u002e_27_u002e_1_ = bitcast<f32>(_e4335);
            collided_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e4329);
            collided_u002e_sroa_u002e_22_u002e_1_ = bitcast<f32>(_e4323);
            collided_u002e_sroa_u002e_21_u002e_1_ = bitcast<f32>(_e4317);
            collided_u002e_sroa_u002e_18_u002e_1_ = bitcast<f32>(_e4311);
            collided_u002e_sroa_u002e_17_u002e_1_ = bitcast<f32>(_e4305);
            collided_u002e_sroa_u002e_16_u002e_1_ = bitcast<f32>(_e4299);
            collided_u002e_sroa_u002e_13_u002e_1_ = _e2083;
            collided_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e4293);
            collided_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e4287);
            collided_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e4281);
            collided_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e4275);
            collided_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e4269);
            collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e4407);
            collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e4413);
            collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e4419);
            collided_u002e_sroa_u002e_73_u002e_1_ = bitcast<f32>(_e4425);
            collided_u002e_sroa_u002e_76_u002e_1_ = bitcast<f32>(_e4431);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e4437);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e4443);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e4449);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e4455);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e4461);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e4467);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_16_u002e_1_ = bitcast<f32>(_e4581);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e4473);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e4479);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e4485);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e4491);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e4497);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e4503);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e4509);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e4515);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e4521);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e4527);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e4533);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e4539);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e4545);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e4551);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e4557);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e4563);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e4569);
            collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e4575);
        }
    }
    let _e4638 = _0_;
    let _e4640 = collided_u002e_sroa_u002e_58_u002e_1_;
    let _e4642 = collided_u002e_sroa_u002e_55_u002e_1_;
    let _e4644 = collided_u002e_sroa_u002e_52_u002e_1_;
    let _e4646 = collided_u002e_sroa_u002e_49_u002e_1_;
    let _e4648 = collided_u002e_sroa_u002e_46_u002e_1_;
    let _e4650 = collided_u002e_sroa_u002e_43_u002e_1_;
    let _e4652 = collided_u002e_sroa_u002e_40_u002e_1_;
    let _e4654 = collided_u002e_sroa_u002e_37_u002e_1_;
    let _e4656 = collided_u002e_sroa_u002e_34_u002e_1_;
    let _e4658 = collided_u002e_sroa_u002e_31_u002e_1_;
    let _e4660 = collided_u002e_sroa_u002e_27_u002e_1_;
    let _e4662 = collided_u002e_sroa_u002e_23_u002e_1_;
    let _e4664 = collided_u002e_sroa_u002e_22_u002e_1_;
    let _e4666 = collided_u002e_sroa_u002e_21_u002e_1_;
    let _e4668 = collided_u002e_sroa_u002e_18_u002e_1_;
    let _e4670 = collided_u002e_sroa_u002e_17_u002e_1_;
    let _e4672 = collided_u002e_sroa_u002e_16_u002e_1_;
    let _e4674 = collided_u002e_sroa_u002e_13_u002e_1_;
    let _e4676 = collided_u002e_sroa_u002e_12_u002e_1_;
    let _e4678 = collided_u002e_sroa_u002e_11_u002e_1_;
    let _e4680 = collided_u002e_sroa_u002e_10_u002e_1_;
    let _e4682 = collided_u002e_sroa_u002e_9_u002e_1_;
    let _e4684 = collided_u002e_sroa_u002e_8_u002e_1_;
    let _e4686 = collided_u002e_sroa_u002e_64_u002e_1_;
    let _e4688 = collided_u002e_sroa_u002e_67_u002e_1_;
    let _e4690 = collided_u002e_sroa_u002e_70_u002e_1_;
    let _e4692 = collided_u002e_sroa_u002e_73_u002e_1_;
    let _e4694 = collided_u002e_sroa_u002e_76_u002e_1_;
    let _e4696 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_0_u002e_1_;
    let _e4698 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_8_u002e_1_;
    let _e4700 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_9_u002e_1_;
    let _e4702 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_10_u002e_1_;
    let _e4704 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_11_u002e_1_;
    let _e4706 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_12_u002e_1_;
    let _e4708 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_16_u002e_1_;
    let _e4710 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_0_u002e_1_;
    let _e4712 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_8_u002e_1_;
    let _e4714 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_9_u002e_1_;
    let _e4716 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_10_u002e_1_;
    let _e4718 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_11_u002e_1_;
    let _e4720 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_13_u002e_sroa_u002e_12_u002e_1_;
    let _e4722 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_0_u002e_1_;
    let _e4724 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_8_u002e_1_;
    let _e4726 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_9_u002e_1_;
    let _e4728 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_10_u002e_1_;
    let _e4730 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_11_u002e_1_;
    let _e4732 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_14_u002e_sroa_u002e_12_u002e_1_;
    let _e4734 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_1_;
    let _e4736 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_8_u002e_1_;
    let _e4738 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_9_u002e_1_;
    let _e4740 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_10_u002e_1_;
    let _e4742 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_11_u002e_1_;
    let _e4744 = collided_u002e_sroa_u002e_79_u002e_sroa_u002e_15_u002e_sroa_u002e_12_u002e_1_;
    let _e4747 = next[0u];
    if (_e4662 < _e4660) {
        let _e4757 = uniform_struct_0_0_.f1_.y;
        let _e4770 = atomicAdd((&atomic_storage_0_3_[u32(_e4757)]), 1u);
        if (_e4770 < _e175) {
            let _e4773 = (_e4770 * 55u);
            storage_0_2_[_e4773] = _e4674;
            storage_0_2_[(_e4773 + 1u)] = _e4672;
            storage_0_2_[(_e4773 + 2u)] = _e4670;
            storage_0_2_[(_e4773 + 3u)] = _e4668;
            storage_0_2_[(_e4773 + 4u)] = _e4666;
            storage_0_2_[(_e4773 + 5u)] = _e4664;
            storage_0_2_[(_e4773 + 6u)] = _e4662;
            storage_0_2_[(_e4773 + 7u)] = _e4660;
            storage_0_2_[(_e4773 + 8u)] = _e4658;
            storage_0_2_[(_e4773 + 9u)] = _e4656;
            storage_0_2_[(_e4773 + 10u)] = _e4654;
            storage_0_2_[(_e4773 + 11u)] = _e4652;
            storage_0_2_[(_e4773 + 12u)] = _e4650;
            storage_0_2_[(_e4773 + 13u)] = _e4648;
            storage_0_2_[(_e4773 + 14u)] = _e4646;
            storage_0_2_[(_e4773 + 15u)] = _e4644;
            storage_0_2_[(_e4773 + 16u)] = _e4642;
            storage_0_2_[(_e4773 + 17u)] = _e4640;
            storage_0_2_[(_e4773 + 18u)] = _e4638;
            storage_0_2_[(_e4773 + 19u)] = _e4686;
            storage_0_2_[(_e4773 + 20u)] = _e4688;
            storage_0_2_[(_e4773 + 21u)] = _e4690;
            storage_0_2_[(_e4773 + 22u)] = _e4692;
            storage_0_2_[(_e4773 + 23u)] = _e4694;
            storage_0_2_[(_e4773 + 24u)] = bitcast<f32>(_e4747);
            storage_0_2_[(_e4773 + 25u)] = _e4684;
            storage_0_2_[(_e4773 + 26u)] = _e4682;
            storage_0_2_[(_e4773 + 27u)] = _e4680;
            storage_0_2_[(_e4773 + 28u)] = _e4678;
            storage_0_2_[(_e4773 + 29u)] = _e4676;
            storage_0_2_[(_e4773 + 30u)] = _e4708;
            storage_0_2_[(_e4773 + 31u)] = _e4696;
            storage_0_2_[(_e4773 + 32u)] = _e4698;
            storage_0_2_[(_e4773 + 33u)] = _e4700;
            storage_0_2_[(_e4773 + 34u)] = _e4702;
            storage_0_2_[(_e4773 + 35u)] = _e4704;
            storage_0_2_[(_e4773 + 36u)] = _e4706;
            storage_0_2_[(_e4773 + 37u)] = _e4710;
            storage_0_2_[(_e4773 + 38u)] = _e4712;
            storage_0_2_[(_e4773 + 39u)] = _e4714;
            storage_0_2_[(_e4773 + 40u)] = _e4716;
            storage_0_2_[(_e4773 + 41u)] = _e4718;
            storage_0_2_[(_e4773 + 42u)] = _e4720;
            storage_0_2_[(_e4773 + 43u)] = _e4722;
            storage_0_2_[(_e4773 + 44u)] = _e4724;
            storage_0_2_[(_e4773 + 45u)] = _e4726;
            storage_0_2_[(_e4773 + 46u)] = _e4728;
            storage_0_2_[(_e4773 + 47u)] = _e4730;
            storage_0_2_[(_e4773 + 48u)] = _e4732;
            storage_0_2_[(_e4773 + 49u)] = _e4734;
            storage_0_2_[(_e4773 + 50u)] = _e4736;
            storage_0_2_[(_e4773 + 51u)] = _e4738;
            storage_0_2_[(_e4773 + 52u)] = _e4740;
            storage_0_2_[(_e4773 + 53u)] = _e4742;
            storage_0_2_[(_e4773 + 54u)] = _e4744;
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_sort(@builtin(global_invocation_id) global_invocation_id_4: vec3<u32>) {
    var word_u002e_sroa_u002e_0_u002e_0_: u32;

    let _e5 = uniform_struct_0_0_.f1_.x;
    let _e13 = uniform_struct_0_0_.f1_.z;
    let _e17 = uniform_struct_0_0_.f1_.w;
    let _e19 = u32(_e17);
    let _e21 = (_e19 & 31u);
    let _e23 = (1u << _e21);
    let _e33 = (((_e23 + 4294967295u) & global_invocation_id_4.x) | ((global_invocation_id_4.x >> _e21) << ((_e19 + 1u) & 31u)));
    if (_e33 < u32(_e5)) {
    } else {
        return;
    }
    let _e42 = (_e33 * 55u);
    let _e44 = ((_e33 ^ _e23) * 55u);
    let _e49 = storage_0_2_[(_e42 + 19u)];
    let _e54 = storage_0_2_[(_e44 + 19u)];
    if ((_e33 & (1u << (u32(_e13) & 31u))) == 0u) {
        if (_e49 > _e54) {
        } else {
            return;
        }
        word_u002e_sroa_u002e_0_u002e_0_ = 0u;
        loop {
            let _e62 = word_u002e_sroa_u002e_0_u002e_0_;
            let _e63 = (_e62 + _e42);
            let _e66 = storage_0_2_[_e63];
            let _e67 = (_e62 + _e44);
            let _e70 = storage_0_2_[_e67];
            storage_0_2_[_e63] = _e70;
            storage_0_2_[_e67] = _e66;
            let _e76 = (_e62 + 1u);
            if (_e76 == 55u) {
                break;
            } else {
                word_u002e_sroa_u002e_0_u002e_0_ = _e76;
                continue;
            }
        }
    } else {
        if (_e49 < _e54) {
        } else {
            return;
        }
        word_u002e_sroa_u002e_0_u002e_0_ = 0u;
        loop {
            let _e84 = word_u002e_sroa_u002e_0_u002e_0_;
            let _e85 = (_e84 + _e42);
            let _e88 = storage_0_2_[_e85];
            let _e89 = (_e84 + _e44);
            let _e92 = storage_0_2_[_e89];
            storage_0_2_[_e85] = _e92;
            storage_0_2_[_e89] = _e88;
            let _e98 = (_e84 + 1u);
            if (_e98 == 55u) {
                break;
            } else {
                word_u002e_sroa_u002e_0_u002e_0_ = _e98;
                continue;
            }
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_spawn(@builtin(global_invocation_id) global_invocation_id_5: vec3<u32>) {
    var _80_: array<u32, 55>;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_16_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_16_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_16_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_direction_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_direction_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_direction_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_offset_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_offset_u002e_sroa_u002e_6_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_offset_u002e_sroa_u002e_9_u002e_0_: f32;
    var desc: array<u32, 66>;

    let _e11 = uniform_struct_0_0_.f0_.y;
    let _e15 = uniform_struct_0_0_.f0_.z;
    let _e19 = uniform_struct_0_0_.f0_.w;
    let _e23 = uniform_struct_0_0_.f27_.x;
    let _e39 = uniform_struct_0_0_.f22_.x;
    let _e43 = uniform_struct_0_0_.f22_.y;
    let _e47 = uniform_struct_0_0_.f22_.z;
    let _e55 = uniform_struct_0_0_.f6_.x;
    let _e59 = uniform_struct_0_0_.f6_.y;
    let _e63 = uniform_struct_0_0_.f6_.z;
    let _e67 = uniform_struct_0_0_.f6_.w;
    let _e71 = uniform_struct_0_0_.f8_.x;
    let _e75 = uniform_struct_0_0_.f8_.y;
    let _e79 = uniform_struct_0_0_.f8_.z;
    let _e87 = uniform_struct_0_0_.f3_.x;
    let _e91 = uniform_struct_0_0_.f3_.y;
    let _e95 = uniform_struct_0_0_.f3_.z;
    let _e99 = uniform_struct_0_0_.f3_.w;
    let _e107 = uniform_struct_0_0_.f2_.y;
    let _e111 = uniform_struct_0_0_.f2_.z;
    let _e115 = uniform_struct_0_0_.f2_.w;
    let _e119 = uniform_struct_0_0_.f9_.x;
    let _e123 = uniform_struct_0_0_.f9_.y;
    let _e127 = uniform_struct_0_0_.f9_.z;
    let _e131 = uniform_struct_0_0_.f9_.w;
    let _e135 = uniform_struct_0_0_.f10_.x;
    let _e139 = uniform_struct_0_0_.f10_.y;
    let _e143 = uniform_struct_0_0_.f10_.z;
    let _e147 = uniform_struct_0_0_.f10_.w;
    let _e151 = uniform_struct_0_0_.f7_.x;
    let _e163 = uniform_struct_0_0_.f7_.w;
    let _e167 = uniform_struct_0_0_.f26_.x;
    let _e171 = uniform_struct_0_0_.f26_.y;
    let _e183 = uniform_struct_0_0_.f28_.x;
    let _e187 = uniform_struct_0_0_.f28_.y;
    let _e191 = uniform_struct_0_0_.f28_.z;
    let _e195 = uniform_struct_0_0_.f28_.w;
    let _e199 = uniform_struct_0_0_.f29_.x;
    let _e215 = uniform_struct_0_0_.f19_.x;
    let _e219 = uniform_struct_0_0_.f19_.y;
    let _e223 = uniform_struct_0_0_.f19_.z;
    let _e227 = uniform_struct_0_0_.f19_.w;
    let _e231 = uniform_struct_0_0_.f20_.x;
    let _e235 = uniform_struct_0_0_.f20_.y;
    if (global_invocation_id_5.x < u32(_e11)) {
    } else {
        return;
    }
    let _e253 = uniform_struct_0_0_.f1_.y;
    let _e266 = atomicAdd((&atomic_storage_0_3_[u32(_e253)]), 0u);
    let _e269 = ((global_invocation_id_5.x + bitcast<u32>(_e23)) + _e266);
    let _e273 = uniform_struct_0_0_.f1_.x;
    if (_e269 < u32(_e273)) {
    } else {
        return;
    }
    let _e289 = (global_invocation_id_5.x + bitcast<u32>(_e15));
    let _e294 = uniform_struct_0_0_.f31_.x;
    let _e310 = uniform_struct_0_0_.f32_.x;
    let _e314 = uniform_struct_0_0_.f32_.y;
    let _e318 = uniform_struct_0_0_.f32_.z;
    let _e322 = uniform_struct_0_0_.f32_.w;
    let _e326 = uniform_struct_0_0_.f33_.x;
    let _e330 = uniform_struct_0_0_.f33_.y;
    let _e342 = uniform_struct_0_0_.f34_.x;
    let _e346 = uniform_struct_0_0_.f34_.y;
    let _e350 = uniform_struct_0_0_.f34_.z;
    let _e354 = uniform_struct_0_0_.f34_.w;
    let _e358 = uniform_struct_0_0_.f35_.x;
    let _e362 = uniform_struct_0_0_.f35_.y;
    let _e374 = uniform_struct_0_0_.f36_.x;
    let _e378 = uniform_struct_0_0_.f36_.y;
    let _e382 = uniform_struct_0_0_.f36_.z;
    let _e386 = uniform_struct_0_0_.f36_.w;
    let _e390 = uniform_struct_0_0_.f37_.x;
    let _e394 = uniform_struct_0_0_.f37_.y;
    let _e406 = uniform_struct_0_0_.f38_.x;
    let _e410 = uniform_struct_0_0_.f38_.y;
    let _e414 = uniform_struct_0_0_.f38_.z;
    let _e418 = uniform_struct_0_0_.f38_.w;
    let _e422 = uniform_struct_0_0_.f39_.x;
    let _e426 = uniform_struct_0_0_.f39_.y;
    desc[(0u + 8u)] = bitcast<u32>(_e19);
    desc[(0u + 9u)] = bitcast<u32>(_e39);
    desc[(0u + 10u)] = bitcast<u32>(_e43);
    desc[(0u + 11u)] = bitcast<u32>(_e47);
    desc[(0u + 12u)] = u32(_e67);
    desc[(0u + 13u)] = bitcast<u32>(_e55);
    desc[(0u + 14u)] = bitcast<u32>(_e59);
    desc[(0u + 15u)] = bitcast<u32>(_e63);
    desc[(0u + 16u)] = bitcast<u32>(_e71);
    desc[(0u + 17u)] = bitcast<u32>(_e75);
    desc[(0u + 18u)] = bitcast<u32>(_e79);
    desc[(0u + 19u)] = bitcast<u32>(_e115);
    desc[(0u + 20u)] = bitcast<u32>(_e87);
    desc[(0u + 21u)] = bitcast<u32>(_e91);
    desc[(0u + 22u)] = bitcast<u32>(_e107);
    desc[(0u + 23u)] = bitcast<u32>(_e111);
    desc[(0u + 24u)] = bitcast<u32>(_e95);
    desc[(0u + 25u)] = bitcast<u32>(_e99);
    desc[0u] = bitcast<u32>(_e119);
    desc[(0u + 1u)] = bitcast<u32>(_e123);
    desc[(0u + 2u)] = bitcast<u32>(_e127);
    desc[(0u + 3u)] = bitcast<u32>(_e131);
    desc[(0u + 4u)] = bitcast<u32>(_e135);
    desc[(0u + 5u)] = bitcast<u32>(_e139);
    desc[(0u + 6u)] = bitcast<u32>(_e143);
    desc[(0u + 7u)] = bitcast<u32>(_e147);
    desc[(0u + 26u)] = bitcast<u32>(_e163);
    desc[(0u + 27u)] = bitcast<u32>(_e151);
    desc[(0u + 28u)] = bitcast<u32>(_e167);
    desc[(0u + 29u)] = bitcast<u32>(_e171);
    desc[(0u + 30u)] = bitcast<u32>(_e183);
    desc[(0u + 31u)] = bitcast<u32>(_e187);
    desc[(0u + 32u)] = bitcast<u32>(_e199);
    desc[(0u + 33u)] = bitcast<u32>(_e191);
    desc[(0u + 34u)] = bitcast<u32>(_e195);
    desc[(0u + 35u)] = bitcast<u32>(_e310);
    desc[(0u + 36u)] = bitcast<u32>(_e314);
    desc[(0u + 37u)] = bitcast<u32>(_e318);
    desc[(0u + 38u)] = bitcast<u32>(_e322);
    desc[(0u + 39u)] = bitcast<u32>(_e326);
    desc[(0u + 40u)] = bitcast<u32>(_e330);
    desc[(0u + 41u)] = bitcast<u32>(_e342);
    desc[(0u + 42u)] = bitcast<u32>(_e346);
    desc[(0u + 43u)] = bitcast<u32>(_e350);
    desc[(0u + 44u)] = bitcast<u32>(_e354);
    desc[(0u + 45u)] = bitcast<u32>(_e358);
    desc[(0u + 46u)] = bitcast<u32>(_e362);
    desc[(0u + 47u)] = bitcast<u32>(_e374);
    desc[(0u + 48u)] = bitcast<u32>(_e378);
    desc[(0u + 49u)] = bitcast<u32>(_e382);
    desc[(0u + 50u)] = bitcast<u32>(_e386);
    desc[(0u + 51u)] = bitcast<u32>(_e390);
    desc[(0u + 52u)] = bitcast<u32>(_e394);
    desc[(0u + 53u)] = bitcast<u32>(_e406);
    desc[(0u + 54u)] = bitcast<u32>(_e410);
    desc[(0u + 55u)] = bitcast<u32>(_e414);
    desc[(0u + 56u)] = bitcast<u32>(_e418);
    desc[(0u + 57u)] = bitcast<u32>(_e422);
    desc[(0u + 58u)] = bitcast<u32>(_e426);
    desc[(0u + 59u)] = bitcast<u32>(_e294);
    desc[(0u + 60u)] = bitcast<u32>(_e215);
    desc[(0u + 61u)] = bitcast<u32>(_e219);
    desc[(0u + 62u)] = bitcast<u32>(_e223);
    desc[(0u + 63u)] = bitcast<u32>(_e227);
    desc[(0u + 64u)] = bitcast<u32>(_e231);
    desc[(0u + 65u)] = bitcast<u32>(_e235);
    let _e763 = (_e269 * 55u);
    let _e768 = desc[(0u + 8u)];
    let _e770 = (_e289 << 4u);
    let _e772 = (_e770 + 2654435769u);
    let _e777 = (((_e772 >> 16u) ^ _e772) * 2146121005u);
    let _e782 = (((_e777 >> 15u) ^ _e777) * 2221713035u);
    let _e786 = (((_e782 >> 16u) ^ _e782) ^ _e768);
    let _e791 = (((_e786 >> 16u) ^ _e786) * 2146121005u);
    let _e796 = (((_e791 >> 15u) ^ _e791) * 2221713035u);
    let _e804 = (f32(((_e796 >> 24u) ^ (_e796 >> 8u))) * 0.000000059604645f);
    let _e806 = (_e770 + 2654435770u);
    let _e811 = (((_e806 >> 16u) ^ _e806) * 2146121005u);
    let _e816 = (((_e811 >> 15u) ^ _e811) * 2221713035u);
    let _e820 = (((_e816 >> 16u) ^ _e816) ^ _e768);
    let _e825 = (((_e820 >> 16u) ^ _e820) * 2146121005u);
    let _e830 = (((_e825 >> 15u) ^ _e825) * 2221713035u);
    let _e838 = (f32(((_e830 >> 24u) ^ (_e830 >> 8u))) * 0.000000059604645f);
    let _e840 = (_e770 + 2654435771u);
    let _e845 = (((_e840 >> 16u) ^ _e840) * 2146121005u);
    let _e850 = (((_e845 >> 15u) ^ _e845) * 2221713035u);
    let _e854 = (((_e850 >> 16u) ^ _e850) ^ _e768);
    let _e859 = (((_e854 >> 16u) ^ _e854) * 2146121005u);
    let _e864 = (((_e859 >> 15u) ^ _e859) * 2221713035u);
    let _e872 = (f32(((_e864 >> 24u) ^ (_e864 >> 8u))) * 0.000000059604645f);
    let _e874 = (_e770 + 2654435772u);
    let _e879 = (((_e874 >> 16u) ^ _e874) * 2146121005u);
    let _e884 = (((_e879 >> 15u) ^ _e879) * 2221713035u);
    let _e888 = (((_e884 >> 16u) ^ _e884) ^ _e768);
    let _e893 = (((_e888 >> 16u) ^ _e888) * 2146121005u);
    let _e898 = (((_e893 >> 15u) ^ _e893) * 2221713035u);
    let _e906 = (f32(((_e898 >> 24u) ^ (_e898 >> 8u))) * 0.000000059604645f);
    let _e911 = desc[(0u + 12u)];
    let _e916 = desc[(0u + 13u)];
    let _e917 = bitcast<f32>(_e916);
    switch _e911 {
        case 1u: {
            let _e921 = ((_e804 * 2f) + -1f);
            let _e925 = ((_e838 * 2f) + -1f);
            let _e929 = ((_e872 * 2f) + -1f);
            if (((_e929 * _e929) + ((_e921 * _e921) + (_e925 * _e925))) > 0.000000000001f) {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_16_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e921, _e925, _e929)).x;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_16_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e921, _e925, _e929)).y;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_16_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e921, _e925, _e929)).z;
            } else {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_16_u002e_sroa_u002e_0_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_16_u002e_sroa_u002e_5_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_16_u002e_sroa_u002e_7_u002e_0_ = 0f;
            }
            let _e956 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_16_u002e_sroa_u002e_0_u002e_0_;
            let _e958 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_16_u002e_sroa_u002e_5_u002e_0_;
            let _e960 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_16_u002e_sroa_u002e_7_u002e_0_;
            let _e961 = (_e917 * _e906);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = (_e961 * _e960);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = (_e961 * _e958);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e961 * _e956);
        }
        case 2u: {
            let _e972 = desc[(0u + 15u)];
            let _e978 = desc[(0u + 14u)];
            let _e981 = (_e770 + 2654435774u);
            let _e986 = (((_e981 >> 16u) ^ _e981) * 2146121005u);
            let _e991 = (((_e986 >> 15u) ^ _e986) * 2221713035u);
            let _e995 = (((_e991 >> 16u) ^ _e991) ^ _e768);
            let _e1000 = (((_e995 >> 16u) ^ _e995) * 2146121005u);
            let _e1005 = (((_e1000 >> 15u) ^ _e1000) * 2221713035u);
            let _e1015 = (_e770 + 2654435773u);
            let _e1020 = (((_e1015 >> 16u) ^ _e1015) * 2146121005u);
            let _e1025 = (((_e1020 >> 15u) ^ _e1020) * 2221713035u);
            let _e1029 = (((_e1025 >> 16u) ^ _e1025) ^ _e768);
            let _e1034 = (((_e1029 >> 16u) ^ _e1029) * 2146121005u);
            let _e1039 = (((_e1034 >> 15u) ^ _e1034) * 2221713035u);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = ((((f32(((_e1005 >> 24u) ^ (_e1005 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e972));
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = ((((f32(((_e1039 >> 24u) ^ (_e1039 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e978));
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e917 * ((_e906 * 2f) + -1f));
        }
        default: {
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    }
    let _e1073 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_offset_u002e_sroa_u002e_9_u002e_0_;
    let _e1075 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_offset_u002e_sroa_u002e_6_u002e_0_;
    let _e1077 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_offset_u002e_sroa_u002e_0_u002e_0_;
    let _e1094 = desc[(0u + 19u)];
    let _e1097 = (1f - bitcast<f32>(_e1094));
    let _e1102 = desc[(0u + 16u)];
    let _e1108 = desc[(0u + 17u)];
    let _e1114 = desc[(0u + 18u)];
    let _e1119 = (bitcast<f32>(_e1102) + (((_e804 * 2f) + -1f) * _e1097));
    let _e1120 = (bitcast<f32>(_e1108) + (((_e838 * 2f) + -1f) * _e1097));
    let _e1121 = ((((_e872 * 2f) + -1f) * _e1097) + bitcast<f32>(_e1114));
    if ((((_e1119 * _e1119) + (_e1120 * _e1120)) + (_e1121 * _e1121)) > 0.000000000001f) {
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e1119, _e1120, _e1121)).x;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e1119, _e1120, _e1121)).y;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e1119, _e1120, _e1121)).z;
    } else {
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = 0f;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = 0f;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = 0f;
    }
    let _e1148 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_direction_u002e_sroa_u002e_0_u002e_0_;
    let _e1150 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_direction_u002e_sroa_u002e_5_u002e_0_;
    let _e1152 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_173_u002e_direction_u002e_sroa_u002e_7_u002e_0_;
    let _e1154 = (_e770 + 2654435778u);
    let _e1159 = (((_e1154 >> 16u) ^ _e1154) * 2146121005u);
    let _e1164 = (((_e1159 >> 15u) ^ _e1159) * 2221713035u);
    let _e1168 = (((_e1164 >> 16u) ^ _e1164) ^ _e768);
    let _e1173 = (((_e1168 >> 16u) ^ _e1168) * 2146121005u);
    let _e1178 = (((_e1173 >> 15u) ^ _e1173) * 2221713035u);
    let _e1188 = (_e770 + 2654435777u);
    let _e1193 = (((_e1188 >> 16u) ^ _e1188) * 2146121005u);
    let _e1198 = (((_e1193 >> 15u) ^ _e1193) * 2221713035u);
    let _e1202 = (((_e1198 >> 16u) ^ _e1198) ^ _e768);
    let _e1207 = (((_e1202 >> 16u) ^ _e1202) * 2146121005u);
    let _e1212 = (((_e1207 >> 15u) ^ _e1207) * 2221713035u);
    let _e1222 = (_e770 + 2654435776u);
    let _e1227 = (((_e1222 >> 16u) ^ _e1222) * 2146121005u);
    let _e1232 = (((_e1227 >> 15u) ^ _e1227) * 2221713035u);
    let _e1236 = (((_e1232 >> 16u) ^ _e1232) ^ _e768);
    let _e1241 = (((_e1236 >> 16u) ^ _e1236) * 2146121005u);
    let _e1246 = (((_e1241 >> 15u) ^ _e1241) * 2221713035u);
    let _e1256 = (_e770 + 2654435775u);
    let _e1261 = (((_e1256 >> 16u) ^ _e1256) * 2146121005u);
    let _e1266 = (((_e1261 >> 15u) ^ _e1261) * 2221713035u);
    let _e1270 = (((_e1266 >> 16u) ^ _e1266) ^ _e768);
    let _e1275 = (((_e1270 >> 16u) ^ _e1270) * 2146121005u);
    let _e1280 = (((_e1275 >> 15u) ^ _e1275) * 2221713035u);
    let _e1293 = desc[(0u + 20u)];
    let _e1299 = desc[(0u + 21u)];
    let _e1301 = mix(bitcast<f32>(_e1293), bitcast<f32>(_e1299), (f32(((_e1280 >> 24u) ^ (_e1280 >> 8u))) * 0.000000059604645f));
    let _e1306 = desc[(0u + 22u)];
    let _e1312 = desc[(0u + 23u)];
    let _e1319 = desc[(0u + 29u)];
    let _e1320 = bitcast<f32>(_e1319);
    let _e1331 = desc[(0u + 9u)];
    let _e1337 = desc[(0u + 10u)];
    let _e1343 = desc[(0u + 11u)];
    let _e1345 = (_e1077 + bitcast<f32>(_e1331));
    let _e1346 = (_e1075 + bitcast<f32>(_e1337));
    let _e1347 = (_e1073 + bitcast<f32>(_e1343));
    let _e1355 = desc[(0u + 24u)];
    let _e1361 = desc[(0u + 25u)];
    let _e1365 = desc[0u];
    let _e1371 = desc[(0u + 1u)];
    let _e1377 = desc[(0u + 2u)];
    let _e1383 = desc[(0u + 3u)];
    let _e1389 = desc[(0u + 4u)];
    let _e1395 = desc[(0u + 5u)];
    let _e1401 = desc[(0u + 6u)];
    let _e1407 = desc[(0u + 7u)];
    let _e1413 = desc[(0u + 60u)];
    let _e1419 = desc[(0u + 61u)];
    let _e1425 = desc[(0u + 62u)];
    let _e1431 = desc[(0u + 63u)];
    let _e1437 = desc[(0u + 64u)];
    let _e1443 = desc[(0u + 65u)];
    let _e1456 = desc[(0u + 26u)];
    let _e1462 = desc[(0u + 27u)];
    let _e1468 = desc[(0u + 28u)];
    let _e1475 = desc[(0u + 30u)];
    let _e1481 = desc[(0u + 31u)];
    let _e1487 = desc[(0u + 32u)];
    let _e1493 = desc[(0u + 33u)];
    let _e1499 = desc[(0u + 34u)];
    let _e1502 = (0u + 35u);
    let _e1504 = (0u + 30u);
    let _e1507 = desc[_e1502];
    _80_[_e1504] = _e1507;
    let _e1514 = desc[(_e1502 + 1u)];
    _80_[(_e1504 + 1u)] = _e1514;
    let _e1523 = desc[(_e1502 + 2u)];
    _80_[(_e1504 + 2u)] = _e1523;
    let _e1532 = desc[(_e1502 + 3u)];
    _80_[(_e1504 + 3u)] = _e1532;
    let _e1541 = desc[(_e1502 + 4u)];
    _80_[(_e1504 + 4u)] = _e1541;
    let _e1550 = desc[(_e1502 + 5u)];
    _80_[(_e1504 + 5u)] = _e1550;
    let _e1559 = desc[(_e1502 + 6u)];
    _80_[(_e1504 + 6u)] = _e1559;
    let _e1568 = desc[(_e1502 + 7u)];
    _80_[(_e1504 + 7u)] = _e1568;
    let _e1577 = desc[(_e1502 + 8u)];
    _80_[(_e1504 + 8u)] = _e1577;
    let _e1586 = desc[(_e1502 + 9u)];
    _80_[(_e1504 + 9u)] = _e1586;
    let _e1595 = desc[(_e1502 + 10u)];
    _80_[(_e1504 + 10u)] = _e1595;
    let _e1604 = desc[(_e1502 + 11u)];
    _80_[(_e1504 + 11u)] = _e1604;
    let _e1613 = desc[(_e1502 + 12u)];
    _80_[(_e1504 + 12u)] = _e1613;
    let _e1622 = desc[(_e1502 + 13u)];
    _80_[(_e1504 + 13u)] = _e1622;
    let _e1631 = desc[(_e1502 + 14u)];
    _80_[(_e1504 + 14u)] = _e1631;
    let _e1640 = desc[(_e1502 + 15u)];
    _80_[(_e1504 + 15u)] = _e1640;
    let _e1649 = desc[(_e1502 + 16u)];
    _80_[(_e1504 + 16u)] = _e1649;
    let _e1658 = desc[(_e1502 + 17u)];
    _80_[(_e1504 + 17u)] = _e1658;
    let _e1667 = desc[(_e1502 + 18u)];
    _80_[(_e1504 + 18u)] = _e1667;
    let _e1676 = desc[(_e1502 + 19u)];
    _80_[(_e1504 + 19u)] = _e1676;
    let _e1685 = desc[(_e1502 + 20u)];
    _80_[(_e1504 + 20u)] = _e1685;
    let _e1694 = desc[(_e1502 + 21u)];
    _80_[(_e1504 + 21u)] = _e1694;
    let _e1703 = desc[(_e1502 + 22u)];
    _80_[(_e1504 + 22u)] = _e1703;
    let _e1712 = desc[(_e1502 + 23u)];
    _80_[(_e1504 + 23u)] = _e1712;
    let _e1721 = desc[(_e1502 + 24u)];
    _80_[(_e1504 + 24u)] = _e1721;
    _80_[(0u + 6u)] = bitcast<u32>(_e1345);
    _80_[(0u + 7u)] = bitcast<u32>(_e1346);
    _80_[(0u + 8u)] = bitcast<u32>(_e1347);
    _80_[(0u + 9u)] = bitcast<u32>((_e1148 * _e1301));
    _80_[(0u + 10u)] = bitcast<u32>((_e1150 * _e1301));
    _80_[(0u + 11u)] = bitcast<u32>((_e1152 * _e1301));
    _80_[(0u + 12u)] = bitcast<u32>(0f);
    _80_[(0u + 13u)] = bitcast<u32>(mix(bitcast<f32>(_e1306), bitcast<f32>(_e1312), (f32(((_e1246 >> 24u) ^ (_e1246 >> 8u))) * 0.000000059604645f)));
    _80_[(0u + 14u)] = bitcast<u32>(bitcast<f32>(_e1355));
    _80_[(0u + 15u)] = bitcast<u32>(bitcast<f32>(_e1361));
    _80_[(0u + 16u)] = bitcast<u32>(bitcast<f32>(_e1365));
    _80_[(0u + 17u)] = bitcast<u32>(bitcast<f32>(_e1371));
    _80_[(0u + 18u)] = bitcast<u32>(bitcast<f32>(_e1377));
    _80_[(0u + 19u)] = bitcast<u32>(bitcast<f32>(_e1383));
    _80_[(0u + 20u)] = bitcast<u32>(bitcast<f32>(_e1389));
    _80_[(0u + 21u)] = bitcast<u32>(bitcast<f32>(_e1395));
    _80_[(0u + 22u)] = bitcast<u32>(bitcast<f32>(_e1401));
    _80_[(0u + 23u)] = bitcast<u32>(bitcast<f32>(_e1407));
    _80_[(0u + 24u)] = _e289;
    _80_[(0u + 25u)] = bitcast<u32>(-(dot(vec3<f32>((_e1345 - bitcast<f32>(_e1413)), (_e1346 - bitcast<f32>(_e1419)), (_e1347 - bitcast<f32>(_e1425))), vec3<f32>(bitcast<f32>(_e1431), bitcast<f32>(_e1437), bitcast<f32>(_e1443)))));
    _80_[(0u + 26u)] = bitcast<u32>(bitcast<f32>(_e1456));
    _80_[(0u + 27u)] = bitcast<u32>(bitcast<f32>(_e1462));
    _80_[(0u + 28u)] = bitcast<u32>(select(0f, ((f32(((_e1212 >> 24u) ^ (_e1212 >> 8u))) * 0.000000059604645f) * 6.2831855f), (_e1320 > 0f)));
    _80_[(0u + 29u)] = bitcast<u32>(mix(bitcast<f32>(_e1468), _e1320, (f32(((_e1178 >> 24u) ^ (_e1178 >> 8u))) * 0.000000059604645f)));
    _80_[0u] = bitcast<u32>(0f);
    _80_[(0u + 1u)] = bitcast<u32>(bitcast<f32>(_e1475));
    _80_[(0u + 2u)] = bitcast<u32>(bitcast<f32>(_e1481));
    _80_[(0u + 3u)] = bitcast<u32>(bitcast<f32>(_e1487));
    _80_[(0u + 4u)] = bitcast<u32>(bitcast<f32>(_e1493));
    _80_[(0u + 5u)] = bitcast<u32>(bitcast<f32>(_e1499));
    let _e1879 = _80_[(0u + 6u)];
    storage_0_2_[_e763] = bitcast<f32>(_e1879);
    let _e1889 = _80_[(0u + 7u)];
    storage_0_2_[(_e763 + 1u)] = bitcast<f32>(_e1889);
    let _e1899 = _80_[(0u + 8u)];
    storage_0_2_[(_e763 + 2u)] = bitcast<f32>(_e1899);
    let _e1909 = _80_[(0u + 9u)];
    storage_0_2_[(_e763 + 3u)] = bitcast<f32>(_e1909);
    let _e1919 = _80_[(0u + 10u)];
    storage_0_2_[(_e763 + 4u)] = bitcast<f32>(_e1919);
    let _e1929 = _80_[(0u + 11u)];
    storage_0_2_[(_e763 + 5u)] = bitcast<f32>(_e1929);
    let _e1939 = _80_[(0u + 12u)];
    storage_0_2_[(_e763 + 6u)] = bitcast<f32>(_e1939);
    let _e1949 = _80_[(0u + 13u)];
    storage_0_2_[(_e763 + 7u)] = bitcast<f32>(_e1949);
    let _e1959 = _80_[(0u + 14u)];
    storage_0_2_[(_e763 + 8u)] = bitcast<f32>(_e1959);
    let _e1969 = _80_[(0u + 15u)];
    storage_0_2_[(_e763 + 9u)] = bitcast<f32>(_e1969);
    let _e1979 = _80_[(0u + 16u)];
    storage_0_2_[(_e763 + 10u)] = bitcast<f32>(_e1979);
    let _e1989 = _80_[(0u + 17u)];
    storage_0_2_[(_e763 + 11u)] = bitcast<f32>(_e1989);
    let _e1999 = _80_[(0u + 18u)];
    storage_0_2_[(_e763 + 12u)] = bitcast<f32>(_e1999);
    let _e2009 = _80_[(0u + 19u)];
    storage_0_2_[(_e763 + 13u)] = bitcast<f32>(_e2009);
    let _e2019 = _80_[(0u + 20u)];
    storage_0_2_[(_e763 + 14u)] = bitcast<f32>(_e2019);
    let _e2029 = _80_[(0u + 21u)];
    storage_0_2_[(_e763 + 15u)] = bitcast<f32>(_e2029);
    let _e2039 = _80_[(0u + 22u)];
    storage_0_2_[(_e763 + 16u)] = bitcast<f32>(_e2039);
    let _e2049 = _80_[(0u + 23u)];
    storage_0_2_[(_e763 + 17u)] = bitcast<f32>(_e2049);
    let _e2059 = _80_[(0u + 24u)];
    storage_0_2_[(_e763 + 18u)] = bitcast<f32>(_e2059);
    let _e2069 = _80_[(0u + 25u)];
    storage_0_2_[(_e763 + 19u)] = bitcast<f32>(_e2069);
    let _e2079 = _80_[(0u + 26u)];
    storage_0_2_[(_e763 + 20u)] = bitcast<f32>(_e2079);
    let _e2089 = _80_[(0u + 27u)];
    storage_0_2_[(_e763 + 21u)] = bitcast<f32>(_e2089);
    let _e2099 = _80_[(0u + 28u)];
    storage_0_2_[(_e763 + 22u)] = bitcast<f32>(_e2099);
    let _e2109 = _80_[(0u + 29u)];
    storage_0_2_[(_e763 + 23u)] = bitcast<f32>(_e2109);
    let _e2117 = _80_[0u];
    storage_0_2_[(_e763 + 24u)] = bitcast<f32>(_e2117);
    let _e2127 = _80_[(0u + 1u)];
    storage_0_2_[(_e763 + 25u)] = bitcast<f32>(_e2127);
    let _e2137 = _80_[(0u + 2u)];
    storage_0_2_[(_e763 + 26u)] = bitcast<f32>(_e2137);
    let _e2147 = _80_[(0u + 3u)];
    storage_0_2_[(_e763 + 27u)] = bitcast<f32>(_e2147);
    let _e2157 = _80_[(0u + 4u)];
    storage_0_2_[(_e763 + 28u)] = bitcast<f32>(_e2157);
    let _e2167 = _80_[(0u + 5u)];
    storage_0_2_[(_e763 + 29u)] = bitcast<f32>(_e2167);
    let _e2175 = _80_[(0u + 30u)];
    let _e2181 = _80_[(0u + 31u)];
    let _e2187 = _80_[(0u + 32u)];
    let _e2193 = _80_[(0u + 33u)];
    let _e2199 = _80_[(0u + 34u)];
    let _e2205 = _80_[(0u + 35u)];
    let _e2211 = _80_[(0u + 36u)];
    let _e2217 = _80_[(0u + 37u)];
    let _e2223 = _80_[(0u + 38u)];
    let _e2229 = _80_[(0u + 39u)];
    let _e2235 = _80_[(0u + 40u)];
    let _e2241 = _80_[(0u + 41u)];
    let _e2247 = _80_[(0u + 42u)];
    let _e2253 = _80_[(0u + 43u)];
    let _e2259 = _80_[(0u + 44u)];
    let _e2265 = _80_[(0u + 45u)];
    let _e2271 = _80_[(0u + 46u)];
    let _e2277 = _80_[(0u + 47u)];
    let _e2283 = _80_[(0u + 48u)];
    let _e2289 = _80_[(0u + 49u)];
    let _e2295 = _80_[(0u + 50u)];
    let _e2301 = _80_[(0u + 51u)];
    let _e2307 = _80_[(0u + 52u)];
    let _e2313 = _80_[(0u + 53u)];
    let _e2319 = _80_[(0u + 54u)];
    storage_0_2_[(_e763 + 30u)] = bitcast<f32>(_e2319);
    storage_0_2_[(_e763 + 31u)] = bitcast<f32>(_e2175);
    storage_0_2_[(_e763 + 32u)] = bitcast<f32>(_e2181);
    storage_0_2_[(_e763 + 33u)] = bitcast<f32>(_e2187);
    storage_0_2_[(_e763 + 34u)] = bitcast<f32>(_e2193);
    storage_0_2_[(_e763 + 35u)] = bitcast<f32>(_e2199);
    storage_0_2_[(_e763 + 36u)] = bitcast<f32>(_e2205);
    storage_0_2_[(_e763 + 37u)] = bitcast<f32>(_e2211);
    storage_0_2_[(_e763 + 38u)] = bitcast<f32>(_e2217);
    storage_0_2_[(_e763 + 39u)] = bitcast<f32>(_e2223);
    storage_0_2_[(_e763 + 40u)] = bitcast<f32>(_e2229);
    storage_0_2_[(_e763 + 41u)] = bitcast<f32>(_e2235);
    storage_0_2_[(_e763 + 42u)] = bitcast<f32>(_e2241);
    storage_0_2_[(_e763 + 43u)] = bitcast<f32>(_e2247);
    storage_0_2_[(_e763 + 44u)] = bitcast<f32>(_e2253);
    storage_0_2_[(_e763 + 45u)] = bitcast<f32>(_e2259);
    storage_0_2_[(_e763 + 46u)] = bitcast<f32>(_e2265);
    storage_0_2_[(_e763 + 47u)] = bitcast<f32>(_e2271);
    storage_0_2_[(_e763 + 48u)] = bitcast<f32>(_e2277);
    storage_0_2_[(_e763 + 49u)] = bitcast<f32>(_e2283);
    storage_0_2_[(_e763 + 50u)] = bitcast<f32>(_e2289);
    storage_0_2_[(_e763 + 51u)] = bitcast<f32>(_e2295);
    storage_0_2_[(_e763 + 52u)] = bitcast<f32>(_e2301);
    storage_0_2_[(_e763 + 53u)] = bitcast<f32>(_e2307);
    storage_0_2_[(_e763 + 54u)] = bitcast<f32>(_e2313);
    return;
}

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @builtin(sample_index) sample_index: u32, @location(0) uv: vec2<f32>, @location(1) in1_: vec4<f32>, @location(2) in2_: vec4<f32>) -> @location(0) vec4<f32> {
    var _0_u002e_sroa_u002e_0_u002e_0_5: f32;
    var fragment_out: vec4<f32>;
    var x_u002e_sroa_u002e_0_u002e_0_: u32;
    var y_u002e_sroa_u002e_0_u002e_0_: u32;

    let _e15 = textureSampleLevel(tex_0_7_, sampler_0_8_, vec2<f32>(uv.x, uv.y), 0f);
    let _e32 = clamp(((in2_.z * in2_.z) + (in2_.w * in2_.w)), 0f, 1f);
    let _e34 = textureDimensions(tex_0_6_);
    let _e39 = f32(_e34.x);
    if (position.x < _e39) {
        x_u002e_sroa_u002e_0_u002e_0_ = u32(position.x);
    } else {
        x_u002e_sroa_u002e_0_u002e_0_ = (_e34.x + 4294967295u);
    }
    let _e47 = x_u002e_sroa_u002e_0_u002e_0_;
    let _e48 = f32(_e34.y);
    if (position.y < _e48) {
        y_u002e_sroa_u002e_0_u002e_0_ = u32(position.y);
    } else {
        y_u002e_sroa_u002e_0_u002e_0_ = (_e34.y + 4294967295u);
    }
    let _e56 = y_u002e_sroa_u002e_0_u002e_0_;
    let _e61 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e47), bitcast<i32>(_e56)), sample_index);
    let _e77 = uniform_struct_0_0_.f4_.w;
    if !((_e61 >= 1f)) {
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_5 = 1f;
        let _e84 = _0_u002e_sroa_u002e_0_u002e_0_5;
        let _e89 = (((in1_.w * _e15.w) * (1f - _e32)) * _e84);
        fragment_out = vec4<f32>(((in1_.x * _e15.x) * _e89), ((in1_.y * _e15.y) * _e89), ((in1_.z * _e15.z) * _e89), (in2_.y * _e89));
        let _e100 = fragment_out;
        return _e100;
    }
    let _e112 = ((((f32(_e47) + 0.5f) / _e39) * 2f) + -1f);
    let _e116 = (1f - (((f32(_e56) + 0.5f) / _e48) * 2f));
    let _e120 = uniform_struct_0_0_.f15_.w;
    let _e125 = uniform_struct_0_0_.f16_.w;
    let _e131 = uniform_struct_0_0_.f17_.w;
    let _e137 = uniform_struct_0_0_.f18_.w;
    let _e138 = (_e137 + (((_e112 * _e120) + (_e116 * _e125)) + (_e61 * _e131)));
    let _e142 = select(0.000001f, _e138, (_e138 > 0.000001f));
    let _e146 = uniform_struct_0_0_.f15_.x;
    let _e151 = uniform_struct_0_0_.f16_.x;
    let _e157 = uniform_struct_0_0_.f17_.x;
    let _e163 = uniform_struct_0_0_.f18_.x;
    let _e169 = uniform_struct_0_0_.f15_.y;
    let _e174 = uniform_struct_0_0_.f16_.y;
    let _e180 = uniform_struct_0_0_.f17_.y;
    let _e186 = uniform_struct_0_0_.f18_.y;
    let _e192 = uniform_struct_0_0_.f15_.z;
    let _e197 = uniform_struct_0_0_.f16_.z;
    let _e203 = uniform_struct_0_0_.f17_.z;
    let _e209 = uniform_struct_0_0_.f18_.z;
    let _e215 = uniform_struct_0_0_.f19_.x;
    let _e219 = uniform_struct_0_0_.f19_.y;
    let _e223 = uniform_struct_0_0_.f19_.z;
    let _e227 = uniform_struct_0_0_.f19_.w;
    let _e231 = uniform_struct_0_0_.f20_.x;
    let _e235 = uniform_struct_0_0_.f20_.y;
    _0_u002e_sroa_u002e_0_u002e_0_5 = clamp((select(1e30f, (1f / _e77), (_e77 > 0f)) * (((((((_e163 + (((_e112 * _e146) + (_e116 * _e151)) + (_e61 * _e157))) / _e142) - _e215) * _e227) + ((((_e186 + (((_e112 * _e169) + (_e116 * _e174)) + (_e61 * _e180))) / _e142) - _e219) * _e231)) + ((((_e209 + (((_e112 * _e192) + (_e116 * _e197)) + (_e61 * _e203))) / _e142) - _e223) * _e235)) - in2_.x)), 0f, 1f);
    let _e265 = _0_u002e_sroa_u002e_0_u002e_0_5;
    let _e270 = (((in1_.w * _e15.w) * (1f - _e32)) * _e265);
    fragment_out = vec4<f32>(((in1_.x * _e15.x) * _e270), ((in1_.y * _e15.y) * _e270), ((in1_.z * _e15.z) * _e270), (in2_.y * _e270));
    let _e281 = fragment_out;
    return _e281;
}

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32, @builtin(instance_index) instance_index: u32) -> VertexOut {
    var _20_: array<u32, 5>;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_alpha_u002e_sroa_u002e_0_u002e_056_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_alpha_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_blue_u002e_sroa_u002e_0_u002e_057_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_blue_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_green_u002e_sroa_u002e_0_u002e_058_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_green_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_index_u002e_sroa_u002e_0_u002e_061_: u32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in: u32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in: u32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in: u32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in: u32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in: u32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_local1_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_local_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_red_u002e_sroa_u002e_0_u002e_059_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_red_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_size_u002e_sroa_u002e_0_u002e_060_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_size_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_time_u002e_sroa_u002e_0_u002e_062_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_alpha_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_blue_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_green_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_0_u002e_0_: f32;
    var out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_red_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_size_u002e_sroa_u002e_0_u002e_1_: f32;
    var particle: array<u32, 55>;
    var vertex_out: VertexOut;

    let _e5 = (instance_index * 55u);
    let _e8 = storage_0_5_[_e5];
    let _e13 = storage_0_5_[(_e5 + 1u)];
    let _e18 = storage_0_5_[(_e5 + 2u)];
    let _e23 = storage_0_5_[(_e5 + 3u)];
    let _e28 = storage_0_5_[(_e5 + 4u)];
    let _e33 = storage_0_5_[(_e5 + 5u)];
    let _e38 = storage_0_5_[(_e5 + 6u)];
    let _e43 = storage_0_5_[(_e5 + 7u)];
    let _e48 = storage_0_5_[(_e5 + 8u)];
    let _e53 = storage_0_5_[(_e5 + 9u)];
    let _e58 = storage_0_5_[(_e5 + 10u)];
    let _e63 = storage_0_5_[(_e5 + 11u)];
    let _e68 = storage_0_5_[(_e5 + 12u)];
    let _e73 = storage_0_5_[(_e5 + 13u)];
    let _e78 = storage_0_5_[(_e5 + 14u)];
    let _e83 = storage_0_5_[(_e5 + 15u)];
    let _e88 = storage_0_5_[(_e5 + 16u)];
    let _e93 = storage_0_5_[(_e5 + 17u)];
    let _e98 = storage_0_5_[(_e5 + 18u)];
    let _e103 = storage_0_5_[(_e5 + 19u)];
    let _e108 = storage_0_5_[(_e5 + 20u)];
    let _e113 = storage_0_5_[(_e5 + 21u)];
    let _e118 = storage_0_5_[(_e5 + 22u)];
    let _e123 = storage_0_5_[(_e5 + 23u)];
    let _e128 = storage_0_5_[(_e5 + 24u)];
    let _e133 = storage_0_5_[(_e5 + 25u)];
    let _e138 = storage_0_5_[(_e5 + 26u)];
    let _e143 = storage_0_5_[(_e5 + 27u)];
    let _e148 = storage_0_5_[(_e5 + 28u)];
    let _e153 = storage_0_5_[(_e5 + 29u)];
    let _e158 = storage_0_5_[(_e5 + 30u)];
    let _e163 = storage_0_5_[(_e5 + 31u)];
    let _e168 = storage_0_5_[(_e5 + 32u)];
    let _e173 = storage_0_5_[(_e5 + 33u)];
    let _e178 = storage_0_5_[(_e5 + 34u)];
    let _e183 = storage_0_5_[(_e5 + 35u)];
    let _e188 = storage_0_5_[(_e5 + 36u)];
    let _e193 = storage_0_5_[(_e5 + 37u)];
    let _e198 = storage_0_5_[(_e5 + 38u)];
    let _e203 = storage_0_5_[(_e5 + 39u)];
    let _e208 = storage_0_5_[(_e5 + 40u)];
    let _e213 = storage_0_5_[(_e5 + 41u)];
    let _e218 = storage_0_5_[(_e5 + 42u)];
    let _e223 = storage_0_5_[(_e5 + 43u)];
    let _e228 = storage_0_5_[(_e5 + 44u)];
    let _e233 = storage_0_5_[(_e5 + 45u)];
    let _e238 = storage_0_5_[(_e5 + 46u)];
    let _e243 = storage_0_5_[(_e5 + 47u)];
    let _e248 = storage_0_5_[(_e5 + 48u)];
    let _e253 = storage_0_5_[(_e5 + 49u)];
    let _e258 = storage_0_5_[(_e5 + 50u)];
    let _e263 = storage_0_5_[(_e5 + 51u)];
    let _e268 = storage_0_5_[(_e5 + 52u)];
    let _e273 = storage_0_5_[(_e5 + 53u)];
    let _e278 = storage_0_5_[(_e5 + 54u)];
    particle[(0u + 6u)] = bitcast<u32>(_e8);
    particle[(0u + 7u)] = bitcast<u32>(_e13);
    particle[(0u + 8u)] = bitcast<u32>(_e18);
    particle[(0u + 9u)] = bitcast<u32>(_e23);
    particle[(0u + 10u)] = bitcast<u32>(_e28);
    particle[(0u + 11u)] = bitcast<u32>(_e33);
    particle[(0u + 12u)] = bitcast<u32>(_e38);
    particle[(0u + 13u)] = bitcast<u32>(_e43);
    particle[(0u + 14u)] = bitcast<u32>(_e48);
    particle[(0u + 15u)] = bitcast<u32>(_e53);
    particle[(0u + 16u)] = bitcast<u32>(_e58);
    particle[(0u + 17u)] = bitcast<u32>(_e63);
    particle[(0u + 18u)] = bitcast<u32>(_e68);
    particle[(0u + 19u)] = bitcast<u32>(_e73);
    particle[(0u + 20u)] = bitcast<u32>(_e78);
    particle[(0u + 21u)] = bitcast<u32>(_e83);
    particle[(0u + 22u)] = bitcast<u32>(_e88);
    particle[(0u + 23u)] = bitcast<u32>(_e93);
    particle[(0u + 24u)] = bitcast<u32>(_e98);
    particle[(0u + 25u)] = bitcast<u32>(_e103);
    particle[(0u + 26u)] = bitcast<u32>(_e108);
    particle[(0u + 27u)] = bitcast<u32>(_e113);
    particle[(0u + 28u)] = bitcast<u32>(_e118);
    particle[(0u + 29u)] = bitcast<u32>(_e123);
    particle[0u] = bitcast<u32>(_e128);
    particle[(0u + 1u)] = bitcast<u32>(_e133);
    particle[(0u + 2u)] = bitcast<u32>(_e138);
    particle[(0u + 3u)] = bitcast<u32>(_e143);
    particle[(0u + 4u)] = bitcast<u32>(_e148);
    particle[(0u + 5u)] = bitcast<u32>(_e153);
    particle[(0u + 30u)] = bitcast<u32>(_e163);
    particle[(0u + 31u)] = bitcast<u32>(_e168);
    particle[(0u + 32u)] = bitcast<u32>(_e173);
    particle[(0u + 33u)] = bitcast<u32>(_e178);
    particle[(0u + 34u)] = bitcast<u32>(_e183);
    particle[(0u + 35u)] = bitcast<u32>(_e188);
    particle[(0u + 36u)] = bitcast<u32>(_e193);
    particle[(0u + 37u)] = bitcast<u32>(_e198);
    particle[(0u + 38u)] = bitcast<u32>(_e203);
    particle[(0u + 39u)] = bitcast<u32>(_e208);
    particle[(0u + 40u)] = bitcast<u32>(_e213);
    particle[(0u + 41u)] = bitcast<u32>(_e218);
    particle[(0u + 42u)] = bitcast<u32>(_e223);
    particle[(0u + 43u)] = bitcast<u32>(_e228);
    particle[(0u + 44u)] = bitcast<u32>(_e233);
    particle[(0u + 45u)] = bitcast<u32>(_e238);
    particle[(0u + 46u)] = bitcast<u32>(_e243);
    particle[(0u + 47u)] = bitcast<u32>(_e248);
    particle[(0u + 48u)] = bitcast<u32>(_e253);
    particle[(0u + 49u)] = bitcast<u32>(_e258);
    particle[(0u + 50u)] = bitcast<u32>(_e263);
    particle[(0u + 51u)] = bitcast<u32>(_e268);
    particle[(0u + 52u)] = bitcast<u32>(_e273);
    particle[(0u + 53u)] = bitcast<u32>(_e278);
    particle[(0u + 54u)] = bitcast<u32>(_e158);
    let _e560 = select(1f, -1f, ((vertex_index & 1u) == 0u));
    let _e565 = select(1f, -1f, ((vertex_index & 2u) == 0u));
    let _e593 = uniform_struct_0_0_.f20_.z;
    let _e597 = uniform_struct_0_0_.f20_.w;
    let _e601 = uniform_struct_0_0_.f21_.x;
    let _e605 = uniform_struct_0_0_.f21_.y;
    let _e609 = uniform_struct_0_0_.f21_.z;
    let _e613 = uniform_struct_0_0_.f21_.w;
    let _e617 = uniform_struct_0_0_.f7_.x;
    let _e625 = uniform_struct_0_0_.f7_.z;
    let _e634 = particle[(0u + 13u)];
    let _e635 = bitcast<f32>(_e634);
    if (_e635 > 0f) {
        let _e642 = particle[(0u + 12u)];
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_0_u002e_sroa_u002e_0_u002e_0_ = clamp((bitcast<f32>(_e642) / _e635), 0f, 1f);
    } else {
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_0_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e652 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_0_u002e_sroa_u002e_0_u002e_0_;
    let _e659 = particle[(0u + 54u)];
    let _e661 = u32(bitcast<f32>(_e659));
    let _e666 = particle[(0u + 14u)];
    let _e667 = bitcast<f32>(_e666);
    let _e672 = particle[(0u + 16u)];
    let _e673 = bitcast<f32>(_e672);
    let _e678 = particle[(0u + 17u)];
    let _e679 = bitcast<f32>(_e678);
    let _e684 = particle[(0u + 18u)];
    let _e685 = bitcast<f32>(_e684);
    let _e690 = particle[(0u + 19u)];
    let _e691 = bitcast<f32>(_e690);
    if (_e661 == 0u) {
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e691;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e685;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e679;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e673;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e667;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
    } else {
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_time_u002e_sroa_u002e_0_u002e_062_ = 0f;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_index_u002e_sroa_u002e_0_u002e_061_ = 0u;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_size_u002e_sroa_u002e_0_u002e_060_ = _e667;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_red_u002e_sroa_u002e_0_u002e_059_ = _e673;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_green_u002e_sroa_u002e_0_u002e_058_ = _e679;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_blue_u002e_sroa_u002e_0_u002e_057_ = _e685;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_alpha_u002e_sroa_u002e_0_u002e_056_ = _e691;
        loop {
            let _e757 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_time_u002e_sroa_u002e_0_u002e_062_;
            let _e759 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_index_u002e_sroa_u002e_0_u002e_061_;
            let _e761 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_size_u002e_sroa_u002e_0_u002e_060_;
            let _e763 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_red_u002e_sroa_u002e_0_u002e_059_;
            let _e765 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_green_u002e_sroa_u002e_0_u002e_058_;
            let _e767 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_blue_u002e_sroa_u002e_0_u002e_057_;
            let _e769 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_alpha_u002e_sroa_u002e_0_u002e_056_;
            switch _e759 {
                case 0u: {
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 35u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 34u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 33u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 32u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 31u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 30u);
                }
                case 1u: {
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 41u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 40u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 39u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 38u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 37u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 36u);
                }
                case 2u: {
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 47u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 46u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 45u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 44u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 43u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 42u);
                }
                default: {
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 53u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 52u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 51u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 50u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 49u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 48u);
                }
            }
            let _e795 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in;
            let _e797 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in;
            let _e799 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in;
            let _e801 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in;
            let _e803 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in;
            let _e805 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e808 = particle[_e805];
            let _e809 = bitcast<f32>(_e808);
            out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_key_u002e_sroa_u002e_0_u002e_0_ = _e809;
            let _e813 = particle[_e803];
            let _e814 = bitcast<f32>(_e813);
            let _e817 = particle[_e801];
            let _e818 = bitcast<f32>(_e817);
            let _e821 = particle[_e799];
            let _e822 = bitcast<f32>(_e821);
            let _e825 = particle[_e797];
            let _e826 = bitcast<f32>(_e825);
            let _e829 = particle[_e795];
            let _e830 = bitcast<f32>(_e829);
            if !((_e652 <= _e809)) {
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_alpha_u002e_sroa_u002e_0_u002e_1_ = _e830;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_blue_u002e_sroa_u002e_0_u002e_1_ = _e826;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_green_u002e_sroa_u002e_0_u002e_1_ = _e822;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_red_u002e_sroa_u002e_0_u002e_1_ = _e818;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_size_u002e_sroa_u002e_0_u002e_1_ = _e814;
            } else {
                let _e838 = (_e809 - _e757);
                if (_e838 > 0f) {
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_local_u002e_sroa_u002e_0_u002e_0_ = clamp(((_e652 - _e757) / _e838), 0f, 1f);
                } else {
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_local_u002e_sroa_u002e_0_u002e_0_ = 1f;
                }
                let _e850 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_local_u002e_sroa_u002e_0_u002e_0_;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_alpha_u002e_sroa_u002e_0_u002e_1_ = mix(_e769, _e830, _e850);
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_blue_u002e_sroa_u002e_0_u002e_1_ = mix(_e767, _e826, _e850);
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_green_u002e_sroa_u002e_0_u002e_1_ = mix(_e765, _e822, _e850);
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_red_u002e_sroa_u002e_0_u002e_1_ = mix(_e763, _e818, _e850);
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_size_u002e_sroa_u002e_0_u002e_1_ = mix(_e761, _e814, _e850);
            }
            let _e862 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_alpha_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_alpha_u002e_sroa_u002e_0_u002e_1_ = _e862;
            let _e865 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_blue_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_blue_u002e_sroa_u002e_0_u002e_1_ = _e865;
            let _e868 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_green_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_green_u002e_sroa_u002e_0_u002e_1_ = _e868;
            let _e871 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_red_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_red_u002e_sroa_u002e_0_u002e_1_ = _e871;
            let _e874 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_size_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_size_u002e_sroa_u002e_0_u002e_1_ = _e874;
            let _e877 = (_e759 + 1u);
            if (_e877 == _e661) {
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e862;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e865;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e868;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e871;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e874;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e809;
                break;
            } else {
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_time_u002e_sroa_u002e_0_u002e_062_ = _e809;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_index_u002e_sroa_u002e_0_u002e_061_ = _e877;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_size_u002e_sroa_u002e_0_u002e_060_ = _e874;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_red_u002e_sroa_u002e_0_u002e_059_ = _e871;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_green_u002e_sroa_u002e_0_u002e_058_ = _e868;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_blue_u002e_sroa_u002e_0_u002e_057_ = _e865;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_alpha_u002e_sroa_u002e_0_u002e_056_ = _e862;
                continue;
            }
        }
    }
    let _e905 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e907 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e909 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e911 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e913 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e915 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e917 = (1f - _e915);
    if (_e917 > 0f) {
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_local1_u002e_sroa_u002e_0_u002e_0_ = clamp(((_e652 - _e915) / _e917), 0f, 1f);
    } else {
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_local1_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e929 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_248_u002e_local1_u002e_sroa_u002e_0_u002e_0_;
    let _e934 = particle[(0u + 15u)];
    let _e941 = particle[(0u + 20u)];
    let _e948 = particle[(0u + 21u)];
    let _e955 = particle[(0u + 22u)];
    let _e962 = particle[(0u + 23u)];
    _20_[0u] = bitcast<u32>(mix(_e913, bitcast<f32>(_e934), _e929));
    _20_[(0u + 1u)] = bitcast<u32>(mix(_e911, bitcast<f32>(_e941), _e929));
    _20_[(0u + 2u)] = bitcast<u32>(mix(_e909, bitcast<f32>(_e948), _e929));
    _20_[(0u + 3u)] = bitcast<u32>(mix(_e907, bitcast<f32>(_e955), _e929));
    _20_[(0u + 4u)] = bitcast<u32>(mix(_e905, bitcast<f32>(_e962), _e929));
    let _e990 = _20_[0u];
    let _e996 = _20_[(0u + 1u)];
    let _e1002 = _20_[(0u + 2u)];
    let _e1008 = _20_[(0u + 3u)];
    let _e1014 = _20_[(0u + 4u)];
    let _e1031 = (select(0f, 1f, ((_e625 == -1f) | (_e108 == _e625))) * (bitcast<f32>(_e990) * select(0f, 1f, ((_e617 == -1f) | (_e113 == _e617)))));
    let _e1032 = cos(_e118);
    let _e1033 = sin(_e118);
    let _e1036 = ((_e560 * _e1032) - (_e565 * _e1033));
    let _e1039 = ((_e565 * _e1032) + (_e560 * _e1033));
    let _e1044 = (_e8 + (_e1031 * ((_e593 * _e1036) + (_e605 * _e1039))));
    let _e1049 = (_e13 + (_e1031 * ((_e597 * _e1036) + (_e609 * _e1039))));
    let _e1054 = (_e18 + (_e1031 * ((_e601 * _e1036) + (_e613 * _e1039))));
    let _e1058 = uniform_struct_0_0_.f11_.x;
    let _e1063 = uniform_struct_0_0_.f12_.x;
    let _e1069 = uniform_struct_0_0_.f13_.x;
    let _e1075 = uniform_struct_0_0_.f14_.x;
    let _e1080 = uniform_struct_0_0_.f11_.y;
    let _e1085 = uniform_struct_0_0_.f12_.y;
    let _e1091 = uniform_struct_0_0_.f13_.y;
    let _e1097 = uniform_struct_0_0_.f14_.y;
    let _e1102 = uniform_struct_0_0_.f11_.z;
    let _e1107 = uniform_struct_0_0_.f12_.z;
    let _e1113 = uniform_struct_0_0_.f13_.z;
    let _e1119 = uniform_struct_0_0_.f14_.z;
    let _e1124 = uniform_struct_0_0_.f11_.w;
    let _e1129 = uniform_struct_0_0_.f12_.w;
    let _e1135 = uniform_struct_0_0_.f13_.w;
    let _e1141 = uniform_struct_0_0_.f14_.w;
    vertex_out.position = vec4<f32>((_e1075 + ((_e1069 * _e1054) + ((_e1058 * _e1044) + (_e1063 * _e1049)))), (_e1097 + (((_e1044 * _e1080) + (_e1049 * _e1085)) + (_e1054 * _e1091))), (_e1119 + (((_e1044 * _e1102) + (_e1049 * _e1107)) + (_e1054 * _e1113))), (_e1141 + (((_e1044 * _e1124) + (_e1049 * _e1129)) + (_e1054 * _e1135))));
    let _e1155 = floor((_e128 / _e148));
    vertex_out.o0_ = vec2<f32>(((((_e560 * 0.5f) + 0.5f) + (_e128 - (_e148 * _e1155))) / _e148), (((0.5f - (_e565 * 0.5f)) + _e1155) / _e153));
    vertex_out.o1_ = vec4<f32>(bitcast<f32>(_e996), bitcast<f32>(_e1002), bitcast<f32>(_e1008), bitcast<f32>(_e1014));
    vertex_out.o2_ = vec4<f32>(-(_e103), _e108, _e560, _e565);
    let _e1173 = vertex_out;
    return _e1173;
}

@vertex
fn vs_main_mesh(@builtin(instance_index) instance_index_1: u32, @location(0) in0_: vec3<f32>, @location(2) in2_1: vec2<f32>) -> VertexOut {
    var _18_: array<u32, 5>;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_alpha_u002e_sroa_u002e_0_u002e_056_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_alpha_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_blue_u002e_sroa_u002e_0_u002e_057_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_blue_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_green_u002e_sroa_u002e_0_u002e_058_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_green_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_index_u002e_sroa_u002e_0_u002e_061_: u32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in: u32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in: u32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in: u32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in: u32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in: u32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_local1_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_local_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_red_u002e_sroa_u002e_0_u002e_059_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_red_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_size_u002e_sroa_u002e_0_u002e_060_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_size_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_time_u002e_sroa_u002e_0_u002e_062_: f32;
    var _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_alpha_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_blue_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_green_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_0_u002e_0_: f32;
    var out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_red_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_size_u002e_sroa_u002e_0_u002e_1_: f32;
    var particle_1: array<u32, 55>;
    var vertex_out_1: VertexOut;

    let _e6 = (instance_index_1 * 55u);
    let _e9 = storage_0_5_[_e6];
    let _e14 = storage_0_5_[(_e6 + 1u)];
    let _e19 = storage_0_5_[(_e6 + 2u)];
    let _e24 = storage_0_5_[(_e6 + 3u)];
    let _e29 = storage_0_5_[(_e6 + 4u)];
    let _e34 = storage_0_5_[(_e6 + 5u)];
    let _e39 = storage_0_5_[(_e6 + 6u)];
    let _e44 = storage_0_5_[(_e6 + 7u)];
    let _e49 = storage_0_5_[(_e6 + 8u)];
    let _e54 = storage_0_5_[(_e6 + 9u)];
    let _e59 = storage_0_5_[(_e6 + 10u)];
    let _e64 = storage_0_5_[(_e6 + 11u)];
    let _e69 = storage_0_5_[(_e6 + 12u)];
    let _e74 = storage_0_5_[(_e6 + 13u)];
    let _e79 = storage_0_5_[(_e6 + 14u)];
    let _e84 = storage_0_5_[(_e6 + 15u)];
    let _e89 = storage_0_5_[(_e6 + 16u)];
    let _e94 = storage_0_5_[(_e6 + 17u)];
    let _e99 = storage_0_5_[(_e6 + 18u)];
    let _e104 = storage_0_5_[(_e6 + 19u)];
    let _e109 = storage_0_5_[(_e6 + 20u)];
    let _e114 = storage_0_5_[(_e6 + 21u)];
    let _e119 = storage_0_5_[(_e6 + 22u)];
    let _e124 = storage_0_5_[(_e6 + 23u)];
    let _e129 = storage_0_5_[(_e6 + 24u)];
    let _e134 = storage_0_5_[(_e6 + 25u)];
    let _e139 = storage_0_5_[(_e6 + 26u)];
    let _e144 = storage_0_5_[(_e6 + 27u)];
    let _e149 = storage_0_5_[(_e6 + 28u)];
    let _e154 = storage_0_5_[(_e6 + 29u)];
    let _e159 = storage_0_5_[(_e6 + 30u)];
    let _e164 = storage_0_5_[(_e6 + 31u)];
    let _e169 = storage_0_5_[(_e6 + 32u)];
    let _e174 = storage_0_5_[(_e6 + 33u)];
    let _e179 = storage_0_5_[(_e6 + 34u)];
    let _e184 = storage_0_5_[(_e6 + 35u)];
    let _e189 = storage_0_5_[(_e6 + 36u)];
    let _e194 = storage_0_5_[(_e6 + 37u)];
    let _e199 = storage_0_5_[(_e6 + 38u)];
    let _e204 = storage_0_5_[(_e6 + 39u)];
    let _e209 = storage_0_5_[(_e6 + 40u)];
    let _e214 = storage_0_5_[(_e6 + 41u)];
    let _e219 = storage_0_5_[(_e6 + 42u)];
    let _e224 = storage_0_5_[(_e6 + 43u)];
    let _e229 = storage_0_5_[(_e6 + 44u)];
    let _e234 = storage_0_5_[(_e6 + 45u)];
    let _e239 = storage_0_5_[(_e6 + 46u)];
    let _e244 = storage_0_5_[(_e6 + 47u)];
    let _e249 = storage_0_5_[(_e6 + 48u)];
    let _e254 = storage_0_5_[(_e6 + 49u)];
    let _e259 = storage_0_5_[(_e6 + 50u)];
    let _e264 = storage_0_5_[(_e6 + 51u)];
    let _e269 = storage_0_5_[(_e6 + 52u)];
    let _e274 = storage_0_5_[(_e6 + 53u)];
    let _e279 = storage_0_5_[(_e6 + 54u)];
    particle_1[(0u + 6u)] = bitcast<u32>(_e9);
    particle_1[(0u + 7u)] = bitcast<u32>(_e14);
    particle_1[(0u + 8u)] = bitcast<u32>(_e19);
    particle_1[(0u + 9u)] = bitcast<u32>(_e24);
    particle_1[(0u + 10u)] = bitcast<u32>(_e29);
    particle_1[(0u + 11u)] = bitcast<u32>(_e34);
    particle_1[(0u + 12u)] = bitcast<u32>(_e39);
    particle_1[(0u + 13u)] = bitcast<u32>(_e44);
    particle_1[(0u + 14u)] = bitcast<u32>(_e49);
    particle_1[(0u + 15u)] = bitcast<u32>(_e54);
    particle_1[(0u + 16u)] = bitcast<u32>(_e59);
    particle_1[(0u + 17u)] = bitcast<u32>(_e64);
    particle_1[(0u + 18u)] = bitcast<u32>(_e69);
    particle_1[(0u + 19u)] = bitcast<u32>(_e74);
    particle_1[(0u + 20u)] = bitcast<u32>(_e79);
    particle_1[(0u + 21u)] = bitcast<u32>(_e84);
    particle_1[(0u + 22u)] = bitcast<u32>(_e89);
    particle_1[(0u + 23u)] = bitcast<u32>(_e94);
    particle_1[(0u + 24u)] = bitcast<u32>(_e99);
    particle_1[(0u + 25u)] = bitcast<u32>(_e104);
    particle_1[(0u + 26u)] = bitcast<u32>(_e109);
    particle_1[(0u + 27u)] = bitcast<u32>(_e114);
    particle_1[(0u + 28u)] = bitcast<u32>(_e119);
    particle_1[(0u + 29u)] = bitcast<u32>(_e124);
    particle_1[0u] = bitcast<u32>(_e129);
    particle_1[(0u + 1u)] = bitcast<u32>(_e134);
    particle_1[(0u + 2u)] = bitcast<u32>(_e139);
    particle_1[(0u + 3u)] = bitcast<u32>(_e144);
    particle_1[(0u + 4u)] = bitcast<u32>(_e149);
    particle_1[(0u + 5u)] = bitcast<u32>(_e154);
    particle_1[(0u + 30u)] = bitcast<u32>(_e164);
    particle_1[(0u + 31u)] = bitcast<u32>(_e169);
    particle_1[(0u + 32u)] = bitcast<u32>(_e174);
    particle_1[(0u + 33u)] = bitcast<u32>(_e179);
    particle_1[(0u + 34u)] = bitcast<u32>(_e184);
    particle_1[(0u + 35u)] = bitcast<u32>(_e189);
    particle_1[(0u + 36u)] = bitcast<u32>(_e194);
    particle_1[(0u + 37u)] = bitcast<u32>(_e199);
    particle_1[(0u + 38u)] = bitcast<u32>(_e204);
    particle_1[(0u + 39u)] = bitcast<u32>(_e209);
    particle_1[(0u + 40u)] = bitcast<u32>(_e214);
    particle_1[(0u + 41u)] = bitcast<u32>(_e219);
    particle_1[(0u + 42u)] = bitcast<u32>(_e224);
    particle_1[(0u + 43u)] = bitcast<u32>(_e229);
    particle_1[(0u + 44u)] = bitcast<u32>(_e234);
    particle_1[(0u + 45u)] = bitcast<u32>(_e239);
    particle_1[(0u + 46u)] = bitcast<u32>(_e244);
    particle_1[(0u + 47u)] = bitcast<u32>(_e249);
    particle_1[(0u + 48u)] = bitcast<u32>(_e254);
    particle_1[(0u + 49u)] = bitcast<u32>(_e259);
    particle_1[(0u + 50u)] = bitcast<u32>(_e264);
    particle_1[(0u + 51u)] = bitcast<u32>(_e269);
    particle_1[(0u + 52u)] = bitcast<u32>(_e274);
    particle_1[(0u + 53u)] = bitcast<u32>(_e279);
    particle_1[(0u + 54u)] = bitcast<u32>(_e159);
    let _e568 = uniform_struct_0_0_.f19_.w;
    let _e572 = uniform_struct_0_0_.f20_.x;
    let _e576 = uniform_struct_0_0_.f20_.y;
    let _e580 = uniform_struct_0_0_.f20_.z;
    let _e584 = uniform_struct_0_0_.f20_.w;
    let _e588 = uniform_struct_0_0_.f21_.x;
    let _e592 = uniform_struct_0_0_.f21_.y;
    let _e596 = uniform_struct_0_0_.f21_.z;
    let _e600 = uniform_struct_0_0_.f21_.w;
    let _e604 = uniform_struct_0_0_.f7_.x;
    let _e612 = uniform_struct_0_0_.f7_.z;
    let _e621 = particle_1[(0u + 13u)];
    let _e622 = bitcast<f32>(_e621);
    if (_e622 > 0f) {
        let _e629 = particle_1[(0u + 12u)];
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_0_u002e_sroa_u002e_0_u002e_0_ = clamp((bitcast<f32>(_e629) / _e622), 0f, 1f);
    } else {
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_0_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e639 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_0_u002e_sroa_u002e_0_u002e_0_;
    let _e646 = particle_1[(0u + 54u)];
    let _e648 = u32(bitcast<f32>(_e646));
    let _e653 = particle_1[(0u + 14u)];
    let _e654 = bitcast<f32>(_e653);
    let _e659 = particle_1[(0u + 16u)];
    let _e660 = bitcast<f32>(_e659);
    let _e665 = particle_1[(0u + 17u)];
    let _e666 = bitcast<f32>(_e665);
    let _e671 = particle_1[(0u + 18u)];
    let _e672 = bitcast<f32>(_e671);
    let _e677 = particle_1[(0u + 19u)];
    let _e678 = bitcast<f32>(_e677);
    if (_e648 == 0u) {
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e678;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e672;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e666;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e660;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e654;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
    } else {
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_time_u002e_sroa_u002e_0_u002e_062_ = 0f;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_index_u002e_sroa_u002e_0_u002e_061_ = 0u;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_size_u002e_sroa_u002e_0_u002e_060_ = _e654;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_red_u002e_sroa_u002e_0_u002e_059_ = _e660;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_green_u002e_sroa_u002e_0_u002e_058_ = _e666;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_blue_u002e_sroa_u002e_0_u002e_057_ = _e672;
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_alpha_u002e_sroa_u002e_0_u002e_056_ = _e678;
        loop {
            let _e744 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_time_u002e_sroa_u002e_0_u002e_062_;
            let _e746 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_index_u002e_sroa_u002e_0_u002e_061_;
            let _e748 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_size_u002e_sroa_u002e_0_u002e_060_;
            let _e750 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_red_u002e_sroa_u002e_0_u002e_059_;
            let _e752 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_green_u002e_sroa_u002e_0_u002e_058_;
            let _e754 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_blue_u002e_sroa_u002e_0_u002e_057_;
            let _e756 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_alpha_u002e_sroa_u002e_0_u002e_056_;
            switch _e746 {
                case 0u: {
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 35u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 34u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 33u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 32u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 31u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 30u);
                }
                case 1u: {
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 41u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 40u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 39u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 38u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 37u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 36u);
                }
                case 2u: {
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 47u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 46u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 45u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 44u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 43u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 42u);
                }
                default: {
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 53u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 52u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 51u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 50u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 49u);
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 48u);
                }
            }
            let _e782 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in;
            let _e784 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in;
            let _e786 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in;
            let _e788 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in;
            let _e790 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in;
            let _e792 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e795 = particle_1[_e792];
            let _e796 = bitcast<f32>(_e795);
            out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_key_u002e_sroa_u002e_0_u002e_0_ = _e796;
            let _e800 = particle_1[_e790];
            let _e801 = bitcast<f32>(_e800);
            let _e804 = particle_1[_e788];
            let _e805 = bitcast<f32>(_e804);
            let _e808 = particle_1[_e786];
            let _e809 = bitcast<f32>(_e808);
            let _e812 = particle_1[_e784];
            let _e813 = bitcast<f32>(_e812);
            let _e816 = particle_1[_e782];
            let _e817 = bitcast<f32>(_e816);
            if !((_e639 <= _e796)) {
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_alpha_u002e_sroa_u002e_0_u002e_1_ = _e817;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_blue_u002e_sroa_u002e_0_u002e_1_ = _e813;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_green_u002e_sroa_u002e_0_u002e_1_ = _e809;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_red_u002e_sroa_u002e_0_u002e_1_ = _e805;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_size_u002e_sroa_u002e_0_u002e_1_ = _e801;
            } else {
                let _e825 = (_e796 - _e744);
                if (_e825 > 0f) {
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_local_u002e_sroa_u002e_0_u002e_0_ = clamp(((_e639 - _e744) / _e825), 0f, 1f);
                } else {
                    _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_local_u002e_sroa_u002e_0_u002e_0_ = 1f;
                }
                let _e837 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_local_u002e_sroa_u002e_0_u002e_0_;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_alpha_u002e_sroa_u002e_0_u002e_1_ = mix(_e756, _e817, _e837);
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_blue_u002e_sroa_u002e_0_u002e_1_ = mix(_e754, _e813, _e837);
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_green_u002e_sroa_u002e_0_u002e_1_ = mix(_e752, _e809, _e837);
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_red_u002e_sroa_u002e_0_u002e_1_ = mix(_e750, _e805, _e837);
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_size_u002e_sroa_u002e_0_u002e_1_ = mix(_e748, _e801, _e837);
            }
            let _e849 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_alpha_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_alpha_u002e_sroa_u002e_0_u002e_1_ = _e849;
            let _e852 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_blue_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_blue_u002e_sroa_u002e_0_u002e_1_ = _e852;
            let _e855 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_green_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_green_u002e_sroa_u002e_0_u002e_1_ = _e855;
            let _e858 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_red_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_red_u002e_sroa_u002e_0_u002e_1_ = _e858;
            let _e861 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_size_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_size_u002e_sroa_u002e_0_u002e_1_ = _e861;
            let _e864 = (_e746 + 1u);
            if (_e864 == _e648) {
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e849;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e852;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e855;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e858;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e861;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e796;
                break;
            } else {
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_time_u002e_sroa_u002e_0_u002e_062_ = _e796;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_index_u002e_sroa_u002e_0_u002e_061_ = _e864;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_size_u002e_sroa_u002e_0_u002e_060_ = _e861;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_red_u002e_sroa_u002e_0_u002e_059_ = _e858;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_green_u002e_sroa_u002e_0_u002e_058_ = _e855;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_blue_u002e_sroa_u002e_0_u002e_057_ = _e852;
                _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_alpha_u002e_sroa_u002e_0_u002e_056_ = _e849;
                continue;
            }
        }
    }
    let _e892 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e894 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e896 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e898 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e900 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e902 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e904 = (1f - _e902);
    if (_e904 > 0f) {
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_local1_u002e_sroa_u002e_0_u002e_0_ = clamp(((_e639 - _e902) / _e904), 0f, 1f);
    } else {
        _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_local1_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e916 = _RNvMs2_Cs_19ornis_gpu_particlesNtB5_8Particle4look_u0023_241_u002e_local1_u002e_sroa_u002e_0_u002e_0_;
    let _e921 = particle_1[(0u + 15u)];
    let _e928 = particle_1[(0u + 20u)];
    let _e935 = particle_1[(0u + 21u)];
    let _e942 = particle_1[(0u + 22u)];
    let _e949 = particle_1[(0u + 23u)];
    _18_[0u] = bitcast<u32>(mix(_e900, bitcast<f32>(_e921), _e916));
    _18_[(0u + 1u)] = bitcast<u32>(mix(_e898, bitcast<f32>(_e928), _e916));
    _18_[(0u + 2u)] = bitcast<u32>(mix(_e896, bitcast<f32>(_e935), _e916));
    _18_[(0u + 3u)] = bitcast<u32>(mix(_e894, bitcast<f32>(_e942), _e916));
    _18_[(0u + 4u)] = bitcast<u32>(mix(_e892, bitcast<f32>(_e949), _e916));
    let _e977 = _18_[0u];
    let _e983 = _18_[(0u + 1u)];
    let _e989 = _18_[(0u + 2u)];
    let _e995 = _18_[(0u + 3u)];
    let _e1001 = _18_[(0u + 4u)];
    let _e1018 = (select(0f, 1f, ((_e612 == -1f) | (_e109 == _e612))) * (bitcast<f32>(_e977) * select(0f, 1f, ((_e604 == -1f) | (_e114 == _e604)))));
    let _e1022 = (in0_.x * _e1018);
    let _e1023 = (in0_.y * _e1018);
    let _e1024 = (in0_.z * _e1018);
    let _e1029 = ((_e588 * _e1024) + ((_e580 * _e1022) + (_e584 * _e1023)));
    let _e1034 = ((_e600 * _e1024) + ((_e592 * _e1022) + (_e596 * _e1023)));
    let _e1039 = ((_e576 * _e1024) + ((_e568 * _e1022) + (_e572 * _e1023)));
    let _e1040 = cos(_e119);
    let _e1041 = sin(_e119);
    let _e1044 = ((_e1040 * _e1029) - (_e1041 * _e1034));
    let _e1047 = ((_e1041 * _e1029) + (_e1040 * _e1034));
    let _e1063 = (_e9 + ((_e568 * _e1039) + ((_e580 * _e1044) + (_e592 * _e1047))));
    let _e1064 = (_e14 + ((_e572 * _e1039) + ((_e584 * _e1044) + (_e596 * _e1047))));
    let _e1065 = (_e19 + ((_e576 * _e1039) + ((_e588 * _e1044) + (_e600 * _e1047))));
    let _e1069 = uniform_struct_0_0_.f11_.x;
    let _e1074 = uniform_struct_0_0_.f12_.x;
    let _e1080 = uniform_struct_0_0_.f13_.x;
    let _e1086 = uniform_struct_0_0_.f14_.x;
    let _e1091 = uniform_struct_0_0_.f11_.y;
    let _e1096 = uniform_struct_0_0_.f12_.y;
    let _e1102 = uniform_struct_0_0_.f13_.y;
    let _e1108 = uniform_struct_0_0_.f14_.y;
    let _e1113 = uniform_struct_0_0_.f11_.z;
    let _e1118 = uniform_struct_0_0_.f12_.z;
    let _e1124 = uniform_struct_0_0_.f13_.z;
    let _e1130 = uniform_struct_0_0_.f14_.z;
    let _e1135 = uniform_struct_0_0_.f11_.w;
    let _e1140 = uniform_struct_0_0_.f12_.w;
    let _e1146 = uniform_struct_0_0_.f13_.w;
    let _e1152 = uniform_struct_0_0_.f14_.w;
    vertex_out_1.position = vec4<f32>((_e1086 + ((_e1080 * _e1065) + ((_e1069 * _e1063) + (_e1074 * _e1064)))), (_e1108 + (((_e1091 * _e1063) + (_e1096 * _e1064)) + (_e1065 * _e1102))), (_e1130 + (((_e1063 * _e1113) + (_e1064 * _e1118)) + (_e1065 * _e1124))), (_e1152 + (((_e1063 * _e1135) + (_e1064 * _e1140)) + (_e1065 * _e1146))));
    let _e1160 = floor((_e129 / _e149));
    vertex_out_1.o0_ = vec2<f32>(((in2_1.x + (_e129 - (_e149 * _e1160))) / _e149), ((in2_1.y + _e1160) / _e154));
    vertex_out_1.o1_ = vec4<f32>(bitcast<f32>(_e983), bitcast<f32>(_e989), bitcast<f32>(_e995), bitcast<f32>(_e1001));
    vertex_out_1.o2_ = vec4<f32>(-(_e104), _e109, 0f, 0f);
    let _e1180 = vertex_out_1;
    return _e1180;
}
