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
    var _0_u002e_sroa_u002e_0_u002e_0_1: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_2: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_3: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_4: u32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_10_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_7_u002e_0_: f32;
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
    var collided_u002e_sroa_u002e_8_u002e_1_: f32;
    var collided_u002e_sroa_u002e_9_u002e_1_: f32;
    var low_raw_u002e_sroa_u002e_0_u002e_1_: f32;
    var low_raw_u002e_sroa_u002e_0_u002e_1_1: f32;
    var low_u002e_sroa_u002e_0_u002e_2_: u32;
    var low_u002e_sroa_u002e_0_u002e_2_1: u32;
    var next: array<u32, 30>;
    var previous: array<u32, 30>;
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
    let _e179 = (global_invocation_id_3.x * 30u);
    let _e182 = storage_0_1_[_e179];
    let _e187 = storage_0_1_[(_e179 | 1u)];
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
    let _e588 = previous[(0u + 6u)];
    let _e589 = bitcast<f32>(_e588);
    let _e594 = previous[(0u + 7u)];
    let _e595 = bitcast<f32>(_e594);
    let _e600 = previous[(0u + 8u)];
    let _e601 = bitcast<f32>(_e600);
    let _e604 = step_[0u];
    let _e609 = step_[(0u + 1u)];
    let _e610 = bitcast<f32>(_e609);
    let _e615 = step_[(0u + 2u)];
    let _e616 = bitcast<f32>(_e615);
    let _e621 = step_[(0u + 3u)];
    let _e622 = bitcast<f32>(_e621);
    let _e627 = step_[(0u + 4u)];
    let _e628 = bitcast<f32>(_e627);
    let _e633 = step_[(0u + 5u)];
    let _e634 = bitcast<f32>(_e633);
    switch _e604 {
        case 1u: {
            let _e635 = (_e610 - _e589);
            let _e636 = (_e616 - _e595);
            let _e637 = (_e622 - _e601);
            let _e640 = dot(vec3<f32>(_e635, _e636, _e637), vec3<f32>(_e635, _e636, _e637));
            if !((_e640 <= 0.00000001f)) {
                let _e654 = ((_e628 * (1f / ((_e640 / (_e634 * _e634)) + 1f))) * (1f / sqrt(_e640)));
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (_e637 * _e654);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (_e636 * _e654);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (_e635 * _e654);
            } else {
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        }
        case 2u: {
            let _e671 = step_[(0u + 7u)];
            let _e672 = bitcast<f32>(_e671);
            let _e677 = step_[(0u + 6u)];
            let _e678 = bitcast<f32>(_e677);
            let _e679 = (_e589 - _e610);
            let _e680 = (_e595 - _e616);
            let _e681 = (_e601 - _e622);
            let _e700 = (_e628 * (1f / ((_e678 * (_e678 * dot(vec3<f32>(_e679, _e680, _e681), vec3<f32>(_e679, _e680, _e681)))) + 1f)));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (sin((_e672 + (_e679 * _e678))) * _e700);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (sin((_e672 + (_e681 * _e678))) * _e700);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (sin((_e672 + (_e680 * _e678))) * _e700);
        }
        default: {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    }
    let _e714 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_10_u002e_0_;
    let _e716 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_7_u002e_0_;
    let _e718 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_field_u002e_sroa_u002e_0_u002e_0_;
    let _e723 = step_[(0u + 9u)];
    let _e729 = step_[(0u + 10u)];
    let _e735 = step_[(0u + 11u)];
    let _e741 = step_[(0u + 12u)];
    let _e747 = step_[(0u + 13u)];
    let _e753 = step_[(0u + 14u)];
    let _e765 = previous[(0u + 9u)];
    let _e766 = bitcast<f32>(_e765);
    let _e771 = step_[(0u + 15u)];
    let _e772 = bitcast<f32>(_e771);
    let _e777 = step_[(0u + 8u)];
    let _e778 = bitcast<f32>(_e777);
    let _e782 = (_e766 + (_e778 * ((_e718 + (bitcast<f32>(_e723) + bitcast<f32>(_e741))) - (_e766 * _e772))));
    let _e787 = previous[(0u + 10u)];
    let _e788 = bitcast<f32>(_e787);
    let _e792 = (_e788 + (_e778 * ((_e716 + (bitcast<f32>(_e729) + bitcast<f32>(_e747))) - (_e772 * _e788))));
    let _e797 = previous[(0u + 11u)];
    let _e798 = bitcast<f32>(_e797);
    let _e802 = (_e798 + (_e778 * ((_e714 + (bitcast<f32>(_e735) + bitcast<f32>(_e753))) - (_e772 * _e798))));
    let _e806 = (_e589 + (_e778 * _e782));
    let _e807 = (_e595 + (_e778 * _e792));
    let _e808 = (_e601 + (_e778 * _e802));
    let _e813 = previous[(0u + 12u)];
    let _e815 = (_e778 + bitcast<f32>(_e813));
    let _e820 = previous[(0u + 13u)];
    let _e826 = previous[(0u + 14u)];
    let _e832 = previous[(0u + 15u)];
    let _e838 = previous[(0u + 16u)];
    let _e844 = previous[(0u + 17u)];
    let _e850 = previous[(0u + 18u)];
    let _e856 = previous[(0u + 19u)];
    let _e862 = previous[(0u + 20u)];
    let _e868 = previous[(0u + 21u)];
    let _e874 = previous[(0u + 22u)];
    let _e880 = previous[(0u + 23u)];
    let _e886 = previous[(0u + 24u)];
    let _e891 = step_[(0u + 16u)];
    let _e897 = step_[(0u + 17u)];
    let _e903 = step_[(0u + 18u)];
    let _e909 = step_[(0u + 19u)];
    let _e915 = step_[(0u + 20u)];
    let _e921 = step_[(0u + 21u)];
    let _e933 = previous[(0u + 26u)];
    let _e939 = previous[(0u + 27u)];
    let _e945 = previous[(0u + 28u)];
    let _e951 = previous[(0u + 29u)];
    let _e952 = bitcast<f32>(_e951);
    let _e962 = previous[(0u + 2u)];
    let _e963 = bitcast<f32>(_e962);
    if !((_e963 <= 1f)) {
        let _e971 = previous[(0u + 1u)];
        let _e972 = bitcast<f32>(_e971);
        let _e977 = previous[(0u + 3u)];
        let _e978 = bitcast<f32>(_e977);
        let _e980 = (_e886 ^ 1603805692u);
        let _e985 = (((_e980 >> 16u) ^ _e980) * 2146121005u);
        let _e990 = (((_e985 >> 15u) ^ _e985) * 2221713035u);
        let _e1000 = ((f32(((_e990 >> 24u) ^ (_e990 >> 8u))) * 0.000000059604645f) + (_e815 * _e972));
        if (_e978 == 1f) {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_0_u002e_0_ = min(floor(_e1000), (_e963 + -1f));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_5_u002e_0_ = _e972;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_7_u002e_0_ = _e978;
        } else {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_0_u002e_0_ = min(floor((_e963 * fract((_e1000 / _e963)))), (_e963 + -1f));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_5_u002e_0_ = _e972;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_7_u002e_0_ = _e978;
        }
    } else {
        let _e1022 = previous[0u];
        let _e1028 = previous[(0u + 1u)];
        let _e1034 = previous[(0u + 3u)];
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1022);
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_5_u002e_0_ = bitcast<f32>(_e1028);
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e1034);
    }
    let _e1040 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_0_u002e_0_;
    let _e1042 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_5_u002e_0_;
    let _e1044 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_167_u002e_48_u002e_sroa_u002e_7_u002e_0_;
    let _e1049 = previous[(0u + 5u)];
    let _e1055 = previous[(0u + 4u)];
    next[(0u + 6u)] = bitcast<u32>(_e806);
    next[(0u + 7u)] = bitcast<u32>(_e807);
    next[(0u + 8u)] = bitcast<u32>(_e808);
    next[(0u + 9u)] = bitcast<u32>(_e782);
    next[(0u + 10u)] = bitcast<u32>(_e792);
    next[(0u + 11u)] = bitcast<u32>(_e802);
    next[(0u + 12u)] = bitcast<u32>(_e815);
    next[(0u + 13u)] = bitcast<u32>(bitcast<f32>(_e820));
    next[(0u + 14u)] = bitcast<u32>(bitcast<f32>(_e826));
    next[(0u + 15u)] = bitcast<u32>(bitcast<f32>(_e832));
    next[(0u + 16u)] = bitcast<u32>(bitcast<f32>(_e838));
    next[(0u + 17u)] = bitcast<u32>(bitcast<f32>(_e844));
    next[(0u + 18u)] = bitcast<u32>(bitcast<f32>(_e850));
    next[(0u + 19u)] = bitcast<u32>(bitcast<f32>(_e856));
    next[(0u + 20u)] = bitcast<u32>(bitcast<f32>(_e862));
    next[(0u + 21u)] = bitcast<u32>(bitcast<f32>(_e868));
    next[(0u + 22u)] = bitcast<u32>(bitcast<f32>(_e874));
    next[(0u + 23u)] = bitcast<u32>(bitcast<f32>(_e880));
    next[(0u + 24u)] = _e886;
    next[(0u + 25u)] = bitcast<u32>(-(dot(vec3<f32>((_e806 - bitcast<f32>(_e891)), (_e807 - bitcast<f32>(_e897)), (_e808 - bitcast<f32>(_e903))), vec3<f32>(bitcast<f32>(_e909), bitcast<f32>(_e915), bitcast<f32>(_e921)))));
    next[(0u + 26u)] = bitcast<u32>(bitcast<f32>(_e933));
    next[(0u + 27u)] = bitcast<u32>(bitcast<f32>(_e939));
    next[(0u + 28u)] = bitcast<u32>((fract(((bitcast<f32>(_e945) + (_e778 * _e952)) / 6.2831855f)) * 6.2831855f));
    next[(0u + 29u)] = bitcast<u32>(_e952);
    next[0u] = bitcast<u32>(_e1040);
    next[(0u + 1u)] = bitcast<u32>(_e1042);
    next[(0u + 2u)] = bitcast<u32>(_e963);
    next[(0u + 3u)] = bitcast<u32>(_e1044);
    next[(0u + 4u)] = bitcast<u32>(bitcast<f32>(_e1055));
    next[(0u + 5u)] = bitcast<u32>(bitcast<f32>(_e1049));
    let _e1210 = uniform_struct_0_0_.f23_.x;
    let _e1214 = uniform_struct_0_0_.f23_.y;
    let _e1218 = uniform_struct_0_0_.f23_.z;
    if (_e1210 == 0f) {
        let _e1229 = next[(0u + 1u)];
        let _e1235 = next[(0u + 2u)];
        let _e1241 = next[(0u + 3u)];
        let _e1247 = next[(0u + 4u)];
        let _e1253 = next[(0u + 5u)];
        let _e1259 = next[(0u + 6u)];
        let _e1265 = next[(0u + 7u)];
        let _e1271 = next[(0u + 8u)];
        let _e1277 = next[(0u + 9u)];
        let _e1283 = next[(0u + 10u)];
        let _e1289 = next[(0u + 11u)];
        let _e1295 = next[(0u + 12u)];
        let _e1301 = next[(0u + 13u)];
        let _e1307 = next[(0u + 14u)];
        let _e1313 = next[(0u + 15u)];
        let _e1319 = next[(0u + 16u)];
        let _e1325 = next[(0u + 17u)];
        let _e1331 = next[(0u + 18u)];
        let _e1337 = next[(0u + 19u)];
        let _e1343 = next[(0u + 20u)];
        let _e1349 = next[(0u + 21u)];
        let _e1355 = next[(0u + 22u)];
        let _e1361 = next[(0u + 23u)];
        let _e1367 = next[(0u + 24u)];
        let _e1373 = next[(0u + 25u)];
        let _e1379 = next[(0u + 26u)];
        let _e1385 = next[(0u + 27u)];
        let _e1391 = next[(0u + 28u)];
        let _e1397 = next[(0u + 29u)];
        collided_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e1229);
        collided_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e1235);
        collided_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e1241);
        collided_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e1247);
        collided_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e1253);
        collided_u002e_sroa_u002e_13_u002e_1_ = bitcast<f32>(_e1259);
        collided_u002e_sroa_u002e_16_u002e_1_ = bitcast<f32>(_e1265);
        collided_u002e_sroa_u002e_17_u002e_1_ = bitcast<f32>(_e1271);
        collided_u002e_sroa_u002e_18_u002e_1_ = bitcast<f32>(_e1277);
        collided_u002e_sroa_u002e_21_u002e_1_ = bitcast<f32>(_e1283);
        collided_u002e_sroa_u002e_22_u002e_1_ = bitcast<f32>(_e1289);
        collided_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e1295);
        collided_u002e_sroa_u002e_27_u002e_1_ = bitcast<f32>(_e1301);
        collided_u002e_sroa_u002e_31_u002e_1_ = bitcast<f32>(_e1307);
        collided_u002e_sroa_u002e_34_u002e_1_ = bitcast<f32>(_e1313);
        collided_u002e_sroa_u002e_37_u002e_1_ = bitcast<f32>(_e1319);
        collided_u002e_sroa_u002e_40_u002e_1_ = bitcast<f32>(_e1325);
        collided_u002e_sroa_u002e_43_u002e_1_ = bitcast<f32>(_e1331);
        collided_u002e_sroa_u002e_46_u002e_1_ = bitcast<f32>(_e1337);
        collided_u002e_sroa_u002e_49_u002e_1_ = bitcast<f32>(_e1343);
        collided_u002e_sroa_u002e_52_u002e_1_ = bitcast<f32>(_e1349);
        collided_u002e_sroa_u002e_55_u002e_1_ = bitcast<f32>(_e1355);
        collided_u002e_sroa_u002e_58_u002e_1_ = bitcast<f32>(_e1361);
        _0_ = bitcast<f32>(_e1367);
        collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e1373);
        collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e1379);
        collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e1385);
        collided_u002e_sroa_u002e_73_u002e_1_ = bitcast<f32>(_e1391);
        collided_u002e_sroa_u002e_76_u002e_1_ = bitcast<f32>(_e1397);
    } else {
        let _e1432 = next[(0u + 6u)];
        let _e1433 = bitcast<f32>(_e1432);
        let _e1438 = next[(0u + 7u)];
        let _e1439 = bitcast<f32>(_e1438);
        let _e1444 = next[(0u + 8u)];
        let _e1445 = bitcast<f32>(_e1444);
        let _e1449 = uniform_struct_0_0_.f11_.x;
        let _e1454 = uniform_struct_0_0_.f12_.x;
        let _e1460 = uniform_struct_0_0_.f13_.x;
        let _e1466 = uniform_struct_0_0_.f14_.x;
        let _e1471 = uniform_struct_0_0_.f11_.y;
        let _e1476 = uniform_struct_0_0_.f12_.y;
        let _e1482 = uniform_struct_0_0_.f13_.y;
        let _e1488 = uniform_struct_0_0_.f14_.y;
        let _e1493 = uniform_struct_0_0_.f11_.w;
        let _e1498 = uniform_struct_0_0_.f12_.w;
        let _e1504 = uniform_struct_0_0_.f13_.w;
        let _e1510 = uniform_struct_0_0_.f14_.w;
        let _e1511 = (_e1510 + (((_e1433 * _e1493) + (_e1439 * _e1498)) + (_e1445 * _e1504)));
        let _e1517 = select(0f, (1f / _e1511), (_e1511 > 0.000001f));
        let _e1518 = ((_e1466 + (((_e1433 * _e1449) + (_e1439 * _e1454)) + (_e1445 * _e1460))) * _e1517);
        let _e1519 = ((_e1488 + (((_e1433 * _e1471) + (_e1439 * _e1476)) + (_e1445 * _e1482))) * _e1517);
        let _e1521 = textureDimensions(tex_0_6_);
        let _e1528 = f32(_e1521.x);
        let _e1529 = (((_e1518 * 0.5f) + 0.5f) * _e1528);
        if ((_e1521.x != 0u) & !((_e1529 <= 0f))) {
            if (_e1529 < _e1528) {
                _0_u002e_sroa_u002e_0_u002e_0_2 = u32(_e1529);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_2 = (_e1521.x + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_2 = 0u;
        }
        let _e1545 = _0_u002e_sroa_u002e_0_u002e_0_2;
        let _e1550 = f32(_e1521.y);
        let _e1551 = ((0.5f - (_e1519 * 0.5f)) * _e1550);
        if ((_e1521.y != 0u) & !((_e1551 <= 0f))) {
            if (_e1551 < _e1550) {
                _0_u002e_sroa_u002e_0_u002e_0_4 = u32(_e1551);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_4 = (_e1521.y + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_4 = 0u;
        }
        let _e1567 = _0_u002e_sroa_u002e_0_u002e_0_4;
        if (_e1517 == 0f) {
            _0_u002e_sroa_u002e_0_u002e_0_ = -1f;
        } else {
            let _e1577 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e1545), bitcast<i32>(_e1567)), 0u);
            if !((_e1577 >= 1f)) {
                let _e1584 = uniform_struct_0_0_.f15_.w;
                let _e1589 = uniform_struct_0_0_.f16_.w;
                let _e1595 = uniform_struct_0_0_.f17_.w;
                let _e1601 = uniform_struct_0_0_.f18_.w;
                let _e1602 = (_e1601 + (((_e1518 * _e1584) + (_e1519 * _e1589)) + (_e1577 * _e1595)));
                let _e1606 = select(0.000001f, _e1602, (_e1602 > 0.000001f));
                let _e1610 = uniform_struct_0_0_.f15_.x;
                let _e1615 = uniform_struct_0_0_.f16_.x;
                let _e1621 = uniform_struct_0_0_.f17_.x;
                let _e1627 = uniform_struct_0_0_.f18_.x;
                let _e1633 = uniform_struct_0_0_.f15_.y;
                let _e1638 = uniform_struct_0_0_.f16_.y;
                let _e1644 = uniform_struct_0_0_.f17_.y;
                let _e1650 = uniform_struct_0_0_.f18_.y;
                let _e1656 = uniform_struct_0_0_.f15_.z;
                let _e1661 = uniform_struct_0_0_.f16_.z;
                let _e1667 = uniform_struct_0_0_.f17_.z;
                let _e1673 = uniform_struct_0_0_.f18_.z;
                let _e1679 = uniform_struct_0_0_.f19_.x;
                let _e1683 = uniform_struct_0_0_.f19_.y;
                let _e1687 = uniform_struct_0_0_.f19_.z;
                let _e1691 = uniform_struct_0_0_.f19_.w;
                let _e1695 = uniform_struct_0_0_.f20_.x;
                let _e1699 = uniform_struct_0_0_.f20_.y;
                _0_u002e_sroa_u002e_0_u002e_0_ = dot(vec3<f32>((((_e1627 + (((_e1518 * _e1610) + (_e1519 * _e1615)) + (_e1577 * _e1621))) / _e1606) - _e1679), (((_e1650 + (((_e1518 * _e1633) + (_e1519 * _e1638)) + (_e1577 * _e1644))) / _e1606) - _e1683), (((_e1673 + (((_e1518 * _e1656) + (_e1519 * _e1661)) + (_e1577 * _e1667))) / _e1606) - _e1687)), vec3<f32>(_e1691, _e1695, _e1699));
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = -1f;
            }
        }
        let _e1718 = _0_u002e_sroa_u002e_0_u002e_0_;
        if !((_e1718 <= 0f)) {
            let _e1725 = uniform_struct_0_0_.f19_.x;
            let _e1729 = uniform_struct_0_0_.f19_.y;
            let _e1733 = uniform_struct_0_0_.f19_.z;
            let _e1737 = uniform_struct_0_0_.f19_.w;
            let _e1741 = uniform_struct_0_0_.f20_.x;
            let _e1745 = uniform_struct_0_0_.f20_.y;
            let _e1757 = uniform_struct_0_0_.f19_.x;
            let _e1761 = uniform_struct_0_0_.f19_.y;
            let _e1765 = uniform_struct_0_0_.f19_.z;
            let _e1769 = uniform_struct_0_0_.f19_.w;
            let _e1773 = uniform_struct_0_0_.f20_.x;
            let _e1777 = uniform_struct_0_0_.f20_.y;
            let _e1791 = dot(vec3<f32>((_e1433 - _e1757), (_e1439 - _e1761), (_e1445 - _e1765)), vec3<f32>(_e1769, _e1773, _e1777));
            if !((_e1791 <= _e1718)) {
                if (_e1210 == 1f) {
                    let _e1800 = next[(0u + 9u)];
                    let _e1806 = next[(0u + 10u)];
                    let _e1812 = next[(0u + 11u)];
                    let _e1818 = next[(0u + 12u)];
                    let _e1819 = bitcast<f32>(_e1818);
                    let _e1824 = next[(0u + 25u)];
                    let _e1830 = next[(0u + 14u)];
                    let _e1836 = next[(0u + 15u)];
                    let _e1842 = next[(0u + 16u)];
                    let _e1848 = next[(0u + 17u)];
                    let _e1854 = next[(0u + 18u)];
                    let _e1860 = next[(0u + 19u)];
                    let _e1866 = next[(0u + 20u)];
                    let _e1872 = next[(0u + 21u)];
                    let _e1878 = next[(0u + 22u)];
                    let _e1884 = next[(0u + 23u)];
                    let _e1890 = next[(0u + 24u)];
                    let _e1896 = next[(0u + 26u)];
                    let _e1902 = next[(0u + 27u)];
                    let _e1908 = next[(0u + 28u)];
                    let _e1914 = next[(0u + 29u)];
                    let _e1920 = next[(0u + 1u)];
                    let _e1926 = next[(0u + 2u)];
                    let _e1932 = next[(0u + 3u)];
                    let _e1938 = next[(0u + 4u)];
                    let _e1944 = next[(0u + 5u)];
                    collided_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e1920);
                    collided_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e1926);
                    collided_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e1932);
                    collided_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e1938);
                    collided_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e1944);
                    collided_u002e_sroa_u002e_13_u002e_1_ = _e1433;
                    collided_u002e_sroa_u002e_16_u002e_1_ = _e1439;
                    collided_u002e_sroa_u002e_17_u002e_1_ = _e1445;
                    collided_u002e_sroa_u002e_18_u002e_1_ = bitcast<f32>(_e1800);
                    collided_u002e_sroa_u002e_21_u002e_1_ = bitcast<f32>(_e1806);
                    collided_u002e_sroa_u002e_22_u002e_1_ = bitcast<f32>(_e1812);
                    collided_u002e_sroa_u002e_23_u002e_1_ = _e1819;
                    collided_u002e_sroa_u002e_27_u002e_1_ = _e1819;
                    collided_u002e_sroa_u002e_31_u002e_1_ = bitcast<f32>(_e1830);
                    collided_u002e_sroa_u002e_34_u002e_1_ = bitcast<f32>(_e1836);
                    collided_u002e_sroa_u002e_37_u002e_1_ = bitcast<f32>(_e1842);
                    collided_u002e_sroa_u002e_40_u002e_1_ = bitcast<f32>(_e1848);
                    collided_u002e_sroa_u002e_43_u002e_1_ = bitcast<f32>(_e1854);
                    collided_u002e_sroa_u002e_46_u002e_1_ = bitcast<f32>(_e1860);
                    collided_u002e_sroa_u002e_49_u002e_1_ = bitcast<f32>(_e1866);
                    collided_u002e_sroa_u002e_52_u002e_1_ = bitcast<f32>(_e1872);
                    collided_u002e_sroa_u002e_55_u002e_1_ = bitcast<f32>(_e1878);
                    collided_u002e_sroa_u002e_58_u002e_1_ = bitcast<f32>(_e1884);
                    _0_ = bitcast<f32>(_e1890);
                    collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e1824);
                    collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e1896);
                    collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e1902);
                    collided_u002e_sroa_u002e_73_u002e_1_ = bitcast<f32>(_e1908);
                    collided_u002e_sroa_u002e_76_u002e_1_ = bitcast<f32>(_e1914);
                } else {
                    let _e1990 = uniform_struct_0_0_.f19_.w;
                    let _e1994 = uniform_struct_0_0_.f20_.x;
                    let _e1998 = uniform_struct_0_0_.f20_.y;
                    let _e2010 = uniform_struct_0_0_.f11_.x;
                    let _e2015 = uniform_struct_0_0_.f12_.x;
                    let _e2021 = uniform_struct_0_0_.f13_.x;
                    let _e2027 = uniform_struct_0_0_.f14_.x;
                    let _e2032 = uniform_struct_0_0_.f11_.y;
                    let _e2037 = uniform_struct_0_0_.f12_.y;
                    let _e2043 = uniform_struct_0_0_.f13_.y;
                    let _e2049 = uniform_struct_0_0_.f14_.y;
                    let _e2054 = uniform_struct_0_0_.f11_.w;
                    let _e2059 = uniform_struct_0_0_.f12_.w;
                    let _e2065 = uniform_struct_0_0_.f13_.w;
                    let _e2071 = uniform_struct_0_0_.f14_.w;
                    let _e2072 = (_e2071 + (((_e1433 * _e2054) + (_e1439 * _e2059)) + (_e1445 * _e2065)));
                    let _e2078 = select(0f, (1f / _e2072), (_e2072 > 0.000001f));
                    let _e2082 = textureDimensions(tex_0_6_);
                    let _e2089 = f32(_e2082.x);
                    let _e2090 = (((((_e2027 + (((_e1433 * _e2010) + (_e1439 * _e2015)) + (_e1445 * _e2021))) * _e2078) * 0.5f) + 0.5f) * _e2089);
                    if ((_e2082.x != 0u) & !((_e2090 <= 0f))) {
                        if (_e2090 < _e2089) {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = u32(_e2090);
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = (_e2082.x + 4294967295u);
                        }
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                    }
                    let _e2106 = _0_u002e_sroa_u002e_0_u002e_0_1;
                    let _e2111 = f32(_e2082.y);
                    let _e2112 = ((0.5f - (((_e2049 + (((_e1433 * _e2032) + (_e1439 * _e2037)) + (_e1445 * _e2043))) * _e2078) * 0.5f)) * _e2111);
                    if ((_e2082.y != 0u) & !((_e2112 <= 0f))) {
                        if (_e2112 < _e2111) {
                            _0_u002e_sroa_u002e_0_u002e_0_3 = u32(_e2112);
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_3 = (_e2082.y + 4294967295u);
                        }
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                    }
                    let _e2128 = _0_u002e_sroa_u002e_0_u002e_0_3;
                    if (_e2078 == 0f) {
                        recovered_u002e_sroa_u002e_0_u002e_1_ = _e1990;
                        recovered_u002e_sroa_u002e_9_u002e_1_ = _e1994;
                        recovered_u002e_sroa_u002e_11_u002e_1_ = _e1998;
                    } else {
                        let _e2135 = textureDimensions(tex_0_6_);
                        let _e2142 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2106), bitcast<i32>(_e2128)), 0u);
                        if !((_e2142 >= 1f)) {
                            let _e2146 = f32(_e2106);
                            let _e2151 = u32(max((_e2146 + -1f), 0f));
                            let _e2158 = u32(min((_e2146 + 1f), (f32(_e2135.x) + -1f)));
                            let _e2159 = f32(_e2128);
                            let _e2164 = u32(max((_e2159 + -1f), 0f));
                            let _e2171 = u32(min((_e2159 + 1f), (f32(_e2135.y) + -1f)));
                            let _e2177 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2151), bitcast<i32>(_e2128)), 0u);
                            let _e2182 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2158), bitcast<i32>(_e2128)), 0u);
                            let _e2189 = !((_e2177 < 1f));
                            if (_e2189 | !((_e2182 < 1f))) {
                                low_raw_u002e_sroa_u002e_0_u002e_1_1 = select(_e2177, _e2182, _e2189);
                                low_u002e_sroa_u002e_0_u002e_2_1 = select(_e2151, _e2158, _e2189);
                            } else {
                                let _e2198 = (abs((_e2177 - _e2142)) < abs((_e2182 - _e2142)));
                                let _e2199 = select(_e2158, _e2151, _e2198);
                                if _e2198 {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e2177;
                                    low_u002e_sroa_u002e_0_u002e_2_1 = _e2199;
                                } else {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e2182;
                                    low_u002e_sroa_u002e_0_u002e_2_1 = _e2199;
                                }
                            }
                            let _e2205 = low_raw_u002e_sroa_u002e_0_u002e_1_1;
                            let _e2207 = low_u002e_sroa_u002e_0_u002e_2_1;
                            let _e2212 = select(0f, 1f, (_e2205 < 1f));
                            let _e2218 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2106), bitcast<i32>(_e2164)), 0u);
                            let _e2223 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2106), bitcast<i32>(_e2171)), 0u);
                            let _e2230 = !((_e2218 < 1f));
                            if (_e2230 | !((_e2223 < 1f))) {
                                low_raw_u002e_sroa_u002e_0_u002e_1_ = select(_e2218, _e2223, _e2230);
                                low_u002e_sroa_u002e_0_u002e_2_ = select(_e2164, _e2171, _e2230);
                            } else {
                                let _e2239 = (abs((_e2218 - _e2142)) < abs((_e2223 - _e2142)));
                                let _e2240 = select(_e2171, _e2164, _e2239);
                                if _e2239 {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_ = _e2218;
                                    low_u002e_sroa_u002e_0_u002e_2_ = _e2240;
                                } else {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_ = _e2223;
                                    low_u002e_sroa_u002e_0_u002e_2_ = _e2240;
                                }
                            }
                            let _e2246 = low_raw_u002e_sroa_u002e_0_u002e_1_;
                            let _e2248 = low_u002e_sroa_u002e_0_u002e_2_;
                            let _e2253 = select(0f, 1f, (_e2246 < 1f));
                            let _e2255 = textureDimensions(tex_0_6_);
                            let _e2263 = (_e2146 + 0.5f);
                            let _e2268 = (((_e2263 / f32(bitcast<i32>(_e2255.x))) * 2f) + -1f);
                            let _e2270 = (_e2159 + 0.5f);
                            let _e2275 = (1f - ((_e2270 / f32(bitcast<i32>(_e2255.y))) * 2f));
                            let _e2279 = uniform_struct_0_0_.f15_.w;
                            let _e2284 = uniform_struct_0_0_.f16_.w;
                            let _e2290 = uniform_struct_0_0_.f17_.w;
                            let _e2296 = uniform_struct_0_0_.f18_.w;
                            let _e2297 = (_e2296 + ((_e2142 * _e2290) + ((_e2279 * _e2268) + (_e2284 * _e2275))));
                            let _e2301 = select(0.000001f, _e2297, (_e2297 > 0.000001f));
                            let _e2305 = uniform_struct_0_0_.f15_.x;
                            let _e2310 = uniform_struct_0_0_.f16_.x;
                            let _e2316 = uniform_struct_0_0_.f17_.x;
                            let _e2322 = uniform_struct_0_0_.f18_.x;
                            let _e2324 = ((_e2322 + (((_e2268 * _e2305) + (_e2275 * _e2310)) + (_e2142 * _e2316))) / _e2301);
                            let _e2328 = uniform_struct_0_0_.f15_.y;
                            let _e2333 = uniform_struct_0_0_.f16_.y;
                            let _e2339 = uniform_struct_0_0_.f17_.y;
                            let _e2345 = uniform_struct_0_0_.f18_.y;
                            let _e2347 = ((_e2345 + (((_e2268 * _e2328) + (_e2275 * _e2333)) + (_e2142 * _e2339))) / _e2301);
                            let _e2351 = uniform_struct_0_0_.f15_.z;
                            let _e2356 = uniform_struct_0_0_.f16_.z;
                            let _e2362 = uniform_struct_0_0_.f17_.z;
                            let _e2368 = uniform_struct_0_0_.f18_.z;
                            let _e2370 = ((_e2368 + (((_e2268 * _e2351) + (_e2275 * _e2356)) + (_e2142 * _e2362))) / _e2301);
                            let _e2384 = ((((f32(_e2207) + 0.5f) / f32(bitcast<i32>(_e2255.x))) * 2f) + -1f);
                            let _e2389 = (1f - ((_e2270 / f32(bitcast<i32>(_e2255.y))) * 2f));
                            let _e2393 = uniform_struct_0_0_.f15_.w;
                            let _e2398 = uniform_struct_0_0_.f16_.w;
                            let _e2404 = uniform_struct_0_0_.f17_.w;
                            let _e2410 = uniform_struct_0_0_.f18_.w;
                            let _e2411 = (_e2410 + ((_e2205 * _e2404) + ((_e2393 * _e2384) + (_e2398 * _e2389))));
                            let _e2415 = select(0.000001f, _e2411, (_e2411 > 0.000001f));
                            let _e2419 = uniform_struct_0_0_.f15_.x;
                            let _e2424 = uniform_struct_0_0_.f16_.x;
                            let _e2430 = uniform_struct_0_0_.f17_.x;
                            let _e2436 = uniform_struct_0_0_.f18_.x;
                            let _e2442 = uniform_struct_0_0_.f15_.y;
                            let _e2447 = uniform_struct_0_0_.f16_.y;
                            let _e2453 = uniform_struct_0_0_.f17_.y;
                            let _e2459 = uniform_struct_0_0_.f18_.y;
                            let _e2465 = uniform_struct_0_0_.f15_.z;
                            let _e2470 = uniform_struct_0_0_.f16_.z;
                            let _e2476 = uniform_struct_0_0_.f17_.z;
                            let _e2482 = uniform_struct_0_0_.f18_.z;
                            let _e2495 = (((_e2263 / f32(bitcast<i32>(_e2255.x))) * 2f) + -1f);
                            let _e2503 = (1f - (((f32(_e2248) + 0.5f) / f32(bitcast<i32>(_e2255.y))) * 2f));
                            let _e2507 = uniform_struct_0_0_.f15_.w;
                            let _e2512 = uniform_struct_0_0_.f16_.w;
                            let _e2518 = uniform_struct_0_0_.f17_.w;
                            let _e2524 = uniform_struct_0_0_.f18_.w;
                            let _e2525 = (_e2524 + ((_e2246 * _e2518) + ((_e2507 * _e2495) + (_e2512 * _e2503))));
                            let _e2529 = select(0.000001f, _e2525, (_e2525 > 0.000001f));
                            let _e2533 = uniform_struct_0_0_.f15_.x;
                            let _e2538 = uniform_struct_0_0_.f16_.x;
                            let _e2544 = uniform_struct_0_0_.f17_.x;
                            let _e2550 = uniform_struct_0_0_.f18_.x;
                            let _e2556 = uniform_struct_0_0_.f15_.y;
                            let _e2561 = uniform_struct_0_0_.f16_.y;
                            let _e2567 = uniform_struct_0_0_.f17_.y;
                            let _e2573 = uniform_struct_0_0_.f18_.y;
                            let _e2579 = uniform_struct_0_0_.f15_.z;
                            let _e2584 = uniform_struct_0_0_.f16_.z;
                            let _e2590 = uniform_struct_0_0_.f17_.z;
                            let _e2596 = uniform_struct_0_0_.f18_.z;
                            let _e2602 = (_e2212 * (((_e2436 + (((_e2384 * _e2419) + (_e2389 * _e2424)) + (_e2205 * _e2430))) / _e2415) - _e2324));
                            let _e2603 = (_e2212 * (((_e2459 + (((_e2384 * _e2442) + (_e2389 * _e2447)) + (_e2205 * _e2453))) / _e2415) - _e2347));
                            let _e2604 = (_e2212 * (((_e2482 + (((_e2384 * _e2465) + (_e2389 * _e2470)) + (_e2205 * _e2476))) / _e2415) - _e2370));
                            let _e2608 = (_e2253 * (((_e2550 + (((_e2495 * _e2533) + (_e2503 * _e2538)) + (_e2246 * _e2544))) / _e2529) - _e2324));
                            let _e2609 = (_e2253 * (((_e2573 + (((_e2495 * _e2556) + (_e2503 * _e2561)) + (_e2246 * _e2567))) / _e2529) - _e2347));
                            let _e2610 = (_e2253 * (((_e2596 + (((_e2495 * _e2579) + (_e2503 * _e2584)) + (_e2246 * _e2590))) / _e2529) - _e2370));
                            let _e2627 = (((cross(vec3<f32>(_e2602, _e2603, _e2604), vec3<f32>(_e2608, _e2609, _e2610)).x * cross(vec3<f32>(_e2602, _e2603, _e2604), vec3<f32>(_e2608, _e2609, _e2610)).x) + (cross(vec3<f32>(_e2602, _e2603, _e2604), vec3<f32>(_e2608, _e2609, _e2610)).y * cross(vec3<f32>(_e2602, _e2603, _e2604), vec3<f32>(_e2608, _e2609, _e2610)).y)) + (cross(vec3<f32>(_e2602, _e2603, _e2604), vec3<f32>(_e2608, _e2609, _e2610)).z * cross(vec3<f32>(_e2602, _e2603, _e2604), vec3<f32>(_e2608, _e2609, _e2610)).z));
                            if (_e2627 > 0.000000000000000000000000000001f) {
                                let _e2632 = (1f / sqrt(_e2627));
                                recovered_u002e_sroa_u002e_0_u002e_1_ = (cross(vec3<f32>(_e2602, _e2603, _e2604), vec3<f32>(_e2608, _e2609, _e2610)).x * _e2632);
                                recovered_u002e_sroa_u002e_9_u002e_1_ = (cross(vec3<f32>(_e2602, _e2603, _e2604), vec3<f32>(_e2608, _e2609, _e2610)).y * _e2632);
                                recovered_u002e_sroa_u002e_11_u002e_1_ = (cross(vec3<f32>(_e2602, _e2603, _e2604), vec3<f32>(_e2608, _e2609, _e2610)).z * _e2632);
                            } else {
                                recovered_u002e_sroa_u002e_0_u002e_1_ = _e1990;
                                recovered_u002e_sroa_u002e_9_u002e_1_ = _e1994;
                                recovered_u002e_sroa_u002e_11_u002e_1_ = _e1998;
                            }
                        } else {
                            recovered_u002e_sroa_u002e_0_u002e_1_ = _e1990;
                            recovered_u002e_sroa_u002e_9_u002e_1_ = _e1994;
                            recovered_u002e_sroa_u002e_11_u002e_1_ = _e1998;
                        }
                    }
                    let _e2646 = recovered_u002e_sroa_u002e_0_u002e_1_;
                    let _e2648 = recovered_u002e_sroa_u002e_9_u002e_1_;
                    let _e2650 = recovered_u002e_sroa_u002e_11_u002e_1_;
                    let _e2655 = (dot(vec3<f32>(_e2646, _e2648, _e2650), vec3<f32>(_e1737, _e1741, _e1745)) > 0f);
                    let _e2659 = select(_e2646, -(_e2646), _e2655);
                    let _e2660 = select(_e2648, -(_e2648), _e2655);
                    let _e2661 = select(_e2650, -(_e2650), _e2655);
                    let _e2666 = ((_e1791 - _e1718) * dot(vec3<f32>(_e1737, _e1741, _e1745), vec3<f32>(_e2659, _e2660, _e2661)));
                    let _e2671 = select(0f, -(_e2666), (_e2666 < 0f));
                    let _e2675 = select(1f, _e2671, (_e2671 < 1f));
                    let _e2679 = (_e1433 + (_e2659 * _e2675));
                    let _e2680 = (_e1439 + (_e2660 * _e2675));
                    let _e2681 = (_e1445 + (_e2661 * _e2675));
                    let _e2686 = next[(0u + 9u)];
                    let _e2687 = bitcast<f32>(_e2686);
                    let _e2692 = next[(0u + 10u)];
                    let _e2693 = bitcast<f32>(_e2692);
                    let _e2698 = next[(0u + 11u)];
                    let _e2699 = bitcast<f32>(_e2698);
                    let _e2702 = dot(vec3<f32>(_e2687, _e2693, _e2699), vec3<f32>(_e2659, _e2660, _e2661));
                    let _e2714 = (1f - _e1218);
                    let _e2718 = (_e1214 * select(0f, _e2702, (_e2702 < 0f)));
                    let _e2729 = next[(0u + 13u)];
                    let _e2742 = next[(0u + 12u)];
                    let _e2748 = next[(0u + 14u)];
                    let _e2754 = next[(0u + 15u)];
                    let _e2760 = next[(0u + 16u)];
                    let _e2766 = next[(0u + 17u)];
                    let _e2772 = next[(0u + 18u)];
                    let _e2778 = next[(0u + 19u)];
                    let _e2784 = next[(0u + 20u)];
                    let _e2790 = next[(0u + 21u)];
                    let _e2796 = next[(0u + 22u)];
                    let _e2802 = next[(0u + 23u)];
                    let _e2808 = next[(0u + 24u)];
                    let _e2814 = next[(0u + 26u)];
                    let _e2820 = next[(0u + 27u)];
                    let _e2826 = next[(0u + 28u)];
                    let _e2832 = next[(0u + 29u)];
                    let _e2838 = next[(0u + 1u)];
                    let _e2844 = next[(0u + 2u)];
                    let _e2850 = next[(0u + 3u)];
                    let _e2856 = next[(0u + 4u)];
                    let _e2862 = next[(0u + 5u)];
                    collided_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e2838);
                    collided_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e2844);
                    collided_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e2850);
                    collided_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e2856);
                    collided_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e2862);
                    collided_u002e_sroa_u002e_13_u002e_1_ = _e2679;
                    collided_u002e_sroa_u002e_16_u002e_1_ = _e2680;
                    collided_u002e_sroa_u002e_17_u002e_1_ = _e2681;
                    collided_u002e_sroa_u002e_18_u002e_1_ = ((_e2714 * (_e2687 - (_e2659 * _e2702))) - (_e2659 * _e2718));
                    collided_u002e_sroa_u002e_21_u002e_1_ = ((_e2714 * (_e2693 - (_e2660 * _e2702))) - (_e2660 * _e2718));
                    collided_u002e_sroa_u002e_22_u002e_1_ = ((_e2714 * (_e2699 - (_e2661 * _e2702))) - (_e2661 * _e2718));
                    collided_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e2742);
                    collided_u002e_sroa_u002e_27_u002e_1_ = bitcast<f32>(_e2729);
                    collided_u002e_sroa_u002e_31_u002e_1_ = bitcast<f32>(_e2748);
                    collided_u002e_sroa_u002e_34_u002e_1_ = bitcast<f32>(_e2754);
                    collided_u002e_sroa_u002e_37_u002e_1_ = bitcast<f32>(_e2760);
                    collided_u002e_sroa_u002e_40_u002e_1_ = bitcast<f32>(_e2766);
                    collided_u002e_sroa_u002e_43_u002e_1_ = bitcast<f32>(_e2772);
                    collided_u002e_sroa_u002e_46_u002e_1_ = bitcast<f32>(_e2778);
                    collided_u002e_sroa_u002e_49_u002e_1_ = bitcast<f32>(_e2784);
                    collided_u002e_sroa_u002e_52_u002e_1_ = bitcast<f32>(_e2790);
                    collided_u002e_sroa_u002e_55_u002e_1_ = bitcast<f32>(_e2796);
                    collided_u002e_sroa_u002e_58_u002e_1_ = bitcast<f32>(_e2802);
                    _0_ = bitcast<f32>(_e2808);
                    collided_u002e_sroa_u002e_64_u002e_1_ = -(dot(vec3<f32>((_e2679 - _e1725), (_e2680 - _e1729), (_e2681 - _e1733)), vec3<f32>(_e1737, _e1741, _e1745)));
                    collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e2814);
                    collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e2820);
                    collided_u002e_sroa_u002e_73_u002e_1_ = bitcast<f32>(_e2826);
                    collided_u002e_sroa_u002e_76_u002e_1_ = bitcast<f32>(_e2832);
                }
            } else {
                let _e2897 = next[(0u + 1u)];
                let _e2903 = next[(0u + 2u)];
                let _e2909 = next[(0u + 3u)];
                let _e2915 = next[(0u + 4u)];
                let _e2921 = next[(0u + 5u)];
                let _e2927 = next[(0u + 7u)];
                let _e2933 = next[(0u + 8u)];
                let _e2939 = next[(0u + 9u)];
                let _e2945 = next[(0u + 10u)];
                let _e2951 = next[(0u + 11u)];
                let _e2957 = next[(0u + 12u)];
                let _e2963 = next[(0u + 13u)];
                let _e2969 = next[(0u + 14u)];
                let _e2975 = next[(0u + 15u)];
                let _e2981 = next[(0u + 16u)];
                let _e2987 = next[(0u + 17u)];
                let _e2993 = next[(0u + 18u)];
                let _e2999 = next[(0u + 19u)];
                let _e3005 = next[(0u + 20u)];
                let _e3011 = next[(0u + 21u)];
                let _e3017 = next[(0u + 22u)];
                let _e3023 = next[(0u + 23u)];
                let _e3029 = next[(0u + 24u)];
                let _e3035 = next[(0u + 25u)];
                let _e3041 = next[(0u + 26u)];
                let _e3047 = next[(0u + 27u)];
                let _e3053 = next[(0u + 28u)];
                let _e3059 = next[(0u + 29u)];
                collided_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e2897);
                collided_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e2903);
                collided_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e2909);
                collided_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e2915);
                collided_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e2921);
                collided_u002e_sroa_u002e_13_u002e_1_ = _e1433;
                collided_u002e_sroa_u002e_16_u002e_1_ = bitcast<f32>(_e2927);
                collided_u002e_sroa_u002e_17_u002e_1_ = bitcast<f32>(_e2933);
                collided_u002e_sroa_u002e_18_u002e_1_ = bitcast<f32>(_e2939);
                collided_u002e_sroa_u002e_21_u002e_1_ = bitcast<f32>(_e2945);
                collided_u002e_sroa_u002e_22_u002e_1_ = bitcast<f32>(_e2951);
                collided_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e2957);
                collided_u002e_sroa_u002e_27_u002e_1_ = bitcast<f32>(_e2963);
                collided_u002e_sroa_u002e_31_u002e_1_ = bitcast<f32>(_e2969);
                collided_u002e_sroa_u002e_34_u002e_1_ = bitcast<f32>(_e2975);
                collided_u002e_sroa_u002e_37_u002e_1_ = bitcast<f32>(_e2981);
                collided_u002e_sroa_u002e_40_u002e_1_ = bitcast<f32>(_e2987);
                collided_u002e_sroa_u002e_43_u002e_1_ = bitcast<f32>(_e2993);
                collided_u002e_sroa_u002e_46_u002e_1_ = bitcast<f32>(_e2999);
                collided_u002e_sroa_u002e_49_u002e_1_ = bitcast<f32>(_e3005);
                collided_u002e_sroa_u002e_52_u002e_1_ = bitcast<f32>(_e3011);
                collided_u002e_sroa_u002e_55_u002e_1_ = bitcast<f32>(_e3017);
                collided_u002e_sroa_u002e_58_u002e_1_ = bitcast<f32>(_e3023);
                _0_ = bitcast<f32>(_e3029);
                collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e3035);
                collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e3041);
                collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e3047);
                collided_u002e_sroa_u002e_73_u002e_1_ = bitcast<f32>(_e3053);
                collided_u002e_sroa_u002e_76_u002e_1_ = bitcast<f32>(_e3059);
            }
        } else {
            let _e3094 = next[(0u + 1u)];
            let _e3100 = next[(0u + 2u)];
            let _e3106 = next[(0u + 3u)];
            let _e3112 = next[(0u + 4u)];
            let _e3118 = next[(0u + 5u)];
            let _e3124 = next[(0u + 7u)];
            let _e3130 = next[(0u + 8u)];
            let _e3136 = next[(0u + 9u)];
            let _e3142 = next[(0u + 10u)];
            let _e3148 = next[(0u + 11u)];
            let _e3154 = next[(0u + 12u)];
            let _e3160 = next[(0u + 13u)];
            let _e3166 = next[(0u + 14u)];
            let _e3172 = next[(0u + 15u)];
            let _e3178 = next[(0u + 16u)];
            let _e3184 = next[(0u + 17u)];
            let _e3190 = next[(0u + 18u)];
            let _e3196 = next[(0u + 19u)];
            let _e3202 = next[(0u + 20u)];
            let _e3208 = next[(0u + 21u)];
            let _e3214 = next[(0u + 22u)];
            let _e3220 = next[(0u + 23u)];
            let _e3226 = next[(0u + 24u)];
            let _e3232 = next[(0u + 25u)];
            let _e3238 = next[(0u + 26u)];
            let _e3244 = next[(0u + 27u)];
            let _e3250 = next[(0u + 28u)];
            let _e3256 = next[(0u + 29u)];
            collided_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e3094);
            collided_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e3100);
            collided_u002e_sroa_u002e_10_u002e_1_ = bitcast<f32>(_e3106);
            collided_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e3112);
            collided_u002e_sroa_u002e_12_u002e_1_ = bitcast<f32>(_e3118);
            collided_u002e_sroa_u002e_13_u002e_1_ = _e1433;
            collided_u002e_sroa_u002e_16_u002e_1_ = bitcast<f32>(_e3124);
            collided_u002e_sroa_u002e_17_u002e_1_ = bitcast<f32>(_e3130);
            collided_u002e_sroa_u002e_18_u002e_1_ = bitcast<f32>(_e3136);
            collided_u002e_sroa_u002e_21_u002e_1_ = bitcast<f32>(_e3142);
            collided_u002e_sroa_u002e_22_u002e_1_ = bitcast<f32>(_e3148);
            collided_u002e_sroa_u002e_23_u002e_1_ = bitcast<f32>(_e3154);
            collided_u002e_sroa_u002e_27_u002e_1_ = bitcast<f32>(_e3160);
            collided_u002e_sroa_u002e_31_u002e_1_ = bitcast<f32>(_e3166);
            collided_u002e_sroa_u002e_34_u002e_1_ = bitcast<f32>(_e3172);
            collided_u002e_sroa_u002e_37_u002e_1_ = bitcast<f32>(_e3178);
            collided_u002e_sroa_u002e_40_u002e_1_ = bitcast<f32>(_e3184);
            collided_u002e_sroa_u002e_43_u002e_1_ = bitcast<f32>(_e3190);
            collided_u002e_sroa_u002e_46_u002e_1_ = bitcast<f32>(_e3196);
            collided_u002e_sroa_u002e_49_u002e_1_ = bitcast<f32>(_e3202);
            collided_u002e_sroa_u002e_52_u002e_1_ = bitcast<f32>(_e3208);
            collided_u002e_sroa_u002e_55_u002e_1_ = bitcast<f32>(_e3214);
            collided_u002e_sroa_u002e_58_u002e_1_ = bitcast<f32>(_e3220);
            _0_ = bitcast<f32>(_e3226);
            collided_u002e_sroa_u002e_64_u002e_1_ = bitcast<f32>(_e3232);
            collided_u002e_sroa_u002e_67_u002e_1_ = bitcast<f32>(_e3238);
            collided_u002e_sroa_u002e_70_u002e_1_ = bitcast<f32>(_e3244);
            collided_u002e_sroa_u002e_73_u002e_1_ = bitcast<f32>(_e3250);
            collided_u002e_sroa_u002e_76_u002e_1_ = bitcast<f32>(_e3256);
        }
    }
    let _e3288 = collided_u002e_sroa_u002e_8_u002e_1_;
    let _e3290 = collided_u002e_sroa_u002e_9_u002e_1_;
    let _e3292 = collided_u002e_sroa_u002e_10_u002e_1_;
    let _e3294 = collided_u002e_sroa_u002e_11_u002e_1_;
    let _e3296 = collided_u002e_sroa_u002e_12_u002e_1_;
    let _e3298 = collided_u002e_sroa_u002e_13_u002e_1_;
    let _e3300 = collided_u002e_sroa_u002e_16_u002e_1_;
    let _e3302 = collided_u002e_sroa_u002e_17_u002e_1_;
    let _e3304 = collided_u002e_sroa_u002e_18_u002e_1_;
    let _e3306 = collided_u002e_sroa_u002e_21_u002e_1_;
    let _e3308 = collided_u002e_sroa_u002e_22_u002e_1_;
    let _e3310 = collided_u002e_sroa_u002e_23_u002e_1_;
    let _e3312 = collided_u002e_sroa_u002e_27_u002e_1_;
    let _e3314 = collided_u002e_sroa_u002e_31_u002e_1_;
    let _e3316 = collided_u002e_sroa_u002e_34_u002e_1_;
    let _e3318 = collided_u002e_sroa_u002e_37_u002e_1_;
    let _e3320 = collided_u002e_sroa_u002e_40_u002e_1_;
    let _e3322 = collided_u002e_sroa_u002e_43_u002e_1_;
    let _e3324 = collided_u002e_sroa_u002e_46_u002e_1_;
    let _e3326 = collided_u002e_sroa_u002e_49_u002e_1_;
    let _e3328 = collided_u002e_sroa_u002e_52_u002e_1_;
    let _e3330 = collided_u002e_sroa_u002e_55_u002e_1_;
    let _e3332 = collided_u002e_sroa_u002e_58_u002e_1_;
    let _e3334 = _0_;
    let _e3336 = collided_u002e_sroa_u002e_64_u002e_1_;
    let _e3338 = collided_u002e_sroa_u002e_67_u002e_1_;
    let _e3340 = collided_u002e_sroa_u002e_70_u002e_1_;
    let _e3342 = collided_u002e_sroa_u002e_73_u002e_1_;
    let _e3344 = collided_u002e_sroa_u002e_76_u002e_1_;
    let _e3347 = next[0u];
    if (_e3310 < _e3312) {
        let _e3357 = uniform_struct_0_0_.f1_.y;
        let _e3370 = atomicAdd((&atomic_storage_0_3_[u32(_e3357)]), 1u);
        if (_e3370 < _e175) {
            let _e3373 = (_e3370 * 30u);
            storage_0_2_[_e3373] = _e3298;
            storage_0_2_[(_e3373 | 1u)] = _e3300;
            storage_0_2_[(_e3373 + 2u)] = _e3302;
            storage_0_2_[(_e3373 + 3u)] = _e3304;
            storage_0_2_[(_e3373 + 4u)] = _e3306;
            storage_0_2_[(_e3373 + 5u)] = _e3308;
            storage_0_2_[(_e3373 + 6u)] = _e3310;
            storage_0_2_[(_e3373 + 7u)] = _e3312;
            storage_0_2_[(_e3373 + 8u)] = _e3314;
            storage_0_2_[(_e3373 + 9u)] = _e3316;
            storage_0_2_[(_e3373 + 10u)] = _e3318;
            storage_0_2_[(_e3373 + 11u)] = _e3320;
            storage_0_2_[(_e3373 + 12u)] = _e3322;
            storage_0_2_[(_e3373 + 13u)] = _e3324;
            storage_0_2_[(_e3373 + 14u)] = _e3326;
            storage_0_2_[(_e3373 + 15u)] = _e3328;
            storage_0_2_[(_e3373 + 16u)] = _e3330;
            storage_0_2_[(_e3373 + 17u)] = _e3332;
            storage_0_2_[(_e3373 + 18u)] = _e3334;
            storage_0_2_[(_e3373 + 19u)] = _e3336;
            storage_0_2_[(_e3373 + 20u)] = _e3338;
            storage_0_2_[(_e3373 + 21u)] = _e3340;
            storage_0_2_[(_e3373 + 22u)] = _e3342;
            storage_0_2_[(_e3373 + 23u)] = _e3344;
            storage_0_2_[(_e3373 + 24u)] = bitcast<f32>(_e3347);
            storage_0_2_[(_e3373 + 25u)] = _e3288;
            storage_0_2_[(_e3373 + 26u)] = _e3290;
            storage_0_2_[(_e3373 + 27u)] = _e3292;
            storage_0_2_[(_e3373 + 28u)] = _e3294;
            storage_0_2_[(_e3373 + 29u)] = _e3296;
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
        _0_u002e_sroa_u002e_0_u002e_0_10 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_10 = 1f;
    }
    let _e254 = _0_u002e_sroa_u002e_0_u002e_0_10;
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
        _0_u002e_sroa_u002e_0_u002e_0_6 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_6 = 1f;
    }
    let _e399 = _0_u002e_sroa_u002e_0_u002e_0_6;
    let _e400 = mix(_e56, _e76, _e399);
    if _e245 {
        _0_u002e_sroa_u002e_0_u002e_0_7 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_7 = 1f;
    }
    let _e409 = _0_u002e_sroa_u002e_0_u002e_0_7;
    let _e410 = mix(_e61, _e81, _e409);
    if _e245 {
        _0_u002e_sroa_u002e_0_u002e_0_8 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_8 = 1f;
    }
    let _e419 = _0_u002e_sroa_u002e_0_u002e_0_8;
    let _e420 = mix(_e66, _e86, _e419);
    if _e245 {
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_9 = 1f;
        let _e424 = _0_u002e_sroa_u002e_0_u002e_0_9;
        vertex_out.o1_ = vec4<f32>(_e400, _e410, _e420, mix(_e71, _e91, _e424));
        vertex_out.o2_ = vec4<f32>(-(_e101), _e106, _e160, _e165);
        let _e434 = vertex_out;
        return _e434;
    }
    _0_u002e_sroa_u002e_0_u002e_0_9 = clamp((_e36 / _e41), 0f, 1f);
    let _e441 = _0_u002e_sroa_u002e_0_u002e_0_9;
    vertex_out.o1_ = vec4<f32>(_e400, _e410, _e420, mix(_e71, _e91, _e441));
    vertex_out.o2_ = vec4<f32>(-(_e101), _e106, _e160, _e165);
    let _e451 = vertex_out;
    return _e451;
}

@vertex
fn vs_main_mesh(@builtin(instance_index) instance_index_1: u32, @location(0) in0_: vec3<f32>, @location(2) in2_1: vec2<f32>) -> VertexOut {
    var _0_u002e_sroa_u002e_0_u002e_0_11: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_12: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_13: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_14: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_15: f32;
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
        _0_u002e_sroa_u002e_0_u002e_0_15 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_15 = 1f;
    }
    let _e241 = _0_u002e_sroa_u002e_0_u002e_0_15;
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
        _0_u002e_sroa_u002e_0_u002e_0_11 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_11 = 1f;
    }
    let _e404 = _0_u002e_sroa_u002e_0_u002e_0_11;
    let _e405 = mix(_e57, _e77, _e404);
    if _e232 {
        _0_u002e_sroa_u002e_0_u002e_0_12 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_12 = 1f;
    }
    let _e414 = _0_u002e_sroa_u002e_0_u002e_0_12;
    let _e415 = mix(_e62, _e82, _e414);
    if _e232 {
        _0_u002e_sroa_u002e_0_u002e_0_13 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_13 = 1f;
    }
    let _e424 = _0_u002e_sroa_u002e_0_u002e_0_13;
    let _e425 = mix(_e67, _e87, _e424);
    if _e232 {
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_14 = 1f;
        let _e429 = _0_u002e_sroa_u002e_0_u002e_0_14;
        vertex_out_1.o1_ = vec4<f32>(_e405, _e415, _e425, mix(_e72, _e92, _e429));
        vertex_out_1.o2_ = vec4<f32>(-(_e102), _e107, 0f, 0f);
        let _e441 = vertex_out_1;
        return _e441;
    }
    _0_u002e_sroa_u002e_0_u002e_0_14 = clamp((_e37 / _e42), 0f, 1f);
    let _e448 = _0_u002e_sroa_u002e_0_u002e_0_14;
    vertex_out_1.o1_ = vec4<f32>(_e405, _e415, _e425, mix(_e72, _e92, _e448));
    vertex_out_1.o2_ = vec4<f32>(-(_e102), _e107, 0f, 0f);
    let _e460 = vertex_out_1;
    return _e460;
}
