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
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_48_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_48_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_48_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_10_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_7_u002e_0_: f32;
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
    let _e120 = uniform_struct_0_0_.f30_.x;
    let _e124 = uniform_struct_0_0_.f30_.y;
    let _e136 = uniform_struct_0_0_.f19_.x;
    let _e140 = uniform_struct_0_0_.f19_.y;
    let _e144 = uniform_struct_0_0_.f19_.z;
    let _e148 = uniform_struct_0_0_.f19_.w;
    let _e152 = uniform_struct_0_0_.f20_.x;
    let _e156 = uniform_struct_0_0_.f20_.y;
    let _e172 = uniform_struct_0_0_.f1_.y;
    let _e190 = atomicAdd((&atomic_storage_0_3_[select(0u, 1u, (u32(_e172) == 0u))]), 0u);
    let _e194 = uniform_struct_0_0_.f1_.x;
    let _e207 = u32(_e194);
    if (global_invocation_id_3.x < min(_e190, _e207)) {
    } else {
        return;
    }
    let _e212 = min(u32(_e120), u32(_e124));
    let _e214 = (global_invocation_id_3.x * 30u);
    let _e217 = storage_0_1_[_e214];
    let _e222 = storage_0_1_[(_e214 | 1u)];
    let _e227 = storage_0_1_[(_e214 + 2u)];
    let _e232 = storage_0_1_[(_e214 + 3u)];
    let _e237 = storage_0_1_[(_e214 + 4u)];
    let _e242 = storage_0_1_[(_e214 + 5u)];
    let _e247 = storage_0_1_[(_e214 + 6u)];
    let _e252 = storage_0_1_[(_e214 + 7u)];
    let _e257 = storage_0_1_[(_e214 + 8u)];
    let _e262 = storage_0_1_[(_e214 + 9u)];
    let _e267 = storage_0_1_[(_e214 + 10u)];
    let _e272 = storage_0_1_[(_e214 + 11u)];
    let _e277 = storage_0_1_[(_e214 + 12u)];
    let _e282 = storage_0_1_[(_e214 + 13u)];
    let _e287 = storage_0_1_[(_e214 + 14u)];
    let _e292 = storage_0_1_[(_e214 + 15u)];
    let _e297 = storage_0_1_[(_e214 + 16u)];
    let _e302 = storage_0_1_[(_e214 + 17u)];
    let _e307 = storage_0_1_[(_e214 + 18u)];
    let _e312 = storage_0_1_[(_e214 + 19u)];
    let _e317 = storage_0_1_[(_e214 + 20u)];
    let _e322 = storage_0_1_[(_e214 + 21u)];
    let _e327 = storage_0_1_[(_e214 + 22u)];
    let _e332 = storage_0_1_[(_e214 + 23u)];
    let _e337 = storage_0_1_[(_e214 + 24u)];
    let _e342 = storage_0_1_[(_e214 + 25u)];
    let _e347 = storage_0_1_[(_e214 + 26u)];
    let _e352 = storage_0_1_[(_e214 + 27u)];
    let _e357 = storage_0_1_[(_e214 + 28u)];
    let _e362 = storage_0_1_[(_e214 + 29u)];
    previous[(0u + 6u)] = bitcast<u32>(_e217);
    previous[(0u + 7u)] = bitcast<u32>(_e222);
    previous[(0u + 8u)] = bitcast<u32>(_e227);
    previous[(0u + 9u)] = bitcast<u32>(_e232);
    previous[(0u + 10u)] = bitcast<u32>(_e237);
    previous[(0u + 11u)] = bitcast<u32>(_e242);
    previous[(0u + 12u)] = bitcast<u32>(_e247);
    previous[(0u + 13u)] = bitcast<u32>(_e252);
    previous[(0u + 14u)] = bitcast<u32>(_e257);
    previous[(0u + 15u)] = bitcast<u32>(_e262);
    previous[(0u + 16u)] = bitcast<u32>(_e267);
    previous[(0u + 17u)] = bitcast<u32>(_e272);
    previous[(0u + 18u)] = bitcast<u32>(_e277);
    previous[(0u + 19u)] = bitcast<u32>(_e282);
    previous[(0u + 20u)] = bitcast<u32>(_e287);
    previous[(0u + 21u)] = bitcast<u32>(_e292);
    previous[(0u + 22u)] = bitcast<u32>(_e297);
    previous[(0u + 23u)] = bitcast<u32>(_e302);
    previous[(0u + 24u)] = bitcast<u32>(_e307);
    previous[(0u + 25u)] = bitcast<u32>(_e312);
    previous[(0u + 26u)] = bitcast<u32>(_e317);
    previous[(0u + 27u)] = bitcast<u32>(_e322);
    previous[(0u + 28u)] = bitcast<u32>(_e327);
    previous[(0u + 29u)] = bitcast<u32>(_e332);
    previous[0u] = bitcast<u32>(_e337);
    previous[(0u + 1u)] = bitcast<u32>(_e342);
    previous[(0u + 2u)] = bitcast<u32>(_e347);
    previous[(0u + 3u)] = bitcast<u32>(_e352);
    previous[(0u + 4u)] = bitcast<u32>(_e357);
    previous[(0u + 5u)] = bitcast<u32>(_e362);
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
    step_[(0u + 16u)] = bitcast<u32>(_e136);
    step_[(0u + 17u)] = bitcast<u32>(_e140);
    step_[(0u + 18u)] = bitcast<u32>(_e144);
    step_[(0u + 19u)] = bitcast<u32>(_e148);
    step_[(0u + 20u)] = bitcast<u32>(_e152);
    step_[(0u + 21u)] = bitcast<u32>(_e156);
    let _e623 = previous[(0u + 6u)];
    let _e624 = bitcast<f32>(_e623);
    let _e629 = previous[(0u + 7u)];
    let _e630 = bitcast<f32>(_e629);
    let _e635 = previous[(0u + 8u)];
    let _e636 = bitcast<f32>(_e635);
    let _e639 = step_[0u];
    let _e644 = step_[(0u + 1u)];
    let _e645 = bitcast<f32>(_e644);
    let _e650 = step_[(0u + 2u)];
    let _e651 = bitcast<f32>(_e650);
    let _e656 = step_[(0u + 3u)];
    let _e657 = bitcast<f32>(_e656);
    let _e662 = step_[(0u + 4u)];
    let _e663 = bitcast<f32>(_e662);
    let _e668 = step_[(0u + 5u)];
    let _e669 = bitcast<f32>(_e668);
    switch _e639 {
        case 1u: {
            let _e670 = (_e645 - _e624);
            let _e671 = (_e651 - _e630);
            let _e672 = (_e657 - _e636);
            let _e675 = dot(vec3<f32>(_e670, _e671, _e672), vec3<f32>(_e670, _e671, _e672));
            if !((_e675 <= 0.00000001f)) {
                let _e689 = ((_e663 * (1f / ((_e675 / (_e669 * _e669)) + 1f))) * (1f / sqrt(_e675)));
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (_e672 * _e689);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (_e671 * _e689);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (_e670 * _e689);
            } else {
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        }
        case 2u: {
            let _e706 = step_[(0u + 7u)];
            let _e707 = bitcast<f32>(_e706);
            let _e712 = step_[(0u + 6u)];
            let _e713 = bitcast<f32>(_e712);
            let _e714 = (_e624 - _e645);
            let _e715 = (_e630 - _e651);
            let _e716 = (_e636 - _e657);
            let _e735 = (_e663 * (1f / ((_e713 * (_e713 * dot(vec3<f32>(_e714, _e715, _e716), vec3<f32>(_e714, _e715, _e716)))) + 1f)));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (sin((_e707 + (_e714 * _e713))) * _e735);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (sin((_e707 + (_e716 * _e713))) * _e735);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (sin((_e707 + (_e715 * _e713))) * _e735);
        }
        default: {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    }
    let _e749 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_10_u002e_0_;
    let _e751 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_7_u002e_0_;
    let _e753 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_field_u002e_sroa_u002e_0_u002e_0_;
    let _e758 = step_[(0u + 9u)];
    let _e764 = step_[(0u + 10u)];
    let _e770 = step_[(0u + 11u)];
    let _e776 = step_[(0u + 12u)];
    let _e782 = step_[(0u + 13u)];
    let _e788 = step_[(0u + 14u)];
    let _e800 = previous[(0u + 9u)];
    let _e801 = bitcast<f32>(_e800);
    let _e806 = step_[(0u + 15u)];
    let _e807 = bitcast<f32>(_e806);
    let _e812 = step_[(0u + 8u)];
    let _e813 = bitcast<f32>(_e812);
    let _e817 = (_e801 + (_e813 * ((_e753 + (bitcast<f32>(_e758) + bitcast<f32>(_e776))) - (_e801 * _e807))));
    let _e822 = previous[(0u + 10u)];
    let _e823 = bitcast<f32>(_e822);
    let _e827 = (_e823 + (_e813 * ((_e751 + (bitcast<f32>(_e764) + bitcast<f32>(_e782))) - (_e807 * _e823))));
    let _e832 = previous[(0u + 11u)];
    let _e833 = bitcast<f32>(_e832);
    let _e837 = (_e833 + (_e813 * ((_e749 + (bitcast<f32>(_e770) + bitcast<f32>(_e788))) - (_e807 * _e833))));
    let _e841 = (_e624 + (_e813 * _e817));
    let _e842 = (_e630 + (_e813 * _e827));
    let _e843 = (_e636 + (_e813 * _e837));
    let _e848 = previous[(0u + 12u)];
    let _e850 = (_e813 + bitcast<f32>(_e848));
    let _e855 = previous[(0u + 13u)];
    let _e861 = previous[(0u + 14u)];
    let _e867 = previous[(0u + 15u)];
    let _e873 = previous[(0u + 16u)];
    let _e879 = previous[(0u + 17u)];
    let _e885 = previous[(0u + 18u)];
    let _e891 = previous[(0u + 19u)];
    let _e897 = previous[(0u + 20u)];
    let _e903 = previous[(0u + 21u)];
    let _e909 = previous[(0u + 22u)];
    let _e915 = previous[(0u + 23u)];
    let _e921 = previous[(0u + 24u)];
    let _e926 = step_[(0u + 16u)];
    let _e932 = step_[(0u + 17u)];
    let _e938 = step_[(0u + 18u)];
    let _e944 = step_[(0u + 19u)];
    let _e950 = step_[(0u + 20u)];
    let _e956 = step_[(0u + 21u)];
    let _e968 = previous[(0u + 26u)];
    let _e974 = previous[(0u + 27u)];
    let _e980 = previous[(0u + 28u)];
    let _e986 = previous[(0u + 29u)];
    let _e987 = bitcast<f32>(_e986);
    let _e997 = previous[(0u + 2u)];
    let _e998 = bitcast<f32>(_e997);
    if !((_e998 <= 1f)) {
        let _e1006 = previous[(0u + 1u)];
        let _e1007 = bitcast<f32>(_e1006);
        let _e1012 = previous[(0u + 3u)];
        let _e1013 = bitcast<f32>(_e1012);
        let _e1015 = (_e921 ^ 1603805692u);
        let _e1020 = (((_e1015 >> 16u) ^ _e1015) * 2146121005u);
        let _e1025 = (((_e1020 >> 15u) ^ _e1020) * 2221713035u);
        let _e1035 = ((f32(((_e1025 >> 24u) ^ (_e1025 >> 8u))) * 0.000000059604645f) + (_e850 * _e1007));
        if (_e1013 == 1f) {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_48_u002e_sroa_u002e_0_u002e_0_ = min(floor(_e1035), (_e998 + -1f));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_48_u002e_sroa_u002e_5_u002e_0_ = _e1007;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_48_u002e_sroa_u002e_7_u002e_0_ = _e1013;
        } else {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_48_u002e_sroa_u002e_0_u002e_0_ = min(floor((_e998 * fract((_e1035 / _e998)))), (_e998 + -1f));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_48_u002e_sroa_u002e_5_u002e_0_ = _e1007;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_48_u002e_sroa_u002e_7_u002e_0_ = _e1013;
        }
    } else {
        let _e1057 = previous[0u];
        let _e1063 = previous[(0u + 1u)];
        let _e1069 = previous[(0u + 3u)];
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_48_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1057);
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_48_u002e_sroa_u002e_5_u002e_0_ = bitcast<f32>(_e1063);
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_48_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e1069);
    }
    let _e1075 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_48_u002e_sroa_u002e_0_u002e_0_;
    let _e1077 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_48_u002e_sroa_u002e_5_u002e_0_;
    let _e1079 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_170_u002e_48_u002e_sroa_u002e_7_u002e_0_;
    let _e1084 = previous[(0u + 5u)];
    let _e1090 = previous[(0u + 4u)];
    next[(0u + 6u)] = bitcast<u32>(_e841);
    next[(0u + 7u)] = bitcast<u32>(_e842);
    next[(0u + 8u)] = bitcast<u32>(_e843);
    next[(0u + 9u)] = bitcast<u32>(_e817);
    next[(0u + 10u)] = bitcast<u32>(_e827);
    next[(0u + 11u)] = bitcast<u32>(_e837);
    next[(0u + 12u)] = bitcast<u32>(_e850);
    next[(0u + 13u)] = bitcast<u32>(bitcast<f32>(_e855));
    next[(0u + 14u)] = bitcast<u32>(bitcast<f32>(_e861));
    next[(0u + 15u)] = bitcast<u32>(bitcast<f32>(_e867));
    next[(0u + 16u)] = bitcast<u32>(bitcast<f32>(_e873));
    next[(0u + 17u)] = bitcast<u32>(bitcast<f32>(_e879));
    next[(0u + 18u)] = bitcast<u32>(bitcast<f32>(_e885));
    next[(0u + 19u)] = bitcast<u32>(bitcast<f32>(_e891));
    next[(0u + 20u)] = bitcast<u32>(bitcast<f32>(_e897));
    next[(0u + 21u)] = bitcast<u32>(bitcast<f32>(_e903));
    next[(0u + 22u)] = bitcast<u32>(bitcast<f32>(_e909));
    next[(0u + 23u)] = bitcast<u32>(bitcast<f32>(_e915));
    next[(0u + 24u)] = _e921;
    next[(0u + 25u)] = bitcast<u32>(-(dot(vec3<f32>((_e841 - bitcast<f32>(_e926)), (_e842 - bitcast<f32>(_e932)), (_e843 - bitcast<f32>(_e938))), vec3<f32>(bitcast<f32>(_e944), bitcast<f32>(_e950), bitcast<f32>(_e956)))));
    next[(0u + 26u)] = bitcast<u32>(bitcast<f32>(_e968));
    next[(0u + 27u)] = bitcast<u32>(bitcast<f32>(_e974));
    next[(0u + 28u)] = bitcast<u32>((fract(((bitcast<f32>(_e980) + (_e813 * _e987)) / 6.2831855f)) * 6.2831855f));
    next[(0u + 29u)] = bitcast<u32>(_e987);
    next[0u] = bitcast<u32>(_e1075);
    next[(0u + 1u)] = bitcast<u32>(_e1077);
    next[(0u + 2u)] = bitcast<u32>(_e998);
    next[(0u + 3u)] = bitcast<u32>(_e1079);
    next[(0u + 4u)] = bitcast<u32>(bitcast<f32>(_e1090));
    next[(0u + 5u)] = bitcast<u32>(bitcast<f32>(_e1084));
    let _e1245 = uniform_struct_0_0_.f23_.x;
    let _e1249 = uniform_struct_0_0_.f23_.y;
    let _e1253 = uniform_struct_0_0_.f23_.z;
    if (_e1245 == 0f) {
        let _e1264 = next[(0u + 1u)];
        let _e1270 = next[(0u + 2u)];
        let _e1276 = next[(0u + 3u)];
        let _e1282 = next[(0u + 4u)];
        let _e1288 = next[(0u + 5u)];
        let _e1294 = next[(0u + 6u)];
        let _e1300 = next[(0u + 7u)];
        let _e1306 = next[(0u + 8u)];
        let _e1312 = next[(0u + 9u)];
        let _e1318 = next[(0u + 10u)];
        let _e1324 = next[(0u + 11u)];
        let _e1330 = next[(0u + 12u)];
        let _e1336 = next[(0u + 13u)];
        let _e1342 = next[(0u + 14u)];
        let _e1348 = next[(0u + 15u)];
        let _e1354 = next[(0u + 16u)];
        let _e1360 = next[(0u + 17u)];
        let _e1366 = next[(0u + 18u)];
        let _e1372 = next[(0u + 19u)];
        let _e1378 = next[(0u + 20u)];
        let _e1384 = next[(0u + 21u)];
        let _e1390 = next[(0u + 22u)];
        let _e1396 = next[(0u + 23u)];
        let _e1402 = next[(0u + 24u)];
        let _e1408 = next[(0u + 25u)];
        let _e1414 = next[(0u + 26u)];
        let _e1420 = next[(0u + 27u)];
        let _e1426 = next[(0u + 28u)];
        let _e1432 = next[(0u + 29u)];
        collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e1432);
        collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e1426);
        collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e1420);
        collided_u002e_sroa_u002e_61_u002e_1_ = bitcast<f32>(_e1414);
        collided_u002e_sroa_u002e_59_u002e_1_ = bitcast<f32>(_e1408);
        _0_ = bitcast<f32>(_e1402);
        collided_u002e_sroa_u002e_53_u002e_1_ = bitcast<f32>(_e1396);
        collided_u002e_sroa_u002e_50_u002e_1_ = bitcast<f32>(_e1390);
        collided_u002e_sroa_u002e_47_u002e_1_ = bitcast<f32>(_e1384);
        collided_u002e_sroa_u002e_44_u002e_1_ = bitcast<f32>(_e1378);
        collided_u002e_sroa_u002e_41_u002e_1_ = bitcast<f32>(_e1372);
        collided_u002e_sroa_u002e_38_u002e_1_ = bitcast<f32>(_e1366);
        collided_u002e_sroa_u002e_35_u002e_1_ = bitcast<f32>(_e1360);
        collided_u002e_sroa_u002e_32_u002e_1_ = bitcast<f32>(_e1354);
        collided_u002e_sroa_u002e_28_u002e_1_ = bitcast<f32>(_e1348);
        collided_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e1342);
        collided_u002e_sroa_u002e_20_u002e_1_ = bitcast<f32>(_e1336);
        collided_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e1330);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e1264);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e1270);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_1_ = bitcast<f32>(_e1276);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e1282);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_1_ = bitcast<f32>(_e1288);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_1_ = bitcast<f32>(_e1294);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e1300);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e1306);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_1_ = bitcast<f32>(_e1312);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_29_u002e_1_ = bitcast<f32>(_e1318);
        collided_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_1_ = bitcast<f32>(_e1324);
    } else {
        let _e1467 = next[(0u + 6u)];
        let _e1468 = bitcast<f32>(_e1467);
        let _e1473 = next[(0u + 7u)];
        let _e1474 = bitcast<f32>(_e1473);
        let _e1479 = next[(0u + 8u)];
        let _e1480 = bitcast<f32>(_e1479);
        let _e1484 = uniform_struct_0_0_.f11_.x;
        let _e1489 = uniform_struct_0_0_.f12_.x;
        let _e1495 = uniform_struct_0_0_.f13_.x;
        let _e1501 = uniform_struct_0_0_.f14_.x;
        let _e1506 = uniform_struct_0_0_.f11_.y;
        let _e1511 = uniform_struct_0_0_.f12_.y;
        let _e1517 = uniform_struct_0_0_.f13_.y;
        let _e1523 = uniform_struct_0_0_.f14_.y;
        let _e1528 = uniform_struct_0_0_.f11_.w;
        let _e1533 = uniform_struct_0_0_.f12_.w;
        let _e1539 = uniform_struct_0_0_.f13_.w;
        let _e1545 = uniform_struct_0_0_.f14_.w;
        let _e1546 = (_e1545 + (((_e1468 * _e1528) + (_e1474 * _e1533)) + (_e1480 * _e1539)));
        let _e1552 = select(0f, (1f / _e1546), (_e1546 > 0.000001f));
        let _e1553 = ((_e1501 + (((_e1468 * _e1484) + (_e1474 * _e1489)) + (_e1480 * _e1495))) * _e1552);
        let _e1554 = ((_e1523 + (((_e1468 * _e1506) + (_e1474 * _e1511)) + (_e1480 * _e1517))) * _e1552);
        let _e1556 = textureDimensions(tex_0_6_);
        let _e1563 = f32(_e1556.x);
        let _e1564 = (((_e1553 * 0.5f) + 0.5f) * _e1563);
        if ((_e1556.x != 0u) & !((_e1564 <= 0f))) {
            if (_e1564 < _e1563) {
                _0_u002e_sroa_u002e_0_u002e_0_3 = u32(_e1564);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_3 = (_e1556.x + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_3 = 0u;
        }
        let _e1580 = _0_u002e_sroa_u002e_0_u002e_0_3;
        let _e1585 = f32(_e1556.y);
        let _e1586 = ((0.5f - (_e1554 * 0.5f)) * _e1585);
        if ((_e1556.y != 0u) & !((_e1586 <= 0f))) {
            if (_e1586 < _e1585) {
                _0_u002e_sroa_u002e_0_u002e_0_5 = u32(_e1586);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_5 = (_e1556.y + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_5 = 0u;
        }
        let _e1602 = _0_u002e_sroa_u002e_0_u002e_0_5;
        if (_e1552 == 0f) {
            _0_u002e_sroa_u002e_0_u002e_0_1 = -1f;
        } else {
            let _e1612 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e1580), bitcast<i32>(_e1602)), 0u);
            if !((_e1612 >= 1f)) {
                let _e1619 = uniform_struct_0_0_.f15_.w;
                let _e1624 = uniform_struct_0_0_.f16_.w;
                let _e1630 = uniform_struct_0_0_.f17_.w;
                let _e1636 = uniform_struct_0_0_.f18_.w;
                let _e1637 = (_e1636 + (((_e1553 * _e1619) + (_e1554 * _e1624)) + (_e1612 * _e1630)));
                let _e1641 = select(0.000001f, _e1637, (_e1637 > 0.000001f));
                let _e1645 = uniform_struct_0_0_.f15_.x;
                let _e1650 = uniform_struct_0_0_.f16_.x;
                let _e1656 = uniform_struct_0_0_.f17_.x;
                let _e1662 = uniform_struct_0_0_.f18_.x;
                let _e1668 = uniform_struct_0_0_.f15_.y;
                let _e1673 = uniform_struct_0_0_.f16_.y;
                let _e1679 = uniform_struct_0_0_.f17_.y;
                let _e1685 = uniform_struct_0_0_.f18_.y;
                let _e1691 = uniform_struct_0_0_.f15_.z;
                let _e1696 = uniform_struct_0_0_.f16_.z;
                let _e1702 = uniform_struct_0_0_.f17_.z;
                let _e1708 = uniform_struct_0_0_.f18_.z;
                let _e1714 = uniform_struct_0_0_.f19_.x;
                let _e1718 = uniform_struct_0_0_.f19_.y;
                let _e1722 = uniform_struct_0_0_.f19_.z;
                let _e1726 = uniform_struct_0_0_.f19_.w;
                let _e1730 = uniform_struct_0_0_.f20_.x;
                let _e1734 = uniform_struct_0_0_.f20_.y;
                _0_u002e_sroa_u002e_0_u002e_0_1 = dot(vec3<f32>((((_e1662 + (((_e1553 * _e1645) + (_e1554 * _e1650)) + (_e1612 * _e1656))) / _e1641) - _e1714), (((_e1685 + (((_e1553 * _e1668) + (_e1554 * _e1673)) + (_e1612 * _e1679))) / _e1641) - _e1718), (((_e1708 + (((_e1553 * _e1691) + (_e1554 * _e1696)) + (_e1612 * _e1702))) / _e1641) - _e1722)), vec3<f32>(_e1726, _e1730, _e1734));
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_1 = -1f;
            }
        }
        let _e1753 = _0_u002e_sroa_u002e_0_u002e_0_1;
        if !((_e1753 <= 0f)) {
            let _e1760 = uniform_struct_0_0_.f19_.x;
            let _e1764 = uniform_struct_0_0_.f19_.y;
            let _e1768 = uniform_struct_0_0_.f19_.z;
            let _e1772 = uniform_struct_0_0_.f19_.w;
            let _e1776 = uniform_struct_0_0_.f20_.x;
            let _e1780 = uniform_struct_0_0_.f20_.y;
            let _e1792 = uniform_struct_0_0_.f19_.x;
            let _e1796 = uniform_struct_0_0_.f19_.y;
            let _e1800 = uniform_struct_0_0_.f19_.z;
            let _e1804 = uniform_struct_0_0_.f19_.w;
            let _e1808 = uniform_struct_0_0_.f20_.x;
            let _e1812 = uniform_struct_0_0_.f20_.y;
            let _e1826 = dot(vec3<f32>((_e1468 - _e1792), (_e1474 - _e1796), (_e1480 - _e1800)), vec3<f32>(_e1804, _e1808, _e1812));
            if !((_e1826 <= _e1753)) {
                if (_e1245 == 1f) {
                    let _e1835 = next[(0u + 9u)];
                    let _e1841 = next[(0u + 10u)];
                    let _e1847 = next[(0u + 11u)];
                    let _e1853 = next[(0u + 12u)];
                    let _e1854 = bitcast<f32>(_e1853);
                    let _e1859 = next[(0u + 25u)];
                    let _e1865 = next[(0u + 14u)];
                    let _e1871 = next[(0u + 15u)];
                    let _e1877 = next[(0u + 16u)];
                    let _e1883 = next[(0u + 17u)];
                    let _e1889 = next[(0u + 18u)];
                    let _e1895 = next[(0u + 19u)];
                    let _e1901 = next[(0u + 20u)];
                    let _e1907 = next[(0u + 21u)];
                    let _e1913 = next[(0u + 22u)];
                    let _e1919 = next[(0u + 23u)];
                    let _e1925 = next[(0u + 24u)];
                    let _e1931 = next[(0u + 26u)];
                    let _e1937 = next[(0u + 27u)];
                    let _e1943 = next[(0u + 28u)];
                    let _e1949 = next[(0u + 29u)];
                    let _e1955 = next[(0u + 1u)];
                    let _e1961 = next[(0u + 2u)];
                    let _e1967 = next[(0u + 3u)];
                    let _e1973 = next[(0u + 4u)];
                    let _e1979 = next[(0u + 5u)];
                    collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e1949);
                    collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e1943);
                    collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e1937);
                    collided_u002e_sroa_u002e_61_u002e_1_ = bitcast<f32>(_e1931);
                    collided_u002e_sroa_u002e_59_u002e_1_ = bitcast<f32>(_e1859);
                    _0_ = bitcast<f32>(_e1925);
                    collided_u002e_sroa_u002e_53_u002e_1_ = bitcast<f32>(_e1919);
                    collided_u002e_sroa_u002e_50_u002e_1_ = bitcast<f32>(_e1913);
                    collided_u002e_sroa_u002e_47_u002e_1_ = bitcast<f32>(_e1907);
                    collided_u002e_sroa_u002e_44_u002e_1_ = bitcast<f32>(_e1901);
                    collided_u002e_sroa_u002e_41_u002e_1_ = bitcast<f32>(_e1895);
                    collided_u002e_sroa_u002e_38_u002e_1_ = bitcast<f32>(_e1889);
                    collided_u002e_sroa_u002e_35_u002e_1_ = bitcast<f32>(_e1883);
                    collided_u002e_sroa_u002e_32_u002e_1_ = bitcast<f32>(_e1877);
                    collided_u002e_sroa_u002e_28_u002e_1_ = bitcast<f32>(_e1871);
                    collided_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e1865);
                    collided_u002e_sroa_u002e_20_u002e_1_ = _e1854;
                    collided_u002e_sroa_u002e_15_u002e_1_ = _e1854;
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e1955);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e1961);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_1_ = bitcast<f32>(_e1967);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e1973);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_1_ = bitcast<f32>(_e1979);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_1_ = _e1468;
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_1_ = _e1474;
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_1_ = _e1480;
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_1_ = bitcast<f32>(_e1835);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_29_u002e_1_ = bitcast<f32>(_e1841);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_1_ = bitcast<f32>(_e1847);
                } else {
                    let _e2025 = uniform_struct_0_0_.f19_.w;
                    let _e2029 = uniform_struct_0_0_.f20_.x;
                    let _e2033 = uniform_struct_0_0_.f20_.y;
                    let _e2045 = uniform_struct_0_0_.f11_.x;
                    let _e2050 = uniform_struct_0_0_.f12_.x;
                    let _e2056 = uniform_struct_0_0_.f13_.x;
                    let _e2062 = uniform_struct_0_0_.f14_.x;
                    let _e2067 = uniform_struct_0_0_.f11_.y;
                    let _e2072 = uniform_struct_0_0_.f12_.y;
                    let _e2078 = uniform_struct_0_0_.f13_.y;
                    let _e2084 = uniform_struct_0_0_.f14_.y;
                    let _e2089 = uniform_struct_0_0_.f11_.w;
                    let _e2094 = uniform_struct_0_0_.f12_.w;
                    let _e2100 = uniform_struct_0_0_.f13_.w;
                    let _e2106 = uniform_struct_0_0_.f14_.w;
                    let _e2107 = (_e2106 + (((_e1468 * _e2089) + (_e1474 * _e2094)) + (_e1480 * _e2100)));
                    let _e2113 = select(0f, (1f / _e2107), (_e2107 > 0.000001f));
                    let _e2117 = textureDimensions(tex_0_6_);
                    let _e2124 = f32(_e2117.x);
                    let _e2125 = (((((_e2062 + (((_e1468 * _e2045) + (_e1474 * _e2050)) + (_e1480 * _e2056))) * _e2113) * 0.5f) + 0.5f) * _e2124);
                    if ((_e2117.x != 0u) & !((_e2125 <= 0f))) {
                        if (_e2125 < _e2124) {
                            _0_u002e_sroa_u002e_0_u002e_0_2 = u32(_e2125);
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_2 = (_e2117.x + 4294967295u);
                        }
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                    }
                    let _e2141 = _0_u002e_sroa_u002e_0_u002e_0_2;
                    let _e2146 = f32(_e2117.y);
                    let _e2147 = ((0.5f - (((_e2084 + (((_e1468 * _e2067) + (_e1474 * _e2072)) + (_e1480 * _e2078))) * _e2113) * 0.5f)) * _e2146);
                    if ((_e2117.y != 0u) & !((_e2147 <= 0f))) {
                        if (_e2147 < _e2146) {
                            _0_u002e_sroa_u002e_0_u002e_0_4 = u32(_e2147);
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_4 = (_e2117.y + 4294967295u);
                        }
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_4 = 0u;
                    }
                    let _e2163 = _0_u002e_sroa_u002e_0_u002e_0_4;
                    if (_e2113 == 0f) {
                        recovered_u002e_sroa_u002e_0_u002e_1_ = _e2025;
                        recovered_u002e_sroa_u002e_9_u002e_1_ = _e2029;
                        recovered_u002e_sroa_u002e_11_u002e_1_ = _e2033;
                    } else {
                        let _e2170 = textureDimensions(tex_0_6_);
                        let _e2177 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2141), bitcast<i32>(_e2163)), 0u);
                        if !((_e2177 >= 1f)) {
                            let _e2181 = f32(_e2141);
                            let _e2186 = u32(max((_e2181 + -1f), 0f));
                            let _e2193 = u32(min((_e2181 + 1f), (f32(_e2170.x) + -1f)));
                            let _e2194 = f32(_e2163);
                            let _e2199 = u32(max((_e2194 + -1f), 0f));
                            let _e2206 = u32(min((_e2194 + 1f), (f32(_e2170.y) + -1f)));
                            let _e2212 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2186), bitcast<i32>(_e2163)), 0u);
                            let _e2217 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2193), bitcast<i32>(_e2163)), 0u);
                            let _e2224 = !((_e2212 < 1f));
                            if (_e2224 | !((_e2217 < 1f))) {
                                low_raw_u002e_sroa_u002e_0_u002e_1_1 = select(_e2212, _e2217, _e2224);
                                low_u002e_sroa_u002e_0_u002e_2_1 = select(_e2186, _e2193, _e2224);
                            } else {
                                let _e2233 = (abs((_e2212 - _e2177)) < abs((_e2217 - _e2177)));
                                let _e2234 = select(_e2193, _e2186, _e2233);
                                if _e2233 {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e2212;
                                    low_u002e_sroa_u002e_0_u002e_2_1 = _e2234;
                                } else {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e2217;
                                    low_u002e_sroa_u002e_0_u002e_2_1 = _e2234;
                                }
                            }
                            let _e2240 = low_raw_u002e_sroa_u002e_0_u002e_1_1;
                            let _e2242 = low_u002e_sroa_u002e_0_u002e_2_1;
                            let _e2247 = select(0f, 1f, (_e2240 < 1f));
                            let _e2253 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2141), bitcast<i32>(_e2199)), 0u);
                            let _e2258 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2141), bitcast<i32>(_e2206)), 0u);
                            let _e2265 = !((_e2253 < 1f));
                            if (_e2265 | !((_e2258 < 1f))) {
                                low_raw_u002e_sroa_u002e_0_u002e_1_ = select(_e2253, _e2258, _e2265);
                                low_u002e_sroa_u002e_0_u002e_2_ = select(_e2199, _e2206, _e2265);
                            } else {
                                let _e2274 = (abs((_e2253 - _e2177)) < abs((_e2258 - _e2177)));
                                let _e2275 = select(_e2206, _e2199, _e2274);
                                if _e2274 {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_ = _e2253;
                                    low_u002e_sroa_u002e_0_u002e_2_ = _e2275;
                                } else {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_ = _e2258;
                                    low_u002e_sroa_u002e_0_u002e_2_ = _e2275;
                                }
                            }
                            let _e2281 = low_raw_u002e_sroa_u002e_0_u002e_1_;
                            let _e2283 = low_u002e_sroa_u002e_0_u002e_2_;
                            let _e2288 = select(0f, 1f, (_e2281 < 1f));
                            let _e2290 = textureDimensions(tex_0_6_);
                            let _e2298 = (_e2181 + 0.5f);
                            let _e2303 = (((_e2298 / f32(bitcast<i32>(_e2290.x))) * 2f) + -1f);
                            let _e2305 = (_e2194 + 0.5f);
                            let _e2310 = (1f - ((_e2305 / f32(bitcast<i32>(_e2290.y))) * 2f));
                            let _e2314 = uniform_struct_0_0_.f15_.w;
                            let _e2319 = uniform_struct_0_0_.f16_.w;
                            let _e2325 = uniform_struct_0_0_.f17_.w;
                            let _e2331 = uniform_struct_0_0_.f18_.w;
                            let _e2332 = (_e2331 + ((_e2177 * _e2325) + ((_e2314 * _e2303) + (_e2319 * _e2310))));
                            let _e2336 = select(0.000001f, _e2332, (_e2332 > 0.000001f));
                            let _e2340 = uniform_struct_0_0_.f15_.x;
                            let _e2345 = uniform_struct_0_0_.f16_.x;
                            let _e2351 = uniform_struct_0_0_.f17_.x;
                            let _e2357 = uniform_struct_0_0_.f18_.x;
                            let _e2359 = ((_e2357 + (((_e2303 * _e2340) + (_e2310 * _e2345)) + (_e2177 * _e2351))) / _e2336);
                            let _e2363 = uniform_struct_0_0_.f15_.y;
                            let _e2368 = uniform_struct_0_0_.f16_.y;
                            let _e2374 = uniform_struct_0_0_.f17_.y;
                            let _e2380 = uniform_struct_0_0_.f18_.y;
                            let _e2382 = ((_e2380 + (((_e2303 * _e2363) + (_e2310 * _e2368)) + (_e2177 * _e2374))) / _e2336);
                            let _e2386 = uniform_struct_0_0_.f15_.z;
                            let _e2391 = uniform_struct_0_0_.f16_.z;
                            let _e2397 = uniform_struct_0_0_.f17_.z;
                            let _e2403 = uniform_struct_0_0_.f18_.z;
                            let _e2405 = ((_e2403 + (((_e2303 * _e2386) + (_e2310 * _e2391)) + (_e2177 * _e2397))) / _e2336);
                            let _e2419 = ((((f32(_e2242) + 0.5f) / f32(bitcast<i32>(_e2290.x))) * 2f) + -1f);
                            let _e2424 = (1f - ((_e2305 / f32(bitcast<i32>(_e2290.y))) * 2f));
                            let _e2428 = uniform_struct_0_0_.f15_.w;
                            let _e2433 = uniform_struct_0_0_.f16_.w;
                            let _e2439 = uniform_struct_0_0_.f17_.w;
                            let _e2445 = uniform_struct_0_0_.f18_.w;
                            let _e2446 = (_e2445 + ((_e2240 * _e2439) + ((_e2428 * _e2419) + (_e2433 * _e2424))));
                            let _e2450 = select(0.000001f, _e2446, (_e2446 > 0.000001f));
                            let _e2454 = uniform_struct_0_0_.f15_.x;
                            let _e2459 = uniform_struct_0_0_.f16_.x;
                            let _e2465 = uniform_struct_0_0_.f17_.x;
                            let _e2471 = uniform_struct_0_0_.f18_.x;
                            let _e2477 = uniform_struct_0_0_.f15_.y;
                            let _e2482 = uniform_struct_0_0_.f16_.y;
                            let _e2488 = uniform_struct_0_0_.f17_.y;
                            let _e2494 = uniform_struct_0_0_.f18_.y;
                            let _e2500 = uniform_struct_0_0_.f15_.z;
                            let _e2505 = uniform_struct_0_0_.f16_.z;
                            let _e2511 = uniform_struct_0_0_.f17_.z;
                            let _e2517 = uniform_struct_0_0_.f18_.z;
                            let _e2530 = (((_e2298 / f32(bitcast<i32>(_e2290.x))) * 2f) + -1f);
                            let _e2538 = (1f - (((f32(_e2283) + 0.5f) / f32(bitcast<i32>(_e2290.y))) * 2f));
                            let _e2542 = uniform_struct_0_0_.f15_.w;
                            let _e2547 = uniform_struct_0_0_.f16_.w;
                            let _e2553 = uniform_struct_0_0_.f17_.w;
                            let _e2559 = uniform_struct_0_0_.f18_.w;
                            let _e2560 = (_e2559 + ((_e2281 * _e2553) + ((_e2542 * _e2530) + (_e2547 * _e2538))));
                            let _e2564 = select(0.000001f, _e2560, (_e2560 > 0.000001f));
                            let _e2568 = uniform_struct_0_0_.f15_.x;
                            let _e2573 = uniform_struct_0_0_.f16_.x;
                            let _e2579 = uniform_struct_0_0_.f17_.x;
                            let _e2585 = uniform_struct_0_0_.f18_.x;
                            let _e2591 = uniform_struct_0_0_.f15_.y;
                            let _e2596 = uniform_struct_0_0_.f16_.y;
                            let _e2602 = uniform_struct_0_0_.f17_.y;
                            let _e2608 = uniform_struct_0_0_.f18_.y;
                            let _e2614 = uniform_struct_0_0_.f15_.z;
                            let _e2619 = uniform_struct_0_0_.f16_.z;
                            let _e2625 = uniform_struct_0_0_.f17_.z;
                            let _e2631 = uniform_struct_0_0_.f18_.z;
                            let _e2637 = (_e2247 * (((_e2471 + (((_e2419 * _e2454) + (_e2424 * _e2459)) + (_e2240 * _e2465))) / _e2450) - _e2359));
                            let _e2638 = (_e2247 * (((_e2494 + (((_e2419 * _e2477) + (_e2424 * _e2482)) + (_e2240 * _e2488))) / _e2450) - _e2382));
                            let _e2639 = (_e2247 * (((_e2517 + (((_e2419 * _e2500) + (_e2424 * _e2505)) + (_e2240 * _e2511))) / _e2450) - _e2405));
                            let _e2643 = (_e2288 * (((_e2585 + (((_e2530 * _e2568) + (_e2538 * _e2573)) + (_e2281 * _e2579))) / _e2564) - _e2359));
                            let _e2644 = (_e2288 * (((_e2608 + (((_e2530 * _e2591) + (_e2538 * _e2596)) + (_e2281 * _e2602))) / _e2564) - _e2382));
                            let _e2645 = (_e2288 * (((_e2631 + (((_e2530 * _e2614) + (_e2538 * _e2619)) + (_e2281 * _e2625))) / _e2564) - _e2405));
                            let _e2662 = (((cross(vec3<f32>(_e2637, _e2638, _e2639), vec3<f32>(_e2643, _e2644, _e2645)).x * cross(vec3<f32>(_e2637, _e2638, _e2639), vec3<f32>(_e2643, _e2644, _e2645)).x) + (cross(vec3<f32>(_e2637, _e2638, _e2639), vec3<f32>(_e2643, _e2644, _e2645)).y * cross(vec3<f32>(_e2637, _e2638, _e2639), vec3<f32>(_e2643, _e2644, _e2645)).y)) + (cross(vec3<f32>(_e2637, _e2638, _e2639), vec3<f32>(_e2643, _e2644, _e2645)).z * cross(vec3<f32>(_e2637, _e2638, _e2639), vec3<f32>(_e2643, _e2644, _e2645)).z));
                            if (_e2662 > 0.000000000000000000000000000001f) {
                                let _e2667 = (1f / sqrt(_e2662));
                                recovered_u002e_sroa_u002e_0_u002e_1_ = (cross(vec3<f32>(_e2637, _e2638, _e2639), vec3<f32>(_e2643, _e2644, _e2645)).x * _e2667);
                                recovered_u002e_sroa_u002e_9_u002e_1_ = (cross(vec3<f32>(_e2637, _e2638, _e2639), vec3<f32>(_e2643, _e2644, _e2645)).y * _e2667);
                                recovered_u002e_sroa_u002e_11_u002e_1_ = (cross(vec3<f32>(_e2637, _e2638, _e2639), vec3<f32>(_e2643, _e2644, _e2645)).z * _e2667);
                            } else {
                                recovered_u002e_sroa_u002e_0_u002e_1_ = _e2025;
                                recovered_u002e_sroa_u002e_9_u002e_1_ = _e2029;
                                recovered_u002e_sroa_u002e_11_u002e_1_ = _e2033;
                            }
                        } else {
                            recovered_u002e_sroa_u002e_0_u002e_1_ = _e2025;
                            recovered_u002e_sroa_u002e_9_u002e_1_ = _e2029;
                            recovered_u002e_sroa_u002e_11_u002e_1_ = _e2033;
                        }
                    }
                    let _e2681 = recovered_u002e_sroa_u002e_0_u002e_1_;
                    let _e2683 = recovered_u002e_sroa_u002e_9_u002e_1_;
                    let _e2685 = recovered_u002e_sroa_u002e_11_u002e_1_;
                    let _e2690 = (dot(vec3<f32>(_e2681, _e2683, _e2685), vec3<f32>(_e1772, _e1776, _e1780)) > 0f);
                    let _e2694 = select(_e2681, -(_e2681), _e2690);
                    let _e2695 = select(_e2683, -(_e2683), _e2690);
                    let _e2696 = select(_e2685, -(_e2685), _e2690);
                    let _e2701 = ((_e1826 - _e1753) * dot(vec3<f32>(_e1772, _e1776, _e1780), vec3<f32>(_e2694, _e2695, _e2696)));
                    let _e2706 = select(0f, -(_e2701), (_e2701 < 0f));
                    let _e2710 = select(1f, _e2706, (_e2706 < 1f));
                    let _e2714 = (_e1468 + (_e2694 * _e2710));
                    let _e2715 = (_e1474 + (_e2695 * _e2710));
                    let _e2716 = (_e1480 + (_e2696 * _e2710));
                    let _e2721 = next[(0u + 9u)];
                    let _e2722 = bitcast<f32>(_e2721);
                    let _e2727 = next[(0u + 10u)];
                    let _e2728 = bitcast<f32>(_e2727);
                    let _e2733 = next[(0u + 11u)];
                    let _e2734 = bitcast<f32>(_e2733);
                    let _e2737 = dot(vec3<f32>(_e2722, _e2728, _e2734), vec3<f32>(_e2694, _e2695, _e2696));
                    let _e2749 = (1f - _e1253);
                    let _e2753 = (_e1249 * select(0f, _e2737, (_e2737 < 0f)));
                    let _e2764 = next[(0u + 13u)];
                    let _e2777 = next[(0u + 12u)];
                    let _e2783 = next[(0u + 14u)];
                    let _e2789 = next[(0u + 15u)];
                    let _e2795 = next[(0u + 16u)];
                    let _e2801 = next[(0u + 17u)];
                    let _e2807 = next[(0u + 18u)];
                    let _e2813 = next[(0u + 19u)];
                    let _e2819 = next[(0u + 20u)];
                    let _e2825 = next[(0u + 21u)];
                    let _e2831 = next[(0u + 22u)];
                    let _e2837 = next[(0u + 23u)];
                    let _e2843 = next[(0u + 24u)];
                    let _e2849 = next[(0u + 26u)];
                    let _e2855 = next[(0u + 27u)];
                    let _e2861 = next[(0u + 28u)];
                    let _e2867 = next[(0u + 29u)];
                    let _e2873 = next[(0u + 1u)];
                    let _e2879 = next[(0u + 2u)];
                    let _e2885 = next[(0u + 3u)];
                    let _e2891 = next[(0u + 4u)];
                    let _e2897 = next[(0u + 5u)];
                    collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e2867);
                    collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e2861);
                    collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e2855);
                    collided_u002e_sroa_u002e_61_u002e_1_ = bitcast<f32>(_e2849);
                    collided_u002e_sroa_u002e_59_u002e_1_ = -(dot(vec3<f32>((_e2714 - _e1760), (_e2715 - _e1764), (_e2716 - _e1768)), vec3<f32>(_e1772, _e1776, _e1780)));
                    _0_ = bitcast<f32>(_e2843);
                    collided_u002e_sroa_u002e_53_u002e_1_ = bitcast<f32>(_e2837);
                    collided_u002e_sroa_u002e_50_u002e_1_ = bitcast<f32>(_e2831);
                    collided_u002e_sroa_u002e_47_u002e_1_ = bitcast<f32>(_e2825);
                    collided_u002e_sroa_u002e_44_u002e_1_ = bitcast<f32>(_e2819);
                    collided_u002e_sroa_u002e_41_u002e_1_ = bitcast<f32>(_e2813);
                    collided_u002e_sroa_u002e_38_u002e_1_ = bitcast<f32>(_e2807);
                    collided_u002e_sroa_u002e_35_u002e_1_ = bitcast<f32>(_e2801);
                    collided_u002e_sroa_u002e_32_u002e_1_ = bitcast<f32>(_e2795);
                    collided_u002e_sroa_u002e_28_u002e_1_ = bitcast<f32>(_e2789);
                    collided_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e2783);
                    collided_u002e_sroa_u002e_20_u002e_1_ = bitcast<f32>(_e2764);
                    collided_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e2777);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e2873);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e2879);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_1_ = bitcast<f32>(_e2885);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e2891);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_1_ = bitcast<f32>(_e2897);
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_1_ = _e2714;
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_1_ = _e2715;
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_1_ = _e2716;
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_1_ = ((_e2749 * (_e2722 - (_e2694 * _e2737))) - (_e2694 * _e2753));
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_29_u002e_1_ = ((_e2749 * (_e2728 - (_e2695 * _e2737))) - (_e2695 * _e2753));
                    collided_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_1_ = ((_e2749 * (_e2734 - (_e2696 * _e2737))) - (_e2696 * _e2753));
                }
            } else {
                let _e2932 = next[(0u + 1u)];
                let _e2938 = next[(0u + 2u)];
                let _e2944 = next[(0u + 3u)];
                let _e2950 = next[(0u + 4u)];
                let _e2956 = next[(0u + 5u)];
                let _e2962 = next[(0u + 7u)];
                let _e2968 = next[(0u + 8u)];
                let _e2974 = next[(0u + 9u)];
                let _e2980 = next[(0u + 10u)];
                let _e2986 = next[(0u + 11u)];
                let _e2992 = next[(0u + 12u)];
                let _e2998 = next[(0u + 13u)];
                let _e3004 = next[(0u + 14u)];
                let _e3010 = next[(0u + 15u)];
                let _e3016 = next[(0u + 16u)];
                let _e3022 = next[(0u + 17u)];
                let _e3028 = next[(0u + 18u)];
                let _e3034 = next[(0u + 19u)];
                let _e3040 = next[(0u + 20u)];
                let _e3046 = next[(0u + 21u)];
                let _e3052 = next[(0u + 22u)];
                let _e3058 = next[(0u + 23u)];
                let _e3064 = next[(0u + 24u)];
                let _e3070 = next[(0u + 25u)];
                let _e3076 = next[(0u + 26u)];
                let _e3082 = next[(0u + 27u)];
                let _e3088 = next[(0u + 28u)];
                let _e3094 = next[(0u + 29u)];
                collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e3094);
                collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e3088);
                collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e3082);
                collided_u002e_sroa_u002e_61_u002e_1_ = bitcast<f32>(_e3076);
                collided_u002e_sroa_u002e_59_u002e_1_ = bitcast<f32>(_e3070);
                _0_ = bitcast<f32>(_e3064);
                collided_u002e_sroa_u002e_53_u002e_1_ = bitcast<f32>(_e3058);
                collided_u002e_sroa_u002e_50_u002e_1_ = bitcast<f32>(_e3052);
                collided_u002e_sroa_u002e_47_u002e_1_ = bitcast<f32>(_e3046);
                collided_u002e_sroa_u002e_44_u002e_1_ = bitcast<f32>(_e3040);
                collided_u002e_sroa_u002e_41_u002e_1_ = bitcast<f32>(_e3034);
                collided_u002e_sroa_u002e_38_u002e_1_ = bitcast<f32>(_e3028);
                collided_u002e_sroa_u002e_35_u002e_1_ = bitcast<f32>(_e3022);
                collided_u002e_sroa_u002e_32_u002e_1_ = bitcast<f32>(_e3016);
                collided_u002e_sroa_u002e_28_u002e_1_ = bitcast<f32>(_e3010);
                collided_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e3004);
                collided_u002e_sroa_u002e_20_u002e_1_ = bitcast<f32>(_e2998);
                collided_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e2992);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e2932);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e2938);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_1_ = bitcast<f32>(_e2944);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e2950);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_1_ = bitcast<f32>(_e2956);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_1_ = _e1468;
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e2962);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e2968);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_1_ = bitcast<f32>(_e2974);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_29_u002e_1_ = bitcast<f32>(_e2980);
                collided_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_1_ = bitcast<f32>(_e2986);
            }
        } else {
            let _e3129 = next[(0u + 1u)];
            let _e3135 = next[(0u + 2u)];
            let _e3141 = next[(0u + 3u)];
            let _e3147 = next[(0u + 4u)];
            let _e3153 = next[(0u + 5u)];
            let _e3159 = next[(0u + 7u)];
            let _e3165 = next[(0u + 8u)];
            let _e3171 = next[(0u + 9u)];
            let _e3177 = next[(0u + 10u)];
            let _e3183 = next[(0u + 11u)];
            let _e3189 = next[(0u + 12u)];
            let _e3195 = next[(0u + 13u)];
            let _e3201 = next[(0u + 14u)];
            let _e3207 = next[(0u + 15u)];
            let _e3213 = next[(0u + 16u)];
            let _e3219 = next[(0u + 17u)];
            let _e3225 = next[(0u + 18u)];
            let _e3231 = next[(0u + 19u)];
            let _e3237 = next[(0u + 20u)];
            let _e3243 = next[(0u + 21u)];
            let _e3249 = next[(0u + 22u)];
            let _e3255 = next[(0u + 23u)];
            let _e3261 = next[(0u + 24u)];
            let _e3267 = next[(0u + 25u)];
            let _e3273 = next[(0u + 26u)];
            let _e3279 = next[(0u + 27u)];
            let _e3285 = next[(0u + 28u)];
            let _e3291 = next[(0u + 29u)];
            collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e3291);
            collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e3285);
            collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e3279);
            collided_u002e_sroa_u002e_61_u002e_1_ = bitcast<f32>(_e3273);
            collided_u002e_sroa_u002e_59_u002e_1_ = bitcast<f32>(_e3267);
            _0_ = bitcast<f32>(_e3261);
            collided_u002e_sroa_u002e_53_u002e_1_ = bitcast<f32>(_e3255);
            collided_u002e_sroa_u002e_50_u002e_1_ = bitcast<f32>(_e3249);
            collided_u002e_sroa_u002e_47_u002e_1_ = bitcast<f32>(_e3243);
            collided_u002e_sroa_u002e_44_u002e_1_ = bitcast<f32>(_e3237);
            collided_u002e_sroa_u002e_41_u002e_1_ = bitcast<f32>(_e3231);
            collided_u002e_sroa_u002e_38_u002e_1_ = bitcast<f32>(_e3225);
            collided_u002e_sroa_u002e_35_u002e_1_ = bitcast<f32>(_e3219);
            collided_u002e_sroa_u002e_32_u002e_1_ = bitcast<f32>(_e3213);
            collided_u002e_sroa_u002e_28_u002e_1_ = bitcast<f32>(_e3207);
            collided_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e3201);
            collided_u002e_sroa_u002e_20_u002e_1_ = bitcast<f32>(_e3195);
            collided_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e3189);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e3129);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e3135);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_1_ = bitcast<f32>(_e3141);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e3147);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_1_ = bitcast<f32>(_e3153);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_1_ = _e1468;
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e3159);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e3165);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_1_ = bitcast<f32>(_e3171);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_29_u002e_1_ = bitcast<f32>(_e3177);
            collided_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_1_ = bitcast<f32>(_e3183);
        }
    }
    let _e3323 = collided_u002e_sroa_u002e_70_u002e_1_;
    let _e3325 = collided_u002e_sroa_u002e_67_u002e_1_;
    let _e3327 = collided_u002e_sroa_u002e_64_u002e_1_;
    let _e3329 = collided_u002e_sroa_u002e_61_u002e_1_;
    let _e3331 = collided_u002e_sroa_u002e_59_u002e_1_;
    let _e3333 = _0_;
    let _e3335 = collided_u002e_sroa_u002e_53_u002e_1_;
    let _e3337 = collided_u002e_sroa_u002e_50_u002e_1_;
    let _e3339 = collided_u002e_sroa_u002e_47_u002e_1_;
    let _e3341 = collided_u002e_sroa_u002e_44_u002e_1_;
    let _e3343 = collided_u002e_sroa_u002e_41_u002e_1_;
    let _e3345 = collided_u002e_sroa_u002e_38_u002e_1_;
    let _e3347 = collided_u002e_sroa_u002e_35_u002e_1_;
    let _e3349 = collided_u002e_sroa_u002e_32_u002e_1_;
    let _e3351 = collided_u002e_sroa_u002e_28_u002e_1_;
    let _e3353 = collided_u002e_sroa_u002e_24_u002e_1_;
    let _e3355 = collided_u002e_sroa_u002e_20_u002e_1_;
    let _e3357 = collided_u002e_sroa_u002e_15_u002e_1_;
    let _e3359 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_1_;
    let _e3361 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_1_;
    let _e3363 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_1_;
    let _e3365 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_1_;
    let _e3367 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_1_;
    let _e3369 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_1_;
    let _e3371 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_1_;
    let _e3373 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_1_;
    let _e3375 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_1_;
    let _e3377 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_29_u002e_1_;
    let _e3379 = collided_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_1_;
    let _e3382 = next[0u];
    let _e3384 = u32(_e104);
    if (_e3384 == 0u) {
        bounced_u002e_sroa_u002e_22_u002e_0_ = _e3355;
        bounced_u002e_sroa_u002e_17_u002e_0_ = _e3379;
        bounced_u002e_sroa_u002e_16_u002e_0_ = _e3377;
        bounced_u002e_sroa_u002e_14_u002e_0_ = _e3375;
        bounced_u002e_sroa_u002e_13_u002e_0_ = _e3373;
        bounced_u002e_sroa_u002e_12_u002e_0_ = _e3371;
        bounced_u002e_sroa_u002e_10_u002e_0_ = _e3369;
        bounced_u002e_sroa_u002e_59_u002e_0_ = _e3331;
    } else {
        if (_e3355 > 0f) {
            _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e3357 / _e3355), 0f, 1f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e3405 = _0_u002e_sroa_u002e_0_u002e_0_;
        let _e3408 = (mix(_e3353, _e3351, _e3405) * 0.5f);
        if (_e212 == 0u) {
            position_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3369;
            position_u002e_sroa_u002e_8_u002e_0_u002e_lcssa = _e3371;
            position_u002e_sroa_u002e_11_u002e_0_u002e_lcssa = _e3373;
            velocity_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3375;
            velocity_u002e_sroa_u002e_7_u002e_0_u002e_lcssa = _e3377;
            velocity_u002e_sroa_u002e_12_u002e_0_u002e_lcssa = _e3379;
            lifetime_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3355;
        } else {
            let _e3419 = (1f - _e112);
            index_u002e_sroa_u002e_0_u002e_0_ = 0u;
            lifetime_u002e_sroa_u002e_0_u002e_0_ = _e3355;
            velocity_u002e_sroa_u002e_12_ = _e3379;
            velocity_u002e_sroa_u002e_7_ = _e3377;
            velocity_u002e_sroa_u002e_0_ = _e3375;
            position_u002e_sroa_u002e_11_ = _e3373;
            position_u002e_sroa_u002e_8_ = _e3371;
            position_u002e_sroa_u002e_0_ = _e3369;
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
                            switch _e3384 {
                                case 1u: {
                                    position_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                                    position_u002e_sroa_u002e_8_u002e_1_ = _e3442;
                                    position_u002e_sroa_u002e_11_u002e_1_ = _e3440;
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                    velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3357;
                                }
                                case 2u: {
                                    let _e3581 = min(_e3566, 1f);
                                    let _e3590 = dot(vec3<f32>(_e3438, _e3436, _e3434), vec3<f32>(_e3568, _e3570, _e3572));
                                    let _e3604 = (_e108 * select(0f, _e3590, (_e3590 < 0f)));
                                    position_u002e_sroa_u002e_0_u002e_1_ = (_e3444 + (_e3568 * _e3581));
                                    position_u002e_sroa_u002e_8_u002e_1_ = (_e3442 + (_e3581 * _e3570));
                                    position_u002e_sroa_u002e_11_u002e_1_ = (_e3440 + (_e3581 * _e3572));
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = ((_e3419 * (_e3438 - (_e3568 * _e3590))) - (_e3568 * _e3604));
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = ((_e3419 * (_e3436 - (_e3570 * _e3590))) - (_e3570 * _e3604));
                                    velocity_u002e_sroa_u002e_12_u002e_1_ = ((_e3419 * (_e3434 - (_e3572 * _e3590))) - (_e3572 * _e3604));
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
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
                        let _e3632 = (_e3444 - _e3449);
                        let _e3633 = (_e3442 - _e3454);
                        let _e3634 = (_e3440 - _e3459);
                        let _e3635 = -(_e3490);
                        let _e3636 = -(_e3495);
                        let _e3637 = -(_e3500);
                        let _e3651 = (cross(vec3<f32>(_e3635, _e3636, _e3637), vec3<f32>(_e3632, _e3633, _e3634)).x * 2f);
                        let _e3653 = (cross(vec3<f32>(_e3635, _e3636, _e3637), vec3<f32>(_e3632, _e3633, _e3634)).y * 2f);
                        let _e3655 = (cross(vec3<f32>(_e3635, _e3636, _e3637), vec3<f32>(_e3632, _e3633, _e3634)).z * 2f);
                        let _e3674 = ((_e3632 + (_e3505 * _e3651)) + cross(vec3<f32>(_e3635, _e3636, _e3637), vec3<f32>(_e3651, _e3653, _e3655)).x);
                        let _e3675 = ((_e3633 + (_e3505 * _e3653)) + cross(vec3<f32>(_e3635, _e3636, _e3637), vec3<f32>(_e3651, _e3653, _e3655)).y);
                        let _e3676 = ((_e3634 + (_e3505 * _e3655)) + cross(vec3<f32>(_e3635, _e3636, _e3637), vec3<f32>(_e3651, _e3653, _e3655)).z);
                        let _e3683 = (_e3674 - clamp(_e3674, -(_e3469), _e3469));
                        let _e3684 = (_e3675 - clamp(_e3675, -(_e3474), _e3474));
                        let _e3685 = (_e3676 - clamp(_e3676, -(_e3479), _e3479));
                        let _e3688 = dot(vec3<f32>(_e3683, _e3684, _e3685), vec3<f32>(_e3683, _e3684, _e3685));
                        if (_e3688 > 0f) {
                            let _e3691 = sqrt(_e3688);
                            if (_e3691 < _e3408) {
                                let _e3694 = (1f / _e3691);
                                let _e3695 = (_e3683 * _e3694);
                                let _e3696 = (_e3684 * _e3694);
                                let _e3697 = (_e3685 * _e3694);
                                let _e3711 = (cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3695, _e3696, _e3697)).x * 2f);
                                let _e3713 = (cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3695, _e3696, _e3697)).y * 2f);
                                let _e3715 = (cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3695, _e3696, _e3697)).z * 2f);
                                contact_u002e_sroa_u002e_20_u002e_4_ = (_e3408 - _e3691);
                                contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_ = ((_e3695 + (_e3505 * _e3711)) + cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3711, _e3713, _e3715)).x);
                                contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_ = ((_e3696 + (_e3505 * _e3713)) + cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3711, _e3713, _e3715)).y);
                                contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_ = ((_e3697 + (_e3505 * _e3715)) + cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3711, _e3713, _e3715)).z);
                                let _e3743 = contact_u002e_sroa_u002e_20_u002e_4_;
                                let _e3745 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_;
                                let _e3747 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_;
                                let _e3749 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_;
                                switch _e3384 {
                                    case 1u: {
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e3442;
                                        position_u002e_sroa_u002e_11_u002e_1_ = _e3440;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                        velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3357;
                                    }
                                    case 2u: {
                                        let _e3758 = min(_e3743, 1f);
                                        let _e3767 = dot(vec3<f32>(_e3438, _e3436, _e3434), vec3<f32>(_e3745, _e3747, _e3749));
                                        let _e3781 = (_e108 * select(0f, _e3767, (_e3767 < 0f)));
                                        position_u002e_sroa_u002e_0_u002e_1_ = (_e3444 + (_e3745 * _e3758));
                                        position_u002e_sroa_u002e_8_u002e_1_ = (_e3442 + (_e3758 * _e3747));
                                        position_u002e_sroa_u002e_11_u002e_1_ = (_e3440 + (_e3758 * _e3749));
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = ((_e3419 * (_e3438 - (_e3745 * _e3767))) - (_e3745 * _e3781));
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = ((_e3419 * (_e3436 - (_e3747 * _e3767))) - (_e3747 * _e3781));
                                        velocity_u002e_sroa_u002e_12_u002e_1_ = ((_e3419 * (_e3434 - (_e3749 * _e3767))) - (_e3749 * _e3781));
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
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
                            let _e3810 = (_e3469 - abs(_e3674));
                            let _e3812 = (_e3474 - abs(_e3675));
                            let _e3814 = (_e3479 - abs(_e3676));
                            let _e3815 = (_e3812 < _e3810);
                            let _e3819 = select(_e3810, _e3812, _e3815);
                            let _e3820 = (_e3814 < _e3819);
                            switch select(select(0u, 1u, _e3815), 2u, _e3820) {
                                case 1u: {
                                    normal_local_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                    normal_local_u002e_sroa_u002e_7_u002e_0_ = select(1f, -1f, (_e3675 < 0f));
                                    normal_local_u002e_sroa_u002e_11_u002e_0_ = 0f;
                                }
                                case 2u: {
                                    normal_local_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                    normal_local_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                    normal_local_u002e_sroa_u002e_11_u002e_0_ = select(1f, -1f, (_e3676 < 0f));
                                }
                                default: {
                                    normal_local_u002e_sroa_u002e_0_u002e_0_ = select(1f, -1f, (_e3674 < 0f));
                                    normal_local_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                    normal_local_u002e_sroa_u002e_11_u002e_0_ = 0f;
                                }
                            }
                            let _e3855 = normal_local_u002e_sroa_u002e_0_u002e_0_;
                            let _e3857 = normal_local_u002e_sroa_u002e_7_u002e_0_;
                            let _e3859 = normal_local_u002e_sroa_u002e_11_u002e_0_;
                            let _e3873 = (cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3855, _e3857, _e3859)).x * 2f);
                            let _e3875 = (cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3855, _e3857, _e3859)).y * 2f);
                            let _e3877 = (cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3855, _e3857, _e3859)).z * 2f);
                            contact_u002e_sroa_u002e_20_u002e_4_ = (_e3408 + select(_e3819, _e3814, _e3820));
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_ = ((_e3855 + (_e3505 * _e3873)) + cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3873, _e3875, _e3877)).x);
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_ = ((_e3857 + (_e3505 * _e3875)) + cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3873, _e3875, _e3877)).y);
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_ = ((_e3859 + (_e3505 * _e3877)) + cross(vec3<f32>(_e3490, _e3495, _e3500), vec3<f32>(_e3873, _e3875, _e3877)).z);
                            let _e3905 = contact_u002e_sroa_u002e_20_u002e_4_;
                            let _e3907 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_;
                            let _e3909 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_;
                            let _e3911 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_;
                            switch _e3384 {
                                case 1u: {
                                    position_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                                    position_u002e_sroa_u002e_8_u002e_1_ = _e3442;
                                    position_u002e_sroa_u002e_11_u002e_1_ = _e3440;
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                    velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3357;
                                }
                                case 2u: {
                                    let _e3920 = min(_e3905, 1f);
                                    let _e3929 = dot(vec3<f32>(_e3438, _e3436, _e3434), vec3<f32>(_e3907, _e3909, _e3911));
                                    let _e3943 = (_e108 * select(0f, _e3929, (_e3929 < 0f)));
                                    position_u002e_sroa_u002e_0_u002e_1_ = (_e3444 + (_e3907 * _e3920));
                                    position_u002e_sroa_u002e_8_u002e_1_ = (_e3442 + (_e3920 * _e3909));
                                    position_u002e_sroa_u002e_11_u002e_1_ = (_e3440 + (_e3920 * _e3911));
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = ((_e3419 * (_e3438 - (_e3907 * _e3929))) - (_e3907 * _e3943));
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = ((_e3419 * (_e3436 - (_e3909 * _e3929))) - (_e3909 * _e3943));
                                    velocity_u002e_sroa_u002e_12_u002e_1_ = ((_e3419 * (_e3434 - (_e3911 * _e3929))) - (_e3911 * _e3943));
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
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
                        let _e3990 = normal_u002e_sroa_u002e_0_u002e_0_;
                        let _e3992 = normal_u002e_sroa_u002e_9_u002e_0_;
                        let _e3994 = normal_u002e_sroa_u002e_12_u002e_0_;
                        let _e4001 = ((((_e3990 * _e3990) + (_e3992 * _e3992)) + (_e3994 * _e3994)) > 0f);
                        let _e4003 = select(0f, _e3990, _e4001);
                        let _e4005 = select(1f, _e3992, _e4001);
                        let _e4007 = select(0f, _e3994, _e4001);
                        let _e4013 = dot(vec3<f32>((_e3444 - _e3449), (_e3442 - _e3454), (_e3440 - _e3459)), vec3<f32>(_e4003, _e4005, _e4007));
                        if (_e4013 < _e3408) {
                            contact_u002e_sroa_u002e_20_u002e_4_ = (_e3408 - _e4013);
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_ = _e4003;
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_ = _e4005;
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_ = _e4007;
                            let _e4021 = contact_u002e_sroa_u002e_20_u002e_4_;
                            let _e4023 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_;
                            let _e4025 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_;
                            let _e4027 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_;
                            switch _e3384 {
                                case 1u: {
                                    position_u002e_sroa_u002e_0_u002e_1_ = _e3444;
                                    position_u002e_sroa_u002e_8_u002e_1_ = _e3442;
                                    position_u002e_sroa_u002e_11_u002e_1_ = _e3440;
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = _e3438;
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = _e3436;
                                    velocity_u002e_sroa_u002e_12_u002e_1_ = _e3434;
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3357;
                                }
                                case 2u: {
                                    let _e4036 = min(_e4021, 1f);
                                    let _e4045 = dot(vec3<f32>(_e3438, _e3436, _e3434), vec3<f32>(_e4023, _e4025, _e4027));
                                    let _e4059 = (_e108 * select(0f, _e4045, (_e4045 < 0f)));
                                    position_u002e_sroa_u002e_0_u002e_1_ = (_e3444 + (_e4023 * _e4036));
                                    position_u002e_sroa_u002e_8_u002e_1_ = (_e3442 + (_e4036 * _e4025));
                                    position_u002e_sroa_u002e_11_u002e_1_ = (_e3440 + (_e4036 * _e4027));
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = ((_e3419 * (_e3438 - (_e4023 * _e4045))) - (_e4023 * _e4059));
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = ((_e3419 * (_e3436 - (_e4025 * _e4045))) - (_e4025 * _e4059));
                                    velocity_u002e_sroa_u002e_12_u002e_1_ = ((_e3419 * (_e3434 - (_e4027 * _e4045))) - (_e4027 * _e4059));
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = _e3432;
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
                let _e4095 = position_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_position_u002e_sroa_u002e_0_u002e_1_ = _e4095;
                let _e4098 = position_u002e_sroa_u002e_8_u002e_1_;
                out_u002e_position_u002e_sroa_u002e_8_u002e_1_ = _e4098;
                let _e4101 = position_u002e_sroa_u002e_11_u002e_1_;
                out_u002e_position_u002e_sroa_u002e_11_u002e_1_ = _e4101;
                let _e4104 = velocity_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_velocity_u002e_sroa_u002e_0_u002e_1_ = _e4104;
                let _e4107 = velocity_u002e_sroa_u002e_7_u002e_1_;
                out_u002e_velocity_u002e_sroa_u002e_7_u002e_1_ = _e4107;
                let _e4110 = velocity_u002e_sroa_u002e_12_u002e_1_;
                out_u002e_velocity_u002e_sroa_u002e_12_u002e_1_ = _e4110;
                let _e4113 = lifetime_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lifetime_u002e_sroa_u002e_0_u002e_1_ = _e4113;
                let _e4116 = (_e3430 + 1u);
                if (_e4116 == _e212) {
                    position_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4095;
                    position_u002e_sroa_u002e_8_u002e_0_u002e_lcssa = _e4098;
                    position_u002e_sroa_u002e_11_u002e_0_u002e_lcssa = _e4101;
                    velocity_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4104;
                    velocity_u002e_sroa_u002e_7_u002e_0_u002e_lcssa = _e4107;
                    velocity_u002e_sroa_u002e_12_u002e_0_u002e_lcssa = _e4110;
                    lifetime_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e4113;
                    break;
                } else {
                    index_u002e_sroa_u002e_0_u002e_0_ = _e4116;
                    lifetime_u002e_sroa_u002e_0_u002e_0_ = _e4113;
                    velocity_u002e_sroa_u002e_12_ = _e4110;
                    velocity_u002e_sroa_u002e_7_ = _e4107;
                    velocity_u002e_sroa_u002e_0_ = _e4104;
                    position_u002e_sroa_u002e_11_ = _e4101;
                    position_u002e_sroa_u002e_8_ = _e4098;
                    position_u002e_sroa_u002e_0_ = _e4095;
                    continue;
                }
            }
        }
        let _e4148 = position_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4150 = position_u002e_sroa_u002e_8_u002e_0_u002e_lcssa;
        let _e4152 = position_u002e_sroa_u002e_11_u002e_0_u002e_lcssa;
        let _e4154 = velocity_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e4156 = velocity_u002e_sroa_u002e_7_u002e_0_u002e_lcssa;
        let _e4158 = velocity_u002e_sroa_u002e_12_u002e_0_u002e_lcssa;
        let _e4160 = lifetime_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        bounced_u002e_sroa_u002e_22_u002e_0_ = _e4160;
        bounced_u002e_sroa_u002e_17_u002e_0_ = _e4158;
        bounced_u002e_sroa_u002e_16_u002e_0_ = _e4156;
        bounced_u002e_sroa_u002e_14_u002e_0_ = _e4154;
        bounced_u002e_sroa_u002e_13_u002e_0_ = _e4152;
        bounced_u002e_sroa_u002e_12_u002e_0_ = _e4150;
        bounced_u002e_sroa_u002e_10_u002e_0_ = _e4148;
        bounced_u002e_sroa_u002e_59_u002e_0_ = -(dot(vec3<f32>((_e4148 - _e136), (_e4150 - _e140), (_e4152 - _e144)), vec3<f32>(_e148, _e152, _e156)));
    }
    let _e4177 = bounced_u002e_sroa_u002e_22_u002e_0_;
    let _e4179 = bounced_u002e_sroa_u002e_17_u002e_0_;
    let _e4181 = bounced_u002e_sroa_u002e_16_u002e_0_;
    let _e4183 = bounced_u002e_sroa_u002e_14_u002e_0_;
    let _e4185 = bounced_u002e_sroa_u002e_13_u002e_0_;
    let _e4187 = bounced_u002e_sroa_u002e_12_u002e_0_;
    let _e4189 = bounced_u002e_sroa_u002e_10_u002e_0_;
    let _e4191 = bounced_u002e_sroa_u002e_59_u002e_0_;
    if ((_e104 == 0f) | (_e212 == 0u)) {
    } else {
        let _e4200 = atomicAdd((&atomic_storage_0_3_[2u]), _e212);
    }
    if (_e3357 < _e4177) {
        let _e4209 = uniform_struct_0_0_.f1_.y;
        let _e4222 = atomicAdd((&atomic_storage_0_3_[u32(_e4209)]), 1u);
        if (_e4222 < _e207) {
            let _e4225 = (_e4222 * 30u);
            storage_0_2_[_e4225] = _e4189;
            storage_0_2_[(_e4225 | 1u)] = _e4187;
            storage_0_2_[(_e4225 + 2u)] = _e4185;
            storage_0_2_[(_e4225 + 3u)] = _e4183;
            storage_0_2_[(_e4225 + 4u)] = _e4181;
            storage_0_2_[(_e4225 + 5u)] = _e4179;
            storage_0_2_[(_e4225 + 6u)] = _e3357;
            storage_0_2_[(_e4225 + 7u)] = _e4177;
            storage_0_2_[(_e4225 + 8u)] = _e3353;
            storage_0_2_[(_e4225 + 9u)] = _e3351;
            storage_0_2_[(_e4225 + 10u)] = _e3349;
            storage_0_2_[(_e4225 + 11u)] = _e3347;
            storage_0_2_[(_e4225 + 12u)] = _e3345;
            storage_0_2_[(_e4225 + 13u)] = _e3343;
            storage_0_2_[(_e4225 + 14u)] = _e3341;
            storage_0_2_[(_e4225 + 15u)] = _e3339;
            storage_0_2_[(_e4225 + 16u)] = _e3337;
            storage_0_2_[(_e4225 + 17u)] = _e3335;
            storage_0_2_[(_e4225 + 18u)] = _e3333;
            storage_0_2_[(_e4225 + 19u)] = _e4191;
            storage_0_2_[(_e4225 + 20u)] = _e3329;
            storage_0_2_[(_e4225 + 21u)] = _e3327;
            storage_0_2_[(_e4225 + 22u)] = _e3325;
            storage_0_2_[(_e4225 + 23u)] = _e3323;
            storage_0_2_[(_e4225 + 24u)] = bitcast<f32>(_e3382);
            storage_0_2_[(_e4225 + 25u)] = _e3359;
            storage_0_2_[(_e4225 + 26u)] = _e3361;
            storage_0_2_[(_e4225 + 27u)] = _e3363;
            storage_0_2_[(_e4225 + 28u)] = _e3365;
            storage_0_2_[(_e4225 + 29u)] = _e3367;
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
