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
var<storage, read_write> storage_0_9_: array<f32>;
@group(0) @binding(7)
var tex_0_7_: texture_2d<f32>;
@group(0) @binding(8)
var sampler_0_8_: sampler;
@group(0) @binding(5)
var<storage> storage_0_5_: array<f32>;

@compute @workgroup_size(1, 1, 1)
fn cs_main_args(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    let _e9 = uniform_struct_0_0_.f1_.y;
    let _e22 = atomicAdd((&atomic_storage_0_3_[u32(_e9)]), 0u);
    let _e26 = uniform_struct_0_0_.f1_.x;
    let _e39 = u32(_e26);
    let _e47 = uniform_struct_0_0_.f27_.y;
    let _e60 = select(_e39, min((_e22 + bitcast<u32>(_e47)), _e39), (_e22 < _e39));
    let _e68 = uniform_struct_0_0_.f1_.y;
    let _e81 = atomicAdd((&atomic_storage_0_3_[u32(_e68)]), (_e60 - _e22));
    let _e89 = uniform_struct_0_0_.f7_.y;
    storage_0_4_[0u] = 4u;
    storage_0_4_[1u] = _e60;
    storage_0_4_[2u] = 0u;
    storage_0_4_[3u] = 0u;
    storage_0_4_[4u] = bitcast<u32>(_e89);
    storage_0_4_[5u] = _e60;
    storage_0_4_[6u] = 0u;
    storage_0_4_[7u] = 0u;
    storage_0_4_[8u] = 0u;
    return;
}

@compute @workgroup_size(1, 1, 1)
fn cs_main_clear(@builtin(global_invocation_id) global_invocation_id_1: vec3<u32>) {
    let _e9 = uniform_struct_0_0_.f1_.y;
    let _e18 = u32(_e9);
    let _e22 = atomicAdd((&atomic_storage_0_3_[_e18]), 0u);
    let _e27 = atomicAdd((&atomic_storage_0_3_[_e18]), (0u - _e22));
    let _e32 = atomicAdd((&atomic_storage_0_3_[2u]), 0u);
    let _e38 = atomicAdd((&atomic_storage_0_3_[2u]), (0u - _e32));
    let _e43 = atomicAdd((&atomic_storage_0_3_[3u]), 0u);
    let _e49 = atomicAdd((&atomic_storage_0_3_[3u]), (0u - _e43));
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
    let _e44 = (_e41 * 31u);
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
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_48_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_48_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_48_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_10_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_7_u002e_0_: f32;
    var collided_u002e_sroa_u002e_10_u002e_0_: f32;
    var collided_u002e_sroa_u002e_11_u002e_0_: f32;
    var collided_u002e_sroa_u002e_12_u002e_0_: f32;
    var collided_u002e_sroa_u002e_17_u002e_0_: f32;
    var collided_u002e_sroa_u002e_20_u002e_0_: f32;
    var collided_u002e_sroa_u002e_23_u002e_0_: f32;
    var collided_u002e_sroa_u002e_26_u002e_0_: f32;
    var collided_u002e_sroa_u002e_27_u002e_0_: f32;
    var collided_u002e_sroa_u002e_28_u002e_0_: f32;
    var collided_u002e_sroa_u002e_32_u002e_0_: f32;
    var collided_u002e_sroa_u002e_36_u002e_0_: f32;
    var collided_u002e_sroa_u002e_39_u002e_0_: f32;
    var collided_u002e_sroa_u002e_42_u002e_0_: f32;
    var collided_u002e_sroa_u002e_45_u002e_0_: f32;
    var collided_u002e_sroa_u002e_48_u002e_0_: f32;
    var collided_u002e_sroa_u002e_51_u002e_0_: f32;
    var collided_u002e_sroa_u002e_54_u002e_0_: f32;
    var collided_u002e_sroa_u002e_57_u002e_0_: f32;
    var collided_u002e_sroa_u002e_60_u002e_0_: f32;
    var collided_u002e_sroa_u002e_63_u002e_0_: f32;
    var collided_u002e_sroa_u002e_71_u002e_0_: f32;
    var collided_u002e_sroa_u002e_74_u002e_0_: f32;
    var collided_u002e_sroa_u002e_77_u002e_0_: f32;
    var collided_u002e_sroa_u002e_7_u002e_0_: f32;
    var collided_u002e_sroa_u002e_80_u002e_0_: f32;
    var collided_u002e_sroa_u002e_83_u002e_0_: f32;
    var collided_u002e_sroa_u002e_86_u002e_0_: u32;
    var collided_u002e_sroa_u002e_8_u002e_0_: f32;
    var collided_u002e_sroa_u002e_9_u002e_0_: f32;
    var low_raw_u002e_sroa_u002e_0_u002e_1_: f32;
    var low_raw_u002e_sroa_u002e_0_u002e_1_1: f32;
    var low_u002e_sroa_u002e_0_u002e_2_: u32;
    var low_u002e_sroa_u002e_0_u002e_2_1: u32;
    var next: array<u32, 31>;
    var previous: array<u32, 31>;
    var recovered_u002e_sroa_u002e_0_u002e_1_: f32;
    var recovered_u002e_sroa_u002e_11_u002e_1_: f32;
    var recovered_u002e_sroa_u002e_9_u002e_1_: f32;
    var step_: array<u32, 22>;
    var surface_u002e_sroa_u002e_0_u002e_0_: f32;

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
    let _e179 = (global_invocation_id_3.x * 31u);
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
    previous[(0u + 30u)] = u32(_e332);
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
    let _e598 = previous[(0u + 6u)];
    let _e599 = bitcast<f32>(_e598);
    let _e604 = previous[(0u + 7u)];
    let _e605 = bitcast<f32>(_e604);
    let _e610 = previous[(0u + 8u)];
    let _e611 = bitcast<f32>(_e610);
    let _e614 = step_[0u];
    let _e619 = step_[(0u + 1u)];
    let _e620 = bitcast<f32>(_e619);
    let _e625 = step_[(0u + 2u)];
    let _e626 = bitcast<f32>(_e625);
    let _e631 = step_[(0u + 3u)];
    let _e632 = bitcast<f32>(_e631);
    let _e637 = step_[(0u + 4u)];
    let _e638 = bitcast<f32>(_e637);
    let _e643 = step_[(0u + 5u)];
    let _e644 = bitcast<f32>(_e643);
    switch _e614 {
        case 1u: {
            let _e645 = (_e620 - _e599);
            let _e646 = (_e626 - _e605);
            let _e647 = (_e632 - _e611);
            let _e650 = dot(vec3<f32>(_e645, _e646, _e647), vec3<f32>(_e645, _e646, _e647));
            if !((_e650 <= 0.00000001f)) {
                let _e664 = ((_e638 * (1f / ((_e650 / (_e644 * _e644)) + 1f))) * (1f / sqrt(_e650)));
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (_e647 * _e664);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (_e646 * _e664);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (_e645 * _e664);
            } else {
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        }
        case 2u: {
            let _e681 = step_[(0u + 7u)];
            let _e682 = bitcast<f32>(_e681);
            let _e687 = step_[(0u + 6u)];
            let _e688 = bitcast<f32>(_e687);
            let _e689 = (_e599 - _e620);
            let _e690 = (_e605 - _e626);
            let _e691 = (_e611 - _e632);
            let _e710 = (_e638 * (1f / ((_e688 * (_e688 * dot(vec3<f32>(_e689, _e690, _e691), vec3<f32>(_e689, _e690, _e691)))) + 1f)));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (sin((_e682 + (_e689 * _e688))) * _e710);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (sin((_e682 + (_e691 * _e688))) * _e710);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (sin((_e682 + (_e690 * _e688))) * _e710);
        }
        default: {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    }
    let _e724 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_10_u002e_0_;
    let _e726 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_7_u002e_0_;
    let _e728 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_field_u002e_sroa_u002e_0_u002e_0_;
    let _e733 = step_[(0u + 9u)];
    let _e739 = step_[(0u + 10u)];
    let _e745 = step_[(0u + 11u)];
    let _e751 = step_[(0u + 12u)];
    let _e757 = step_[(0u + 13u)];
    let _e763 = step_[(0u + 14u)];
    let _e775 = previous[(0u + 9u)];
    let _e776 = bitcast<f32>(_e775);
    let _e781 = step_[(0u + 15u)];
    let _e782 = bitcast<f32>(_e781);
    let _e787 = step_[(0u + 8u)];
    let _e788 = bitcast<f32>(_e787);
    let _e792 = (_e776 + (_e788 * ((_e728 + (bitcast<f32>(_e733) + bitcast<f32>(_e751))) - (_e776 * _e782))));
    let _e797 = previous[(0u + 10u)];
    let _e798 = bitcast<f32>(_e797);
    let _e802 = (_e798 + (_e788 * ((_e726 + (bitcast<f32>(_e739) + bitcast<f32>(_e757))) - (_e782 * _e798))));
    let _e807 = previous[(0u + 11u)];
    let _e808 = bitcast<f32>(_e807);
    let _e812 = (_e808 + (_e788 * ((_e724 + (bitcast<f32>(_e745) + bitcast<f32>(_e763))) - (_e782 * _e808))));
    let _e816 = (_e599 + (_e788 * _e792));
    let _e817 = (_e605 + (_e788 * _e802));
    let _e818 = (_e611 + (_e788 * _e812));
    let _e823 = previous[(0u + 12u)];
    let _e825 = (_e788 + bitcast<f32>(_e823));
    let _e830 = previous[(0u + 13u)];
    let _e836 = previous[(0u + 14u)];
    let _e842 = previous[(0u + 15u)];
    let _e848 = previous[(0u + 16u)];
    let _e854 = previous[(0u + 17u)];
    let _e860 = previous[(0u + 18u)];
    let _e866 = previous[(0u + 19u)];
    let _e872 = previous[(0u + 20u)];
    let _e878 = previous[(0u + 21u)];
    let _e884 = previous[(0u + 22u)];
    let _e890 = previous[(0u + 23u)];
    let _e896 = previous[(0u + 24u)];
    let _e901 = step_[(0u + 16u)];
    let _e907 = step_[(0u + 17u)];
    let _e913 = step_[(0u + 18u)];
    let _e919 = step_[(0u + 19u)];
    let _e925 = step_[(0u + 20u)];
    let _e931 = step_[(0u + 21u)];
    let _e943 = previous[(0u + 26u)];
    let _e949 = previous[(0u + 27u)];
    let _e955 = previous[(0u + 28u)];
    let _e961 = previous[(0u + 29u)];
    let _e962 = bitcast<f32>(_e961);
    let _e972 = previous[(0u + 2u)];
    let _e973 = bitcast<f32>(_e972);
    if !((_e973 <= 1f)) {
        let _e981 = previous[(0u + 1u)];
        let _e982 = bitcast<f32>(_e981);
        let _e987 = previous[(0u + 3u)];
        let _e988 = bitcast<f32>(_e987);
        let _e990 = (_e896 ^ 1603805692u);
        let _e995 = (((_e990 >> 16u) ^ _e990) * 2146121005u);
        let _e1000 = (((_e995 >> 15u) ^ _e995) * 2221713035u);
        let _e1010 = ((f32(((_e1000 >> 24u) ^ (_e1000 >> 8u))) * 0.000000059604645f) + (_e825 * _e982));
        if (_e988 == 1f) {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_48_u002e_sroa_u002e_0_u002e_0_ = min(floor(_e1010), (_e973 + -1f));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_48_u002e_sroa_u002e_5_u002e_0_ = _e982;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_48_u002e_sroa_u002e_7_u002e_0_ = _e988;
        } else {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_48_u002e_sroa_u002e_0_u002e_0_ = min(floor((_e973 * fract((_e1010 / _e973)))), (_e973 + -1f));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_48_u002e_sroa_u002e_5_u002e_0_ = _e982;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_48_u002e_sroa_u002e_7_u002e_0_ = _e988;
        }
    } else {
        let _e1032 = previous[0u];
        let _e1038 = previous[(0u + 1u)];
        let _e1044 = previous[(0u + 3u)];
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_48_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1032);
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_48_u002e_sroa_u002e_5_u002e_0_ = bitcast<f32>(_e1038);
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_48_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e1044);
    }
    let _e1050 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_48_u002e_sroa_u002e_0_u002e_0_;
    let _e1052 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_48_u002e_sroa_u002e_5_u002e_0_;
    let _e1054 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_172_u002e_48_u002e_sroa_u002e_7_u002e_0_;
    let _e1059 = previous[(0u + 5u)];
    let _e1065 = previous[(0u + 4u)];
    let _e1074 = previous[(0u + 30u)];
    next[(0u + 6u)] = bitcast<u32>(_e816);
    next[(0u + 7u)] = bitcast<u32>(_e817);
    next[(0u + 8u)] = bitcast<u32>(_e818);
    next[(0u + 9u)] = bitcast<u32>(_e792);
    next[(0u + 10u)] = bitcast<u32>(_e802);
    next[(0u + 11u)] = bitcast<u32>(_e812);
    next[(0u + 12u)] = bitcast<u32>(_e825);
    next[(0u + 13u)] = bitcast<u32>(bitcast<f32>(_e830));
    next[(0u + 14u)] = bitcast<u32>(bitcast<f32>(_e836));
    next[(0u + 15u)] = bitcast<u32>(bitcast<f32>(_e842));
    next[(0u + 16u)] = bitcast<u32>(bitcast<f32>(_e848));
    next[(0u + 17u)] = bitcast<u32>(bitcast<f32>(_e854));
    next[(0u + 18u)] = bitcast<u32>(bitcast<f32>(_e860));
    next[(0u + 19u)] = bitcast<u32>(bitcast<f32>(_e866));
    next[(0u + 20u)] = bitcast<u32>(bitcast<f32>(_e872));
    next[(0u + 21u)] = bitcast<u32>(bitcast<f32>(_e878));
    next[(0u + 22u)] = bitcast<u32>(bitcast<f32>(_e884));
    next[(0u + 23u)] = bitcast<u32>(bitcast<f32>(_e890));
    next[(0u + 24u)] = _e896;
    next[(0u + 25u)] = bitcast<u32>(-(dot(vec3<f32>((_e816 - bitcast<f32>(_e901)), (_e817 - bitcast<f32>(_e907)), (_e818 - bitcast<f32>(_e913))), vec3<f32>(bitcast<f32>(_e919), bitcast<f32>(_e925), bitcast<f32>(_e931)))));
    next[(0u + 26u)] = bitcast<u32>(bitcast<f32>(_e943));
    next[(0u + 27u)] = bitcast<u32>(bitcast<f32>(_e949));
    next[(0u + 28u)] = bitcast<u32>((fract(((bitcast<f32>(_e955) + (_e788 * _e962)) / 6.2831855f)) * 6.2831855f));
    next[(0u + 29u)] = bitcast<u32>(_e962);
    next[0u] = bitcast<u32>(_e1050);
    next[(0u + 1u)] = bitcast<u32>(_e1052);
    next[(0u + 2u)] = bitcast<u32>(_e973);
    next[(0u + 3u)] = bitcast<u32>(_e1054);
    next[(0u + 4u)] = bitcast<u32>(bitcast<f32>(_e1065));
    next[(0u + 5u)] = bitcast<u32>(bitcast<f32>(_e1059));
    next[(0u + 30u)] = _e1074;
    let _e1227 = (0u + 6u);
    let _e1230 = next[_e1227];
    let _e1231 = bitcast<f32>(_e1230);
    let _e1233 = (0u + 7u);
    let _e1236 = next[_e1233];
    let _e1237 = bitcast<f32>(_e1236);
    let _e1239 = (0u + 8u);
    let _e1242 = next[_e1239];
    let _e1243 = bitcast<f32>(_e1242);
    let _e1245 = (0u + 9u);
    let _e1249 = uniform_struct_0_0_.f23_.x;
    if (_e1249 == 0f) {
        surface_u002e_sroa_u002e_0_u002e_0_ = -1f;
    } else {
        let _e1269 = uniform_struct_0_0_.f11_.x;
        let _e1274 = uniform_struct_0_0_.f12_.x;
        let _e1280 = uniform_struct_0_0_.f13_.x;
        let _e1286 = uniform_struct_0_0_.f14_.x;
        let _e1291 = uniform_struct_0_0_.f11_.y;
        let _e1296 = uniform_struct_0_0_.f12_.y;
        let _e1302 = uniform_struct_0_0_.f13_.y;
        let _e1308 = uniform_struct_0_0_.f14_.y;
        let _e1313 = uniform_struct_0_0_.f11_.w;
        let _e1318 = uniform_struct_0_0_.f12_.w;
        let _e1324 = uniform_struct_0_0_.f13_.w;
        let _e1330 = uniform_struct_0_0_.f14_.w;
        let _e1331 = (_e1330 + (((_e1231 * _e1313) + (_e1237 * _e1318)) + (_e1243 * _e1324)));
        let _e1337 = select(0f, (1f / _e1331), (_e1331 > 0.000001f));
        let _e1338 = ((_e1286 + (((_e1231 * _e1269) + (_e1237 * _e1274)) + (_e1243 * _e1280))) * _e1337);
        let _e1339 = ((_e1308 + (((_e1231 * _e1291) + (_e1237 * _e1296)) + (_e1243 * _e1302))) * _e1337);
        let _e1341 = textureDimensions(tex_0_6_);
        let _e1348 = f32(_e1341.x);
        let _e1349 = (((_e1338 * 0.5f) + 0.5f) * _e1348);
        if ((_e1341.x != 0u) & !((_e1349 <= 0f))) {
            if (_e1349 < _e1348) {
                _0_u002e_sroa_u002e_0_u002e_0_1 = u32(_e1349);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_1 = (_e1341.x + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_1 = 0u;
        }
        let _e1365 = _0_u002e_sroa_u002e_0_u002e_0_1;
        let _e1370 = f32(_e1341.y);
        let _e1371 = ((0.5f - (_e1339 * 0.5f)) * _e1370);
        if ((_e1341.y != 0u) & !((_e1371 <= 0f))) {
            if (_e1371 < _e1370) {
                _0_u002e_sroa_u002e_0_u002e_0_3 = u32(_e1371);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_3 = (_e1341.y + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_3 = 0u;
        }
        let _e1387 = _0_u002e_sroa_u002e_0_u002e_0_3;
        if (_e1337 == 0f) {
            _0_u002e_sroa_u002e_0_u002e_0_ = -1f;
        } else {
            let _e1397 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e1365), bitcast<i32>(_e1387)), 0u);
            if !((_e1397 >= 1f)) {
                let _e1404 = uniform_struct_0_0_.f15_.w;
                let _e1409 = uniform_struct_0_0_.f16_.w;
                let _e1415 = uniform_struct_0_0_.f17_.w;
                let _e1421 = uniform_struct_0_0_.f18_.w;
                let _e1422 = (_e1421 + (((_e1338 * _e1404) + (_e1339 * _e1409)) + (_e1397 * _e1415)));
                let _e1426 = select(0.000001f, _e1422, (_e1422 > 0.000001f));
                let _e1430 = uniform_struct_0_0_.f15_.x;
                let _e1435 = uniform_struct_0_0_.f16_.x;
                let _e1441 = uniform_struct_0_0_.f17_.x;
                let _e1447 = uniform_struct_0_0_.f18_.x;
                let _e1453 = uniform_struct_0_0_.f15_.y;
                let _e1458 = uniform_struct_0_0_.f16_.y;
                let _e1464 = uniform_struct_0_0_.f17_.y;
                let _e1470 = uniform_struct_0_0_.f18_.y;
                let _e1476 = uniform_struct_0_0_.f15_.z;
                let _e1481 = uniform_struct_0_0_.f16_.z;
                let _e1487 = uniform_struct_0_0_.f17_.z;
                let _e1493 = uniform_struct_0_0_.f18_.z;
                let _e1499 = uniform_struct_0_0_.f19_.x;
                let _e1503 = uniform_struct_0_0_.f19_.y;
                let _e1507 = uniform_struct_0_0_.f19_.z;
                let _e1511 = uniform_struct_0_0_.f19_.w;
                let _e1515 = uniform_struct_0_0_.f20_.x;
                let _e1519 = uniform_struct_0_0_.f20_.y;
                _0_u002e_sroa_u002e_0_u002e_0_ = dot(vec3<f32>((((_e1447 + (((_e1338 * _e1430) + (_e1339 * _e1435)) + (_e1397 * _e1441))) / _e1426) - _e1499), (((_e1470 + (((_e1338 * _e1453) + (_e1339 * _e1458)) + (_e1397 * _e1464))) / _e1426) - _e1503), (((_e1493 + (((_e1338 * _e1476) + (_e1339 * _e1481)) + (_e1397 * _e1487))) / _e1426) - _e1507)), vec3<f32>(_e1511, _e1515, _e1519));
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = -1f;
            }
        }
        let _e1538 = _0_u002e_sroa_u002e_0_u002e_0_;
        if !((_e1538 <= 0f)) {
            let _e1545 = uniform_struct_0_0_.f19_.x;
            let _e1549 = uniform_struct_0_0_.f19_.y;
            let _e1553 = uniform_struct_0_0_.f19_.z;
            let _e1557 = uniform_struct_0_0_.f19_.w;
            let _e1561 = uniform_struct_0_0_.f20_.x;
            let _e1565 = uniform_struct_0_0_.f20_.y;
            if !((dot(vec3<f32>((_e1231 - _e1545), (_e1237 - _e1549), (_e1243 - _e1553)), vec3<f32>(_e1557, _e1561, _e1565)) <= _e1538)) {
                surface_u002e_sroa_u002e_0_u002e_0_ = _e1538;
            } else {
                surface_u002e_sroa_u002e_0_u002e_0_ = -1f;
            }
        } else {
            surface_u002e_sroa_u002e_0_u002e_0_ = -1f;
        }
    }
    let _e1588 = surface_u002e_sroa_u002e_0_u002e_0_;
    let _e1592 = uniform_struct_0_0_.f23_.x;
    let _e1596 = uniform_struct_0_0_.f23_.y;
    let _e1600 = uniform_struct_0_0_.f23_.z;
    if !((_e1588 <= 0f)) {
        if (_e1592 == 1f) {
            let _e1612 = next[_e1227];
            let _e1618 = next[(0u + 7u)];
            let _e1624 = next[(0u + 8u)];
            let _e1628 = next[_e1245];
            let _e1634 = next[(0u + 10u)];
            let _e1640 = next[(0u + 11u)];
            let _e1646 = next[(0u + 12u)];
            let _e1647 = bitcast<f32>(_e1646);
            let _e1652 = next[(0u + 25u)];
            let _e1658 = next[(0u + 14u)];
            let _e1664 = next[(0u + 15u)];
            let _e1670 = next[(0u + 16u)];
            let _e1676 = next[(0u + 17u)];
            let _e1682 = next[(0u + 18u)];
            let _e1688 = next[(0u + 19u)];
            let _e1694 = next[(0u + 20u)];
            let _e1700 = next[(0u + 21u)];
            let _e1706 = next[(0u + 22u)];
            let _e1712 = next[(0u + 23u)];
            let _e1718 = next[(0u + 24u)];
            let _e1724 = next[(0u + 26u)];
            let _e1730 = next[(0u + 27u)];
            let _e1736 = next[(0u + 28u)];
            let _e1742 = next[(0u + 29u)];
            let _e1748 = next[(0u + 30u)];
            let _e1753 = next[(0u + 1u)];
            let _e1759 = next[(0u + 2u)];
            let _e1765 = next[(0u + 3u)];
            let _e1771 = next[(0u + 4u)];
            let _e1777 = next[(0u + 5u)];
            collided_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e1753);
            collided_u002e_sroa_u002e_8_u002e_0_ = bitcast<f32>(_e1759);
            collided_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e1765);
            collided_u002e_sroa_u002e_10_u002e_0_ = bitcast<f32>(_e1771);
            collided_u002e_sroa_u002e_11_u002e_0_ = bitcast<f32>(_e1777);
            collided_u002e_sroa_u002e_12_u002e_0_ = bitcast<f32>(_e1612);
            collided_u002e_sroa_u002e_17_u002e_0_ = bitcast<f32>(_e1618);
            collided_u002e_sroa_u002e_20_u002e_0_ = bitcast<f32>(_e1624);
            collided_u002e_sroa_u002e_23_u002e_0_ = bitcast<f32>(_e1628);
            collided_u002e_sroa_u002e_26_u002e_0_ = bitcast<f32>(_e1634);
            collided_u002e_sroa_u002e_27_u002e_0_ = bitcast<f32>(_e1640);
            collided_u002e_sroa_u002e_28_u002e_0_ = _e1647;
            collided_u002e_sroa_u002e_32_u002e_0_ = _e1647;
            collided_u002e_sroa_u002e_36_u002e_0_ = bitcast<f32>(_e1658);
            collided_u002e_sroa_u002e_39_u002e_0_ = bitcast<f32>(_e1664);
            collided_u002e_sroa_u002e_42_u002e_0_ = bitcast<f32>(_e1670);
            collided_u002e_sroa_u002e_45_u002e_0_ = bitcast<f32>(_e1676);
            collided_u002e_sroa_u002e_48_u002e_0_ = bitcast<f32>(_e1682);
            collided_u002e_sroa_u002e_51_u002e_0_ = bitcast<f32>(_e1688);
            collided_u002e_sroa_u002e_54_u002e_0_ = bitcast<f32>(_e1694);
            collided_u002e_sroa_u002e_57_u002e_0_ = bitcast<f32>(_e1700);
            collided_u002e_sroa_u002e_60_u002e_0_ = bitcast<f32>(_e1706);
            collided_u002e_sroa_u002e_63_u002e_0_ = bitcast<f32>(_e1712);
            _0_ = bitcast<f32>(_e1718);
            collided_u002e_sroa_u002e_71_u002e_0_ = bitcast<f32>(_e1652);
            collided_u002e_sroa_u002e_74_u002e_0_ = bitcast<f32>(_e1724);
            collided_u002e_sroa_u002e_77_u002e_0_ = bitcast<f32>(_e1730);
            collided_u002e_sroa_u002e_80_u002e_0_ = bitcast<f32>(_e1736);
            collided_u002e_sroa_u002e_83_u002e_0_ = bitcast<f32>(_e1742);
            collided_u002e_sroa_u002e_86_u002e_0_ = _e1748;
        } else {
            let _e1812 = uniform_struct_0_0_.f19_.x;
            let _e1816 = uniform_struct_0_0_.f19_.y;
            let _e1820 = uniform_struct_0_0_.f19_.z;
            let _e1824 = uniform_struct_0_0_.f19_.w;
            let _e1828 = uniform_struct_0_0_.f20_.x;
            let _e1832 = uniform_struct_0_0_.f20_.y;
            let _e1843 = next[_e1227];
            let _e1844 = bitcast<f32>(_e1843);
            let _e1849 = next[(0u + 7u)];
            let _e1850 = bitcast<f32>(_e1849);
            let _e1855 = next[(0u + 8u)];
            let _e1856 = bitcast<f32>(_e1855);
            let _e1860 = uniform_struct_0_0_.f19_.x;
            let _e1864 = uniform_struct_0_0_.f19_.y;
            let _e1868 = uniform_struct_0_0_.f19_.z;
            let _e1872 = uniform_struct_0_0_.f19_.w;
            let _e1876 = uniform_struct_0_0_.f20_.x;
            let _e1880 = uniform_struct_0_0_.f20_.y;
            let _e1910 = uniform_struct_0_0_.f19_.w;
            let _e1914 = uniform_struct_0_0_.f20_.x;
            let _e1918 = uniform_struct_0_0_.f20_.y;
            let _e1930 = uniform_struct_0_0_.f11_.x;
            let _e1935 = uniform_struct_0_0_.f12_.x;
            let _e1941 = uniform_struct_0_0_.f13_.x;
            let _e1947 = uniform_struct_0_0_.f14_.x;
            let _e1952 = uniform_struct_0_0_.f11_.y;
            let _e1957 = uniform_struct_0_0_.f12_.y;
            let _e1963 = uniform_struct_0_0_.f13_.y;
            let _e1969 = uniform_struct_0_0_.f14_.y;
            let _e1974 = uniform_struct_0_0_.f11_.w;
            let _e1979 = uniform_struct_0_0_.f12_.w;
            let _e1985 = uniform_struct_0_0_.f13_.w;
            let _e1991 = uniform_struct_0_0_.f14_.w;
            let _e1992 = (_e1991 + (((_e1844 * _e1974) + (_e1850 * _e1979)) + (_e1856 * _e1985)));
            let _e1998 = select(0f, (1f / _e1992), (_e1992 > 0.000001f));
            let _e2002 = textureDimensions(tex_0_6_);
            let _e2009 = f32(_e2002.x);
            let _e2010 = (((((_e1947 + (((_e1844 * _e1930) + (_e1850 * _e1935)) + (_e1856 * _e1941))) * _e1998) * 0.5f) + 0.5f) * _e2009);
            if ((_e2002.x != 0u) & !((_e2010 <= 0f))) {
                if (_e2010 < _e2009) {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = u32(_e2010);
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = (_e2002.x + 4294967295u);
                }
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_2 = 0u;
            }
            let _e2026 = _0_u002e_sroa_u002e_0_u002e_0_2;
            let _e2031 = f32(_e2002.y);
            let _e2032 = ((0.5f - (((_e1969 + (((_e1844 * _e1952) + (_e1850 * _e1957)) + (_e1856 * _e1963))) * _e1998) * 0.5f)) * _e2031);
            if ((_e2002.y != 0u) & !((_e2032 <= 0f))) {
                if (_e2032 < _e2031) {
                    _0_u002e_sroa_u002e_0_u002e_0_4 = u32(_e2032);
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_4 = (_e2002.y + 4294967295u);
                }
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_4 = 0u;
            }
            let _e2048 = _0_u002e_sroa_u002e_0_u002e_0_4;
            if (_e1998 == 0f) {
                recovered_u002e_sroa_u002e_0_u002e_1_ = _e1910;
                recovered_u002e_sroa_u002e_9_u002e_1_ = _e1914;
                recovered_u002e_sroa_u002e_11_u002e_1_ = _e1918;
            } else {
                let _e2055 = textureDimensions(tex_0_6_);
                let _e2062 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2026), bitcast<i32>(_e2048)), 0u);
                if !((_e2062 >= 1f)) {
                    let _e2066 = f32(_e2026);
                    let _e2071 = u32(max((_e2066 + -1f), 0f));
                    let _e2078 = u32(min((_e2066 + 1f), (f32(_e2055.x) + -1f)));
                    let _e2079 = f32(_e2048);
                    let _e2084 = u32(max((_e2079 + -1f), 0f));
                    let _e2091 = u32(min((_e2079 + 1f), (f32(_e2055.y) + -1f)));
                    let _e2097 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2071), bitcast<i32>(_e2048)), 0u);
                    let _e2102 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2078), bitcast<i32>(_e2048)), 0u);
                    let _e2109 = !((_e2097 < 1f));
                    if (_e2109 | !((_e2102 < 1f))) {
                        low_raw_u002e_sroa_u002e_0_u002e_1_1 = select(_e2097, _e2102, _e2109);
                        low_u002e_sroa_u002e_0_u002e_2_1 = select(_e2071, _e2078, _e2109);
                    } else {
                        let _e2118 = (abs((_e2097 - _e2062)) < abs((_e2102 - _e2062)));
                        let _e2119 = select(_e2078, _e2071, _e2118);
                        if _e2118 {
                            low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e2097;
                            low_u002e_sroa_u002e_0_u002e_2_1 = _e2119;
                        } else {
                            low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e2102;
                            low_u002e_sroa_u002e_0_u002e_2_1 = _e2119;
                        }
                    }
                    let _e2125 = low_raw_u002e_sroa_u002e_0_u002e_1_1;
                    let _e2127 = low_u002e_sroa_u002e_0_u002e_2_1;
                    let _e2132 = select(0f, 1f, (_e2125 < 1f));
                    let _e2138 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2026), bitcast<i32>(_e2084)), 0u);
                    let _e2143 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2026), bitcast<i32>(_e2091)), 0u);
                    let _e2150 = !((_e2138 < 1f));
                    if (_e2150 | !((_e2143 < 1f))) {
                        low_raw_u002e_sroa_u002e_0_u002e_1_ = select(_e2138, _e2143, _e2150);
                        low_u002e_sroa_u002e_0_u002e_2_ = select(_e2084, _e2091, _e2150);
                    } else {
                        let _e2159 = (abs((_e2138 - _e2062)) < abs((_e2143 - _e2062)));
                        let _e2160 = select(_e2091, _e2084, _e2159);
                        if _e2159 {
                            low_raw_u002e_sroa_u002e_0_u002e_1_ = _e2138;
                            low_u002e_sroa_u002e_0_u002e_2_ = _e2160;
                        } else {
                            low_raw_u002e_sroa_u002e_0_u002e_1_ = _e2143;
                            low_u002e_sroa_u002e_0_u002e_2_ = _e2160;
                        }
                    }
                    let _e2166 = low_raw_u002e_sroa_u002e_0_u002e_1_;
                    let _e2168 = low_u002e_sroa_u002e_0_u002e_2_;
                    let _e2173 = select(0f, 1f, (_e2166 < 1f));
                    let _e2175 = textureDimensions(tex_0_6_);
                    let _e2183 = (_e2066 + 0.5f);
                    let _e2188 = (((_e2183 / f32(bitcast<i32>(_e2175.x))) * 2f) + -1f);
                    let _e2190 = (_e2079 + 0.5f);
                    let _e2195 = (1f - ((_e2190 / f32(bitcast<i32>(_e2175.y))) * 2f));
                    let _e2199 = uniform_struct_0_0_.f15_.w;
                    let _e2204 = uniform_struct_0_0_.f16_.w;
                    let _e2210 = uniform_struct_0_0_.f17_.w;
                    let _e2216 = uniform_struct_0_0_.f18_.w;
                    let _e2217 = (_e2216 + ((_e2062 * _e2210) + ((_e2199 * _e2188) + (_e2204 * _e2195))));
                    let _e2221 = select(0.000001f, _e2217, (_e2217 > 0.000001f));
                    let _e2225 = uniform_struct_0_0_.f15_.x;
                    let _e2230 = uniform_struct_0_0_.f16_.x;
                    let _e2236 = uniform_struct_0_0_.f17_.x;
                    let _e2242 = uniform_struct_0_0_.f18_.x;
                    let _e2244 = ((_e2242 + (((_e2188 * _e2225) + (_e2195 * _e2230)) + (_e2062 * _e2236))) / _e2221);
                    let _e2248 = uniform_struct_0_0_.f15_.y;
                    let _e2253 = uniform_struct_0_0_.f16_.y;
                    let _e2259 = uniform_struct_0_0_.f17_.y;
                    let _e2265 = uniform_struct_0_0_.f18_.y;
                    let _e2267 = ((_e2265 + (((_e2188 * _e2248) + (_e2195 * _e2253)) + (_e2062 * _e2259))) / _e2221);
                    let _e2271 = uniform_struct_0_0_.f15_.z;
                    let _e2276 = uniform_struct_0_0_.f16_.z;
                    let _e2282 = uniform_struct_0_0_.f17_.z;
                    let _e2288 = uniform_struct_0_0_.f18_.z;
                    let _e2290 = ((_e2288 + (((_e2188 * _e2271) + (_e2195 * _e2276)) + (_e2062 * _e2282))) / _e2221);
                    let _e2304 = ((((f32(_e2127) + 0.5f) / f32(bitcast<i32>(_e2175.x))) * 2f) + -1f);
                    let _e2309 = (1f - ((_e2190 / f32(bitcast<i32>(_e2175.y))) * 2f));
                    let _e2313 = uniform_struct_0_0_.f15_.w;
                    let _e2318 = uniform_struct_0_0_.f16_.w;
                    let _e2324 = uniform_struct_0_0_.f17_.w;
                    let _e2330 = uniform_struct_0_0_.f18_.w;
                    let _e2331 = (_e2330 + ((_e2125 * _e2324) + ((_e2313 * _e2304) + (_e2318 * _e2309))));
                    let _e2335 = select(0.000001f, _e2331, (_e2331 > 0.000001f));
                    let _e2339 = uniform_struct_0_0_.f15_.x;
                    let _e2344 = uniform_struct_0_0_.f16_.x;
                    let _e2350 = uniform_struct_0_0_.f17_.x;
                    let _e2356 = uniform_struct_0_0_.f18_.x;
                    let _e2362 = uniform_struct_0_0_.f15_.y;
                    let _e2367 = uniform_struct_0_0_.f16_.y;
                    let _e2373 = uniform_struct_0_0_.f17_.y;
                    let _e2379 = uniform_struct_0_0_.f18_.y;
                    let _e2385 = uniform_struct_0_0_.f15_.z;
                    let _e2390 = uniform_struct_0_0_.f16_.z;
                    let _e2396 = uniform_struct_0_0_.f17_.z;
                    let _e2402 = uniform_struct_0_0_.f18_.z;
                    let _e2415 = (((_e2183 / f32(bitcast<i32>(_e2175.x))) * 2f) + -1f);
                    let _e2423 = (1f - (((f32(_e2168) + 0.5f) / f32(bitcast<i32>(_e2175.y))) * 2f));
                    let _e2427 = uniform_struct_0_0_.f15_.w;
                    let _e2432 = uniform_struct_0_0_.f16_.w;
                    let _e2438 = uniform_struct_0_0_.f17_.w;
                    let _e2444 = uniform_struct_0_0_.f18_.w;
                    let _e2445 = (_e2444 + ((_e2166 * _e2438) + ((_e2427 * _e2415) + (_e2432 * _e2423))));
                    let _e2449 = select(0.000001f, _e2445, (_e2445 > 0.000001f));
                    let _e2453 = uniform_struct_0_0_.f15_.x;
                    let _e2458 = uniform_struct_0_0_.f16_.x;
                    let _e2464 = uniform_struct_0_0_.f17_.x;
                    let _e2470 = uniform_struct_0_0_.f18_.x;
                    let _e2476 = uniform_struct_0_0_.f15_.y;
                    let _e2481 = uniform_struct_0_0_.f16_.y;
                    let _e2487 = uniform_struct_0_0_.f17_.y;
                    let _e2493 = uniform_struct_0_0_.f18_.y;
                    let _e2499 = uniform_struct_0_0_.f15_.z;
                    let _e2504 = uniform_struct_0_0_.f16_.z;
                    let _e2510 = uniform_struct_0_0_.f17_.z;
                    let _e2516 = uniform_struct_0_0_.f18_.z;
                    let _e2522 = (_e2132 * (((_e2356 + (((_e2304 * _e2339) + (_e2309 * _e2344)) + (_e2125 * _e2350))) / _e2335) - _e2244));
                    let _e2523 = (_e2132 * (((_e2379 + (((_e2304 * _e2362) + (_e2309 * _e2367)) + (_e2125 * _e2373))) / _e2335) - _e2267));
                    let _e2524 = (_e2132 * (((_e2402 + (((_e2304 * _e2385) + (_e2309 * _e2390)) + (_e2125 * _e2396))) / _e2335) - _e2290));
                    let _e2528 = (_e2173 * (((_e2470 + (((_e2415 * _e2453) + (_e2423 * _e2458)) + (_e2166 * _e2464))) / _e2449) - _e2244));
                    let _e2529 = (_e2173 * (((_e2493 + (((_e2415 * _e2476) + (_e2423 * _e2481)) + (_e2166 * _e2487))) / _e2449) - _e2267));
                    let _e2530 = (_e2173 * (((_e2516 + (((_e2415 * _e2499) + (_e2423 * _e2504)) + (_e2166 * _e2510))) / _e2449) - _e2290));
                    let _e2547 = (((cross(vec3<f32>(_e2522, _e2523, _e2524), vec3<f32>(_e2528, _e2529, _e2530)).x * cross(vec3<f32>(_e2522, _e2523, _e2524), vec3<f32>(_e2528, _e2529, _e2530)).x) + (cross(vec3<f32>(_e2522, _e2523, _e2524), vec3<f32>(_e2528, _e2529, _e2530)).y * cross(vec3<f32>(_e2522, _e2523, _e2524), vec3<f32>(_e2528, _e2529, _e2530)).y)) + (cross(vec3<f32>(_e2522, _e2523, _e2524), vec3<f32>(_e2528, _e2529, _e2530)).z * cross(vec3<f32>(_e2522, _e2523, _e2524), vec3<f32>(_e2528, _e2529, _e2530)).z));
                    if (_e2547 > 0.000000000000000000000000000001f) {
                        let _e2552 = (1f / sqrt(_e2547));
                        recovered_u002e_sroa_u002e_0_u002e_1_ = (cross(vec3<f32>(_e2522, _e2523, _e2524), vec3<f32>(_e2528, _e2529, _e2530)).x * _e2552);
                        recovered_u002e_sroa_u002e_9_u002e_1_ = (cross(vec3<f32>(_e2522, _e2523, _e2524), vec3<f32>(_e2528, _e2529, _e2530)).y * _e2552);
                        recovered_u002e_sroa_u002e_11_u002e_1_ = (cross(vec3<f32>(_e2522, _e2523, _e2524), vec3<f32>(_e2528, _e2529, _e2530)).z * _e2552);
                    } else {
                        recovered_u002e_sroa_u002e_0_u002e_1_ = _e1910;
                        recovered_u002e_sroa_u002e_9_u002e_1_ = _e1914;
                        recovered_u002e_sroa_u002e_11_u002e_1_ = _e1918;
                    }
                } else {
                    recovered_u002e_sroa_u002e_0_u002e_1_ = _e1910;
                    recovered_u002e_sroa_u002e_9_u002e_1_ = _e1914;
                    recovered_u002e_sroa_u002e_11_u002e_1_ = _e1918;
                }
            }
            let _e2566 = recovered_u002e_sroa_u002e_0_u002e_1_;
            let _e2568 = recovered_u002e_sroa_u002e_9_u002e_1_;
            let _e2570 = recovered_u002e_sroa_u002e_11_u002e_1_;
            let _e2575 = (dot(vec3<f32>(_e2566, _e2568, _e2570), vec3<f32>(_e1824, _e1828, _e1832)) > 0f);
            let _e2579 = select(_e2566, -(_e2566), _e2575);
            let _e2580 = select(_e2568, -(_e2568), _e2575);
            let _e2581 = select(_e2570, -(_e2570), _e2575);
            let _e2586 = ((dot(vec3<f32>((_e1844 - _e1860), (_e1850 - _e1864), (_e1856 - _e1868)), vec3<f32>(_e1872, _e1876, _e1880)) - _e1588) * dot(vec3<f32>(_e1824, _e1828, _e1832), vec3<f32>(_e2579, _e2580, _e2581)));
            let _e2591 = select(0f, -(_e2586), (_e2586 < 0f));
            let _e2595 = select(1f, _e2591, (_e2591 < 1f));
            let _e2599 = (_e1844 + (_e2579 * _e2595));
            let _e2600 = (_e1850 + (_e2580 * _e2595));
            let _e2601 = (_e1856 + (_e2581 * _e2595));
            let _e2604 = next[_e1245];
            let _e2605 = bitcast<f32>(_e2604);
            let _e2610 = next[(0u + 10u)];
            let _e2611 = bitcast<f32>(_e2610);
            let _e2616 = next[(0u + 11u)];
            let _e2617 = bitcast<f32>(_e2616);
            let _e2620 = dot(vec3<f32>(_e2605, _e2611, _e2617), vec3<f32>(_e2579, _e2580, _e2581));
            let _e2632 = (1f - _e1600);
            let _e2636 = (_e1596 * select(0f, _e2620, (_e2620 < 0f)));
            let _e2647 = next[(0u + 13u)];
            let _e2660 = next[(0u + 12u)];
            let _e2666 = next[(0u + 14u)];
            let _e2672 = next[(0u + 15u)];
            let _e2678 = next[(0u + 16u)];
            let _e2684 = next[(0u + 17u)];
            let _e2690 = next[(0u + 18u)];
            let _e2696 = next[(0u + 19u)];
            let _e2702 = next[(0u + 20u)];
            let _e2708 = next[(0u + 21u)];
            let _e2714 = next[(0u + 22u)];
            let _e2720 = next[(0u + 23u)];
            let _e2726 = next[(0u + 24u)];
            let _e2732 = next[(0u + 26u)];
            let _e2738 = next[(0u + 27u)];
            let _e2744 = next[(0u + 28u)];
            let _e2750 = next[(0u + 29u)];
            let _e2756 = next[(0u + 30u)];
            let _e2761 = next[(0u + 1u)];
            let _e2767 = next[(0u + 2u)];
            let _e2773 = next[(0u + 3u)];
            let _e2779 = next[(0u + 4u)];
            let _e2785 = next[(0u + 5u)];
            collided_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e2761);
            collided_u002e_sroa_u002e_8_u002e_0_ = bitcast<f32>(_e2767);
            collided_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e2773);
            collided_u002e_sroa_u002e_10_u002e_0_ = bitcast<f32>(_e2779);
            collided_u002e_sroa_u002e_11_u002e_0_ = bitcast<f32>(_e2785);
            collided_u002e_sroa_u002e_12_u002e_0_ = _e2599;
            collided_u002e_sroa_u002e_17_u002e_0_ = _e2600;
            collided_u002e_sroa_u002e_20_u002e_0_ = _e2601;
            collided_u002e_sroa_u002e_23_u002e_0_ = ((_e2632 * (_e2605 - (_e2579 * _e2620))) - (_e2579 * _e2636));
            collided_u002e_sroa_u002e_26_u002e_0_ = ((_e2632 * (_e2611 - (_e2580 * _e2620))) - (_e2580 * _e2636));
            collided_u002e_sroa_u002e_27_u002e_0_ = ((_e2632 * (_e2617 - (_e2581 * _e2620))) - (_e2581 * _e2636));
            collided_u002e_sroa_u002e_28_u002e_0_ = bitcast<f32>(_e2660);
            collided_u002e_sroa_u002e_32_u002e_0_ = bitcast<f32>(_e2647);
            collided_u002e_sroa_u002e_36_u002e_0_ = bitcast<f32>(_e2666);
            collided_u002e_sroa_u002e_39_u002e_0_ = bitcast<f32>(_e2672);
            collided_u002e_sroa_u002e_42_u002e_0_ = bitcast<f32>(_e2678);
            collided_u002e_sroa_u002e_45_u002e_0_ = bitcast<f32>(_e2684);
            collided_u002e_sroa_u002e_48_u002e_0_ = bitcast<f32>(_e2690);
            collided_u002e_sroa_u002e_51_u002e_0_ = bitcast<f32>(_e2696);
            collided_u002e_sroa_u002e_54_u002e_0_ = bitcast<f32>(_e2702);
            collided_u002e_sroa_u002e_57_u002e_0_ = bitcast<f32>(_e2708);
            collided_u002e_sroa_u002e_60_u002e_0_ = bitcast<f32>(_e2714);
            collided_u002e_sroa_u002e_63_u002e_0_ = bitcast<f32>(_e2720);
            _0_ = bitcast<f32>(_e2726);
            collided_u002e_sroa_u002e_71_u002e_0_ = -(dot(vec3<f32>((_e2599 - _e1812), (_e2600 - _e1816), (_e2601 - _e1820)), vec3<f32>(_e1824, _e1828, _e1832)));
            collided_u002e_sroa_u002e_74_u002e_0_ = bitcast<f32>(_e2732);
            collided_u002e_sroa_u002e_77_u002e_0_ = bitcast<f32>(_e2738);
            collided_u002e_sroa_u002e_80_u002e_0_ = bitcast<f32>(_e2744);
            collided_u002e_sroa_u002e_83_u002e_0_ = bitcast<f32>(_e2750);
            collided_u002e_sroa_u002e_86_u002e_0_ = _e2756;
        }
    } else {
        let _e2821 = next[(0u + 1u)];
        let _e2827 = next[(0u + 2u)];
        let _e2833 = next[(0u + 3u)];
        let _e2839 = next[(0u + 4u)];
        let _e2845 = next[(0u + 5u)];
        let _e2849 = next[_e1227];
        let _e2853 = next[_e1233];
        let _e2857 = next[_e1239];
        let _e2861 = next[_e1245];
        let _e2867 = next[(0u + 10u)];
        let _e2873 = next[(0u + 11u)];
        let _e2879 = next[(0u + 12u)];
        let _e2885 = next[(0u + 13u)];
        let _e2891 = next[(0u + 14u)];
        let _e2897 = next[(0u + 15u)];
        let _e2903 = next[(0u + 16u)];
        let _e2909 = next[(0u + 17u)];
        let _e2915 = next[(0u + 18u)];
        let _e2921 = next[(0u + 19u)];
        let _e2927 = next[(0u + 20u)];
        let _e2933 = next[(0u + 21u)];
        let _e2939 = next[(0u + 22u)];
        let _e2945 = next[(0u + 23u)];
        let _e2951 = next[(0u + 24u)];
        let _e2957 = next[(0u + 25u)];
        let _e2963 = next[(0u + 26u)];
        let _e2969 = next[(0u + 27u)];
        let _e2975 = next[(0u + 28u)];
        let _e2981 = next[(0u + 29u)];
        let _e2987 = next[(0u + 30u)];
        collided_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e2821);
        collided_u002e_sroa_u002e_8_u002e_0_ = bitcast<f32>(_e2827);
        collided_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e2833);
        collided_u002e_sroa_u002e_10_u002e_0_ = bitcast<f32>(_e2839);
        collided_u002e_sroa_u002e_11_u002e_0_ = bitcast<f32>(_e2845);
        collided_u002e_sroa_u002e_12_u002e_0_ = bitcast<f32>(_e2849);
        collided_u002e_sroa_u002e_17_u002e_0_ = bitcast<f32>(_e2853);
        collided_u002e_sroa_u002e_20_u002e_0_ = bitcast<f32>(_e2857);
        collided_u002e_sroa_u002e_23_u002e_0_ = bitcast<f32>(_e2861);
        collided_u002e_sroa_u002e_26_u002e_0_ = bitcast<f32>(_e2867);
        collided_u002e_sroa_u002e_27_u002e_0_ = bitcast<f32>(_e2873);
        collided_u002e_sroa_u002e_28_u002e_0_ = bitcast<f32>(_e2879);
        collided_u002e_sroa_u002e_32_u002e_0_ = bitcast<f32>(_e2885);
        collided_u002e_sroa_u002e_36_u002e_0_ = bitcast<f32>(_e2891);
        collided_u002e_sroa_u002e_39_u002e_0_ = bitcast<f32>(_e2897);
        collided_u002e_sroa_u002e_42_u002e_0_ = bitcast<f32>(_e2903);
        collided_u002e_sroa_u002e_45_u002e_0_ = bitcast<f32>(_e2909);
        collided_u002e_sroa_u002e_48_u002e_0_ = bitcast<f32>(_e2915);
        collided_u002e_sroa_u002e_51_u002e_0_ = bitcast<f32>(_e2921);
        collided_u002e_sroa_u002e_54_u002e_0_ = bitcast<f32>(_e2927);
        collided_u002e_sroa_u002e_57_u002e_0_ = bitcast<f32>(_e2933);
        collided_u002e_sroa_u002e_60_u002e_0_ = bitcast<f32>(_e2939);
        collided_u002e_sroa_u002e_63_u002e_0_ = bitcast<f32>(_e2945);
        _0_ = bitcast<f32>(_e2951);
        collided_u002e_sroa_u002e_71_u002e_0_ = bitcast<f32>(_e2957);
        collided_u002e_sroa_u002e_74_u002e_0_ = bitcast<f32>(_e2963);
        collided_u002e_sroa_u002e_77_u002e_0_ = bitcast<f32>(_e2969);
        collided_u002e_sroa_u002e_80_u002e_0_ = bitcast<f32>(_e2975);
        collided_u002e_sroa_u002e_83_u002e_0_ = bitcast<f32>(_e2981);
        collided_u002e_sroa_u002e_86_u002e_0_ = _e2987;
    }
    let _e3019 = collided_u002e_sroa_u002e_7_u002e_0_;
    let _e3021 = collided_u002e_sroa_u002e_8_u002e_0_;
    let _e3023 = collided_u002e_sroa_u002e_9_u002e_0_;
    let _e3025 = collided_u002e_sroa_u002e_10_u002e_0_;
    let _e3027 = collided_u002e_sroa_u002e_11_u002e_0_;
    let _e3029 = collided_u002e_sroa_u002e_12_u002e_0_;
    let _e3031 = collided_u002e_sroa_u002e_17_u002e_0_;
    let _e3033 = collided_u002e_sroa_u002e_20_u002e_0_;
    let _e3035 = collided_u002e_sroa_u002e_23_u002e_0_;
    let _e3037 = collided_u002e_sroa_u002e_26_u002e_0_;
    let _e3039 = collided_u002e_sroa_u002e_27_u002e_0_;
    let _e3041 = collided_u002e_sroa_u002e_28_u002e_0_;
    let _e3043 = collided_u002e_sroa_u002e_32_u002e_0_;
    let _e3045 = collided_u002e_sroa_u002e_36_u002e_0_;
    let _e3047 = collided_u002e_sroa_u002e_39_u002e_0_;
    let _e3049 = collided_u002e_sroa_u002e_42_u002e_0_;
    let _e3051 = collided_u002e_sroa_u002e_45_u002e_0_;
    let _e3053 = collided_u002e_sroa_u002e_48_u002e_0_;
    let _e3055 = collided_u002e_sroa_u002e_51_u002e_0_;
    let _e3057 = collided_u002e_sroa_u002e_54_u002e_0_;
    let _e3059 = collided_u002e_sroa_u002e_57_u002e_0_;
    let _e3061 = collided_u002e_sroa_u002e_60_u002e_0_;
    let _e3063 = collided_u002e_sroa_u002e_63_u002e_0_;
    let _e3065 = _0_;
    let _e3067 = collided_u002e_sroa_u002e_71_u002e_0_;
    let _e3069 = collided_u002e_sroa_u002e_74_u002e_0_;
    let _e3071 = collided_u002e_sroa_u002e_77_u002e_0_;
    let _e3073 = collided_u002e_sroa_u002e_80_u002e_0_;
    let _e3075 = collided_u002e_sroa_u002e_83_u002e_0_;
    let _e3077 = collided_u002e_sroa_u002e_86_u002e_0_;
    let _e3080 = next[0u];
    let _e3084 = (_e1588 > 0f);
    if (_e3041 < _e3043) {
        if _e3084 {
            let _e3100 = uniform_struct_0_0_.f30_.w;
            let _e3101 = u32(_e3100);
            if (_e3101 == 0u) {
            } else {
                let _e3108 = atomicAdd((&atomic_storage_0_3_[2u]), 1u);
                if (_e3108 < _e3101) {
                    let _e3111 = (_e3108 << 3u);
                    storage_0_9_[_e3111] = 1f;
                    storage_0_9_[(_e3111 | 1u)] = _e3065;
                    storage_0_9_[(_e3111 | 2u)] = f32(_e3077);
                    storage_0_9_[(_e3111 | 3u)] = _e3029;
                    storage_0_9_[(_e3111 | 4u)] = _e3031;
                    storage_0_9_[(_e3111 | 5u)] = _e3033;
                    storage_0_9_[(_e3111 | 6u)] = 0f;
                    storage_0_9_[(_e3111 | 7u)] = 0f;
                } else {
                    let _e3150 = atomicAdd((&atomic_storage_0_3_[3u]), 1u);
                }
            }
        }
        let _e3158 = uniform_struct_0_0_.f1_.y;
        let _e3171 = atomicAdd((&atomic_storage_0_3_[u32(_e3158)]), 1u);
        if (_e3171 < _e175) {
            let _e3174 = (_e3171 * 31u);
            storage_0_2_[_e3174] = _e3029;
            storage_0_2_[(_e3174 + 1u)] = _e3031;
            storage_0_2_[(_e3174 + 2u)] = _e3033;
            storage_0_2_[(_e3174 + 3u)] = _e3035;
            storage_0_2_[(_e3174 + 4u)] = _e3037;
            storage_0_2_[(_e3174 + 5u)] = _e3039;
            storage_0_2_[(_e3174 + 6u)] = _e3041;
            storage_0_2_[(_e3174 + 7u)] = _e3043;
            storage_0_2_[(_e3174 + 8u)] = _e3045;
            storage_0_2_[(_e3174 + 9u)] = _e3047;
            storage_0_2_[(_e3174 + 10u)] = _e3049;
            storage_0_2_[(_e3174 + 11u)] = _e3051;
            storage_0_2_[(_e3174 + 12u)] = _e3053;
            storage_0_2_[(_e3174 + 13u)] = _e3055;
            storage_0_2_[(_e3174 + 14u)] = _e3057;
            storage_0_2_[(_e3174 + 15u)] = _e3059;
            storage_0_2_[(_e3174 + 16u)] = _e3061;
            storage_0_2_[(_e3174 + 17u)] = _e3063;
            storage_0_2_[(_e3174 + 18u)] = _e3065;
            storage_0_2_[(_e3174 + 19u)] = _e3067;
            storage_0_2_[(_e3174 + 20u)] = _e3069;
            storage_0_2_[(_e3174 + 21u)] = _e3071;
            storage_0_2_[(_e3174 + 22u)] = _e3073;
            storage_0_2_[(_e3174 + 23u)] = _e3075;
            storage_0_2_[(_e3174 + 24u)] = bitcast<f32>(_e3080);
            storage_0_2_[(_e3174 + 25u)] = _e3019;
            storage_0_2_[(_e3174 + 26u)] = _e3021;
            storage_0_2_[(_e3174 + 27u)] = _e3023;
            storage_0_2_[(_e3174 + 28u)] = _e3025;
            storage_0_2_[(_e3174 + 29u)] = _e3027;
            storage_0_2_[(_e3174 + 30u)] = f32(_e3077);
        }
    } else {
        let _e3313 = uniform_struct_0_0_.f30_.w;
        let _e3314 = u32(_e3313);
        let _e3316 = (_e3314 == 0u);
        if _e3084 {
            if _e3316 {
            } else {
                let _e3321 = atomicAdd((&atomic_storage_0_3_[2u]), 1u);
                if (_e3321 < _e3314) {
                    let _e3324 = (_e3321 << 3u);
                    storage_0_9_[_e3324] = 1f;
                    storage_0_9_[(_e3324 | 1u)] = _e3065;
                    storage_0_9_[(_e3324 | 2u)] = f32(_e3077);
                    storage_0_9_[(_e3324 | 3u)] = _e3029;
                    storage_0_9_[(_e3324 | 4u)] = _e3031;
                    storage_0_9_[(_e3324 | 5u)] = _e3033;
                    storage_0_9_[(_e3324 | 6u)] = 0f;
                    storage_0_9_[(_e3324 | 7u)] = 0f;
                } else {
                    let _e3363 = atomicAdd((&atomic_storage_0_3_[3u]), 1u);
                }
            }
        } else {
            if _e3316 {
            } else {
                let _e3368 = atomicAdd((&atomic_storage_0_3_[2u]), 1u);
                if (_e3368 < _e3314) {
                    let _e3371 = (_e3368 << 3u);
                    storage_0_9_[_e3371] = 0f;
                    storage_0_9_[(_e3371 | 1u)] = _e3065;
                    storage_0_9_[(_e3371 | 2u)] = f32(_e3077);
                    storage_0_9_[(_e3371 | 3u)] = _e3029;
                    storage_0_9_[(_e3371 | 4u)] = _e3031;
                    storage_0_9_[(_e3371 | 5u)] = _e3033;
                    storage_0_9_[(_e3371 | 6u)] = 0f;
                    storage_0_9_[(_e3371 | 7u)] = 0f;
                } else {
                    let _e3410 = atomicAdd((&atomic_storage_0_3_[3u]), 1u);
                }
            }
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
    let _e42 = (_e33 * 31u);
    let _e44 = ((_e33 ^ _e23) * 31u);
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
            if (_e76 == 31u) {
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
            if (_e98 == 31u) {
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
    var _34_: array<u32, 31>;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_16_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_16_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_16_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_direction_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_direction_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_direction_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_offset_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_offset_u002e_sroa_u002e_6_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_offset_u002e_sroa_u002e_9_u002e_0_: f32;
    var desc: array<u32, 42>;

    let _e11 = uniform_struct_0_0_.f0_.y;
    let _e15 = uniform_struct_0_0_.f0_.z;
    let _e19 = uniform_struct_0_0_.f0_.w;
    let _e23 = uniform_struct_0_0_.f27_.x;
    let _e31 = uniform_struct_0_0_.f27_.z;
    let _e39 = uniform_struct_0_0_.f22_.x;
    let _e43 = uniform_struct_0_0_.f22_.y;
    let _e47 = uniform_struct_0_0_.f22_.z;
    if (global_invocation_id_5.x < u32(_e11)) {
    } else {
        return;
    }
    let _e61 = uniform_struct_0_0_.f1_.y;
    let _e74 = atomicAdd((&atomic_storage_0_3_[u32(_e61)]), 0u);
    let _e77 = ((global_invocation_id_5.x + bitcast<u32>(_e23)) + _e74);
    let _e81 = uniform_struct_0_0_.f1_.x;
    if (_e77 < u32(_e81)) {
    } else {
        return;
    }
    let _e97 = (global_invocation_id_5.x + bitcast<u32>(_e15));
    let _e102 = uniform_struct_0_0_.f6_.x;
    let _e106 = uniform_struct_0_0_.f6_.y;
    let _e110 = uniform_struct_0_0_.f6_.z;
    let _e114 = uniform_struct_0_0_.f6_.w;
    let _e118 = uniform_struct_0_0_.f8_.x;
    let _e122 = uniform_struct_0_0_.f8_.y;
    let _e126 = uniform_struct_0_0_.f8_.z;
    let _e134 = uniform_struct_0_0_.f3_.x;
    let _e138 = uniform_struct_0_0_.f3_.y;
    let _e142 = uniform_struct_0_0_.f3_.z;
    let _e146 = uniform_struct_0_0_.f3_.w;
    let _e154 = uniform_struct_0_0_.f2_.y;
    let _e158 = uniform_struct_0_0_.f2_.z;
    let _e162 = uniform_struct_0_0_.f2_.w;
    let _e166 = uniform_struct_0_0_.f9_.x;
    let _e170 = uniform_struct_0_0_.f9_.y;
    let _e174 = uniform_struct_0_0_.f9_.z;
    let _e178 = uniform_struct_0_0_.f9_.w;
    let _e182 = uniform_struct_0_0_.f10_.x;
    let _e186 = uniform_struct_0_0_.f10_.y;
    let _e190 = uniform_struct_0_0_.f10_.z;
    let _e194 = uniform_struct_0_0_.f10_.w;
    let _e198 = uniform_struct_0_0_.f7_.x;
    let _e210 = uniform_struct_0_0_.f7_.w;
    let _e214 = uniform_struct_0_0_.f26_.x;
    let _e218 = uniform_struct_0_0_.f26_.y;
    let _e230 = uniform_struct_0_0_.f28_.x;
    let _e234 = uniform_struct_0_0_.f28_.y;
    let _e238 = uniform_struct_0_0_.f28_.z;
    let _e242 = uniform_struct_0_0_.f28_.w;
    let _e246 = uniform_struct_0_0_.f29_.x;
    let _e262 = uniform_struct_0_0_.f19_.x;
    let _e266 = uniform_struct_0_0_.f19_.y;
    let _e270 = uniform_struct_0_0_.f19_.z;
    let _e274 = uniform_struct_0_0_.f19_.w;
    let _e278 = uniform_struct_0_0_.f20_.x;
    let _e282 = uniform_struct_0_0_.f20_.y;
    desc[(0u + 8u)] = bitcast<u32>(_e19);
    desc[(0u + 9u)] = bitcast<u32>(_e39);
    desc[(0u + 10u)] = bitcast<u32>(_e43);
    desc[(0u + 11u)] = bitcast<u32>(_e47);
    desc[(0u + 12u)] = u32(_e114);
    desc[(0u + 13u)] = bitcast<u32>(_e102);
    desc[(0u + 14u)] = bitcast<u32>(_e106);
    desc[(0u + 15u)] = bitcast<u32>(_e110);
    desc[(0u + 16u)] = bitcast<u32>(_e118);
    desc[(0u + 17u)] = bitcast<u32>(_e122);
    desc[(0u + 18u)] = bitcast<u32>(_e126);
    desc[(0u + 19u)] = bitcast<u32>(_e162);
    desc[(0u + 20u)] = bitcast<u32>(_e134);
    desc[(0u + 21u)] = bitcast<u32>(_e138);
    desc[(0u + 22u)] = bitcast<u32>(_e154);
    desc[(0u + 23u)] = bitcast<u32>(_e158);
    desc[(0u + 24u)] = bitcast<u32>(_e142);
    desc[(0u + 25u)] = bitcast<u32>(_e146);
    desc[0u] = bitcast<u32>(_e166);
    desc[(0u + 1u)] = bitcast<u32>(_e170);
    desc[(0u + 2u)] = bitcast<u32>(_e174);
    desc[(0u + 3u)] = bitcast<u32>(_e178);
    desc[(0u + 4u)] = bitcast<u32>(_e182);
    desc[(0u + 5u)] = bitcast<u32>(_e186);
    desc[(0u + 6u)] = bitcast<u32>(_e190);
    desc[(0u + 7u)] = bitcast<u32>(_e194);
    desc[(0u + 26u)] = bitcast<u32>(_e210);
    desc[(0u + 27u)] = bitcast<u32>(_e198);
    desc[(0u + 28u)] = bitcast<u32>(_e214);
    desc[(0u + 29u)] = bitcast<u32>(_e218);
    desc[(0u + 30u)] = bitcast<u32>(_e230);
    desc[(0u + 31u)] = bitcast<u32>(_e234);
    desc[(0u + 32u)] = bitcast<u32>(_e246);
    desc[(0u + 33u)] = bitcast<u32>(_e238);
    desc[(0u + 34u)] = bitcast<u32>(_e242);
    desc[(0u + 35u)] = bitcast<u32>(_e262);
    desc[(0u + 36u)] = bitcast<u32>(_e266);
    desc[(0u + 37u)] = bitcast<u32>(_e270);
    desc[(0u + 38u)] = bitcast<u32>(_e274);
    desc[(0u + 39u)] = bitcast<u32>(_e278);
    desc[(0u + 40u)] = bitcast<u32>(_e282);
    desc[(0u + 41u)] = u32(_e31);
    let _e499 = (_e77 * 31u);
    let _e504 = desc[(0u + 8u)];
    let _e506 = (_e97 << 4u);
    let _e508 = (_e506 + 2654435769u);
    let _e513 = (((_e508 >> 16u) ^ _e508) * 2146121005u);
    let _e518 = (((_e513 >> 15u) ^ _e513) * 2221713035u);
    let _e522 = (((_e518 >> 16u) ^ _e518) ^ _e504);
    let _e527 = (((_e522 >> 16u) ^ _e522) * 2146121005u);
    let _e532 = (((_e527 >> 15u) ^ _e527) * 2221713035u);
    let _e540 = (f32(((_e532 >> 24u) ^ (_e532 >> 8u))) * 0.000000059604645f);
    let _e542 = (_e506 + 2654435770u);
    let _e547 = (((_e542 >> 16u) ^ _e542) * 2146121005u);
    let _e552 = (((_e547 >> 15u) ^ _e547) * 2221713035u);
    let _e556 = (((_e552 >> 16u) ^ _e552) ^ _e504);
    let _e561 = (((_e556 >> 16u) ^ _e556) * 2146121005u);
    let _e566 = (((_e561 >> 15u) ^ _e561) * 2221713035u);
    let _e574 = (f32(((_e566 >> 24u) ^ (_e566 >> 8u))) * 0.000000059604645f);
    let _e576 = (_e506 + 2654435771u);
    let _e581 = (((_e576 >> 16u) ^ _e576) * 2146121005u);
    let _e586 = (((_e581 >> 15u) ^ _e581) * 2221713035u);
    let _e590 = (((_e586 >> 16u) ^ _e586) ^ _e504);
    let _e595 = (((_e590 >> 16u) ^ _e590) * 2146121005u);
    let _e600 = (((_e595 >> 15u) ^ _e595) * 2221713035u);
    let _e608 = (f32(((_e600 >> 24u) ^ (_e600 >> 8u))) * 0.000000059604645f);
    let _e610 = (_e506 + 2654435772u);
    let _e615 = (((_e610 >> 16u) ^ _e610) * 2146121005u);
    let _e620 = (((_e615 >> 15u) ^ _e615) * 2221713035u);
    let _e624 = (((_e620 >> 16u) ^ _e620) ^ _e504);
    let _e629 = (((_e624 >> 16u) ^ _e624) * 2146121005u);
    let _e634 = (((_e629 >> 15u) ^ _e629) * 2221713035u);
    let _e642 = (f32(((_e634 >> 24u) ^ (_e634 >> 8u))) * 0.000000059604645f);
    let _e647 = desc[(0u + 12u)];
    let _e652 = desc[(0u + 13u)];
    let _e653 = bitcast<f32>(_e652);
    switch _e647 {
        case 1u: {
            let _e657 = ((_e540 * 2f) + -1f);
            let _e661 = ((_e574 * 2f) + -1f);
            let _e665 = ((_e608 * 2f) + -1f);
            if (((_e665 * _e665) + ((_e657 * _e657) + (_e661 * _e661))) > 0.000000000001f) {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_16_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e657, _e661, _e665)).x;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_16_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e657, _e661, _e665)).y;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_16_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e657, _e661, _e665)).z;
            } else {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_16_u002e_sroa_u002e_0_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_16_u002e_sroa_u002e_5_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_16_u002e_sroa_u002e_7_u002e_0_ = 0f;
            }
            let _e692 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_16_u002e_sroa_u002e_0_u002e_0_;
            let _e694 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_16_u002e_sroa_u002e_5_u002e_0_;
            let _e696 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_16_u002e_sroa_u002e_7_u002e_0_;
            let _e697 = (_e653 * _e642);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = (_e697 * _e696);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = (_e697 * _e694);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e697 * _e692);
        }
        case 2u: {
            let _e708 = desc[(0u + 15u)];
            let _e714 = desc[(0u + 14u)];
            let _e717 = (_e506 + 2654435774u);
            let _e722 = (((_e717 >> 16u) ^ _e717) * 2146121005u);
            let _e727 = (((_e722 >> 15u) ^ _e722) * 2221713035u);
            let _e731 = (((_e727 >> 16u) ^ _e727) ^ _e504);
            let _e736 = (((_e731 >> 16u) ^ _e731) * 2146121005u);
            let _e741 = (((_e736 >> 15u) ^ _e736) * 2221713035u);
            let _e751 = (_e506 + 2654435773u);
            let _e756 = (((_e751 >> 16u) ^ _e751) * 2146121005u);
            let _e761 = (((_e756 >> 15u) ^ _e756) * 2221713035u);
            let _e765 = (((_e761 >> 16u) ^ _e761) ^ _e504);
            let _e770 = (((_e765 >> 16u) ^ _e765) * 2146121005u);
            let _e775 = (((_e770 >> 15u) ^ _e770) * 2221713035u);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = ((((f32(((_e741 >> 24u) ^ (_e741 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e708));
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = ((((f32(((_e775 >> 24u) ^ (_e775 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e714));
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e653 * ((_e642 * 2f) + -1f));
        }
        default: {
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    }
    let _e809 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_offset_u002e_sroa_u002e_9_u002e_0_;
    let _e811 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_offset_u002e_sroa_u002e_6_u002e_0_;
    let _e813 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_offset_u002e_sroa_u002e_0_u002e_0_;
    let _e830 = desc[(0u + 19u)];
    let _e833 = (1f - bitcast<f32>(_e830));
    let _e838 = desc[(0u + 16u)];
    let _e844 = desc[(0u + 17u)];
    let _e850 = desc[(0u + 18u)];
    let _e855 = (bitcast<f32>(_e838) + (((_e540 * 2f) + -1f) * _e833));
    let _e856 = (bitcast<f32>(_e844) + (((_e574 * 2f) + -1f) * _e833));
    let _e857 = ((((_e608 * 2f) + -1f) * _e833) + bitcast<f32>(_e850));
    if ((((_e855 * _e855) + (_e856 * _e856)) + (_e857 * _e857)) > 0.000000000001f) {
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e855, _e856, _e857)).x;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e855, _e856, _e857)).y;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e855, _e856, _e857)).z;
    } else {
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = 0f;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = 0f;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = 0f;
    }
    let _e884 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_direction_u002e_sroa_u002e_0_u002e_0_;
    let _e886 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_direction_u002e_sroa_u002e_5_u002e_0_;
    let _e888 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_140_u002e_direction_u002e_sroa_u002e_7_u002e_0_;
    let _e890 = (_e506 + 2654435778u);
    let _e895 = (((_e890 >> 16u) ^ _e890) * 2146121005u);
    let _e900 = (((_e895 >> 15u) ^ _e895) * 2221713035u);
    let _e904 = (((_e900 >> 16u) ^ _e900) ^ _e504);
    let _e909 = (((_e904 >> 16u) ^ _e904) * 2146121005u);
    let _e914 = (((_e909 >> 15u) ^ _e909) * 2221713035u);
    let _e924 = (_e506 + 2654435777u);
    let _e929 = (((_e924 >> 16u) ^ _e924) * 2146121005u);
    let _e934 = (((_e929 >> 15u) ^ _e929) * 2221713035u);
    let _e938 = (((_e934 >> 16u) ^ _e934) ^ _e504);
    let _e943 = (((_e938 >> 16u) ^ _e938) * 2146121005u);
    let _e948 = (((_e943 >> 15u) ^ _e943) * 2221713035u);
    let _e958 = (_e506 + 2654435776u);
    let _e963 = (((_e958 >> 16u) ^ _e958) * 2146121005u);
    let _e968 = (((_e963 >> 15u) ^ _e963) * 2221713035u);
    let _e972 = (((_e968 >> 16u) ^ _e968) ^ _e504);
    let _e977 = (((_e972 >> 16u) ^ _e972) * 2146121005u);
    let _e982 = (((_e977 >> 15u) ^ _e977) * 2221713035u);
    let _e992 = (_e506 + 2654435775u);
    let _e997 = (((_e992 >> 16u) ^ _e992) * 2146121005u);
    let _e1002 = (((_e997 >> 15u) ^ _e997) * 2221713035u);
    let _e1006 = (((_e1002 >> 16u) ^ _e1002) ^ _e504);
    let _e1011 = (((_e1006 >> 16u) ^ _e1006) * 2146121005u);
    let _e1016 = (((_e1011 >> 15u) ^ _e1011) * 2221713035u);
    let _e1029 = desc[(0u + 20u)];
    let _e1035 = desc[(0u + 21u)];
    let _e1037 = mix(bitcast<f32>(_e1029), bitcast<f32>(_e1035), (f32(((_e1016 >> 24u) ^ (_e1016 >> 8u))) * 0.000000059604645f));
    let _e1042 = desc[(0u + 22u)];
    let _e1048 = desc[(0u + 23u)];
    let _e1055 = desc[(0u + 29u)];
    let _e1056 = bitcast<f32>(_e1055);
    let _e1067 = desc[(0u + 9u)];
    let _e1073 = desc[(0u + 10u)];
    let _e1079 = desc[(0u + 11u)];
    let _e1081 = (_e813 + bitcast<f32>(_e1067));
    let _e1082 = (_e811 + bitcast<f32>(_e1073));
    let _e1083 = (_e809 + bitcast<f32>(_e1079));
    let _e1091 = desc[(0u + 24u)];
    let _e1097 = desc[(0u + 25u)];
    let _e1101 = desc[0u];
    let _e1107 = desc[(0u + 1u)];
    let _e1113 = desc[(0u + 2u)];
    let _e1119 = desc[(0u + 3u)];
    let _e1125 = desc[(0u + 4u)];
    let _e1131 = desc[(0u + 5u)];
    let _e1137 = desc[(0u + 6u)];
    let _e1143 = desc[(0u + 7u)];
    let _e1149 = desc[(0u + 35u)];
    let _e1155 = desc[(0u + 36u)];
    let _e1161 = desc[(0u + 37u)];
    let _e1167 = desc[(0u + 38u)];
    let _e1173 = desc[(0u + 39u)];
    let _e1179 = desc[(0u + 40u)];
    let _e1192 = desc[(0u + 26u)];
    let _e1198 = desc[(0u + 27u)];
    let _e1204 = desc[(0u + 28u)];
    let _e1211 = desc[(0u + 30u)];
    let _e1217 = desc[(0u + 31u)];
    let _e1223 = desc[(0u + 32u)];
    let _e1229 = desc[(0u + 33u)];
    let _e1235 = desc[(0u + 34u)];
    let _e1241 = desc[(0u + 41u)];
    _34_[(0u + 6u)] = bitcast<u32>(_e1081);
    _34_[(0u + 7u)] = bitcast<u32>(_e1082);
    _34_[(0u + 8u)] = bitcast<u32>(_e1083);
    _34_[(0u + 9u)] = bitcast<u32>((_e884 * _e1037));
    _34_[(0u + 10u)] = bitcast<u32>((_e886 * _e1037));
    _34_[(0u + 11u)] = bitcast<u32>((_e888 * _e1037));
    _34_[(0u + 12u)] = bitcast<u32>(0f);
    _34_[(0u + 13u)] = bitcast<u32>(mix(bitcast<f32>(_e1042), bitcast<f32>(_e1048), (f32(((_e982 >> 24u) ^ (_e982 >> 8u))) * 0.000000059604645f)));
    _34_[(0u + 14u)] = bitcast<u32>(bitcast<f32>(_e1091));
    _34_[(0u + 15u)] = bitcast<u32>(bitcast<f32>(_e1097));
    _34_[(0u + 16u)] = bitcast<u32>(bitcast<f32>(_e1101));
    _34_[(0u + 17u)] = bitcast<u32>(bitcast<f32>(_e1107));
    _34_[(0u + 18u)] = bitcast<u32>(bitcast<f32>(_e1113));
    _34_[(0u + 19u)] = bitcast<u32>(bitcast<f32>(_e1119));
    _34_[(0u + 20u)] = bitcast<u32>(bitcast<f32>(_e1125));
    _34_[(0u + 21u)] = bitcast<u32>(bitcast<f32>(_e1131));
    _34_[(0u + 22u)] = bitcast<u32>(bitcast<f32>(_e1137));
    _34_[(0u + 23u)] = bitcast<u32>(bitcast<f32>(_e1143));
    _34_[(0u + 24u)] = _e97;
    _34_[(0u + 25u)] = bitcast<u32>(-(dot(vec3<f32>((_e1081 - bitcast<f32>(_e1149)), (_e1082 - bitcast<f32>(_e1155)), (_e1083 - bitcast<f32>(_e1161))), vec3<f32>(bitcast<f32>(_e1167), bitcast<f32>(_e1173), bitcast<f32>(_e1179)))));
    _34_[(0u + 26u)] = bitcast<u32>(bitcast<f32>(_e1192));
    _34_[(0u + 27u)] = bitcast<u32>(bitcast<f32>(_e1198));
    _34_[(0u + 28u)] = bitcast<u32>(select(0f, ((f32(((_e948 >> 24u) ^ (_e948 >> 8u))) * 0.000000059604645f) * 6.2831855f), (_e1056 > 0f)));
    _34_[(0u + 29u)] = bitcast<u32>(mix(bitcast<f32>(_e1204), _e1056, (f32(((_e914 >> 24u) ^ (_e914 >> 8u))) * 0.000000059604645f)));
    _34_[0u] = bitcast<u32>(0f);
    _34_[(0u + 1u)] = bitcast<u32>(bitcast<f32>(_e1211));
    _34_[(0u + 2u)] = bitcast<u32>(bitcast<f32>(_e1217));
    _34_[(0u + 3u)] = bitcast<u32>(bitcast<f32>(_e1223));
    _34_[(0u + 4u)] = bitcast<u32>(bitcast<f32>(_e1229));
    _34_[(0u + 5u)] = bitcast<u32>(bitcast<f32>(_e1235));
    _34_[(0u + 30u)] = _e1241;
    let _e1399 = _34_[(0u + 6u)];
    storage_0_2_[_e499] = bitcast<f32>(_e1399);
    let _e1409 = _34_[(0u + 7u)];
    storage_0_2_[(_e499 + 1u)] = bitcast<f32>(_e1409);
    let _e1419 = _34_[(0u + 8u)];
    storage_0_2_[(_e499 + 2u)] = bitcast<f32>(_e1419);
    let _e1429 = _34_[(0u + 9u)];
    storage_0_2_[(_e499 + 3u)] = bitcast<f32>(_e1429);
    let _e1439 = _34_[(0u + 10u)];
    storage_0_2_[(_e499 + 4u)] = bitcast<f32>(_e1439);
    let _e1449 = _34_[(0u + 11u)];
    storage_0_2_[(_e499 + 5u)] = bitcast<f32>(_e1449);
    let _e1459 = _34_[(0u + 12u)];
    storage_0_2_[(_e499 + 6u)] = bitcast<f32>(_e1459);
    let _e1469 = _34_[(0u + 13u)];
    storage_0_2_[(_e499 + 7u)] = bitcast<f32>(_e1469);
    let _e1479 = _34_[(0u + 14u)];
    storage_0_2_[(_e499 + 8u)] = bitcast<f32>(_e1479);
    let _e1489 = _34_[(0u + 15u)];
    storage_0_2_[(_e499 + 9u)] = bitcast<f32>(_e1489);
    let _e1499 = _34_[(0u + 16u)];
    storage_0_2_[(_e499 + 10u)] = bitcast<f32>(_e1499);
    let _e1509 = _34_[(0u + 17u)];
    storage_0_2_[(_e499 + 11u)] = bitcast<f32>(_e1509);
    let _e1519 = _34_[(0u + 18u)];
    storage_0_2_[(_e499 + 12u)] = bitcast<f32>(_e1519);
    let _e1529 = _34_[(0u + 19u)];
    storage_0_2_[(_e499 + 13u)] = bitcast<f32>(_e1529);
    let _e1539 = _34_[(0u + 20u)];
    storage_0_2_[(_e499 + 14u)] = bitcast<f32>(_e1539);
    let _e1549 = _34_[(0u + 21u)];
    storage_0_2_[(_e499 + 15u)] = bitcast<f32>(_e1549);
    let _e1559 = _34_[(0u + 22u)];
    storage_0_2_[(_e499 + 16u)] = bitcast<f32>(_e1559);
    let _e1569 = _34_[(0u + 23u)];
    storage_0_2_[(_e499 + 17u)] = bitcast<f32>(_e1569);
    let _e1579 = _34_[(0u + 24u)];
    storage_0_2_[(_e499 + 18u)] = bitcast<f32>(_e1579);
    let _e1589 = _34_[(0u + 25u)];
    storage_0_2_[(_e499 + 19u)] = bitcast<f32>(_e1589);
    let _e1599 = _34_[(0u + 26u)];
    storage_0_2_[(_e499 + 20u)] = bitcast<f32>(_e1599);
    let _e1609 = _34_[(0u + 27u)];
    storage_0_2_[(_e499 + 21u)] = bitcast<f32>(_e1609);
    let _e1619 = _34_[(0u + 28u)];
    storage_0_2_[(_e499 + 22u)] = bitcast<f32>(_e1619);
    let _e1629 = _34_[(0u + 29u)];
    storage_0_2_[(_e499 + 23u)] = bitcast<f32>(_e1629);
    let _e1637 = _34_[0u];
    storage_0_2_[(_e499 + 24u)] = bitcast<f32>(_e1637);
    let _e1647 = _34_[(0u + 1u)];
    storage_0_2_[(_e499 + 25u)] = bitcast<f32>(_e1647);
    let _e1657 = _34_[(0u + 2u)];
    storage_0_2_[(_e499 + 26u)] = bitcast<f32>(_e1657);
    let _e1667 = _34_[(0u + 3u)];
    storage_0_2_[(_e499 + 27u)] = bitcast<f32>(_e1667);
    let _e1677 = _34_[(0u + 4u)];
    storage_0_2_[(_e499 + 28u)] = bitcast<f32>(_e1677);
    let _e1687 = _34_[(0u + 5u)];
    storage_0_2_[(_e499 + 29u)] = bitcast<f32>(_e1687);
    let _e1697 = _34_[(0u + 30u)];
    storage_0_2_[(_e499 + 30u)] = f32(_e1697);
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_subevents(@builtin(global_invocation_id) global_invocation_id_6: vec3<u32>) {
    var _30_: array<u32, 31>;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_6_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_9_u002e_0_: f32;
    var desc_1: array<u32, 42>;
    var index_u002e_sroa_u002e_0_u002e_0_: u32;

    let _e7 = uniform_struct_0_0_.f30_.x;
    let _e11 = uniform_struct_0_0_.f30_.y;
    let _e15 = uniform_struct_0_0_.f30_.z;
    let _e19 = uniform_struct_0_0_.f30_.w;
    let _e23 = uniform_struct_0_0_.f31_.x;
    let _e41 = atomicAdd((&atomic_storage_0_3_[2u]), 0u);
    if (global_invocation_id_6.x < min(_e41, u32(_e19))) {
    } else {
        return;
    }
    let _e45 = (global_invocation_id_6.x << 3u);
    let _e48 = storage_0_9_[_e45];
    let _e53 = storage_0_9_[(_e45 | 2u)];
    let _e59 = storage_0_9_[(_e45 | 1u)];
    let _e60 = bitcast<u32>(_e59);
    let _e65 = storage_0_9_[(_e45 | 3u)];
    let _e70 = storage_0_9_[(_e45 | 4u)];
    let _e75 = storage_0_9_[(_e45 | 5u)];
    let _e77 = u32(_e15);
    let _e78 = u32(_e23);
    if (u32(_e53) == u32(_e7)) {
    } else {
        return;
    }
    if (((1u << (u32(_e48) & 31u)) & u32(_e11)) == 0u) {
        return;
    }
    let _e96 = uniform_struct_0_0_.f27_.y;
    let _e121 = uniform_struct_0_0_.f0_.w;
    let _e127 = uniform_struct_0_0_.f1_.x;
    let _e143 = ((_e78 * 2654435769u) ^ _e60);
    let _e148 = (((_e143 >> 16u) ^ _e143) * 2146121005u);
    let _e153 = (((_e148 >> 15u) ^ _e148) * 2221713035u);
    if (_e77 == 0u) {
        return;
    }
    index_u002e_sroa_u002e_0_u002e_0_ = 0u;
    loop {
        let _e304 = index_u002e_sroa_u002e_0_u002e_0_;
        let _e312 = uniform_struct_0_0_.f1_.y;
        let _e325 = atomicAdd((&atomic_storage_0_3_[u32(_e312)]), 1u);
        let _e326 = (_e325 + bitcast<u32>(_e96));
        if (_e326 < u32(_e127)) {
            let _e331 = uniform_struct_0_0_.f6_.x;
            let _e335 = uniform_struct_0_0_.f6_.y;
            let _e339 = uniform_struct_0_0_.f6_.z;
            let _e343 = uniform_struct_0_0_.f6_.w;
            let _e347 = uniform_struct_0_0_.f8_.x;
            let _e351 = uniform_struct_0_0_.f8_.y;
            let _e355 = uniform_struct_0_0_.f8_.z;
            let _e363 = uniform_struct_0_0_.f3_.x;
            let _e367 = uniform_struct_0_0_.f3_.y;
            let _e371 = uniform_struct_0_0_.f3_.z;
            let _e375 = uniform_struct_0_0_.f3_.w;
            let _e383 = uniform_struct_0_0_.f2_.y;
            let _e387 = uniform_struct_0_0_.f2_.z;
            let _e391 = uniform_struct_0_0_.f2_.w;
            let _e395 = uniform_struct_0_0_.f9_.x;
            let _e399 = uniform_struct_0_0_.f9_.y;
            let _e403 = uniform_struct_0_0_.f9_.z;
            let _e407 = uniform_struct_0_0_.f9_.w;
            let _e411 = uniform_struct_0_0_.f10_.x;
            let _e415 = uniform_struct_0_0_.f10_.y;
            let _e419 = uniform_struct_0_0_.f10_.z;
            let _e423 = uniform_struct_0_0_.f10_.w;
            let _e427 = uniform_struct_0_0_.f7_.x;
            let _e439 = uniform_struct_0_0_.f7_.w;
            let _e443 = uniform_struct_0_0_.f26_.x;
            let _e447 = uniform_struct_0_0_.f26_.y;
            let _e459 = uniform_struct_0_0_.f28_.x;
            let _e463 = uniform_struct_0_0_.f28_.y;
            let _e467 = uniform_struct_0_0_.f28_.z;
            let _e471 = uniform_struct_0_0_.f28_.w;
            let _e475 = uniform_struct_0_0_.f29_.x;
            let _e491 = uniform_struct_0_0_.f19_.x;
            let _e495 = uniform_struct_0_0_.f19_.y;
            let _e499 = uniform_struct_0_0_.f19_.z;
            let _e503 = uniform_struct_0_0_.f19_.w;
            let _e507 = uniform_struct_0_0_.f20_.x;
            let _e511 = uniform_struct_0_0_.f20_.y;
            desc_1[(0u + 8u)] = (bitcast<u32>(_e121) ^ _e60);
            desc_1[(0u + 9u)] = bitcast<u32>(_e65);
            desc_1[(0u + 10u)] = bitcast<u32>(_e70);
            desc_1[(0u + 11u)] = bitcast<u32>(_e75);
            desc_1[(0u + 12u)] = u32(_e343);
            desc_1[(0u + 13u)] = bitcast<u32>(_e331);
            desc_1[(0u + 14u)] = bitcast<u32>(_e335);
            desc_1[(0u + 15u)] = bitcast<u32>(_e339);
            desc_1[(0u + 16u)] = bitcast<u32>(_e347);
            desc_1[(0u + 17u)] = bitcast<u32>(_e351);
            desc_1[(0u + 18u)] = bitcast<u32>(_e355);
            desc_1[(0u + 19u)] = bitcast<u32>(_e391);
            desc_1[(0u + 20u)] = bitcast<u32>(_e363);
            desc_1[(0u + 21u)] = bitcast<u32>(_e367);
            desc_1[(0u + 22u)] = bitcast<u32>(_e383);
            desc_1[(0u + 23u)] = bitcast<u32>(_e387);
            desc_1[(0u + 24u)] = bitcast<u32>(_e371);
            desc_1[(0u + 25u)] = bitcast<u32>(_e375);
            desc_1[0u] = bitcast<u32>(_e395);
            desc_1[(0u + 1u)] = bitcast<u32>(_e399);
            desc_1[(0u + 2u)] = bitcast<u32>(_e403);
            desc_1[(0u + 3u)] = bitcast<u32>(_e407);
            desc_1[(0u + 4u)] = bitcast<u32>(_e411);
            desc_1[(0u + 5u)] = bitcast<u32>(_e415);
            desc_1[(0u + 6u)] = bitcast<u32>(_e419);
            desc_1[(0u + 7u)] = bitcast<u32>(_e423);
            desc_1[(0u + 26u)] = bitcast<u32>(_e439);
            desc_1[(0u + 27u)] = bitcast<u32>(_e427);
            desc_1[(0u + 28u)] = bitcast<u32>(_e443);
            desc_1[(0u + 29u)] = bitcast<u32>(_e447);
            desc_1[(0u + 30u)] = bitcast<u32>(_e459);
            desc_1[(0u + 31u)] = bitcast<u32>(_e463);
            desc_1[(0u + 32u)] = bitcast<u32>(_e475);
            desc_1[(0u + 33u)] = bitcast<u32>(_e467);
            desc_1[(0u + 34u)] = bitcast<u32>(_e471);
            desc_1[(0u + 35u)] = bitcast<u32>(_e491);
            desc_1[(0u + 36u)] = bitcast<u32>(_e495);
            desc_1[(0u + 37u)] = bitcast<u32>(_e499);
            desc_1[(0u + 38u)] = bitcast<u32>(_e503);
            desc_1[(0u + 39u)] = bitcast<u32>(_e507);
            desc_1[(0u + 40u)] = bitcast<u32>(_e511);
            desc_1[(0u + 41u)] = _e78;
            let _e645 = (_e326 * 31u);
            let _e646 = (_e304 + ((_e153 >> 16u) ^ _e153));
            let _e651 = desc_1[(0u + 8u)];
            let _e653 = (_e646 << 4u);
            let _e655 = (_e653 + 2654435769u);
            let _e660 = (((_e655 >> 16u) ^ _e655) * 2146121005u);
            let _e665 = (((_e660 >> 15u) ^ _e660) * 2221713035u);
            let _e669 = (((_e665 >> 16u) ^ _e665) ^ _e651);
            let _e674 = (((_e669 >> 16u) ^ _e669) * 2146121005u);
            let _e679 = (((_e674 >> 15u) ^ _e674) * 2221713035u);
            let _e687 = (f32(((_e679 >> 24u) ^ (_e679 >> 8u))) * 0.000000059604645f);
            let _e689 = (_e653 + 2654435770u);
            let _e694 = (((_e689 >> 16u) ^ _e689) * 2146121005u);
            let _e699 = (((_e694 >> 15u) ^ _e694) * 2221713035u);
            let _e703 = (((_e699 >> 16u) ^ _e699) ^ _e651);
            let _e708 = (((_e703 >> 16u) ^ _e703) * 2146121005u);
            let _e713 = (((_e708 >> 15u) ^ _e708) * 2221713035u);
            let _e721 = (f32(((_e713 >> 24u) ^ (_e713 >> 8u))) * 0.000000059604645f);
            let _e723 = (_e653 + 2654435771u);
            let _e728 = (((_e723 >> 16u) ^ _e723) * 2146121005u);
            let _e733 = (((_e728 >> 15u) ^ _e728) * 2221713035u);
            let _e737 = (((_e733 >> 16u) ^ _e733) ^ _e651);
            let _e742 = (((_e737 >> 16u) ^ _e737) * 2146121005u);
            let _e747 = (((_e742 >> 15u) ^ _e742) * 2221713035u);
            let _e755 = (f32(((_e747 >> 24u) ^ (_e747 >> 8u))) * 0.000000059604645f);
            let _e757 = (_e653 + 2654435772u);
            let _e762 = (((_e757 >> 16u) ^ _e757) * 2146121005u);
            let _e767 = (((_e762 >> 15u) ^ _e762) * 2221713035u);
            let _e771 = (((_e767 >> 16u) ^ _e767) ^ _e651);
            let _e776 = (((_e771 >> 16u) ^ _e771) * 2146121005u);
            let _e781 = (((_e776 >> 15u) ^ _e776) * 2221713035u);
            let _e789 = (f32(((_e781 >> 24u) ^ (_e781 >> 8u))) * 0.000000059604645f);
            let _e794 = desc_1[(0u + 12u)];
            let _e799 = desc_1[(0u + 13u)];
            let _e800 = bitcast<f32>(_e799);
            switch _e794 {
                case 1u: {
                    let _e804 = ((_e687 * 2f) + -1f);
                    let _e808 = ((_e721 * 2f) + -1f);
                    let _e812 = ((_e755 * 2f) + -1f);
                    if (((_e812 * _e812) + ((_e804 * _e804) + (_e808 * _e808))) > 0.000000000001f) {
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e804, _e808, _e812)).x;
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e804, _e808, _e812)).y;
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e804, _e808, _e812)).z;
                    } else {
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_7_u002e_0_ = 0f;
                    }
                    let _e839 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_0_u002e_0_;
                    let _e841 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_5_u002e_0_;
                    let _e843 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_7_u002e_0_;
                    let _e844 = (_e800 * _e789);
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = (_e844 * _e843);
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = (_e844 * _e841);
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e844 * _e839);
                }
                case 2u: {
                    let _e855 = desc_1[(0u + 15u)];
                    let _e861 = desc_1[(0u + 14u)];
                    let _e864 = (_e653 + 2654435774u);
                    let _e869 = (((_e864 >> 16u) ^ _e864) * 2146121005u);
                    let _e874 = (((_e869 >> 15u) ^ _e869) * 2221713035u);
                    let _e878 = (((_e874 >> 16u) ^ _e874) ^ _e651);
                    let _e883 = (((_e878 >> 16u) ^ _e878) * 2146121005u);
                    let _e888 = (((_e883 >> 15u) ^ _e883) * 2221713035u);
                    let _e898 = (_e653 + 2654435773u);
                    let _e903 = (((_e898 >> 16u) ^ _e898) * 2146121005u);
                    let _e908 = (((_e903 >> 15u) ^ _e903) * 2221713035u);
                    let _e912 = (((_e908 >> 16u) ^ _e908) ^ _e651);
                    let _e917 = (((_e912 >> 16u) ^ _e912) * 2146121005u);
                    let _e922 = (((_e917 >> 15u) ^ _e917) * 2221713035u);
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = ((((f32(((_e888 >> 24u) ^ (_e888 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e855));
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = ((((f32(((_e922 >> 24u) ^ (_e922 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e861));
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e800 * ((_e789 * 2f) + -1f));
                }
                default: {
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = 0f;
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = 0f;
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
            }
            let _e956 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_9_u002e_0_;
            let _e958 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_6_u002e_0_;
            let _e960 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_0_u002e_0_;
            let _e977 = desc_1[(0u + 19u)];
            let _e980 = (1f - bitcast<f32>(_e977));
            let _e985 = desc_1[(0u + 16u)];
            let _e991 = desc_1[(0u + 17u)];
            let _e997 = desc_1[(0u + 18u)];
            let _e1002 = (bitcast<f32>(_e985) + (((_e687 * 2f) + -1f) * _e980));
            let _e1003 = (bitcast<f32>(_e991) + (((_e721 * 2f) + -1f) * _e980));
            let _e1004 = ((((_e755 * 2f) + -1f) * _e980) + bitcast<f32>(_e997));
            if ((((_e1002 * _e1002) + (_e1003 * _e1003)) + (_e1004 * _e1004)) > 0.000000000001f) {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e1002, _e1003, _e1004)).x;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e1002, _e1003, _e1004)).y;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e1002, _e1003, _e1004)).z;
            } else {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = 0f;
            }
            let _e1031 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_0_u002e_0_;
            let _e1033 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_5_u002e_0_;
            let _e1035 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_7_u002e_0_;
            let _e1037 = (_e653 + 2654435778u);
            let _e1042 = (((_e1037 >> 16u) ^ _e1037) * 2146121005u);
            let _e1047 = (((_e1042 >> 15u) ^ _e1042) * 2221713035u);
            let _e1051 = (((_e1047 >> 16u) ^ _e1047) ^ _e651);
            let _e1056 = (((_e1051 >> 16u) ^ _e1051) * 2146121005u);
            let _e1061 = (((_e1056 >> 15u) ^ _e1056) * 2221713035u);
            let _e1071 = (_e653 + 2654435777u);
            let _e1076 = (((_e1071 >> 16u) ^ _e1071) * 2146121005u);
            let _e1081 = (((_e1076 >> 15u) ^ _e1076) * 2221713035u);
            let _e1085 = (((_e1081 >> 16u) ^ _e1081) ^ _e651);
            let _e1090 = (((_e1085 >> 16u) ^ _e1085) * 2146121005u);
            let _e1095 = (((_e1090 >> 15u) ^ _e1090) * 2221713035u);
            let _e1105 = (_e653 + 2654435776u);
            let _e1110 = (((_e1105 >> 16u) ^ _e1105) * 2146121005u);
            let _e1115 = (((_e1110 >> 15u) ^ _e1110) * 2221713035u);
            let _e1119 = (((_e1115 >> 16u) ^ _e1115) ^ _e651);
            let _e1124 = (((_e1119 >> 16u) ^ _e1119) * 2146121005u);
            let _e1129 = (((_e1124 >> 15u) ^ _e1124) * 2221713035u);
            let _e1139 = (_e653 + 2654435775u);
            let _e1144 = (((_e1139 >> 16u) ^ _e1139) * 2146121005u);
            let _e1149 = (((_e1144 >> 15u) ^ _e1144) * 2221713035u);
            let _e1153 = (((_e1149 >> 16u) ^ _e1149) ^ _e651);
            let _e1158 = (((_e1153 >> 16u) ^ _e1153) * 2146121005u);
            let _e1163 = (((_e1158 >> 15u) ^ _e1158) * 2221713035u);
            let _e1176 = desc_1[(0u + 20u)];
            let _e1182 = desc_1[(0u + 21u)];
            let _e1184 = mix(bitcast<f32>(_e1176), bitcast<f32>(_e1182), (f32(((_e1163 >> 24u) ^ (_e1163 >> 8u))) * 0.000000059604645f));
            let _e1189 = desc_1[(0u + 22u)];
            let _e1195 = desc_1[(0u + 23u)];
            let _e1202 = desc_1[(0u + 29u)];
            let _e1203 = bitcast<f32>(_e1202);
            let _e1214 = desc_1[(0u + 9u)];
            let _e1220 = desc_1[(0u + 10u)];
            let _e1226 = desc_1[(0u + 11u)];
            let _e1228 = (_e960 + bitcast<f32>(_e1214));
            let _e1229 = (_e958 + bitcast<f32>(_e1220));
            let _e1230 = (_e956 + bitcast<f32>(_e1226));
            let _e1238 = desc_1[(0u + 24u)];
            let _e1244 = desc_1[(0u + 25u)];
            let _e1248 = desc_1[0u];
            let _e1254 = desc_1[(0u + 1u)];
            let _e1260 = desc_1[(0u + 2u)];
            let _e1266 = desc_1[(0u + 3u)];
            let _e1272 = desc_1[(0u + 4u)];
            let _e1278 = desc_1[(0u + 5u)];
            let _e1284 = desc_1[(0u + 6u)];
            let _e1290 = desc_1[(0u + 7u)];
            let _e1296 = desc_1[(0u + 35u)];
            let _e1302 = desc_1[(0u + 36u)];
            let _e1308 = desc_1[(0u + 37u)];
            let _e1314 = desc_1[(0u + 38u)];
            let _e1320 = desc_1[(0u + 39u)];
            let _e1326 = desc_1[(0u + 40u)];
            let _e1339 = desc_1[(0u + 26u)];
            let _e1345 = desc_1[(0u + 27u)];
            let _e1351 = desc_1[(0u + 28u)];
            let _e1358 = desc_1[(0u + 30u)];
            let _e1364 = desc_1[(0u + 31u)];
            let _e1370 = desc_1[(0u + 32u)];
            let _e1376 = desc_1[(0u + 33u)];
            let _e1382 = desc_1[(0u + 34u)];
            let _e1388 = desc_1[(0u + 41u)];
            _30_[(0u + 6u)] = bitcast<u32>(_e1228);
            _30_[(0u + 7u)] = bitcast<u32>(_e1229);
            _30_[(0u + 8u)] = bitcast<u32>(_e1230);
            _30_[(0u + 9u)] = bitcast<u32>((_e1031 * _e1184));
            _30_[(0u + 10u)] = bitcast<u32>((_e1033 * _e1184));
            _30_[(0u + 11u)] = bitcast<u32>((_e1035 * _e1184));
            _30_[(0u + 12u)] = bitcast<u32>(0f);
            _30_[(0u + 13u)] = bitcast<u32>(mix(bitcast<f32>(_e1189), bitcast<f32>(_e1195), (f32(((_e1129 >> 24u) ^ (_e1129 >> 8u))) * 0.000000059604645f)));
            _30_[(0u + 14u)] = bitcast<u32>(bitcast<f32>(_e1238));
            _30_[(0u + 15u)] = bitcast<u32>(bitcast<f32>(_e1244));
            _30_[(0u + 16u)] = bitcast<u32>(bitcast<f32>(_e1248));
            _30_[(0u + 17u)] = bitcast<u32>(bitcast<f32>(_e1254));
            _30_[(0u + 18u)] = bitcast<u32>(bitcast<f32>(_e1260));
            _30_[(0u + 19u)] = bitcast<u32>(bitcast<f32>(_e1266));
            _30_[(0u + 20u)] = bitcast<u32>(bitcast<f32>(_e1272));
            _30_[(0u + 21u)] = bitcast<u32>(bitcast<f32>(_e1278));
            _30_[(0u + 22u)] = bitcast<u32>(bitcast<f32>(_e1284));
            _30_[(0u + 23u)] = bitcast<u32>(bitcast<f32>(_e1290));
            _30_[(0u + 24u)] = _e646;
            _30_[(0u + 25u)] = bitcast<u32>(-(dot(vec3<f32>((_e1228 - bitcast<f32>(_e1296)), (_e1229 - bitcast<f32>(_e1302)), (_e1230 - bitcast<f32>(_e1308))), vec3<f32>(bitcast<f32>(_e1314), bitcast<f32>(_e1320), bitcast<f32>(_e1326)))));
            _30_[(0u + 26u)] = bitcast<u32>(bitcast<f32>(_e1339));
            _30_[(0u + 27u)] = bitcast<u32>(bitcast<f32>(_e1345));
            _30_[(0u + 28u)] = bitcast<u32>(select(0f, ((f32(((_e1095 >> 24u) ^ (_e1095 >> 8u))) * 0.000000059604645f) * 6.2831855f), (_e1203 > 0f)));
            _30_[(0u + 29u)] = bitcast<u32>(mix(bitcast<f32>(_e1351), _e1203, (f32(((_e1061 >> 24u) ^ (_e1061 >> 8u))) * 0.000000059604645f)));
            _30_[0u] = bitcast<u32>(0f);
            _30_[(0u + 1u)] = bitcast<u32>(bitcast<f32>(_e1358));
            _30_[(0u + 2u)] = bitcast<u32>(bitcast<f32>(_e1364));
            _30_[(0u + 3u)] = bitcast<u32>(bitcast<f32>(_e1370));
            _30_[(0u + 4u)] = bitcast<u32>(bitcast<f32>(_e1376));
            _30_[(0u + 5u)] = bitcast<u32>(bitcast<f32>(_e1382));
            _30_[(0u + 30u)] = _e1388;
            let _e1544 = _30_[(0u + 6u)];
            storage_0_2_[_e645] = bitcast<f32>(_e1544);
            let _e1552 = _30_[(0u + 7u)];
            storage_0_2_[(_e645 + 1u)] = bitcast<f32>(_e1552);
            let _e1560 = _30_[(0u + 8u)];
            storage_0_2_[(_e645 + 2u)] = bitcast<f32>(_e1560);
            let _e1568 = _30_[(0u + 9u)];
            storage_0_2_[(_e645 + 3u)] = bitcast<f32>(_e1568);
            let _e1576 = _30_[(0u + 10u)];
            storage_0_2_[(_e645 + 4u)] = bitcast<f32>(_e1576);
            let _e1584 = _30_[(0u + 11u)];
            storage_0_2_[(_e645 + 5u)] = bitcast<f32>(_e1584);
            let _e1592 = _30_[(0u + 12u)];
            storage_0_2_[(_e645 + 6u)] = bitcast<f32>(_e1592);
            let _e1600 = _30_[(0u + 13u)];
            storage_0_2_[(_e645 + 7u)] = bitcast<f32>(_e1600);
            let _e1608 = _30_[(0u + 14u)];
            storage_0_2_[(_e645 + 8u)] = bitcast<f32>(_e1608);
            let _e1616 = _30_[(0u + 15u)];
            storage_0_2_[(_e645 + 9u)] = bitcast<f32>(_e1616);
            let _e1624 = _30_[(0u + 16u)];
            storage_0_2_[(_e645 + 10u)] = bitcast<f32>(_e1624);
            let _e1632 = _30_[(0u + 17u)];
            storage_0_2_[(_e645 + 11u)] = bitcast<f32>(_e1632);
            let _e1640 = _30_[(0u + 18u)];
            storage_0_2_[(_e645 + 12u)] = bitcast<f32>(_e1640);
            let _e1648 = _30_[(0u + 19u)];
            storage_0_2_[(_e645 + 13u)] = bitcast<f32>(_e1648);
            let _e1656 = _30_[(0u + 20u)];
            storage_0_2_[(_e645 + 14u)] = bitcast<f32>(_e1656);
            let _e1664 = _30_[(0u + 21u)];
            storage_0_2_[(_e645 + 15u)] = bitcast<f32>(_e1664);
            let _e1672 = _30_[(0u + 22u)];
            storage_0_2_[(_e645 + 16u)] = bitcast<f32>(_e1672);
            let _e1680 = _30_[(0u + 23u)];
            storage_0_2_[(_e645 + 17u)] = bitcast<f32>(_e1680);
            let _e1688 = _30_[(0u + 24u)];
            storage_0_2_[(_e645 + 18u)] = bitcast<f32>(_e1688);
            let _e1696 = _30_[(0u + 25u)];
            storage_0_2_[(_e645 + 19u)] = bitcast<f32>(_e1696);
            let _e1704 = _30_[(0u + 26u)];
            storage_0_2_[(_e645 + 20u)] = bitcast<f32>(_e1704);
            let _e1712 = _30_[(0u + 27u)];
            storage_0_2_[(_e645 + 21u)] = bitcast<f32>(_e1712);
            let _e1720 = _30_[(0u + 28u)];
            storage_0_2_[(_e645 + 22u)] = bitcast<f32>(_e1720);
            let _e1728 = _30_[(0u + 29u)];
            storage_0_2_[(_e645 + 23u)] = bitcast<f32>(_e1728);
            let _e1736 = _30_[0u];
            storage_0_2_[(_e645 + 24u)] = bitcast<f32>(_e1736);
            let _e1744 = _30_[(0u + 1u)];
            storage_0_2_[(_e645 + 25u)] = bitcast<f32>(_e1744);
            let _e1752 = _30_[(0u + 2u)];
            storage_0_2_[(_e645 + 26u)] = bitcast<f32>(_e1752);
            let _e1760 = _30_[(0u + 3u)];
            storage_0_2_[(_e645 + 27u)] = bitcast<f32>(_e1760);
            let _e1768 = _30_[(0u + 4u)];
            storage_0_2_[(_e645 + 28u)] = bitcast<f32>(_e1768);
            let _e1776 = _30_[(0u + 5u)];
            storage_0_2_[(_e645 + 29u)] = bitcast<f32>(_e1776);
            let _e1784 = _30_[(0u + 30u)];
            storage_0_2_[(_e645 + 30u)] = f32(_e1784);
        }
        let _e1789 = (_e304 + 1u);
        if (_e1789 == _e77) {
            break;
        } else {
            index_u002e_sroa_u002e_0_u002e_0_ = _e1789;
            continue;
        }
    }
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
    var _0_u002e_sroa_u002e_0_u002e_0_10: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_6: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_7: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_8: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_9: f32;
    var vertex_out: VertexOut;

    let _e3 = (instance_index * 31u);
    let _e6 = storage_0_5_[_e3];
    let _e11 = storage_0_5_[(_e3 + 1u)];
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
    let _e165 = select(1f, -1f, ((vertex_index & 1u) == 0u));
    let _e170 = select(1f, -1f, ((vertex_index & 2u) == 0u));
    let _e198 = uniform_struct_0_0_.f20_.z;
    let _e202 = uniform_struct_0_0_.f20_.w;
    let _e206 = uniform_struct_0_0_.f21_.x;
    let _e210 = uniform_struct_0_0_.f21_.y;
    let _e214 = uniform_struct_0_0_.f21_.z;
    let _e218 = uniform_struct_0_0_.f21_.w;
    let _e222 = uniform_struct_0_0_.f7_.x;
    let _e230 = uniform_struct_0_0_.f7_.z;
    let _e250 = (_e41 > 0f);
    if _e250 {
        _0_u002e_sroa_u002e_0_u002e_0_10 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_10 = 1f;
    }
    let _e259 = _0_u002e_sroa_u002e_0_u002e_0_10;
    let _e262 = (select(0f, 1f, ((_e230 == -1f) | (_e106 == _e230))) * (select(0f, 1f, ((_e222 == -1f) | (_e111 == _e222))) * mix(_e46, _e51, _e259)));
    let _e263 = cos(_e116);
    let _e264 = sin(_e116);
    let _e267 = ((_e165 * _e263) - (_e170 * _e264));
    let _e270 = ((_e170 * _e263) + (_e165 * _e264));
    let _e275 = (_e6 + (_e262 * ((_e198 * _e267) + (_e210 * _e270))));
    let _e280 = (_e11 + (_e262 * ((_e202 * _e267) + (_e214 * _e270))));
    let _e285 = (_e16 + (_e262 * ((_e206 * _e267) + (_e218 * _e270))));
    let _e289 = uniform_struct_0_0_.f11_.x;
    let _e294 = uniform_struct_0_0_.f12_.x;
    let _e300 = uniform_struct_0_0_.f13_.x;
    let _e306 = uniform_struct_0_0_.f14_.x;
    let _e311 = uniform_struct_0_0_.f11_.y;
    let _e316 = uniform_struct_0_0_.f12_.y;
    let _e322 = uniform_struct_0_0_.f13_.y;
    let _e328 = uniform_struct_0_0_.f14_.y;
    let _e333 = uniform_struct_0_0_.f11_.z;
    let _e338 = uniform_struct_0_0_.f12_.z;
    let _e344 = uniform_struct_0_0_.f13_.z;
    let _e350 = uniform_struct_0_0_.f14_.z;
    let _e355 = uniform_struct_0_0_.f11_.w;
    let _e360 = uniform_struct_0_0_.f12_.w;
    let _e366 = uniform_struct_0_0_.f13_.w;
    let _e372 = uniform_struct_0_0_.f14_.w;
    vertex_out.position = vec4<f32>((_e306 + ((_e300 * _e285) + ((_e289 * _e275) + (_e294 * _e280)))), (_e328 + (((_e311 * _e275) + (_e316 * _e280)) + (_e285 * _e322))), (_e350 + (((_e275 * _e333) + (_e280 * _e338)) + (_e285 * _e344))), (_e372 + (((_e275 * _e355) + (_e280 * _e360)) + (_e285 * _e366))));
    let _e386 = floor((_e126 / _e146));
    vertex_out.o0_ = vec2<f32>(((((_e165 * 0.5f) + 0.5f) + (_e126 - (_e146 * _e386))) / _e146), (((0.5f - (_e170 * 0.5f)) + _e386) / _e151));
    if _e250 {
        _0_u002e_sroa_u002e_0_u002e_0_6 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_6 = 1f;
    }
    let _e404 = _0_u002e_sroa_u002e_0_u002e_0_6;
    let _e405 = mix(_e56, _e76, _e404);
    if _e250 {
        _0_u002e_sroa_u002e_0_u002e_0_7 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_7 = 1f;
    }
    let _e414 = _0_u002e_sroa_u002e_0_u002e_0_7;
    let _e415 = mix(_e61, _e81, _e414);
    if _e250 {
        _0_u002e_sroa_u002e_0_u002e_0_8 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_8 = 1f;
    }
    let _e424 = _0_u002e_sroa_u002e_0_u002e_0_8;
    let _e425 = mix(_e66, _e86, _e424);
    if _e250 {
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_9 = 1f;
        let _e429 = _0_u002e_sroa_u002e_0_u002e_0_9;
        vertex_out.o1_ = vec4<f32>(_e405, _e415, _e425, mix(_e71, _e91, _e429));
        vertex_out.o2_ = vec4<f32>(-(_e101), _e106, _e165, _e170);
        let _e439 = vertex_out;
        return _e439;
    }
    _0_u002e_sroa_u002e_0_u002e_0_9 = clamp((_e36 / _e41), 0f, 1f);
    let _e446 = _0_u002e_sroa_u002e_0_u002e_0_9;
    vertex_out.o1_ = vec4<f32>(_e405, _e415, _e425, mix(_e71, _e91, _e446));
    vertex_out.o2_ = vec4<f32>(-(_e101), _e106, _e165, _e170);
    let _e456 = vertex_out;
    return _e456;
}

@vertex
fn vs_main_mesh(@builtin(instance_index) instance_index_1: u32, @location(0) in0_: vec3<f32>, @location(2) in2_1: vec2<f32>) -> VertexOut {
    var _0_u002e_sroa_u002e_0_u002e_0_11: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_12: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_13: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_14: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_15: f32;
    var vertex_out_1: VertexOut;

    let _e4 = (instance_index_1 * 31u);
    let _e7 = storage_0_5_[_e4];
    let _e12 = storage_0_5_[(_e4 + 1u)];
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
    let _e173 = uniform_struct_0_0_.f19_.w;
    let _e177 = uniform_struct_0_0_.f20_.x;
    let _e181 = uniform_struct_0_0_.f20_.y;
    let _e185 = uniform_struct_0_0_.f20_.z;
    let _e189 = uniform_struct_0_0_.f20_.w;
    let _e193 = uniform_struct_0_0_.f21_.x;
    let _e197 = uniform_struct_0_0_.f21_.y;
    let _e201 = uniform_struct_0_0_.f21_.z;
    let _e205 = uniform_struct_0_0_.f21_.w;
    let _e209 = uniform_struct_0_0_.f7_.x;
    let _e217 = uniform_struct_0_0_.f7_.z;
    let _e237 = (_e42 > 0f);
    if _e237 {
        _0_u002e_sroa_u002e_0_u002e_0_15 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_15 = 1f;
    }
    let _e246 = _0_u002e_sroa_u002e_0_u002e_0_15;
    let _e249 = (select(0f, 1f, ((_e217 == -1f) | (_e107 == _e217))) * (select(0f, 1f, ((_e209 == -1f) | (_e112 == _e209))) * mix(_e47, _e52, _e246)));
    let _e253 = (in0_.x * _e249);
    let _e254 = (in0_.y * _e249);
    let _e255 = (_e249 * in0_.z);
    let _e260 = (((_e185 * _e253) + (_e189 * _e254)) + (_e193 * _e255));
    let _e265 = (((_e197 * _e253) + (_e201 * _e254)) + (_e205 * _e255));
    let _e270 = (((_e173 * _e253) + (_e177 * _e254)) + (_e181 * _e255));
    let _e271 = cos(_e117);
    let _e272 = sin(_e117);
    let _e275 = ((_e271 * _e260) - (_e272 * _e265));
    let _e278 = ((_e272 * _e260) + (_e271 * _e265));
    let _e294 = (_e7 + ((_e173 * _e270) + ((_e185 * _e275) + (_e197 * _e278))));
    let _e295 = (_e12 + ((_e177 * _e270) + ((_e189 * _e275) + (_e201 * _e278))));
    let _e296 = (_e17 + ((_e181 * _e270) + ((_e193 * _e275) + (_e205 * _e278))));
    let _e300 = uniform_struct_0_0_.f11_.x;
    let _e305 = uniform_struct_0_0_.f12_.x;
    let _e311 = uniform_struct_0_0_.f13_.x;
    let _e317 = uniform_struct_0_0_.f14_.x;
    let _e322 = uniform_struct_0_0_.f11_.y;
    let _e327 = uniform_struct_0_0_.f12_.y;
    let _e333 = uniform_struct_0_0_.f13_.y;
    let _e339 = uniform_struct_0_0_.f14_.y;
    let _e344 = uniform_struct_0_0_.f11_.z;
    let _e349 = uniform_struct_0_0_.f12_.z;
    let _e355 = uniform_struct_0_0_.f13_.z;
    let _e361 = uniform_struct_0_0_.f14_.z;
    let _e366 = uniform_struct_0_0_.f11_.w;
    let _e371 = uniform_struct_0_0_.f12_.w;
    let _e377 = uniform_struct_0_0_.f13_.w;
    let _e383 = uniform_struct_0_0_.f14_.w;
    vertex_out_1.position = vec4<f32>((_e317 + ((_e311 * _e296) + ((_e300 * _e294) + (_e305 * _e295)))), (_e339 + ((_e333 * _e296) + ((_e322 * _e294) + (_e327 * _e295)))), (_e361 + (((_e294 * _e344) + (_e295 * _e349)) + (_e296 * _e355))), (_e383 + (((_e294 * _e366) + (_e295 * _e371)) + (_e296 * _e377))));
    let _e391 = floor((_e127 / _e147));
    vertex_out_1.o0_ = vec2<f32>(((in2_1.x + (_e127 - (_e147 * _e391))) / _e147), ((in2_1.y + _e391) / _e152));
    if _e237 {
        _0_u002e_sroa_u002e_0_u002e_0_11 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_11 = 1f;
    }
    let _e409 = _0_u002e_sroa_u002e_0_u002e_0_11;
    let _e410 = mix(_e57, _e77, _e409);
    if _e237 {
        _0_u002e_sroa_u002e_0_u002e_0_12 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_12 = 1f;
    }
    let _e419 = _0_u002e_sroa_u002e_0_u002e_0_12;
    let _e420 = mix(_e62, _e82, _e419);
    if _e237 {
        _0_u002e_sroa_u002e_0_u002e_0_13 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_13 = 1f;
    }
    let _e429 = _0_u002e_sroa_u002e_0_u002e_0_13;
    let _e430 = mix(_e67, _e87, _e429);
    if _e237 {
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_14 = 1f;
        let _e434 = _0_u002e_sroa_u002e_0_u002e_0_14;
        vertex_out_1.o1_ = vec4<f32>(_e410, _e420, _e430, mix(_e72, _e92, _e434));
        vertex_out_1.o2_ = vec4<f32>(-(_e102), _e107, 0f, 0f);
        let _e446 = vertex_out_1;
        return _e446;
    }
    _0_u002e_sroa_u002e_0_u002e_0_14 = clamp((_e37 / _e42), 0f, 1f);
    let _e453 = _0_u002e_sroa_u002e_0_u002e_0_14;
    vertex_out_1.o1_ = vec4<f32>(_e410, _e420, _e430, mix(_e72, _e92, _e453));
    vertex_out_1.o2_ = vec4<f32>(-(_e102), _e107, 0f, 0f);
    let _e465 = vertex_out_1;
    return _e465;
}
