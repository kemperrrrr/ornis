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
    let _e44 = (_e41 * 24u);
    storage_0_2_[_e44] = 0f;
    storage_0_2_[(_e44 | 1u)] = 0f;
    storage_0_2_[(_e44 | 2u)] = 0f;
    storage_0_2_[(_e44 | 3u)] = 0f;
    storage_0_2_[(_e44 | 4u)] = 0f;
    storage_0_2_[(_e44 | 5u)] = 0f;
    storage_0_2_[(_e44 | 6u)] = 0f;
    storage_0_2_[(_e44 | 7u)] = 0f;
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
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_10_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_7_u002e_0_: f32;
    var collided_u002e_sroa_u002e_0_u002e_1_: f32;
    var collided_u002e_sroa_u002e_10_u002e_1_: f32;
    var collided_u002e_sroa_u002e_13_u002e_1_: f32;
    var collided_u002e_sroa_u002e_14_u002e_1_: f32;
    var collided_u002e_sroa_u002e_15_u002e_1_: f32;
    var collided_u002e_sroa_u002e_19_u002e_1_: f32;
    var collided_u002e_sroa_u002e_23_u002e_1_: f32;
    var collided_u002e_sroa_u002e_26_u002e_1_: f32;
    var collided_u002e_sroa_u002e_29_u002e_1_: f32;
    var collided_u002e_sroa_u002e_32_u002e_1_: f32;
    var collided_u002e_sroa_u002e_35_u002e_1_: f32;
    var collided_u002e_sroa_u002e_38_u002e_1_: f32;
    var collided_u002e_sroa_u002e_41_u002e_1_: f32;
    var collided_u002e_sroa_u002e_44_u002e_1_: f32;
    var collided_u002e_sroa_u002e_47_u002e_1_: f32;
    var collided_u002e_sroa_u002e_50_u002e_1_: f32;
    var collided_u002e_sroa_u002e_56_u002e_1_: f32;
    var collided_u002e_sroa_u002e_8_u002e_1_: f32;
    var collided_u002e_sroa_u002e_9_u002e_1_: f32;
    var low_raw_u002e_sroa_u002e_0_u002e_1_: f32;
    var low_raw_u002e_sroa_u002e_0_u002e_1_1: f32;
    var low_u002e_sroa_u002e_0_u002e_2_: u32;
    var low_u002e_sroa_u002e_0_u002e_2_1: u32;
    var next: array<u32, 24>;
    var previous: array<u32, 24>;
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
    let _e179 = (global_invocation_id_3.x * 24u);
    let _e182 = storage_0_1_[_e179];
    let _e187 = storage_0_1_[(_e179 | 1u)];
    let _e192 = storage_0_1_[(_e179 | 2u)];
    let _e197 = storage_0_1_[(_e179 | 3u)];
    let _e202 = storage_0_1_[(_e179 | 4u)];
    let _e207 = storage_0_1_[(_e179 | 5u)];
    let _e212 = storage_0_1_[(_e179 | 6u)];
    let _e217 = storage_0_1_[(_e179 | 7u)];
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
    previous[0u] = bitcast<u32>(_e182);
    previous[(0u + 1u)] = bitcast<u32>(_e187);
    previous[(0u + 2u)] = bitcast<u32>(_e192);
    previous[(0u + 3u)] = bitcast<u32>(_e197);
    previous[(0u + 4u)] = bitcast<u32>(_e202);
    previous[(0u + 5u)] = bitcast<u32>(_e207);
    previous[(0u + 6u)] = bitcast<u32>(_e212);
    previous[(0u + 7u)] = bitcast<u32>(_e217);
    previous[(0u + 8u)] = bitcast<u32>(_e222);
    previous[(0u + 9u)] = bitcast<u32>(_e227);
    previous[(0u + 10u)] = bitcast<u32>(_e232);
    previous[(0u + 11u)] = bitcast<u32>(_e237);
    previous[(0u + 12u)] = bitcast<u32>(_e242);
    previous[(0u + 13u)] = bitcast<u32>(_e247);
    previous[(0u + 14u)] = bitcast<u32>(_e252);
    previous[(0u + 15u)] = bitcast<u32>(_e257);
    previous[(0u + 16u)] = bitcast<u32>(_e262);
    previous[(0u + 17u)] = bitcast<u32>(_e267);
    previous[(0u + 18u)] = bitcast<u32>(_e272);
    previous[(0u + 19u)] = bitcast<u32>(_e277);
    previous[(0u + 20u)] = bitcast<u32>(_e282);
    previous[(0u + 21u)] = bitcast<u32>(_e287);
    previous[(0u + 22u)] = bitcast<u32>(_e292);
    previous[(0u + 23u)] = bitcast<u32>(_e297);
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
    let _e526 = step_[0u];
    let _e531 = step_[(0u + 1u)];
    let _e532 = bitcast<f32>(_e531);
    let _e537 = step_[(0u + 2u)];
    let _e538 = bitcast<f32>(_e537);
    let _e543 = step_[(0u + 3u)];
    let _e544 = bitcast<f32>(_e543);
    let _e549 = step_[(0u + 4u)];
    let _e550 = bitcast<f32>(_e549);
    let _e555 = step_[(0u + 5u)];
    let _e556 = bitcast<f32>(_e555);
    let _e559 = previous[0u];
    let _e560 = bitcast<f32>(_e559);
    let _e565 = previous[(0u + 1u)];
    let _e566 = bitcast<f32>(_e565);
    let _e571 = previous[(0u + 2u)];
    let _e572 = bitcast<f32>(_e571);
    switch _e526 {
        case 1u: {
            let _e573 = (_e532 - _e560);
            let _e574 = (_e538 - _e566);
            let _e575 = (_e544 - _e572);
            let _e578 = dot(vec3<f32>(_e573, _e574, _e575), vec3<f32>(_e573, _e574, _e575));
            if !((_e578 <= 0.00000001f)) {
                let _e592 = ((_e550 * (1f / ((_e578 / (_e556 * _e556)) + 1f))) * (1f / sqrt(_e578)));
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (_e575 * _e592);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (_e574 * _e592);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (_e573 * _e592);
            } else {
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        }
        case 2u: {
            let _e609 = step_[(0u + 7u)];
            let _e610 = bitcast<f32>(_e609);
            let _e615 = step_[(0u + 6u)];
            let _e616 = bitcast<f32>(_e615);
            let _e617 = (_e560 - _e532);
            let _e618 = (_e566 - _e538);
            let _e619 = (_e572 - _e544);
            let _e638 = (_e550 * (1f / ((_e616 * (_e616 * dot(vec3<f32>(_e617, _e618, _e619), vec3<f32>(_e617, _e618, _e619)))) + 1f)));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (sin((_e610 + (_e617 * _e616))) * _e638);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (sin((_e610 + (_e619 * _e616))) * _e638);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (sin((_e610 + (_e618 * _e616))) * _e638);
        }
        default: {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    }
    let _e652 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_10_u002e_0_;
    let _e654 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_7_u002e_0_;
    let _e656 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_143_u002e_field_u002e_sroa_u002e_0_u002e_0_;
    let _e661 = step_[(0u + 9u)];
    let _e667 = step_[(0u + 10u)];
    let _e673 = step_[(0u + 11u)];
    let _e679 = step_[(0u + 12u)];
    let _e685 = step_[(0u + 13u)];
    let _e691 = step_[(0u + 14u)];
    let _e703 = previous[(0u + 3u)];
    let _e704 = bitcast<f32>(_e703);
    let _e709 = step_[(0u + 15u)];
    let _e710 = bitcast<f32>(_e709);
    let _e715 = step_[(0u + 8u)];
    let _e716 = bitcast<f32>(_e715);
    let _e720 = (_e704 + (_e716 * ((_e656 + (bitcast<f32>(_e661) + bitcast<f32>(_e679))) - (_e704 * _e710))));
    let _e725 = previous[(0u + 4u)];
    let _e726 = bitcast<f32>(_e725);
    let _e730 = (_e726 + (_e716 * ((_e654 + (bitcast<f32>(_e667) + bitcast<f32>(_e685))) - (_e710 * _e726))));
    let _e735 = previous[(0u + 5u)];
    let _e736 = bitcast<f32>(_e735);
    let _e740 = (_e736 + (_e716 * ((_e652 + (bitcast<f32>(_e673) + bitcast<f32>(_e691))) - (_e710 * _e736))));
    let _e744 = (_e560 + (_e716 * _e720));
    let _e745 = (_e566 + (_e716 * _e730));
    let _e746 = (_e572 + (_e716 * _e740));
    let _e751 = previous[(0u + 6u)];
    let _e758 = previous[(0u + 7u)];
    let _e764 = previous[(0u + 8u)];
    let _e770 = previous[(0u + 9u)];
    let _e776 = previous[(0u + 10u)];
    let _e782 = previous[(0u + 11u)];
    let _e788 = previous[(0u + 12u)];
    let _e794 = previous[(0u + 13u)];
    let _e800 = previous[(0u + 14u)];
    let _e806 = previous[(0u + 15u)];
    let _e812 = previous[(0u + 16u)];
    let _e818 = previous[(0u + 17u)];
    let _e824 = previous[(0u + 18u)];
    let _e829 = step_[(0u + 16u)];
    let _e835 = step_[(0u + 17u)];
    let _e841 = step_[(0u + 18u)];
    let _e847 = step_[(0u + 19u)];
    let _e853 = step_[(0u + 20u)];
    let _e859 = step_[(0u + 21u)];
    let _e872 = previous[(0u + 20u)];
    let _e878 = previous[(0u + 21u)];
    let _e884 = previous[(0u + 22u)];
    let _e890 = previous[(0u + 23u)];
    let _e891 = bitcast<f32>(_e890);
    next[0u] = bitcast<u32>(_e744);
    next[(0u + 1u)] = bitcast<u32>(_e745);
    next[(0u + 2u)] = bitcast<u32>(_e746);
    next[(0u + 3u)] = bitcast<u32>(_e720);
    next[(0u + 4u)] = bitcast<u32>(_e730);
    next[(0u + 5u)] = bitcast<u32>(_e740);
    next[(0u + 6u)] = bitcast<u32>((_e716 + bitcast<f32>(_e751)));
    next[(0u + 7u)] = bitcast<u32>(bitcast<f32>(_e758));
    next[(0u + 8u)] = bitcast<u32>(bitcast<f32>(_e764));
    next[(0u + 9u)] = bitcast<u32>(bitcast<f32>(_e770));
    next[(0u + 10u)] = bitcast<u32>(bitcast<f32>(_e776));
    next[(0u + 11u)] = bitcast<u32>(bitcast<f32>(_e782));
    next[(0u + 12u)] = bitcast<u32>(bitcast<f32>(_e788));
    next[(0u + 13u)] = bitcast<u32>(bitcast<f32>(_e794));
    next[(0u + 14u)] = bitcast<u32>(bitcast<f32>(_e800));
    next[(0u + 15u)] = bitcast<u32>(bitcast<f32>(_e806));
    next[(0u + 16u)] = bitcast<u32>(bitcast<f32>(_e812));
    next[(0u + 17u)] = bitcast<u32>(bitcast<f32>(_e818));
    next[(0u + 18u)] = _e824;
    next[(0u + 19u)] = bitcast<u32>(-(dot(vec3<f32>((_e744 - bitcast<f32>(_e829)), (_e745 - bitcast<f32>(_e835)), (_e746 - bitcast<f32>(_e841))), vec3<f32>(bitcast<f32>(_e847), bitcast<f32>(_e853), bitcast<f32>(_e859)))));
    next[(0u + 20u)] = bitcast<u32>(bitcast<f32>(_e872));
    next[(0u + 21u)] = bitcast<u32>(bitcast<f32>(_e878));
    next[(0u + 22u)] = bitcast<u32>((fract(((bitcast<f32>(_e884) + (_e716 * _e891)) / 6.2831855f)) * 6.2831855f));
    next[(0u + 23u)] = bitcast<u32>(_e891);
    let _e1019 = uniform_struct_0_0_.f23_.x;
    let _e1023 = uniform_struct_0_0_.f23_.y;
    let _e1027 = uniform_struct_0_0_.f23_.z;
    let _e1036 = next[0u];
    let _e1037 = bitcast<f32>(_e1036);
    let _e1042 = next[(0u + 1u)];
    let _e1043 = bitcast<f32>(_e1042);
    let _e1048 = next[(0u + 2u)];
    let _e1049 = bitcast<f32>(_e1048);
    if (_e1019 == 0f) {
        let _e1054 = next[(0u + 3u)];
        let _e1060 = next[(0u + 4u)];
        let _e1066 = next[(0u + 5u)];
        let _e1072 = next[(0u + 6u)];
        let _e1078 = next[(0u + 7u)];
        let _e1084 = next[(0u + 8u)];
        let _e1090 = next[(0u + 9u)];
        let _e1096 = next[(0u + 10u)];
        let _e1102 = next[(0u + 11u)];
        let _e1108 = next[(0u + 12u)];
        let _e1114 = next[(0u + 13u)];
        let _e1120 = next[(0u + 14u)];
        let _e1126 = next[(0u + 15u)];
        let _e1132 = next[(0u + 16u)];
        let _e1138 = next[(0u + 17u)];
        let _e1144 = next[(0u + 18u)];
        let _e1150 = next[(0u + 19u)];
        collided_u002e_sroa_u002e_0_u002e_1_ = _e1037;
        collided_u002e_sroa_u002e_8_u002e_1_ = _e1043;
        collided_u002e_sroa_u002e_9_u002e_1_ = _e1049;
        collided_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e1054);
        collided_u002e_sroa_u002e_13_u002e_1_ = bitcast<f32>(_e1060);
        collided_u002e_sroa_u002e_14_u002e_1_ = bitcast<f32>(_e1066);
        collided_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e1072);
        collided_u002e_sroa_u002e_19_u002e_1_ = bitcast<f32>(_e1078);
        collided_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e1084);
        collided_u002e_sroa_u002e_26_u002e_1_ = bitcast<f32>(_e1090);
        collided_u002e_sroa_u002e_29_u002e_1_ = bitcast<f32>(_e1096);
        collided_u002e_sroa_u002e_32_u002e_1_ = bitcast<f32>(_e1102);
        collided_u002e_sroa_u002e_35_u002e_1_ = bitcast<f32>(_e1108);
        collided_u002e_sroa_u002e_38_u002e_1_ = bitcast<f32>(_e1114);
        collided_u002e_sroa_u002e_41_u002e_1_ = bitcast<f32>(_e1120);
        collided_u002e_sroa_u002e_44_u002e_1_ = bitcast<f32>(_e1126);
        collided_u002e_sroa_u002e_47_u002e_1_ = bitcast<f32>(_e1132);
        collided_u002e_sroa_u002e_50_u002e_1_ = bitcast<f32>(_e1138);
        _0_ = bitcast<f32>(_e1144);
        collided_u002e_sroa_u002e_56_u002e_1_ = bitcast<f32>(_e1150);
    } else {
        let _e1175 = uniform_struct_0_0_.f11_.x;
        let _e1180 = uniform_struct_0_0_.f12_.x;
        let _e1186 = uniform_struct_0_0_.f13_.x;
        let _e1192 = uniform_struct_0_0_.f14_.x;
        let _e1197 = uniform_struct_0_0_.f11_.y;
        let _e1202 = uniform_struct_0_0_.f12_.y;
        let _e1208 = uniform_struct_0_0_.f13_.y;
        let _e1214 = uniform_struct_0_0_.f14_.y;
        let _e1219 = uniform_struct_0_0_.f11_.w;
        let _e1224 = uniform_struct_0_0_.f12_.w;
        let _e1230 = uniform_struct_0_0_.f13_.w;
        let _e1236 = uniform_struct_0_0_.f14_.w;
        let _e1237 = (_e1236 + (((_e1037 * _e1219) + (_e1043 * _e1224)) + (_e1049 * _e1230)));
        let _e1243 = select(0f, (1f / _e1237), (_e1237 > 0.000001f));
        let _e1244 = ((_e1192 + (((_e1037 * _e1175) + (_e1043 * _e1180)) + (_e1049 * _e1186))) * _e1243);
        let _e1245 = ((_e1214 + (((_e1037 * _e1197) + (_e1043 * _e1202)) + (_e1049 * _e1208))) * _e1243);
        let _e1247 = textureDimensions(tex_0_6_);
        let _e1254 = f32(_e1247.x);
        let _e1255 = (((_e1244 * 0.5f) + 0.5f) * _e1254);
        if ((_e1247.x != 0u) & !((_e1255 <= 0f))) {
            if (_e1255 < _e1254) {
                _0_u002e_sroa_u002e_0_u002e_0_2 = u32(_e1255);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_2 = (_e1247.x + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_2 = 0u;
        }
        let _e1271 = _0_u002e_sroa_u002e_0_u002e_0_2;
        let _e1276 = f32(_e1247.y);
        let _e1277 = ((0.5f - (_e1245 * 0.5f)) * _e1276);
        if ((_e1247.y != 0u) & !((_e1277 <= 0f))) {
            if (_e1277 < _e1276) {
                _0_u002e_sroa_u002e_0_u002e_0_4 = u32(_e1277);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_4 = (_e1247.y + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_4 = 0u;
        }
        let _e1293 = _0_u002e_sroa_u002e_0_u002e_0_4;
        if (_e1243 == 0f) {
            _0_u002e_sroa_u002e_0_u002e_0_ = -1f;
        } else {
            let _e1303 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e1271), bitcast<i32>(_e1293)), 0u);
            if !((_e1303 >= 1f)) {
                let _e1310 = uniform_struct_0_0_.f15_.w;
                let _e1315 = uniform_struct_0_0_.f16_.w;
                let _e1321 = uniform_struct_0_0_.f17_.w;
                let _e1327 = uniform_struct_0_0_.f18_.w;
                let _e1328 = (_e1327 + (((_e1244 * _e1310) + (_e1245 * _e1315)) + (_e1303 * _e1321)));
                let _e1332 = select(0.000001f, _e1328, (_e1328 > 0.000001f));
                let _e1336 = uniform_struct_0_0_.f15_.x;
                let _e1341 = uniform_struct_0_0_.f16_.x;
                let _e1347 = uniform_struct_0_0_.f17_.x;
                let _e1353 = uniform_struct_0_0_.f18_.x;
                let _e1359 = uniform_struct_0_0_.f15_.y;
                let _e1364 = uniform_struct_0_0_.f16_.y;
                let _e1370 = uniform_struct_0_0_.f17_.y;
                let _e1376 = uniform_struct_0_0_.f18_.y;
                let _e1382 = uniform_struct_0_0_.f15_.z;
                let _e1387 = uniform_struct_0_0_.f16_.z;
                let _e1393 = uniform_struct_0_0_.f17_.z;
                let _e1399 = uniform_struct_0_0_.f18_.z;
                let _e1405 = uniform_struct_0_0_.f19_.x;
                let _e1409 = uniform_struct_0_0_.f19_.y;
                let _e1413 = uniform_struct_0_0_.f19_.z;
                let _e1417 = uniform_struct_0_0_.f19_.w;
                let _e1421 = uniform_struct_0_0_.f20_.x;
                let _e1425 = uniform_struct_0_0_.f20_.y;
                _0_u002e_sroa_u002e_0_u002e_0_ = dot(vec3<f32>((((_e1353 + (((_e1244 * _e1336) + (_e1245 * _e1341)) + (_e1303 * _e1347))) / _e1332) - _e1405), (((_e1376 + (((_e1244 * _e1359) + (_e1245 * _e1364)) + (_e1303 * _e1370))) / _e1332) - _e1409), (((_e1399 + (((_e1244 * _e1382) + (_e1245 * _e1387)) + (_e1303 * _e1393))) / _e1332) - _e1413)), vec3<f32>(_e1417, _e1421, _e1425));
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = -1f;
            }
        }
        let _e1444 = _0_u002e_sroa_u002e_0_u002e_0_;
        if !((_e1444 <= 0f)) {
            let _e1451 = uniform_struct_0_0_.f19_.x;
            let _e1455 = uniform_struct_0_0_.f19_.y;
            let _e1459 = uniform_struct_0_0_.f19_.z;
            let _e1463 = uniform_struct_0_0_.f19_.w;
            let _e1467 = uniform_struct_0_0_.f20_.x;
            let _e1471 = uniform_struct_0_0_.f20_.y;
            let _e1483 = uniform_struct_0_0_.f19_.x;
            let _e1487 = uniform_struct_0_0_.f19_.y;
            let _e1491 = uniform_struct_0_0_.f19_.z;
            let _e1495 = uniform_struct_0_0_.f19_.w;
            let _e1499 = uniform_struct_0_0_.f20_.x;
            let _e1503 = uniform_struct_0_0_.f20_.y;
            let _e1517 = dot(vec3<f32>((_e1037 - _e1483), (_e1043 - _e1487), (_e1049 - _e1491)), vec3<f32>(_e1495, _e1499, _e1503));
            if !((_e1517 <= _e1444)) {
                if (_e1019 == 1f) {
                    let _e1526 = next[(0u + 3u)];
                    let _e1532 = next[(0u + 4u)];
                    let _e1538 = next[(0u + 5u)];
                    let _e1544 = next[(0u + 6u)];
                    let _e1545 = bitcast<f32>(_e1544);
                    let _e1550 = next[(0u + 19u)];
                    let _e1556 = next[(0u + 8u)];
                    let _e1562 = next[(0u + 9u)];
                    let _e1568 = next[(0u + 10u)];
                    let _e1574 = next[(0u + 11u)];
                    let _e1580 = next[(0u + 12u)];
                    let _e1586 = next[(0u + 13u)];
                    let _e1592 = next[(0u + 14u)];
                    let _e1598 = next[(0u + 15u)];
                    let _e1604 = next[(0u + 16u)];
                    let _e1610 = next[(0u + 17u)];
                    let _e1616 = next[(0u + 18u)];
                    collided_u002e_sroa_u002e_0_u002e_1_ = _e1037;
                    collided_u002e_sroa_u002e_8_u002e_1_ = _e1043;
                    collided_u002e_sroa_u002e_9_u002e_1_ = _e1049;
                    collided_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e1526);
                    collided_u002e_sroa_u002e_13_u002e_1_ = bitcast<f32>(_e1532);
                    collided_u002e_sroa_u002e_14_u002e_1_ = bitcast<f32>(_e1538);
                    collided_u002e_sroa_u002e_15_u002e_1_ = _e1545;
                    collided_u002e_sroa_u002e_19_u002e_1_ = _e1545;
                    collided_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e1556);
                    collided_u002e_sroa_u002e_26_u002e_1_ = bitcast<f32>(_e1562);
                    collided_u002e_sroa_u002e_29_u002e_1_ = bitcast<f32>(_e1568);
                    collided_u002e_sroa_u002e_32_u002e_1_ = bitcast<f32>(_e1574);
                    collided_u002e_sroa_u002e_35_u002e_1_ = bitcast<f32>(_e1580);
                    collided_u002e_sroa_u002e_38_u002e_1_ = bitcast<f32>(_e1586);
                    collided_u002e_sroa_u002e_41_u002e_1_ = bitcast<f32>(_e1592);
                    collided_u002e_sroa_u002e_44_u002e_1_ = bitcast<f32>(_e1598);
                    collided_u002e_sroa_u002e_47_u002e_1_ = bitcast<f32>(_e1604);
                    collided_u002e_sroa_u002e_50_u002e_1_ = bitcast<f32>(_e1610);
                    _0_ = bitcast<f32>(_e1616);
                    collided_u002e_sroa_u002e_56_u002e_1_ = bitcast<f32>(_e1550);
                } else {
                    let _e1653 = uniform_struct_0_0_.f19_.w;
                    let _e1657 = uniform_struct_0_0_.f20_.x;
                    let _e1661 = uniform_struct_0_0_.f20_.y;
                    let _e1673 = uniform_struct_0_0_.f11_.x;
                    let _e1678 = uniform_struct_0_0_.f12_.x;
                    let _e1684 = uniform_struct_0_0_.f13_.x;
                    let _e1690 = uniform_struct_0_0_.f14_.x;
                    let _e1695 = uniform_struct_0_0_.f11_.y;
                    let _e1700 = uniform_struct_0_0_.f12_.y;
                    let _e1706 = uniform_struct_0_0_.f13_.y;
                    let _e1712 = uniform_struct_0_0_.f14_.y;
                    let _e1717 = uniform_struct_0_0_.f11_.w;
                    let _e1722 = uniform_struct_0_0_.f12_.w;
                    let _e1728 = uniform_struct_0_0_.f13_.w;
                    let _e1734 = uniform_struct_0_0_.f14_.w;
                    let _e1735 = (_e1734 + (((_e1037 * _e1717) + (_e1043 * _e1722)) + (_e1049 * _e1728)));
                    let _e1741 = select(0f, (1f / _e1735), (_e1735 > 0.000001f));
                    let _e1745 = textureDimensions(tex_0_6_);
                    let _e1752 = f32(_e1745.x);
                    let _e1753 = (((((_e1690 + (((_e1037 * _e1673) + (_e1043 * _e1678)) + (_e1049 * _e1684))) * _e1741) * 0.5f) + 0.5f) * _e1752);
                    if ((_e1745.x != 0u) & !((_e1753 <= 0f))) {
                        if (_e1753 < _e1752) {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = u32(_e1753);
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = (_e1745.x + 4294967295u);
                        }
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                    }
                    let _e1769 = _0_u002e_sroa_u002e_0_u002e_0_1;
                    let _e1774 = f32(_e1745.y);
                    let _e1775 = ((0.5f - (((_e1712 + (((_e1037 * _e1695) + (_e1043 * _e1700)) + (_e1049 * _e1706))) * _e1741) * 0.5f)) * _e1774);
                    if ((_e1745.y != 0u) & !((_e1775 <= 0f))) {
                        if (_e1775 < _e1774) {
                            _0_u002e_sroa_u002e_0_u002e_0_3 = u32(_e1775);
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_3 = (_e1745.y + 4294967295u);
                        }
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                    }
                    let _e1791 = _0_u002e_sroa_u002e_0_u002e_0_3;
                    if (_e1741 == 0f) {
                        recovered_u002e_sroa_u002e_0_u002e_1_ = _e1653;
                        recovered_u002e_sroa_u002e_9_u002e_1_ = _e1657;
                        recovered_u002e_sroa_u002e_11_u002e_1_ = _e1661;
                    } else {
                        let _e1798 = textureDimensions(tex_0_6_);
                        let _e1805 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e1769), bitcast<i32>(_e1791)), 0u);
                        if !((_e1805 >= 1f)) {
                            let _e1809 = f32(_e1769);
                            let _e1814 = u32(max((_e1809 + -1f), 0f));
                            let _e1821 = u32(min((_e1809 + 1f), (f32(_e1798.x) + -1f)));
                            let _e1822 = f32(_e1791);
                            let _e1827 = u32(max((_e1822 + -1f), 0f));
                            let _e1834 = u32(min((_e1822 + 1f), (f32(_e1798.y) + -1f)));
                            let _e1840 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e1814), bitcast<i32>(_e1791)), 0u);
                            let _e1845 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e1821), bitcast<i32>(_e1791)), 0u);
                            let _e1852 = !((_e1840 < 1f));
                            if (_e1852 | !((_e1845 < 1f))) {
                                low_raw_u002e_sroa_u002e_0_u002e_1_1 = select(_e1840, _e1845, _e1852);
                                low_u002e_sroa_u002e_0_u002e_2_1 = select(_e1814, _e1821, _e1852);
                            } else {
                                let _e1861 = (abs((_e1840 - _e1805)) < abs((_e1845 - _e1805)));
                                let _e1862 = select(_e1821, _e1814, _e1861);
                                if _e1861 {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e1840;
                                    low_u002e_sroa_u002e_0_u002e_2_1 = _e1862;
                                } else {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e1845;
                                    low_u002e_sroa_u002e_0_u002e_2_1 = _e1862;
                                }
                            }
                            let _e1868 = low_raw_u002e_sroa_u002e_0_u002e_1_1;
                            let _e1870 = low_u002e_sroa_u002e_0_u002e_2_1;
                            let _e1875 = select(0f, 1f, (_e1868 < 1f));
                            let _e1881 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e1769), bitcast<i32>(_e1827)), 0u);
                            let _e1886 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e1769), bitcast<i32>(_e1834)), 0u);
                            let _e1893 = !((_e1881 < 1f));
                            if (_e1893 | !((_e1886 < 1f))) {
                                low_raw_u002e_sroa_u002e_0_u002e_1_ = select(_e1881, _e1886, _e1893);
                                low_u002e_sroa_u002e_0_u002e_2_ = select(_e1827, _e1834, _e1893);
                            } else {
                                let _e1902 = (abs((_e1881 - _e1805)) < abs((_e1886 - _e1805)));
                                let _e1903 = select(_e1834, _e1827, _e1902);
                                if _e1902 {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_ = _e1881;
                                    low_u002e_sroa_u002e_0_u002e_2_ = _e1903;
                                } else {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_ = _e1886;
                                    low_u002e_sroa_u002e_0_u002e_2_ = _e1903;
                                }
                            }
                            let _e1909 = low_raw_u002e_sroa_u002e_0_u002e_1_;
                            let _e1911 = low_u002e_sroa_u002e_0_u002e_2_;
                            let _e1916 = select(0f, 1f, (_e1909 < 1f));
                            let _e1918 = textureDimensions(tex_0_6_);
                            let _e1926 = (_e1809 + 0.5f);
                            let _e1931 = (((_e1926 / f32(bitcast<i32>(_e1918.x))) * 2f) + -1f);
                            let _e1933 = (_e1822 + 0.5f);
                            let _e1938 = (1f - ((_e1933 / f32(bitcast<i32>(_e1918.y))) * 2f));
                            let _e1942 = uniform_struct_0_0_.f15_.w;
                            let _e1947 = uniform_struct_0_0_.f16_.w;
                            let _e1953 = uniform_struct_0_0_.f17_.w;
                            let _e1959 = uniform_struct_0_0_.f18_.w;
                            let _e1960 = (_e1959 + ((_e1805 * _e1953) + ((_e1942 * _e1931) + (_e1947 * _e1938))));
                            let _e1964 = select(0.000001f, _e1960, (_e1960 > 0.000001f));
                            let _e1968 = uniform_struct_0_0_.f15_.x;
                            let _e1973 = uniform_struct_0_0_.f16_.x;
                            let _e1979 = uniform_struct_0_0_.f17_.x;
                            let _e1985 = uniform_struct_0_0_.f18_.x;
                            let _e1987 = ((_e1985 + (((_e1931 * _e1968) + (_e1938 * _e1973)) + (_e1805 * _e1979))) / _e1964);
                            let _e1991 = uniform_struct_0_0_.f15_.y;
                            let _e1996 = uniform_struct_0_0_.f16_.y;
                            let _e2002 = uniform_struct_0_0_.f17_.y;
                            let _e2008 = uniform_struct_0_0_.f18_.y;
                            let _e2010 = ((_e2008 + (((_e1931 * _e1991) + (_e1938 * _e1996)) + (_e1805 * _e2002))) / _e1964);
                            let _e2014 = uniform_struct_0_0_.f15_.z;
                            let _e2019 = uniform_struct_0_0_.f16_.z;
                            let _e2025 = uniform_struct_0_0_.f17_.z;
                            let _e2031 = uniform_struct_0_0_.f18_.z;
                            let _e2033 = ((_e2031 + (((_e1931 * _e2014) + (_e1938 * _e2019)) + (_e1805 * _e2025))) / _e1964);
                            let _e2047 = ((((f32(_e1870) + 0.5f) / f32(bitcast<i32>(_e1918.x))) * 2f) + -1f);
                            let _e2052 = (1f - ((_e1933 / f32(bitcast<i32>(_e1918.y))) * 2f));
                            let _e2056 = uniform_struct_0_0_.f15_.w;
                            let _e2061 = uniform_struct_0_0_.f16_.w;
                            let _e2067 = uniform_struct_0_0_.f17_.w;
                            let _e2073 = uniform_struct_0_0_.f18_.w;
                            let _e2074 = (_e2073 + ((_e1868 * _e2067) + ((_e2056 * _e2047) + (_e2061 * _e2052))));
                            let _e2078 = select(0.000001f, _e2074, (_e2074 > 0.000001f));
                            let _e2082 = uniform_struct_0_0_.f15_.x;
                            let _e2087 = uniform_struct_0_0_.f16_.x;
                            let _e2093 = uniform_struct_0_0_.f17_.x;
                            let _e2099 = uniform_struct_0_0_.f18_.x;
                            let _e2105 = uniform_struct_0_0_.f15_.y;
                            let _e2110 = uniform_struct_0_0_.f16_.y;
                            let _e2116 = uniform_struct_0_0_.f17_.y;
                            let _e2122 = uniform_struct_0_0_.f18_.y;
                            let _e2128 = uniform_struct_0_0_.f15_.z;
                            let _e2133 = uniform_struct_0_0_.f16_.z;
                            let _e2139 = uniform_struct_0_0_.f17_.z;
                            let _e2145 = uniform_struct_0_0_.f18_.z;
                            let _e2158 = (((_e1926 / f32(bitcast<i32>(_e1918.x))) * 2f) + -1f);
                            let _e2166 = (1f - (((f32(_e1911) + 0.5f) / f32(bitcast<i32>(_e1918.y))) * 2f));
                            let _e2170 = uniform_struct_0_0_.f15_.w;
                            let _e2175 = uniform_struct_0_0_.f16_.w;
                            let _e2181 = uniform_struct_0_0_.f17_.w;
                            let _e2187 = uniform_struct_0_0_.f18_.w;
                            let _e2188 = (_e2187 + ((_e1909 * _e2181) + ((_e2170 * _e2158) + (_e2175 * _e2166))));
                            let _e2192 = select(0.000001f, _e2188, (_e2188 > 0.000001f));
                            let _e2196 = uniform_struct_0_0_.f15_.x;
                            let _e2201 = uniform_struct_0_0_.f16_.x;
                            let _e2207 = uniform_struct_0_0_.f17_.x;
                            let _e2213 = uniform_struct_0_0_.f18_.x;
                            let _e2219 = uniform_struct_0_0_.f15_.y;
                            let _e2224 = uniform_struct_0_0_.f16_.y;
                            let _e2230 = uniform_struct_0_0_.f17_.y;
                            let _e2236 = uniform_struct_0_0_.f18_.y;
                            let _e2242 = uniform_struct_0_0_.f15_.z;
                            let _e2247 = uniform_struct_0_0_.f16_.z;
                            let _e2253 = uniform_struct_0_0_.f17_.z;
                            let _e2259 = uniform_struct_0_0_.f18_.z;
                            let _e2265 = (_e1875 * (((_e2099 + (((_e2047 * _e2082) + (_e2052 * _e2087)) + (_e1868 * _e2093))) / _e2078) - _e1987));
                            let _e2266 = (_e1875 * (((_e2122 + (((_e2047 * _e2105) + (_e2052 * _e2110)) + (_e1868 * _e2116))) / _e2078) - _e2010));
                            let _e2267 = (_e1875 * (((_e2145 + (((_e2047 * _e2128) + (_e2052 * _e2133)) + (_e1868 * _e2139))) / _e2078) - _e2033));
                            let _e2271 = (_e1916 * (((_e2213 + (((_e2158 * _e2196) + (_e2166 * _e2201)) + (_e1909 * _e2207))) / _e2192) - _e1987));
                            let _e2272 = (_e1916 * (((_e2236 + (((_e2158 * _e2219) + (_e2166 * _e2224)) + (_e1909 * _e2230))) / _e2192) - _e2010));
                            let _e2273 = (_e1916 * (((_e2259 + (((_e2158 * _e2242) + (_e2166 * _e2247)) + (_e1909 * _e2253))) / _e2192) - _e2033));
                            let _e2290 = (((cross(vec3<f32>(_e2265, _e2266, _e2267), vec3<f32>(_e2271, _e2272, _e2273)).x * cross(vec3<f32>(_e2265, _e2266, _e2267), vec3<f32>(_e2271, _e2272, _e2273)).x) + (cross(vec3<f32>(_e2265, _e2266, _e2267), vec3<f32>(_e2271, _e2272, _e2273)).y * cross(vec3<f32>(_e2265, _e2266, _e2267), vec3<f32>(_e2271, _e2272, _e2273)).y)) + (cross(vec3<f32>(_e2265, _e2266, _e2267), vec3<f32>(_e2271, _e2272, _e2273)).z * cross(vec3<f32>(_e2265, _e2266, _e2267), vec3<f32>(_e2271, _e2272, _e2273)).z));
                            if (_e2290 > 0.000000000000000000000000000001f) {
                                let _e2295 = (1f / sqrt(_e2290));
                                recovered_u002e_sroa_u002e_0_u002e_1_ = (cross(vec3<f32>(_e2265, _e2266, _e2267), vec3<f32>(_e2271, _e2272, _e2273)).x * _e2295);
                                recovered_u002e_sroa_u002e_9_u002e_1_ = (cross(vec3<f32>(_e2265, _e2266, _e2267), vec3<f32>(_e2271, _e2272, _e2273)).y * _e2295);
                                recovered_u002e_sroa_u002e_11_u002e_1_ = (cross(vec3<f32>(_e2265, _e2266, _e2267), vec3<f32>(_e2271, _e2272, _e2273)).z * _e2295);
                            } else {
                                recovered_u002e_sroa_u002e_0_u002e_1_ = _e1653;
                                recovered_u002e_sroa_u002e_9_u002e_1_ = _e1657;
                                recovered_u002e_sroa_u002e_11_u002e_1_ = _e1661;
                            }
                        } else {
                            recovered_u002e_sroa_u002e_0_u002e_1_ = _e1653;
                            recovered_u002e_sroa_u002e_9_u002e_1_ = _e1657;
                            recovered_u002e_sroa_u002e_11_u002e_1_ = _e1661;
                        }
                    }
                    let _e2309 = recovered_u002e_sroa_u002e_0_u002e_1_;
                    let _e2311 = recovered_u002e_sroa_u002e_9_u002e_1_;
                    let _e2313 = recovered_u002e_sroa_u002e_11_u002e_1_;
                    let _e2318 = (dot(vec3<f32>(_e2309, _e2311, _e2313), vec3<f32>(_e1463, _e1467, _e1471)) > 0f);
                    let _e2322 = select(_e2309, -(_e2309), _e2318);
                    let _e2323 = select(_e2311, -(_e2311), _e2318);
                    let _e2324 = select(_e2313, -(_e2313), _e2318);
                    let _e2329 = ((_e1517 - _e1444) * dot(vec3<f32>(_e1463, _e1467, _e1471), vec3<f32>(_e2322, _e2323, _e2324)));
                    let _e2334 = select(0f, -(_e2329), (_e2329 < 0f));
                    let _e2338 = select(1f, _e2334, (_e2334 < 1f));
                    let _e2342 = (_e1037 + (_e2322 * _e2338));
                    let _e2343 = (_e1043 + (_e2323 * _e2338));
                    let _e2344 = (_e1049 + (_e2324 * _e2338));
                    let _e2349 = next[(0u + 3u)];
                    let _e2350 = bitcast<f32>(_e2349);
                    let _e2355 = next[(0u + 4u)];
                    let _e2356 = bitcast<f32>(_e2355);
                    let _e2361 = next[(0u + 5u)];
                    let _e2362 = bitcast<f32>(_e2361);
                    let _e2365 = dot(vec3<f32>(_e2350, _e2356, _e2362), vec3<f32>(_e2322, _e2323, _e2324));
                    let _e2377 = (1f - _e1027);
                    let _e2381 = (_e1023 * select(0f, _e2365, (_e2365 < 0f)));
                    let _e2392 = next[(0u + 7u)];
                    let _e2405 = next[(0u + 6u)];
                    let _e2411 = next[(0u + 8u)];
                    let _e2417 = next[(0u + 9u)];
                    let _e2423 = next[(0u + 10u)];
                    let _e2429 = next[(0u + 11u)];
                    let _e2435 = next[(0u + 12u)];
                    let _e2441 = next[(0u + 13u)];
                    let _e2447 = next[(0u + 14u)];
                    let _e2453 = next[(0u + 15u)];
                    let _e2459 = next[(0u + 16u)];
                    let _e2465 = next[(0u + 17u)];
                    let _e2471 = next[(0u + 18u)];
                    collided_u002e_sroa_u002e_0_u002e_1_ = _e2342;
                    collided_u002e_sroa_u002e_8_u002e_1_ = _e2343;
                    collided_u002e_sroa_u002e_9_u002e_1_ = _e2344;
                    collided_u002e_sroa_u002e_10_u002e_1_ = ((_e2377 * (_e2350 - (_e2322 * _e2365))) - (_e2322 * _e2381));
                    collided_u002e_sroa_u002e_13_u002e_1_ = ((_e2377 * (_e2356 - (_e2323 * _e2365))) - (_e2323 * _e2381));
                    collided_u002e_sroa_u002e_14_u002e_1_ = ((_e2377 * (_e2362 - (_e2324 * _e2365))) - (_e2324 * _e2381));
                    collided_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e2405);
                    collided_u002e_sroa_u002e_19_u002e_1_ = bitcast<f32>(_e2392);
                    collided_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e2411);
                    collided_u002e_sroa_u002e_26_u002e_1_ = bitcast<f32>(_e2417);
                    collided_u002e_sroa_u002e_29_u002e_1_ = bitcast<f32>(_e2423);
                    collided_u002e_sroa_u002e_32_u002e_1_ = bitcast<f32>(_e2429);
                    collided_u002e_sroa_u002e_35_u002e_1_ = bitcast<f32>(_e2435);
                    collided_u002e_sroa_u002e_38_u002e_1_ = bitcast<f32>(_e2441);
                    collided_u002e_sroa_u002e_41_u002e_1_ = bitcast<f32>(_e2447);
                    collided_u002e_sroa_u002e_44_u002e_1_ = bitcast<f32>(_e2453);
                    collided_u002e_sroa_u002e_47_u002e_1_ = bitcast<f32>(_e2459);
                    collided_u002e_sroa_u002e_50_u002e_1_ = bitcast<f32>(_e2465);
                    _0_ = bitcast<f32>(_e2471);
                    collided_u002e_sroa_u002e_56_u002e_1_ = -(dot(vec3<f32>((_e2342 - _e1451), (_e2343 - _e1455), (_e2344 - _e1459)), vec3<f32>(_e1463, _e1467, _e1471)));
                }
            } else {
                let _e2497 = next[(0u + 3u)];
                let _e2503 = next[(0u + 4u)];
                let _e2509 = next[(0u + 5u)];
                let _e2515 = next[(0u + 6u)];
                let _e2521 = next[(0u + 7u)];
                let _e2527 = next[(0u + 8u)];
                let _e2533 = next[(0u + 9u)];
                let _e2539 = next[(0u + 10u)];
                let _e2545 = next[(0u + 11u)];
                let _e2551 = next[(0u + 12u)];
                let _e2557 = next[(0u + 13u)];
                let _e2563 = next[(0u + 14u)];
                let _e2569 = next[(0u + 15u)];
                let _e2575 = next[(0u + 16u)];
                let _e2581 = next[(0u + 17u)];
                let _e2587 = next[(0u + 18u)];
                let _e2593 = next[(0u + 19u)];
                collided_u002e_sroa_u002e_0_u002e_1_ = _e1037;
                collided_u002e_sroa_u002e_8_u002e_1_ = _e1043;
                collided_u002e_sroa_u002e_9_u002e_1_ = _e1049;
                collided_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e2497);
                collided_u002e_sroa_u002e_13_u002e_1_ = bitcast<f32>(_e2503);
                collided_u002e_sroa_u002e_14_u002e_1_ = bitcast<f32>(_e2509);
                collided_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e2515);
                collided_u002e_sroa_u002e_19_u002e_1_ = bitcast<f32>(_e2521);
                collided_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e2527);
                collided_u002e_sroa_u002e_26_u002e_1_ = bitcast<f32>(_e2533);
                collided_u002e_sroa_u002e_29_u002e_1_ = bitcast<f32>(_e2539);
                collided_u002e_sroa_u002e_32_u002e_1_ = bitcast<f32>(_e2545);
                collided_u002e_sroa_u002e_35_u002e_1_ = bitcast<f32>(_e2551);
                collided_u002e_sroa_u002e_38_u002e_1_ = bitcast<f32>(_e2557);
                collided_u002e_sroa_u002e_41_u002e_1_ = bitcast<f32>(_e2563);
                collided_u002e_sroa_u002e_44_u002e_1_ = bitcast<f32>(_e2569);
                collided_u002e_sroa_u002e_47_u002e_1_ = bitcast<f32>(_e2575);
                collided_u002e_sroa_u002e_50_u002e_1_ = bitcast<f32>(_e2581);
                _0_ = bitcast<f32>(_e2587);
                collided_u002e_sroa_u002e_56_u002e_1_ = bitcast<f32>(_e2593);
            }
        } else {
            let _e2619 = next[(0u + 3u)];
            let _e2625 = next[(0u + 4u)];
            let _e2631 = next[(0u + 5u)];
            let _e2637 = next[(0u + 6u)];
            let _e2643 = next[(0u + 7u)];
            let _e2649 = next[(0u + 8u)];
            let _e2655 = next[(0u + 9u)];
            let _e2661 = next[(0u + 10u)];
            let _e2667 = next[(0u + 11u)];
            let _e2673 = next[(0u + 12u)];
            let _e2679 = next[(0u + 13u)];
            let _e2685 = next[(0u + 14u)];
            let _e2691 = next[(0u + 15u)];
            let _e2697 = next[(0u + 16u)];
            let _e2703 = next[(0u + 17u)];
            let _e2709 = next[(0u + 18u)];
            let _e2715 = next[(0u + 19u)];
            collided_u002e_sroa_u002e_0_u002e_1_ = _e1037;
            collided_u002e_sroa_u002e_8_u002e_1_ = _e1043;
            collided_u002e_sroa_u002e_9_u002e_1_ = _e1049;
            collided_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e2619);
            collided_u002e_sroa_u002e_13_u002e_1_ = bitcast<f32>(_e2625);
            collided_u002e_sroa_u002e_14_u002e_1_ = bitcast<f32>(_e2631);
            collided_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e2637);
            collided_u002e_sroa_u002e_19_u002e_1_ = bitcast<f32>(_e2643);
            collided_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e2649);
            collided_u002e_sroa_u002e_26_u002e_1_ = bitcast<f32>(_e2655);
            collided_u002e_sroa_u002e_29_u002e_1_ = bitcast<f32>(_e2661);
            collided_u002e_sroa_u002e_32_u002e_1_ = bitcast<f32>(_e2667);
            collided_u002e_sroa_u002e_35_u002e_1_ = bitcast<f32>(_e2673);
            collided_u002e_sroa_u002e_38_u002e_1_ = bitcast<f32>(_e2679);
            collided_u002e_sroa_u002e_41_u002e_1_ = bitcast<f32>(_e2685);
            collided_u002e_sroa_u002e_44_u002e_1_ = bitcast<f32>(_e2691);
            collided_u002e_sroa_u002e_47_u002e_1_ = bitcast<f32>(_e2697);
            collided_u002e_sroa_u002e_50_u002e_1_ = bitcast<f32>(_e2703);
            _0_ = bitcast<f32>(_e2709);
            collided_u002e_sroa_u002e_56_u002e_1_ = bitcast<f32>(_e2715);
        }
    }
    let _e2738 = collided_u002e_sroa_u002e_0_u002e_1_;
    let _e2740 = collided_u002e_sroa_u002e_8_u002e_1_;
    let _e2742 = collided_u002e_sroa_u002e_9_u002e_1_;
    let _e2744 = collided_u002e_sroa_u002e_10_u002e_1_;
    let _e2746 = collided_u002e_sroa_u002e_13_u002e_1_;
    let _e2748 = collided_u002e_sroa_u002e_14_u002e_1_;
    let _e2750 = collided_u002e_sroa_u002e_15_u002e_1_;
    let _e2752 = collided_u002e_sroa_u002e_19_u002e_1_;
    let _e2754 = collided_u002e_sroa_u002e_23_u002e_1_;
    let _e2756 = collided_u002e_sroa_u002e_26_u002e_1_;
    let _e2758 = collided_u002e_sroa_u002e_29_u002e_1_;
    let _e2760 = collided_u002e_sroa_u002e_32_u002e_1_;
    let _e2762 = collided_u002e_sroa_u002e_35_u002e_1_;
    let _e2764 = collided_u002e_sroa_u002e_38_u002e_1_;
    let _e2766 = collided_u002e_sroa_u002e_41_u002e_1_;
    let _e2768 = collided_u002e_sroa_u002e_44_u002e_1_;
    let _e2770 = collided_u002e_sroa_u002e_47_u002e_1_;
    let _e2772 = collided_u002e_sroa_u002e_50_u002e_1_;
    let _e2774 = _0_;
    let _e2776 = collided_u002e_sroa_u002e_56_u002e_1_;
    let _e2781 = next[(0u + 20u)];
    let _e2787 = next[(0u + 21u)];
    let _e2793 = next[(0u + 22u)];
    let _e2799 = next[(0u + 23u)];
    if (_e2750 < _e2752) {
        let _e2809 = uniform_struct_0_0_.f1_.y;
        let _e2822 = atomicAdd((&atomic_storage_0_3_[u32(_e2809)]), 1u);
        if (_e2822 < _e175) {
            let _e2825 = (_e2822 * 24u);
            storage_0_2_[_e2825] = _e2738;
            storage_0_2_[(_e2825 | 1u)] = _e2740;
            storage_0_2_[(_e2825 | 2u)] = _e2742;
            storage_0_2_[(_e2825 | 3u)] = _e2744;
            storage_0_2_[(_e2825 | 4u)] = _e2746;
            storage_0_2_[(_e2825 | 5u)] = _e2748;
            storage_0_2_[(_e2825 | 6u)] = _e2750;
            storage_0_2_[(_e2825 | 7u)] = _e2752;
            storage_0_2_[(_e2825 + 8u)] = _e2754;
            storage_0_2_[(_e2825 + 9u)] = _e2756;
            storage_0_2_[(_e2825 + 10u)] = _e2758;
            storage_0_2_[(_e2825 + 11u)] = _e2760;
            storage_0_2_[(_e2825 + 12u)] = _e2762;
            storage_0_2_[(_e2825 + 13u)] = _e2764;
            storage_0_2_[(_e2825 + 14u)] = _e2766;
            storage_0_2_[(_e2825 + 15u)] = _e2768;
            storage_0_2_[(_e2825 + 16u)] = _e2770;
            storage_0_2_[(_e2825 + 17u)] = _e2772;
            storage_0_2_[(_e2825 + 18u)] = _e2774;
            storage_0_2_[(_e2825 + 19u)] = _e2776;
            storage_0_2_[(_e2825 + 20u)] = bitcast<f32>(_e2781);
            storage_0_2_[(_e2825 + 21u)] = bitcast<f32>(_e2787);
            storage_0_2_[(_e2825 + 22u)] = bitcast<f32>(_e2793);
            storage_0_2_[(_e2825 + 23u)] = bitcast<f32>(_e2799);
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
    let _e42 = (_e33 * 24u);
    let _e44 = ((_e33 ^ _e23) * 24u);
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
            if (_e76 == 24u) {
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
            if (_e98 == 24u) {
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
    var _72_: array<u32, 24>;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_16_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_16_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_16_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_direction_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_direction_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_direction_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_offset_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_offset_u002e_sroa_u002e_6_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_offset_u002e_sroa_u002e_9_u002e_0_: f32;
    var desc: array<u32, 36>;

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
    let _e183 = uniform_struct_0_0_.f19_.x;
    let _e187 = uniform_struct_0_0_.f19_.y;
    let _e191 = uniform_struct_0_0_.f19_.z;
    let _e195 = uniform_struct_0_0_.f19_.w;
    let _e199 = uniform_struct_0_0_.f20_.x;
    let _e203 = uniform_struct_0_0_.f20_.y;
    if (global_invocation_id_5.x < u32(_e11)) {
    } else {
        return;
    }
    let _e221 = uniform_struct_0_0_.f1_.y;
    let _e234 = atomicAdd((&atomic_storage_0_3_[u32(_e221)]), 0u);
    let _e237 = ((global_invocation_id_5.x + bitcast<u32>(_e23)) + _e234);
    let _e241 = uniform_struct_0_0_.f1_.x;
    if (_e237 < u32(_e241)) {
    } else {
        return;
    }
    let _e257 = (global_invocation_id_5.x + bitcast<u32>(_e15));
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
    desc[(0u + 32u)] = bitcast<u32>(_e191);
    desc[(0u + 33u)] = bitcast<u32>(_e195);
    desc[(0u + 34u)] = bitcast<u32>(_e199);
    desc[(0u + 35u)] = bitcast<u32>(_e203);
    let _e437 = (_e237 * 24u);
    let _e442 = desc[(0u + 8u)];
    let _e444 = (_e257 << 4u);
    let _e446 = (_e444 + 2654435769u);
    let _e451 = (((_e446 >> 16u) ^ _e446) * 2146121005u);
    let _e456 = (((_e451 >> 15u) ^ _e451) * 2221713035u);
    let _e460 = (((_e456 >> 16u) ^ _e456) ^ _e442);
    let _e465 = (((_e460 >> 16u) ^ _e460) * 2146121005u);
    let _e470 = (((_e465 >> 15u) ^ _e465) * 2221713035u);
    let _e478 = (f32(((_e470 >> 24u) ^ (_e470 >> 8u))) * 0.000000059604645f);
    let _e480 = (_e444 + 2654435770u);
    let _e485 = (((_e480 >> 16u) ^ _e480) * 2146121005u);
    let _e490 = (((_e485 >> 15u) ^ _e485) * 2221713035u);
    let _e494 = (((_e490 >> 16u) ^ _e490) ^ _e442);
    let _e499 = (((_e494 >> 16u) ^ _e494) * 2146121005u);
    let _e504 = (((_e499 >> 15u) ^ _e499) * 2221713035u);
    let _e512 = (f32(((_e504 >> 24u) ^ (_e504 >> 8u))) * 0.000000059604645f);
    let _e514 = (_e444 + 2654435771u);
    let _e519 = (((_e514 >> 16u) ^ _e514) * 2146121005u);
    let _e524 = (((_e519 >> 15u) ^ _e519) * 2221713035u);
    let _e528 = (((_e524 >> 16u) ^ _e524) ^ _e442);
    let _e533 = (((_e528 >> 16u) ^ _e528) * 2146121005u);
    let _e538 = (((_e533 >> 15u) ^ _e533) * 2221713035u);
    let _e546 = (f32(((_e538 >> 24u) ^ (_e538 >> 8u))) * 0.000000059604645f);
    let _e548 = (_e444 + 2654435772u);
    let _e553 = (((_e548 >> 16u) ^ _e548) * 2146121005u);
    let _e558 = (((_e553 >> 15u) ^ _e553) * 2221713035u);
    let _e562 = (((_e558 >> 16u) ^ _e558) ^ _e442);
    let _e567 = (((_e562 >> 16u) ^ _e562) * 2146121005u);
    let _e572 = (((_e567 >> 15u) ^ _e567) * 2221713035u);
    let _e580 = (f32(((_e572 >> 24u) ^ (_e572 >> 8u))) * 0.000000059604645f);
    let _e585 = desc[(0u + 12u)];
    let _e590 = desc[(0u + 13u)];
    let _e591 = bitcast<f32>(_e590);
    switch _e585 {
        case 1u: {
            let _e595 = ((_e478 * 2f) + -1f);
            let _e599 = ((_e512 * 2f) + -1f);
            let _e603 = ((_e546 * 2f) + -1f);
            if (((_e603 * _e603) + ((_e595 * _e595) + (_e599 * _e599))) > 0.000000000001f) {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_16_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e595, _e599, _e603)).x;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_16_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e595, _e599, _e603)).y;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_16_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e595, _e599, _e603)).z;
            } else {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_16_u002e_sroa_u002e_0_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_16_u002e_sroa_u002e_5_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_16_u002e_sroa_u002e_7_u002e_0_ = 0f;
            }
            let _e630 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_16_u002e_sroa_u002e_0_u002e_0_;
            let _e632 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_16_u002e_sroa_u002e_5_u002e_0_;
            let _e634 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_16_u002e_sroa_u002e_7_u002e_0_;
            let _e635 = (_e591 * _e580);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = (_e635 * _e634);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = (_e635 * _e632);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e635 * _e630);
        }
        case 2u: {
            let _e646 = desc[(0u + 15u)];
            let _e652 = desc[(0u + 14u)];
            let _e655 = (_e444 + 2654435774u);
            let _e660 = (((_e655 >> 16u) ^ _e655) * 2146121005u);
            let _e665 = (((_e660 >> 15u) ^ _e660) * 2221713035u);
            let _e669 = (((_e665 >> 16u) ^ _e665) ^ _e442);
            let _e674 = (((_e669 >> 16u) ^ _e669) * 2146121005u);
            let _e679 = (((_e674 >> 15u) ^ _e674) * 2221713035u);
            let _e689 = (_e444 + 2654435773u);
            let _e694 = (((_e689 >> 16u) ^ _e689) * 2146121005u);
            let _e699 = (((_e694 >> 15u) ^ _e694) * 2221713035u);
            let _e703 = (((_e699 >> 16u) ^ _e699) ^ _e442);
            let _e708 = (((_e703 >> 16u) ^ _e703) * 2146121005u);
            let _e713 = (((_e708 >> 15u) ^ _e708) * 2221713035u);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = ((((f32(((_e679 >> 24u) ^ (_e679 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e646));
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = ((((f32(((_e713 >> 24u) ^ (_e713 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e652));
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e591 * ((_e580 * 2f) + -1f));
        }
        default: {
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    }
    let _e747 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_offset_u002e_sroa_u002e_9_u002e_0_;
    let _e749 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_offset_u002e_sroa_u002e_6_u002e_0_;
    let _e751 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_offset_u002e_sroa_u002e_0_u002e_0_;
    let _e768 = desc[(0u + 19u)];
    let _e771 = (1f - bitcast<f32>(_e768));
    let _e776 = desc[(0u + 16u)];
    let _e782 = desc[(0u + 17u)];
    let _e788 = desc[(0u + 18u)];
    let _e793 = (bitcast<f32>(_e776) + (((_e478 * 2f) + -1f) * _e771));
    let _e794 = (bitcast<f32>(_e782) + (((_e512 * 2f) + -1f) * _e771));
    let _e795 = ((((_e546 * 2f) + -1f) * _e771) + bitcast<f32>(_e788));
    if ((((_e793 * _e793) + (_e794 * _e794)) + (_e795 * _e795)) > 0.000000000001f) {
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e793, _e794, _e795)).x;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e793, _e794, _e795)).y;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e793, _e794, _e795)).z;
    } else {
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = 0f;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = 0f;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = 0f;
    }
    let _e822 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_direction_u002e_sroa_u002e_0_u002e_0_;
    let _e824 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_direction_u002e_sroa_u002e_5_u002e_0_;
    let _e826 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_77_u002e_direction_u002e_sroa_u002e_7_u002e_0_;
    let _e828 = (_e444 + 2654435778u);
    let _e833 = (((_e828 >> 16u) ^ _e828) * 2146121005u);
    let _e838 = (((_e833 >> 15u) ^ _e833) * 2221713035u);
    let _e842 = (((_e838 >> 16u) ^ _e838) ^ _e442);
    let _e847 = (((_e842 >> 16u) ^ _e842) * 2146121005u);
    let _e852 = (((_e847 >> 15u) ^ _e847) * 2221713035u);
    let _e862 = (_e444 + 2654435777u);
    let _e867 = (((_e862 >> 16u) ^ _e862) * 2146121005u);
    let _e872 = (((_e867 >> 15u) ^ _e867) * 2221713035u);
    let _e876 = (((_e872 >> 16u) ^ _e872) ^ _e442);
    let _e881 = (((_e876 >> 16u) ^ _e876) * 2146121005u);
    let _e886 = (((_e881 >> 15u) ^ _e881) * 2221713035u);
    let _e896 = (_e444 + 2654435776u);
    let _e901 = (((_e896 >> 16u) ^ _e896) * 2146121005u);
    let _e906 = (((_e901 >> 15u) ^ _e901) * 2221713035u);
    let _e910 = (((_e906 >> 16u) ^ _e906) ^ _e442);
    let _e915 = (((_e910 >> 16u) ^ _e910) * 2146121005u);
    let _e920 = (((_e915 >> 15u) ^ _e915) * 2221713035u);
    let _e930 = (_e444 + 2654435775u);
    let _e935 = (((_e930 >> 16u) ^ _e930) * 2146121005u);
    let _e940 = (((_e935 >> 15u) ^ _e935) * 2221713035u);
    let _e944 = (((_e940 >> 16u) ^ _e940) ^ _e442);
    let _e949 = (((_e944 >> 16u) ^ _e944) * 2146121005u);
    let _e954 = (((_e949 >> 15u) ^ _e949) * 2221713035u);
    let _e967 = desc[(0u + 20u)];
    let _e973 = desc[(0u + 21u)];
    let _e975 = mix(bitcast<f32>(_e967), bitcast<f32>(_e973), (f32(((_e954 >> 24u) ^ (_e954 >> 8u))) * 0.000000059604645f));
    let _e980 = desc[(0u + 22u)];
    let _e986 = desc[(0u + 23u)];
    let _e993 = desc[(0u + 29u)];
    let _e994 = bitcast<f32>(_e993);
    let _e1005 = desc[(0u + 9u)];
    let _e1011 = desc[(0u + 10u)];
    let _e1017 = desc[(0u + 11u)];
    let _e1019 = (_e751 + bitcast<f32>(_e1005));
    let _e1020 = (_e749 + bitcast<f32>(_e1011));
    let _e1021 = (_e747 + bitcast<f32>(_e1017));
    let _e1029 = desc[(0u + 24u)];
    let _e1035 = desc[(0u + 25u)];
    let _e1039 = desc[0u];
    let _e1045 = desc[(0u + 1u)];
    let _e1051 = desc[(0u + 2u)];
    let _e1057 = desc[(0u + 3u)];
    let _e1063 = desc[(0u + 4u)];
    let _e1069 = desc[(0u + 5u)];
    let _e1075 = desc[(0u + 6u)];
    let _e1081 = desc[(0u + 7u)];
    let _e1087 = desc[(0u + 30u)];
    let _e1093 = desc[(0u + 31u)];
    let _e1099 = desc[(0u + 32u)];
    let _e1105 = desc[(0u + 33u)];
    let _e1111 = desc[(0u + 34u)];
    let _e1117 = desc[(0u + 35u)];
    let _e1130 = desc[(0u + 26u)];
    let _e1136 = desc[(0u + 27u)];
    let _e1142 = desc[(0u + 28u)];
    _72_[0u] = bitcast<u32>(_e1019);
    _72_[(0u + 1u)] = bitcast<u32>(_e1020);
    _72_[(0u + 2u)] = bitcast<u32>(_e1021);
    _72_[(0u + 3u)] = bitcast<u32>((_e822 * _e975));
    _72_[(0u + 4u)] = bitcast<u32>((_e824 * _e975));
    _72_[(0u + 5u)] = bitcast<u32>((_e826 * _e975));
    _72_[(0u + 6u)] = bitcast<u32>(0f);
    _72_[(0u + 7u)] = bitcast<u32>(mix(bitcast<f32>(_e980), bitcast<f32>(_e986), (f32(((_e920 >> 24u) ^ (_e920 >> 8u))) * 0.000000059604645f)));
    _72_[(0u + 8u)] = bitcast<u32>(bitcast<f32>(_e1029));
    _72_[(0u + 9u)] = bitcast<u32>(bitcast<f32>(_e1035));
    _72_[(0u + 10u)] = bitcast<u32>(bitcast<f32>(_e1039));
    _72_[(0u + 11u)] = bitcast<u32>(bitcast<f32>(_e1045));
    _72_[(0u + 12u)] = bitcast<u32>(bitcast<f32>(_e1051));
    _72_[(0u + 13u)] = bitcast<u32>(bitcast<f32>(_e1057));
    _72_[(0u + 14u)] = bitcast<u32>(bitcast<f32>(_e1063));
    _72_[(0u + 15u)] = bitcast<u32>(bitcast<f32>(_e1069));
    _72_[(0u + 16u)] = bitcast<u32>(bitcast<f32>(_e1075));
    _72_[(0u + 17u)] = bitcast<u32>(bitcast<f32>(_e1081));
    _72_[(0u + 18u)] = _e257;
    _72_[(0u + 19u)] = bitcast<u32>(-(dot(vec3<f32>((_e1019 - bitcast<f32>(_e1087)), (_e1020 - bitcast<f32>(_e1093)), (_e1021 - bitcast<f32>(_e1099))), vec3<f32>(bitcast<f32>(_e1105), bitcast<f32>(_e1111), bitcast<f32>(_e1117)))));
    _72_[(0u + 20u)] = bitcast<u32>(bitcast<f32>(_e1130));
    _72_[(0u + 21u)] = bitcast<u32>(bitcast<f32>(_e1136));
    _72_[(0u + 22u)] = bitcast<u32>(select(0f, ((f32(((_e886 >> 24u) ^ (_e886 >> 8u))) * 0.000000059604645f) * 6.2831855f), (_e994 > 0f)));
    _72_[(0u + 23u)] = bitcast<u32>(mix(bitcast<f32>(_e1142), _e994, (f32(((_e852 >> 24u) ^ (_e852 >> 8u))) * 0.000000059604645f)));
    let _e1265 = _72_[0u];
    storage_0_2_[_e437] = bitcast<f32>(_e1265);
    let _e1275 = _72_[(0u + 1u)];
    storage_0_2_[(_e437 | 1u)] = bitcast<f32>(_e1275);
    let _e1285 = _72_[(0u + 2u)];
    storage_0_2_[(_e437 | 2u)] = bitcast<f32>(_e1285);
    let _e1295 = _72_[(0u + 3u)];
    storage_0_2_[(_e437 | 3u)] = bitcast<f32>(_e1295);
    let _e1305 = _72_[(0u + 4u)];
    storage_0_2_[(_e437 | 4u)] = bitcast<f32>(_e1305);
    let _e1315 = _72_[(0u + 5u)];
    storage_0_2_[(_e437 | 5u)] = bitcast<f32>(_e1315);
    let _e1325 = _72_[(0u + 6u)];
    storage_0_2_[(_e437 | 6u)] = bitcast<f32>(_e1325);
    let _e1335 = _72_[(0u + 7u)];
    storage_0_2_[(_e437 | 7u)] = bitcast<f32>(_e1335);
    let _e1345 = _72_[(0u + 8u)];
    storage_0_2_[(_e437 + 8u)] = bitcast<f32>(_e1345);
    let _e1355 = _72_[(0u + 9u)];
    storage_0_2_[(_e437 + 9u)] = bitcast<f32>(_e1355);
    let _e1365 = _72_[(0u + 10u)];
    storage_0_2_[(_e437 + 10u)] = bitcast<f32>(_e1365);
    let _e1375 = _72_[(0u + 11u)];
    storage_0_2_[(_e437 + 11u)] = bitcast<f32>(_e1375);
    let _e1385 = _72_[(0u + 12u)];
    storage_0_2_[(_e437 + 12u)] = bitcast<f32>(_e1385);
    let _e1395 = _72_[(0u + 13u)];
    storage_0_2_[(_e437 + 13u)] = bitcast<f32>(_e1395);
    let _e1405 = _72_[(0u + 14u)];
    storage_0_2_[(_e437 + 14u)] = bitcast<f32>(_e1405);
    let _e1415 = _72_[(0u + 15u)];
    storage_0_2_[(_e437 + 15u)] = bitcast<f32>(_e1415);
    let _e1425 = _72_[(0u + 16u)];
    storage_0_2_[(_e437 + 16u)] = bitcast<f32>(_e1425);
    let _e1435 = _72_[(0u + 17u)];
    storage_0_2_[(_e437 + 17u)] = bitcast<f32>(_e1435);
    let _e1445 = _72_[(0u + 18u)];
    storage_0_2_[(_e437 + 18u)] = bitcast<f32>(_e1445);
    let _e1455 = _72_[(0u + 19u)];
    storage_0_2_[(_e437 + 19u)] = bitcast<f32>(_e1455);
    let _e1465 = _72_[(0u + 20u)];
    storage_0_2_[(_e437 + 20u)] = bitcast<f32>(_e1465);
    let _e1475 = _72_[(0u + 21u)];
    storage_0_2_[(_e437 + 21u)] = bitcast<f32>(_e1475);
    let _e1485 = _72_[(0u + 22u)];
    storage_0_2_[(_e437 + 22u)] = bitcast<f32>(_e1485);
    let _e1495 = _72_[(0u + 23u)];
    storage_0_2_[(_e437 + 23u)] = bitcast<f32>(_e1495);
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

    let _e3 = (instance_index * 24u);
    let _e6 = storage_0_5_[_e3];
    let _e11 = storage_0_5_[(_e3 | 1u)];
    let _e16 = storage_0_5_[(_e3 | 2u)];
    let _e36 = storage_0_5_[(_e3 | 6u)];
    let _e41 = storage_0_5_[(_e3 | 7u)];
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
    let _e130 = select(1f, -1f, ((vertex_index & 1u) == 0u));
    let _e135 = select(1f, -1f, ((vertex_index & 2u) == 0u));
    let _e163 = uniform_struct_0_0_.f20_.z;
    let _e167 = uniform_struct_0_0_.f20_.w;
    let _e171 = uniform_struct_0_0_.f21_.x;
    let _e175 = uniform_struct_0_0_.f21_.y;
    let _e179 = uniform_struct_0_0_.f21_.z;
    let _e183 = uniform_struct_0_0_.f21_.w;
    let _e187 = uniform_struct_0_0_.f7_.x;
    let _e195 = uniform_struct_0_0_.f7_.z;
    let _e215 = (_e41 > 0f);
    if _e215 {
        _0_u002e_sroa_u002e_0_u002e_0_10 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_10 = 1f;
    }
    let _e224 = _0_u002e_sroa_u002e_0_u002e_0_10;
    let _e227 = (select(0f, 1f, ((_e195 == -1f) | (_e106 == _e195))) * (select(0f, 1f, ((_e187 == -1f) | (_e111 == _e187))) * mix(_e46, _e51, _e224)));
    let _e228 = cos(_e116);
    let _e229 = sin(_e116);
    let _e232 = ((_e130 * _e228) - (_e135 * _e229));
    let _e235 = ((_e135 * _e228) + (_e130 * _e229));
    let _e240 = (_e6 + (_e227 * ((_e163 * _e232) + (_e175 * _e235))));
    let _e245 = (_e11 + (_e227 * ((_e167 * _e232) + (_e179 * _e235))));
    let _e250 = (_e16 + (_e227 * ((_e171 * _e232) + (_e183 * _e235))));
    let _e254 = uniform_struct_0_0_.f11_.x;
    let _e259 = uniform_struct_0_0_.f12_.x;
    let _e265 = uniform_struct_0_0_.f13_.x;
    let _e271 = uniform_struct_0_0_.f14_.x;
    let _e276 = uniform_struct_0_0_.f11_.y;
    let _e281 = uniform_struct_0_0_.f12_.y;
    let _e287 = uniform_struct_0_0_.f13_.y;
    let _e293 = uniform_struct_0_0_.f14_.y;
    let _e298 = uniform_struct_0_0_.f11_.z;
    let _e303 = uniform_struct_0_0_.f12_.z;
    let _e309 = uniform_struct_0_0_.f13_.z;
    let _e315 = uniform_struct_0_0_.f14_.z;
    let _e320 = uniform_struct_0_0_.f11_.w;
    let _e325 = uniform_struct_0_0_.f12_.w;
    let _e331 = uniform_struct_0_0_.f13_.w;
    let _e337 = uniform_struct_0_0_.f14_.w;
    vertex_out.position = vec4<f32>((_e271 + ((_e265 * _e250) + ((_e254 * _e240) + (_e259 * _e245)))), (_e293 + (((_e276 * _e240) + (_e281 * _e245)) + (_e250 * _e287))), (_e315 + (((_e240 * _e298) + (_e245 * _e303)) + (_e250 * _e309))), (_e337 + (((_e240 * _e320) + (_e245 * _e325)) + (_e250 * _e331))));
    vertex_out.o0_ = vec2<f32>(((_e130 * 0.5f) + 0.5f), (0.5f - (_e135 * 0.5f)));
    if _e215 {
        _0_u002e_sroa_u002e_0_u002e_0_6 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_6 = 1f;
    }
    let _e361 = _0_u002e_sroa_u002e_0_u002e_0_6;
    let _e362 = mix(_e56, _e76, _e361);
    if _e215 {
        _0_u002e_sroa_u002e_0_u002e_0_7 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_7 = 1f;
    }
    let _e371 = _0_u002e_sroa_u002e_0_u002e_0_7;
    let _e372 = mix(_e61, _e81, _e371);
    if _e215 {
        _0_u002e_sroa_u002e_0_u002e_0_8 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_8 = 1f;
    }
    let _e381 = _0_u002e_sroa_u002e_0_u002e_0_8;
    let _e382 = mix(_e66, _e86, _e381);
    if _e215 {
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_9 = 1f;
        let _e386 = _0_u002e_sroa_u002e_0_u002e_0_9;
        vertex_out.o1_ = vec4<f32>(_e362, _e372, _e382, mix(_e71, _e91, _e386));
        vertex_out.o2_ = vec4<f32>(-(_e101), _e106, _e130, _e135);
        let _e396 = vertex_out;
        return _e396;
    }
    _0_u002e_sroa_u002e_0_u002e_0_9 = clamp((_e36 / _e41), 0f, 1f);
    let _e403 = _0_u002e_sroa_u002e_0_u002e_0_9;
    vertex_out.o1_ = vec4<f32>(_e362, _e372, _e382, mix(_e71, _e91, _e403));
    vertex_out.o2_ = vec4<f32>(-(_e101), _e106, _e130, _e135);
    let _e413 = vertex_out;
    return _e413;
}

@vertex
fn vs_main_mesh(@builtin(instance_index) instance_index_1: u32, @location(0) in0_: vec3<f32>, @location(2) in2_1: vec2<f32>) -> VertexOut {
    var _0_u002e_sroa_u002e_0_u002e_0_11: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_12: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_13: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_14: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_15: f32;
    var vertex_out_1: VertexOut;

    let _e4 = (instance_index_1 * 24u);
    let _e7 = storage_0_5_[_e4];
    let _e12 = storage_0_5_[(_e4 | 1u)];
    let _e17 = storage_0_5_[(_e4 | 2u)];
    let _e37 = storage_0_5_[(_e4 | 6u)];
    let _e42 = storage_0_5_[(_e4 | 7u)];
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
    let _e138 = uniform_struct_0_0_.f19_.w;
    let _e142 = uniform_struct_0_0_.f20_.x;
    let _e146 = uniform_struct_0_0_.f20_.y;
    let _e150 = uniform_struct_0_0_.f20_.z;
    let _e154 = uniform_struct_0_0_.f20_.w;
    let _e158 = uniform_struct_0_0_.f21_.x;
    let _e162 = uniform_struct_0_0_.f21_.y;
    let _e166 = uniform_struct_0_0_.f21_.z;
    let _e170 = uniform_struct_0_0_.f21_.w;
    let _e174 = uniform_struct_0_0_.f7_.x;
    let _e182 = uniform_struct_0_0_.f7_.z;
    let _e202 = (_e42 > 0f);
    if _e202 {
        _0_u002e_sroa_u002e_0_u002e_0_15 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_15 = 1f;
    }
    let _e211 = _0_u002e_sroa_u002e_0_u002e_0_15;
    let _e214 = (select(0f, 1f, ((_e182 == -1f) | (_e107 == _e182))) * (select(0f, 1f, ((_e174 == -1f) | (_e112 == _e174))) * mix(_e47, _e52, _e211)));
    let _e218 = (in0_.x * _e214);
    let _e219 = (in0_.y * _e214);
    let _e220 = (_e214 * in0_.z);
    let _e225 = (((_e150 * _e218) + (_e154 * _e219)) + (_e158 * _e220));
    let _e230 = (((_e162 * _e218) + (_e166 * _e219)) + (_e170 * _e220));
    let _e235 = (((_e138 * _e218) + (_e142 * _e219)) + (_e146 * _e220));
    let _e236 = cos(_e117);
    let _e237 = sin(_e117);
    let _e240 = ((_e236 * _e225) - (_e237 * _e230));
    let _e243 = ((_e237 * _e225) + (_e236 * _e230));
    let _e259 = (_e7 + ((_e138 * _e235) + ((_e150 * _e240) + (_e162 * _e243))));
    let _e260 = (_e12 + ((_e142 * _e235) + ((_e154 * _e240) + (_e166 * _e243))));
    let _e261 = (_e17 + ((_e146 * _e235) + ((_e158 * _e240) + (_e170 * _e243))));
    let _e265 = uniform_struct_0_0_.f11_.x;
    let _e270 = uniform_struct_0_0_.f12_.x;
    let _e276 = uniform_struct_0_0_.f13_.x;
    let _e282 = uniform_struct_0_0_.f14_.x;
    let _e287 = uniform_struct_0_0_.f11_.y;
    let _e292 = uniform_struct_0_0_.f12_.y;
    let _e298 = uniform_struct_0_0_.f13_.y;
    let _e304 = uniform_struct_0_0_.f14_.y;
    let _e309 = uniform_struct_0_0_.f11_.z;
    let _e314 = uniform_struct_0_0_.f12_.z;
    let _e320 = uniform_struct_0_0_.f13_.z;
    let _e326 = uniform_struct_0_0_.f14_.z;
    let _e331 = uniform_struct_0_0_.f11_.w;
    let _e336 = uniform_struct_0_0_.f12_.w;
    let _e342 = uniform_struct_0_0_.f13_.w;
    let _e348 = uniform_struct_0_0_.f14_.w;
    vertex_out_1.position = vec4<f32>((_e282 + ((_e276 * _e261) + ((_e265 * _e259) + (_e270 * _e260)))), (_e304 + ((_e298 * _e261) + ((_e287 * _e259) + (_e292 * _e260)))), (_e326 + (((_e259 * _e309) + (_e260 * _e314)) + (_e261 * _e320))), (_e348 + (((_e259 * _e331) + (_e260 * _e336)) + (_e261 * _e342))));
    vertex_out_1.o0_ = vec2<f32>(in2_1.x, in2_1.y);
    if _e202 {
        _0_u002e_sroa_u002e_0_u002e_0_11 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_11 = 1f;
    }
    let _e366 = _0_u002e_sroa_u002e_0_u002e_0_11;
    let _e367 = mix(_e57, _e77, _e366);
    if _e202 {
        _0_u002e_sroa_u002e_0_u002e_0_12 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_12 = 1f;
    }
    let _e376 = _0_u002e_sroa_u002e_0_u002e_0_12;
    let _e377 = mix(_e62, _e82, _e376);
    if _e202 {
        _0_u002e_sroa_u002e_0_u002e_0_13 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_13 = 1f;
    }
    let _e386 = _0_u002e_sroa_u002e_0_u002e_0_13;
    let _e387 = mix(_e67, _e87, _e386);
    if _e202 {
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_14 = 1f;
        let _e391 = _0_u002e_sroa_u002e_0_u002e_0_14;
        vertex_out_1.o1_ = vec4<f32>(_e367, _e377, _e387, mix(_e72, _e92, _e391));
        vertex_out_1.o2_ = vec4<f32>(-(_e102), _e107, 0f, 0f);
        let _e403 = vertex_out_1;
        return _e403;
    }
    _0_u002e_sroa_u002e_0_u002e_0_14 = clamp((_e37 / _e42), 0f, 1f);
    let _e410 = _0_u002e_sroa_u002e_0_u002e_0_14;
    vertex_out_1.o1_ = vec4<f32>(_e367, _e377, _e387, mix(_e72, _e92, _e410));
    vertex_out_1.o2_ = vec4<f32>(-(_e102), _e107, 0f, 0f);
    let _e422 = vertex_out_1;
    return _e422;
}
