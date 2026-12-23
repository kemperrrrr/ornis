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
    var collided_u002e_sroa_u002e_34_u002e_0_: f32;
    var collided_u002e_sroa_u002e_38_u002e_0_: f32;
    var collided_u002e_sroa_u002e_41_u002e_0_: f32;
    var collided_u002e_sroa_u002e_44_u002e_0_: f32;
    var collided_u002e_sroa_u002e_47_u002e_0_: f32;
    var collided_u002e_sroa_u002e_50_u002e_0_: f32;
    var collided_u002e_sroa_u002e_53_u002e_0_: f32;
    var collided_u002e_sroa_u002e_56_u002e_0_: f32;
    var collided_u002e_sroa_u002e_59_u002e_0_: f32;
    var collided_u002e_sroa_u002e_62_u002e_0_: f32;
    var collided_u002e_sroa_u002e_65_u002e_0_: f32;
    var collided_u002e_sroa_u002e_73_u002e_0_: f32;
    var collided_u002e_sroa_u002e_76_u002e_0_: f32;
    var collided_u002e_sroa_u002e_79_u002e_0_: f32;
    var collided_u002e_sroa_u002e_7_u002e_0_: f32;
    var collided_u002e_sroa_u002e_82_u002e_0_: f32;
    var collided_u002e_sroa_u002e_85_u002e_0_: f32;
    var collided_u002e_sroa_u002e_88_u002e_0_: u32;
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
    let _e1227 = (0u + 12u);
    let _e1230 = next[_e1227];
    let _e1233 = (0u + 13u);
    let _e1236 = next[_e1233];
    let _e1239 = (0u + 6u);
    let _e1242 = next[_e1239];
    let _e1243 = bitcast<f32>(_e1242);
    let _e1245 = (0u + 7u);
    let _e1248 = next[_e1245];
    let _e1249 = bitcast<f32>(_e1248);
    let _e1251 = (0u + 8u);
    let _e1254 = next[_e1251];
    let _e1255 = bitcast<f32>(_e1254);
    let _e1257 = (0u + 9u);
    let _e1261 = uniform_struct_0_0_.f23_.x;
    if (_e1261 == 0f) {
        surface_u002e_sroa_u002e_0_u002e_0_ = -1f;
    } else {
        let _e1281 = uniform_struct_0_0_.f11_.x;
        let _e1286 = uniform_struct_0_0_.f12_.x;
        let _e1292 = uniform_struct_0_0_.f13_.x;
        let _e1298 = uniform_struct_0_0_.f14_.x;
        let _e1303 = uniform_struct_0_0_.f11_.y;
        let _e1308 = uniform_struct_0_0_.f12_.y;
        let _e1314 = uniform_struct_0_0_.f13_.y;
        let _e1320 = uniform_struct_0_0_.f14_.y;
        let _e1325 = uniform_struct_0_0_.f11_.w;
        let _e1330 = uniform_struct_0_0_.f12_.w;
        let _e1336 = uniform_struct_0_0_.f13_.w;
        let _e1342 = uniform_struct_0_0_.f14_.w;
        let _e1343 = (_e1342 + (((_e1243 * _e1325) + (_e1249 * _e1330)) + (_e1255 * _e1336)));
        let _e1349 = select(0f, (1f / _e1343), (_e1343 > 0.000001f));
        let _e1350 = ((_e1298 + (((_e1243 * _e1281) + (_e1249 * _e1286)) + (_e1255 * _e1292))) * _e1349);
        let _e1351 = ((_e1320 + (((_e1243 * _e1303) + (_e1249 * _e1308)) + (_e1255 * _e1314))) * _e1349);
        let _e1353 = textureDimensions(tex_0_6_);
        let _e1360 = f32(_e1353.x);
        let _e1361 = (((_e1350 * 0.5f) + 0.5f) * _e1360);
        if ((_e1353.x != 0u) & !((_e1361 <= 0f))) {
            if (_e1361 < _e1360) {
                _0_u002e_sroa_u002e_0_u002e_0_1 = u32(_e1361);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_1 = (_e1353.x + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_1 = 0u;
        }
        let _e1377 = _0_u002e_sroa_u002e_0_u002e_0_1;
        let _e1382 = f32(_e1353.y);
        let _e1383 = ((0.5f - (_e1351 * 0.5f)) * _e1382);
        if ((_e1353.y != 0u) & !((_e1383 <= 0f))) {
            if (_e1383 < _e1382) {
                _0_u002e_sroa_u002e_0_u002e_0_3 = u32(_e1383);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_3 = (_e1353.y + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_3 = 0u;
        }
        let _e1399 = _0_u002e_sroa_u002e_0_u002e_0_3;
        if (_e1349 == 0f) {
            _0_u002e_sroa_u002e_0_u002e_0_ = -1f;
        } else {
            let _e1409 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e1377), bitcast<i32>(_e1399)), 0u);
            if !((_e1409 >= 1f)) {
                let _e1416 = uniform_struct_0_0_.f15_.w;
                let _e1421 = uniform_struct_0_0_.f16_.w;
                let _e1427 = uniform_struct_0_0_.f17_.w;
                let _e1433 = uniform_struct_0_0_.f18_.w;
                let _e1434 = (_e1433 + (((_e1350 * _e1416) + (_e1351 * _e1421)) + (_e1409 * _e1427)));
                let _e1438 = select(0.000001f, _e1434, (_e1434 > 0.000001f));
                let _e1442 = uniform_struct_0_0_.f15_.x;
                let _e1447 = uniform_struct_0_0_.f16_.x;
                let _e1453 = uniform_struct_0_0_.f17_.x;
                let _e1459 = uniform_struct_0_0_.f18_.x;
                let _e1465 = uniform_struct_0_0_.f15_.y;
                let _e1470 = uniform_struct_0_0_.f16_.y;
                let _e1476 = uniform_struct_0_0_.f17_.y;
                let _e1482 = uniform_struct_0_0_.f18_.y;
                let _e1488 = uniform_struct_0_0_.f15_.z;
                let _e1493 = uniform_struct_0_0_.f16_.z;
                let _e1499 = uniform_struct_0_0_.f17_.z;
                let _e1505 = uniform_struct_0_0_.f18_.z;
                let _e1511 = uniform_struct_0_0_.f19_.x;
                let _e1515 = uniform_struct_0_0_.f19_.y;
                let _e1519 = uniform_struct_0_0_.f19_.z;
                let _e1523 = uniform_struct_0_0_.f19_.w;
                let _e1527 = uniform_struct_0_0_.f20_.x;
                let _e1531 = uniform_struct_0_0_.f20_.y;
                _0_u002e_sroa_u002e_0_u002e_0_ = dot(vec3<f32>((((_e1459 + (((_e1350 * _e1442) + (_e1351 * _e1447)) + (_e1409 * _e1453))) / _e1438) - _e1511), (((_e1482 + (((_e1350 * _e1465) + (_e1351 * _e1470)) + (_e1409 * _e1476))) / _e1438) - _e1515), (((_e1505 + (((_e1350 * _e1488) + (_e1351 * _e1493)) + (_e1409 * _e1499))) / _e1438) - _e1519)), vec3<f32>(_e1523, _e1527, _e1531));
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = -1f;
            }
        }
        let _e1550 = _0_u002e_sroa_u002e_0_u002e_0_;
        if !((_e1550 <= 0f)) {
            let _e1557 = uniform_struct_0_0_.f19_.x;
            let _e1561 = uniform_struct_0_0_.f19_.y;
            let _e1565 = uniform_struct_0_0_.f19_.z;
            let _e1569 = uniform_struct_0_0_.f19_.w;
            let _e1573 = uniform_struct_0_0_.f20_.x;
            let _e1577 = uniform_struct_0_0_.f20_.y;
            if !((dot(vec3<f32>((_e1243 - _e1557), (_e1249 - _e1561), (_e1255 - _e1565)), vec3<f32>(_e1569, _e1573, _e1577)) <= _e1550)) {
                surface_u002e_sroa_u002e_0_u002e_0_ = _e1550;
            } else {
                surface_u002e_sroa_u002e_0_u002e_0_ = -1f;
            }
        } else {
            surface_u002e_sroa_u002e_0_u002e_0_ = -1f;
        }
    }
    let _e1600 = surface_u002e_sroa_u002e_0_u002e_0_;
    let _e1604 = uniform_struct_0_0_.f23_.x;
    let _e1608 = uniform_struct_0_0_.f23_.y;
    let _e1612 = uniform_struct_0_0_.f23_.z;
    if !((_e1600 <= 0f)) {
        if (_e1604 == 1f) {
            let _e1624 = next[_e1239];
            let _e1630 = next[(0u + 7u)];
            let _e1636 = next[(0u + 8u)];
            let _e1640 = next[_e1257];
            let _e1646 = next[(0u + 10u)];
            let _e1652 = next[(0u + 11u)];
            let _e1656 = next[_e1227];
            let _e1657 = bitcast<f32>(_e1656);
            let _e1662 = next[(0u + 25u)];
            let _e1668 = next[(0u + 14u)];
            let _e1674 = next[(0u + 15u)];
            let _e1680 = next[(0u + 16u)];
            let _e1686 = next[(0u + 17u)];
            let _e1692 = next[(0u + 18u)];
            let _e1698 = next[(0u + 19u)];
            let _e1704 = next[(0u + 20u)];
            let _e1710 = next[(0u + 21u)];
            let _e1716 = next[(0u + 22u)];
            let _e1722 = next[(0u + 23u)];
            let _e1728 = next[(0u + 24u)];
            let _e1734 = next[(0u + 26u)];
            let _e1740 = next[(0u + 27u)];
            let _e1746 = next[(0u + 28u)];
            let _e1752 = next[(0u + 29u)];
            let _e1758 = next[(0u + 30u)];
            let _e1763 = next[(0u + 1u)];
            let _e1769 = next[(0u + 2u)];
            let _e1775 = next[(0u + 3u)];
            let _e1781 = next[(0u + 4u)];
            let _e1787 = next[(0u + 5u)];
            collided_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e1763);
            collided_u002e_sroa_u002e_8_u002e_0_ = bitcast<f32>(_e1769);
            collided_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e1775);
            collided_u002e_sroa_u002e_10_u002e_0_ = bitcast<f32>(_e1781);
            collided_u002e_sroa_u002e_11_u002e_0_ = bitcast<f32>(_e1787);
            collided_u002e_sroa_u002e_12_u002e_0_ = bitcast<f32>(_e1624);
            collided_u002e_sroa_u002e_17_u002e_0_ = bitcast<f32>(_e1630);
            collided_u002e_sroa_u002e_20_u002e_0_ = bitcast<f32>(_e1636);
            collided_u002e_sroa_u002e_23_u002e_0_ = bitcast<f32>(_e1640);
            collided_u002e_sroa_u002e_26_u002e_0_ = bitcast<f32>(_e1646);
            collided_u002e_sroa_u002e_27_u002e_0_ = bitcast<f32>(_e1652);
            collided_u002e_sroa_u002e_28_u002e_0_ = _e1657;
            collided_u002e_sroa_u002e_34_u002e_0_ = _e1657;
            collided_u002e_sroa_u002e_38_u002e_0_ = bitcast<f32>(_e1668);
            collided_u002e_sroa_u002e_41_u002e_0_ = bitcast<f32>(_e1674);
            collided_u002e_sroa_u002e_44_u002e_0_ = bitcast<f32>(_e1680);
            collided_u002e_sroa_u002e_47_u002e_0_ = bitcast<f32>(_e1686);
            collided_u002e_sroa_u002e_50_u002e_0_ = bitcast<f32>(_e1692);
            collided_u002e_sroa_u002e_53_u002e_0_ = bitcast<f32>(_e1698);
            collided_u002e_sroa_u002e_56_u002e_0_ = bitcast<f32>(_e1704);
            collided_u002e_sroa_u002e_59_u002e_0_ = bitcast<f32>(_e1710);
            collided_u002e_sroa_u002e_62_u002e_0_ = bitcast<f32>(_e1716);
            collided_u002e_sroa_u002e_65_u002e_0_ = bitcast<f32>(_e1722);
            _0_ = bitcast<f32>(_e1728);
            collided_u002e_sroa_u002e_73_u002e_0_ = bitcast<f32>(_e1662);
            collided_u002e_sroa_u002e_76_u002e_0_ = bitcast<f32>(_e1734);
            collided_u002e_sroa_u002e_79_u002e_0_ = bitcast<f32>(_e1740);
            collided_u002e_sroa_u002e_82_u002e_0_ = bitcast<f32>(_e1746);
            collided_u002e_sroa_u002e_85_u002e_0_ = bitcast<f32>(_e1752);
            collided_u002e_sroa_u002e_88_u002e_0_ = _e1758;
        } else {
            let _e1822 = uniform_struct_0_0_.f19_.x;
            let _e1826 = uniform_struct_0_0_.f19_.y;
            let _e1830 = uniform_struct_0_0_.f19_.z;
            let _e1834 = uniform_struct_0_0_.f19_.w;
            let _e1838 = uniform_struct_0_0_.f20_.x;
            let _e1842 = uniform_struct_0_0_.f20_.y;
            let _e1853 = next[_e1239];
            let _e1854 = bitcast<f32>(_e1853);
            let _e1859 = next[(0u + 7u)];
            let _e1860 = bitcast<f32>(_e1859);
            let _e1865 = next[(0u + 8u)];
            let _e1866 = bitcast<f32>(_e1865);
            let _e1870 = uniform_struct_0_0_.f19_.x;
            let _e1874 = uniform_struct_0_0_.f19_.y;
            let _e1878 = uniform_struct_0_0_.f19_.z;
            let _e1882 = uniform_struct_0_0_.f19_.w;
            let _e1886 = uniform_struct_0_0_.f20_.x;
            let _e1890 = uniform_struct_0_0_.f20_.y;
            let _e1920 = uniform_struct_0_0_.f19_.w;
            let _e1924 = uniform_struct_0_0_.f20_.x;
            let _e1928 = uniform_struct_0_0_.f20_.y;
            let _e1940 = uniform_struct_0_0_.f11_.x;
            let _e1945 = uniform_struct_0_0_.f12_.x;
            let _e1951 = uniform_struct_0_0_.f13_.x;
            let _e1957 = uniform_struct_0_0_.f14_.x;
            let _e1962 = uniform_struct_0_0_.f11_.y;
            let _e1967 = uniform_struct_0_0_.f12_.y;
            let _e1973 = uniform_struct_0_0_.f13_.y;
            let _e1979 = uniform_struct_0_0_.f14_.y;
            let _e1984 = uniform_struct_0_0_.f11_.w;
            let _e1989 = uniform_struct_0_0_.f12_.w;
            let _e1995 = uniform_struct_0_0_.f13_.w;
            let _e2001 = uniform_struct_0_0_.f14_.w;
            let _e2002 = (_e2001 + (((_e1854 * _e1984) + (_e1860 * _e1989)) + (_e1866 * _e1995)));
            let _e2008 = select(0f, (1f / _e2002), (_e2002 > 0.000001f));
            let _e2012 = textureDimensions(tex_0_6_);
            let _e2019 = f32(_e2012.x);
            let _e2020 = (((((_e1957 + (((_e1854 * _e1940) + (_e1860 * _e1945)) + (_e1866 * _e1951))) * _e2008) * 0.5f) + 0.5f) * _e2019);
            if ((_e2012.x != 0u) & !((_e2020 <= 0f))) {
                if (_e2020 < _e2019) {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = u32(_e2020);
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = (_e2012.x + 4294967295u);
                }
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_2 = 0u;
            }
            let _e2036 = _0_u002e_sroa_u002e_0_u002e_0_2;
            let _e2041 = f32(_e2012.y);
            let _e2042 = ((0.5f - (((_e1979 + (((_e1854 * _e1962) + (_e1860 * _e1967)) + (_e1866 * _e1973))) * _e2008) * 0.5f)) * _e2041);
            if ((_e2012.y != 0u) & !((_e2042 <= 0f))) {
                if (_e2042 < _e2041) {
                    _0_u002e_sroa_u002e_0_u002e_0_4 = u32(_e2042);
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_4 = (_e2012.y + 4294967295u);
                }
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_4 = 0u;
            }
            let _e2058 = _0_u002e_sroa_u002e_0_u002e_0_4;
            if (_e2008 == 0f) {
                recovered_u002e_sroa_u002e_0_u002e_1_ = _e1920;
                recovered_u002e_sroa_u002e_9_u002e_1_ = _e1924;
                recovered_u002e_sroa_u002e_11_u002e_1_ = _e1928;
            } else {
                let _e2065 = textureDimensions(tex_0_6_);
                let _e2072 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2036), bitcast<i32>(_e2058)), 0u);
                if !((_e2072 >= 1f)) {
                    let _e2076 = f32(_e2036);
                    let _e2081 = u32(max((_e2076 + -1f), 0f));
                    let _e2088 = u32(min((_e2076 + 1f), (f32(_e2065.x) + -1f)));
                    let _e2089 = f32(_e2058);
                    let _e2094 = u32(max((_e2089 + -1f), 0f));
                    let _e2101 = u32(min((_e2089 + 1f), (f32(_e2065.y) + -1f)));
                    let _e2107 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2081), bitcast<i32>(_e2058)), 0u);
                    let _e2112 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2088), bitcast<i32>(_e2058)), 0u);
                    let _e2119 = !((_e2107 < 1f));
                    if (_e2119 | !((_e2112 < 1f))) {
                        low_raw_u002e_sroa_u002e_0_u002e_1_1 = select(_e2107, _e2112, _e2119);
                        low_u002e_sroa_u002e_0_u002e_2_1 = select(_e2081, _e2088, _e2119);
                    } else {
                        let _e2128 = (abs((_e2107 - _e2072)) < abs((_e2112 - _e2072)));
                        let _e2129 = select(_e2088, _e2081, _e2128);
                        if _e2128 {
                            low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e2107;
                            low_u002e_sroa_u002e_0_u002e_2_1 = _e2129;
                        } else {
                            low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e2112;
                            low_u002e_sroa_u002e_0_u002e_2_1 = _e2129;
                        }
                    }
                    let _e2135 = low_raw_u002e_sroa_u002e_0_u002e_1_1;
                    let _e2137 = low_u002e_sroa_u002e_0_u002e_2_1;
                    let _e2142 = select(0f, 1f, (_e2135 < 1f));
                    let _e2148 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2036), bitcast<i32>(_e2094)), 0u);
                    let _e2153 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2036), bitcast<i32>(_e2101)), 0u);
                    let _e2160 = !((_e2148 < 1f));
                    if (_e2160 | !((_e2153 < 1f))) {
                        low_raw_u002e_sroa_u002e_0_u002e_1_ = select(_e2148, _e2153, _e2160);
                        low_u002e_sroa_u002e_0_u002e_2_ = select(_e2094, _e2101, _e2160);
                    } else {
                        let _e2169 = (abs((_e2148 - _e2072)) < abs((_e2153 - _e2072)));
                        let _e2170 = select(_e2101, _e2094, _e2169);
                        if _e2169 {
                            low_raw_u002e_sroa_u002e_0_u002e_1_ = _e2148;
                            low_u002e_sroa_u002e_0_u002e_2_ = _e2170;
                        } else {
                            low_raw_u002e_sroa_u002e_0_u002e_1_ = _e2153;
                            low_u002e_sroa_u002e_0_u002e_2_ = _e2170;
                        }
                    }
                    let _e2176 = low_raw_u002e_sroa_u002e_0_u002e_1_;
                    let _e2178 = low_u002e_sroa_u002e_0_u002e_2_;
                    let _e2183 = select(0f, 1f, (_e2176 < 1f));
                    let _e2185 = textureDimensions(tex_0_6_);
                    let _e2193 = (_e2076 + 0.5f);
                    let _e2198 = (((_e2193 / f32(bitcast<i32>(_e2185.x))) * 2f) + -1f);
                    let _e2200 = (_e2089 + 0.5f);
                    let _e2205 = (1f - ((_e2200 / f32(bitcast<i32>(_e2185.y))) * 2f));
                    let _e2209 = uniform_struct_0_0_.f15_.w;
                    let _e2214 = uniform_struct_0_0_.f16_.w;
                    let _e2220 = uniform_struct_0_0_.f17_.w;
                    let _e2226 = uniform_struct_0_0_.f18_.w;
                    let _e2227 = (_e2226 + ((_e2072 * _e2220) + ((_e2209 * _e2198) + (_e2214 * _e2205))));
                    let _e2231 = select(0.000001f, _e2227, (_e2227 > 0.000001f));
                    let _e2235 = uniform_struct_0_0_.f15_.x;
                    let _e2240 = uniform_struct_0_0_.f16_.x;
                    let _e2246 = uniform_struct_0_0_.f17_.x;
                    let _e2252 = uniform_struct_0_0_.f18_.x;
                    let _e2254 = ((_e2252 + (((_e2198 * _e2235) + (_e2205 * _e2240)) + (_e2072 * _e2246))) / _e2231);
                    let _e2258 = uniform_struct_0_0_.f15_.y;
                    let _e2263 = uniform_struct_0_0_.f16_.y;
                    let _e2269 = uniform_struct_0_0_.f17_.y;
                    let _e2275 = uniform_struct_0_0_.f18_.y;
                    let _e2277 = ((_e2275 + (((_e2198 * _e2258) + (_e2205 * _e2263)) + (_e2072 * _e2269))) / _e2231);
                    let _e2281 = uniform_struct_0_0_.f15_.z;
                    let _e2286 = uniform_struct_0_0_.f16_.z;
                    let _e2292 = uniform_struct_0_0_.f17_.z;
                    let _e2298 = uniform_struct_0_0_.f18_.z;
                    let _e2300 = ((_e2298 + (((_e2198 * _e2281) + (_e2205 * _e2286)) + (_e2072 * _e2292))) / _e2231);
                    let _e2314 = ((((f32(_e2137) + 0.5f) / f32(bitcast<i32>(_e2185.x))) * 2f) + -1f);
                    let _e2319 = (1f - ((_e2200 / f32(bitcast<i32>(_e2185.y))) * 2f));
                    let _e2323 = uniform_struct_0_0_.f15_.w;
                    let _e2328 = uniform_struct_0_0_.f16_.w;
                    let _e2334 = uniform_struct_0_0_.f17_.w;
                    let _e2340 = uniform_struct_0_0_.f18_.w;
                    let _e2341 = (_e2340 + ((_e2135 * _e2334) + ((_e2323 * _e2314) + (_e2328 * _e2319))));
                    let _e2345 = select(0.000001f, _e2341, (_e2341 > 0.000001f));
                    let _e2349 = uniform_struct_0_0_.f15_.x;
                    let _e2354 = uniform_struct_0_0_.f16_.x;
                    let _e2360 = uniform_struct_0_0_.f17_.x;
                    let _e2366 = uniform_struct_0_0_.f18_.x;
                    let _e2372 = uniform_struct_0_0_.f15_.y;
                    let _e2377 = uniform_struct_0_0_.f16_.y;
                    let _e2383 = uniform_struct_0_0_.f17_.y;
                    let _e2389 = uniform_struct_0_0_.f18_.y;
                    let _e2395 = uniform_struct_0_0_.f15_.z;
                    let _e2400 = uniform_struct_0_0_.f16_.z;
                    let _e2406 = uniform_struct_0_0_.f17_.z;
                    let _e2412 = uniform_struct_0_0_.f18_.z;
                    let _e2425 = (((_e2193 / f32(bitcast<i32>(_e2185.x))) * 2f) + -1f);
                    let _e2433 = (1f - (((f32(_e2178) + 0.5f) / f32(bitcast<i32>(_e2185.y))) * 2f));
                    let _e2437 = uniform_struct_0_0_.f15_.w;
                    let _e2442 = uniform_struct_0_0_.f16_.w;
                    let _e2448 = uniform_struct_0_0_.f17_.w;
                    let _e2454 = uniform_struct_0_0_.f18_.w;
                    let _e2455 = (_e2454 + ((_e2176 * _e2448) + ((_e2437 * _e2425) + (_e2442 * _e2433))));
                    let _e2459 = select(0.000001f, _e2455, (_e2455 > 0.000001f));
                    let _e2463 = uniform_struct_0_0_.f15_.x;
                    let _e2468 = uniform_struct_0_0_.f16_.x;
                    let _e2474 = uniform_struct_0_0_.f17_.x;
                    let _e2480 = uniform_struct_0_0_.f18_.x;
                    let _e2486 = uniform_struct_0_0_.f15_.y;
                    let _e2491 = uniform_struct_0_0_.f16_.y;
                    let _e2497 = uniform_struct_0_0_.f17_.y;
                    let _e2503 = uniform_struct_0_0_.f18_.y;
                    let _e2509 = uniform_struct_0_0_.f15_.z;
                    let _e2514 = uniform_struct_0_0_.f16_.z;
                    let _e2520 = uniform_struct_0_0_.f17_.z;
                    let _e2526 = uniform_struct_0_0_.f18_.z;
                    let _e2532 = (_e2142 * (((_e2366 + (((_e2314 * _e2349) + (_e2319 * _e2354)) + (_e2135 * _e2360))) / _e2345) - _e2254));
                    let _e2533 = (_e2142 * (((_e2389 + (((_e2314 * _e2372) + (_e2319 * _e2377)) + (_e2135 * _e2383))) / _e2345) - _e2277));
                    let _e2534 = (_e2142 * (((_e2412 + (((_e2314 * _e2395) + (_e2319 * _e2400)) + (_e2135 * _e2406))) / _e2345) - _e2300));
                    let _e2538 = (_e2183 * (((_e2480 + (((_e2425 * _e2463) + (_e2433 * _e2468)) + (_e2176 * _e2474))) / _e2459) - _e2254));
                    let _e2539 = (_e2183 * (((_e2503 + (((_e2425 * _e2486) + (_e2433 * _e2491)) + (_e2176 * _e2497))) / _e2459) - _e2277));
                    let _e2540 = (_e2183 * (((_e2526 + (((_e2425 * _e2509) + (_e2433 * _e2514)) + (_e2176 * _e2520))) / _e2459) - _e2300));
                    let _e2557 = (((cross(vec3<f32>(_e2532, _e2533, _e2534), vec3<f32>(_e2538, _e2539, _e2540)).x * cross(vec3<f32>(_e2532, _e2533, _e2534), vec3<f32>(_e2538, _e2539, _e2540)).x) + (cross(vec3<f32>(_e2532, _e2533, _e2534), vec3<f32>(_e2538, _e2539, _e2540)).y * cross(vec3<f32>(_e2532, _e2533, _e2534), vec3<f32>(_e2538, _e2539, _e2540)).y)) + (cross(vec3<f32>(_e2532, _e2533, _e2534), vec3<f32>(_e2538, _e2539, _e2540)).z * cross(vec3<f32>(_e2532, _e2533, _e2534), vec3<f32>(_e2538, _e2539, _e2540)).z));
                    if (_e2557 > 0.000000000000000000000000000001f) {
                        let _e2562 = (1f / sqrt(_e2557));
                        recovered_u002e_sroa_u002e_0_u002e_1_ = (cross(vec3<f32>(_e2532, _e2533, _e2534), vec3<f32>(_e2538, _e2539, _e2540)).x * _e2562);
                        recovered_u002e_sroa_u002e_9_u002e_1_ = (cross(vec3<f32>(_e2532, _e2533, _e2534), vec3<f32>(_e2538, _e2539, _e2540)).y * _e2562);
                        recovered_u002e_sroa_u002e_11_u002e_1_ = (cross(vec3<f32>(_e2532, _e2533, _e2534), vec3<f32>(_e2538, _e2539, _e2540)).z * _e2562);
                    } else {
                        recovered_u002e_sroa_u002e_0_u002e_1_ = _e1920;
                        recovered_u002e_sroa_u002e_9_u002e_1_ = _e1924;
                        recovered_u002e_sroa_u002e_11_u002e_1_ = _e1928;
                    }
                } else {
                    recovered_u002e_sroa_u002e_0_u002e_1_ = _e1920;
                    recovered_u002e_sroa_u002e_9_u002e_1_ = _e1924;
                    recovered_u002e_sroa_u002e_11_u002e_1_ = _e1928;
                }
            }
            let _e2576 = recovered_u002e_sroa_u002e_0_u002e_1_;
            let _e2578 = recovered_u002e_sroa_u002e_9_u002e_1_;
            let _e2580 = recovered_u002e_sroa_u002e_11_u002e_1_;
            let _e2585 = (dot(vec3<f32>(_e2576, _e2578, _e2580), vec3<f32>(_e1834, _e1838, _e1842)) > 0f);
            let _e2589 = select(_e2576, -(_e2576), _e2585);
            let _e2590 = select(_e2578, -(_e2578), _e2585);
            let _e2591 = select(_e2580, -(_e2580), _e2585);
            let _e2596 = ((dot(vec3<f32>((_e1854 - _e1870), (_e1860 - _e1874), (_e1866 - _e1878)), vec3<f32>(_e1882, _e1886, _e1890)) - _e1600) * dot(vec3<f32>(_e1834, _e1838, _e1842), vec3<f32>(_e2589, _e2590, _e2591)));
            let _e2601 = select(0f, -(_e2596), (_e2596 < 0f));
            let _e2605 = select(1f, _e2601, (_e2601 < 1f));
            let _e2609 = (_e1854 + (_e2589 * _e2605));
            let _e2610 = (_e1860 + (_e2590 * _e2605));
            let _e2611 = (_e1866 + (_e2591 * _e2605));
            let _e2614 = next[_e1257];
            let _e2615 = bitcast<f32>(_e2614);
            let _e2620 = next[(0u + 10u)];
            let _e2621 = bitcast<f32>(_e2620);
            let _e2626 = next[(0u + 11u)];
            let _e2627 = bitcast<f32>(_e2626);
            let _e2630 = dot(vec3<f32>(_e2615, _e2621, _e2627), vec3<f32>(_e2589, _e2590, _e2591));
            let _e2642 = (1f - _e1612);
            let _e2646 = (_e1608 * select(0f, _e2630, (_e2630 < 0f)));
            let _e2655 = next[_e1233];
            let _e2666 = next[_e1227];
            let _e2672 = next[(0u + 14u)];
            let _e2678 = next[(0u + 15u)];
            let _e2684 = next[(0u + 16u)];
            let _e2690 = next[(0u + 17u)];
            let _e2696 = next[(0u + 18u)];
            let _e2702 = next[(0u + 19u)];
            let _e2708 = next[(0u + 20u)];
            let _e2714 = next[(0u + 21u)];
            let _e2720 = next[(0u + 22u)];
            let _e2726 = next[(0u + 23u)];
            let _e2732 = next[(0u + 24u)];
            let _e2738 = next[(0u + 26u)];
            let _e2744 = next[(0u + 27u)];
            let _e2750 = next[(0u + 28u)];
            let _e2756 = next[(0u + 29u)];
            let _e2762 = next[(0u + 30u)];
            let _e2767 = next[(0u + 1u)];
            let _e2773 = next[(0u + 2u)];
            let _e2779 = next[(0u + 3u)];
            let _e2785 = next[(0u + 4u)];
            let _e2791 = next[(0u + 5u)];
            collided_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e2767);
            collided_u002e_sroa_u002e_8_u002e_0_ = bitcast<f32>(_e2773);
            collided_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e2779);
            collided_u002e_sroa_u002e_10_u002e_0_ = bitcast<f32>(_e2785);
            collided_u002e_sroa_u002e_11_u002e_0_ = bitcast<f32>(_e2791);
            collided_u002e_sroa_u002e_12_u002e_0_ = _e2609;
            collided_u002e_sroa_u002e_17_u002e_0_ = _e2610;
            collided_u002e_sroa_u002e_20_u002e_0_ = _e2611;
            collided_u002e_sroa_u002e_23_u002e_0_ = ((_e2642 * (_e2615 - (_e2589 * _e2630))) - (_e2589 * _e2646));
            collided_u002e_sroa_u002e_26_u002e_0_ = ((_e2642 * (_e2621 - (_e2590 * _e2630))) - (_e2590 * _e2646));
            collided_u002e_sroa_u002e_27_u002e_0_ = ((_e2642 * (_e2627 - (_e2591 * _e2630))) - (_e2591 * _e2646));
            collided_u002e_sroa_u002e_28_u002e_0_ = bitcast<f32>(_e2666);
            collided_u002e_sroa_u002e_34_u002e_0_ = bitcast<f32>(_e2655);
            collided_u002e_sroa_u002e_38_u002e_0_ = bitcast<f32>(_e2672);
            collided_u002e_sroa_u002e_41_u002e_0_ = bitcast<f32>(_e2678);
            collided_u002e_sroa_u002e_44_u002e_0_ = bitcast<f32>(_e2684);
            collided_u002e_sroa_u002e_47_u002e_0_ = bitcast<f32>(_e2690);
            collided_u002e_sroa_u002e_50_u002e_0_ = bitcast<f32>(_e2696);
            collided_u002e_sroa_u002e_53_u002e_0_ = bitcast<f32>(_e2702);
            collided_u002e_sroa_u002e_56_u002e_0_ = bitcast<f32>(_e2708);
            collided_u002e_sroa_u002e_59_u002e_0_ = bitcast<f32>(_e2714);
            collided_u002e_sroa_u002e_62_u002e_0_ = bitcast<f32>(_e2720);
            collided_u002e_sroa_u002e_65_u002e_0_ = bitcast<f32>(_e2726);
            _0_ = bitcast<f32>(_e2732);
            collided_u002e_sroa_u002e_73_u002e_0_ = -(dot(vec3<f32>((_e2609 - _e1822), (_e2610 - _e1826), (_e2611 - _e1830)), vec3<f32>(_e1834, _e1838, _e1842)));
            collided_u002e_sroa_u002e_76_u002e_0_ = bitcast<f32>(_e2738);
            collided_u002e_sroa_u002e_79_u002e_0_ = bitcast<f32>(_e2744);
            collided_u002e_sroa_u002e_82_u002e_0_ = bitcast<f32>(_e2750);
            collided_u002e_sroa_u002e_85_u002e_0_ = bitcast<f32>(_e2756);
            collided_u002e_sroa_u002e_88_u002e_0_ = _e2762;
        }
    } else {
        let _e2827 = next[(0u + 1u)];
        let _e2833 = next[(0u + 2u)];
        let _e2839 = next[(0u + 3u)];
        let _e2845 = next[(0u + 4u)];
        let _e2851 = next[(0u + 5u)];
        let _e2855 = next[_e1239];
        let _e2859 = next[_e1245];
        let _e2863 = next[_e1251];
        let _e2867 = next[_e1257];
        let _e2873 = next[(0u + 10u)];
        let _e2879 = next[(0u + 11u)];
        let _e2883 = next[_e1227];
        let _e2887 = next[_e1233];
        let _e2893 = next[(0u + 14u)];
        let _e2899 = next[(0u + 15u)];
        let _e2905 = next[(0u + 16u)];
        let _e2911 = next[(0u + 17u)];
        let _e2917 = next[(0u + 18u)];
        let _e2923 = next[(0u + 19u)];
        let _e2929 = next[(0u + 20u)];
        let _e2935 = next[(0u + 21u)];
        let _e2941 = next[(0u + 22u)];
        let _e2947 = next[(0u + 23u)];
        let _e2953 = next[(0u + 24u)];
        let _e2959 = next[(0u + 25u)];
        let _e2965 = next[(0u + 26u)];
        let _e2971 = next[(0u + 27u)];
        let _e2977 = next[(0u + 28u)];
        let _e2983 = next[(0u + 29u)];
        let _e2989 = next[(0u + 30u)];
        collided_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e2827);
        collided_u002e_sroa_u002e_8_u002e_0_ = bitcast<f32>(_e2833);
        collided_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e2839);
        collided_u002e_sroa_u002e_10_u002e_0_ = bitcast<f32>(_e2845);
        collided_u002e_sroa_u002e_11_u002e_0_ = bitcast<f32>(_e2851);
        collided_u002e_sroa_u002e_12_u002e_0_ = bitcast<f32>(_e2855);
        collided_u002e_sroa_u002e_17_u002e_0_ = bitcast<f32>(_e2859);
        collided_u002e_sroa_u002e_20_u002e_0_ = bitcast<f32>(_e2863);
        collided_u002e_sroa_u002e_23_u002e_0_ = bitcast<f32>(_e2867);
        collided_u002e_sroa_u002e_26_u002e_0_ = bitcast<f32>(_e2873);
        collided_u002e_sroa_u002e_27_u002e_0_ = bitcast<f32>(_e2879);
        collided_u002e_sroa_u002e_28_u002e_0_ = bitcast<f32>(_e2883);
        collided_u002e_sroa_u002e_34_u002e_0_ = bitcast<f32>(_e2887);
        collided_u002e_sroa_u002e_38_u002e_0_ = bitcast<f32>(_e2893);
        collided_u002e_sroa_u002e_41_u002e_0_ = bitcast<f32>(_e2899);
        collided_u002e_sroa_u002e_44_u002e_0_ = bitcast<f32>(_e2905);
        collided_u002e_sroa_u002e_47_u002e_0_ = bitcast<f32>(_e2911);
        collided_u002e_sroa_u002e_50_u002e_0_ = bitcast<f32>(_e2917);
        collided_u002e_sroa_u002e_53_u002e_0_ = bitcast<f32>(_e2923);
        collided_u002e_sroa_u002e_56_u002e_0_ = bitcast<f32>(_e2929);
        collided_u002e_sroa_u002e_59_u002e_0_ = bitcast<f32>(_e2935);
        collided_u002e_sroa_u002e_62_u002e_0_ = bitcast<f32>(_e2941);
        collided_u002e_sroa_u002e_65_u002e_0_ = bitcast<f32>(_e2947);
        _0_ = bitcast<f32>(_e2953);
        collided_u002e_sroa_u002e_73_u002e_0_ = bitcast<f32>(_e2959);
        collided_u002e_sroa_u002e_76_u002e_0_ = bitcast<f32>(_e2965);
        collided_u002e_sroa_u002e_79_u002e_0_ = bitcast<f32>(_e2971);
        collided_u002e_sroa_u002e_82_u002e_0_ = bitcast<f32>(_e2977);
        collided_u002e_sroa_u002e_85_u002e_0_ = bitcast<f32>(_e2983);
        collided_u002e_sroa_u002e_88_u002e_0_ = _e2989;
    }
    let _e3021 = collided_u002e_sroa_u002e_7_u002e_0_;
    let _e3023 = collided_u002e_sroa_u002e_8_u002e_0_;
    let _e3025 = collided_u002e_sroa_u002e_9_u002e_0_;
    let _e3027 = collided_u002e_sroa_u002e_10_u002e_0_;
    let _e3029 = collided_u002e_sroa_u002e_11_u002e_0_;
    let _e3031 = collided_u002e_sroa_u002e_12_u002e_0_;
    let _e3033 = collided_u002e_sroa_u002e_17_u002e_0_;
    let _e3035 = collided_u002e_sroa_u002e_20_u002e_0_;
    let _e3037 = collided_u002e_sroa_u002e_23_u002e_0_;
    let _e3039 = collided_u002e_sroa_u002e_26_u002e_0_;
    let _e3041 = collided_u002e_sroa_u002e_27_u002e_0_;
    let _e3043 = collided_u002e_sroa_u002e_28_u002e_0_;
    let _e3045 = collided_u002e_sroa_u002e_34_u002e_0_;
    let _e3047 = collided_u002e_sroa_u002e_38_u002e_0_;
    let _e3049 = collided_u002e_sroa_u002e_41_u002e_0_;
    let _e3051 = collided_u002e_sroa_u002e_44_u002e_0_;
    let _e3053 = collided_u002e_sroa_u002e_47_u002e_0_;
    let _e3055 = collided_u002e_sroa_u002e_50_u002e_0_;
    let _e3057 = collided_u002e_sroa_u002e_53_u002e_0_;
    let _e3059 = collided_u002e_sroa_u002e_56_u002e_0_;
    let _e3061 = collided_u002e_sroa_u002e_59_u002e_0_;
    let _e3063 = collided_u002e_sroa_u002e_62_u002e_0_;
    let _e3065 = collided_u002e_sroa_u002e_65_u002e_0_;
    let _e3067 = _0_;
    let _e3069 = collided_u002e_sroa_u002e_73_u002e_0_;
    let _e3071 = collided_u002e_sroa_u002e_76_u002e_0_;
    let _e3073 = collided_u002e_sroa_u002e_79_u002e_0_;
    let _e3075 = collided_u002e_sroa_u002e_82_u002e_0_;
    let _e3077 = collided_u002e_sroa_u002e_85_u002e_0_;
    let _e3079 = collided_u002e_sroa_u002e_88_u002e_0_;
    let _e3082 = next[0u];
    if (_e3043 < _e3045) {
        if (_e1600 > 0f) {
            let _e3102 = uniform_struct_0_0_.f30_.w;
            let _e3103 = u32(_e3102);
            if (_e3103 == 0u) {
            } else {
                let _e3110 = atomicAdd((&atomic_storage_0_3_[2u]), 1u);
                if (_e3110 < _e3103) {
                    let _e3113 = (_e3110 << 3u);
                    storage_0_9_[_e3113] = 1f;
                    storage_0_9_[(_e3113 | 1u)] = _e3067;
                    storage_0_9_[(_e3113 | 2u)] = f32(_e3079);
                    storage_0_9_[(_e3113 | 3u)] = _e3031;
                    storage_0_9_[(_e3113 | 4u)] = _e3033;
                    storage_0_9_[(_e3113 | 5u)] = _e3035;
                    storage_0_9_[(_e3113 | 6u)] = _e3043;
                    storage_0_9_[(_e3113 | 7u)] = 0f;
                } else {
                    let _e3151 = atomicAdd((&atomic_storage_0_3_[3u]), 1u);
                }
            }
        }
        let _e3159 = uniform_struct_0_0_.f1_.y;
        let _e3172 = atomicAdd((&atomic_storage_0_3_[u32(_e3159)]), 1u);
        if (_e3172 < _e175) {
            let _e3175 = (_e3172 * 31u);
            storage_0_2_[_e3175] = _e3031;
            storage_0_2_[(_e3175 + 1u)] = _e3033;
            storage_0_2_[(_e3175 + 2u)] = _e3035;
            storage_0_2_[(_e3175 + 3u)] = _e3037;
            storage_0_2_[(_e3175 + 4u)] = _e3039;
            storage_0_2_[(_e3175 + 5u)] = _e3041;
            storage_0_2_[(_e3175 + 6u)] = _e3043;
            storage_0_2_[(_e3175 + 7u)] = _e3045;
            storage_0_2_[(_e3175 + 8u)] = _e3047;
            storage_0_2_[(_e3175 + 9u)] = _e3049;
            storage_0_2_[(_e3175 + 10u)] = _e3051;
            storage_0_2_[(_e3175 + 11u)] = _e3053;
            storage_0_2_[(_e3175 + 12u)] = _e3055;
            storage_0_2_[(_e3175 + 13u)] = _e3057;
            storage_0_2_[(_e3175 + 14u)] = _e3059;
            storage_0_2_[(_e3175 + 15u)] = _e3061;
            storage_0_2_[(_e3175 + 16u)] = _e3063;
            storage_0_2_[(_e3175 + 17u)] = _e3065;
            storage_0_2_[(_e3175 + 18u)] = _e3067;
            storage_0_2_[(_e3175 + 19u)] = _e3069;
            storage_0_2_[(_e3175 + 20u)] = _e3071;
            storage_0_2_[(_e3175 + 21u)] = _e3073;
            storage_0_2_[(_e3175 + 22u)] = _e3075;
            storage_0_2_[(_e3175 + 23u)] = _e3077;
            storage_0_2_[(_e3175 + 24u)] = bitcast<f32>(_e3082);
            storage_0_2_[(_e3175 + 25u)] = _e3021;
            storage_0_2_[(_e3175 + 26u)] = _e3023;
            storage_0_2_[(_e3175 + 27u)] = _e3025;
            storage_0_2_[(_e3175 + 28u)] = _e3027;
            storage_0_2_[(_e3175 + 29u)] = _e3029;
            storage_0_2_[(_e3175 + 30u)] = f32(_e3079);
        }
    } else {
        let _e3319 = uniform_struct_0_0_.f30_.w;
        let _e3320 = u32(_e3319);
        let _e3322 = (_e3320 == 0u);
        if ((bitcast<f32>(_e1230) >= bitcast<f32>(_e1236)) | !((_e1600 > 0f))) {
            if _e3322 {
            } else {
                let _e3327 = atomicAdd((&atomic_storage_0_3_[2u]), 1u);
                if (_e3327 < _e3320) {
                    let _e3330 = (_e3327 << 3u);
                    storage_0_9_[_e3330] = 0f;
                    storage_0_9_[(_e3330 | 1u)] = _e3067;
                    storage_0_9_[(_e3330 | 2u)] = f32(_e3079);
                    storage_0_9_[(_e3330 | 3u)] = _e3031;
                    storage_0_9_[(_e3330 | 4u)] = _e3033;
                    storage_0_9_[(_e3330 | 5u)] = _e3035;
                    storage_0_9_[(_e3330 | 6u)] = _e3043;
                    storage_0_9_[(_e3330 | 7u)] = 0f;
                } else {
                    let _e3368 = atomicAdd((&atomic_storage_0_3_[3u]), 1u);
                }
            }
        } else {
            if _e3322 {
            } else {
                let _e3373 = atomicAdd((&atomic_storage_0_3_[2u]), 1u);
                if (_e3373 < _e3320) {
                    let _e3376 = (_e3373 << 3u);
                    storage_0_9_[_e3376] = 1f;
                    storage_0_9_[(_e3376 | 1u)] = _e3067;
                    storage_0_9_[(_e3376 | 2u)] = f32(_e3079);
                    storage_0_9_[(_e3376 | 3u)] = _e3031;
                    storage_0_9_[(_e3376 | 4u)] = _e3033;
                    storage_0_9_[(_e3376 | 5u)] = _e3035;
                    storage_0_9_[(_e3376 | 6u)] = _e3043;
                    storage_0_9_[(_e3376 | 7u)] = 0f;
                } else {
                    let _e3414 = atomicAdd((&atomic_storage_0_3_[3u]), 1u);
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
    var _27_: array<u32, 31>;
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
    let _e49 = u32(_e48);
    let _e54 = storage_0_9_[(_e45 | 2u)];
    let _e60 = storage_0_9_[(_e45 | 1u)];
    let _e66 = storage_0_9_[(_e45 | 6u)];
    let _e72 = storage_0_9_[(_e45 | 3u)];
    let _e77 = storage_0_9_[(_e45 | 4u)];
    let _e82 = storage_0_9_[(_e45 | 5u)];
    let _e84 = u32(_e15);
    let _e85 = u32(_e23);
    if (u32(_e54) == u32(_e7)) {
    } else {
        return;
    }
    if (((1u << (_e49 & 31u)) & u32(_e11)) == 0u) {
        return;
    }
    let _e101 = ((((_e49 * 2654435769u) ^ (_e85 * 2654435769u)) ^ bitcast<u32>(_e60)) ^ bitcast<u32>(_e66));
    let _e106 = (((_e101 >> 16u) ^ _e101) * 2146121005u);
    let _e111 = (((_e106 >> 15u) ^ _e106) * 2221713035u);
    let _e114 = ((_e111 >> 16u) ^ _e111);
    let _e122 = uniform_struct_0_0_.f27_.y;
    let _e147 = uniform_struct_0_0_.f0_.w;
    let _e153 = uniform_struct_0_0_.f1_.x;
    if (_e84 == 0u) {
        return;
    }
    index_u002e_sroa_u002e_0_u002e_0_ = 0u;
    loop {
        let _e314 = index_u002e_sroa_u002e_0_u002e_0_;
        let _e322 = uniform_struct_0_0_.f1_.y;
        let _e335 = atomicAdd((&atomic_storage_0_3_[u32(_e322)]), 1u);
        let _e336 = (_e335 + bitcast<u32>(_e122));
        if (_e336 < u32(_e153)) {
            let _e341 = uniform_struct_0_0_.f6_.x;
            let _e345 = uniform_struct_0_0_.f6_.y;
            let _e349 = uniform_struct_0_0_.f6_.z;
            let _e353 = uniform_struct_0_0_.f6_.w;
            let _e357 = uniform_struct_0_0_.f8_.x;
            let _e361 = uniform_struct_0_0_.f8_.y;
            let _e365 = uniform_struct_0_0_.f8_.z;
            let _e373 = uniform_struct_0_0_.f3_.x;
            let _e377 = uniform_struct_0_0_.f3_.y;
            let _e381 = uniform_struct_0_0_.f3_.z;
            let _e385 = uniform_struct_0_0_.f3_.w;
            let _e393 = uniform_struct_0_0_.f2_.y;
            let _e397 = uniform_struct_0_0_.f2_.z;
            let _e401 = uniform_struct_0_0_.f2_.w;
            let _e405 = uniform_struct_0_0_.f9_.x;
            let _e409 = uniform_struct_0_0_.f9_.y;
            let _e413 = uniform_struct_0_0_.f9_.z;
            let _e417 = uniform_struct_0_0_.f9_.w;
            let _e421 = uniform_struct_0_0_.f10_.x;
            let _e425 = uniform_struct_0_0_.f10_.y;
            let _e429 = uniform_struct_0_0_.f10_.z;
            let _e433 = uniform_struct_0_0_.f10_.w;
            let _e437 = uniform_struct_0_0_.f7_.x;
            let _e449 = uniform_struct_0_0_.f7_.w;
            let _e453 = uniform_struct_0_0_.f26_.x;
            let _e457 = uniform_struct_0_0_.f26_.y;
            let _e469 = uniform_struct_0_0_.f28_.x;
            let _e473 = uniform_struct_0_0_.f28_.y;
            let _e477 = uniform_struct_0_0_.f28_.z;
            let _e481 = uniform_struct_0_0_.f28_.w;
            let _e485 = uniform_struct_0_0_.f29_.x;
            let _e501 = uniform_struct_0_0_.f19_.x;
            let _e505 = uniform_struct_0_0_.f19_.y;
            let _e509 = uniform_struct_0_0_.f19_.z;
            let _e513 = uniform_struct_0_0_.f19_.w;
            let _e517 = uniform_struct_0_0_.f20_.x;
            let _e521 = uniform_struct_0_0_.f20_.y;
            desc_1[(0u + 8u)] = (_e114 ^ bitcast<u32>(_e147));
            desc_1[(0u + 9u)] = bitcast<u32>(_e72);
            desc_1[(0u + 10u)] = bitcast<u32>(_e77);
            desc_1[(0u + 11u)] = bitcast<u32>(_e82);
            desc_1[(0u + 12u)] = u32(_e353);
            desc_1[(0u + 13u)] = bitcast<u32>(_e341);
            desc_1[(0u + 14u)] = bitcast<u32>(_e345);
            desc_1[(0u + 15u)] = bitcast<u32>(_e349);
            desc_1[(0u + 16u)] = bitcast<u32>(_e357);
            desc_1[(0u + 17u)] = bitcast<u32>(_e361);
            desc_1[(0u + 18u)] = bitcast<u32>(_e365);
            desc_1[(0u + 19u)] = bitcast<u32>(_e401);
            desc_1[(0u + 20u)] = bitcast<u32>(_e373);
            desc_1[(0u + 21u)] = bitcast<u32>(_e377);
            desc_1[(0u + 22u)] = bitcast<u32>(_e393);
            desc_1[(0u + 23u)] = bitcast<u32>(_e397);
            desc_1[(0u + 24u)] = bitcast<u32>(_e381);
            desc_1[(0u + 25u)] = bitcast<u32>(_e385);
            desc_1[0u] = bitcast<u32>(_e405);
            desc_1[(0u + 1u)] = bitcast<u32>(_e409);
            desc_1[(0u + 2u)] = bitcast<u32>(_e413);
            desc_1[(0u + 3u)] = bitcast<u32>(_e417);
            desc_1[(0u + 4u)] = bitcast<u32>(_e421);
            desc_1[(0u + 5u)] = bitcast<u32>(_e425);
            desc_1[(0u + 6u)] = bitcast<u32>(_e429);
            desc_1[(0u + 7u)] = bitcast<u32>(_e433);
            desc_1[(0u + 26u)] = bitcast<u32>(_e449);
            desc_1[(0u + 27u)] = bitcast<u32>(_e437);
            desc_1[(0u + 28u)] = bitcast<u32>(_e453);
            desc_1[(0u + 29u)] = bitcast<u32>(_e457);
            desc_1[(0u + 30u)] = bitcast<u32>(_e469);
            desc_1[(0u + 31u)] = bitcast<u32>(_e473);
            desc_1[(0u + 32u)] = bitcast<u32>(_e485);
            desc_1[(0u + 33u)] = bitcast<u32>(_e477);
            desc_1[(0u + 34u)] = bitcast<u32>(_e481);
            desc_1[(0u + 35u)] = bitcast<u32>(_e501);
            desc_1[(0u + 36u)] = bitcast<u32>(_e505);
            desc_1[(0u + 37u)] = bitcast<u32>(_e509);
            desc_1[(0u + 38u)] = bitcast<u32>(_e513);
            desc_1[(0u + 39u)] = bitcast<u32>(_e517);
            desc_1[(0u + 40u)] = bitcast<u32>(_e521);
            desc_1[(0u + 41u)] = _e85;
            let _e655 = (_e336 * 31u);
            let _e656 = (_e314 + _e114);
            let _e661 = desc_1[(0u + 8u)];
            let _e663 = (_e656 << 4u);
            let _e665 = (_e663 + 2654435769u);
            let _e670 = (((_e665 >> 16u) ^ _e665) * 2146121005u);
            let _e675 = (((_e670 >> 15u) ^ _e670) * 2221713035u);
            let _e679 = (((_e675 >> 16u) ^ _e675) ^ _e661);
            let _e684 = (((_e679 >> 16u) ^ _e679) * 2146121005u);
            let _e689 = (((_e684 >> 15u) ^ _e684) * 2221713035u);
            let _e697 = (f32(((_e689 >> 24u) ^ (_e689 >> 8u))) * 0.000000059604645f);
            let _e699 = (_e663 + 2654435770u);
            let _e704 = (((_e699 >> 16u) ^ _e699) * 2146121005u);
            let _e709 = (((_e704 >> 15u) ^ _e704) * 2221713035u);
            let _e713 = (((_e709 >> 16u) ^ _e709) ^ _e661);
            let _e718 = (((_e713 >> 16u) ^ _e713) * 2146121005u);
            let _e723 = (((_e718 >> 15u) ^ _e718) * 2221713035u);
            let _e731 = (f32(((_e723 >> 24u) ^ (_e723 >> 8u))) * 0.000000059604645f);
            let _e733 = (_e663 + 2654435771u);
            let _e738 = (((_e733 >> 16u) ^ _e733) * 2146121005u);
            let _e743 = (((_e738 >> 15u) ^ _e738) * 2221713035u);
            let _e747 = (((_e743 >> 16u) ^ _e743) ^ _e661);
            let _e752 = (((_e747 >> 16u) ^ _e747) * 2146121005u);
            let _e757 = (((_e752 >> 15u) ^ _e752) * 2221713035u);
            let _e765 = (f32(((_e757 >> 24u) ^ (_e757 >> 8u))) * 0.000000059604645f);
            let _e767 = (_e663 + 2654435772u);
            let _e772 = (((_e767 >> 16u) ^ _e767) * 2146121005u);
            let _e777 = (((_e772 >> 15u) ^ _e772) * 2221713035u);
            let _e781 = (((_e777 >> 16u) ^ _e777) ^ _e661);
            let _e786 = (((_e781 >> 16u) ^ _e781) * 2146121005u);
            let _e791 = (((_e786 >> 15u) ^ _e786) * 2221713035u);
            let _e799 = (f32(((_e791 >> 24u) ^ (_e791 >> 8u))) * 0.000000059604645f);
            let _e804 = desc_1[(0u + 12u)];
            let _e809 = desc_1[(0u + 13u)];
            let _e810 = bitcast<f32>(_e809);
            switch _e804 {
                case 1u: {
                    let _e814 = ((_e697 * 2f) + -1f);
                    let _e818 = ((_e731 * 2f) + -1f);
                    let _e822 = ((_e765 * 2f) + -1f);
                    if (((_e822 * _e822) + ((_e814 * _e814) + (_e818 * _e818))) > 0.000000000001f) {
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e814, _e818, _e822)).x;
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e814, _e818, _e822)).y;
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e814, _e818, _e822)).z;
                    } else {
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_7_u002e_0_ = 0f;
                    }
                    let _e849 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_0_u002e_0_;
                    let _e851 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_5_u002e_0_;
                    let _e853 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_16_u002e_sroa_u002e_7_u002e_0_;
                    let _e854 = (_e810 * _e799);
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = (_e854 * _e853);
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = (_e854 * _e851);
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e854 * _e849);
                }
                case 2u: {
                    let _e865 = desc_1[(0u + 15u)];
                    let _e871 = desc_1[(0u + 14u)];
                    let _e874 = (_e663 + 2654435774u);
                    let _e879 = (((_e874 >> 16u) ^ _e874) * 2146121005u);
                    let _e884 = (((_e879 >> 15u) ^ _e879) * 2221713035u);
                    let _e888 = (((_e884 >> 16u) ^ _e884) ^ _e661);
                    let _e893 = (((_e888 >> 16u) ^ _e888) * 2146121005u);
                    let _e898 = (((_e893 >> 15u) ^ _e893) * 2221713035u);
                    let _e908 = (_e663 + 2654435773u);
                    let _e913 = (((_e908 >> 16u) ^ _e908) * 2146121005u);
                    let _e918 = (((_e913 >> 15u) ^ _e913) * 2221713035u);
                    let _e922 = (((_e918 >> 16u) ^ _e918) ^ _e661);
                    let _e927 = (((_e922 >> 16u) ^ _e922) * 2146121005u);
                    let _e932 = (((_e927 >> 15u) ^ _e927) * 2221713035u);
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = ((((f32(((_e898 >> 24u) ^ (_e898 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e865));
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = ((((f32(((_e932 >> 24u) ^ (_e932 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e871));
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e810 * ((_e799 * 2f) + -1f));
                }
                default: {
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = 0f;
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = 0f;
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
            }
            let _e966 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_9_u002e_0_;
            let _e968 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_6_u002e_0_;
            let _e970 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_offset_u002e_sroa_u002e_0_u002e_0_;
            let _e987 = desc_1[(0u + 19u)];
            let _e990 = (1f - bitcast<f32>(_e987));
            let _e995 = desc_1[(0u + 16u)];
            let _e1001 = desc_1[(0u + 17u)];
            let _e1007 = desc_1[(0u + 18u)];
            let _e1012 = (bitcast<f32>(_e995) + (((_e697 * 2f) + -1f) * _e990));
            let _e1013 = (bitcast<f32>(_e1001) + (((_e731 * 2f) + -1f) * _e990));
            let _e1014 = ((((_e765 * 2f) + -1f) * _e990) + bitcast<f32>(_e1007));
            if ((((_e1012 * _e1012) + (_e1013 * _e1013)) + (_e1014 * _e1014)) > 0.000000000001f) {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e1012, _e1013, _e1014)).x;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e1012, _e1013, _e1014)).y;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e1012, _e1013, _e1014)).z;
            } else {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = 0f;
            }
            let _e1041 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_0_u002e_0_;
            let _e1043 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_5_u002e_0_;
            let _e1045 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_97_u002e_direction_u002e_sroa_u002e_7_u002e_0_;
            let _e1047 = (_e663 + 2654435778u);
            let _e1052 = (((_e1047 >> 16u) ^ _e1047) * 2146121005u);
            let _e1057 = (((_e1052 >> 15u) ^ _e1052) * 2221713035u);
            let _e1061 = (((_e1057 >> 16u) ^ _e1057) ^ _e661);
            let _e1066 = (((_e1061 >> 16u) ^ _e1061) * 2146121005u);
            let _e1071 = (((_e1066 >> 15u) ^ _e1066) * 2221713035u);
            let _e1081 = (_e663 + 2654435777u);
            let _e1086 = (((_e1081 >> 16u) ^ _e1081) * 2146121005u);
            let _e1091 = (((_e1086 >> 15u) ^ _e1086) * 2221713035u);
            let _e1095 = (((_e1091 >> 16u) ^ _e1091) ^ _e661);
            let _e1100 = (((_e1095 >> 16u) ^ _e1095) * 2146121005u);
            let _e1105 = (((_e1100 >> 15u) ^ _e1100) * 2221713035u);
            let _e1115 = (_e663 + 2654435776u);
            let _e1120 = (((_e1115 >> 16u) ^ _e1115) * 2146121005u);
            let _e1125 = (((_e1120 >> 15u) ^ _e1120) * 2221713035u);
            let _e1129 = (((_e1125 >> 16u) ^ _e1125) ^ _e661);
            let _e1134 = (((_e1129 >> 16u) ^ _e1129) * 2146121005u);
            let _e1139 = (((_e1134 >> 15u) ^ _e1134) * 2221713035u);
            let _e1149 = (_e663 + 2654435775u);
            let _e1154 = (((_e1149 >> 16u) ^ _e1149) * 2146121005u);
            let _e1159 = (((_e1154 >> 15u) ^ _e1154) * 2221713035u);
            let _e1163 = (((_e1159 >> 16u) ^ _e1159) ^ _e661);
            let _e1168 = (((_e1163 >> 16u) ^ _e1163) * 2146121005u);
            let _e1173 = (((_e1168 >> 15u) ^ _e1168) * 2221713035u);
            let _e1186 = desc_1[(0u + 20u)];
            let _e1192 = desc_1[(0u + 21u)];
            let _e1194 = mix(bitcast<f32>(_e1186), bitcast<f32>(_e1192), (f32(((_e1173 >> 24u) ^ (_e1173 >> 8u))) * 0.000000059604645f));
            let _e1199 = desc_1[(0u + 22u)];
            let _e1205 = desc_1[(0u + 23u)];
            let _e1212 = desc_1[(0u + 29u)];
            let _e1213 = bitcast<f32>(_e1212);
            let _e1224 = desc_1[(0u + 9u)];
            let _e1230 = desc_1[(0u + 10u)];
            let _e1236 = desc_1[(0u + 11u)];
            let _e1238 = (_e970 + bitcast<f32>(_e1224));
            let _e1239 = (_e968 + bitcast<f32>(_e1230));
            let _e1240 = (_e966 + bitcast<f32>(_e1236));
            let _e1248 = desc_1[(0u + 24u)];
            let _e1254 = desc_1[(0u + 25u)];
            let _e1258 = desc_1[0u];
            let _e1264 = desc_1[(0u + 1u)];
            let _e1270 = desc_1[(0u + 2u)];
            let _e1276 = desc_1[(0u + 3u)];
            let _e1282 = desc_1[(0u + 4u)];
            let _e1288 = desc_1[(0u + 5u)];
            let _e1294 = desc_1[(0u + 6u)];
            let _e1300 = desc_1[(0u + 7u)];
            let _e1306 = desc_1[(0u + 35u)];
            let _e1312 = desc_1[(0u + 36u)];
            let _e1318 = desc_1[(0u + 37u)];
            let _e1324 = desc_1[(0u + 38u)];
            let _e1330 = desc_1[(0u + 39u)];
            let _e1336 = desc_1[(0u + 40u)];
            let _e1349 = desc_1[(0u + 26u)];
            let _e1355 = desc_1[(0u + 27u)];
            let _e1361 = desc_1[(0u + 28u)];
            let _e1368 = desc_1[(0u + 30u)];
            let _e1374 = desc_1[(0u + 31u)];
            let _e1380 = desc_1[(0u + 32u)];
            let _e1386 = desc_1[(0u + 33u)];
            let _e1392 = desc_1[(0u + 34u)];
            let _e1398 = desc_1[(0u + 41u)];
            _27_[(0u + 6u)] = bitcast<u32>(_e1238);
            _27_[(0u + 7u)] = bitcast<u32>(_e1239);
            _27_[(0u + 8u)] = bitcast<u32>(_e1240);
            _27_[(0u + 9u)] = bitcast<u32>((_e1041 * _e1194));
            _27_[(0u + 10u)] = bitcast<u32>((_e1043 * _e1194));
            _27_[(0u + 11u)] = bitcast<u32>((_e1045 * _e1194));
            _27_[(0u + 12u)] = bitcast<u32>(0f);
            _27_[(0u + 13u)] = bitcast<u32>(mix(bitcast<f32>(_e1199), bitcast<f32>(_e1205), (f32(((_e1139 >> 24u) ^ (_e1139 >> 8u))) * 0.000000059604645f)));
            _27_[(0u + 14u)] = bitcast<u32>(bitcast<f32>(_e1248));
            _27_[(0u + 15u)] = bitcast<u32>(bitcast<f32>(_e1254));
            _27_[(0u + 16u)] = bitcast<u32>(bitcast<f32>(_e1258));
            _27_[(0u + 17u)] = bitcast<u32>(bitcast<f32>(_e1264));
            _27_[(0u + 18u)] = bitcast<u32>(bitcast<f32>(_e1270));
            _27_[(0u + 19u)] = bitcast<u32>(bitcast<f32>(_e1276));
            _27_[(0u + 20u)] = bitcast<u32>(bitcast<f32>(_e1282));
            _27_[(0u + 21u)] = bitcast<u32>(bitcast<f32>(_e1288));
            _27_[(0u + 22u)] = bitcast<u32>(bitcast<f32>(_e1294));
            _27_[(0u + 23u)] = bitcast<u32>(bitcast<f32>(_e1300));
            _27_[(0u + 24u)] = _e656;
            _27_[(0u + 25u)] = bitcast<u32>(-(dot(vec3<f32>((_e1238 - bitcast<f32>(_e1306)), (_e1239 - bitcast<f32>(_e1312)), (_e1240 - bitcast<f32>(_e1318))), vec3<f32>(bitcast<f32>(_e1324), bitcast<f32>(_e1330), bitcast<f32>(_e1336)))));
            _27_[(0u + 26u)] = bitcast<u32>(bitcast<f32>(_e1349));
            _27_[(0u + 27u)] = bitcast<u32>(bitcast<f32>(_e1355));
            _27_[(0u + 28u)] = bitcast<u32>(select(0f, ((f32(((_e1105 >> 24u) ^ (_e1105 >> 8u))) * 0.000000059604645f) * 6.2831855f), (_e1213 > 0f)));
            _27_[(0u + 29u)] = bitcast<u32>(mix(bitcast<f32>(_e1361), _e1213, (f32(((_e1071 >> 24u) ^ (_e1071 >> 8u))) * 0.000000059604645f)));
            _27_[0u] = bitcast<u32>(0f);
            _27_[(0u + 1u)] = bitcast<u32>(bitcast<f32>(_e1368));
            _27_[(0u + 2u)] = bitcast<u32>(bitcast<f32>(_e1374));
            _27_[(0u + 3u)] = bitcast<u32>(bitcast<f32>(_e1380));
            _27_[(0u + 4u)] = bitcast<u32>(bitcast<f32>(_e1386));
            _27_[(0u + 5u)] = bitcast<u32>(bitcast<f32>(_e1392));
            _27_[(0u + 30u)] = _e1398;
            let _e1554 = _27_[(0u + 6u)];
            storage_0_2_[_e655] = bitcast<f32>(_e1554);
            let _e1562 = _27_[(0u + 7u)];
            storage_0_2_[(_e655 + 1u)] = bitcast<f32>(_e1562);
            let _e1570 = _27_[(0u + 8u)];
            storage_0_2_[(_e655 + 2u)] = bitcast<f32>(_e1570);
            let _e1578 = _27_[(0u + 9u)];
            storage_0_2_[(_e655 + 3u)] = bitcast<f32>(_e1578);
            let _e1586 = _27_[(0u + 10u)];
            storage_0_2_[(_e655 + 4u)] = bitcast<f32>(_e1586);
            let _e1594 = _27_[(0u + 11u)];
            storage_0_2_[(_e655 + 5u)] = bitcast<f32>(_e1594);
            let _e1602 = _27_[(0u + 12u)];
            storage_0_2_[(_e655 + 6u)] = bitcast<f32>(_e1602);
            let _e1610 = _27_[(0u + 13u)];
            storage_0_2_[(_e655 + 7u)] = bitcast<f32>(_e1610);
            let _e1618 = _27_[(0u + 14u)];
            storage_0_2_[(_e655 + 8u)] = bitcast<f32>(_e1618);
            let _e1626 = _27_[(0u + 15u)];
            storage_0_2_[(_e655 + 9u)] = bitcast<f32>(_e1626);
            let _e1634 = _27_[(0u + 16u)];
            storage_0_2_[(_e655 + 10u)] = bitcast<f32>(_e1634);
            let _e1642 = _27_[(0u + 17u)];
            storage_0_2_[(_e655 + 11u)] = bitcast<f32>(_e1642);
            let _e1650 = _27_[(0u + 18u)];
            storage_0_2_[(_e655 + 12u)] = bitcast<f32>(_e1650);
            let _e1658 = _27_[(0u + 19u)];
            storage_0_2_[(_e655 + 13u)] = bitcast<f32>(_e1658);
            let _e1666 = _27_[(0u + 20u)];
            storage_0_2_[(_e655 + 14u)] = bitcast<f32>(_e1666);
            let _e1674 = _27_[(0u + 21u)];
            storage_0_2_[(_e655 + 15u)] = bitcast<f32>(_e1674);
            let _e1682 = _27_[(0u + 22u)];
            storage_0_2_[(_e655 + 16u)] = bitcast<f32>(_e1682);
            let _e1690 = _27_[(0u + 23u)];
            storage_0_2_[(_e655 + 17u)] = bitcast<f32>(_e1690);
            let _e1698 = _27_[(0u + 24u)];
            storage_0_2_[(_e655 + 18u)] = bitcast<f32>(_e1698);
            let _e1706 = _27_[(0u + 25u)];
            storage_0_2_[(_e655 + 19u)] = bitcast<f32>(_e1706);
            let _e1714 = _27_[(0u + 26u)];
            storage_0_2_[(_e655 + 20u)] = bitcast<f32>(_e1714);
            let _e1722 = _27_[(0u + 27u)];
            storage_0_2_[(_e655 + 21u)] = bitcast<f32>(_e1722);
            let _e1730 = _27_[(0u + 28u)];
            storage_0_2_[(_e655 + 22u)] = bitcast<f32>(_e1730);
            let _e1738 = _27_[(0u + 29u)];
            storage_0_2_[(_e655 + 23u)] = bitcast<f32>(_e1738);
            let _e1746 = _27_[0u];
            storage_0_2_[(_e655 + 24u)] = bitcast<f32>(_e1746);
            let _e1754 = _27_[(0u + 1u)];
            storage_0_2_[(_e655 + 25u)] = bitcast<f32>(_e1754);
            let _e1762 = _27_[(0u + 2u)];
            storage_0_2_[(_e655 + 26u)] = bitcast<f32>(_e1762);
            let _e1770 = _27_[(0u + 3u)];
            storage_0_2_[(_e655 + 27u)] = bitcast<f32>(_e1770);
            let _e1778 = _27_[(0u + 4u)];
            storage_0_2_[(_e655 + 28u)] = bitcast<f32>(_e1778);
            let _e1786 = _27_[(0u + 5u)];
            storage_0_2_[(_e655 + 29u)] = bitcast<f32>(_e1786);
            let _e1794 = _27_[(0u + 30u)];
            storage_0_2_[(_e655 + 30u)] = f32(_e1794);
        }
        let _e1799 = (_e314 + 1u);
        if (_e1799 == _e84) {
            break;
        } else {
            index_u002e_sroa_u002e_0_u002e_0_ = _e1799;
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
