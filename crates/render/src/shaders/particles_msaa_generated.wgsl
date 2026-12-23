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
@group(0) @binding(9)
var<storage> storage_0_9_: array<f32>;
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
    let _e32 = atomicAdd((&atomic_storage_0_3_[2u]), 0u);
    let _e38 = atomicAdd((&atomic_storage_0_3_[2u]), (0u - _e32));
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
    let _e44 = (_e41 * 30u);
    storage_0_2_[_e44] = 0f;
    storage_0_2_[(_e44 | 1u)] = 0f;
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
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_simulate(@builtin(global_invocation_id) global_invocation_id_3: vec3<u32>) {
    var _0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_2: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_3: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_4: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_5: u32;
    var _12_u002e_sroa_u002e_0_u002e_0_: f32;
    var _12_u002e_sroa_u002e_10_u002e_0_: f32;
    var _12_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_10_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_7_u002e_0_: f32;
    var bounced_u002e_sroa_u002e_10_u002e_0_: f32;
    var bounced_u002e_sroa_u002e_12_u002e_0_: f32;
    var bounced_u002e_sroa_u002e_13_u002e_0_: f32;
    var bounced_u002e_sroa_u002e_14_u002e_0_: f32;
    var bounced_u002e_sroa_u002e_16_u002e_0_: f32;
    var bounced_u002e_sroa_u002e_17_u002e_0_: f32;
    var bounced_u002e_sroa_u002e_22_u002e_0_: f32;
    var bounced_u002e_sroa_u002e_59_u002e_0_: f32;
    var collided_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_1_: f32;
    var collided_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_1_: f32;
    var collided_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_1_: f32;
    var collided_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_1_: f32;
    var collided_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_1_: f32;
    var collided_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_1_: f32;
    var collided_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_1_: f32;
    var collided_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_1_: f32;
    var collided_u002e_sroa_u002e_0_u002e_sroa_u002e_29_u002e_1_: f32;
    var collided_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_1_: f32;
    var collided_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_1_: f32;
    var collided_u002e_sroa_u002e_15_u002e_1_: f32;
    var collided_u002e_sroa_u002e_20_u002e_1_: f32;
    var collided_u002e_sroa_u002e_24_u002e_1_: f32;
    var collided_u002e_sroa_u002e_28_u002e_1_: f32;
    var collided_u002e_sroa_u002e_32_u002e_1_: f32;
    var collided_u002e_sroa_u002e_35_u002e_1_: f32;
    var collided_u002e_sroa_u002e_38_u002e_1_: f32;
    var collided_u002e_sroa_u002e_41_u002e_1_: f32;
    var collided_u002e_sroa_u002e_44_u002e_1_: f32;
    var collided_u002e_sroa_u002e_47_u002e_1_: f32;
    var collided_u002e_sroa_u002e_50_u002e_1_: f32;
    var collided_u002e_sroa_u002e_53_u002e_1_: f32;
    var collided_u002e_sroa_u002e_59_u002e_1_: f32;
    var collided_u002e_sroa_u002e_61_u002e_1_: f32;
    var collided_u002e_sroa_u002e_64_u002e_1_: f32;
    var collided_u002e_sroa_u002e_67_u002e_1_: f32;
    var collided_u002e_sroa_u002e_70_u002e_1_: f32;
    var contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_: f32;
    var contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_: f32;
    var contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_: f32;
    var contact_u002e_sroa_u002e_20_u002e_4_: f32;
    var index_u002e_sroa_u002e_0_u002e_0_: u32;
    var lifetime_u002e_sroa_u002e_0_u002e_0_: f32;
    var lifetime_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var lifetime_u002e_sroa_u002e_0_u002e_1_: f32;
    var low_raw_u002e_sroa_u002e_0_u002e_1_: f32;
    var low_raw_u002e_sroa_u002e_0_u002e_1_1: f32;
    var low_u002e_sroa_u002e_0_u002e_2_: u32;
    var low_u002e_sroa_u002e_0_u002e_2_1: u32;
    var next: array<u32, 30>;
    var normal_local_u002e_sroa_u002e_0_u002e_0_: f32;
    var normal_local_u002e_sroa_u002e_11_u002e_0_: f32;
    var normal_local_u002e_sroa_u002e_7_u002e_0_: f32;
    var normal_u002e_sroa_u002e_0_u002e_0_: f32;
    var normal_u002e_sroa_u002e_12_u002e_0_: f32;
    var normal_u002e_sroa_u002e_9_u002e_0_: f32;
    var out_u002e_lifetime_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_position_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_position_u002e_sroa_u002e_11_u002e_1_: f32;
    var out_u002e_position_u002e_sroa_u002e_8_u002e_1_: f32;
    var out_u002e_velocity_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_velocity_u002e_sroa_u002e_12_u002e_1_: f32;
    var out_u002e_velocity_u002e_sroa_u002e_7_u002e_1_: f32;
    var position_u002e_sroa_u002e_0_: f32;
    var position_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var position_u002e_sroa_u002e_0_u002e_1_: f32;
    var position_u002e_sroa_u002e_11_: f32;
    var position_u002e_sroa_u002e_11_u002e_0_u002e_lcssa: f32;
    var position_u002e_sroa_u002e_11_u002e_1_: f32;
    var position_u002e_sroa_u002e_8_: f32;
    var position_u002e_sroa_u002e_8_u002e_0_u002e_lcssa: f32;
    var position_u002e_sroa_u002e_8_u002e_1_: f32;
    var previous: array<u32, 30>;
    var recovered_u002e_sroa_u002e_0_u002e_1_: f32;
    var recovered_u002e_sroa_u002e_11_u002e_1_: f32;
    var recovered_u002e_sroa_u002e_9_u002e_1_: f32;
    var step_: array<u32, 22>;
    var velocity_u002e_sroa_u002e_0_: f32;
    var velocity_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var velocity_u002e_sroa_u002e_0_u002e_1_: f32;
    var velocity_u002e_sroa_u002e_12_: f32;
    var velocity_u002e_sroa_u002e_12_u002e_0_u002e_lcssa: f32;
    var velocity_u002e_sroa_u002e_12_u002e_1_: f32;
    var velocity_u002e_sroa_u002e_7_: f32;
    var velocity_u002e_sroa_u002e_7_u002e_0_u002e_lcssa: f32;
    var velocity_u002e_sroa_u002e_7_u002e_1_: f32;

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
    let _e104 = uniform_struct_0_0_.f23_.x;
    let _e108 = uniform_struct_0_0_.f23_.y;
    let _e112 = uniform_struct_0_0_.f23_.z;
    let _e120 = uniform_struct_0_0_.f31_.x;
    let _e124 = uniform_struct_0_0_.f31_.y;
    let _e135 = min(u32(_e124), u32(_e120));
    let _e137 = min(_e135, 64u);
    let _e141 = uniform_struct_0_0_.f19_.x;
    let _e145 = uniform_struct_0_0_.f19_.y;
    let _e149 = uniform_struct_0_0_.f19_.z;
    let _e153 = uniform_struct_0_0_.f19_.w;
    let _e157 = uniform_struct_0_0_.f20_.x;
    let _e161 = uniform_struct_0_0_.f20_.y;
    let _e177 = uniform_struct_0_0_.f1_.y;
    let _e195 = atomicAdd((&atomic_storage_0_3_[select(0u, 1u, (u32(_e177) == 0u))]), 0u);
    let _e199 = uniform_struct_0_0_.f1_.x;
    let _e212 = u32(_e199);
    let _e213 = min(_e195, _e212);
    if (global_invocation_id_3.x < _e213) {
    } else {
        return;
    }
    let _e216 = (global_invocation_id_3.x * 30u);
    let _e219 = storage_0_1_[_e216];
    let _e224 = storage_0_1_[(_e216 | 1u)];
    let _e229 = storage_0_1_[(_e216 + 2u)];
    let _e234 = storage_0_1_[(_e216 + 3u)];
    let _e239 = storage_0_1_[(_e216 + 4u)];
    let _e244 = storage_0_1_[(_e216 + 5u)];
    let _e249 = storage_0_1_[(_e216 + 6u)];
    let _e254 = storage_0_1_[(_e216 + 7u)];
    let _e259 = storage_0_1_[(_e216 + 8u)];
    let _e264 = storage_0_1_[(_e216 + 9u)];
    let _e269 = storage_0_1_[(_e216 + 10u)];
    let _e274 = storage_0_1_[(_e216 + 11u)];
    let _e279 = storage_0_1_[(_e216 + 12u)];
    let _e284 = storage_0_1_[(_e216 + 13u)];
    let _e289 = storage_0_1_[(_e216 + 14u)];
    let _e294 = storage_0_1_[(_e216 + 15u)];
    let _e299 = storage_0_1_[(_e216 + 16u)];
    let _e304 = storage_0_1_[(_e216 + 17u)];
    let _e309 = storage_0_1_[(_e216 + 18u)];
    let _e314 = storage_0_1_[(_e216 + 19u)];
    let _e319 = storage_0_1_[(_e216 + 20u)];
    let _e324 = storage_0_1_[(_e216 + 21u)];
    let _e329 = storage_0_1_[(_e216 + 22u)];
    let _e334 = storage_0_1_[(_e216 + 23u)];
    let _e339 = storage_0_1_[(_e216 + 24u)];
    let _e344 = storage_0_1_[(_e216 + 25u)];
    let _e349 = storage_0_1_[(_e216 + 26u)];
    let _e354 = storage_0_1_[(_e216 + 27u)];
    let _e359 = storage_0_1_[(_e216 + 28u)];
    let _e364 = storage_0_1_[(_e216 + 29u)];
    previous[(0u + 6u)] = bitcast<u32>(_e219);
    previous[(0u + 7u)] = bitcast<u32>(_e224);
    previous[(0u + 8u)] = bitcast<u32>(_e229);
    previous[(0u + 9u)] = bitcast<u32>(_e234);
    previous[(0u + 10u)] = bitcast<u32>(_e239);
    previous[(0u + 11u)] = bitcast<u32>(_e244);
    previous[(0u + 12u)] = bitcast<u32>(_e249);
    previous[(0u + 13u)] = bitcast<u32>(_e254);
    previous[(0u + 14u)] = bitcast<u32>(_e259);
    previous[(0u + 15u)] = bitcast<u32>(_e264);
    previous[(0u + 16u)] = bitcast<u32>(_e269);
    previous[(0u + 17u)] = bitcast<u32>(_e274);
    previous[(0u + 18u)] = bitcast<u32>(_e279);
    previous[(0u + 19u)] = bitcast<u32>(_e284);
    previous[(0u + 20u)] = bitcast<u32>(_e289);
    previous[(0u + 21u)] = bitcast<u32>(_e294);
    previous[(0u + 22u)] = bitcast<u32>(_e299);
    previous[(0u + 23u)] = bitcast<u32>(_e304);
    previous[(0u + 24u)] = bitcast<u32>(_e309);
    previous[(0u + 25u)] = bitcast<u32>(_e314);
    previous[(0u + 26u)] = bitcast<u32>(_e319);
    previous[(0u + 27u)] = bitcast<u32>(_e324);
    previous[(0u + 28u)] = bitcast<u32>(_e329);
    previous[(0u + 29u)] = bitcast<u32>(_e334);
    previous[0u] = bitcast<u32>(_e339);
    previous[(0u + 1u)] = bitcast<u32>(_e344);
    previous[(0u + 2u)] = bitcast<u32>(_e349);
    previous[(0u + 3u)] = bitcast<u32>(_e354);
    previous[(0u + 4u)] = bitcast<u32>(_e359);
    previous[(0u + 5u)] = bitcast<u32>(_e364);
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
    step_[(0u + 16u)] = bitcast<u32>(_e141);
    step_[(0u + 17u)] = bitcast<u32>(_e145);
    step_[(0u + 18u)] = bitcast<u32>(_e149);
    step_[(0u + 19u)] = bitcast<u32>(_e153);
    step_[(0u + 20u)] = bitcast<u32>(_e157);
    step_[(0u + 21u)] = bitcast<u32>(_e161);
    let _e625 = previous[(0u + 6u)];
    let _e626 = bitcast<f32>(_e625);
    let _e631 = previous[(0u + 7u)];
    let _e632 = bitcast<f32>(_e631);
    let _e637 = previous[(0u + 8u)];
    let _e638 = bitcast<f32>(_e637);
    let _e641 = step_[0u];
    let _e646 = step_[(0u + 1u)];
    let _e647 = bitcast<f32>(_e646);
    let _e652 = step_[(0u + 2u)];
    let _e653 = bitcast<f32>(_e652);
    let _e658 = step_[(0u + 3u)];
    let _e659 = bitcast<f32>(_e658);
    let _e664 = step_[(0u + 4u)];
    let _e665 = bitcast<f32>(_e664);
    let _e670 = step_[(0u + 5u)];
    let _e671 = bitcast<f32>(_e670);
    switch _e641 {
        case 1u: {
            let _e672 = (_e647 - _e626);
            let _e673 = (_e653 - _e632);
            let _e674 = (_e659 - _e638);
            let _e677 = dot(vec3<f32>(_e672, _e673, _e674), vec3<f32>(_e672, _e673, _e674));
            if !((_e677 <= 0.00000001f)) {
                let _e691 = ((_e665 * (1f / ((_e677 / (_e671 * _e671)) + 1f))) * (1f / sqrt(_e677)));
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (_e674 * _e691);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (_e673 * _e691);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (_e672 * _e691);
            } else {
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        }
        case 2u: {
            let _e708 = step_[(0u + 7u)];
            let _e709 = bitcast<f32>(_e708);
            let _e714 = step_[(0u + 6u)];
            let _e715 = bitcast<f32>(_e714);
            let _e716 = (_e626 - _e647);
            let _e717 = (_e632 - _e653);
            let _e718 = (_e638 - _e659);
            let _e737 = (_e665 * (1f / ((_e715 * (_e715 * dot(vec3<f32>(_e716, _e717, _e718), vec3<f32>(_e716, _e717, _e718)))) + 1f)));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (sin((_e709 + (_e716 * _e715))) * _e737);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (sin((_e709 + (_e718 * _e715))) * _e737);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (sin((_e709 + (_e717 * _e715))) * _e737);
        }
        default: {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    }
    let _e751 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_10_u002e_0_;
    let _e753 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_7_u002e_0_;
    let _e755 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_0_u002e_0_;
    let _e760 = step_[(0u + 9u)];
    let _e766 = step_[(0u + 10u)];
    let _e772 = step_[(0u + 11u)];
    let _e778 = step_[(0u + 12u)];
    let _e784 = step_[(0u + 13u)];
    let _e790 = step_[(0u + 14u)];
    let _e802 = previous[(0u + 9u)];
    let _e803 = bitcast<f32>(_e802);
    let _e808 = step_[(0u + 15u)];
    let _e809 = bitcast<f32>(_e808);
    let _e814 = step_[(0u + 8u)];
    let _e815 = bitcast<f32>(_e814);
    let _e819 = (_e803 + (_e815 * ((_e755 + (bitcast<f32>(_e760) + bitcast<f32>(_e778))) - (_e803 * _e809))));
    let _e824 = previous[(0u + 10u)];
    let _e825 = bitcast<f32>(_e824);
    let _e829 = (_e825 + (_e815 * ((_e753 + (bitcast<f32>(_e766) + bitcast<f32>(_e784))) - (_e809 * _e825))));
    let _e834 = previous[(0u + 11u)];
    let _e835 = bitcast<f32>(_e834);
    let _e839 = (_e835 + (_e815 * ((_e751 + (bitcast<f32>(_e772) + bitcast<f32>(_e790))) - (_e809 * _e835))));
    let _e843 = (_e626 + (_e815 * _e819));
    let _e844 = (_e632 + (_e815 * _e829));
    let _e845 = (_e638 + (_e815 * _e839));
    let _e850 = previous[(0u + 12u)];
    let _e852 = (_e815 + bitcast<f32>(_e850));
    let _e857 = previous[(0u + 13u)];
    let _e863 = previous[(0u + 14u)];
    let _e869 = previous[(0u + 15u)];
    let _e875 = previous[(0u + 16u)];
    let _e881 = previous[(0u + 17u)];
    let _e887 = previous[(0u + 18u)];
    let _e893 = previous[(0u + 19u)];
    let _e899 = previous[(0u + 20u)];
    let _e905 = previous[(0u + 21u)];
    let _e911 = previous[(0u + 22u)];
    let _e917 = previous[(0u + 23u)];
    let _e923 = previous[(0u + 24u)];
    let _e928 = step_[(0u + 16u)];
    let _e934 = step_[(0u + 17u)];
    let _e940 = step_[(0u + 18u)];
    let _e946 = step_[(0u + 19u)];
    let _e952 = step_[(0u + 20u)];
    let _e958 = step_[(0u + 21u)];
    let _e970 = previous[(0u + 26u)];
    let _e976 = previous[(0u + 27u)];
    let _e982 = previous[(0u + 28u)];
    let _e988 = previous[(0u + 29u)];
    let _e989 = bitcast<f32>(_e988);
    let _e999 = previous[(0u + 2u)];
    let _e1000 = bitcast<f32>(_e999);
    if !((_e1000 <= 1f)) {
        let _e1008 = previous[(0u + 1u)];
        let _e1009 = bitcast<f32>(_e1008);
        let _e1014 = previous[(0u + 3u)];
        let _e1015 = bitcast<f32>(_e1014);
        let _e1017 = (_e923 ^ 1603805692u);
        let _e1022 = (((_e1017 >> 16u) ^ _e1017) * 2146121005u);
        let _e1027 = (((_e1022 >> 15u) ^ _e1022) * 2221713035u);
        let _e1037 = ((f32(((_e1027 >> 24u) ^ (_e1027 >> 8u))) * 0.000000059604645f) + (_e852 * _e1009));
        if (_e1015 == 1f) {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_0_u002e_0_ = min(floor(_e1037), (_e1000 + -1f));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_5_u002e_0_ = _e1009;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_7_u002e_0_ = _e1015;
        } else {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_0_u002e_0_ = min(floor((_e1000 * fract((_e1037 / _e1000)))), (_e1000 + -1f));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_5_u002e_0_ = _e1009;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_7_u002e_0_ = _e1015;
        }
    } else {
        let _e1059 = previous[0u];
        let _e1065 = previous[(0u + 1u)];
        let _e1071 = previous[(0u + 3u)];
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1059);
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_5_u002e_0_ = bitcast<f32>(_e1065);
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e1071);
    }
    let _e1077 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_0_u002e_0_;
    let _e1079 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_5_u002e_0_;
    let _e1081 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_7_u002e_0_;
    let _e1086 = previous[(0u + 5u)];
    let _e1092 = previous[(0u + 4u)];
    next[(0u + 6u)] = bitcast<u32>(_e843);
    next[(0u + 7u)] = bitcast<u32>(_e844);
    next[(0u + 8u)] = bitcast<u32>(_e845);
    next[(0u + 9u)] = bitcast<u32>(_e819);
    next[(0u + 10u)] = bitcast<u32>(_e829);
    next[(0u + 11u)] = bitcast<u32>(_e839);
    next[(0u + 12u)] = bitcast<u32>(_e852);
    next[(0u + 13u)] = bitcast<u32>(bitcast<f32>(_e857));
    next[(0u + 14u)] = bitcast<u32>(bitcast<f32>(_e863));
    next[(0u + 15u)] = bitcast<u32>(bitcast<f32>(_e869));
    next[(0u + 16u)] = bitcast<u32>(bitcast<f32>(_e875));
    next[(0u + 17u)] = bitcast<u32>(bitcast<f32>(_e881));
    next[(0u + 18u)] = bitcast<u32>(bitcast<f32>(_e887));
    next[(0u + 19u)] = bitcast<u32>(bitcast<f32>(_e893));
    next[(0u + 20u)] = bitcast<u32>(bitcast<f32>(_e899));
    next[(0u + 21u)] = bitcast<u32>(bitcast<f32>(_e905));
    next[(0u + 22u)] = bitcast<u32>(bitcast<f32>(_e911));
    next[(0u + 23u)] = bitcast<u32>(bitcast<f32>(_e917));
    next[(0u + 24u)] = _e923;
    next[(0u + 25u)] = bitcast<u32>(-(dot(vec3<f32>((_e843 - bitcast<f32>(_e928)), (_e844 - bitcast<f32>(_e934)), (_e845 - bitcast<f32>(_e940))), vec3<f32>(bitcast<f32>(_e946), bitcast<f32>(_e952), bitcast<f32>(_e958)))));
    next[(0u + 26u)] = bitcast<u32>(bitcast<f32>(_e970));
    next[(0u + 27u)] = bitcast<u32>(bitcast<f32>(_e976));
    next[(0u + 28u)] = bitcast<u32>((fract(((bitcast<f32>(_e982) + (_e815 * _e989)) / 6.2831855f)) * 6.2831855f));
    next[(0u + 29u)] = bitcast<u32>(_e989);
    next[0u] = bitcast<u32>(_e1077);
    next[(0u + 1u)] = bitcast<u32>(_e1079);
    next[(0u + 2u)] = bitcast<u32>(_e1000);
    next[(0u + 3u)] = bitcast<u32>(_e1081);
    next[(0u + 4u)] = bitcast<u32>(bitcast<f32>(_e1092));
    next[(0u + 5u)] = bitcast<u32>(bitcast<f32>(_e1086));
    let _e1247 = uniform_struct_0_0_.f23_.x;
    let _e1251 = uniform_struct_0_0_.f23_.y;
    let _e1255 = uniform_struct_0_0_.f23_.z;
    if (_e1247 == 0f) {
        let _e1266 = next[(0u + 1u)];
        let _e1272 = next[(0u + 2u)];
        let _e1278 = next[(0u + 3u)];
        let _e1284 = next[(0u + 4u)];
        let _e1290 = next[(0u + 5u)];
        let _e1296 = next[(0u + 6u)];
        let _e1302 = next[(0u + 7u)];
        let _e1308 = next[(0u + 8u)];
        let _e1314 = next[(0u + 9u)];
        let _e1320 = next[(0u + 10u)];
        let _e1326 = next[(0u + 11u)];
        let _e1332 = next[(0u + 12u)];
        let _e1338 = next[(0u + 13u)];
        let _e1344 = next[(0u + 14u)];
        let _e1350 = next[(0u + 15u)];
        let _e1356 = next[(0u + 16u)];
        let _e1362 = next[(0u + 17u)];
        let _e1368 = next[(0u + 18u)];
        let _e1374 = next[(0u + 19u)];
        let _e1380 = next[(0u + 20u)];
        let _e1386 = next[(0u + 21u)];
        let _e1392 = next[(0u + 22u)];
        let _e1398 = next[(0u + 23u)];
        let _e1404 = next[(0u + 24u)];
        let _e1410 = next[(0u + 25u)];
        let _e1416 = next[(0u + 26u)];
        let _e1422 = next[(0u + 27u)];
        let _e1428 = next[(0u + 28u)];
        let _e1434 = next[(0u + 29u)];
        collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e1434);
        collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e1428);
        collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e1422);
        collided_u002e_sroa_u002e_61_u002e_1_ = bitcast<f32>(_e1416);
        collided_u002e_sroa_u002e_59_u002e_1_ = bitcast<f32>(_e1410);
        _0_ = bitcast<f32>(_e1404);
        collided_u002e_sroa_u002e_53_u002e_1_ = bitcast<f32>(_e1398);
        collided_u002e_sroa_u002e_50_u002e_1_ = bitcast<f32>(_e1392);
        collided_u002e_sroa_u002e_47_u002e_1_ = bitcast<f32>(_e1386);
        collided_u002e_sroa_u002e_44_u002e_1_ = bitcast<f32>(_e1380);
        collided_u002e_sroa_u002e_41_u002e_1_ = bitcast<f32>(_e1374);
        collided_u002e_sroa_u002e_38_u002e_1_ = bitcast<f32>(_e1368);
        collided_u002e_sroa_u002e_35_u002e_1_ = bitcast<f32>(_e1362);
        collided_u002e_sroa_u002e_32_u002e_1_ = bitcast<f32>(_e1356);
        collided_u002e_sroa_u002e_28_u002e_1_ = bitcast<f32>(_e1350);
        collided_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e1344);
        collided_u002e_sroa_u002e_20_u002e_1_ = bitcast<f32>(_e1338);
        collided_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e1332);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e1266);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e1272);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_1_ = bitcast<f32>(_e1278);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e1284);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_1_ = bitcast<f32>(_e1290);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_1_ = bitcast<f32>(_e1296);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e1302);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e1308);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_1_ = bitcast<f32>(_e1314);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_29_u002e_1_ = bitcast<f32>(_e1320);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_1_ = bitcast<f32>(_e1326);
    } else {
        let _e1469 = next[(0u + 6u)];
        let _e1470 = bitcast<f32>(_e1469);
        let _e1475 = next[(0u + 7u)];
        let _e1476 = bitcast<f32>(_e1475);
        let _e1481 = next[(0u + 8u)];
        let _e1482 = bitcast<f32>(_e1481);
        let _e1486 = uniform_struct_0_0_.f11_.x;
        let _e1491 = uniform_struct_0_0_.f12_.x;
        let _e1497 = uniform_struct_0_0_.f13_.x;
        let _e1503 = uniform_struct_0_0_.f14_.x;
        let _e1508 = uniform_struct_0_0_.f11_.y;
        let _e1513 = uniform_struct_0_0_.f12_.y;
        let _e1519 = uniform_struct_0_0_.f13_.y;
        let _e1525 = uniform_struct_0_0_.f14_.y;
        let _e1530 = uniform_struct_0_0_.f11_.w;
        let _e1535 = uniform_struct_0_0_.f12_.w;
        let _e1541 = uniform_struct_0_0_.f13_.w;
        let _e1547 = uniform_struct_0_0_.f14_.w;
        let _e1548 = (_e1547 + (((_e1470 * _e1530) + (_e1476 * _e1535)) + (_e1482 * _e1541)));
        let _e1554 = select(0f, (1f / _e1548), (_e1548 > 0.000001f));
        let _e1555 = ((_e1503 + (((_e1470 * _e1486) + (_e1476 * _e1491)) + (_e1482 * _e1497))) * _e1554);
        let _e1556 = ((_e1525 + (((_e1470 * _e1508) + (_e1476 * _e1513)) + (_e1482 * _e1519))) * _e1554);
        let _e1558 = textureDimensions(tex_0_6_);
        let _e1565 = f32(_e1558.x);
        let _e1566 = (((_e1555 * 0.5f) + 0.5f) * _e1565);
        if ((_e1558.x != 0u) & !((_e1566 <= 0f))) {
            if (_e1566 < _e1565) {
                _0_u002e_sroa_u002e_0_u002e_0_3 = u32(_e1566);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_3 = (_e1558.x + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_3 = 0u;
        }
        let _e1582 = _0_u002e_sroa_u002e_0_u002e_0_3;
        let _e1587 = f32(_e1558.y);
        let _e1588 = ((0.5f - (_e1556 * 0.5f)) * _e1587);
        if ((_e1558.y != 0u) & !((_e1588 <= 0f))) {
            if (_e1588 < _e1587) {
                _0_u002e_sroa_u002e_0_u002e_0_5 = u32(_e1588);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_5 = (_e1558.y + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_5 = 0u;
        }
        let _e1604 = _0_u002e_sroa_u002e_0_u002e_0_5;
        if (_e1554 == 0f) {
            _0_u002e_sroa_u002e_0_u002e_0_1 = -1f;
        } else {
            let _e1614 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e1582), bitcast<i32>(_e1604)), 0u);
            if !((_e1614 >= 1f)) {
                let _e1621 = uniform_struct_0_0_.f15_.w;
                let _e1626 = uniform_struct_0_0_.f16_.w;
                let _e1632 = uniform_struct_0_0_.f17_.w;
                let _e1638 = uniform_struct_0_0_.f18_.w;
                let _e1639 = (_e1638 + (((_e1555 * _e1621) + (_e1556 * _e1626)) + (_e1614 * _e1632)));
                let _e1643 = select(0.000001f, _e1639, (_e1639 > 0.000001f));
                let _e1647 = uniform_struct_0_0_.f15_.x;
                let _e1652 = uniform_struct_0_0_.f16_.x;
                let _e1658 = uniform_struct_0_0_.f17_.x;
                let _e1664 = uniform_struct_0_0_.f18_.x;
                let _e1670 = uniform_struct_0_0_.f15_.y;
                let _e1675 = uniform_struct_0_0_.f16_.y;
                let _e1681 = uniform_struct_0_0_.f17_.y;
                let _e1687 = uniform_struct_0_0_.f18_.y;
                let _e1693 = uniform_struct_0_0_.f15_.z;
                let _e1698 = uniform_struct_0_0_.f16_.z;
                let _e1704 = uniform_struct_0_0_.f17_.z;
                let _e1710 = uniform_struct_0_0_.f18_.z;
                let _e1716 = uniform_struct_0_0_.f19_.x;
                let _e1720 = uniform_struct_0_0_.f19_.y;
                let _e1724 = uniform_struct_0_0_.f19_.z;
                let _e1728 = uniform_struct_0_0_.f19_.w;
                let _e1732 = uniform_struct_0_0_.f20_.x;
                let _e1736 = uniform_struct_0_0_.f20_.y;
                _0_u002e_sroa_u002e_0_u002e_0_1 = dot(vec3<f32>((((_e1664 + (((_e1555 * _e1647) + (_e1556 * _e1652)) + (_e1614 * _e1658))) / _e1643) - _e1716), (((_e1687 + (((_e1555 * _e1670) + (_e1556 * _e1675)) + (_e1614 * _e1681))) / _e1643) - _e1720), (((_e1710 + (((_e1555 * _e1693) + (_e1556 * _e1698)) + (_e1614 * _e1704))) / _e1643) - _e1724)), vec3<f32>(_e1728, _e1732, _e1736));
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_1 = -1f;
            }
        }
        let _e1755 = _0_u002e_sroa_u002e_0_u002e_0_1;
        if !((_e1755 <= 0f)) {
            let _e1762 = uniform_struct_0_0_.f19_.x;
            let _e1766 = uniform_struct_0_0_.f19_.y;
            let _e1770 = uniform_struct_0_0_.f19_.z;
            let _e1774 = uniform_struct_0_0_.f19_.w;
            let _e1778 = uniform_struct_0_0_.f20_.x;
            let _e1782 = uniform_struct_0_0_.f20_.y;
            let _e1794 = uniform_struct_0_0_.f19_.x;
            let _e1798 = uniform_struct_0_0_.f19_.y;
            let _e1802 = uniform_struct_0_0_.f19_.z;
            let _e1806 = uniform_struct_0_0_.f19_.w;
            let _e1810 = uniform_struct_0_0_.f20_.x;
            let _e1814 = uniform_struct_0_0_.f20_.y;
            let _e1828 = dot(vec3<f32>((_e1470 - _e1794), (_e1476 - _e1798), (_e1482 - _e1802)), vec3<f32>(_e1806, _e1810, _e1814));
            if !((_e1828 <= _e1755)) {
                if (_e1247 == 1f) {
                    let _e1837 = next[(0u + 9u)];
                    let _e1843 = next[(0u + 10u)];
                    let _e1849 = next[(0u + 11u)];
                    let _e1855 = next[(0u + 12u)];
                    let _e1856 = bitcast<f32>(_e1855);
                    let _e1861 = next[(0u + 25u)];
                    let _e1867 = next[(0u + 14u)];
                    let _e1873 = next[(0u + 15u)];
                    let _e1879 = next[(0u + 16u)];
                    let _e1885 = next[(0u + 17u)];
                    let _e1891 = next[(0u + 18u)];
                    let _e1897 = next[(0u + 19u)];
                    let _e1903 = next[(0u + 20u)];
                    let _e1909 = next[(0u + 21u)];
                    let _e1915 = next[(0u + 22u)];
                    let _e1921 = next[(0u + 23u)];
                    let _e1927 = next[(0u + 24u)];
                    let _e1933 = next[(0u + 26u)];
                    let _e1939 = next[(0u + 27u)];
                    let _e1945 = next[(0u + 28u)];
                    let _e1951 = next[(0u + 29u)];
                    let _e1957 = next[(0u + 1u)];
                    let _e1963 = next[(0u + 2u)];
                    let _e1969 = next[(0u + 3u)];
                    let _e1975 = next[(0u + 4u)];
                    let _e1981 = next[(0u + 5u)];
                    collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e1951);
                    collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e1945);
                    collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e1939);
                    collided_u002e_sroa_u002e_61_u002e_1_ = bitcast<f32>(_e1933);
                    collided_u002e_sroa_u002e_59_u002e_1_ = bitcast<f32>(_e1861);
                    _0_ = bitcast<f32>(_e1927);
                    collided_u002e_sroa_u002e_53_u002e_1_ = bitcast<f32>(_e1921);
                    collided_u002e_sroa_u002e_50_u002e_1_ = bitcast<f32>(_e1915);
                    collided_u002e_sroa_u002e_47_u002e_1_ = bitcast<f32>(_e1909);
                    collided_u002e_sroa_u002e_44_u002e_1_ = bitcast<f32>(_e1903);
                    collided_u002e_sroa_u002e_41_u002e_1_ = bitcast<f32>(_e1897);
                    collided_u002e_sroa_u002e_38_u002e_1_ = bitcast<f32>(_e1891);
                    collided_u002e_sroa_u002e_35_u002e_1_ = bitcast<f32>(_e1885);
                    collided_u002e_sroa_u002e_32_u002e_1_ = bitcast<f32>(_e1879);
                    collided_u002e_sroa_u002e_28_u002e_1_ = bitcast<f32>(_e1873);
                    collided_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e1867);
                    collided_u002e_sroa_u002e_20_u002e_1_ = _e1856;
                    collided_u002e_sroa_u002e_15_u002e_1_ = _e1856;
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e1957);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e1963);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_1_ = bitcast<f32>(_e1969);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e1975);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_1_ = bitcast<f32>(_e1981);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_1_ = _e1470;
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_1_ = _e1476;
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_1_ = _e1482;
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_1_ = bitcast<f32>(_e1837);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_29_u002e_1_ = bitcast<f32>(_e1843);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_1_ = bitcast<f32>(_e1849);
                } else {
                    let _e2027 = uniform_struct_0_0_.f19_.w;
                    let _e2031 = uniform_struct_0_0_.f20_.x;
                    let _e2035 = uniform_struct_0_0_.f20_.y;
                    let _e2047 = uniform_struct_0_0_.f11_.x;
                    let _e2052 = uniform_struct_0_0_.f12_.x;
                    let _e2058 = uniform_struct_0_0_.f13_.x;
                    let _e2064 = uniform_struct_0_0_.f14_.x;
                    let _e2069 = uniform_struct_0_0_.f11_.y;
                    let _e2074 = uniform_struct_0_0_.f12_.y;
                    let _e2080 = uniform_struct_0_0_.f13_.y;
                    let _e2086 = uniform_struct_0_0_.f14_.y;
                    let _e2091 = uniform_struct_0_0_.f11_.w;
                    let _e2096 = uniform_struct_0_0_.f12_.w;
                    let _e2102 = uniform_struct_0_0_.f13_.w;
                    let _e2108 = uniform_struct_0_0_.f14_.w;
                    let _e2109 = (_e2108 + (((_e1470 * _e2091) + (_e1476 * _e2096)) + (_e1482 * _e2102)));
                    let _e2115 = select(0f, (1f / _e2109), (_e2109 > 0.000001f));
                    let _e2119 = textureDimensions(tex_0_6_);
                    let _e2126 = f32(_e2119.x);
                    let _e2127 = (((((_e2064 + (((_e1470 * _e2047) + (_e1476 * _e2052)) + (_e1482 * _e2058))) * _e2115) * 0.5f) + 0.5f) * _e2126);
                    if ((_e2119.x != 0u) & !((_e2127 <= 0f))) {
                        if (_e2127 < _e2126) {
                            _0_u002e_sroa_u002e_0_u002e_0_2 = u32(_e2127);
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_2 = (_e2119.x + 4294967295u);
                        }
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                    }
                    let _e2143 = _0_u002e_sroa_u002e_0_u002e_0_2;
                    let _e2148 = f32(_e2119.y);
                    let _e2149 = ((0.5f - (((_e2086 + (((_e1470 * _e2069) + (_e1476 * _e2074)) + (_e1482 * _e2080))) * _e2115) * 0.5f)) * _e2148);
                    if ((_e2119.y != 0u) & !((_e2149 <= 0f))) {
                        if (_e2149 < _e2148) {
                            _0_u002e_sroa_u002e_0_u002e_0_4 = u32(_e2149);
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_4 = (_e2119.y + 4294967295u);
                        }
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_4 = 0u;
                    }
                    let _e2165 = _0_u002e_sroa_u002e_0_u002e_0_4;
                    if (_e2115 == 0f) {
                        recovered_u002e_sroa_u002e_0_u002e_1_ = _e2027;
                        recovered_u002e_sroa_u002e_9_u002e_1_ = _e2031;
                        recovered_u002e_sroa_u002e_11_u002e_1_ = _e2035;
                    } else {
                        let _e2172 = textureDimensions(tex_0_6_);
                        let _e2179 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2143), bitcast<i32>(_e2165)), 0u);
                        if !((_e2179 >= 1f)) {
                            let _e2183 = f32(_e2143);
                            let _e2188 = u32(max((_e2183 + -1f), 0f));
                            let _e2195 = u32(min((_e2183 + 1f), (f32(_e2172.x) + -1f)));
                            let _e2196 = f32(_e2165);
                            let _e2201 = u32(max((_e2196 + -1f), 0f));
                            let _e2208 = u32(min((_e2196 + 1f), (f32(_e2172.y) + -1f)));
                            let _e2214 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2188), bitcast<i32>(_e2165)), 0u);
                            let _e2219 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2195), bitcast<i32>(_e2165)), 0u);
                            let _e2226 = !((_e2214 < 1f));
                            if (_e2226 | !((_e2219 < 1f))) {
                                low_raw_u002e_sroa_u002e_0_u002e_1_1 = select(_e2214, _e2219, _e2226);
                                low_u002e_sroa_u002e_0_u002e_2_1 = select(_e2188, _e2195, _e2226);
                            } else {
                                let _e2235 = (abs((_e2214 - _e2179)) < abs((_e2219 - _e2179)));
                                let _e2236 = select(_e2195, _e2188, _e2235);
                                if _e2235 {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e2214;
                                    low_u002e_sroa_u002e_0_u002e_2_1 = _e2236;
                                } else {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e2219;
                                    low_u002e_sroa_u002e_0_u002e_2_1 = _e2236;
                                }
                            }
                            let _e2242 = low_raw_u002e_sroa_u002e_0_u002e_1_1;
                            let _e2244 = low_u002e_sroa_u002e_0_u002e_2_1;
                            let _e2249 = select(0f, 1f, (_e2242 < 1f));
                            let _e2255 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2143), bitcast<i32>(_e2201)), 0u);
                            let _e2260 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2143), bitcast<i32>(_e2208)), 0u);
                            let _e2267 = !((_e2255 < 1f));
                            if (_e2267 | !((_e2260 < 1f))) {
                                low_raw_u002e_sroa_u002e_0_u002e_1_ = select(_e2255, _e2260, _e2267);
                                low_u002e_sroa_u002e_0_u002e_2_ = select(_e2201, _e2208, _e2267);
                            } else {
                                let _e2276 = (abs((_e2255 - _e2179)) < abs((_e2260 - _e2179)));
                                let _e2277 = select(_e2208, _e2201, _e2276);
                                if _e2276 {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_ = _e2255;
                                    low_u002e_sroa_u002e_0_u002e_2_ = _e2277;
                                } else {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_ = _e2260;
                                    low_u002e_sroa_u002e_0_u002e_2_ = _e2277;
                                }
                            }
                            let _e2283 = low_raw_u002e_sroa_u002e_0_u002e_1_;
                            let _e2285 = low_u002e_sroa_u002e_0_u002e_2_;
                            let _e2290 = select(0f, 1f, (_e2283 < 1f));
                            let _e2292 = textureDimensions(tex_0_6_);
                            let _e2300 = (_e2183 + 0.5f);
                            let _e2305 = (((_e2300 / f32(bitcast<i32>(_e2292.x))) * 2f) + -1f);
                            let _e2307 = (_e2196 + 0.5f);
                            let _e2312 = (1f - ((_e2307 / f32(bitcast<i32>(_e2292.y))) * 2f));
                            let _e2316 = uniform_struct_0_0_.f15_.w;
                            let _e2321 = uniform_struct_0_0_.f16_.w;
                            let _e2327 = uniform_struct_0_0_.f17_.w;
                            let _e2333 = uniform_struct_0_0_.f18_.w;
                            let _e2334 = (_e2333 + ((_e2179 * _e2327) + ((_e2316 * _e2305) + (_e2321 * _e2312))));
                            let _e2338 = select(0.000001f, _e2334, (_e2334 > 0.000001f));
                            let _e2342 = uniform_struct_0_0_.f15_.x;
                            let _e2347 = uniform_struct_0_0_.f16_.x;
                            let _e2353 = uniform_struct_0_0_.f17_.x;
                            let _e2359 = uniform_struct_0_0_.f18_.x;
                            let _e2361 = ((_e2359 + (((_e2305 * _e2342) + (_e2312 * _e2347)) + (_e2179 * _e2353))) / _e2338);
                            let _e2365 = uniform_struct_0_0_.f15_.y;
                            let _e2370 = uniform_struct_0_0_.f16_.y;
                            let _e2376 = uniform_struct_0_0_.f17_.y;
                            let _e2382 = uniform_struct_0_0_.f18_.y;
                            let _e2384 = ((_e2382 + (((_e2305 * _e2365) + (_e2312 * _e2370)) + (_e2179 * _e2376))) / _e2338);
                            let _e2388 = uniform_struct_0_0_.f15_.z;
                            let _e2393 = uniform_struct_0_0_.f16_.z;
                            let _e2399 = uniform_struct_0_0_.f17_.z;
                            let _e2405 = uniform_struct_0_0_.f18_.z;
                            let _e2407 = ((_e2405 + (((_e2305 * _e2388) + (_e2312 * _e2393)) + (_e2179 * _e2399))) / _e2338);
                            let _e2421 = ((((f32(_e2244) + 0.5f) / f32(bitcast<i32>(_e2292.x))) * 2f) + -1f);
                            let _e2426 = (1f - ((_e2307 / f32(bitcast<i32>(_e2292.y))) * 2f));
                            let _e2430 = uniform_struct_0_0_.f15_.w;
                            let _e2435 = uniform_struct_0_0_.f16_.w;
                            let _e2441 = uniform_struct_0_0_.f17_.w;
                            let _e2447 = uniform_struct_0_0_.f18_.w;
                            let _e2448 = (_e2447 + ((_e2242 * _e2441) + ((_e2430 * _e2421) + (_e2435 * _e2426))));
                            let _e2452 = select(0.000001f, _e2448, (_e2448 > 0.000001f));
                            let _e2456 = uniform_struct_0_0_.f15_.x;
                            let _e2461 = uniform_struct_0_0_.f16_.x;
                            let _e2467 = uniform_struct_0_0_.f17_.x;
                            let _e2473 = uniform_struct_0_0_.f18_.x;
                            let _e2479 = uniform_struct_0_0_.f15_.y;
                            let _e2484 = uniform_struct_0_0_.f16_.y;
                            let _e2490 = uniform_struct_0_0_.f17_.y;
                            let _e2496 = uniform_struct_0_0_.f18_.y;
                            let _e2502 = uniform_struct_0_0_.f15_.z;
                            let _e2507 = uniform_struct_0_0_.f16_.z;
                            let _e2513 = uniform_struct_0_0_.f17_.z;
                            let _e2519 = uniform_struct_0_0_.f18_.z;
                            let _e2532 = (((_e2300 / f32(bitcast<i32>(_e2292.x))) * 2f) + -1f);
                            let _e2540 = (1f - (((f32(_e2285) + 0.5f) / f32(bitcast<i32>(_e2292.y))) * 2f));
                            let _e2544 = uniform_struct_0_0_.f15_.w;
                            let _e2549 = uniform_struct_0_0_.f16_.w;
                            let _e2555 = uniform_struct_0_0_.f17_.w;
                            let _e2561 = uniform_struct_0_0_.f18_.w;
                            let _e2562 = (_e2561 + ((_e2283 * _e2555) + ((_e2544 * _e2532) + (_e2549 * _e2540))));
                            let _e2566 = select(0.000001f, _e2562, (_e2562 > 0.000001f));
                            let _e2570 = uniform_struct_0_0_.f15_.x;
                            let _e2575 = uniform_struct_0_0_.f16_.x;
                            let _e2581 = uniform_struct_0_0_.f17_.x;
                            let _e2587 = uniform_struct_0_0_.f18_.x;
                            let _e2593 = uniform_struct_0_0_.f15_.y;
                            let _e2598 = uniform_struct_0_0_.f16_.y;
                            let _e2604 = uniform_struct_0_0_.f17_.y;
                            let _e2610 = uniform_struct_0_0_.f18_.y;
                            let _e2616 = uniform_struct_0_0_.f15_.z;
                            let _e2621 = uniform_struct_0_0_.f16_.z;
                            let _e2627 = uniform_struct_0_0_.f17_.z;
                            let _e2633 = uniform_struct_0_0_.f18_.z;
                            let _e2639 = (_e2249 * (((_e2473 + (((_e2421 * _e2456) + (_e2426 * _e2461)) + (_e2242 * _e2467))) / _e2452) - _e2361));
                            let _e2640 = (_e2249 * (((_e2496 + (((_e2421 * _e2479) + (_e2426 * _e2484)) + (_e2242 * _e2490))) / _e2452) - _e2384));
                            let _e2641 = (_e2249 * (((_e2519 + (((_e2421 * _e2502) + (_e2426 * _e2507)) + (_e2242 * _e2513))) / _e2452) - _e2407));
                            let _e2645 = (_e2290 * (((_e2587 + (((_e2532 * _e2570) + (_e2540 * _e2575)) + (_e2283 * _e2581))) / _e2566) - _e2361));
                            let _e2646 = (_e2290 * (((_e2610 + (((_e2532 * _e2593) + (_e2540 * _e2598)) + (_e2283 * _e2604))) / _e2566) - _e2384));
                            let _e2647 = (_e2290 * (((_e2633 + (((_e2532 * _e2616) + (_e2540 * _e2621)) + (_e2283 * _e2627))) / _e2566) - _e2407));
                            let _e2664 = (((cross(vec3<f32>(_e2639, _e2640, _e2641), vec3<f32>(_e2645, _e2646, _e2647)).x * cross(vec3<f32>(_e2639, _e2640, _e2641), vec3<f32>(_e2645, _e2646, _e2647)).x) + (cross(vec3<f32>(_e2639, _e2640, _e2641), vec3<f32>(_e2645, _e2646, _e2647)).y * cross(vec3<f32>(_e2639, _e2640, _e2641), vec3<f32>(_e2645, _e2646, _e2647)).y)) + (cross(vec3<f32>(_e2639, _e2640, _e2641), vec3<f32>(_e2645, _e2646, _e2647)).z * cross(vec3<f32>(_e2639, _e2640, _e2641), vec3<f32>(_e2645, _e2646, _e2647)).z));
                            if (_e2664 > 0.000000000000000000000000000001f) {
                                let _e2669 = (1f / sqrt(_e2664));
                                recovered_u002e_sroa_u002e_0_u002e_1_ = (cross(vec3<f32>(_e2639, _e2640, _e2641), vec3<f32>(_e2645, _e2646, _e2647)).x * _e2669);
                                recovered_u002e_sroa_u002e_9_u002e_1_ = (cross(vec3<f32>(_e2639, _e2640, _e2641), vec3<f32>(_e2645, _e2646, _e2647)).y * _e2669);
                                recovered_u002e_sroa_u002e_11_u002e_1_ = (cross(vec3<f32>(_e2639, _e2640, _e2641), vec3<f32>(_e2645, _e2646, _e2647)).z * _e2669);
                            } else {
                                recovered_u002e_sroa_u002e_0_u002e_1_ = _e2027;
                                recovered_u002e_sroa_u002e_9_u002e_1_ = _e2031;
                                recovered_u002e_sroa_u002e_11_u002e_1_ = _e2035;
                            }
                        } else {
                            recovered_u002e_sroa_u002e_0_u002e_1_ = _e2027;
                            recovered_u002e_sroa_u002e_9_u002e_1_ = _e2031;
                            recovered_u002e_sroa_u002e_11_u002e_1_ = _e2035;
                        }
                    }
                    let _e2683 = recovered_u002e_sroa_u002e_0_u002e_1_;
                    let _e2685 = recovered_u002e_sroa_u002e_9_u002e_1_;
                    let _e2687 = recovered_u002e_sroa_u002e_11_u002e_1_;
                    let _e2692 = (dot(vec3<f32>(_e2683, _e2685, _e2687), vec3<f32>(_e1774, _e1778, _e1782)) > 0f);
                    let _e2696 = select(_e2683, -(_e2683), _e2692);
                    let _e2697 = select(_e2685, -(_e2685), _e2692);
                    let _e2698 = select(_e2687, -(_e2687), _e2692);
                    let _e2703 = ((_e1828 - _e1755) * dot(vec3<f32>(_e1774, _e1778, _e1782), vec3<f32>(_e2696, _e2697, _e2698)));
                    let _e2708 = select(0f, -(_e2703), (_e2703 < 0f));
                    let _e2712 = select(1f, _e2708, (_e2708 < 1f));
                    let _e2716 = (_e1470 + (_e2696 * _e2712));
                    let _e2717 = (_e1476 + (_e2697 * _e2712));
                    let _e2718 = (_e1482 + (_e2698 * _e2712));
                    let _e2723 = next[(0u + 9u)];
                    let _e2724 = bitcast<f32>(_e2723);
                    let _e2729 = next[(0u + 10u)];
                    let _e2730 = bitcast<f32>(_e2729);
                    let _e2735 = next[(0u + 11u)];
                    let _e2736 = bitcast<f32>(_e2735);
                    let _e2739 = dot(vec3<f32>(_e2724, _e2730, _e2736), vec3<f32>(_e2696, _e2697, _e2698));
                    let _e2751 = (1f - _e1255);
                    let _e2755 = (_e1251 * select(0f, _e2739, (_e2739 < 0f)));
                    let _e2766 = next[(0u + 13u)];
                    let _e2779 = next[(0u + 12u)];
                    let _e2785 = next[(0u + 14u)];
                    let _e2791 = next[(0u + 15u)];
                    let _e2797 = next[(0u + 16u)];
                    let _e2803 = next[(0u + 17u)];
                    let _e2809 = next[(0u + 18u)];
                    let _e2815 = next[(0u + 19u)];
                    let _e2821 = next[(0u + 20u)];
                    let _e2827 = next[(0u + 21u)];
                    let _e2833 = next[(0u + 22u)];
                    let _e2839 = next[(0u + 23u)];
                    let _e2845 = next[(0u + 24u)];
                    let _e2851 = next[(0u + 26u)];
                    let _e2857 = next[(0u + 27u)];
                    let _e2863 = next[(0u + 28u)];
                    let _e2869 = next[(0u + 29u)];
                    let _e2875 = next[(0u + 1u)];
                    let _e2881 = next[(0u + 2u)];
                    let _e2887 = next[(0u + 3u)];
                    let _e2893 = next[(0u + 4u)];
                    let _e2899 = next[(0u + 5u)];
                    collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e2869);
                    collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e2863);
                    collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e2857);
                    collided_u002e_sroa_u002e_61_u002e_1_ = bitcast<f32>(_e2851);
                    collided_u002e_sroa_u002e_59_u002e_1_ = -(dot(vec3<f32>((_e2716 - _e1762), (_e2717 - _e1766), (_e2718 - _e1770)), vec3<f32>(_e1774, _e1778, _e1782)));
                    _0_ = bitcast<f32>(_e2845);
                    collided_u002e_sroa_u002e_53_u002e_1_ = bitcast<f32>(_e2839);
                    collided_u002e_sroa_u002e_50_u002e_1_ = bitcast<f32>(_e2833);
                    collided_u002e_sroa_u002e_47_u002e_1_ = bitcast<f32>(_e2827);
                    collided_u002e_sroa_u002e_44_u002e_1_ = bitcast<f32>(_e2821);
                    collided_u002e_sroa_u002e_41_u002e_1_ = bitcast<f32>(_e2815);
                    collided_u002e_sroa_u002e_38_u002e_1_ = bitcast<f32>(_e2809);
                    collided_u002e_sroa_u002e_35_u002e_1_ = bitcast<f32>(_e2803);
                    collided_u002e_sroa_u002e_32_u002e_1_ = bitcast<f32>(_e2797);
                    collided_u002e_sroa_u002e_28_u002e_1_ = bitcast<f32>(_e2791);
                    collided_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e2785);
                    collided_u002e_sroa_u002e_20_u002e_1_ = bitcast<f32>(_e2766);
                    collided_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e2779);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e2875);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e2881);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_1_ = bitcast<f32>(_e2887);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e2893);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_1_ = bitcast<f32>(_e2899);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_1_ = _e2716;
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_1_ = _e2717;
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_1_ = _e2718;
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_1_ = ((_e2751 * (_e2724 - (_e2696 * _e2739))) - (_e2696 * _e2755));
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_29_u002e_1_ = ((_e2751 * (_e2730 - (_e2697 * _e2739))) - (_e2697 * _e2755));
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_1_ = ((_e2751 * (_e2736 - (_e2698 * _e2739))) - (_e2698 * _e2755));
                }
            } else {
                let _e2934 = next[(0u + 1u)];
                let _e2940 = next[(0u + 2u)];
                let _e2946 = next[(0u + 3u)];
                let _e2952 = next[(0u + 4u)];
                let _e2958 = next[(0u + 5u)];
                let _e2964 = next[(0u + 7u)];
                let _e2970 = next[(0u + 8u)];
                let _e2976 = next[(0u + 9u)];
                let _e2982 = next[(0u + 10u)];
                let _e2988 = next[(0u + 11u)];
                let _e2994 = next[(0u + 12u)];
                let _e3000 = next[(0u + 13u)];
                let _e3006 = next[(0u + 14u)];
                let _e3012 = next[(0u + 15u)];
                let _e3018 = next[(0u + 16u)];
                let _e3024 = next[(0u + 17u)];
                let _e3030 = next[(0u + 18u)];
                let _e3036 = next[(0u + 19u)];
                let _e3042 = next[(0u + 20u)];
                let _e3048 = next[(0u + 21u)];
                let _e3054 = next[(0u + 22u)];
                let _e3060 = next[(0u + 23u)];
                let _e3066 = next[(0u + 24u)];
                let _e3072 = next[(0u + 25u)];
                let _e3078 = next[(0u + 26u)];
                let _e3084 = next[(0u + 27u)];
                let _e3090 = next[(0u + 28u)];
                let _e3096 = next[(0u + 29u)];
                collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e3096);
                collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e3090);
                collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e3084);
                collided_u002e_sroa_u002e_61_u002e_1_ = bitcast<f32>(_e3078);
                collided_u002e_sroa_u002e_59_u002e_1_ = bitcast<f32>(_e3072);
                _0_ = bitcast<f32>(_e3066);
                collided_u002e_sroa_u002e_53_u002e_1_ = bitcast<f32>(_e3060);
                collided_u002e_sroa_u002e_50_u002e_1_ = bitcast<f32>(_e3054);
                collided_u002e_sroa_u002e_47_u002e_1_ = bitcast<f32>(_e3048);
                collided_u002e_sroa_u002e_44_u002e_1_ = bitcast<f32>(_e3042);
                collided_u002e_sroa_u002e_41_u002e_1_ = bitcast<f32>(_e3036);
                collided_u002e_sroa_u002e_38_u002e_1_ = bitcast<f32>(_e3030);
                collided_u002e_sroa_u002e_35_u002e_1_ = bitcast<f32>(_e3024);
                collided_u002e_sroa_u002e_32_u002e_1_ = bitcast<f32>(_e3018);
                collided_u002e_sroa_u002e_28_u002e_1_ = bitcast<f32>(_e3012);
                collided_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e3006);
                collided_u002e_sroa_u002e_20_u002e_1_ = bitcast<f32>(_e3000);
                collided_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e2994);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e2934);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e2940);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_1_ = bitcast<f32>(_e2946);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e2952);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_1_ = bitcast<f32>(_e2958);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_1_ = _e1470;
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e2964);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e2970);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_1_ = bitcast<f32>(_e2976);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_29_u002e_1_ = bitcast<f32>(_e2982);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_1_ = bitcast<f32>(_e2988);
            }
        } else {
            let _e3131 = next[(0u + 1u)];
            let _e3137 = next[(0u + 2u)];
            let _e3143 = next[(0u + 3u)];
            let _e3149 = next[(0u + 4u)];
            let _e3155 = next[(0u + 5u)];
            let _e3161 = next[(0u + 7u)];
            let _e3167 = next[(0u + 8u)];
            let _e3173 = next[(0u + 9u)];
            let _e3179 = next[(0u + 10u)];
            let _e3185 = next[(0u + 11u)];
            let _e3191 = next[(0u + 12u)];
            let _e3197 = next[(0u + 13u)];
            let _e3203 = next[(0u + 14u)];
            let _e3209 = next[(0u + 15u)];
            let _e3215 = next[(0u + 16u)];
            let _e3221 = next[(0u + 17u)];
            let _e3227 = next[(0u + 18u)];
            let _e3233 = next[(0u + 19u)];
            let _e3239 = next[(0u + 20u)];
            let _e3245 = next[(0u + 21u)];
            let _e3251 = next[(0u + 22u)];
            let _e3257 = next[(0u + 23u)];
            let _e3263 = next[(0u + 24u)];
            let _e3269 = next[(0u + 25u)];
            let _e3275 = next[(0u + 26u)];
            let _e3281 = next[(0u + 27u)];
            let _e3287 = next[(0u + 28u)];
            let _e3293 = next[(0u + 29u)];
            collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e3293);
            collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e3287);
            collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e3281);
            collided_u002e_sroa_u002e_61_u002e_1_ = bitcast<f32>(_e3275);
            collided_u002e_sroa_u002e_59_u002e_1_ = bitcast<f32>(_e3269);
            _0_ = bitcast<f32>(_e3263);
            collided_u002e_sroa_u002e_53_u002e_1_ = bitcast<f32>(_e3257);
            collided_u002e_sroa_u002e_50_u002e_1_ = bitcast<f32>(_e3251);
            collided_u002e_sroa_u002e_47_u002e_1_ = bitcast<f32>(_e3245);
            collided_u002e_sroa_u002e_44_u002e_1_ = bitcast<f32>(_e3239);
            collided_u002e_sroa_u002e_41_u002e_1_ = bitcast<f32>(_e3233);
            collided_u002e_sroa_u002e_38_u002e_1_ = bitcast<f32>(_e3227);
            collided_u002e_sroa_u002e_35_u002e_1_ = bitcast<f32>(_e3221);
            collided_u002e_sroa_u002e_32_u002e_1_ = bitcast<f32>(_e3215);
            collided_u002e_sroa_u002e_28_u002e_1_ = bitcast<f32>(_e3209);
            collided_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e3203);
            collided_u002e_sroa_u002e_20_u002e_1_ = bitcast<f32>(_e3197);
            collided_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e3191);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e3131);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e3137);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_1_ = bitcast<f32>(_e3143);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e3149);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_1_ = bitcast<f32>(_e3155);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_1_ = _e1470;
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e3161);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e3167);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_1_ = bitcast<f32>(_e3173);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_29_u002e_1_ = bitcast<f32>(_e3179);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_1_ = bitcast<f32>(_e3185);
        }
    }
    let _e3325 = collided_u002e_sroa_u002e_70_u002e_1_;
    let _e3327 = collided_u002e_sroa_u002e_67_u002e_1_;
    let _e3329 = collided_u002e_sroa_u002e_64_u002e_1_;
    let _e3331 = collided_u002e_sroa_u002e_61_u002e_1_;
    let _e3333 = collided_u002e_sroa_u002e_59_u002e_1_;
    let _e3335 = _0_;
    let _e3337 = collided_u002e_sroa_u002e_53_u002e_1_;
    let _e3339 = collided_u002e_sroa_u002e_50_u002e_1_;
    let _e3341 = collided_u002e_sroa_u002e_47_u002e_1_;
    let _e3343 = collided_u002e_sroa_u002e_44_u002e_1_;
    let _e3345 = collided_u002e_sroa_u002e_41_u002e_1_;
    let _e3347 = collided_u002e_sroa_u002e_38_u002e_1_;
    let _e3349 = collided_u002e_sroa_u002e_35_u002e_1_;
    let _e3351 = collided_u002e_sroa_u002e_32_u002e_1_;
    let _e3353 = collided_u002e_sroa_u002e_28_u002e_1_;
    let _e3355 = collided_u002e_sroa_u002e_24_u002e_1_;
    let _e3357 = collided_u002e_sroa_u002e_20_u002e_1_;
    let _e3359 = collided_u002e_sroa_u002e_15_u002e_1_;
    let _e3361 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_1_;
    let _e3363 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_1_;
    let _e3365 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_1_;
    let _e3367 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_1_;
    let _e3369 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_1_;
    let _e3371 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_1_;
    let _e3373 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_1_;
    let _e3375 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_1_;
    let _e3377 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_1_;
    let _e3379 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_29_u002e_1_;
    let _e3381 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_1_;
    let _e3384 = next[0u];
    let _e3386 = u32(_e104);
    if (_e3386 == 0u) {
        bounced_u002e_sroa_u002e_59_u002e_0_ = _e3333;
        bounced_u002e_sroa_u002e_22_u002e_0_ = _e3357;
        bounced_u002e_sroa_u002e_17_u002e_0_ = _e3381;
        bounced_u002e_sroa_u002e_16_u002e_0_ = _e3379;
        bounced_u002e_sroa_u002e_14_u002e_0_ = _e3377;
        bounced_u002e_sroa_u002e_13_u002e_0_ = _e3375;
        bounced_u002e_sroa_u002e_12_u002e_0_ = _e3373;
        bounced_u002e_sroa_u002e_10_u002e_0_ = _e3371;
    } else {
        if (_e3357 > 0f) {
            _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e3359 / _e3357), 0f, 1f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e3407 = _0_u002e_sroa_u002e_0_u002e_0_;
        let _e3408 = mix(_e3355, _e3353, _e3407);
        if (_e135 == 0u) {
            position_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3371;
            position_u002e_sroa_u002e_8_u002e_0_u002e_lcssa = _e3373;
            position_u002e_sroa_u002e_11_u002e_0_u002e_lcssa = _e3375;
            velocity_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3377;
            velocity_u002e_sroa_u002e_7_u002e_0_u002e_lcssa = _e3379;
            velocity_u002e_sroa_u002e_12_u002e_0_u002e_lcssa = _e3381;
            lifetime_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3357;
        } else {
            let _e3419 = (1f - _e112);
            index_u002e_sroa_u002e_0_u002e_0_ = 0u;
            lifetime_u002e_sroa_u002e_0_u002e_0_ = _e3357;
            velocity_u002e_sroa_u002e_12_ = _e3381;
            velocity_u002e_sroa_u002e_7_ = _e3379;
            velocity_u002e_sroa_u002e_0_ = _e3377;
            position_u002e_sroa_u002e_11_ = _e3375;
            position_u002e_sroa_u002e_8_ = _e3373;
            position_u002e_sroa_u002e_0_ = _e3371;
            loop {
                let _e3430 = index_u002e_sroa_u002e_0_u002e_0_;
                let _e3432 = lifetime_u002e_sroa_u002e_0_u002e_0_;
                let _e3434 = velocity_u002e_sroa_u002e_12_;
                let _e3436 = velocity_u002e_sroa_u002e_7_;
                let _e3438 = velocity_u002e_sroa_u002e_0_;
                let _e3440 = position_u002e_sroa_u002e_11_;
                let _e3442 = position_u002e_sroa_u002e_8_;
                let _e3444 = position_u002e_sroa_u002e_0_;
                let _e3446 = (_e3430 * 12u);
                let _e3449 = storage_0_9_[_e3446];
                let _e3454 = storage_0_9_[(_e3446 | 1u)];
                let _e3459 = storage_0_9_[(_e3446 | 2u)];
                let _e3464 = storage_0_9_[(_e3446 | 3u)];
                let _e3469 = storage_0_9_[(_e3446 + 4u)];
                let _e3474 = storage_0_9_[(_e3446 + 5u)];
                let _e3479 = storage_0_9_[(_e3446 + 6u)];
                let _e3484 = storage_0_9_[(_e3446 + 7u)];
                let _e3490 = storage_0_9_[(_e3446 + 8u)];
                let _e3495 = storage_0_9_[(_e3446 + 9u)];
                let _e3500 = storage_0_9_[(_e3446 + 10u)];
                let _e3505 = storage_0_9_[(_e3446 + 11u)];
                switch u32(_e3484) {
                    case 1u: {
                        let _e3506 = (_e3444 - _e3449);
                        let _e3507 = (_e3442 - _e3454);
                        let _e3508 = (_e3440 - _e3459);
                        let _e3511 = dot(vec3<f32>(_e3506, _e3507, _e3508), vec3<f32>(_e3506, _e3507, _e3508));
                        let _e3512 = (_e3408 + _e3464);
                        if (_e3511 < (_e3512 * _e3512)) {
                            if ((((_e3506 * _e3506) + (_e3507 * _e3507)) + (_e3508 * _e3508)) > 0.000000000001f) {
                                _12_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e3506, _e3507, _e3508)).x;
                                _12_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e3506, _e3507, _e3508)).y;
                                _12_u002e_sroa_u002e_10_u002e_0_ = normalize(vec3<f32>(_e3506, _e3507, _e3508)).z;
                            } else {
                                _12_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                _12_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                _12_u002e_sroa_u002e_10_u002e_0_ = 0f;
                            }
                            let _e3542 = _12_u002e_sroa_u002e_0_u002e_0_;
                            let _e3544 = _12_u002e_sroa_u002e_7_u002e_0_;
                            let _e3546 = _12_u002e_sroa_u002e_10_u002e_0_;
                            let _e3553 = ((((_e3542 * _e3542) + (_e3544 * _e3544)) + (_e3546 * _e3546)) > 0f);
                            contact_u002e_sroa_u002e_20_u002e_4_ = (_e3512 - sqrt(_e3511));
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_ = select(0f, _e3542, _e3553);
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_ = select(1f, _e3544, _e3553);
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_ = select(0f, _e3546, _e3553);
                            let _e3566 = contact_u002e_sroa_u002e_20_u002e_4_;
                            let _e3568 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_;
                            let _e3570 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_;
                            let _e3572 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_;
                            switch _e3386 {
                                case 1u: {
                                    position_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                                    position_u002e_sroa_u002e_8_u002e_1_ = _e3442;
                                    position_u002e_sroa_u002e_11_u002e_1_ = _e3440;
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                    velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3359;
                                }
                                case 2u: {
                                    let _e3581 = min(_e3566, 1f);
                                    let _e3585 = (_e3444 + (_e3568 * _e3581));
                                    let _e3586 = (_e3442 + (_e3581 * _e3570));
                                    let _e3587 = (_e3440 + (_e3581 * _e3572));
                                    let _e3590 = dot(vec3<f32>(_e3438, _e3436, _e3434), vec3<f32>(_e3568, _e3570, _e3572));
                                    if (_e3590 < 0f) {
                                        let _e3602 = (_e108 * _e3590);
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e3585;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e3586;
                                        position_u002e_sroa_u002e_11_u002e_1_ = _e3587;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = ((_e3419 * (_e3438 - (_e3568 * _e3590))) - (_e3568 * _e3602));
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = ((_e3419 * (_e3436 - (_e3570 * _e3590))) - (_e3570 * _e3602));
                                        velocity_u002e_sroa_u002e_12_u002e_1_ = ((_e3419 * (_e3434 - (_e3572 * _e3590))) - (_e3572 * _e3602));
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
                                    } else {
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e3585;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e3586;
                                        position_u002e_sroa_u002e_11_u002e_1_ = _e3587;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                        velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
                                    }
                                }
                                default: {
                                    position_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                                    position_u002e_sroa_u002e_8_u002e_1_ = _e3442;
                                    position_u002e_sroa_u002e_11_u002e_1_ = _e3440;
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                    velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
                                }
                            }
                        } else {
                            position_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                            position_u002e_sroa_u002e_8_u002e_1_ = _e3442;
                            position_u002e_sroa_u002e_11_u002e_1_ = _e3440;
                            velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                            velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                            velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                            lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
                        }
                    }
                    case 2u: {
                        let _e3637 = (_e3444 - _e3449);
                        let _e3638 = (_e3442 - _e3454);
                        let _e3639 = (_e3440 - _e3459);
                        let _e3640 = -(_e3490);
                        let _e3641 = -(_e3495);
                        let _e3642 = -(_e3500);
                        let _e3656 = (cross(vec3<f32>(_e3640, _e3641, _e3642), vec3<f32>(_e3637, _e3638, _e3639)).x * 2f);
                        let _e3658 = (cross(vec3<f32>(_e3640, _e3641, _e3642), vec3<f32>(_e3637, _e3638, _e3639)).y * 2f);
                        let _e3660 = (cross(vec3<f32>(_e3640, _e3641, _e3642), vec3<f32>(_e3637, _e3638, _e3639)).z * 2f);
                        let _e3679 = ((_e3637 + (_e3505 * _e3656)) + cross(vec3<f32>(_e3640, _e3641, _e3642), vec3<f32>(_e3656, _e3658, _e3660)).x);
                        let _e3680 = ((_e3638 + (_e3505 * _e3658)) + cross(vec3<f32>(_e3640, _e3641, _e3642), vec3<f32>(_e3656, _e3658, _e3660)).y);
                        let _e3681 = ((_e3639 + (_e3505 * _e3660)) + cross(vec3<f32>(_e3640, _e3641, _e3642), vec3<f32>(_e3656, _e3658, _e3660)).z);
                        let _e3688 = (_e3679 - clamp(_e3679, -(_e3469), _e3469));
                        let _e3689 = (_e3680 - clamp(_e3680, -(_e3474), _e3474));
                        let _e3690 = (_e3681 - clamp(_e3681, -(_e3479), _e3479));
                        let _e3693 = dot(vec3<f32>(_e3688, _e3689, _e3690), vec3<f32>(_e3688, _e3689, _e3690));
                        if (_e3693 > 0f) {
                            let _e3696 = sqrt(_e3693);
                            if (_e3696 < _e3408) {
                                let _e3699 = (1f / _e3696);
                                let _e3700 = (_e3688 * _e3699);
                                let _e3701 = (_e3689 * _e3699);
                                let _e3702 = (_e3690 * _e3699);
                                let _e3716 = (cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3700, _e3701, _e3702)).x * 2f);
                                let _e3718 = (cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3700, _e3701, _e3702)).y * 2f);
                                let _e3720 = (cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3700, _e3701, _e3702)).z * 2f);
                                contact_u002e_sroa_u002e_20_u002e_4_ = (_e3408 - _e3696);
                                contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_ = ((_e3700 + (_e3505 * _e3716)) + cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3716, _e3718, _e3720)).x);
                                contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_ = ((_e3701 + (_e3505 * _e3718)) + cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3716, _e3718, _e3720)).y);
                                contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_ = ((_e3702 + (_e3505 * _e3720)) + cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3716, _e3718, _e3720)).z);
                                let _e3748 = contact_u002e_sroa_u002e_20_u002e_4_;
                                let _e3750 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_;
                                let _e3752 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_;
                                let _e3754 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_;
                                switch _e3386 {
                                    case 1u: {
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e3442;
                                        position_u002e_sroa_u002e_11_u002e_1_ = _e3440;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                        velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3359;
                                    }
                                    case 2u: {
                                        let _e3763 = min(_e3748, 1f);
                                        let _e3767 = (_e3444 + (_e3750 * _e3763));
                                        let _e3768 = (_e3442 + (_e3763 * _e3752));
                                        let _e3769 = (_e3440 + (_e3763 * _e3754));
                                        let _e3772 = dot(vec3<f32>(_e3438, _e3436, _e3434), vec3<f32>(_e3750, _e3752, _e3754));
                                        if (_e3772 < 0f) {
                                            let _e3784 = (_e108 * _e3772);
                                            position_u002e_sroa_u002e_0_u002e_1_ = _e3767;
                                            position_u002e_sroa_u002e_8_u002e_1_ = _e3768;
                                            position_u002e_sroa_u002e_11_u002e_1_ = _e3769;
                                            velocity_u002e_sroa_u002e_0_u002e_1_ = ((_e3419 * (_e3438 - (_e3750 * _e3772))) - (_e3750 * _e3784));
                                            velocity_u002e_sroa_u002e_7_u002e_1_ = ((_e3419 * (_e3436 - (_e3752 * _e3772))) - (_e3752 * _e3784));
                                            velocity_u002e_sroa_u002e_12_u002e_1_ = ((_e3419 * (_e3434 - (_e3754 * _e3772))) - (_e3754 * _e3784));
                                            lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
                                        } else {
                                            position_u002e_sroa_u002e_0_u002e_1_ = _e3767;
                                            position_u002e_sroa_u002e_8_u002e_1_ = _e3768;
                                            position_u002e_sroa_u002e_11_u002e_1_ = _e3769;
                                            velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                            velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                            velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                            lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
                                        }
                                    }
                                    default: {
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e3442;
                                        position_u002e_sroa_u002e_11_u002e_1_ = _e3440;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                        velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
                                    }
                                }
                            } else {
                                position_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                                position_u002e_sroa_u002e_8_u002e_1_ = _e3442;
                                position_u002e_sroa_u002e_11_u002e_1_ = _e3440;
                                velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
                            }
                        } else {
                            let _e3820 = (_e3469 - abs(_e3679));
                            let _e3822 = (_e3474 - abs(_e3680));
                            let _e3824 = (_e3479 - abs(_e3681));
                            let _e3825 = (_e3822 < _e3820);
                            let _e3829 = select(_e3820, _e3822, _e3825);
                            let _e3830 = (_e3824 < _e3829);
                            switch select(select(0u, 1u, _e3825), 2u, _e3830) {
                                case 1u: {
                                    normal_local_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                    normal_local_u002e_sroa_u002e_7_u002e_0_ = select(1f, -1f, (_e3680 < 0f));
                                    normal_local_u002e_sroa_u002e_11_u002e_0_ = 0f;
                                }
                                case 2u: {
                                    normal_local_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                    normal_local_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                    normal_local_u002e_sroa_u002e_11_u002e_0_ = select(1f, -1f, (_e3681 < 0f));
                                }
                                default: {
                                    normal_local_u002e_sroa_u002e_0_u002e_0_ = select(1f, -1f, (_e3679 < 0f));
                                    normal_local_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                    normal_local_u002e_sroa_u002e_11_u002e_0_ = 0f;
                                }
                            }
                            let _e3865 = normal_local_u002e_sroa_u002e_0_u002e_0_;
                            let _e3867 = normal_local_u002e_sroa_u002e_7_u002e_0_;
                            let _e3869 = normal_local_u002e_sroa_u002e_11_u002e_0_;
                            let _e3883 = (cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3865, _e3867, _e3869)).x * 2f);
                            let _e3885 = (cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3865, _e3867, _e3869)).y * 2f);
                            let _e3887 = (cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3865, _e3867, _e3869)).z * 2f);
                            contact_u002e_sroa_u002e_20_u002e_4_ = (_e3408 + select(_e3829, _e3824, _e3830));
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_ = ((_e3865 + (_e3505 * _e3883)) + cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3883, _e3885, _e3887)).x);
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_ = ((_e3867 + (_e3505 * _e3885)) + cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3883, _e3885, _e3887)).y);
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_ = ((_e3869 + (_e3505 * _e3887)) + cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3883, _e3885, _e3887)).z);
                            let _e3915 = contact_u002e_sroa_u002e_20_u002e_4_;
                            let _e3917 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_;
                            let _e3919 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_;
                            let _e3921 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_;
                            switch _e3386 {
                                case 1u: {
                                    position_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                                    position_u002e_sroa_u002e_8_u002e_1_ = _e3442;
                                    position_u002e_sroa_u002e_11_u002e_1_ = _e3440;
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                    velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3359;
                                }
                                case 2u: {
                                    let _e3930 = min(_e3915, 1f);
                                    let _e3934 = (_e3444 + (_e3917 * _e3930));
                                    let _e3935 = (_e3442 + (_e3930 * _e3919));
                                    let _e3936 = (_e3440 + (_e3930 * _e3921));
                                    let _e3939 = dot(vec3<f32>(_e3438, _e3436, _e3434), vec3<f32>(_e3917, _e3919, _e3921));
                                    if (_e3939 < 0f) {
                                        let _e3951 = (_e108 * _e3939);
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e3934;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e3935;
                                        position_u002e_sroa_u002e_11_u002e_1_ = _e3936;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = ((_e3419 * (_e3438 - (_e3917 * _e3939))) - (_e3917 * _e3951));
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = ((_e3419 * (_e3436 - (_e3919 * _e3939))) - (_e3919 * _e3951));
                                        velocity_u002e_sroa_u002e_12_u002e_1_ = ((_e3419 * (_e3434 - (_e3921 * _e3939))) - (_e3921 * _e3951));
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
                                    } else {
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e3934;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e3935;
                                        position_u002e_sroa_u002e_11_u002e_1_ = _e3936;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                        velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
                                    }
                                }
                                default: {
                                    position_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                                    position_u002e_sroa_u002e_8_u002e_1_ = _e3442;
                                    position_u002e_sroa_u002e_11_u002e_1_ = _e3440;
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                    velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
                                }
                            }
                        }
                    }
                    case 3u: {
                        if ((((_e3469 * _e3469) + (_e3474 * _e3474)) + (_e3479 * _e3479)) > 0.000000000001f) {
                            normal_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e3469, _e3474, _e3479)).x;
                            normal_u002e_sroa_u002e_9_u002e_0_ = normalize(vec3<f32>(_e3469, _e3474, _e3479)).y;
                            normal_u002e_sroa_u002e_12_u002e_0_ = normalize(vec3<f32>(_e3469, _e3474, _e3479)).z;
                        } else {
                            normal_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            normal_u002e_sroa_u002e_9_u002e_0_ = 0f;
                            normal_u002e_sroa_u002e_12_u002e_0_ = 0f;
                        }
                        let _e4005 = normal_u002e_sroa_u002e_0_u002e_0_;
                        let _e4007 = normal_u002e_sroa_u002e_9_u002e_0_;
                        let _e4009 = normal_u002e_sroa_u002e_12_u002e_0_;
                        let _e4016 = ((((_e4005 * _e4005) + (_e4007 * _e4007)) + (_e4009 * _e4009)) > 0f);
                        let _e4018 = select(0f, _e4005, _e4016);
                        let _e4020 = select(1f, _e4007, _e4016);
                        let _e4022 = select(0f, _e4009, _e4016);
                        let _e4028 = dot(vec3<f32>((_e3444 - _e3449), (_e3442 - _e3454), (_e3440 - _e3459)), vec3<f32>(_e4018, _e4020, _e4022));
                        if (_e4028 < _e3408) {
                            contact_u002e_sroa_u002e_20_u002e_4_ = (_e3408 - _e4028);
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_ = _e4018;
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_ = _e4020;
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_ = _e4022;
                            let _e4036 = contact_u002e_sroa_u002e_20_u002e_4_;
                            let _e4038 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_;
                            let _e4040 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_;
                            let _e4042 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_;
                            switch _e3386 {
                                case 1u: {
                                    position_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                                    position_u002e_sroa_u002e_8_u002e_1_ = _e3442;
                                    position_u002e_sroa_u002e_11_u002e_1_ = _e3440;
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                    velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3359;
                                }
                                case 2u: {
                                    let _e4051 = min(_e4036, 1f);
                                    let _e4055 = (_e3444 + (_e4038 * _e4051));
                                    let _e4056 = (_e3442 + (_e4051 * _e4040));
                                    let _e4057 = (_e3440 + (_e4051 * _e4042));
                                    let _e4060 = dot(vec3<f32>(_e3438, _e3436, _e3434), vec3<f32>(_e4038, _e4040, _e4042));
                                    if (_e4060 < 0f) {
                                        let _e4072 = (_e108 * _e4060);
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e4055;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e4056;
                                        position_u002e_sroa_u002e_11_u002e_1_ = _e4057;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = ((_e3419 * (_e3438 - (_e4038 * _e4060))) - (_e4038 * _e4072));
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = ((_e3419 * (_e3436 - (_e4040 * _e4060))) - (_e4040 * _e4072));
                                        velocity_u002e_sroa_u002e_12_u002e_1_ = ((_e3419 * (_e3434 - (_e4042 * _e4060))) - (_e4042 * _e4072));
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
                                    } else {
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e4055;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e4056;
                                        position_u002e_sroa_u002e_11_u002e_1_ = _e4057;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                        velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
                                    }
                                }
                                default: {
                                    position_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                                    position_u002e_sroa_u002e_8_u002e_1_ = _e3442;
                                    position_u002e_sroa_u002e_11_u002e_1_ = _e3440;
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                    velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
                                }
                            }
                        } else {
                            position_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                            position_u002e_sroa_u002e_8_u002e_1_ = _e3442;
                            position_u002e_sroa_u002e_11_u002e_1_ = _e3440;
                            velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                            velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                            velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                            lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
                        }
                    }
                    default: {
                        position_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                        position_u002e_sroa_u002e_8_u002e_1_ = _e3442;
                        position_u002e_sroa_u002e_11_u002e_1_ = _e3440;
                        velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                        velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                        velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
                    }
                }
                let _e4115 = position_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_position_u002e_sroa_u002e_0_u002e_1_ = _e4115;
                let _e4118 = position_u002e_sroa_u002e_8_u002e_1_;
                out_u002e_position_u002e_sroa_u002e_8_u002e_1_ = _e4118;
                let _e4121 = position_u002e_sroa_u002e_11_u002e_1_;
                out_u002e_position_u002e_sroa_u002e_11_u002e_1_ = _e4121;
                let _e4124 = velocity_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_velocity_u002e_sroa_u002e_0_u002e_1_ = _e4124;
                let _e4127 = velocity_u002e_sroa_u002e_7_u002e_1_;
                out_u002e_velocity_u002e_sroa_u002e_7_u002e_1_ = _e4127;
                let _e4130 = velocity_u002e_sroa_u002e_12_u002e_1_;
                out_u002e_velocity_u002e_sroa_u002e_12_u002e_1_ = _e4130;
                let _e4133 = lifetime_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lifetime_u002e_sroa_u002e_0_u002e_1_ = _e4133;
                let _e4136 = (_e3430 + 1u);
                if (_e4136 == _e137) {
                    position_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4115;
                    position_u002e_sroa_u002e_8_u002e_0_u002e_lcssa = _e4118;
                    position_u002e_sroa_u002e_11_u002e_0_u002e_lcssa = _e4121;
                    velocity_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4124;
                    velocity_u002e_sroa_u002e_7_u002e_0_u002e_lcssa = _e4127;
                    velocity_u002e_sroa_u002e_12_u002e_0_u002e_lcssa = _e4130;
                    lifetime_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4133;
                    break;
                } else {
                    index_u002e_sroa_u002e_0_u002e_0_ = _e4136;
                    lifetime_u002e_sroa_u002e_0_u002e_0_ = _e4133;
                    velocity_u002e_sroa_u002e_12_ = _e4130;
                    velocity_u002e_sroa_u002e_7_ = _e4127;
                    velocity_u002e_sroa_u002e_0_ = _e4124;
                    position_u002e_sroa_u002e_11_ = _e4121;
                    position_u002e_sroa_u002e_8_ = _e4118;
                    position_u002e_sroa_u002e_0_ = _e4115;
                    continue;
                }
            }
        }
        let _e4168 = position_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4170 = position_u002e_sroa_u002e_8_u002e_0_u002e_lcssa;
        let _e4172 = position_u002e_sroa_u002e_11_u002e_0_u002e_lcssa;
        let _e4174 = velocity_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4176 = velocity_u002e_sroa_u002e_7_u002e_0_u002e_lcssa;
        let _e4178 = velocity_u002e_sroa_u002e_12_u002e_0_u002e_lcssa;
        let _e4180 = lifetime_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        bounced_u002e_sroa_u002e_59_u002e_0_ = -(dot(vec3<f32>((_e4168 - _e141), (_e4170 - _e145), (_e4172 - _e149)), vec3<f32>(_e153, _e157, _e161)));
        bounced_u002e_sroa_u002e_22_u002e_0_ = _e4180;
        bounced_u002e_sroa_u002e_17_u002e_0_ = _e4178;
        bounced_u002e_sroa_u002e_16_u002e_0_ = _e4176;
        bounced_u002e_sroa_u002e_14_u002e_0_ = _e4174;
        bounced_u002e_sroa_u002e_13_u002e_0_ = _e4172;
        bounced_u002e_sroa_u002e_12_u002e_0_ = _e4170;
        bounced_u002e_sroa_u002e_10_u002e_0_ = _e4168;
    }
    let _e4197 = bounced_u002e_sroa_u002e_59_u002e_0_;
    let _e4199 = bounced_u002e_sroa_u002e_22_u002e_0_;
    let _e4201 = bounced_u002e_sroa_u002e_17_u002e_0_;
    let _e4203 = bounced_u002e_sroa_u002e_16_u002e_0_;
    let _e4205 = bounced_u002e_sroa_u002e_14_u002e_0_;
    let _e4207 = bounced_u002e_sroa_u002e_13_u002e_0_;
    let _e4209 = bounced_u002e_sroa_u002e_12_u002e_0_;
    let _e4211 = bounced_u002e_sroa_u002e_10_u002e_0_;
    if ((((global_invocation_id_3.x & 63u) == 0u) & !((((_e104 <= _e104) && (0f <= 0f)) && (_e104 == 0f)))) & (_e135 != 0u)) {
        let _e4234 = atomicAdd((&atomic_storage_0_3_[2u]), (min((_e213 - global_invocation_id_3.x), 64u) * _e137));
    }
    if (_e3359 < _e4199) {
        let _e4243 = uniform_struct_0_0_.f1_.y;
        let _e4256 = atomicAdd((&atomic_storage_0_3_[u32(_e4243)]), 1u);
        if (_e4256 < _e212) {
            let _e4259 = (_e4256 * 30u);
            storage_0_2_[_e4259] = _e4211;
            storage_0_2_[(_e4259 | 1u)] = _e4209;
            storage_0_2_[(_e4259 + 2u)] = _e4207;
            storage_0_2_[(_e4259 + 3u)] = _e4205;
            storage_0_2_[(_e4259 + 4u)] = _e4203;
            storage_0_2_[(_e4259 + 5u)] = _e4201;
            storage_0_2_[(_e4259 + 6u)] = _e3359;
            storage_0_2_[(_e4259 + 7u)] = _e4199;
            storage_0_2_[(_e4259 + 8u)] = _e3355;
            storage_0_2_[(_e4259 + 9u)] = _e3353;
            storage_0_2_[(_e4259 + 10u)] = _e3351;
            storage_0_2_[(_e4259 + 11u)] = _e3349;
            storage_0_2_[(_e4259 + 12u)] = _e3347;
            storage_0_2_[(_e4259 + 13u)] = _e3345;
            storage_0_2_[(_e4259 + 14u)] = _e3343;
            storage_0_2_[(_e4259 + 15u)] = _e3341;
            storage_0_2_[(_e4259 + 16u)] = _e3339;
            storage_0_2_[(_e4259 + 17u)] = _e3337;
            storage_0_2_[(_e4259 + 18u)] = _e3335;
            storage_0_2_[(_e4259 + 19u)] = _e4197;
            storage_0_2_[(_e4259 + 20u)] = _e3331;
            storage_0_2_[(_e4259 + 21u)] = _e3329;
            storage_0_2_[(_e4259 + 22u)] = _e3327;
            storage_0_2_[(_e4259 + 23u)] = _e3325;
            storage_0_2_[(_e4259 + 24u)] = bitcast<f32>(_e3384);
            storage_0_2_[(_e4259 + 25u)] = _e3361;
            storage_0_2_[(_e4259 + 26u)] = _e3363;
            storage_0_2_[(_e4259 + 27u)] = _e3365;
            storage_0_2_[(_e4259 + 28u)] = _e3367;
            storage_0_2_[(_e4259 + 29u)] = _e3369;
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
    let _e42 = (_e33 * 30u);
    let _e44 = ((_e33 ^ _e23) * 30u);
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
            if (_e76 == 30u) {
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
            if (_e98 == 30u) {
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
    var _79_: array<u32, 30>;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_16_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_16_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_16_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_direction_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_direction_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_direction_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_offset_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_offset_u002e_sroa_u002e_6_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_offset_u002e_sroa_u002e_9_u002e_0_: f32;
    var desc: array<u32, 41>;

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
    desc[(0u + 35u)] = bitcast<u32>(_e215);
    desc[(0u + 36u)] = bitcast<u32>(_e219);
    desc[(0u + 37u)] = bitcast<u32>(_e223);
    desc[(0u + 38u)] = bitcast<u32>(_e227);
    desc[(0u + 39u)] = bitcast<u32>(_e231);
    desc[(0u + 40u)] = bitcast<u32>(_e235);
    let _e494 = (_e269 * 30u);
    let _e499 = desc[(0u + 8u)];
    let _e501 = (_e289 << 4u);
    let _e503 = (_e501 + 2654435769u);
    let _e508 = (((_e503 >> 16u) ^ _e503) * 2146121005u);
    let _e513 = (((_e508 >> 15u) ^ _e508) * 2221713035u);
    let _e517 = (((_e513 >> 16u) ^ _e513) ^ _e499);
    let _e522 = (((_e517 >> 16u) ^ _e517) * 2146121005u);
    let _e527 = (((_e522 >> 15u) ^ _e522) * 2221713035u);
    let _e535 = (f32(((_e527 >> 24u) ^ (_e527 >> 8u))) * 0.000000059604645f);
    let _e537 = (_e501 + 2654435770u);
    let _e542 = (((_e537 >> 16u) ^ _e537) * 2146121005u);
    let _e547 = (((_e542 >> 15u) ^ _e542) * 2221713035u);
    let _e551 = (((_e547 >> 16u) ^ _e547) ^ _e499);
    let _e556 = (((_e551 >> 16u) ^ _e551) * 2146121005u);
    let _e561 = (((_e556 >> 15u) ^ _e556) * 2221713035u);
    let _e569 = (f32(((_e561 >> 24u) ^ (_e561 >> 8u))) * 0.000000059604645f);
    let _e571 = (_e501 + 2654435771u);
    let _e576 = (((_e571 >> 16u) ^ _e571) * 2146121005u);
    let _e581 = (((_e576 >> 15u) ^ _e576) * 2221713035u);
    let _e585 = (((_e581 >> 16u) ^ _e581) ^ _e499);
    let _e590 = (((_e585 >> 16u) ^ _e585) * 2146121005u);
    let _e595 = (((_e590 >> 15u) ^ _e590) * 2221713035u);
    let _e603 = (f32(((_e595 >> 24u) ^ (_e595 >> 8u))) * 0.000000059604645f);
    let _e605 = (_e501 + 2654435772u);
    let _e610 = (((_e605 >> 16u) ^ _e605) * 2146121005u);
    let _e615 = (((_e610 >> 15u) ^ _e610) * 2221713035u);
    let _e619 = (((_e615 >> 16u) ^ _e615) ^ _e499);
    let _e624 = (((_e619 >> 16u) ^ _e619) * 2146121005u);
    let _e629 = (((_e624 >> 15u) ^ _e624) * 2221713035u);
    let _e637 = (f32(((_e629 >> 24u) ^ (_e629 >> 8u))) * 0.000000059604645f);
    let _e642 = desc[(0u + 12u)];
    let _e647 = desc[(0u + 13u)];
    let _e648 = bitcast<f32>(_e647);
    switch _e642 {
        case 1u: {
            let _e652 = ((_e535 * 2f) + -1f);
            let _e656 = ((_e569 * 2f) + -1f);
            let _e660 = ((_e603 * 2f) + -1f);
            if (((_e660 * _e660) + ((_e652 * _e652) + (_e656 * _e656))) > 0.000000000001f) {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_16_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e652, _e656, _e660)).x;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_16_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e652, _e656, _e660)).y;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_16_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e652, _e656, _e660)).z;
            } else {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_16_u002e_sroa_u002e_0_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_16_u002e_sroa_u002e_5_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_16_u002e_sroa_u002e_7_u002e_0_ = 0f;
            }
            let _e687 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_16_u002e_sroa_u002e_0_u002e_0_;
            let _e689 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_16_u002e_sroa_u002e_5_u002e_0_;
            let _e691 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_16_u002e_sroa_u002e_7_u002e_0_;
            let _e692 = (_e648 * _e637);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = (_e692 * _e691);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = (_e692 * _e689);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e692 * _e687);
        }
        case 2u: {
            let _e703 = desc[(0u + 15u)];
            let _e709 = desc[(0u + 14u)];
            let _e712 = (_e501 + 2654435774u);
            let _e717 = (((_e712 >> 16u) ^ _e712) * 2146121005u);
            let _e722 = (((_e717 >> 15u) ^ _e717) * 2221713035u);
            let _e726 = (((_e722 >> 16u) ^ _e722) ^ _e499);
            let _e731 = (((_e726 >> 16u) ^ _e726) * 2146121005u);
            let _e736 = (((_e731 >> 15u) ^ _e731) * 2221713035u);
            let _e746 = (_e501 + 2654435773u);
            let _e751 = (((_e746 >> 16u) ^ _e746) * 2146121005u);
            let _e756 = (((_e751 >> 15u) ^ _e751) * 2221713035u);
            let _e760 = (((_e756 >> 16u) ^ _e756) ^ _e499);
            let _e765 = (((_e760 >> 16u) ^ _e760) * 2146121005u);
            let _e770 = (((_e765 >> 15u) ^ _e765) * 2221713035u);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = ((((f32(((_e736 >> 24u) ^ (_e736 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e703));
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = ((((f32(((_e770 >> 24u) ^ (_e770 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e709));
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e648 * ((_e637 * 2f) + -1f));
        }
        default: {
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    }
    let _e804 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_offset_u002e_sroa_u002e_9_u002e_0_;
    let _e806 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_offset_u002e_sroa_u002e_6_u002e_0_;
    let _e808 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_offset_u002e_sroa_u002e_0_u002e_0_;
    let _e825 = desc[(0u + 19u)];
    let _e828 = (1f - bitcast<f32>(_e825));
    let _e833 = desc[(0u + 16u)];
    let _e839 = desc[(0u + 17u)];
    let _e845 = desc[(0u + 18u)];
    let _e850 = (bitcast<f32>(_e833) + (((_e535 * 2f) + -1f) * _e828));
    let _e851 = (bitcast<f32>(_e839) + (((_e569 * 2f) + -1f) * _e828));
    let _e852 = ((((_e603 * 2f) + -1f) * _e828) + bitcast<f32>(_e845));
    if ((((_e850 * _e850) + (_e851 * _e851)) + (_e852 * _e852)) > 0.000000000001f) {
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e850, _e851, _e852)).x;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e850, _e851, _e852)).y;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e850, _e851, _e852)).z;
    } else {
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = 0f;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = 0f;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = 0f;
    }
    let _e879 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_direction_u002e_sroa_u002e_0_u002e_0_;
    let _e881 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_direction_u002e_sroa_u002e_5_u002e_0_;
    let _e883 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_87_u002e_direction_u002e_sroa_u002e_7_u002e_0_;
    let _e885 = (_e501 + 2654435778u);
    let _e890 = (((_e885 >> 16u) ^ _e885) * 2146121005u);
    let _e895 = (((_e890 >> 15u) ^ _e890) * 2221713035u);
    let _e899 = (((_e895 >> 16u) ^ _e895) ^ _e499);
    let _e904 = (((_e899 >> 16u) ^ _e899) * 2146121005u);
    let _e909 = (((_e904 >> 15u) ^ _e904) * 2221713035u);
    let _e919 = (_e501 + 2654435777u);
    let _e924 = (((_e919 >> 16u) ^ _e919) * 2146121005u);
    let _e929 = (((_e924 >> 15u) ^ _e924) * 2221713035u);
    let _e933 = (((_e929 >> 16u) ^ _e929) ^ _e499);
    let _e938 = (((_e933 >> 16u) ^ _e933) * 2146121005u);
    let _e943 = (((_e938 >> 15u) ^ _e938) * 2221713035u);
    let _e953 = (_e501 + 2654435776u);
    let _e958 = (((_e953 >> 16u) ^ _e953) * 2146121005u);
    let _e963 = (((_e958 >> 15u) ^ _e958) * 2221713035u);
    let _e967 = (((_e963 >> 16u) ^ _e963) ^ _e499);
    let _e972 = (((_e967 >> 16u) ^ _e967) * 2146121005u);
    let _e977 = (((_e972 >> 15u) ^ _e972) * 2221713035u);
    let _e987 = (_e501 + 2654435775u);
    let _e992 = (((_e987 >> 16u) ^ _e987) * 2146121005u);
    let _e997 = (((_e992 >> 15u) ^ _e992) * 2221713035u);
    let _e1001 = (((_e997 >> 16u) ^ _e997) ^ _e499);
    let _e1006 = (((_e1001 >> 16u) ^ _e1001) * 2146121005u);
    let _e1011 = (((_e1006 >> 15u) ^ _e1006) * 2221713035u);
    let _e1024 = desc[(0u + 20u)];
    let _e1030 = desc[(0u + 21u)];
    let _e1032 = mix(bitcast<f32>(_e1024), bitcast<f32>(_e1030), (f32(((_e1011 >> 24u) ^ (_e1011 >> 8u))) * 0.000000059604645f));
    let _e1037 = desc[(0u + 22u)];
    let _e1043 = desc[(0u + 23u)];
    let _e1050 = desc[(0u + 29u)];
    let _e1051 = bitcast<f32>(_e1050);
    let _e1062 = desc[(0u + 9u)];
    let _e1068 = desc[(0u + 10u)];
    let _e1074 = desc[(0u + 11u)];
    let _e1076 = (_e808 + bitcast<f32>(_e1062));
    let _e1077 = (_e806 + bitcast<f32>(_e1068));
    let _e1078 = (_e804 + bitcast<f32>(_e1074));
    let _e1086 = desc[(0u + 24u)];
    let _e1092 = desc[(0u + 25u)];
    let _e1096 = desc[0u];
    let _e1102 = desc[(0u + 1u)];
    let _e1108 = desc[(0u + 2u)];
    let _e1114 = desc[(0u + 3u)];
    let _e1120 = desc[(0u + 4u)];
    let _e1126 = desc[(0u + 5u)];
    let _e1132 = desc[(0u + 6u)];
    let _e1138 = desc[(0u + 7u)];
    let _e1144 = desc[(0u + 35u)];
    let _e1150 = desc[(0u + 36u)];
    let _e1156 = desc[(0u + 37u)];
    let _e1162 = desc[(0u + 38u)];
    let _e1168 = desc[(0u + 39u)];
    let _e1174 = desc[(0u + 40u)];
    let _e1187 = desc[(0u + 26u)];
    let _e1193 = desc[(0u + 27u)];
    let _e1199 = desc[(0u + 28u)];
    let _e1206 = desc[(0u + 30u)];
    let _e1212 = desc[(0u + 31u)];
    let _e1218 = desc[(0u + 32u)];
    let _e1224 = desc[(0u + 33u)];
    let _e1230 = desc[(0u + 34u)];
    _79_[(0u + 6u)] = bitcast<u32>(_e1076);
    _79_[(0u + 7u)] = bitcast<u32>(_e1077);
    _79_[(0u + 8u)] = bitcast<u32>(_e1078);
    _79_[(0u + 9u)] = bitcast<u32>((_e879 * _e1032));
    _79_[(0u + 10u)] = bitcast<u32>((_e881 * _e1032));
    _79_[(0u + 11u)] = bitcast<u32>((_e883 * _e1032));
    _79_[(0u + 12u)] = bitcast<u32>(0f);
    _79_[(0u + 13u)] = bitcast<u32>(mix(bitcast<f32>(_e1037), bitcast<f32>(_e1043), (f32(((_e977 >> 24u) ^ (_e977 >> 8u))) * 0.000000059604645f)));
    _79_[(0u + 14u)] = bitcast<u32>(bitcast<f32>(_e1086));
    _79_[(0u + 15u)] = bitcast<u32>(bitcast<f32>(_e1092));
    _79_[(0u + 16u)] = bitcast<u32>(bitcast<f32>(_e1096));
    _79_[(0u + 17u)] = bitcast<u32>(bitcast<f32>(_e1102));
    _79_[(0u + 18u)] = bitcast<u32>(bitcast<f32>(_e1108));
    _79_[(0u + 19u)] = bitcast<u32>(bitcast<f32>(_e1114));
    _79_[(0u + 20u)] = bitcast<u32>(bitcast<f32>(_e1120));
    _79_[(0u + 21u)] = bitcast<u32>(bitcast<f32>(_e1126));
    _79_[(0u + 22u)] = bitcast<u32>(bitcast<f32>(_e1132));
    _79_[(0u + 23u)] = bitcast<u32>(bitcast<f32>(_e1138));
    _79_[(0u + 24u)] = _e289;
    _79_[(0u + 25u)] = bitcast<u32>(-(dot(vec3<f32>((_e1076 - bitcast<f32>(_e1144)), (_e1077 - bitcast<f32>(_e1150)), (_e1078 - bitcast<f32>(_e1156))), vec3<f32>(bitcast<f32>(_e1162), bitcast<f32>(_e1168), bitcast<f32>(_e1174)))));
    _79_[(0u + 26u)] = bitcast<u32>(bitcast<f32>(_e1187));
    _79_[(0u + 27u)] = bitcast<u32>(bitcast<f32>(_e1193));
    _79_[(0u + 28u)] = bitcast<u32>(select(0f, ((f32(((_e943 >> 24u) ^ (_e943 >> 8u))) * 0.000000059604645f) * 6.2831855f), (_e1051 > 0f)));
    _79_[(0u + 29u)] = bitcast<u32>(mix(bitcast<f32>(_e1199), _e1051, (f32(((_e909 >> 24u) ^ (_e909 >> 8u))) * 0.000000059604645f)));
    _79_[0u] = bitcast<u32>(0f);
    _79_[(0u + 1u)] = bitcast<u32>(bitcast<f32>(_e1206));
    _79_[(0u + 2u)] = bitcast<u32>(bitcast<f32>(_e1212));
    _79_[(0u + 3u)] = bitcast<u32>(bitcast<f32>(_e1218));
    _79_[(0u + 4u)] = bitcast<u32>(bitcast<f32>(_e1224));
    _79_[(0u + 5u)] = bitcast<u32>(bitcast<f32>(_e1230));
    let _e1385 = _79_[(0u + 6u)];
    storage_0_2_[_e494] = bitcast<f32>(_e1385);
    let _e1395 = _79_[(0u + 7u)];
    storage_0_2_[(_e494 | 1u)] = bitcast<f32>(_e1395);
    let _e1405 = _79_[(0u + 8u)];
    storage_0_2_[(_e494 + 2u)] = bitcast<f32>(_e1405);
    let _e1415 = _79_[(0u + 9u)];
    storage_0_2_[(_e494 + 3u)] = bitcast<f32>(_e1415);
    let _e1425 = _79_[(0u + 10u)];
    storage_0_2_[(_e494 + 4u)] = bitcast<f32>(_e1425);
    let _e1435 = _79_[(0u + 11u)];
    storage_0_2_[(_e494 + 5u)] = bitcast<f32>(_e1435);
    let _e1445 = _79_[(0u + 12u)];
    storage_0_2_[(_e494 + 6u)] = bitcast<f32>(_e1445);
    let _e1455 = _79_[(0u + 13u)];
    storage_0_2_[(_e494 + 7u)] = bitcast<f32>(_e1455);
    let _e1465 = _79_[(0u + 14u)];
    storage_0_2_[(_e494 + 8u)] = bitcast<f32>(_e1465);
    let _e1475 = _79_[(0u + 15u)];
    storage_0_2_[(_e494 + 9u)] = bitcast<f32>(_e1475);
    let _e1485 = _79_[(0u + 16u)];
    storage_0_2_[(_e494 + 10u)] = bitcast<f32>(_e1485);
    let _e1495 = _79_[(0u + 17u)];
    storage_0_2_[(_e494 + 11u)] = bitcast<f32>(_e1495);
    let _e1505 = _79_[(0u + 18u)];
    storage_0_2_[(_e494 + 12u)] = bitcast<f32>(_e1505);
    let _e1515 = _79_[(0u + 19u)];
    storage_0_2_[(_e494 + 13u)] = bitcast<f32>(_e1515);
    let _e1525 = _79_[(0u + 20u)];
    storage_0_2_[(_e494 + 14u)] = bitcast<f32>(_e1525);
    let _e1535 = _79_[(0u + 21u)];
    storage_0_2_[(_e494 + 15u)] = bitcast<f32>(_e1535);
    let _e1545 = _79_[(0u + 22u)];
    storage_0_2_[(_e494 + 16u)] = bitcast<f32>(_e1545);
    let _e1555 = _79_[(0u + 23u)];
    storage_0_2_[(_e494 + 17u)] = bitcast<f32>(_e1555);
    let _e1565 = _79_[(0u + 24u)];
    storage_0_2_[(_e494 + 18u)] = bitcast<f32>(_e1565);
    let _e1575 = _79_[(0u + 25u)];
    storage_0_2_[(_e494 + 19u)] = bitcast<f32>(_e1575);
    let _e1585 = _79_[(0u + 26u)];
    storage_0_2_[(_e494 + 20u)] = bitcast<f32>(_e1585);
    let _e1595 = _79_[(0u + 27u)];
    storage_0_2_[(_e494 + 21u)] = bitcast<f32>(_e1595);
    let _e1605 = _79_[(0u + 28u)];
    storage_0_2_[(_e494 + 22u)] = bitcast<f32>(_e1605);
    let _e1615 = _79_[(0u + 29u)];
    storage_0_2_[(_e494 + 23u)] = bitcast<f32>(_e1615);
    let _e1623 = _79_[0u];
    storage_0_2_[(_e494 + 24u)] = bitcast<f32>(_e1623);
    let _e1633 = _79_[(0u + 1u)];
    storage_0_2_[(_e494 + 25u)] = bitcast<f32>(_e1633);
    let _e1643 = _79_[(0u + 2u)];
    storage_0_2_[(_e494 + 26u)] = bitcast<f32>(_e1643);
    let _e1653 = _79_[(0u + 3u)];
    storage_0_2_[(_e494 + 27u)] = bitcast<f32>(_e1653);
    let _e1663 = _79_[(0u + 4u)];
    storage_0_2_[(_e494 + 28u)] = bitcast<f32>(_e1663);
    let _e1673 = _79_[(0u + 5u)];
    storage_0_2_[(_e494 + 29u)] = bitcast<f32>(_e1673);
    return;
}

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @builtin(sample_index) sample_index: u32, @location(0) uv: vec2<f32>, @location(1) in1_: vec4<f32>, @location(2) in2_: vec4<f32>) -> @location(0) vec4<f32> {
    var _0_u002e_sroa_u002e_0_u002e_0_6: f32;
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
        _0_u002e_sroa_u002e_0_u002e_0_6 = 1f;
        let _e84 = _0_u002e_sroa_u002e_0_u002e_0_6;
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
    _0_u002e_sroa_u002e_0_u002e_0_6 = clamp((select(1e30f, (1f / _e77), (_e77 > 0f)) * (((((((_e163 + (((_e112 * _e146) + (_e116 * _e151)) + (_e61 * _e157))) / _e142) - _e215) * _e227) + ((((_e186 + (((_e112 * _e169) + (_e116 * _e174)) + (_e61 * _e180))) / _e142) - _e219) * _e231)) + ((((_e209 + (((_e112 * _e192) + (_e116 * _e197)) + (_e61 * _e203))) / _e142) - _e223) * _e235)) - in2_.x)), 0f, 1f);
    let _e265 = _0_u002e_sroa_u002e_0_u002e_0_6;
    let _e270 = (((in1_.w * _e15.w) * (1f - _e32)) * _e265);
    fragment_out = vec4<f32>(((in1_.x * _e15.x) * _e270), ((in1_.y * _e15.y) * _e270), ((in1_.z * _e15.z) * _e270), (in2_.y * _e270));
    let _e281 = fragment_out;
    return _e281;
}

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32, @builtin(instance_index) instance_index: u32) -> VertexOut {
    var _0_u002e_sroa_u002e_0_u002e_0_10: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_11: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_7: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_8: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_9: f32;
    var vertex_out: VertexOut;

    let _e3 = (instance_index * 30u);
    let _e6 = storage_0_5_[_e3];
    let _e11 = storage_0_5_[(_e3 | 1u)];
    let _e16 = storage_0_5_[(_e3 + 2u)];
    let _e36 = storage_0_5_[(_e3 + 6u)];
    let _e41 = storage_0_5_[(_e3 + 7u)];
    let _e46 = storage_0_5_[(_e3 + 8u)];
    let _e51 = storage_0_5_[(_e3 + 9u)];
    let _e56 = storage_0_5_[(_e3 + 10u)];
    let _e61 = storage_0_5_[(_e3 + 11u)];
    let _e66 = storage_0_5_[(_e3 + 12u)];
    let _e71 = storage_0_5_[(_e3 + 13u)];
    let _e76 = storage_0_5_[(_e3 + 14u)];
    let _e81 = storage_0_5_[(_e3 + 15u)];
    let _e86 = storage_0_5_[(_e3 + 16u)];
    let _e91 = storage_0_5_[(_e3 + 17u)];
    let _e101 = storage_0_5_[(_e3 + 19u)];
    let _e106 = storage_0_5_[(_e3 + 20u)];
    let _e111 = storage_0_5_[(_e3 + 21u)];
    let _e116 = storage_0_5_[(_e3 + 22u)];
    let _e126 = storage_0_5_[(_e3 + 24u)];
    let _e146 = storage_0_5_[(_e3 + 28u)];
    let _e151 = storage_0_5_[(_e3 + 29u)];
    let _e160 = select(1f, -1f, ((vertex_index & 1u) == 0u));
    let _e165 = select(1f, -1f, ((vertex_index & 2u) == 0u));
    let _e193 = uniform_struct_0_0_.f20_.z;
    let _e197 = uniform_struct_0_0_.f20_.w;
    let _e201 = uniform_struct_0_0_.f21_.x;
    let _e205 = uniform_struct_0_0_.f21_.y;
    let _e209 = uniform_struct_0_0_.f21_.z;
    let _e213 = uniform_struct_0_0_.f21_.w;
    let _e217 = uniform_struct_0_0_.f7_.x;
    let _e225 = uniform_struct_0_0_.f7_.z;
    let _e245 = (_e41 > 0f);
    if _e245 {
        _0_u002e_sroa_u002e_0_u002e_0_11 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_11 = 1f;
    }
    let _e254 = _0_u002e_sroa_u002e_0_u002e_0_11;
    let _e257 = (select(0f, 1f, ((_e225 == -1f) | (_e106 == _e225))) * (select(0f, 1f, ((_e217 == -1f) | (_e111 == _e217))) * mix(_e46, _e51, _e254)));
    let _e258 = cos(_e116);
    let _e259 = sin(_e116);
    let _e262 = ((_e160 * _e258) - (_e165 * _e259));
    let _e265 = ((_e165 * _e258) + (_e160 * _e259));
    let _e270 = (_e6 + (_e257 * ((_e193 * _e262) + (_e205 * _e265))));
    let _e275 = (_e11 + (_e257 * ((_e197 * _e262) + (_e209 * _e265))));
    let _e280 = (_e16 + (_e257 * ((_e201 * _e262) + (_e213 * _e265))));
    let _e284 = uniform_struct_0_0_.f11_.x;
    let _e289 = uniform_struct_0_0_.f12_.x;
    let _e295 = uniform_struct_0_0_.f13_.x;
    let _e301 = uniform_struct_0_0_.f14_.x;
    let _e306 = uniform_struct_0_0_.f11_.y;
    let _e311 = uniform_struct_0_0_.f12_.y;
    let _e317 = uniform_struct_0_0_.f13_.y;
    let _e323 = uniform_struct_0_0_.f14_.y;
    let _e328 = uniform_struct_0_0_.f11_.z;
    let _e333 = uniform_struct_0_0_.f12_.z;
    let _e339 = uniform_struct_0_0_.f13_.z;
    let _e345 = uniform_struct_0_0_.f14_.z;
    let _e350 = uniform_struct_0_0_.f11_.w;
    let _e355 = uniform_struct_0_0_.f12_.w;
    let _e361 = uniform_struct_0_0_.f13_.w;
    let _e367 = uniform_struct_0_0_.f14_.w;
    vertex_out.position = vec4<f32>((_e301 + ((_e295 * _e280) + ((_e284 * _e270) + (_e289 * _e275)))), (_e323 + (((_e306 * _e270) + (_e311 * _e275)) + (_e280 * _e317))), (_e345 + (((_e270 * _e328) + (_e275 * _e333)) + (_e280 * _e339))), (_e367 + (((_e270 * _e350) + (_e275 * _e355)) + (_e280 * _e361))));
    let _e381 = floor((_e126 / _e146));
    vertex_out.o0_ = vec2<f32>(((((_e160 * 0.5f) + 0.5f) + (_e126 - (_e146 * _e381))) / _e146), (((0.5f - (_e165 * 0.5f)) + _e381) / _e151));
    if _e245 {
        _0_u002e_sroa_u002e_0_u002e_0_7 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_7 = 1f;
    }
    let _e399 = _0_u002e_sroa_u002e_0_u002e_0_7;
    let _e400 = mix(_e56, _e76, _e399);
    if _e245 {
        _0_u002e_sroa_u002e_0_u002e_0_8 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_8 = 1f;
    }
    let _e409 = _0_u002e_sroa_u002e_0_u002e_0_8;
    let _e410 = mix(_e61, _e81, _e409);
    if _e245 {
        _0_u002e_sroa_u002e_0_u002e_0_9 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_9 = 1f;
    }
    let _e419 = _0_u002e_sroa_u002e_0_u002e_0_9;
    let _e420 = mix(_e66, _e86, _e419);
    if _e245 {
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_10 = 1f;
        let _e424 = _0_u002e_sroa_u002e_0_u002e_0_10;
        vertex_out.o1_ = vec4<f32>(_e400, _e410, _e420, mix(_e71, _e91, _e424));
        vertex_out.o2_ = vec4<f32>(-(_e101), _e106, _e160, _e165);
        let _e434 = vertex_out;
        return _e434;
    }
    _0_u002e_sroa_u002e_0_u002e_0_10 = clamp((_e36 / _e41), 0f, 1f);
    let _e441 = _0_u002e_sroa_u002e_0_u002e_0_10;
    vertex_out.o1_ = vec4<f32>(_e400, _e410, _e420, mix(_e71, _e91, _e441));
    vertex_out.o2_ = vec4<f32>(-(_e101), _e106, _e160, _e165);
    let _e451 = vertex_out;
    return _e451;
}

@vertex
fn vs_main_mesh(@builtin(instance_index) instance_index_1: u32, @location(0) in0_: vec3<f32>, @location(2) in2_1: vec2<f32>) -> VertexOut {
    var _0_u002e_sroa_u002e_0_u002e_0_12: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_13: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_14: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_15: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_16: f32;
    var vertex_out_1: VertexOut;

    let _e4 = (instance_index_1 * 30u);
    let _e7 = storage_0_5_[_e4];
    let _e12 = storage_0_5_[(_e4 | 1u)];
    let _e17 = storage_0_5_[(_e4 + 2u)];
    let _e37 = storage_0_5_[(_e4 + 6u)];
    let _e42 = storage_0_5_[(_e4 + 7u)];
    let _e47 = storage_0_5_[(_e4 + 8u)];
    let _e52 = storage_0_5_[(_e4 + 9u)];
    let _e57 = storage_0_5_[(_e4 + 10u)];
    let _e62 = storage_0_5_[(_e4 + 11u)];
    let _e67 = storage_0_5_[(_e4 + 12u)];
    let _e72 = storage_0_5_[(_e4 + 13u)];
    let _e77 = storage_0_5_[(_e4 + 14u)];
    let _e82 = storage_0_5_[(_e4 + 15u)];
    let _e87 = storage_0_5_[(_e4 + 16u)];
    let _e92 = storage_0_5_[(_e4 + 17u)];
    let _e102 = storage_0_5_[(_e4 + 19u)];
    let _e107 = storage_0_5_[(_e4 + 20u)];
    let _e112 = storage_0_5_[(_e4 + 21u)];
    let _e117 = storage_0_5_[(_e4 + 22u)];
    let _e127 = storage_0_5_[(_e4 + 24u)];
    let _e147 = storage_0_5_[(_e4 + 28u)];
    let _e152 = storage_0_5_[(_e4 + 29u)];
    let _e168 = uniform_struct_0_0_.f19_.w;
    let _e172 = uniform_struct_0_0_.f20_.x;
    let _e176 = uniform_struct_0_0_.f20_.y;
    let _e180 = uniform_struct_0_0_.f20_.z;
    let _e184 = uniform_struct_0_0_.f20_.w;
    let _e188 = uniform_struct_0_0_.f21_.x;
    let _e192 = uniform_struct_0_0_.f21_.y;
    let _e196 = uniform_struct_0_0_.f21_.z;
    let _e200 = uniform_struct_0_0_.f21_.w;
    let _e204 = uniform_struct_0_0_.f7_.x;
    let _e212 = uniform_struct_0_0_.f7_.z;
    let _e232 = (_e42 > 0f);
    if _e232 {
        _0_u002e_sroa_u002e_0_u002e_0_16 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_16 = 1f;
    }
    let _e241 = _0_u002e_sroa_u002e_0_u002e_0_16;
    let _e244 = (select(0f, 1f, ((_e212 == -1f) | (_e107 == _e212))) * (select(0f, 1f, ((_e204 == -1f) | (_e112 == _e204))) * mix(_e47, _e52, _e241)));
    let _e248 = (in0_.x * _e244);
    let _e249 = (in0_.y * _e244);
    let _e250 = (_e244 * in0_.z);
    let _e255 = (((_e180 * _e248) + (_e184 * _e249)) + (_e188 * _e250));
    let _e260 = (((_e192 * _e248) + (_e196 * _e249)) + (_e200 * _e250));
    let _e265 = (((_e168 * _e248) + (_e172 * _e249)) + (_e176 * _e250));
    let _e266 = cos(_e117);
    let _e267 = sin(_e117);
    let _e270 = ((_e266 * _e255) - (_e267 * _e260));
    let _e273 = ((_e267 * _e255) + (_e266 * _e260));
    let _e289 = (_e7 + ((_e168 * _e265) + ((_e180 * _e270) + (_e192 * _e273))));
    let _e290 = (_e12 + ((_e172 * _e265) + ((_e184 * _e270) + (_e196 * _e273))));
    let _e291 = (_e17 + ((_e176 * _e265) + ((_e188 * _e270) + (_e200 * _e273))));
    let _e295 = uniform_struct_0_0_.f11_.x;
    let _e300 = uniform_struct_0_0_.f12_.x;
    let _e306 = uniform_struct_0_0_.f13_.x;
    let _e312 = uniform_struct_0_0_.f14_.x;
    let _e317 = uniform_struct_0_0_.f11_.y;
    let _e322 = uniform_struct_0_0_.f12_.y;
    let _e328 = uniform_struct_0_0_.f13_.y;
    let _e334 = uniform_struct_0_0_.f14_.y;
    let _e339 = uniform_struct_0_0_.f11_.z;
    let _e344 = uniform_struct_0_0_.f12_.z;
    let _e350 = uniform_struct_0_0_.f13_.z;
    let _e356 = uniform_struct_0_0_.f14_.z;
    let _e361 = uniform_struct_0_0_.f11_.w;
    let _e366 = uniform_struct_0_0_.f12_.w;
    let _e372 = uniform_struct_0_0_.f13_.w;
    let _e378 = uniform_struct_0_0_.f14_.w;
    vertex_out_1.position = vec4<f32>((_e312 + ((_e306 * _e291) + ((_e295 * _e289) + (_e300 * _e290)))), (_e334 + ((_e328 * _e291) + ((_e317 * _e289) + (_e322 * _e290)))), (_e356 + (((_e289 * _e339) + (_e290 * _e344)) + (_e291 * _e350))), (_e378 + (((_e289 * _e361) + (_e290 * _e366)) + (_e291 * _e372))));
    let _e386 = floor((_e127 / _e147));
    vertex_out_1.o0_ = vec2<f32>(((in2_1.x + (_e127 - (_e147 * _e386))) / _e147), ((in2_1.y + _e386) / _e152));
    if _e232 {
        _0_u002e_sroa_u002e_0_u002e_0_12 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_12 = 1f;
    }
    let _e404 = _0_u002e_sroa_u002e_0_u002e_0_12;
    let _e405 = mix(_e57, _e77, _e404);
    if _e232 {
        _0_u002e_sroa_u002e_0_u002e_0_13 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_13 = 1f;
    }
    let _e414 = _0_u002e_sroa_u002e_0_u002e_0_13;
    let _e415 = mix(_e62, _e82, _e414);
    if _e232 {
        _0_u002e_sroa_u002e_0_u002e_0_14 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_14 = 1f;
    }
    let _e424 = _0_u002e_sroa_u002e_0_u002e_0_14;
    let _e425 = mix(_e67, _e87, _e424);
    if _e232 {
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_15 = 1f;
        let _e429 = _0_u002e_sroa_u002e_0_u002e_0_15;
        vertex_out_1.o1_ = vec4<f32>(_e405, _e415, _e425, mix(_e72, _e92, _e429));
        vertex_out_1.o2_ = vec4<f32>(-(_e102), _e107, 0f, 0f);
        let _e441 = vertex_out_1;
        return _e441;
    }
    _0_u002e_sroa_u002e_0_u002e_0_15 = clamp((_e37 / _e42), 0f, 1f);
    let _e448 = _0_u002e_sroa_u002e_0_u002e_0_15;
    vertex_out_1.o1_ = vec4<f32>(_e405, _e415, _e425, mix(_e72, _e92, _e448));
    vertex_out_1.o2_ = vec4<f32>(-(_e102), _e107, 0f, 0f);
    let _e460 = vertex_out_1;
    return _e460;
}
