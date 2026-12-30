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
    f40_: vec4<f32>,
    f41_: vec4<f32>,
    f42_: vec4<f32>,
    f43_: vec4<f32>,
    f44_: vec4<f32>,
    f45_: vec4<f32>,
    f46_: vec4<f32>,
    f47_: vec4<f32>,
    f48_: vec4<f32>,
    f49_: vec4<f32>,
    f50_: vec4<f32>,
    f51_: vec4<f32>,
    f52_: vec4<f32>,
    f53_: vec4<f32>,
    f54_: vec4<f32>,
    f55_: vec4<f32>,
    f56_: vec4<f32>,
    f57_: vec4<f32>,
    f58_: vec4<f32>,
    f59_: vec4<f32>,
    f60_: vec4<f32>,
    f61_: vec4<f32>,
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
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(6)
var tex_0_6_: texture_depth_multisampled_2d;
@group(0) @binding(10)
var<storage> storage_0_10_: array<f32>;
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
    var window_u002e_sroa_u002e_0_u002e_059_: u32;

    let _e9 = uniform_struct_0_0_.f1_.y;
    let _e22 = atomicAdd((&atomic_storage_0_3_[u32(_e9)]), 0u);
    let _e26 = uniform_struct_0_0_.f1_.x;
    let _e39 = u32(_e26);
    let _e47 = uniform_struct_0_0_.f27_.y;
    let _e60 = select(_e39, min((_e22 + bitcast<u32>(_e47)), _e39), (_e22 < _e39));
    let _e68 = uniform_struct_0_0_.f1_.y;
    let _e81 = atomicAdd((&atomic_storage_0_3_[u32(_e68)]), (_e60 - _e22));
    let _e89 = uniform_struct_0_0_.f7_.y;
    let _e102 = uniform_struct_0_0_.f30_.x;
    let _e119 = min(max(bitcast<u32>(_e102), 1u), 16u);
    let _e120 = (_e60 / _e119);
    let _e128 = (_e120 + select(0u, 1u, ((_e60 - (_e120 * _e119)) != 0u)));
    window_u002e_sroa_u002e_0_u002e_059_ = 0u;
    loop {
        let _e132 = window_u002e_sroa_u002e_0_u002e_059_;
        let _e133 = (_e132 * _e128);
        let _e138 = select(0u, min((_e60 - _e133), _e128), (_e133 < _e60));
        let _e140 = (_e132 * 13u);
        storage_0_4_[_e140] = 4u;
        storage_0_4_[(_e140 + 1u)] = _e138;
        storage_0_4_[(_e140 + 2u)] = 0u;
        storage_0_4_[(_e140 + 3u)] = _e133;
        storage_0_4_[(_e140 + 4u)] = 16u;
        storage_0_4_[(_e140 + 5u)] = _e138;
        storage_0_4_[(_e140 + 6u)] = 0u;
        storage_0_4_[(_e140 + 7u)] = _e133;
        storage_0_4_[(_e140 + 8u)] = bitcast<u32>(_e89);
        storage_0_4_[(_e140 + 9u)] = _e138;
        storage_0_4_[(_e140 + 10u)] = 0u;
        storage_0_4_[(_e140 + 11u)] = 0u;
        storage_0_4_[(_e140 + 12u)] = _e133;
        let _e198 = (_e132 + 1u);
        if (_e198 == _e119) {
            break;
        } else {
            window_u002e_sroa_u002e_0_u002e_059_ = _e198;
            continue;
        }
    }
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
    let _e54 = atomicAdd((&atomic_storage_0_3_[4u]), 0u);
    let _e60 = atomicAdd((&atomic_storage_0_3_[4u]), (0u - _e54));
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
    let _e44 = (_e41 * 92u);
    storage_0_2_[(_e44 + 19u)] = 1e30f;
    storage_0_2_[(_e44 + 18u)] = 4294967300.0f;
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
    var _2_: array<u32, 5>;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_48_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_amplitude_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_corner_u002e_sroa_u002e_0_u002e_0_: u32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_corner_u002e_sroa_u002e_0_u002e_0_1: u32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_corner_u002e_sroa_u002e_0_u002e_0_2: u32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_x_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_z_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_cursor_u002e_sink: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_x_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_y_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_z_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_5_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_5_1: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_6_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_6_1: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwy_u002e_sroa_u002e_0_u002e_2_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwy_u002e_sroa_u002e_0_u002e_2_1: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwz_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_10_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_frequency_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_index_u002e_sroa_u002e_0_u002e_0_: u32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_x_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_z_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sx_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sx_u002e_sroa_u002e_0_u002e_1_1: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sx_u002e_sroa_u002e_0_u002e_1_2: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sy_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sy_u002e_sroa_u002e_0_u002e_1_1: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sy_u002e_sroa_u002e_0_u002e_1_2: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_value_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_value_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_value_u002e_sroa_u002e_0_u002e_0_2: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_weight_sum_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_5_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_5_1: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_5_2: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_1: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_2: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_5_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_5_1: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_5_2: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_1: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_2: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_1: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_2: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_055_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_056_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_057_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_index_u002e_sroa_u002e_0_u002e_060_: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_local1_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_local_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_058_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_059_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_time_u002e_sroa_u002e_0_u002e_061_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_: array<u32, 32>;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_10_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_14_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_16_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_18_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_20_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_26_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_: array<u32, 7>;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_28_u002e_0_: u32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_: array<u32, 25>;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_0_: u32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_31_u002e_0_: u32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_32_u002e_0_: u32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_5_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_6_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_: f32;
    var body_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_0_: f32;
    var body_u002e_sroa_u002e_5_u002e_0_: bool;
    var bounced: array<u32, 92>;
    var collided: array<u32, 92>;
    var contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_: f32;
    var contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_: f32;
    var contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_: f32;
    var contact_u002e_sroa_u002e_20_u002e_4_: f32;
    var hit_u002e_sroa_u002e_0_u002e_0_: f32;
    var hit_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: bool;
    var hit_u002e_sroa_u002e_0_u002e_1_: f32;
    var index_u002e_sroa_u002e_0_u002e_0_: u32;
    var lifetime_u002e_sroa_u002e_0_u002e_0_: f32;
    var lifetime_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var lifetime_u002e_sroa_u002e_0_u002e_1_: f32;
    var low_raw_u002e_sroa_u002e_0_u002e_1_: f32;
    var low_raw_u002e_sroa_u002e_0_u002e_1_1: f32;
    var low_u002e_sroa_u002e_0_u002e_2_: u32;
    var low_u002e_sroa_u002e_0_u002e_2_1: u32;
    var next: array<u32, 92>;
    var normal_local_u002e_sroa_u002e_0_u002e_0_: f32;
    var normal_local_u002e_sroa_u002e_11_u002e_0_: f32;
    var normal_local_u002e_sroa_u002e_7_u002e_0_: f32;
    var normal_u002e_sroa_u002e_0_u002e_0_: f32;
    var normal_u002e_sroa_u002e_12_u002e_0_: f32;
    var normal_u002e_sroa_u002e_9_u002e_0_: f32;
    var out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_20_: f32;
    var out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_21_: f32;
    var out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_22_: f32;
    var out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_39_: f32;
    var out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_40_: f32;
    var out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_41_: f32;
    var out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_59_: f32;
    var out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_60_: f32;
    var out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_61_: f32;
    var out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_63_: f32;
    var out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_64_: f32;
    var out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_65_: f32;
    var out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_66_: f32;
    var out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_67_: f32;
    var out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_68_: f32;
    var out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_69_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_0_u002e_0_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_hit_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_lifetime_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_position_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_position_u002e_sroa_u002e_10_u002e_1_: f32;
    var out_u002e_position_u002e_sroa_u002e_8_u002e_1_: f32;
    var out_u002e_velocity_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_velocity_u002e_sroa_u002e_10_u002e_1_: f32;
    var out_u002e_velocity_u002e_sroa_u002e_7_u002e_1_: f32;
    var position_u002e_sroa_u002e_0_: f32;
    var position_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var position_u002e_sroa_u002e_0_u002e_1_: f32;
    var position_u002e_sroa_u002e_10_: f32;
    var position_u002e_sroa_u002e_10_u002e_0_u002e_lcssa: f32;
    var position_u002e_sroa_u002e_10_u002e_1_: f32;
    var position_u002e_sroa_u002e_8_: f32;
    var position_u002e_sroa_u002e_8_u002e_0_u002e_lcssa: f32;
    var position_u002e_sroa_u002e_8_u002e_1_: f32;
    var previous: array<u32, 92>;
    var recovered_u002e_sroa_u002e_0_u002e_1_: f32;
    var recovered_u002e_sroa_u002e_11_u002e_1_: f32;
    var recovered_u002e_sroa_u002e_9_u002e_1_: f32;
    var step_: array<u32, 23>;
    var surface_u002e_sroa_u002e_0_u002e_0_: f32;
    var trail: array<u32, 32>;
    var trail_count_u002e_sroa_u002e_0_u002e_0_: u32;
    var trail_head_u002e_sroa_u002e_0_u002e_0_: u32;
    var velocity_u002e_sroa_u002e_0_: f32;
    var velocity_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var velocity_u002e_sroa_u002e_0_u002e_1_: f32;
    var velocity_u002e_sroa_u002e_10_: f32;
    var velocity_u002e_sroa_u002e_10_u002e_0_u002e_lcssa: f32;
    var velocity_u002e_sroa_u002e_10_u002e_1_: f32;
    var velocity_u002e_sroa_u002e_7_: f32;
    var velocity_u002e_sroa_u002e_7_u002e_0_u002e_lcssa: f32;
    var velocity_u002e_sroa_u002e_7_u002e_1_: f32;
    var word_u002e_sroa_u002e_0_u002e_0_: u32;
    var word_u002e_sroa_u002e_0_u002e_0_1: u32;

    let _e15 = uniform_struct_0_0_.f0_.x;
    let _e31 = uniform_struct_0_0_.f4_.x;
    let _e35 = uniform_struct_0_0_.f4_.y;
    let _e39 = uniform_struct_0_0_.f4_.z;
    let _e47 = uniform_struct_0_0_.f5_.x;
    let _e51 = uniform_struct_0_0_.f5_.y;
    let _e55 = uniform_struct_0_0_.f5_.z;
    let _e63 = uniform_struct_0_0_.f2_.x;
    let _e79 = uniform_struct_0_0_.f24_.x;
    let _e83 = uniform_struct_0_0_.f24_.y;
    let _e87 = uniform_struct_0_0_.f24_.z;
    let _e91 = uniform_struct_0_0_.f24_.w;
    let _e95 = uniform_struct_0_0_.f25_.x;
    let _e99 = uniform_struct_0_0_.f25_.y;
    let _e103 = uniform_struct_0_0_.f25_.z;
    let _e107 = uniform_struct_0_0_.f25_.w;
    let _e111 = uniform_struct_0_0_.f23_.x;
    let _e115 = uniform_struct_0_0_.f23_.y;
    let _e119 = uniform_struct_0_0_.f23_.z;
    let _e127 = uniform_struct_0_0_.f43_.x;
    let _e131 = uniform_struct_0_0_.f43_.y;
    let _e142 = min(u32(_e131), u32(_e127));
    let _e144 = min(_e142, 64u);
    let _e148 = uniform_struct_0_0_.f19_.x;
    let _e152 = uniform_struct_0_0_.f19_.y;
    let _e156 = uniform_struct_0_0_.f19_.z;
    let _e160 = uniform_struct_0_0_.f19_.w;
    let _e164 = uniform_struct_0_0_.f20_.x;
    let _e168 = uniform_struct_0_0_.f20_.y;
    let _e184 = uniform_struct_0_0_.f1_.y;
    let _e202 = atomicAdd((&atomic_storage_0_3_[select(0u, 1u, (u32(_e184) == 0u))]), 0u);
    let _e206 = uniform_struct_0_0_.f1_.x;
    let _e219 = u32(_e206);
    let _e220 = min(_e202, _e219);
    if (global_invocation_id_3.x < _e220) {
    } else {
        return;
    }
    trail[0u] = 0u;
    trail[(0u + 1u)] = 0u;
    trail[(0u + 2u)] = 0u;
    trail[(0u + 3u)] = 0u;
    trail[(0u + 4u)] = 0u;
    trail[(0u + 5u)] = 0u;
    trail[(0u + 6u)] = 0u;
    trail[(0u + 7u)] = 0u;
    trail[(0u + 8u)] = 0u;
    trail[(0u + 9u)] = 0u;
    trail[(0u + 10u)] = 0u;
    trail[(0u + 11u)] = 0u;
    trail[(0u + 12u)] = 0u;
    trail[(0u + 13u)] = 0u;
    trail[(0u + 14u)] = 0u;
    trail[(0u + 15u)] = 0u;
    trail[(0u + 16u)] = 0u;
    trail[(0u + 17u)] = 0u;
    trail[(0u + 18u)] = 0u;
    trail[(0u + 19u)] = 0u;
    trail[(0u + 20u)] = 0u;
    trail[(0u + 21u)] = 0u;
    trail[(0u + 22u)] = 0u;
    trail[(0u + 23u)] = 0u;
    trail[(0u + 24u)] = 0u;
    trail[(0u + 25u)] = 0u;
    trail[(0u + 26u)] = 0u;
    trail[(0u + 27u)] = 0u;
    trail[(0u + 28u)] = 0u;
    trail[(0u + 29u)] = 0u;
    trail[(0u + 30u)] = 0u;
    trail[(0u + 31u)] = 0u;
    let _e350 = (global_invocation_id_3.x * 92u);
    word_u002e_sroa_u002e_0_u002e_0_ = 0u;
    loop {
        let _e356 = word_u002e_sroa_u002e_0_u002e_0_;
        let _e360 = storage_0_1_[((_e350 + 60u) + _e356)];
        trail[(0u + _e356)] = bitcast<u32>(_e360);
        let _e366 = (_e356 + 1u);
        if (_e366 == 32u) {
            break;
        } else {
            word_u002e_sroa_u002e_0_u002e_0_ = _e366;
            continue;
        }
    }
    let _e372 = storage_0_1_[_e350];
    let _e377 = storage_0_1_[(_e350 | 1u)];
    let _e382 = storage_0_1_[(_e350 | 2u)];
    let _e387 = storage_0_1_[(_e350 | 3u)];
    let _e392 = storage_0_1_[(_e350 + 4u)];
    let _e397 = storage_0_1_[(_e350 + 5u)];
    let _e402 = storage_0_1_[(_e350 + 6u)];
    let _e407 = storage_0_1_[(_e350 + 7u)];
    let _e412 = storage_0_1_[(_e350 + 8u)];
    let _e417 = storage_0_1_[(_e350 + 9u)];
    let _e422 = storage_0_1_[(_e350 + 10u)];
    let _e427 = storage_0_1_[(_e350 + 11u)];
    let _e432 = storage_0_1_[(_e350 + 12u)];
    let _e437 = storage_0_1_[(_e350 + 13u)];
    let _e442 = storage_0_1_[(_e350 + 14u)];
    let _e447 = storage_0_1_[(_e350 + 15u)];
    let _e452 = storage_0_1_[(_e350 + 16u)];
    let _e457 = storage_0_1_[(_e350 + 17u)];
    let _e462 = storage_0_1_[(_e350 + 18u)];
    let _e467 = storage_0_1_[(_e350 + 19u)];
    let _e472 = storage_0_1_[(_e350 + 20u)];
    let _e477 = storage_0_1_[(_e350 + 21u)];
    let _e482 = storage_0_1_[(_e350 + 22u)];
    let _e487 = storage_0_1_[(_e350 + 23u)];
    let _e492 = storage_0_1_[(_e350 + 24u)];
    let _e497 = storage_0_1_[(_e350 + 25u)];
    let _e502 = storage_0_1_[(_e350 + 26u)];
    let _e507 = storage_0_1_[(_e350 + 27u)];
    let _e512 = storage_0_1_[(_e350 + 28u)];
    let _e517 = storage_0_1_[(_e350 + 29u)];
    let _e522 = storage_0_1_[(_e350 + 30u)];
    let _e528 = storage_0_1_[(_e350 + 31u)];
    let _e534 = storage_0_1_[(_e350 + 32u)];
    let _e539 = storage_0_1_[(_e350 + 33u)];
    let _e544 = storage_0_1_[(_e350 + 34u)];
    let _e549 = storage_0_1_[(_e350 + 35u)];
    let _e554 = storage_0_1_[(_e350 + 36u)];
    let _e559 = storage_0_1_[(_e350 + 37u)];
    let _e564 = storage_0_1_[(_e350 + 38u)];
    let _e569 = storage_0_1_[(_e350 + 39u)];
    let _e574 = storage_0_1_[(_e350 + 40u)];
    let _e579 = storage_0_1_[(_e350 + 41u)];
    let _e584 = storage_0_1_[(_e350 + 42u)];
    let _e589 = storage_0_1_[(_e350 + 43u)];
    let _e594 = storage_0_1_[(_e350 + 44u)];
    let _e599 = storage_0_1_[(_e350 + 45u)];
    let _e604 = storage_0_1_[(_e350 + 46u)];
    let _e609 = storage_0_1_[(_e350 + 47u)];
    let _e614 = storage_0_1_[(_e350 + 48u)];
    let _e619 = storage_0_1_[(_e350 + 49u)];
    let _e624 = storage_0_1_[(_e350 + 50u)];
    let _e629 = storage_0_1_[(_e350 + 51u)];
    let _e634 = storage_0_1_[(_e350 + 52u)];
    let _e639 = storage_0_1_[(_e350 + 53u)];
    let _e644 = storage_0_1_[(_e350 + 54u)];
    let _e649 = storage_0_1_[(_e350 + 55u)];
    let _e654 = storage_0_1_[(_e350 + 56u)];
    let _e659 = storage_0_1_[(_e350 + 57u)];
    let _e665 = storage_0_1_[(_e350 + 58u)];
    let _e671 = storage_0_1_[(_e350 + 59u)];
    previous[(0u + 32u)] = bitcast<u32>(_e372);
    previous[(0u + 33u)] = bitcast<u32>(_e377);
    previous[(0u + 34u)] = bitcast<u32>(_e382);
    previous[(0u + 35u)] = bitcast<u32>(_e387);
    previous[(0u + 36u)] = bitcast<u32>(_e392);
    previous[(0u + 37u)] = bitcast<u32>(_e397);
    previous[(0u + 38u)] = bitcast<u32>(_e402);
    previous[(0u + 39u)] = bitcast<u32>(_e407);
    previous[(0u + 40u)] = bitcast<u32>(_e412);
    previous[(0u + 41u)] = bitcast<u32>(_e417);
    previous[(0u + 42u)] = bitcast<u32>(_e422);
    previous[(0u + 43u)] = bitcast<u32>(_e427);
    previous[(0u + 44u)] = bitcast<u32>(_e432);
    previous[(0u + 45u)] = bitcast<u32>(_e437);
    previous[(0u + 46u)] = bitcast<u32>(_e442);
    previous[(0u + 47u)] = bitcast<u32>(_e447);
    previous[(0u + 48u)] = bitcast<u32>(_e452);
    previous[(0u + 49u)] = bitcast<u32>(_e457);
    previous[(0u + 50u)] = bitcast<u32>(_e462);
    previous[(0u + 51u)] = bitcast<u32>(_e467);
    previous[(0u + 52u)] = bitcast<u32>(_e472);
    previous[(0u + 53u)] = bitcast<u32>(_e477);
    previous[(0u + 54u)] = bitcast<u32>(_e482);
    previous[(0u + 55u)] = bitcast<u32>(_e487);
    previous[(0u + 56u)] = bitcast<u32>(_e492);
    previous[(0u + 57u)] = bitcast<u32>(_e497);
    previous[(0u + 58u)] = bitcast<u32>(_e502);
    previous[(0u + 59u)] = bitcast<u32>(_e507);
    previous[(0u + 60u)] = bitcast<u32>(_e512);
    previous[(0u + 61u)] = bitcast<u32>(_e517);
    previous[(0u + 62u)] = u32(_e522);
    previous[(0u + 63u)] = u32(_e528);
    previous[(0u + 64u)] = bitcast<u32>(_e539);
    previous[(0u + 65u)] = bitcast<u32>(_e544);
    previous[(0u + 66u)] = bitcast<u32>(_e549);
    previous[(0u + 67u)] = bitcast<u32>(_e554);
    previous[(0u + 68u)] = bitcast<u32>(_e559);
    previous[(0u + 69u)] = bitcast<u32>(_e564);
    previous[(0u + 70u)] = bitcast<u32>(_e569);
    previous[(0u + 71u)] = bitcast<u32>(_e574);
    previous[(0u + 72u)] = bitcast<u32>(_e579);
    previous[(0u + 73u)] = bitcast<u32>(_e584);
    previous[(0u + 74u)] = bitcast<u32>(_e589);
    previous[(0u + 75u)] = bitcast<u32>(_e594);
    previous[(0u + 76u)] = bitcast<u32>(_e599);
    previous[(0u + 77u)] = bitcast<u32>(_e604);
    previous[(0u + 78u)] = bitcast<u32>(_e609);
    previous[(0u + 79u)] = bitcast<u32>(_e614);
    previous[(0u + 80u)] = bitcast<u32>(_e619);
    previous[(0u + 81u)] = bitcast<u32>(_e624);
    previous[(0u + 82u)] = bitcast<u32>(_e629);
    previous[(0u + 83u)] = bitcast<u32>(_e634);
    previous[(0u + 84u)] = bitcast<u32>(_e639);
    previous[(0u + 85u)] = bitcast<u32>(_e644);
    previous[(0u + 86u)] = bitcast<u32>(_e649);
    previous[(0u + 87u)] = bitcast<u32>(_e654);
    previous[(0u + 88u)] = bitcast<u32>(_e534);
    previous[(0u + 89u)] = u32(_e659);
    previous[(0u + 90u)] = u32(_e665);
    previous[(0u + 91u)] = u32(_e671);
    let _e970 = trail[0u];
    previous[0u] = _e970;
    let _e977 = trail[(0u + 1u)];
    previous[(0u + 1u)] = _e977;
    let _e986 = trail[(0u + 2u)];
    previous[(0u + 2u)] = _e986;
    let _e995 = trail[(0u + 3u)];
    previous[(0u + 3u)] = _e995;
    let _e1004 = trail[(0u + 4u)];
    previous[(0u + 4u)] = _e1004;
    let _e1013 = trail[(0u + 5u)];
    previous[(0u + 5u)] = _e1013;
    let _e1022 = trail[(0u + 6u)];
    previous[(0u + 6u)] = _e1022;
    let _e1031 = trail[(0u + 7u)];
    previous[(0u + 7u)] = _e1031;
    let _e1040 = trail[(0u + 8u)];
    previous[(0u + 8u)] = _e1040;
    let _e1049 = trail[(0u + 9u)];
    previous[(0u + 9u)] = _e1049;
    let _e1058 = trail[(0u + 10u)];
    previous[(0u + 10u)] = _e1058;
    let _e1067 = trail[(0u + 11u)];
    previous[(0u + 11u)] = _e1067;
    let _e1076 = trail[(0u + 12u)];
    previous[(0u + 12u)] = _e1076;
    let _e1085 = trail[(0u + 13u)];
    previous[(0u + 13u)] = _e1085;
    let _e1094 = trail[(0u + 14u)];
    previous[(0u + 14u)] = _e1094;
    let _e1103 = trail[(0u + 15u)];
    previous[(0u + 15u)] = _e1103;
    let _e1112 = trail[(0u + 16u)];
    previous[(0u + 16u)] = _e1112;
    let _e1121 = trail[(0u + 17u)];
    previous[(0u + 17u)] = _e1121;
    let _e1130 = trail[(0u + 18u)];
    previous[(0u + 18u)] = _e1130;
    let _e1139 = trail[(0u + 19u)];
    previous[(0u + 19u)] = _e1139;
    let _e1148 = trail[(0u + 20u)];
    previous[(0u + 20u)] = _e1148;
    let _e1157 = trail[(0u + 21u)];
    previous[(0u + 21u)] = _e1157;
    let _e1166 = trail[(0u + 22u)];
    previous[(0u + 22u)] = _e1166;
    let _e1175 = trail[(0u + 23u)];
    previous[(0u + 23u)] = _e1175;
    let _e1184 = trail[(0u + 24u)];
    previous[(0u + 24u)] = _e1184;
    let _e1193 = trail[(0u + 25u)];
    previous[(0u + 25u)] = _e1193;
    let _e1202 = trail[(0u + 26u)];
    previous[(0u + 26u)] = _e1202;
    let _e1211 = trail[(0u + 27u)];
    previous[(0u + 27u)] = _e1211;
    let _e1220 = trail[(0u + 28u)];
    previous[(0u + 28u)] = _e1220;
    let _e1229 = trail[(0u + 29u)];
    previous[(0u + 29u)] = _e1229;
    let _e1238 = trail[(0u + 30u)];
    previous[(0u + 30u)] = _e1238;
    let _e1247 = trail[(0u + 31u)];
    previous[(0u + 31u)] = _e1247;
    step_[0u] = bitcast<u32>(_e15);
    step_[(0u + 1u)] = bitcast<u32>(_e31);
    step_[(0u + 2u)] = bitcast<u32>(_e35);
    step_[(0u + 3u)] = bitcast<u32>(_e39);
    step_[(0u + 4u)] = bitcast<u32>(_e47);
    step_[(0u + 5u)] = bitcast<u32>(_e51);
    step_[(0u + 6u)] = bitcast<u32>(_e55);
    step_[(0u + 7u)] = bitcast<u32>(_e63);
    step_[(0u + 8u)] = u32(_e79);
    step_[(0u + 9u)] = bitcast<u32>(_e83);
    step_[(0u + 10u)] = bitcast<u32>(_e87);
    step_[(0u + 11u)] = bitcast<u32>(_e91);
    step_[(0u + 12u)] = bitcast<u32>(_e95);
    step_[(0u + 13u)] = bitcast<u32>(_e99);
    step_[(0u + 14u)] = bitcast<u32>(_e103);
    step_[(0u + 15u)] = u32(_e99);
    step_[(0u + 16u)] = bitcast<u32>(_e107);
    step_[(0u + 17u)] = bitcast<u32>(_e148);
    step_[(0u + 18u)] = bitcast<u32>(_e152);
    step_[(0u + 19u)] = bitcast<u32>(_e156);
    step_[(0u + 20u)] = bitcast<u32>(_e160);
    step_[(0u + 21u)] = bitcast<u32>(_e164);
    step_[(0u + 22u)] = bitcast<u32>(_e168);
    let _e1369 = previous[(0u + 32u)];
    let _e1370 = bitcast<f32>(_e1369);
    let _e1375 = previous[(0u + 33u)];
    let _e1376 = bitcast<f32>(_e1375);
    let _e1381 = previous[(0u + 34u)];
    let _e1382 = bitcast<f32>(_e1381);
    let _e1387 = step_[(0u + 8u)];
    let _e1392 = step_[(0u + 9u)];
    let _e1393 = bitcast<f32>(_e1392);
    let _e1398 = step_[(0u + 10u)];
    let _e1399 = bitcast<f32>(_e1398);
    let _e1404 = step_[(0u + 11u)];
    let _e1405 = bitcast<f32>(_e1404);
    let _e1410 = step_[(0u + 12u)];
    let _e1411 = bitcast<f32>(_e1410);
    let _e1416 = step_[(0u + 13u)];
    let _e1417 = bitcast<f32>(_e1416);
    let _e1422 = step_[(0u + 14u)];
    let _e1423 = bitcast<f32>(_e1422);
    let _e1428 = step_[(0u + 16u)];
    let _e1434 = previous[(0u + 38u)];
    let _e1435 = bitcast<f32>(_e1434);
    switch _e1387 {
        case 1u: {
            let _e1436 = (_e1393 - _e1370);
            let _e1437 = (_e1399 - _e1376);
            let _e1438 = (_e1405 - _e1382);
            let _e1441 = dot(vec3<f32>(_e1436, _e1437, _e1438), vec3<f32>(_e1436, _e1437, _e1438));
            if !((_e1441 <= 0.00000001f)) {
                let _e1455 = ((_e1411 * (1f / ((_e1441 / (_e1417 * _e1417)) + 1f))) * (1f / sqrt(_e1441)));
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (_e1438 * _e1455);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (_e1437 * _e1455);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (_e1436 * _e1455);
            } else {
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        }
        case 2u: {
            let _e1472 = step_[(0u + 15u)];
            let _e1473 = (_e1370 - _e1393);
            let _e1474 = (_e1376 - _e1399);
            let _e1475 = (_e1382 - _e1405);
            let _e1481 = select(min(_e1472, 4u), 1u, (_e1472 == 0u));
            if (_e1481 == 0u) {
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_z_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_x_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_z_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_x_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
            } else {
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_frequency_u002e_sroa_u002e_0_u002e_0_ = _e1423;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_weight_sum_u002e_sroa_u002e_0_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_amplitude_u002e_sroa_u002e_0_u002e_0_ = 1f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_index_u002e_sroa_u002e_0_u002e_0_ = 0u;
                loop {
                    let _e1519 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_frequency_u002e_sroa_u002e_0_u002e_0_;
                    let _e1521 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_x_u002e_sroa_u002e_0_u002e_0_;
                    let _e1523 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_y_u002e_sroa_u002e_0_u002e_0_;
                    let _e1525 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_z_u002e_sroa_u002e_0_u002e_0_;
                    let _e1527 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_x_u002e_sroa_u002e_0_u002e_0_;
                    let _e1529 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_y_u002e_sroa_u002e_0_u002e_0_;
                    let _e1531 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_z_u002e_sroa_u002e_0_u002e_0_;
                    let _e1533 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_weight_sum_u002e_sroa_u002e_0_u002e_0_;
                    let _e1535 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_amplitude_u002e_sroa_u002e_0_u002e_0_;
                    let _e1537 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_index_u002e_sroa_u002e_0_u002e_0_;
                    let _e1538 = (_e1473 * _e1519);
                    let _e1539 = (_e1474 * _e1519);
                    let _e1541 = ((bitcast<f32>(_e1428) * _e1435) + (_e1475 * _e1519));
                    let _e1544 = bitcast<u32>(i32(floor(_e1538)));
                    let _e1547 = bitcast<u32>(i32(floor(_e1539)));
                    let _e1550 = bitcast<u32>(i32(floor(_e1541)));
                    let _e1553 = (_e1538 - f32(bitcast<i32>(_e1544)));
                    let _e1556 = (_e1539 - f32(bitcast<i32>(_e1547)));
                    let _e1559 = (_e1541 - f32(bitcast<i32>(_e1550)));
                    let _e1569 = ((_e1553 * (_e1553 * _e1553)) * ((_e1553 * ((_e1553 * 6f) + -15f)) + 10f));
                    let _e1579 = ((_e1556 * (_e1556 * _e1556)) * ((_e1556 * ((_e1556 * 6f) + -15f)) + 10f));
                    let _e1589 = ((_e1559 * (_e1559 * _e1559)) * ((_e1559 * ((_e1559 * 6f) + -15f)) + 10f));
                    let _e1591 = (1f - _e1556);
                    let _e1596 = (_e1591 * (_e1591 * (_e1556 * (_e1556 * 30f))));
                    let _e1598 = (1f - _e1559);
                    let _e1603 = (_e1598 * (_e1598 * (_e1559 * (_e1559 * 30f))));
                    let _e1607 = (1f - _e1569);
                    let _e1613 = (1f - _e1589);
                    let _e1614 = -(_e1603);
                    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_value_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_y_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_corner_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                    loop {
                        let _e1624 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_value_u002e_sroa_u002e_0_u002e_0_1;
                        let _e1626 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_y_u002e_sroa_u002e_0_u002e_0_1;
                        let _e1628 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_z_u002e_sroa_u002e_0_u002e_0_;
                        let _e1630 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_corner_u002e_sroa_u002e_0_u002e_0_1;
                        let _e1632 = (_e1630 & 1u);
                        let _e1636 = ((_e1630 >> 1u) & 1u);
                        let _e1638 = (_e1630 >> 2u);
                        let _e1642 = (_e1636 == 0u);
                        let _e1644 = (_e1638 == 0u);
                        let _e1645 = select(_e1596, -(_e1596), _e1642);
                        let _e1646 = select(_e1596, -(_e1596), _e1642);
                        if (_e1632 == 0u) {
                            let _e1647 = select(_e1579, (1f - _e1579), _e1642);
                            if _e1644 {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_5_2 = _e1647;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_5_2 = _e1607;
                                let _e1651 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_5_2;
                                let _e1653 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_5_2;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwz_u002e_sroa_u002e_0_u002e_0_ = _e1614;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwy_u002e_sroa_u002e_0_u002e_2_1 = _e1645;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_1 = _e1613;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_1 = _e1651;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_1 = _e1653;
                            } else {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwz_u002e_sroa_u002e_0_u002e_0_ = _e1603;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwy_u002e_sroa_u002e_0_u002e_2_1 = _e1646;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_1 = _e1589;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_1 = _e1647;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_1 = _e1607;
                            }
                        } else {
                            let _e1664 = select(_e1579, (1f - _e1579), _e1642);
                            if _e1644 {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_5_2 = _e1664;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_5_2 = _e1569;
                                let _e1668 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_5_2;
                                let _e1670 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_5_2;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwz_u002e_sroa_u002e_0_u002e_0_ = _e1614;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwy_u002e_sroa_u002e_0_u002e_2_1 = _e1645;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_1 = _e1613;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_1 = _e1668;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_1 = _e1670;
                            } else {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwz_u002e_sroa_u002e_0_u002e_0_ = _e1603;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwy_u002e_sroa_u002e_0_u002e_2_1 = _e1646;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_1 = _e1589;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_1 = _e1664;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_1 = _e1569;
                            }
                        }
                        let _e1682 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwz_u002e_sroa_u002e_0_u002e_0_;
                        let _e1684 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwy_u002e_sroa_u002e_0_u002e_2_1;
                        let _e1686 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_1;
                        let _e1688 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_1;
                        let _e1690 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_1;
                        let _e1703 = (((((_e1632 + _e1544) * 2654435761u) ^ ((_e1638 + _e1550) * 3266489917u)) ^ ((_e1636 + _e1547) * 2246822519u)) ^ 1779033703u);
                        let _e1708 = (((_e1703 >> 16u) ^ _e1703) * 2146121005u);
                        let _e1713 = (((_e1708 >> 15u) ^ _e1708) * 2221713035u);
                        let _e1716 = ((_e1713 >> 16u) ^ _e1713);
                        let _e1723 = select(0.70710677f, -0.70710677f, ((_e1716 & 1u) == 0u));
                        let _e1730 = select(0.70710677f, -0.70710677f, ((_e1716 & 2u) == 0u));
                        let _e1741 = ((_e1716 >> 3u) & 3u);
                        switch _e1741 {
                            case 0u: {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sy_u002e_sroa_u002e_0_u002e_1_ = _e1730;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sx_u002e_sroa_u002e_0_u002e_1_ = 0f;
                            }
                            case 1u: {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sy_u002e_sroa_u002e_0_u002e_1_ = 0f;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sx_u002e_sroa_u002e_0_u002e_1_ = _e1723;
                            }
                            default: {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sy_u002e_sroa_u002e_0_u002e_1_ = _e1730;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sx_u002e_sroa_u002e_0_u002e_1_ = _e1723;
                            }
                        }
                        let _e1751 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sy_u002e_sroa_u002e_0_u002e_1_;
                        let _e1753 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sx_u002e_sroa_u002e_0_u002e_1_;
                        let _e1757 = select(select(0.70710677f, -0.70710677f, ((_e1716 & 4u) == 0u)), 0f, (_e1741 > 1u));
                        let _e1768 = (((_e1559 - f32(_e1638)) * _e1757) + (((_e1556 - f32(_e1636)) * _e1751) + ((_e1553 - f32(_e1632)) * _e1753)));
                        let _e1769 = (_e1688 * _e1690);
                        let _e1770 = (_e1686 * _e1769);
                        let _e1772 = (_e1624 + (_e1770 * _e1768));
                        out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_20_ = _e1772;
                        let _e1779 = (_e1626 + ((_e1770 * _e1751) + ((_e1686 * (_e1684 * _e1690)) * _e1768)));
                        out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_21_ = _e1779;
                        let _e1785 = (_e1628 + ((_e1757 * _e1770) + ((_e1682 * _e1769) * _e1768)));
                        out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_22_ = _e1785;
                        let _e1788 = (_e1630 + 1u);
                        if (_e1788 == 8u) {
                            break;
                        } else {
                            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_value_u002e_sroa_u002e_0_u002e_0_1 = _e1772;
                            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_y_u002e_sroa_u002e_0_u002e_0_1 = _e1779;
                            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_z_u002e_sroa_u002e_0_u002e_0_ = _e1785;
                            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_corner_u002e_sroa_u002e_0_u002e_0_1 = _e1788;
                            continue;
                        }
                    }
                    let _e1810 = out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_22_;
                    let _e1812 = out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_21_;
                    let _e1814 = out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_20_;
                    let _e1817 = bitcast<u32>(i32(floor(_e1538)));
                    let _e1820 = bitcast<u32>(i32(floor(_e1539)));
                    let _e1823 = bitcast<u32>(i32(floor(_e1541)));
                    let _e1826 = (_e1538 - f32(bitcast<i32>(_e1817)));
                    let _e1829 = (_e1539 - f32(bitcast<i32>(_e1820)));
                    let _e1832 = (_e1541 - f32(bitcast<i32>(_e1823)));
                    let _e1842 = ((_e1826 * (_e1826 * _e1826)) * ((_e1826 * ((_e1826 * 6f) + -15f)) + 10f));
                    let _e1852 = ((_e1829 * (_e1829 * _e1829)) * ((_e1829 * ((_e1829 * 6f) + -15f)) + 10f));
                    let _e1862 = ((_e1832 * (_e1832 * _e1832)) * ((_e1832 * ((_e1832 * 6f) + -15f)) + 10f));
                    let _e1864 = (1f - _e1826);
                    let _e1869 = (_e1864 * (_e1864 * (_e1826 * (_e1826 * 30f))));
                    let _e1871 = (1f - _e1832);
                    let _e1876 = (_e1871 * (_e1871 * (_e1832 * (_e1832 * 30f))));
                    let _e1880 = (1f - _e1842);
                    let _e1884 = (1f - _e1862);
                    let _e1885 = -(_e1876);
                    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_value_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_x_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_z_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_corner_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                    loop {
                        let _e1897 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_value_u002e_sroa_u002e_0_u002e_0_2;
                        let _e1899 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_x_u002e_sroa_u002e_0_u002e_0_1;
                        let _e1901 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_z_u002e_sroa_u002e_0_u002e_0_1;
                        let _e1903 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_corner_u002e_sroa_u002e_0_u002e_0_2;
                        let _e1905 = (_e1903 & 1u);
                        let _e1909 = ((_e1903 >> 1u) & 1u);
                        let _e1911 = (_e1903 >> 2u);
                        let _e1915 = (_e1909 == 0u);
                        let _e1917 = (_e1911 == 0u);
                        if (_e1905 == 0u) {
                            let _e1918 = select(_e1852, (1f - _e1852), _e1915);
                            if _e1917 {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_5_1 = -(_e1869);
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_5_1 = _e1918;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_5_1 = _e1880;
                                let _e1923 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_5_1;
                                let _e1925 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_5_1;
                                let _e1927 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_5_1;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwz_u002e_sroa_u002e_0_u002e_0_1 = _e1885;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_6_1 = _e1923;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_2 = _e1884;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_2 = _e1925;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_2 = _e1927;
                            } else {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwz_u002e_sroa_u002e_0_u002e_0_1 = _e1876;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_6_1 = -(_e1869);
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_2 = _e1862;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_2 = _e1918;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_2 = _e1880;
                            }
                        } else {
                            let _e1938 = select(_e1852, (1f - _e1852), _e1915);
                            if _e1917 {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_5_1 = _e1869;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_5_1 = _e1938;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_5_1 = _e1842;
                                let _e1943 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_5_1;
                                let _e1945 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_5_1;
                                let _e1947 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_5_1;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwz_u002e_sroa_u002e_0_u002e_0_1 = _e1885;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_6_1 = _e1943;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_2 = _e1884;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_2 = _e1945;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_2 = _e1947;
                            } else {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwz_u002e_sroa_u002e_0_u002e_0_1 = _e1876;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_6_1 = _e1869;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_2 = _e1862;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_2 = _e1938;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_2 = _e1842;
                            }
                        }
                        let _e1959 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwz_u002e_sroa_u002e_0_u002e_0_1;
                        let _e1961 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_6_1;
                        let _e1963 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_2;
                        let _e1965 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_2;
                        let _e1967 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_2;
                        let _e1980 = (((((_e1905 + _e1817) * 2654435761u) ^ ((_e1911 + _e1823) * 3266489917u)) ^ ((_e1909 + _e1820) * 2246822519u)) ^ 1306332488u);
                        let _e1985 = (((_e1980 >> 16u) ^ _e1980) * 2146121005u);
                        let _e1990 = (((_e1985 >> 15u) ^ _e1985) * 2221713035u);
                        let _e1993 = ((_e1990 >> 16u) ^ _e1990);
                        let _e2000 = select(0.70710677f, -0.70710677f, ((_e1993 & 1u) == 0u));
                        let _e2007 = select(0.70710677f, -0.70710677f, ((_e1993 & 2u) == 0u));
                        let _e2018 = ((_e1993 >> 3u) & 3u);
                        switch _e2018 {
                            case 0u: {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sy_u002e_sroa_u002e_0_u002e_1_1 = _e2007;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sx_u002e_sroa_u002e_0_u002e_1_1 = 0f;
                            }
                            case 1u: {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sy_u002e_sroa_u002e_0_u002e_1_1 = 0f;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sx_u002e_sroa_u002e_0_u002e_1_1 = _e2000;
                            }
                            default: {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sy_u002e_sroa_u002e_0_u002e_1_1 = _e2007;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sx_u002e_sroa_u002e_0_u002e_1_1 = _e2000;
                            }
                        }
                        let _e2028 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sy_u002e_sroa_u002e_0_u002e_1_1;
                        let _e2030 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sx_u002e_sroa_u002e_0_u002e_1_1;
                        let _e2034 = select(select(0.70710677f, -0.70710677f, ((_e1993 & 4u) == 0u)), 0f, (_e2018 > 1u));
                        let _e2045 = (((_e1832 - f32(_e1911)) * _e2034) + (((_e1829 - f32(_e1909)) * _e2028) + ((_e1826 - f32(_e1905)) * _e2030)));
                        let _e2046 = (_e1965 * _e1967);
                        let _e2047 = (_e1963 * _e2046);
                        let _e2049 = (_e1897 + (_e2047 * _e2045));
                        out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_39_ = _e2049;
                        let _e2056 = (_e1899 + ((_e2047 * _e2030) + ((_e1963 * (_e1961 * _e1965)) * _e2045)));
                        out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_40_ = _e2056;
                        let _e2062 = (_e1901 + ((_e2034 * _e2047) + ((_e1959 * _e2046) * _e2045)));
                        out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_41_ = _e2062;
                        let _e2065 = (_e1903 + 1u);
                        if (_e2065 == 8u) {
                            break;
                        } else {
                            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_value_u002e_sroa_u002e_0_u002e_0_2 = _e2049;
                            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_x_u002e_sroa_u002e_0_u002e_0_1 = _e2056;
                            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_z_u002e_sroa_u002e_0_u002e_0_1 = _e2062;
                            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_corner_u002e_sroa_u002e_0_u002e_0_2 = _e2065;
                            continue;
                        }
                    }
                    let _e2073 = out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_41_;
                    let _e2075 = out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_40_;
                    let _e2077 = out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_39_;
                    let _e2080 = bitcast<u32>(i32(floor(_e1538)));
                    let _e2083 = bitcast<u32>(i32(floor(_e1539)));
                    let _e2086 = bitcast<u32>(i32(floor(_e1541)));
                    let _e2089 = (_e1538 - f32(bitcast<i32>(_e2080)));
                    let _e2092 = (_e1539 - f32(bitcast<i32>(_e2083)));
                    let _e2095 = (_e1541 - f32(bitcast<i32>(_e2086)));
                    let _e2105 = ((_e2089 * (_e2089 * _e2089)) * ((_e2089 * ((_e2089 * 6f) + -15f)) + 10f));
                    let _e2115 = ((_e2092 * (_e2092 * _e2092)) * ((_e2092 * ((_e2092 * 6f) + -15f)) + 10f));
                    let _e2125 = ((_e2095 * (_e2095 * _e2095)) * ((_e2095 * ((_e2095 * 6f) + -15f)) + 10f));
                    let _e2127 = (1f - _e2089);
                    let _e2132 = (_e2127 * (_e2127 * (_e2089 * (_e2089 * 30f))));
                    let _e2134 = (1f - _e2092);
                    let _e2139 = (_e2134 * (_e2134 * (_e2092 * (_e2092 * 30f))));
                    let _e2143 = (1f - _e2105);
                    let _e2146 = -(_e2139);
                    let _e2149 = (1f - _e2125);
                    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_value_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_corner_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    loop {
                        let _e2161 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_value_u002e_sroa_u002e_0_u002e_0_;
                        let _e2163 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_x_u002e_sroa_u002e_0_u002e_0_;
                        let _e2165 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_y_u002e_sroa_u002e_0_u002e_0_;
                        let _e2167 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_corner_u002e_sroa_u002e_0_u002e_0_;
                        let _e2169 = (_e2167 & 1u);
                        let _e2173 = ((_e2167 >> 1u) & 1u);
                        let _e2175 = (_e2167 >> 2u);
                        let _e2179 = (_e2173 == 0u);
                        let _e2181 = (_e2175 == 0u);
                        let _e2182 = select(_e2139, -(_e2139), _e2179);
                        if (_e2169 == 0u) {
                            let _e2183 = select(_e2115, (1f - _e2115), _e2179);
                            if _e2181 {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_5_ = -(_e2132);
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_5_ = _e2183;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_5_ = _e2143;
                                let _e2189 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_5_;
                                let _e2191 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_5_;
                                let _e2193 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_5_;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwy_u002e_sroa_u002e_0_u002e_2_ = _e2182;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_6_ = _e2189;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_ = _e2149;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_ = _e2191;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_ = _e2193;
                            } else {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwy_u002e_sroa_u002e_0_u002e_2_ = select(_e2139, _e2146, _e2179);
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_6_ = -(_e2132);
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_ = _e2125;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_ = _e2183;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_ = _e2143;
                            }
                        } else {
                            let _e2204 = select(_e2115, (1f - _e2115), _e2179);
                            if _e2181 {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_5_ = _e2132;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_5_ = _e2204;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_5_ = _e2105;
                                let _e2210 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_5_;
                                let _e2212 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_5_;
                                let _e2214 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_5_;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwy_u002e_sroa_u002e_0_u002e_2_ = _e2182;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_6_ = _e2210;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_ = _e2149;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_ = _e2212;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_ = _e2214;
                            } else {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwy_u002e_sroa_u002e_0_u002e_2_ = select(_e2139, _e2146, _e2179);
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_6_ = _e2132;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_ = _e2125;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_ = _e2204;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_ = _e2105;
                            }
                        }
                        let _e2226 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwy_u002e_sroa_u002e_0_u002e_2_;
                        let _e2228 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_dwx_u002e_sroa_u002e_0_u002e_6_;
                        let _e2230 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wz_u002e_sroa_u002e_0_u002e_6_;
                        let _e2232 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wy_u002e_sroa_u002e_0_u002e_6_;
                        let _e2234 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_wx_u002e_sroa_u002e_0_u002e_6_;
                        let _e2247 = (((((_e2169 + _e2080) * 2654435761u) ^ ((_e2175 + _e2086) * 3266489917u)) ^ ((_e2173 + _e2083) * 2246822519u)) ^ 631255097u);
                        let _e2252 = (((_e2247 >> 16u) ^ _e2247) * 2146121005u);
                        let _e2257 = (((_e2252 >> 15u) ^ _e2252) * 2221713035u);
                        let _e2260 = ((_e2257 >> 16u) ^ _e2257);
                        let _e2267 = select(0.70710677f, -0.70710677f, ((_e2260 & 1u) == 0u));
                        let _e2274 = select(0.70710677f, -0.70710677f, ((_e2260 & 2u) == 0u));
                        let _e2285 = ((_e2260 >> 3u) & 3u);
                        switch _e2285 {
                            case 0u: {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sy_u002e_sroa_u002e_0_u002e_1_2 = _e2274;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sx_u002e_sroa_u002e_0_u002e_1_2 = 0f;
                            }
                            case 1u: {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sy_u002e_sroa_u002e_0_u002e_1_2 = 0f;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sx_u002e_sroa_u002e_0_u002e_1_2 = _e2267;
                            }
                            default: {
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sy_u002e_sroa_u002e_0_u002e_1_2 = _e2274;
                                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sx_u002e_sroa_u002e_0_u002e_1_2 = _e2267;
                            }
                        }
                        let _e2295 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sy_u002e_sroa_u002e_0_u002e_1_2;
                        let _e2297 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_sx_u002e_sroa_u002e_0_u002e_1_2;
                        let _e2312 = (((_e2095 - f32(_e2175)) * select(select(0.70710677f, -0.70710677f, ((_e2260 & 4u) == 0u)), 0f, (_e2285 > 1u))) + (((_e2092 - f32(_e2173)) * _e2295) + ((_e2089 - f32(_e2169)) * _e2297)));
                        let _e2314 = (_e2230 * (_e2232 * _e2234));
                        let _e2316 = (_e2161 + (_e2314 * _e2312));
                        out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_59_ = _e2316;
                        let _e2323 = (_e2163 + ((_e2314 * _e2297) + ((_e2230 * (_e2228 * _e2232)) * _e2312)));
                        out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_60_ = _e2323;
                        let _e2330 = (_e2165 + ((_e2314 * _e2295) + ((_e2230 * (_e2226 * _e2234)) * _e2312)));
                        out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_61_ = _e2330;
                        let _e2333 = (_e2167 + 1u);
                        if (_e2333 == 8u) {
                            break;
                        } else {
                            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_value_u002e_sroa_u002e_0_u002e_0_ = _e2316;
                            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_x_u002e_sroa_u002e_0_u002e_0_ = _e2323;
                            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_der_y_u002e_sroa_u002e_0_u002e_0_ = _e2330;
                            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_corner_u002e_sroa_u002e_0_u002e_0_ = _e2333;
                            continue;
                        }
                    }
                    let _e2341 = out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_61_;
                    let _e2343 = out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_60_;
                    let _e2345 = out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_59_;
                    let _e2349 = (_e1535 / _e1519);
                    let _e2351 = (_e1521 + (_e2349 * _e1814));
                    out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_63_ = _e2351;
                    let _e2354 = (_e1523 + (_e2349 * _e2077));
                    out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_64_ = _e2354;
                    let _e2357 = (_e1525 + (_e2349 * _e2345));
                    out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_65_ = _e2357;
                    let _e2360 = (_e1527 + (_e1535 * (_e2341 - _e2073)));
                    out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_66_ = _e2360;
                    let _e2363 = (_e1529 + (_e1535 * (_e1810 - _e2343)));
                    out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_67_ = _e2363;
                    let _e2366 = (_e1531 + (_e1535 * (_e2075 - _e1812)));
                    out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_68_ = _e2366;
                    let _e2368 = (_e1535 + _e1533);
                    out_u002e_RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_69_ = _e2368;
                    let _e2375 = (_e1537 + 1u);
                    if (_e2375 == _e1481) {
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2368;
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_z_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2366;
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2363;
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_x_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2360;
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_z_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2357;
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2354;
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_x_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2351;
                        break;
                    } else {
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_frequency_u002e_sroa_u002e_0_u002e_0_ = (_e1519 * 2f);
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_x_u002e_sroa_u002e_0_u002e_0_ = _e2351;
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_y_u002e_sroa_u002e_0_u002e_0_ = _e2354;
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_z_u002e_sroa_u002e_0_u002e_0_ = _e2357;
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_x_u002e_sroa_u002e_0_u002e_0_ = _e2360;
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_y_u002e_sroa_u002e_0_u002e_0_ = _e2363;
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_z_u002e_sroa_u002e_0_u002e_0_ = _e2366;
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_weight_sum_u002e_sroa_u002e_0_u002e_0_ = _e2368;
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_amplitude_u002e_sroa_u002e_0_u002e_0_ = (_e1535 * 0.5f);
                        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_index_u002e_sroa_u002e_0_u002e_0_ = _e2375;
                        continue;
                    }
                }
            }
            let _e2409 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e2411 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_z_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e2413 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e2415 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_curl_x_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e2417 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_z_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e2419 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e2421 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_potential_x_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e2422 = (_e1423 * _e1423);
            let _e2432 = (((((_e1473 * _e1473) + (_e1474 * _e1474)) + (_e1475 * _e1475)) * _e2422) + 1f);
            let _e2436 = (((_e2422 * -2f) / (_e2432 * _e2432)) * 0.25f);
            let _e2452 = ((1f / _e2432) * 0.25f);
            let _e2453 = (_e1411 / _e2409);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (_e2453 * ((_e2452 * _e2411) + (_e2436 * ((_e1473 * _e2419) - (_e1474 * _e2421)))));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (_e2453 * ((_e2452 * _e2413) + (_e2436 * ((_e1475 * _e2421) - (_e1473 * _e2417)))));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (_e2453 * ((_e2452 * _e2415) + (_e2436 * ((_e1474 * _e2417) - (_e1475 * _e2419)))));
        }
        default: {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    }
    let _e2473 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_10_u002e_0_;
    let _e2475 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_7_u002e_0_;
    let _e2477 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_field_u002e_sroa_u002e_0_u002e_0_;
    let _e2482 = step_[(0u + 1u)];
    let _e2488 = step_[(0u + 2u)];
    let _e2494 = step_[(0u + 3u)];
    let _e2500 = step_[(0u + 4u)];
    let _e2506 = step_[(0u + 5u)];
    let _e2512 = step_[(0u + 6u)];
    let _e2524 = previous[(0u + 35u)];
    let _e2525 = bitcast<f32>(_e2524);
    let _e2530 = step_[(0u + 7u)];
    let _e2531 = bitcast<f32>(_e2530);
    let _e2534 = step_[0u];
    let _e2535 = bitcast<f32>(_e2534);
    let _e2539 = (_e2525 + (_e2535 * ((_e2477 + (bitcast<f32>(_e2482) + bitcast<f32>(_e2500))) - (_e2525 * _e2531))));
    let _e2544 = previous[(0u + 36u)];
    let _e2545 = bitcast<f32>(_e2544);
    let _e2549 = (_e2545 + (_e2535 * ((_e2475 + (bitcast<f32>(_e2488) + bitcast<f32>(_e2506))) - (_e2531 * _e2545))));
    let _e2554 = previous[(0u + 37u)];
    let _e2555 = bitcast<f32>(_e2554);
    let _e2559 = (_e2555 + (_e2535 * ((_e2473 + (bitcast<f32>(_e2494) + bitcast<f32>(_e2512))) - (_e2531 * _e2555))));
    let _e2563 = (_e1370 + (_e2535 * _e2539));
    let _e2564 = (_e1376 + (_e2535 * _e2549));
    let _e2565 = (_e1382 + (_e2535 * _e2559));
    let _e2566 = (_e1435 + _e2535);
    let _e2571 = previous[(0u + 39u)];
    let _e2577 = previous[(0u + 40u)];
    let _e2583 = previous[(0u + 41u)];
    let _e2589 = previous[(0u + 42u)];
    let _e2595 = previous[(0u + 43u)];
    let _e2601 = previous[(0u + 44u)];
    let _e2607 = previous[(0u + 45u)];
    let _e2613 = previous[(0u + 46u)];
    let _e2619 = previous[(0u + 47u)];
    let _e2625 = previous[(0u + 48u)];
    let _e2631 = previous[(0u + 49u)];
    let _e2637 = previous[(0u + 50u)];
    let _e2642 = step_[(0u + 17u)];
    let _e2648 = step_[(0u + 18u)];
    let _e2654 = step_[(0u + 19u)];
    let _e2660 = step_[(0u + 20u)];
    let _e2666 = step_[(0u + 21u)];
    let _e2672 = step_[(0u + 22u)];
    let _e2684 = previous[(0u + 52u)];
    let _e2690 = previous[(0u + 53u)];
    let _e2696 = previous[(0u + 54u)];
    let _e2702 = previous[(0u + 55u)];
    let _e2703 = bitcast<f32>(_e2702);
    let _e2713 = previous[(0u + 56u)];
    let _e2719 = previous[(0u + 57u)];
    let _e2720 = bitcast<f32>(_e2719);
    let _e2725 = previous[(0u + 58u)];
    let _e2726 = bitcast<f32>(_e2725);
    let _e2731 = previous[(0u + 59u)];
    let _e2732 = bitcast<f32>(_e2731);
    let _e2737 = previous[(0u + 60u)];
    let _e2743 = previous[(0u + 61u)];
    let _e2749 = previous[(0u + 62u)];
    if !((_e2726 <= 1f)) {
        let _e2754 = (_e2637 ^ 1603805692u);
        let _e2759 = (((_e2754 >> 16u) ^ _e2754) * 2146121005u);
        let _e2764 = (((_e2759 >> 15u) ^ _e2759) * 2221713035u);
        let _e2774 = ((f32(((_e2764 >> 24u) ^ (_e2764 >> 8u))) * 0.000000059604645f) + (_e2566 * _e2720));
        if (_e2732 == 1f) {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_cursor_u002e_sink = _e2774;
        } else {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_cursor_u002e_sink = (_e2726 * fract((_e2774 / _e2726)));
        }
        let _e2783 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_cursor_u002e_sink;
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_48_u002e_sroa_u002e_0_u002e_0_ = min(floor(_e2783), (_e2726 + -1f));
    } else {
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_48_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e2713);
    }
    let _e2791 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_295_u002e_48_u002e_sroa_u002e_0_u002e_0_;
    let _e2799 = previous[(0u + 63u)];
    let _e2801 = (0u + 64u);
    let _e2803 = (0u + 64u);
    let _e2806 = previous[_e2801];
    next[_e2803] = _e2806;
    let _e2813 = previous[(_e2801 + 1u)];
    next[(_e2803 + 1u)] = _e2813;
    let _e2822 = previous[(_e2801 + 2u)];
    next[(_e2803 + 2u)] = _e2822;
    let _e2831 = previous[(_e2801 + 3u)];
    next[(_e2803 + 3u)] = _e2831;
    let _e2840 = previous[(_e2801 + 4u)];
    next[(_e2803 + 4u)] = _e2840;
    let _e2849 = previous[(_e2801 + 5u)];
    next[(_e2803 + 5u)] = _e2849;
    let _e2858 = previous[(_e2801 + 6u)];
    next[(_e2803 + 6u)] = _e2858;
    let _e2867 = previous[(_e2801 + 7u)];
    next[(_e2803 + 7u)] = _e2867;
    let _e2876 = previous[(_e2801 + 8u)];
    next[(_e2803 + 8u)] = _e2876;
    let _e2885 = previous[(_e2801 + 9u)];
    next[(_e2803 + 9u)] = _e2885;
    let _e2894 = previous[(_e2801 + 10u)];
    next[(_e2803 + 10u)] = _e2894;
    let _e2903 = previous[(_e2801 + 11u)];
    next[(_e2803 + 11u)] = _e2903;
    let _e2912 = previous[(_e2801 + 12u)];
    next[(_e2803 + 12u)] = _e2912;
    let _e2921 = previous[(_e2801 + 13u)];
    next[(_e2803 + 13u)] = _e2921;
    let _e2930 = previous[(_e2801 + 14u)];
    next[(_e2803 + 14u)] = _e2930;
    let _e2939 = previous[(_e2801 + 15u)];
    next[(_e2803 + 15u)] = _e2939;
    let _e2948 = previous[(_e2801 + 16u)];
    next[(_e2803 + 16u)] = _e2948;
    let _e2957 = previous[(_e2801 + 17u)];
    next[(_e2803 + 17u)] = _e2957;
    let _e2966 = previous[(_e2801 + 18u)];
    next[(_e2803 + 18u)] = _e2966;
    let _e2975 = previous[(_e2801 + 19u)];
    next[(_e2803 + 19u)] = _e2975;
    let _e2984 = previous[(_e2801 + 20u)];
    next[(_e2803 + 20u)] = _e2984;
    let _e2993 = previous[(_e2801 + 21u)];
    next[(_e2803 + 21u)] = _e2993;
    let _e3002 = previous[(_e2801 + 22u)];
    next[(_e2803 + 22u)] = _e3002;
    let _e3011 = previous[(_e2801 + 23u)];
    next[(_e2803 + 23u)] = _e3011;
    let _e3020 = previous[(_e2801 + 24u)];
    next[(_e2803 + 24u)] = _e3020;
    let _e3029 = previous[(0u + 89u)];
    let _e3034 = previous[(0u + 90u)];
    let _e3039 = previous[(0u + 91u)];
    next[(0u + 32u)] = bitcast<u32>(_e2563);
    next[(0u + 33u)] = bitcast<u32>(_e2564);
    next[(0u + 34u)] = bitcast<u32>(_e2565);
    next[(0u + 35u)] = bitcast<u32>(_e2539);
    next[(0u + 36u)] = bitcast<u32>(_e2549);
    next[(0u + 37u)] = bitcast<u32>(_e2559);
    next[(0u + 38u)] = bitcast<u32>(_e2566);
    next[(0u + 39u)] = bitcast<u32>(bitcast<f32>(_e2571));
    next[(0u + 40u)] = bitcast<u32>(bitcast<f32>(_e2577));
    next[(0u + 41u)] = bitcast<u32>(bitcast<f32>(_e2583));
    next[(0u + 42u)] = bitcast<u32>(bitcast<f32>(_e2589));
    next[(0u + 43u)] = bitcast<u32>(bitcast<f32>(_e2595));
    next[(0u + 44u)] = bitcast<u32>(bitcast<f32>(_e2601));
    next[(0u + 45u)] = bitcast<u32>(bitcast<f32>(_e2607));
    next[(0u + 46u)] = bitcast<u32>(bitcast<f32>(_e2613));
    next[(0u + 47u)] = bitcast<u32>(bitcast<f32>(_e2619));
    next[(0u + 48u)] = bitcast<u32>(bitcast<f32>(_e2625));
    next[(0u + 49u)] = bitcast<u32>(bitcast<f32>(_e2631));
    next[(0u + 50u)] = _e2637;
    next[(0u + 51u)] = bitcast<u32>(-(dot(vec3<f32>((_e2563 - bitcast<f32>(_e2642)), (_e2564 - bitcast<f32>(_e2648)), (_e2565 - bitcast<f32>(_e2654))), vec3<f32>(bitcast<f32>(_e2660), bitcast<f32>(_e2666), bitcast<f32>(_e2672)))));
    next[(0u + 52u)] = bitcast<u32>(bitcast<f32>(_e2684));
    next[(0u + 53u)] = bitcast<u32>(bitcast<f32>(_e2690));
    next[(0u + 54u)] = bitcast<u32>((fract(((bitcast<f32>(_e2696) + (_e2535 * _e2703)) / 6.2831855f)) * 6.2831855f));
    next[(0u + 55u)] = bitcast<u32>(_e2703);
    next[(0u + 56u)] = bitcast<u32>(_e2791);
    next[(0u + 57u)] = bitcast<u32>(_e2720);
    next[(0u + 58u)] = bitcast<u32>(_e2726);
    next[(0u + 59u)] = bitcast<u32>(_e2732);
    next[(0u + 60u)] = bitcast<u32>(bitcast<f32>(_e2737));
    next[(0u + 61u)] = bitcast<u32>(bitcast<f32>(_e2743));
    next[(0u + 62u)] = _e2749;
    next[(0u + 63u)] = _e2799;
    next[(0u + 89u)] = _e3029;
    next[(0u + 90u)] = _e3034;
    next[(0u + 91u)] = _e3039;
    let _e3211 = previous[0u];
    next[0u] = _e3211;
    let _e3218 = previous[(0u + 1u)];
    next[(0u + 1u)] = _e3218;
    let _e3227 = previous[(0u + 2u)];
    next[(0u + 2u)] = _e3227;
    let _e3236 = previous[(0u + 3u)];
    next[(0u + 3u)] = _e3236;
    let _e3245 = previous[(0u + 4u)];
    next[(0u + 4u)] = _e3245;
    let _e3254 = previous[(0u + 5u)];
    next[(0u + 5u)] = _e3254;
    let _e3263 = previous[(0u + 6u)];
    next[(0u + 6u)] = _e3263;
    let _e3272 = previous[(0u + 7u)];
    next[(0u + 7u)] = _e3272;
    let _e3281 = previous[(0u + 8u)];
    next[(0u + 8u)] = _e3281;
    let _e3290 = previous[(0u + 9u)];
    next[(0u + 9u)] = _e3290;
    let _e3299 = previous[(0u + 10u)];
    next[(0u + 10u)] = _e3299;
    let _e3308 = previous[(0u + 11u)];
    next[(0u + 11u)] = _e3308;
    let _e3317 = previous[(0u + 12u)];
    next[(0u + 12u)] = _e3317;
    let _e3326 = previous[(0u + 13u)];
    next[(0u + 13u)] = _e3326;
    let _e3335 = previous[(0u + 14u)];
    next[(0u + 14u)] = _e3335;
    let _e3344 = previous[(0u + 15u)];
    next[(0u + 15u)] = _e3344;
    let _e3353 = previous[(0u + 16u)];
    next[(0u + 16u)] = _e3353;
    let _e3362 = previous[(0u + 17u)];
    next[(0u + 17u)] = _e3362;
    let _e3371 = previous[(0u + 18u)];
    next[(0u + 18u)] = _e3371;
    let _e3380 = previous[(0u + 19u)];
    next[(0u + 19u)] = _e3380;
    let _e3389 = previous[(0u + 20u)];
    next[(0u + 20u)] = _e3389;
    let _e3398 = previous[(0u + 21u)];
    next[(0u + 21u)] = _e3398;
    let _e3407 = previous[(0u + 22u)];
    next[(0u + 22u)] = _e3407;
    let _e3416 = previous[(0u + 23u)];
    next[(0u + 23u)] = _e3416;
    let _e3425 = previous[(0u + 24u)];
    next[(0u + 24u)] = _e3425;
    let _e3434 = previous[(0u + 25u)];
    next[(0u + 25u)] = _e3434;
    let _e3443 = previous[(0u + 26u)];
    next[(0u + 26u)] = _e3443;
    let _e3452 = previous[(0u + 27u)];
    next[(0u + 27u)] = _e3452;
    let _e3461 = previous[(0u + 28u)];
    next[(0u + 28u)] = _e3461;
    let _e3470 = previous[(0u + 29u)];
    next[(0u + 29u)] = _e3470;
    let _e3479 = previous[(0u + 30u)];
    next[(0u + 30u)] = _e3479;
    let _e3488 = previous[(0u + 31u)];
    next[(0u + 31u)] = _e3488;
    let _e3494 = (0u + 38u);
    let _e3497 = next[_e3494];
    let _e3500 = (0u + 39u);
    let _e3503 = next[_e3500];
    let _e3505 = (bitcast<f32>(_e3497) >= bitcast<f32>(_e3503));
    let _e3507 = (0u + 32u);
    let _e3510 = next[_e3507];
    let _e3511 = bitcast<f32>(_e3510);
    let _e3516 = next[(0u + 33u)];
    let _e3517 = bitcast<f32>(_e3516);
    let _e3522 = next[(0u + 34u)];
    let _e3523 = bitcast<f32>(_e3522);
    let _e3525 = (0u + 35u);
    let _e3529 = uniform_struct_0_0_.f23_.x;
    if (_e3529 == 0f) {
        surface_u002e_sroa_u002e_0_u002e_0_ = -1f;
    } else {
        let _e3549 = uniform_struct_0_0_.f44_.x;
        let _e3553 = uniform_struct_0_0_.f44_.y;
        let _e3557 = uniform_struct_0_0_.f44_.z;
        let _e3562 = (_e3511 - _e3549);
        let _e3563 = (_e3517 - _e3553);
        let _e3564 = (_e3523 - _e3557);
        let _e3568 = uniform_struct_0_0_.f11_.x;
        let _e3573 = uniform_struct_0_0_.f12_.x;
        let _e3579 = uniform_struct_0_0_.f13_.x;
        let _e3585 = uniform_struct_0_0_.f14_.x;
        let _e3590 = uniform_struct_0_0_.f11_.y;
        let _e3595 = uniform_struct_0_0_.f12_.y;
        let _e3601 = uniform_struct_0_0_.f13_.y;
        let _e3607 = uniform_struct_0_0_.f14_.y;
        let _e3612 = uniform_struct_0_0_.f11_.w;
        let _e3617 = uniform_struct_0_0_.f12_.w;
        let _e3623 = uniform_struct_0_0_.f13_.w;
        let _e3629 = uniform_struct_0_0_.f14_.w;
        let _e3630 = (_e3629 + (((_e3562 * _e3612) + (_e3563 * _e3617)) + (_e3564 * _e3623)));
        let _e3636 = select(0f, (1f / _e3630), (_e3630 > 0.000001f));
        let _e3637 = ((_e3585 + (((_e3562 * _e3568) + (_e3563 * _e3573)) + (_e3564 * _e3579))) * _e3636);
        let _e3638 = ((_e3607 + (((_e3562 * _e3590) + (_e3563 * _e3595)) + (_e3564 * _e3601))) * _e3636);
        let _e3640 = textureDimensions(tex_0_6_);
        let _e3647 = f32(_e3640.x);
        let _e3648 = (((_e3637 * 0.5f) + 0.5f) * _e3647);
        if ((_e3640.x != 0u) & !((_e3648 <= 0f))) {
            if (_e3648 < _e3647) {
                _0_u002e_sroa_u002e_0_u002e_0_2 = u32(_e3648);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_2 = (_e3640.x + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_2 = 0u;
        }
        let _e3664 = _0_u002e_sroa_u002e_0_u002e_0_2;
        let _e3669 = f32(_e3640.y);
        let _e3670 = ((0.5f - (_e3638 * 0.5f)) * _e3669);
        if ((_e3640.y != 0u) & !((_e3670 <= 0f))) {
            if (_e3670 < _e3669) {
                _0_u002e_sroa_u002e_0_u002e_0_4 = u32(_e3670);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_4 = (_e3640.y + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_4 = 0u;
        }
        let _e3686 = _0_u002e_sroa_u002e_0_u002e_0_4;
        if (_e3636 == 0f) {
            _0_u002e_sroa_u002e_0_u002e_0_1 = -1f;
        } else {
            let _e3696 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e3664), bitcast<i32>(_e3686)), 0u);
            let _e3712 = uniform_struct_0_0_.f5_.w;
            if select((_e3696 < _e3712), (_e3696 > 0f), (_e3712 < 0.5f)) {
                let _e3722 = uniform_struct_0_0_.f15_.w;
                let _e3727 = uniform_struct_0_0_.f16_.w;
                let _e3733 = uniform_struct_0_0_.f17_.w;
                let _e3739 = uniform_struct_0_0_.f18_.w;
                let _e3740 = (_e3739 + (((_e3637 * _e3722) + (_e3638 * _e3727)) + (_e3696 * _e3733)));
                let _e3744 = select(0.000001f, _e3740, (_e3740 > 0.000001f));
                let _e3748 = uniform_struct_0_0_.f15_.x;
                let _e3753 = uniform_struct_0_0_.f16_.x;
                let _e3759 = uniform_struct_0_0_.f17_.x;
                let _e3765 = uniform_struct_0_0_.f18_.x;
                let _e3771 = uniform_struct_0_0_.f15_.y;
                let _e3776 = uniform_struct_0_0_.f16_.y;
                let _e3782 = uniform_struct_0_0_.f17_.y;
                let _e3788 = uniform_struct_0_0_.f18_.y;
                let _e3794 = uniform_struct_0_0_.f15_.z;
                let _e3799 = uniform_struct_0_0_.f16_.z;
                let _e3805 = uniform_struct_0_0_.f17_.z;
                let _e3811 = uniform_struct_0_0_.f18_.z;
                let _e3817 = uniform_struct_0_0_.f19_.x;
                let _e3821 = uniform_struct_0_0_.f19_.y;
                let _e3825 = uniform_struct_0_0_.f19_.z;
                let _e3829 = uniform_struct_0_0_.f19_.w;
                let _e3833 = uniform_struct_0_0_.f20_.x;
                let _e3837 = uniform_struct_0_0_.f20_.y;
                _0_u002e_sroa_u002e_0_u002e_0_1 = dot(vec3<f32>((((_e3765 + (((_e3637 * _e3748) + (_e3638 * _e3753)) + (_e3696 * _e3759))) / _e3744) - _e3817), (((_e3788 + (((_e3637 * _e3771) + (_e3638 * _e3776)) + (_e3696 * _e3782))) / _e3744) - _e3821), (((_e3811 + (((_e3637 * _e3794) + (_e3638 * _e3799)) + (_e3696 * _e3805))) / _e3744) - _e3825)), vec3<f32>(_e3829, _e3833, _e3837));
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_1 = -1f;
            }
        }
        let _e3856 = _0_u002e_sroa_u002e_0_u002e_0_1;
        if !((_e3856 <= 0f)) {
            let _e3863 = uniform_struct_0_0_.f44_.x;
            let _e3867 = uniform_struct_0_0_.f44_.y;
            let _e3871 = uniform_struct_0_0_.f44_.z;
            let _e3882 = uniform_struct_0_0_.f19_.x;
            let _e3886 = uniform_struct_0_0_.f19_.y;
            let _e3890 = uniform_struct_0_0_.f19_.z;
            let _e3894 = uniform_struct_0_0_.f19_.w;
            let _e3898 = uniform_struct_0_0_.f20_.x;
            let _e3902 = uniform_struct_0_0_.f20_.y;
            if !((dot(vec3<f32>(((_e3511 - _e3863) - _e3882), ((_e3517 - _e3867) - _e3886), ((_e3523 - _e3871) - _e3890)), vec3<f32>(_e3894, _e3898, _e3902)) <= _e3856)) {
                surface_u002e_sroa_u002e_0_u002e_0_ = _e3856;
            } else {
                surface_u002e_sroa_u002e_0_u002e_0_ = -1f;
            }
        } else {
            surface_u002e_sroa_u002e_0_u002e_0_ = -1f;
        }
    }
    let _e3925 = surface_u002e_sroa_u002e_0_u002e_0_;
    let _e3929 = uniform_struct_0_0_.f23_.x;
    let _e3933 = uniform_struct_0_0_.f23_.y;
    let _e3937 = uniform_struct_0_0_.f23_.z;
    if !((_e3925 <= 0f)) {
        if (_e3929 == 1f) {
            let _e3948 = (0u + 32u);
            let _e3951 = next[_e3507];
            collided[_e3948] = _e3951;
            let _e3958 = next[(_e3507 + 1u)];
            collided[(_e3948 + 1u)] = _e3958;
            let _e3967 = next[(_e3507 + 2u)];
            collided[(_e3948 + 2u)] = _e3967;
            let _e3973 = (0u + 35u);
            let _e3976 = next[_e3525];
            collided[_e3973] = _e3976;
            let _e3983 = next[(_e3525 + 1u)];
            collided[(_e3973 + 1u)] = _e3983;
            let _e3992 = next[(_e3525 + 2u)];
            collided[(_e3973 + 2u)] = _e3992;
            let _e3999 = next[_e3494];
            let _e4000 = bitcast<f32>(_e3999);
            let _e4005 = next[(0u + 51u)];
            let _e4011 = next[(0u + 40u)];
            let _e4017 = next[(0u + 41u)];
            let _e4023 = next[(0u + 42u)];
            let _e4029 = next[(0u + 43u)];
            let _e4035 = next[(0u + 44u)];
            let _e4041 = next[(0u + 45u)];
            let _e4047 = next[(0u + 46u)];
            let _e4053 = next[(0u + 47u)];
            let _e4059 = next[(0u + 48u)];
            let _e4065 = next[(0u + 49u)];
            let _e4071 = next[(0u + 50u)];
            let _e4076 = next[(0u + 52u)];
            let _e4082 = next[(0u + 53u)];
            let _e4088 = next[(0u + 54u)];
            let _e4094 = next[(0u + 55u)];
            let _e4097 = (0u + 56u);
            let _e4099 = (0u + 56u);
            let _e4102 = next[_e4097];
            collided[_e4099] = _e4102;
            let _e4109 = next[(_e4097 + 1u)];
            collided[(_e4099 + 1u)] = _e4109;
            let _e4118 = next[(_e4097 + 2u)];
            collided[(_e4099 + 2u)] = _e4118;
            let _e4127 = next[(_e4097 + 3u)];
            collided[(_e4099 + 3u)] = _e4127;
            let _e4136 = next[(_e4097 + 4u)];
            collided[(_e4099 + 4u)] = _e4136;
            let _e4145 = next[(_e4097 + 5u)];
            collided[(_e4099 + 5u)] = _e4145;
            let _e4154 = next[(_e4097 + 6u)];
            collided[(_e4099 + 6u)] = _e4154;
            let _e4163 = next[(0u + 63u)];
            let _e4165 = (0u + 64u);
            let _e4167 = (0u + 64u);
            let _e4170 = next[_e4165];
            collided[_e4167] = _e4170;
            let _e4177 = next[(_e4165 + 1u)];
            collided[(_e4167 + 1u)] = _e4177;
            let _e4186 = next[(_e4165 + 2u)];
            collided[(_e4167 + 2u)] = _e4186;
            let _e4195 = next[(_e4165 + 3u)];
            collided[(_e4167 + 3u)] = _e4195;
            let _e4204 = next[(_e4165 + 4u)];
            collided[(_e4167 + 4u)] = _e4204;
            let _e4213 = next[(_e4165 + 5u)];
            collided[(_e4167 + 5u)] = _e4213;
            let _e4222 = next[(_e4165 + 6u)];
            collided[(_e4167 + 6u)] = _e4222;
            let _e4231 = next[(_e4165 + 7u)];
            collided[(_e4167 + 7u)] = _e4231;
            let _e4240 = next[(_e4165 + 8u)];
            collided[(_e4167 + 8u)] = _e4240;
            let _e4249 = next[(_e4165 + 9u)];
            collided[(_e4167 + 9u)] = _e4249;
            let _e4258 = next[(_e4165 + 10u)];
            collided[(_e4167 + 10u)] = _e4258;
            let _e4267 = next[(_e4165 + 11u)];
            collided[(_e4167 + 11u)] = _e4267;
            let _e4276 = next[(_e4165 + 12u)];
            collided[(_e4167 + 12u)] = _e4276;
            let _e4285 = next[(_e4165 + 13u)];
            collided[(_e4167 + 13u)] = _e4285;
            let _e4294 = next[(_e4165 + 14u)];
            collided[(_e4167 + 14u)] = _e4294;
            let _e4303 = next[(_e4165 + 15u)];
            collided[(_e4167 + 15u)] = _e4303;
            let _e4312 = next[(_e4165 + 16u)];
            collided[(_e4167 + 16u)] = _e4312;
            let _e4321 = next[(_e4165 + 17u)];
            collided[(_e4167 + 17u)] = _e4321;
            let _e4330 = next[(_e4165 + 18u)];
            collided[(_e4167 + 18u)] = _e4330;
            let _e4339 = next[(_e4165 + 19u)];
            collided[(_e4167 + 19u)] = _e4339;
            let _e4348 = next[(_e4165 + 20u)];
            collided[(_e4167 + 20u)] = _e4348;
            let _e4357 = next[(_e4165 + 21u)];
            collided[(_e4167 + 21u)] = _e4357;
            let _e4366 = next[(_e4165 + 22u)];
            collided[(_e4167 + 22u)] = _e4366;
            let _e4375 = next[(_e4165 + 23u)];
            collided[(_e4167 + 23u)] = _e4375;
            let _e4384 = next[(_e4165 + 24u)];
            collided[(_e4167 + 24u)] = _e4384;
            let _e4393 = next[(0u + 89u)];
            let _e4398 = next[(0u + 90u)];
            let _e4403 = next[(0u + 91u)];
            collided[(0u + 38u)] = bitcast<u32>(_e4000);
            collided[(0u + 39u)] = bitcast<u32>(_e4000);
            collided[(0u + 40u)] = bitcast<u32>(bitcast<f32>(_e4011));
            collided[(0u + 41u)] = bitcast<u32>(bitcast<f32>(_e4017));
            collided[(0u + 42u)] = bitcast<u32>(bitcast<f32>(_e4023));
            collided[(0u + 43u)] = bitcast<u32>(bitcast<f32>(_e4029));
            collided[(0u + 44u)] = bitcast<u32>(bitcast<f32>(_e4035));
            collided[(0u + 45u)] = bitcast<u32>(bitcast<f32>(_e4041));
            collided[(0u + 46u)] = bitcast<u32>(bitcast<f32>(_e4047));
            collided[(0u + 47u)] = bitcast<u32>(bitcast<f32>(_e4053));
            collided[(0u + 48u)] = bitcast<u32>(bitcast<f32>(_e4059));
            collided[(0u + 49u)] = bitcast<u32>(bitcast<f32>(_e4065));
            collided[(0u + 50u)] = _e4071;
            collided[(0u + 51u)] = bitcast<u32>(bitcast<f32>(_e4005));
            collided[(0u + 52u)] = bitcast<u32>(bitcast<f32>(_e4076));
            collided[(0u + 53u)] = bitcast<u32>(bitcast<f32>(_e4082));
            collided[(0u + 54u)] = bitcast<u32>(bitcast<f32>(_e4088));
            collided[(0u + 55u)] = bitcast<u32>(bitcast<f32>(_e4094));
            collided[(0u + 63u)] = _e4163;
            collided[(0u + 89u)] = _e4393;
            collided[(0u + 90u)] = _e4398;
            collided[(0u + 91u)] = _e4403;
            let _e4511 = next[0u];
            collided[0u] = _e4511;
            let _e4518 = next[(0u + 1u)];
            collided[(0u + 1u)] = _e4518;
            let _e4527 = next[(0u + 2u)];
            collided[(0u + 2u)] = _e4527;
            let _e4536 = next[(0u + 3u)];
            collided[(0u + 3u)] = _e4536;
            let _e4545 = next[(0u + 4u)];
            collided[(0u + 4u)] = _e4545;
            let _e4554 = next[(0u + 5u)];
            collided[(0u + 5u)] = _e4554;
            let _e4563 = next[(0u + 6u)];
            collided[(0u + 6u)] = _e4563;
            let _e4572 = next[(0u + 7u)];
            collided[(0u + 7u)] = _e4572;
            let _e4581 = next[(0u + 8u)];
            collided[(0u + 8u)] = _e4581;
            let _e4590 = next[(0u + 9u)];
            collided[(0u + 9u)] = _e4590;
            let _e4599 = next[(0u + 10u)];
            collided[(0u + 10u)] = _e4599;
            let _e4608 = next[(0u + 11u)];
            collided[(0u + 11u)] = _e4608;
            let _e4617 = next[(0u + 12u)];
            collided[(0u + 12u)] = _e4617;
            let _e4626 = next[(0u + 13u)];
            collided[(0u + 13u)] = _e4626;
            let _e4635 = next[(0u + 14u)];
            collided[(0u + 14u)] = _e4635;
            let _e4644 = next[(0u + 15u)];
            collided[(0u + 15u)] = _e4644;
            let _e4653 = next[(0u + 16u)];
            collided[(0u + 16u)] = _e4653;
            let _e4662 = next[(0u + 17u)];
            collided[(0u + 17u)] = _e4662;
            let _e4671 = next[(0u + 18u)];
            collided[(0u + 18u)] = _e4671;
            let _e4680 = next[(0u + 19u)];
            collided[(0u + 19u)] = _e4680;
            let _e4689 = next[(0u + 20u)];
            collided[(0u + 20u)] = _e4689;
            let _e4698 = next[(0u + 21u)];
            collided[(0u + 21u)] = _e4698;
            let _e4707 = next[(0u + 22u)];
            collided[(0u + 22u)] = _e4707;
            let _e4716 = next[(0u + 23u)];
            collided[(0u + 23u)] = _e4716;
            let _e4725 = next[(0u + 24u)];
            collided[(0u + 24u)] = _e4725;
            let _e4734 = next[(0u + 25u)];
            collided[(0u + 25u)] = _e4734;
            let _e4743 = next[(0u + 26u)];
            collided[(0u + 26u)] = _e4743;
            let _e4752 = next[(0u + 27u)];
            collided[(0u + 27u)] = _e4752;
            let _e4761 = next[(0u + 28u)];
            collided[(0u + 28u)] = _e4761;
            let _e4770 = next[(0u + 29u)];
            collided[(0u + 29u)] = _e4770;
            let _e4779 = next[(0u + 30u)];
            collided[(0u + 30u)] = _e4779;
            let _e4788 = next[(0u + 31u)];
            collided[(0u + 31u)] = _e4788;
        } else {
            let _e4796 = uniform_struct_0_0_.f19_.x;
            let _e4800 = uniform_struct_0_0_.f19_.y;
            let _e4804 = uniform_struct_0_0_.f19_.z;
            let _e4808 = uniform_struct_0_0_.f19_.w;
            let _e4812 = uniform_struct_0_0_.f20_.x;
            let _e4816 = uniform_struct_0_0_.f20_.y;
            let _e4827 = next[_e3507];
            let _e4828 = bitcast<f32>(_e4827);
            let _e4833 = next[(0u + 33u)];
            let _e4834 = bitcast<f32>(_e4833);
            let _e4839 = next[(0u + 34u)];
            let _e4840 = bitcast<f32>(_e4839);
            let _e4844 = uniform_struct_0_0_.f44_.x;
            let _e4848 = uniform_struct_0_0_.f44_.y;
            let _e4852 = uniform_struct_0_0_.f44_.z;
            let _e4863 = uniform_struct_0_0_.f19_.x;
            let _e4867 = uniform_struct_0_0_.f19_.y;
            let _e4871 = uniform_struct_0_0_.f19_.z;
            let _e4875 = uniform_struct_0_0_.f19_.w;
            let _e4879 = uniform_struct_0_0_.f20_.x;
            let _e4883 = uniform_struct_0_0_.f20_.y;
            let _e4913 = uniform_struct_0_0_.f19_.w;
            let _e4917 = uniform_struct_0_0_.f20_.x;
            let _e4921 = uniform_struct_0_0_.f20_.y;
            let _e4933 = uniform_struct_0_0_.f44_.x;
            let _e4937 = uniform_struct_0_0_.f44_.y;
            let _e4941 = uniform_struct_0_0_.f44_.z;
            let _e4946 = (_e4828 - _e4933);
            let _e4947 = (_e4834 - _e4937);
            let _e4948 = (_e4840 - _e4941);
            let _e4952 = uniform_struct_0_0_.f11_.x;
            let _e4957 = uniform_struct_0_0_.f12_.x;
            let _e4963 = uniform_struct_0_0_.f13_.x;
            let _e4969 = uniform_struct_0_0_.f14_.x;
            let _e4974 = uniform_struct_0_0_.f11_.y;
            let _e4979 = uniform_struct_0_0_.f12_.y;
            let _e4985 = uniform_struct_0_0_.f13_.y;
            let _e4991 = uniform_struct_0_0_.f14_.y;
            let _e4996 = uniform_struct_0_0_.f11_.w;
            let _e5001 = uniform_struct_0_0_.f12_.w;
            let _e5007 = uniform_struct_0_0_.f13_.w;
            let _e5013 = uniform_struct_0_0_.f14_.w;
            let _e5014 = (_e5013 + (((_e4946 * _e4996) + (_e4947 * _e5001)) + (_e4948 * _e5007)));
            let _e5020 = select(0f, (1f / _e5014), (_e5014 > 0.000001f));
            let _e5024 = textureDimensions(tex_0_6_);
            let _e5031 = f32(_e5024.x);
            let _e5032 = (((((_e4969 + (((_e4946 * _e4952) + (_e4947 * _e4957)) + (_e4948 * _e4963))) * _e5020) * 0.5f) + 0.5f) * _e5031);
            if ((_e5024.x != 0u) & !((_e5032 <= 0f))) {
                if (_e5032 < _e5031) {
                    _0_u002e_sroa_u002e_0_u002e_0_3 = u32(_e5032);
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_3 = (_e5024.x + 4294967295u);
                }
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_3 = 0u;
            }
            let _e5048 = _0_u002e_sroa_u002e_0_u002e_0_3;
            let _e5053 = f32(_e5024.y);
            let _e5054 = ((0.5f - (((_e4991 + (((_e4946 * _e4974) + (_e4947 * _e4979)) + (_e4948 * _e4985))) * _e5020) * 0.5f)) * _e5053);
            if ((_e5024.y != 0u) & !((_e5054 <= 0f))) {
                if (_e5054 < _e5053) {
                    _0_u002e_sroa_u002e_0_u002e_0_5 = u32(_e5054);
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_5 = (_e5024.y + 4294967295u);
                }
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_5 = 0u;
            }
            let _e5070 = _0_u002e_sroa_u002e_0_u002e_0_5;
            if (_e5020 == 0f) {
                recovered_u002e_sroa_u002e_0_u002e_1_ = _e4913;
                recovered_u002e_sroa_u002e_9_u002e_1_ = _e4917;
                recovered_u002e_sroa_u002e_11_u002e_1_ = _e4921;
            } else {
                let _e5077 = textureDimensions(tex_0_6_);
                let _e5084 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e5048), bitcast<i32>(_e5070)), 0u);
                let _e5100 = uniform_struct_0_0_.f5_.w;
                if select((_e5084 < _e5100), (_e5084 > 0f), (_e5100 < 0.5f)) {
                    let _e5107 = f32(_e5048);
                    let _e5112 = u32(max((_e5107 + -1f), 0f));
                    let _e5119 = u32(min((_e5107 + 1f), (f32(_e5077.x) + -1f)));
                    let _e5120 = f32(_e5070);
                    let _e5125 = u32(max((_e5120 + -1f), 0f));
                    let _e5132 = u32(min((_e5120 + 1f), (f32(_e5077.y) + -1f)));
                    let _e5138 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e5112), bitcast<i32>(_e5070)), 0u);
                    let _e5143 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e5119), bitcast<i32>(_e5070)), 0u);
                    let _e5163 = uniform_struct_0_0_.f5_.w;
                    let _e5171 = select(!((_e5138 < _e5163)), !((_e5138 > 0f)), (_e5163 < 0.5f));
                    let _e5187 = uniform_struct_0_0_.f5_.w;
                    if (_e5171 | select(!((_e5143 < _e5187)), !((_e5143 > 0f)), (_e5187 < 0.5f))) {
                        low_raw_u002e_sroa_u002e_0_u002e_1_1 = select(_e5138, _e5143, _e5171);
                        low_u002e_sroa_u002e_0_u002e_2_1 = select(_e5112, _e5119, _e5171);
                    } else {
                        let _e5201 = (abs((_e5138 - _e5084)) < abs((_e5143 - _e5084)));
                        let _e5202 = select(_e5119, _e5112, _e5201);
                        if _e5201 {
                            low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e5138;
                            low_u002e_sroa_u002e_0_u002e_2_1 = _e5202;
                        } else {
                            low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e5143;
                            low_u002e_sroa_u002e_0_u002e_2_1 = _e5202;
                        }
                    }
                    let _e5208 = low_raw_u002e_sroa_u002e_0_u002e_1_1;
                    let _e5210 = low_u002e_sroa_u002e_0_u002e_2_1;
                    let _e5226 = uniform_struct_0_0_.f5_.w;
                    let _e5235 = select(0f, 1f, select((_e5208 < _e5226), (_e5208 > 0f), (_e5226 < 0.5f)));
                    let _e5241 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e5048), bitcast<i32>(_e5125)), 0u);
                    let _e5246 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e5048), bitcast<i32>(_e5132)), 0u);
                    let _e5266 = uniform_struct_0_0_.f5_.w;
                    let _e5274 = select(!((_e5241 < _e5266)), !((_e5241 > 0f)), (_e5266 < 0.5f));
                    let _e5290 = uniform_struct_0_0_.f5_.w;
                    if (_e5274 | select(!((_e5246 < _e5290)), !((_e5246 > 0f)), (_e5290 < 0.5f))) {
                        low_raw_u002e_sroa_u002e_0_u002e_1_ = select(_e5241, _e5246, _e5274);
                        low_u002e_sroa_u002e_0_u002e_2_ = select(_e5125, _e5132, _e5274);
                    } else {
                        let _e5304 = (abs((_e5241 - _e5084)) < abs((_e5246 - _e5084)));
                        let _e5305 = select(_e5132, _e5125, _e5304);
                        if _e5304 {
                            low_raw_u002e_sroa_u002e_0_u002e_1_ = _e5241;
                            low_u002e_sroa_u002e_0_u002e_2_ = _e5305;
                        } else {
                            low_raw_u002e_sroa_u002e_0_u002e_1_ = _e5246;
                            low_u002e_sroa_u002e_0_u002e_2_ = _e5305;
                        }
                    }
                    let _e5311 = low_raw_u002e_sroa_u002e_0_u002e_1_;
                    let _e5313 = low_u002e_sroa_u002e_0_u002e_2_;
                    let _e5329 = uniform_struct_0_0_.f5_.w;
                    let _e5338 = select(0f, 1f, select((_e5311 < _e5329), (_e5311 > 0f), (_e5329 < 0.5f)));
                    let _e5340 = textureDimensions(tex_0_6_);
                    let _e5348 = (_e5107 + 0.5f);
                    let _e5353 = (((_e5348 / f32(bitcast<i32>(_e5340.x))) * 2f) + -1f);
                    let _e5355 = (_e5120 + 0.5f);
                    let _e5360 = (1f - ((_e5355 / f32(bitcast<i32>(_e5340.y))) * 2f));
                    let _e5364 = uniform_struct_0_0_.f15_.w;
                    let _e5369 = uniform_struct_0_0_.f16_.w;
                    let _e5375 = uniform_struct_0_0_.f17_.w;
                    let _e5381 = uniform_struct_0_0_.f18_.w;
                    let _e5382 = (_e5381 + ((_e5084 * _e5375) + ((_e5364 * _e5353) + (_e5369 * _e5360))));
                    let _e5386 = select(0.000001f, _e5382, (_e5382 > 0.000001f));
                    let _e5390 = uniform_struct_0_0_.f15_.x;
                    let _e5395 = uniform_struct_0_0_.f16_.x;
                    let _e5401 = uniform_struct_0_0_.f17_.x;
                    let _e5407 = uniform_struct_0_0_.f18_.x;
                    let _e5409 = ((_e5407 + (((_e5353 * _e5390) + (_e5360 * _e5395)) + (_e5084 * _e5401))) / _e5386);
                    let _e5413 = uniform_struct_0_0_.f15_.y;
                    let _e5418 = uniform_struct_0_0_.f16_.y;
                    let _e5424 = uniform_struct_0_0_.f17_.y;
                    let _e5430 = uniform_struct_0_0_.f18_.y;
                    let _e5432 = ((_e5430 + (((_e5353 * _e5413) + (_e5360 * _e5418)) + (_e5084 * _e5424))) / _e5386);
                    let _e5436 = uniform_struct_0_0_.f15_.z;
                    let _e5441 = uniform_struct_0_0_.f16_.z;
                    let _e5447 = uniform_struct_0_0_.f17_.z;
                    let _e5453 = uniform_struct_0_0_.f18_.z;
                    let _e5455 = ((_e5453 + (((_e5353 * _e5436) + (_e5360 * _e5441)) + (_e5084 * _e5447))) / _e5386);
                    let _e5469 = ((((f32(_e5210) + 0.5f) / f32(bitcast<i32>(_e5340.x))) * 2f) + -1f);
                    let _e5474 = (1f - ((_e5355 / f32(bitcast<i32>(_e5340.y))) * 2f));
                    let _e5478 = uniform_struct_0_0_.f15_.w;
                    let _e5483 = uniform_struct_0_0_.f16_.w;
                    let _e5489 = uniform_struct_0_0_.f17_.w;
                    let _e5495 = uniform_struct_0_0_.f18_.w;
                    let _e5496 = (_e5495 + ((_e5208 * _e5489) + ((_e5478 * _e5469) + (_e5483 * _e5474))));
                    let _e5500 = select(0.000001f, _e5496, (_e5496 > 0.000001f));
                    let _e5504 = uniform_struct_0_0_.f15_.x;
                    let _e5509 = uniform_struct_0_0_.f16_.x;
                    let _e5515 = uniform_struct_0_0_.f17_.x;
                    let _e5521 = uniform_struct_0_0_.f18_.x;
                    let _e5527 = uniform_struct_0_0_.f15_.y;
                    let _e5532 = uniform_struct_0_0_.f16_.y;
                    let _e5538 = uniform_struct_0_0_.f17_.y;
                    let _e5544 = uniform_struct_0_0_.f18_.y;
                    let _e5550 = uniform_struct_0_0_.f15_.z;
                    let _e5555 = uniform_struct_0_0_.f16_.z;
                    let _e5561 = uniform_struct_0_0_.f17_.z;
                    let _e5567 = uniform_struct_0_0_.f18_.z;
                    let _e5580 = (((_e5348 / f32(bitcast<i32>(_e5340.x))) * 2f) + -1f);
                    let _e5588 = (1f - (((f32(_e5313) + 0.5f) / f32(bitcast<i32>(_e5340.y))) * 2f));
                    let _e5592 = uniform_struct_0_0_.f15_.w;
                    let _e5597 = uniform_struct_0_0_.f16_.w;
                    let _e5603 = uniform_struct_0_0_.f17_.w;
                    let _e5609 = uniform_struct_0_0_.f18_.w;
                    let _e5610 = (_e5609 + ((_e5311 * _e5603) + ((_e5592 * _e5580) + (_e5597 * _e5588))));
                    let _e5614 = select(0.000001f, _e5610, (_e5610 > 0.000001f));
                    let _e5618 = uniform_struct_0_0_.f15_.x;
                    let _e5623 = uniform_struct_0_0_.f16_.x;
                    let _e5629 = uniform_struct_0_0_.f17_.x;
                    let _e5635 = uniform_struct_0_0_.f18_.x;
                    let _e5641 = uniform_struct_0_0_.f15_.y;
                    let _e5646 = uniform_struct_0_0_.f16_.y;
                    let _e5652 = uniform_struct_0_0_.f17_.y;
                    let _e5658 = uniform_struct_0_0_.f18_.y;
                    let _e5664 = uniform_struct_0_0_.f15_.z;
                    let _e5669 = uniform_struct_0_0_.f16_.z;
                    let _e5675 = uniform_struct_0_0_.f17_.z;
                    let _e5681 = uniform_struct_0_0_.f18_.z;
                    let _e5687 = (_e5235 * (((_e5521 + (((_e5469 * _e5504) + (_e5474 * _e5509)) + (_e5208 * _e5515))) / _e5500) - _e5409));
                    let _e5688 = (_e5235 * (((_e5544 + (((_e5469 * _e5527) + (_e5474 * _e5532)) + (_e5208 * _e5538))) / _e5500) - _e5432));
                    let _e5689 = (_e5235 * (((_e5567 + (((_e5469 * _e5550) + (_e5474 * _e5555)) + (_e5208 * _e5561))) / _e5500) - _e5455));
                    let _e5693 = (_e5338 * (((_e5635 + (((_e5580 * _e5618) + (_e5588 * _e5623)) + (_e5311 * _e5629))) / _e5614) - _e5409));
                    let _e5694 = (_e5338 * (((_e5658 + (((_e5580 * _e5641) + (_e5588 * _e5646)) + (_e5311 * _e5652))) / _e5614) - _e5432));
                    let _e5695 = (_e5338 * (((_e5681 + (((_e5580 * _e5664) + (_e5588 * _e5669)) + (_e5311 * _e5675))) / _e5614) - _e5455));
                    let _e5712 = (((cross(vec3<f32>(_e5687, _e5688, _e5689), vec3<f32>(_e5693, _e5694, _e5695)).x * cross(vec3<f32>(_e5687, _e5688, _e5689), vec3<f32>(_e5693, _e5694, _e5695)).x) + (cross(vec3<f32>(_e5687, _e5688, _e5689), vec3<f32>(_e5693, _e5694, _e5695)).y * cross(vec3<f32>(_e5687, _e5688, _e5689), vec3<f32>(_e5693, _e5694, _e5695)).y)) + (cross(vec3<f32>(_e5687, _e5688, _e5689), vec3<f32>(_e5693, _e5694, _e5695)).z * cross(vec3<f32>(_e5687, _e5688, _e5689), vec3<f32>(_e5693, _e5694, _e5695)).z));
                    if (_e5712 > 0.000000000000000000000000000001f) {
                        let _e5717 = (1f / sqrt(_e5712));
                        recovered_u002e_sroa_u002e_0_u002e_1_ = (cross(vec3<f32>(_e5687, _e5688, _e5689), vec3<f32>(_e5693, _e5694, _e5695)).x * _e5717);
                        recovered_u002e_sroa_u002e_9_u002e_1_ = (cross(vec3<f32>(_e5687, _e5688, _e5689), vec3<f32>(_e5693, _e5694, _e5695)).y * _e5717);
                        recovered_u002e_sroa_u002e_11_u002e_1_ = (cross(vec3<f32>(_e5687, _e5688, _e5689), vec3<f32>(_e5693, _e5694, _e5695)).z * _e5717);
                    } else {
                        recovered_u002e_sroa_u002e_0_u002e_1_ = _e4913;
                        recovered_u002e_sroa_u002e_9_u002e_1_ = _e4917;
                        recovered_u002e_sroa_u002e_11_u002e_1_ = _e4921;
                    }
                } else {
                    recovered_u002e_sroa_u002e_0_u002e_1_ = _e4913;
                    recovered_u002e_sroa_u002e_9_u002e_1_ = _e4917;
                    recovered_u002e_sroa_u002e_11_u002e_1_ = _e4921;
                }
            }
            let _e5731 = recovered_u002e_sroa_u002e_0_u002e_1_;
            let _e5733 = recovered_u002e_sroa_u002e_9_u002e_1_;
            let _e5735 = recovered_u002e_sroa_u002e_11_u002e_1_;
            let _e5740 = (dot(vec3<f32>(_e5731, _e5733, _e5735), vec3<f32>(_e4808, _e4812, _e4816)) > 0f);
            let _e5744 = select(_e5731, -(_e5731), _e5740);
            let _e5745 = select(_e5733, -(_e5733), _e5740);
            let _e5746 = select(_e5735, -(_e5735), _e5740);
            let _e5751 = ((dot(vec3<f32>(((_e4828 - _e4844) - _e4863), ((_e4834 - _e4848) - _e4867), ((_e4840 - _e4852) - _e4871)), vec3<f32>(_e4875, _e4879, _e4883)) - _e3925) * dot(vec3<f32>(_e4808, _e4812, _e4816), vec3<f32>(_e5744, _e5745, _e5746)));
            let _e5756 = select(0f, -(_e5751), (_e5751 < 0f));
            let _e5760 = select(1f, _e5756, (_e5756 < 1f));
            let _e5764 = (_e4828 + (_e5744 * _e5760));
            let _e5765 = (_e4834 + (_e5745 * _e5760));
            let _e5766 = (_e4840 + (_e5746 * _e5760));
            let _e5769 = next[_e3525];
            let _e5770 = bitcast<f32>(_e5769);
            let _e5775 = next[(0u + 36u)];
            let _e5776 = bitcast<f32>(_e5775);
            let _e5781 = next[(0u + 37u)];
            let _e5782 = bitcast<f32>(_e5781);
            let _e5785 = dot(vec3<f32>(_e5770, _e5776, _e5782), vec3<f32>(_e5744, _e5745, _e5746));
            let _e5797 = (1f - _e3937);
            let _e5801 = (_e3933 * select(0f, _e5785, (_e5785 < 0f)));
            let _e5810 = next[_e3500];
            let _e5815 = uniform_struct_0_0_.f44_.x;
            let _e5819 = uniform_struct_0_0_.f44_.y;
            let _e5823 = uniform_struct_0_0_.f44_.z;
            let _e5840 = next[_e3494];
            let _e5846 = next[(0u + 40u)];
            let _e5852 = next[(0u + 41u)];
            let _e5858 = next[(0u + 42u)];
            let _e5864 = next[(0u + 43u)];
            let _e5870 = next[(0u + 44u)];
            let _e5876 = next[(0u + 45u)];
            let _e5882 = next[(0u + 46u)];
            let _e5888 = next[(0u + 47u)];
            let _e5894 = next[(0u + 48u)];
            let _e5900 = next[(0u + 49u)];
            let _e5906 = next[(0u + 50u)];
            let _e5911 = next[(0u + 52u)];
            let _e5917 = next[(0u + 53u)];
            let _e5923 = next[(0u + 54u)];
            let _e5929 = next[(0u + 55u)];
            let _e5932 = (0u + 56u);
            let _e5934 = (0u + 56u);
            let _e5937 = next[_e5932];
            collided[_e5934] = _e5937;
            let _e5944 = next[(_e5932 + 1u)];
            collided[(_e5934 + 1u)] = _e5944;
            let _e5953 = next[(_e5932 + 2u)];
            collided[(_e5934 + 2u)] = _e5953;
            let _e5962 = next[(_e5932 + 3u)];
            collided[(_e5934 + 3u)] = _e5962;
            let _e5971 = next[(_e5932 + 4u)];
            collided[(_e5934 + 4u)] = _e5971;
            let _e5980 = next[(_e5932 + 5u)];
            collided[(_e5934 + 5u)] = _e5980;
            let _e5989 = next[(_e5932 + 6u)];
            collided[(_e5934 + 6u)] = _e5989;
            let _e5998 = next[(0u + 63u)];
            let _e6000 = (0u + 64u);
            let _e6002 = (0u + 64u);
            let _e6005 = next[_e6000];
            collided[_e6002] = _e6005;
            let _e6012 = next[(_e6000 + 1u)];
            collided[(_e6002 + 1u)] = _e6012;
            let _e6021 = next[(_e6000 + 2u)];
            collided[(_e6002 + 2u)] = _e6021;
            let _e6030 = next[(_e6000 + 3u)];
            collided[(_e6002 + 3u)] = _e6030;
            let _e6039 = next[(_e6000 + 4u)];
            collided[(_e6002 + 4u)] = _e6039;
            let _e6048 = next[(_e6000 + 5u)];
            collided[(_e6002 + 5u)] = _e6048;
            let _e6057 = next[(_e6000 + 6u)];
            collided[(_e6002 + 6u)] = _e6057;
            let _e6066 = next[(_e6000 + 7u)];
            collided[(_e6002 + 7u)] = _e6066;
            let _e6075 = next[(_e6000 + 8u)];
            collided[(_e6002 + 8u)] = _e6075;
            let _e6084 = next[(_e6000 + 9u)];
            collided[(_e6002 + 9u)] = _e6084;
            let _e6093 = next[(_e6000 + 10u)];
            collided[(_e6002 + 10u)] = _e6093;
            let _e6102 = next[(_e6000 + 11u)];
            collided[(_e6002 + 11u)] = _e6102;
            let _e6111 = next[(_e6000 + 12u)];
            collided[(_e6002 + 12u)] = _e6111;
            let _e6120 = next[(_e6000 + 13u)];
            collided[(_e6002 + 13u)] = _e6120;
            let _e6129 = next[(_e6000 + 14u)];
            collided[(_e6002 + 14u)] = _e6129;
            let _e6138 = next[(_e6000 + 15u)];
            collided[(_e6002 + 15u)] = _e6138;
            let _e6147 = next[(_e6000 + 16u)];
            collided[(_e6002 + 16u)] = _e6147;
            let _e6156 = next[(_e6000 + 17u)];
            collided[(_e6002 + 17u)] = _e6156;
            let _e6165 = next[(_e6000 + 18u)];
            collided[(_e6002 + 18u)] = _e6165;
            let _e6174 = next[(_e6000 + 19u)];
            collided[(_e6002 + 19u)] = _e6174;
            let _e6183 = next[(_e6000 + 20u)];
            collided[(_e6002 + 20u)] = _e6183;
            let _e6192 = next[(_e6000 + 21u)];
            collided[(_e6002 + 21u)] = _e6192;
            let _e6201 = next[(_e6000 + 22u)];
            collided[(_e6002 + 22u)] = _e6201;
            let _e6210 = next[(_e6000 + 23u)];
            collided[(_e6002 + 23u)] = _e6210;
            let _e6219 = next[(_e6000 + 24u)];
            collided[(_e6002 + 24u)] = _e6219;
            let _e6228 = next[(0u + 89u)];
            let _e6233 = next[(0u + 90u)];
            let _e6238 = next[(0u + 91u)];
            collided[(0u + 32u)] = bitcast<u32>(_e5764);
            collided[(0u + 33u)] = bitcast<u32>(_e5765);
            collided[(0u + 34u)] = bitcast<u32>(_e5766);
            collided[(0u + 35u)] = bitcast<u32>(((_e5797 * (_e5770 - (_e5744 * _e5785))) - (_e5744 * _e5801)));
            collided[(0u + 36u)] = bitcast<u32>(((_e5797 * (_e5776 - (_e5745 * _e5785))) - (_e5745 * _e5801)));
            collided[(0u + 37u)] = bitcast<u32>(((_e5797 * (_e5782 - (_e5746 * _e5785))) - (_e5746 * _e5801)));
            collided[(0u + 38u)] = bitcast<u32>(bitcast<f32>(_e5840));
            collided[(0u + 39u)] = bitcast<u32>(bitcast<f32>(_e5810));
            collided[(0u + 40u)] = bitcast<u32>(bitcast<f32>(_e5846));
            collided[(0u + 41u)] = bitcast<u32>(bitcast<f32>(_e5852));
            collided[(0u + 42u)] = bitcast<u32>(bitcast<f32>(_e5858));
            collided[(0u + 43u)] = bitcast<u32>(bitcast<f32>(_e5864));
            collided[(0u + 44u)] = bitcast<u32>(bitcast<f32>(_e5870));
            collided[(0u + 45u)] = bitcast<u32>(bitcast<f32>(_e5876));
            collided[(0u + 46u)] = bitcast<u32>(bitcast<f32>(_e5882));
            collided[(0u + 47u)] = bitcast<u32>(bitcast<f32>(_e5888));
            collided[(0u + 48u)] = bitcast<u32>(bitcast<f32>(_e5894));
            collided[(0u + 49u)] = bitcast<u32>(bitcast<f32>(_e5900));
            collided[(0u + 50u)] = _e5906;
            collided[(0u + 51u)] = bitcast<u32>(-(dot(vec3<f32>(((_e5764 - _e5815) - _e4796), ((_e5765 - _e5819) - _e4800), ((_e5766 - _e5823) - _e4804)), vec3<f32>(_e4808, _e4812, _e4816))));
            collided[(0u + 52u)] = bitcast<u32>(bitcast<f32>(_e5911));
            collided[(0u + 53u)] = bitcast<u32>(bitcast<f32>(_e5917));
            collided[(0u + 54u)] = bitcast<u32>(bitcast<f32>(_e5923));
            collided[(0u + 55u)] = bitcast<u32>(bitcast<f32>(_e5929));
            collided[(0u + 63u)] = _e5998;
            collided[(0u + 89u)] = _e6228;
            collided[(0u + 90u)] = _e6233;
            collided[(0u + 91u)] = _e6238;
            let _e6376 = next[0u];
            collided[0u] = _e6376;
            let _e6383 = next[(0u + 1u)];
            collided[(0u + 1u)] = _e6383;
            let _e6392 = next[(0u + 2u)];
            collided[(0u + 2u)] = _e6392;
            let _e6401 = next[(0u + 3u)];
            collided[(0u + 3u)] = _e6401;
            let _e6410 = next[(0u + 4u)];
            collided[(0u + 4u)] = _e6410;
            let _e6419 = next[(0u + 5u)];
            collided[(0u + 5u)] = _e6419;
            let _e6428 = next[(0u + 6u)];
            collided[(0u + 6u)] = _e6428;
            let _e6437 = next[(0u + 7u)];
            collided[(0u + 7u)] = _e6437;
            let _e6446 = next[(0u + 8u)];
            collided[(0u + 8u)] = _e6446;
            let _e6455 = next[(0u + 9u)];
            collided[(0u + 9u)] = _e6455;
            let _e6464 = next[(0u + 10u)];
            collided[(0u + 10u)] = _e6464;
            let _e6473 = next[(0u + 11u)];
            collided[(0u + 11u)] = _e6473;
            let _e6482 = next[(0u + 12u)];
            collided[(0u + 12u)] = _e6482;
            let _e6491 = next[(0u + 13u)];
            collided[(0u + 13u)] = _e6491;
            let _e6500 = next[(0u + 14u)];
            collided[(0u + 14u)] = _e6500;
            let _e6509 = next[(0u + 15u)];
            collided[(0u + 15u)] = _e6509;
            let _e6518 = next[(0u + 16u)];
            collided[(0u + 16u)] = _e6518;
            let _e6527 = next[(0u + 17u)];
            collided[(0u + 17u)] = _e6527;
            let _e6536 = next[(0u + 18u)];
            collided[(0u + 18u)] = _e6536;
            let _e6545 = next[(0u + 19u)];
            collided[(0u + 19u)] = _e6545;
            let _e6554 = next[(0u + 20u)];
            collided[(0u + 20u)] = _e6554;
            let _e6563 = next[(0u + 21u)];
            collided[(0u + 21u)] = _e6563;
            let _e6572 = next[(0u + 22u)];
            collided[(0u + 22u)] = _e6572;
            let _e6581 = next[(0u + 23u)];
            collided[(0u + 23u)] = _e6581;
            let _e6590 = next[(0u + 24u)];
            collided[(0u + 24u)] = _e6590;
            let _e6599 = next[(0u + 25u)];
            collided[(0u + 25u)] = _e6599;
            let _e6608 = next[(0u + 26u)];
            collided[(0u + 26u)] = _e6608;
            let _e6617 = next[(0u + 27u)];
            collided[(0u + 27u)] = _e6617;
            let _e6626 = next[(0u + 28u)];
            collided[(0u + 28u)] = _e6626;
            let _e6635 = next[(0u + 29u)];
            collided[(0u + 29u)] = _e6635;
            let _e6644 = next[(0u + 30u)];
            collided[(0u + 30u)] = _e6644;
            let _e6653 = next[(0u + 31u)];
            collided[(0u + 31u)] = _e6653;
        }
    } else {
        let _e6660 = next[0u];
        collided[0u] = _e6660;
        let _e6667 = next[(0u + 1u)];
        collided[(0u + 1u)] = _e6667;
        let _e6676 = next[(0u + 2u)];
        collided[(0u + 2u)] = _e6676;
        let _e6685 = next[(0u + 3u)];
        collided[(0u + 3u)] = _e6685;
        let _e6694 = next[(0u + 4u)];
        collided[(0u + 4u)] = _e6694;
        let _e6703 = next[(0u + 5u)];
        collided[(0u + 5u)] = _e6703;
        let _e6712 = next[(0u + 6u)];
        collided[(0u + 6u)] = _e6712;
        let _e6721 = next[(0u + 7u)];
        collided[(0u + 7u)] = _e6721;
        let _e6730 = next[(0u + 8u)];
        collided[(0u + 8u)] = _e6730;
        let _e6739 = next[(0u + 9u)];
        collided[(0u + 9u)] = _e6739;
        let _e6748 = next[(0u + 10u)];
        collided[(0u + 10u)] = _e6748;
        let _e6757 = next[(0u + 11u)];
        collided[(0u + 11u)] = _e6757;
        let _e6766 = next[(0u + 12u)];
        collided[(0u + 12u)] = _e6766;
        let _e6775 = next[(0u + 13u)];
        collided[(0u + 13u)] = _e6775;
        let _e6784 = next[(0u + 14u)];
        collided[(0u + 14u)] = _e6784;
        let _e6793 = next[(0u + 15u)];
        collided[(0u + 15u)] = _e6793;
        let _e6802 = next[(0u + 16u)];
        collided[(0u + 16u)] = _e6802;
        let _e6811 = next[(0u + 17u)];
        collided[(0u + 17u)] = _e6811;
        let _e6820 = next[(0u + 18u)];
        collided[(0u + 18u)] = _e6820;
        let _e6829 = next[(0u + 19u)];
        collided[(0u + 19u)] = _e6829;
        let _e6838 = next[(0u + 20u)];
        collided[(0u + 20u)] = _e6838;
        let _e6847 = next[(0u + 21u)];
        collided[(0u + 21u)] = _e6847;
        let _e6856 = next[(0u + 22u)];
        collided[(0u + 22u)] = _e6856;
        let _e6865 = next[(0u + 23u)];
        collided[(0u + 23u)] = _e6865;
        let _e6874 = next[(0u + 24u)];
        collided[(0u + 24u)] = _e6874;
        let _e6883 = next[(0u + 25u)];
        collided[(0u + 25u)] = _e6883;
        let _e6892 = next[(0u + 26u)];
        collided[(0u + 26u)] = _e6892;
        let _e6901 = next[(0u + 27u)];
        collided[(0u + 27u)] = _e6901;
        let _e6910 = next[(0u + 28u)];
        collided[(0u + 28u)] = _e6910;
        let _e6919 = next[(0u + 29u)];
        collided[(0u + 29u)] = _e6919;
        let _e6928 = next[(0u + 30u)];
        collided[(0u + 30u)] = _e6928;
        let _e6937 = next[(0u + 31u)];
        collided[(0u + 31u)] = _e6937;
        let _e6946 = next[(0u + 32u)];
        collided[(0u + 32u)] = _e6946;
        let _e6955 = next[(0u + 33u)];
        collided[(0u + 33u)] = _e6955;
        let _e6964 = next[(0u + 34u)];
        collided[(0u + 34u)] = _e6964;
        let _e6973 = next[(0u + 35u)];
        collided[(0u + 35u)] = _e6973;
        let _e6982 = next[(0u + 36u)];
        collided[(0u + 36u)] = _e6982;
        let _e6991 = next[(0u + 37u)];
        collided[(0u + 37u)] = _e6991;
        let _e7000 = next[(0u + 38u)];
        collided[(0u + 38u)] = _e7000;
        let _e7009 = next[(0u + 39u)];
        collided[(0u + 39u)] = _e7009;
        let _e7018 = next[(0u + 40u)];
        collided[(0u + 40u)] = _e7018;
        let _e7027 = next[(0u + 41u)];
        collided[(0u + 41u)] = _e7027;
        let _e7036 = next[(0u + 42u)];
        collided[(0u + 42u)] = _e7036;
        let _e7045 = next[(0u + 43u)];
        collided[(0u + 43u)] = _e7045;
        let _e7054 = next[(0u + 44u)];
        collided[(0u + 44u)] = _e7054;
        let _e7063 = next[(0u + 45u)];
        collided[(0u + 45u)] = _e7063;
        let _e7072 = next[(0u + 46u)];
        collided[(0u + 46u)] = _e7072;
        let _e7081 = next[(0u + 47u)];
        collided[(0u + 47u)] = _e7081;
        let _e7090 = next[(0u + 48u)];
        collided[(0u + 48u)] = _e7090;
        let _e7099 = next[(0u + 49u)];
        collided[(0u + 49u)] = _e7099;
        let _e7108 = next[(0u + 50u)];
        collided[(0u + 50u)] = _e7108;
        let _e7117 = next[(0u + 51u)];
        collided[(0u + 51u)] = _e7117;
        let _e7126 = next[(0u + 52u)];
        collided[(0u + 52u)] = _e7126;
        let _e7135 = next[(0u + 53u)];
        collided[(0u + 53u)] = _e7135;
        let _e7144 = next[(0u + 54u)];
        collided[(0u + 54u)] = _e7144;
        let _e7153 = next[(0u + 55u)];
        collided[(0u + 55u)] = _e7153;
        let _e7162 = next[(0u + 56u)];
        collided[(0u + 56u)] = _e7162;
        let _e7171 = next[(0u + 57u)];
        collided[(0u + 57u)] = _e7171;
        let _e7180 = next[(0u + 58u)];
        collided[(0u + 58u)] = _e7180;
        let _e7189 = next[(0u + 59u)];
        collided[(0u + 59u)] = _e7189;
        let _e7198 = next[(0u + 60u)];
        collided[(0u + 60u)] = _e7198;
        let _e7207 = next[(0u + 61u)];
        collided[(0u + 61u)] = _e7207;
        let _e7216 = next[(0u + 62u)];
        collided[(0u + 62u)] = _e7216;
        let _e7225 = next[(0u + 63u)];
        collided[(0u + 63u)] = _e7225;
        let _e7234 = next[(0u + 64u)];
        collided[(0u + 64u)] = _e7234;
        let _e7243 = next[(0u + 65u)];
        collided[(0u + 65u)] = _e7243;
        let _e7252 = next[(0u + 66u)];
        collided[(0u + 66u)] = _e7252;
        let _e7261 = next[(0u + 67u)];
        collided[(0u + 67u)] = _e7261;
        let _e7270 = next[(0u + 68u)];
        collided[(0u + 68u)] = _e7270;
        let _e7279 = next[(0u + 69u)];
        collided[(0u + 69u)] = _e7279;
        let _e7288 = next[(0u + 70u)];
        collided[(0u + 70u)] = _e7288;
        let _e7297 = next[(0u + 71u)];
        collided[(0u + 71u)] = _e7297;
        let _e7306 = next[(0u + 72u)];
        collided[(0u + 72u)] = _e7306;
        let _e7315 = next[(0u + 73u)];
        collided[(0u + 73u)] = _e7315;
        let _e7324 = next[(0u + 74u)];
        collided[(0u + 74u)] = _e7324;
        let _e7333 = next[(0u + 75u)];
        collided[(0u + 75u)] = _e7333;
        let _e7342 = next[(0u + 76u)];
        collided[(0u + 76u)] = _e7342;
        let _e7351 = next[(0u + 77u)];
        collided[(0u + 77u)] = _e7351;
        let _e7360 = next[(0u + 78u)];
        collided[(0u + 78u)] = _e7360;
        let _e7369 = next[(0u + 79u)];
        collided[(0u + 79u)] = _e7369;
        let _e7378 = next[(0u + 80u)];
        collided[(0u + 80u)] = _e7378;
        let _e7387 = next[(0u + 81u)];
        collided[(0u + 81u)] = _e7387;
        let _e7396 = next[(0u + 82u)];
        collided[(0u + 82u)] = _e7396;
        let _e7405 = next[(0u + 83u)];
        collided[(0u + 83u)] = _e7405;
        let _e7414 = next[(0u + 84u)];
        collided[(0u + 84u)] = _e7414;
        let _e7423 = next[(0u + 85u)];
        collided[(0u + 85u)] = _e7423;
        let _e7432 = next[(0u + 86u)];
        collided[(0u + 86u)] = _e7432;
        let _e7441 = next[(0u + 87u)];
        collided[(0u + 87u)] = _e7441;
        let _e7450 = next[(0u + 88u)];
        collided[(0u + 88u)] = _e7450;
        let _e7459 = next[(0u + 89u)];
        collided[(0u + 89u)] = _e7459;
        let _e7468 = next[(0u + 90u)];
        collided[(0u + 90u)] = _e7468;
        let _e7477 = next[(0u + 91u)];
        collided[(0u + 91u)] = _e7477;
    }
    let _e7482 = u32(_e111);
    if (_e7482 == 0u) {
        let _e7487 = collided[0u];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[0u] = _e7487;
        let _e7494 = collided[(0u + 1u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 1u)] = _e7494;
        let _e7503 = collided[(0u + 2u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 2u)] = _e7503;
        let _e7512 = collided[(0u + 3u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 3u)] = _e7512;
        let _e7521 = collided[(0u + 4u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 4u)] = _e7521;
        let _e7530 = collided[(0u + 5u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 5u)] = _e7530;
        let _e7539 = collided[(0u + 6u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 6u)] = _e7539;
        let _e7548 = collided[(0u + 7u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 7u)] = _e7548;
        let _e7557 = collided[(0u + 8u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 8u)] = _e7557;
        let _e7566 = collided[(0u + 9u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 9u)] = _e7566;
        let _e7575 = collided[(0u + 10u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 10u)] = _e7575;
        let _e7584 = collided[(0u + 11u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 11u)] = _e7584;
        let _e7593 = collided[(0u + 12u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 12u)] = _e7593;
        let _e7602 = collided[(0u + 13u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 13u)] = _e7602;
        let _e7611 = collided[(0u + 14u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 14u)] = _e7611;
        let _e7620 = collided[(0u + 15u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 15u)] = _e7620;
        let _e7629 = collided[(0u + 16u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 16u)] = _e7629;
        let _e7638 = collided[(0u + 17u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 17u)] = _e7638;
        let _e7647 = collided[(0u + 18u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 18u)] = _e7647;
        let _e7656 = collided[(0u + 19u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 19u)] = _e7656;
        let _e7665 = collided[(0u + 20u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 20u)] = _e7665;
        let _e7674 = collided[(0u + 21u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 21u)] = _e7674;
        let _e7683 = collided[(0u + 22u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 22u)] = _e7683;
        let _e7692 = collided[(0u + 23u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 23u)] = _e7692;
        let _e7701 = collided[(0u + 24u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 24u)] = _e7701;
        let _e7710 = collided[(0u + 25u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 25u)] = _e7710;
        let _e7719 = collided[(0u + 26u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 26u)] = _e7719;
        let _e7728 = collided[(0u + 27u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 27u)] = _e7728;
        let _e7737 = collided[(0u + 28u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 28u)] = _e7737;
        let _e7746 = collided[(0u + 29u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 29u)] = _e7746;
        let _e7755 = collided[(0u + 30u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 30u)] = _e7755;
        let _e7764 = collided[(0u + 31u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 31u)] = _e7764;
        let _e7773 = collided[(0u + 32u)];
        let _e7779 = collided[(0u + 33u)];
        let _e7785 = collided[(0u + 34u)];
        let _e7791 = collided[(0u + 35u)];
        let _e7797 = collided[(0u + 36u)];
        let _e7803 = collided[(0u + 37u)];
        let _e7809 = collided[(0u + 38u)];
        let _e7815 = collided[(0u + 39u)];
        let _e7821 = collided[(0u + 40u)];
        let _e7827 = collided[(0u + 41u)];
        let _e7833 = collided[(0u + 42u)];
        let _e7839 = collided[(0u + 43u)];
        let _e7845 = collided[(0u + 44u)];
        let _e7851 = collided[(0u + 45u)];
        let _e7857 = collided[(0u + 46u)];
        let _e7863 = collided[(0u + 47u)];
        let _e7869 = collided[(0u + 48u)];
        let _e7875 = collided[(0u + 49u)];
        let _e7881 = collided[(0u + 50u)];
        let _e7887 = collided[(0u + 52u)];
        let _e7893 = collided[(0u + 53u)];
        let _e7899 = collided[(0u + 54u)];
        let _e7905 = collided[(0u + 55u)];
        let _e7908 = (0u + 56u);
        let _e7911 = collided[_e7908];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[0u] = _e7911;
        let _e7918 = collided[(_e7908 + 1u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 1u)] = _e7918;
        let _e7927 = collided[(_e7908 + 2u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 2u)] = _e7927;
        let _e7936 = collided[(_e7908 + 3u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 3u)] = _e7936;
        let _e7945 = collided[(_e7908 + 4u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 4u)] = _e7945;
        let _e7954 = collided[(_e7908 + 5u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 5u)] = _e7954;
        let _e7963 = collided[(_e7908 + 6u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 6u)] = _e7963;
        let _e7972 = collided[(0u + 63u)];
        let _e7974 = (0u + 64u);
        let _e7977 = collided[_e7974];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[0u] = _e7977;
        let _e7984 = collided[(_e7974 + 1u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 1u)] = _e7984;
        let _e7993 = collided[(_e7974 + 2u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 2u)] = _e7993;
        let _e8002 = collided[(_e7974 + 3u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 3u)] = _e8002;
        let _e8011 = collided[(_e7974 + 4u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 4u)] = _e8011;
        let _e8020 = collided[(_e7974 + 5u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 5u)] = _e8020;
        let _e8029 = collided[(_e7974 + 6u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 6u)] = _e8029;
        let _e8038 = collided[(_e7974 + 7u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 7u)] = _e8038;
        let _e8047 = collided[(_e7974 + 8u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 8u)] = _e8047;
        let _e8056 = collided[(_e7974 + 9u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 9u)] = _e8056;
        let _e8065 = collided[(_e7974 + 10u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 10u)] = _e8065;
        let _e8074 = collided[(_e7974 + 11u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 11u)] = _e8074;
        let _e8083 = collided[(_e7974 + 12u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 12u)] = _e8083;
        let _e8092 = collided[(_e7974 + 13u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 13u)] = _e8092;
        let _e8101 = collided[(_e7974 + 14u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 14u)] = _e8101;
        let _e8110 = collided[(_e7974 + 15u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 15u)] = _e8110;
        let _e8119 = collided[(_e7974 + 16u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 16u)] = _e8119;
        let _e8128 = collided[(_e7974 + 17u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 17u)] = _e8128;
        let _e8137 = collided[(_e7974 + 18u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 18u)] = _e8137;
        let _e8146 = collided[(_e7974 + 19u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 19u)] = _e8146;
        let _e8155 = collided[(_e7974 + 20u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 20u)] = _e8155;
        let _e8164 = collided[(_e7974 + 21u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 21u)] = _e8164;
        let _e8173 = collided[(_e7974 + 22u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 22u)] = _e8173;
        let _e8182 = collided[(_e7974 + 23u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 23u)] = _e8182;
        let _e8191 = collided[(_e7974 + 24u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 24u)] = _e8191;
        let _e8200 = collided[(0u + 89u)];
        let _e8205 = collided[(0u + 90u)];
        let _e8210 = collided[(0u + 91u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_5_u002e_0_ = bitcast<f32>(_e7773);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e7779);
        body_u002e_sroa_u002e_5_u002e_0_ = true;
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_0_ = bitcast<f32>(_e7785);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e7809);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_10_u002e_0_ = bitcast<f32>(_e7815);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_0_ = bitcast<f32>(_e7821);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_0_ = bitcast<f32>(_e7827);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_0_ = bitcast<f32>(_e7833);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_14_u002e_0_ = bitcast<f32>(_e7839);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_0_ = bitcast<f32>(_e7845);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_16_u002e_0_ = bitcast<f32>(_e7851);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_0_ = bitcast<f32>(_e7857);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_18_u002e_0_ = bitcast<f32>(_e7863);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_0_ = bitcast<f32>(_e7869);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_20_u002e_0_ = bitcast<f32>(_e7875);
        _0_ = bitcast<f32>(_e7881);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_0_ = bitcast<f32>(_e7887);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_0_ = bitcast<f32>(_e7893);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_0_ = bitcast<f32>(_e7899);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_26_u002e_0_ = bitcast<f32>(_e7905);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_28_u002e_0_ = _e7972;
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_0_ = _e8200;
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_31_u002e_0_ = _e8205;
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_32_u002e_0_ = _e8210;
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e7791);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_ = bitcast<f32>(_e7797);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_ = bitcast<f32>(_e7803);
    } else {
        let _e8244 = collided[(0u + 32u)];
        let _e8245 = bitcast<f32>(_e8244);
        let _e8250 = collided[(0u + 33u)];
        let _e8251 = bitcast<f32>(_e8250);
        let _e8256 = collided[(0u + 34u)];
        let _e8257 = bitcast<f32>(_e8256);
        let _e8262 = collided[(0u + 35u)];
        let _e8263 = bitcast<f32>(_e8262);
        let _e8268 = collided[(0u + 36u)];
        let _e8269 = bitcast<f32>(_e8268);
        let _e8274 = collided[(0u + 37u)];
        let _e8275 = bitcast<f32>(_e8274);
        let _e8280 = collided[(0u + 39u)];
        let _e8281 = bitcast<f32>(_e8280);
        let _e8283 = (0u + 38u);
        if (_e8281 > 0f) {
            let _e8288 = collided[_e8283];
            _0_u002e_sroa_u002e_0_u002e_0_ = clamp((bitcast<f32>(_e8288) / _e8281), 0f, 1f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e8298 = _0_u002e_sroa_u002e_0_u002e_0_;
        let _e8305 = collided[(0u + 88u)];
        let _e8307 = u32(bitcast<f32>(_e8305));
        let _e8312 = collided[(0u + 40u)];
        let _e8313 = bitcast<f32>(_e8312);
        let _e8318 = collided[(0u + 42u)];
        let _e8319 = bitcast<f32>(_e8318);
        let _e8324 = collided[(0u + 43u)];
        let _e8325 = bitcast<f32>(_e8324);
        let _e8330 = collided[(0u + 44u)];
        let _e8331 = bitcast<f32>(_e8330);
        let _e8336 = collided[(0u + 45u)];
        let _e8337 = bitcast<f32>(_e8336);
        if (_e8307 == 0u) {
            _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e8337;
            _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e8331;
            _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e8325;
            _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e8319;
            _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e8313;
            _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
        } else {
            _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_time_u002e_sroa_u002e_0_u002e_061_ = 0f;
            _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_index_u002e_sroa_u002e_0_u002e_060_ = 0u;
            _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_059_ = _e8313;
            _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_058_ = _e8319;
            _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_057_ = _e8325;
            _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_056_ = _e8331;
            _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_055_ = _e8337;
            loop {
                let _e8403 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_time_u002e_sroa_u002e_0_u002e_061_;
                let _e8405 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_index_u002e_sroa_u002e_0_u002e_060_;
                let _e8407 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_059_;
                let _e8409 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_058_;
                let _e8411 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_057_;
                let _e8413 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_056_;
                let _e8415 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_055_;
                switch _e8405 {
                    case 0u: {
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 69u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 68u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 67u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 66u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 65u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 64u);
                    }
                    case 1u: {
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 75u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 74u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 73u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 72u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 71u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 70u);
                    }
                    case 2u: {
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 81u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 80u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 79u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 78u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 77u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 76u);
                    }
                    default: {
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 87u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 86u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 85u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 84u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 83u);
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 82u);
                    }
                }
                let _e8441 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in;
                let _e8443 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in;
                let _e8445 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in;
                let _e8447 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in;
                let _e8449 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in;
                let _e8451 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in;
                let _e8454 = collided[_e8451];
                let _e8455 = bitcast<f32>(_e8454);
                out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_0_u002e_0_ = _e8455;
                let _e8459 = collided[_e8449];
                let _e8460 = bitcast<f32>(_e8459);
                let _e8463 = collided[_e8447];
                let _e8464 = bitcast<f32>(_e8463);
                let _e8467 = collided[_e8445];
                let _e8468 = bitcast<f32>(_e8467);
                let _e8471 = collided[_e8443];
                let _e8472 = bitcast<f32>(_e8471);
                let _e8475 = collided[_e8441];
                let _e8476 = bitcast<f32>(_e8475);
                if !((_e8298 <= _e8455)) {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_1_ = _e8476;
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_1_ = _e8472;
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_1_ = _e8468;
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_1_ = _e8464;
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_1_ = _e8460;
                } else {
                    let _e8484 = (_e8455 - _e8403);
                    if (_e8484 > 0f) {
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_local_u002e_sroa_u002e_0_u002e_0_ = clamp(((_e8298 - _e8403) / _e8484), 0f, 1f);
                    } else {
                        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_local_u002e_sroa_u002e_0_u002e_0_ = 1f;
                    }
                    let _e8496 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_local_u002e_sroa_u002e_0_u002e_0_;
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_1_ = mix(_e8415, _e8476, _e8496);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_1_ = mix(_e8413, _e8472, _e8496);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_1_ = mix(_e8411, _e8468, _e8496);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_1_ = mix(_e8409, _e8464, _e8496);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_1_ = mix(_e8407, _e8460, _e8496);
                }
                let _e8508 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_1_ = _e8508;
                let _e8511 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_1_ = _e8511;
                let _e8514 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_1_ = _e8514;
                let _e8517 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_1_ = _e8517;
                let _e8520 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_1_ = _e8520;
                let _e8523 = (_e8405 + 1u);
                if (_e8523 == _e8307) {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e8508;
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e8511;
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e8514;
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e8517;
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e8520;
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e8455;
                    break;
                } else {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_time_u002e_sroa_u002e_0_u002e_061_ = _e8455;
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_index_u002e_sroa_u002e_0_u002e_060_ = _e8523;
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_059_ = _e8520;
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_058_ = _e8517;
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_057_ = _e8514;
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_056_ = _e8511;
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_055_ = _e8508;
                    continue;
                }
            }
        }
        let _e8583 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e8585 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e8587 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e8589 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e8591 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e8593 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e8595 = (1f - _e8593);
        if (_e8595 > 0f) {
            _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_local1_u002e_sroa_u002e_0_u002e_0_ = clamp(((_e8298 - _e8593) / _e8595), 0f, 1f);
        } else {
            _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_local1_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        let _e8607 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_local1_u002e_sroa_u002e_0_u002e_0_;
        let _e8612 = collided[(0u + 41u)];
        let _e8619 = collided[(0u + 46u)];
        let _e8626 = collided[(0u + 47u)];
        let _e8633 = collided[(0u + 48u)];
        let _e8640 = collided[(0u + 49u)];
        _2_[0u] = bitcast<u32>(mix(_e8591, bitcast<f32>(_e8612), _e8607));
        _2_[(0u + 1u)] = bitcast<u32>(mix(_e8589, bitcast<f32>(_e8619), _e8607));
        _2_[(0u + 2u)] = bitcast<u32>(mix(_e8587, bitcast<f32>(_e8626), _e8607));
        _2_[(0u + 3u)] = bitcast<u32>(mix(_e8585, bitcast<f32>(_e8633), _e8607));
        _2_[(0u + 4u)] = bitcast<u32>(mix(_e8583, bitcast<f32>(_e8640), _e8607));
        let _e8668 = _2_[0u];
        let _e8669 = bitcast<f32>(_e8668);
        if (_e142 == 0u) {
            position_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e8245;
            position_u002e_sroa_u002e_8_u002e_0_u002e_lcssa = _e8251;
            position_u002e_sroa_u002e_10_u002e_0_u002e_lcssa = _e8257;
            velocity_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e8263;
            velocity_u002e_sroa_u002e_7_u002e_0_u002e_lcssa = _e8269;
            velocity_u002e_sroa_u002e_10_u002e_0_u002e_lcssa = _e8275;
            lifetime_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e8281;
            hit_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = true;
        } else {
            let _e8682 = (1f - _e119);
            hit_u002e_sroa_u002e_0_u002e_0_ = 0f;
            index_u002e_sroa_u002e_0_u002e_0_ = 0u;
            lifetime_u002e_sroa_u002e_0_u002e_0_ = _e8281;
            velocity_u002e_sroa_u002e_10_ = _e8275;
            velocity_u002e_sroa_u002e_7_ = _e8269;
            velocity_u002e_sroa_u002e_0_ = _e8263;
            position_u002e_sroa_u002e_10_ = _e8257;
            position_u002e_sroa_u002e_8_ = _e8251;
            position_u002e_sroa_u002e_0_ = _e8245;
            loop {
                let _e8695 = hit_u002e_sroa_u002e_0_u002e_0_;
                let _e8697 = index_u002e_sroa_u002e_0_u002e_0_;
                let _e8699 = lifetime_u002e_sroa_u002e_0_u002e_0_;
                let _e8701 = velocity_u002e_sroa_u002e_10_;
                let _e8703 = velocity_u002e_sroa_u002e_7_;
                let _e8705 = velocity_u002e_sroa_u002e_0_;
                let _e8707 = position_u002e_sroa_u002e_10_;
                let _e8709 = position_u002e_sroa_u002e_8_;
                let _e8711 = position_u002e_sroa_u002e_0_;
                let _e8713 = (_e8697 * 12u);
                let _e8716 = storage_0_10_[_e8713];
                let _e8721 = storage_0_10_[(_e8713 | 1u)];
                let _e8726 = storage_0_10_[(_e8713 | 2u)];
                let _e8731 = storage_0_10_[(_e8713 | 3u)];
                let _e8736 = storage_0_10_[(_e8713 + 4u)];
                let _e8741 = storage_0_10_[(_e8713 + 5u)];
                let _e8746 = storage_0_10_[(_e8713 + 6u)];
                let _e8751 = storage_0_10_[(_e8713 + 7u)];
                let _e8757 = storage_0_10_[(_e8713 + 8u)];
                let _e8762 = storage_0_10_[(_e8713 + 9u)];
                let _e8767 = storage_0_10_[(_e8713 + 10u)];
                let _e8772 = storage_0_10_[(_e8713 + 11u)];
                switch u32(_e8751) {
                    case 1u: {
                        let _e8773 = (_e8711 - _e8716);
                        let _e8774 = (_e8709 - _e8721);
                        let _e8775 = (_e8707 - _e8726);
                        let _e8778 = dot(vec3<f32>(_e8773, _e8774, _e8775), vec3<f32>(_e8773, _e8774, _e8775));
                        let _e8779 = (_e8669 + _e8731);
                        if (_e8778 < (_e8779 * _e8779)) {
                            if ((((_e8773 * _e8773) + (_e8774 * _e8774)) + (_e8775 * _e8775)) > 0.000000000001f) {
                                _12_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e8773, _e8774, _e8775)).x;
                                _12_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e8773, _e8774, _e8775)).y;
                                _12_u002e_sroa_u002e_10_u002e_0_ = normalize(vec3<f32>(_e8773, _e8774, _e8775)).z;
                            } else {
                                _12_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                _12_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                _12_u002e_sroa_u002e_10_u002e_0_ = 0f;
                            }
                            let _e8809 = _12_u002e_sroa_u002e_0_u002e_0_;
                            let _e8811 = _12_u002e_sroa_u002e_7_u002e_0_;
                            let _e8813 = _12_u002e_sroa_u002e_10_u002e_0_;
                            let _e8820 = ((((_e8809 * _e8809) + (_e8811 * _e8811)) + (_e8813 * _e8813)) > 0f);
                            contact_u002e_sroa_u002e_20_u002e_4_ = (_e8779 - sqrt(_e8778));
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_ = select(0f, _e8809, _e8820);
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_ = select(1f, _e8811, _e8820);
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_ = select(0f, _e8813, _e8820);
                            let _e8833 = contact_u002e_sroa_u002e_20_u002e_4_;
                            let _e8835 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_;
                            let _e8837 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_;
                            let _e8839 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_;
                            switch _e7482 {
                                case 1u: {
                                    let _e8842 = collided[_e8283];
                                    position_u002e_sroa_u002e_0_u002e_1_ = _e8711;
                                    position_u002e_sroa_u002e_8_u002e_1_ = _e8709;
                                    position_u002e_sroa_u002e_10_u002e_1_ = _e8707;
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = _e8705;
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = _e8703;
                                    velocity_u002e_sroa_u002e_10_u002e_1_ = _e8701;
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e8842);
                                    hit_u002e_sroa_u002e_0_u002e_1_ = 1f;
                                }
                                case 2u: {
                                    let _e8854 = min(_e8833, 1f);
                                    let _e8858 = (_e8711 + (_e8835 * _e8854));
                                    let _e8859 = (_e8709 + (_e8854 * _e8837));
                                    let _e8860 = (_e8707 + (_e8854 * _e8839));
                                    let _e8863 = dot(vec3<f32>(_e8705, _e8703, _e8701), vec3<f32>(_e8835, _e8837, _e8839));
                                    if (_e8863 < 0f) {
                                        let _e8875 = (_e115 * _e8863);
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e8858;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e8859;
                                        position_u002e_sroa_u002e_10_u002e_1_ = _e8860;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = ((_e8682 * (_e8705 - (_e8835 * _e8863))) - (_e8835 * _e8875));
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = ((_e8682 * (_e8703 - (_e8837 * _e8863))) - (_e8837 * _e8875));
                                        velocity_u002e_sroa_u002e_10_u002e_1_ = ((_e8682 * (_e8701 - (_e8839 * _e8863))) - (_e8839 * _e8875));
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e8699;
                                        hit_u002e_sroa_u002e_0_u002e_1_ = 1f;
                                    } else {
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e8858;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e8859;
                                        position_u002e_sroa_u002e_10_u002e_1_ = _e8860;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = _e8705;
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = _e8703;
                                        velocity_u002e_sroa_u002e_10_u002e_1_ = _e8701;
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e8699;
                                        hit_u002e_sroa_u002e_0_u002e_1_ = 1f;
                                    }
                                }
                                default: {
                                    position_u002e_sroa_u002e_0_u002e_1_ = _e8711;
                                    position_u002e_sroa_u002e_8_u002e_1_ = _e8709;
                                    position_u002e_sroa_u002e_10_u002e_1_ = _e8707;
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = _e8705;
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = _e8703;
                                    velocity_u002e_sroa_u002e_10_u002e_1_ = _e8701;
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = _e8699;
                                    hit_u002e_sroa_u002e_0_u002e_1_ = 1f;
                                }
                            }
                        } else {
                            position_u002e_sroa_u002e_0_u002e_1_ = _e8711;
                            position_u002e_sroa_u002e_8_u002e_1_ = _e8709;
                            position_u002e_sroa_u002e_10_u002e_1_ = _e8707;
                            velocity_u002e_sroa_u002e_0_u002e_1_ = _e8705;
                            velocity_u002e_sroa_u002e_7_u002e_1_ = _e8703;
                            velocity_u002e_sroa_u002e_10_u002e_1_ = _e8701;
                            lifetime_u002e_sroa_u002e_0_u002e_1_ = _e8699;
                            hit_u002e_sroa_u002e_0_u002e_1_ = _e8695;
                        }
                    }
                    case 2u: {
                        let _e8917 = (_e8711 - _e8716);
                        let _e8918 = (_e8709 - _e8721);
                        let _e8919 = (_e8707 - _e8726);
                        let _e8920 = -(_e8757);
                        let _e8921 = -(_e8762);
                        let _e8922 = -(_e8767);
                        let _e8936 = (cross(vec3<f32>(_e8920, _e8921, _e8922), vec3<f32>(_e8917, _e8918, _e8919)).x * 2f);
                        let _e8938 = (cross(vec3<f32>(_e8920, _e8921, _e8922), vec3<f32>(_e8917, _e8918, _e8919)).y * 2f);
                        let _e8940 = (cross(vec3<f32>(_e8920, _e8921, _e8922), vec3<f32>(_e8917, _e8918, _e8919)).z * 2f);
                        let _e8959 = ((_e8917 + (_e8772 * _e8936)) + cross(vec3<f32>(_e8920, _e8921, _e8922), vec3<f32>(_e8936, _e8938, _e8940)).x);
                        let _e8960 = ((_e8918 + (_e8772 * _e8938)) + cross(vec3<f32>(_e8920, _e8921, _e8922), vec3<f32>(_e8936, _e8938, _e8940)).y);
                        let _e8961 = ((_e8919 + (_e8772 * _e8940)) + cross(vec3<f32>(_e8920, _e8921, _e8922), vec3<f32>(_e8936, _e8938, _e8940)).z);
                        let _e8968 = (_e8959 - clamp(_e8959, -(_e8736), _e8736));
                        let _e8969 = (_e8960 - clamp(_e8960, -(_e8741), _e8741));
                        let _e8970 = (_e8961 - clamp(_e8961, -(_e8746), _e8746));
                        let _e8973 = dot(vec3<f32>(_e8968, _e8969, _e8970), vec3<f32>(_e8968, _e8969, _e8970));
                        if (_e8973 > 0f) {
                            let _e8976 = sqrt(_e8973);
                            if (_e8976 < _e8669) {
                                let _e8979 = (1f / _e8976);
                                let _e8980 = (_e8968 * _e8979);
                                let _e8981 = (_e8969 * _e8979);
                                let _e8982 = (_e8970 * _e8979);
                                let _e8996 = (cross(vec3<f32>(_e8757, _e8762, _e8767), vec3<f32>(_e8980, _e8981, _e8982)).x * 2f);
                                let _e8998 = (cross(vec3<f32>(_e8757, _e8762, _e8767), vec3<f32>(_e8980, _e8981, _e8982)).y * 2f);
                                let _e9000 = (cross(vec3<f32>(_e8757, _e8762, _e8767), vec3<f32>(_e8980, _e8981, _e8982)).z * 2f);
                                contact_u002e_sroa_u002e_20_u002e_4_ = (_e8669 - _e8976);
                                contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_ = ((_e8980 + (_e8772 * _e8996)) + cross(vec3<f32>(_e8757, _e8762, _e8767), vec3<f32>(_e8996, _e8998, _e9000)).x);
                                contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_ = ((_e8981 + (_e8772 * _e8998)) + cross(vec3<f32>(_e8757, _e8762, _e8767), vec3<f32>(_e8996, _e8998, _e9000)).y);
                                contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_ = ((_e8982 + (_e8772 * _e9000)) + cross(vec3<f32>(_e8757, _e8762, _e8767), vec3<f32>(_e8996, _e8998, _e9000)).z);
                                let _e9028 = contact_u002e_sroa_u002e_20_u002e_4_;
                                let _e9030 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_;
                                let _e9032 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_;
                                let _e9034 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_;
                                switch _e7482 {
                                    case 1u: {
                                        let _e9037 = collided[_e8283];
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e8711;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e8709;
                                        position_u002e_sroa_u002e_10_u002e_1_ = _e8707;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = _e8705;
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = _e8703;
                                        velocity_u002e_sroa_u002e_10_u002e_1_ = _e8701;
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e9037);
                                        hit_u002e_sroa_u002e_0_u002e_1_ = 1f;
                                    }
                                    case 2u: {
                                        let _e9049 = min(_e9028, 1f);
                                        let _e9053 = (_e8711 + (_e9030 * _e9049));
                                        let _e9054 = (_e8709 + (_e9049 * _e9032));
                                        let _e9055 = (_e8707 + (_e9049 * _e9034));
                                        let _e9058 = dot(vec3<f32>(_e8705, _e8703, _e8701), vec3<f32>(_e9030, _e9032, _e9034));
                                        if (_e9058 < 0f) {
                                            let _e9070 = (_e115 * _e9058);
                                            position_u002e_sroa_u002e_0_u002e_1_ = _e9053;
                                            position_u002e_sroa_u002e_8_u002e_1_ = _e9054;
                                            position_u002e_sroa_u002e_10_u002e_1_ = _e9055;
                                            velocity_u002e_sroa_u002e_0_u002e_1_ = ((_e8682 * (_e8705 - (_e9030 * _e9058))) - (_e9030 * _e9070));
                                            velocity_u002e_sroa_u002e_7_u002e_1_ = ((_e8682 * (_e8703 - (_e9032 * _e9058))) - (_e9032 * _e9070));
                                            velocity_u002e_sroa_u002e_10_u002e_1_ = ((_e8682 * (_e8701 - (_e9034 * _e9058))) - (_e9034 * _e9070));
                                            lifetime_u002e_sroa_u002e_0_u002e_1_ = _e8699;
                                            hit_u002e_sroa_u002e_0_u002e_1_ = 1f;
                                        } else {
                                            position_u002e_sroa_u002e_0_u002e_1_ = _e9053;
                                            position_u002e_sroa_u002e_8_u002e_1_ = _e9054;
                                            position_u002e_sroa_u002e_10_u002e_1_ = _e9055;
                                            velocity_u002e_sroa_u002e_0_u002e_1_ = _e8705;
                                            velocity_u002e_sroa_u002e_7_u002e_1_ = _e8703;
                                            velocity_u002e_sroa_u002e_10_u002e_1_ = _e8701;
                                            lifetime_u002e_sroa_u002e_0_u002e_1_ = _e8699;
                                            hit_u002e_sroa_u002e_0_u002e_1_ = 1f;
                                        }
                                    }
                                    default: {
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e8711;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e8709;
                                        position_u002e_sroa_u002e_10_u002e_1_ = _e8707;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = _e8705;
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = _e8703;
                                        velocity_u002e_sroa_u002e_10_u002e_1_ = _e8701;
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e8699;
                                        hit_u002e_sroa_u002e_0_u002e_1_ = 1f;
                                    }
                                }
                            } else {
                                position_u002e_sroa_u002e_0_u002e_1_ = _e8711;
                                position_u002e_sroa_u002e_8_u002e_1_ = _e8709;
                                position_u002e_sroa_u002e_10_u002e_1_ = _e8707;
                                velocity_u002e_sroa_u002e_0_u002e_1_ = _e8705;
                                velocity_u002e_sroa_u002e_7_u002e_1_ = _e8703;
                                velocity_u002e_sroa_u002e_10_u002e_1_ = _e8701;
                                lifetime_u002e_sroa_u002e_0_u002e_1_ = _e8699;
                                hit_u002e_sroa_u002e_0_u002e_1_ = _e8695;
                            }
                        } else {
                            let _e9113 = (_e8736 - abs(_e8959));
                            let _e9115 = (_e8741 - abs(_e8960));
                            let _e9117 = (_e8746 - abs(_e8961));
                            let _e9118 = (_e9115 < _e9113);
                            let _e9122 = select(_e9113, _e9115, _e9118);
                            let _e9123 = (_e9117 < _e9122);
                            switch select(select(0u, 1u, _e9118), 2u, _e9123) {
                                case 1u: {
                                    normal_local_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                    normal_local_u002e_sroa_u002e_7_u002e_0_ = select(1f, -1f, (_e8960 < 0f));
                                    normal_local_u002e_sroa_u002e_11_u002e_0_ = 0f;
                                }
                                case 2u: {
                                    normal_local_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                    normal_local_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                    normal_local_u002e_sroa_u002e_11_u002e_0_ = select(1f, -1f, (_e8961 < 0f));
                                }
                                default: {
                                    normal_local_u002e_sroa_u002e_0_u002e_0_ = select(1f, -1f, (_e8959 < 0f));
                                    normal_local_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                    normal_local_u002e_sroa_u002e_11_u002e_0_ = 0f;
                                }
                            }
                            let _e9158 = normal_local_u002e_sroa_u002e_0_u002e_0_;
                            let _e9160 = normal_local_u002e_sroa_u002e_7_u002e_0_;
                            let _e9162 = normal_local_u002e_sroa_u002e_11_u002e_0_;
                            let _e9176 = (cross(vec3<f32>(_e8757, _e8762, _e8767), vec3<f32>(_e9158, _e9160, _e9162)).x * 2f);
                            let _e9178 = (cross(vec3<f32>(_e8757, _e8762, _e8767), vec3<f32>(_e9158, _e9160, _e9162)).y * 2f);
                            let _e9180 = (cross(vec3<f32>(_e8757, _e8762, _e8767), vec3<f32>(_e9158, _e9160, _e9162)).z * 2f);
                            contact_u002e_sroa_u002e_20_u002e_4_ = (_e8669 + select(_e9122, _e9117, _e9123));
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_ = ((_e9158 + (_e8772 * _e9176)) + cross(vec3<f32>(_e8757, _e8762, _e8767), vec3<f32>(_e9176, _e9178, _e9180)).x);
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_ = ((_e9160 + (_e8772 * _e9178)) + cross(vec3<f32>(_e8757, _e8762, _e8767), vec3<f32>(_e9176, _e9178, _e9180)).y);
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_ = ((_e9162 + (_e8772 * _e9180)) + cross(vec3<f32>(_e8757, _e8762, _e8767), vec3<f32>(_e9176, _e9178, _e9180)).z);
                            let _e9208 = contact_u002e_sroa_u002e_20_u002e_4_;
                            let _e9210 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_;
                            let _e9212 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_;
                            let _e9214 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_;
                            switch _e7482 {
                                case 1u: {
                                    let _e9217 = collided[_e8283];
                                    position_u002e_sroa_u002e_0_u002e_1_ = _e8711;
                                    position_u002e_sroa_u002e_8_u002e_1_ = _e8709;
                                    position_u002e_sroa_u002e_10_u002e_1_ = _e8707;
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = _e8705;
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = _e8703;
                                    velocity_u002e_sroa_u002e_10_u002e_1_ = _e8701;
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e9217);
                                    hit_u002e_sroa_u002e_0_u002e_1_ = 1f;
                                }
                                case 2u: {
                                    let _e9229 = min(_e9208, 1f);
                                    let _e9233 = (_e8711 + (_e9210 * _e9229));
                                    let _e9234 = (_e8709 + (_e9229 * _e9212));
                                    let _e9235 = (_e8707 + (_e9229 * _e9214));
                                    let _e9238 = dot(vec3<f32>(_e8705, _e8703, _e8701), vec3<f32>(_e9210, _e9212, _e9214));
                                    if (_e9238 < 0f) {
                                        let _e9250 = (_e115 * _e9238);
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e9233;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e9234;
                                        position_u002e_sroa_u002e_10_u002e_1_ = _e9235;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = ((_e8682 * (_e8705 - (_e9210 * _e9238))) - (_e9210 * _e9250));
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = ((_e8682 * (_e8703 - (_e9212 * _e9238))) - (_e9212 * _e9250));
                                        velocity_u002e_sroa_u002e_10_u002e_1_ = ((_e8682 * (_e8701 - (_e9214 * _e9238))) - (_e9214 * _e9250));
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e8699;
                                        hit_u002e_sroa_u002e_0_u002e_1_ = 1f;
                                    } else {
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e9233;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e9234;
                                        position_u002e_sroa_u002e_10_u002e_1_ = _e9235;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = _e8705;
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = _e8703;
                                        velocity_u002e_sroa_u002e_10_u002e_1_ = _e8701;
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e8699;
                                        hit_u002e_sroa_u002e_0_u002e_1_ = 1f;
                                    }
                                }
                                default: {
                                    position_u002e_sroa_u002e_0_u002e_1_ = _e8711;
                                    position_u002e_sroa_u002e_8_u002e_1_ = _e8709;
                                    position_u002e_sroa_u002e_10_u002e_1_ = _e8707;
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = _e8705;
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = _e8703;
                                    velocity_u002e_sroa_u002e_10_u002e_1_ = _e8701;
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = _e8699;
                                    hit_u002e_sroa_u002e_0_u002e_1_ = 1f;
                                }
                            }
                        }
                    }
                    case 3u: {
                        if ((((_e8736 * _e8736) + (_e8741 * _e8741)) + (_e8746 * _e8746)) > 0.000000000001f) {
                            normal_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e8736, _e8741, _e8746)).x;
                            normal_u002e_sroa_u002e_9_u002e_0_ = normalize(vec3<f32>(_e8736, _e8741, _e8746)).y;
                            normal_u002e_sroa_u002e_12_u002e_0_ = normalize(vec3<f32>(_e8736, _e8741, _e8746)).z;
                        } else {
                            normal_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            normal_u002e_sroa_u002e_9_u002e_0_ = 0f;
                            normal_u002e_sroa_u002e_12_u002e_0_ = 0f;
                        }
                        let _e9310 = normal_u002e_sroa_u002e_0_u002e_0_;
                        let _e9312 = normal_u002e_sroa_u002e_9_u002e_0_;
                        let _e9314 = normal_u002e_sroa_u002e_12_u002e_0_;
                        let _e9321 = ((((_e9310 * _e9310) + (_e9312 * _e9312)) + (_e9314 * _e9314)) > 0f);
                        let _e9323 = select(0f, _e9310, _e9321);
                        let _e9325 = select(1f, _e9312, _e9321);
                        let _e9327 = select(0f, _e9314, _e9321);
                        let _e9333 = dot(vec3<f32>((_e8711 - _e8716), (_e8709 - _e8721), (_e8707 - _e8726)), vec3<f32>(_e9323, _e9325, _e9327));
                        if (_e9333 < _e8669) {
                            contact_u002e_sroa_u002e_20_u002e_4_ = (_e8669 - _e9333);
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_ = _e9323;
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_ = _e9325;
                            contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_ = _e9327;
                            let _e9341 = contact_u002e_sroa_u002e_20_u002e_4_;
                            let _e9343 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_0_u002e_4_;
                            let _e9345 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_11_u002e_4_;
                            let _e9347 = contact_u002e_sroa_u002e_11_u002e_sroa_u002e_12_u002e_4_;
                            switch _e7482 {
                                case 1u: {
                                    let _e9350 = collided[_e8283];
                                    position_u002e_sroa_u002e_0_u002e_1_ = _e8711;
                                    position_u002e_sroa_u002e_8_u002e_1_ = _e8709;
                                    position_u002e_sroa_u002e_10_u002e_1_ = _e8707;
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = _e8705;
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = _e8703;
                                    velocity_u002e_sroa_u002e_10_u002e_1_ = _e8701;
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e9350);
                                    hit_u002e_sroa_u002e_0_u002e_1_ = 1f;
                                }
                                case 2u: {
                                    let _e9362 = min(_e9341, 1f);
                                    let _e9366 = (_e8711 + (_e9343 * _e9362));
                                    let _e9367 = (_e8709 + (_e9362 * _e9345));
                                    let _e9368 = (_e8707 + (_e9362 * _e9347));
                                    let _e9371 = dot(vec3<f32>(_e8705, _e8703, _e8701), vec3<f32>(_e9343, _e9345, _e9347));
                                    if (_e9371 < 0f) {
                                        let _e9383 = (_e115 * _e9371);
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e9366;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e9367;
                                        position_u002e_sroa_u002e_10_u002e_1_ = _e9368;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = ((_e8682 * (_e8705 - (_e9343 * _e9371))) - (_e9343 * _e9383));
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = ((_e8682 * (_e8703 - (_e9345 * _e9371))) - (_e9345 * _e9383));
                                        velocity_u002e_sroa_u002e_10_u002e_1_ = ((_e8682 * (_e8701 - (_e9347 * _e9371))) - (_e9347 * _e9383));
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e8699;
                                        hit_u002e_sroa_u002e_0_u002e_1_ = 1f;
                                    } else {
                                        position_u002e_sroa_u002e_0_u002e_1_ = _e9366;
                                        position_u002e_sroa_u002e_8_u002e_1_ = _e9367;
                                        position_u002e_sroa_u002e_10_u002e_1_ = _e9368;
                                        velocity_u002e_sroa_u002e_0_u002e_1_ = _e8705;
                                        velocity_u002e_sroa_u002e_7_u002e_1_ = _e8703;
                                        velocity_u002e_sroa_u002e_10_u002e_1_ = _e8701;
                                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e8699;
                                        hit_u002e_sroa_u002e_0_u002e_1_ = 1f;
                                    }
                                }
                                default: {
                                    position_u002e_sroa_u002e_0_u002e_1_ = _e8711;
                                    position_u002e_sroa_u002e_8_u002e_1_ = _e8709;
                                    position_u002e_sroa_u002e_10_u002e_1_ = _e8707;
                                    velocity_u002e_sroa_u002e_0_u002e_1_ = _e8705;
                                    velocity_u002e_sroa_u002e_7_u002e_1_ = _e8703;
                                    velocity_u002e_sroa_u002e_10_u002e_1_ = _e8701;
                                    lifetime_u002e_sroa_u002e_0_u002e_1_ = _e8699;
                                    hit_u002e_sroa_u002e_0_u002e_1_ = 1f;
                                }
                            }
                        } else {
                            position_u002e_sroa_u002e_0_u002e_1_ = _e8711;
                            position_u002e_sroa_u002e_8_u002e_1_ = _e8709;
                            position_u002e_sroa_u002e_10_u002e_1_ = _e8707;
                            velocity_u002e_sroa_u002e_0_u002e_1_ = _e8705;
                            velocity_u002e_sroa_u002e_7_u002e_1_ = _e8703;
                            velocity_u002e_sroa_u002e_10_u002e_1_ = _e8701;
                            lifetime_u002e_sroa_u002e_0_u002e_1_ = _e8699;
                            hit_u002e_sroa_u002e_0_u002e_1_ = _e8695;
                        }
                    }
                    default: {
                        position_u002e_sroa_u002e_0_u002e_1_ = _e8711;
                        position_u002e_sroa_u002e_8_u002e_1_ = _e8709;
                        position_u002e_sroa_u002e_10_u002e_1_ = _e8707;
                        velocity_u002e_sroa_u002e_0_u002e_1_ = _e8705;
                        velocity_u002e_sroa_u002e_7_u002e_1_ = _e8703;
                        velocity_u002e_sroa_u002e_10_u002e_1_ = _e8701;
                        lifetime_u002e_sroa_u002e_0_u002e_1_ = _e8699;
                        hit_u002e_sroa_u002e_0_u002e_1_ = _e8695;
                    }
                }
                let _e9434 = position_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_position_u002e_sroa_u002e_0_u002e_1_ = _e9434;
                let _e9437 = position_u002e_sroa_u002e_8_u002e_1_;
                out_u002e_position_u002e_sroa_u002e_8_u002e_1_ = _e9437;
                let _e9440 = position_u002e_sroa_u002e_10_u002e_1_;
                out_u002e_position_u002e_sroa_u002e_10_u002e_1_ = _e9440;
                let _e9443 = velocity_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_velocity_u002e_sroa_u002e_0_u002e_1_ = _e9443;
                let _e9446 = velocity_u002e_sroa_u002e_7_u002e_1_;
                out_u002e_velocity_u002e_sroa_u002e_7_u002e_1_ = _e9446;
                let _e9449 = velocity_u002e_sroa_u002e_10_u002e_1_;
                out_u002e_velocity_u002e_sroa_u002e_10_u002e_1_ = _e9449;
                let _e9452 = lifetime_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_lifetime_u002e_sroa_u002e_0_u002e_1_ = _e9452;
                let _e9455 = hit_u002e_sroa_u002e_0_u002e_1_;
                out_u002e_hit_u002e_sroa_u002e_0_u002e_1_ = _e9455;
                let _e9458 = (_e8697 + 1u);
                if (_e9458 == _e144) {
                    break;
                } else {
                    hit_u002e_sroa_u002e_0_u002e_0_ = _e9455;
                    index_u002e_sroa_u002e_0_u002e_0_ = _e9458;
                    lifetime_u002e_sroa_u002e_0_u002e_0_ = _e9452;
                    velocity_u002e_sroa_u002e_10_ = _e9449;
                    velocity_u002e_sroa_u002e_7_ = _e9446;
                    velocity_u002e_sroa_u002e_0_ = _e9443;
                    position_u002e_sroa_u002e_10_ = _e9440;
                    position_u002e_sroa_u002e_8_ = _e9437;
                    position_u002e_sroa_u002e_0_ = _e9434;
                    continue;
                }
            }
            let _e9470 = out_u002e_hit_u002e_sroa_u002e_0_u002e_1_;
            let _e9472 = out_u002e_position_u002e_sroa_u002e_0_u002e_1_;
            let _e9474 = out_u002e_position_u002e_sroa_u002e_8_u002e_1_;
            let _e9476 = out_u002e_position_u002e_sroa_u002e_10_u002e_1_;
            let _e9478 = out_u002e_velocity_u002e_sroa_u002e_0_u002e_1_;
            let _e9480 = out_u002e_velocity_u002e_sroa_u002e_7_u002e_1_;
            let _e9482 = out_u002e_velocity_u002e_sroa_u002e_10_u002e_1_;
            let _e9484 = out_u002e_lifetime_u002e_sroa_u002e_0_u002e_1_;
            position_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e9472;
            position_u002e_sroa_u002e_8_u002e_0_u002e_lcssa = _e9474;
            position_u002e_sroa_u002e_10_u002e_0_u002e_lcssa = _e9476;
            velocity_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e9478;
            velocity_u002e_sroa_u002e_7_u002e_0_u002e_lcssa = _e9480;
            velocity_u002e_sroa_u002e_10_u002e_0_u002e_lcssa = _e9482;
            lifetime_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e9484;
            hit_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = !((_e9470 > 0f));
        }
        let _e9541 = position_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e9543 = position_u002e_sroa_u002e_8_u002e_0_u002e_lcssa;
        let _e9545 = position_u002e_sroa_u002e_10_u002e_0_u002e_lcssa;
        let _e9547 = velocity_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e9549 = velocity_u002e_sroa_u002e_7_u002e_0_u002e_lcssa;
        let _e9551 = velocity_u002e_sroa_u002e_10_u002e_0_u002e_lcssa;
        let _e9553 = lifetime_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e9555 = hit_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e9564 = collided[_e8283];
        let _e9570 = collided[(0u + 40u)];
        let _e9576 = collided[(0u + 41u)];
        let _e9582 = collided[(0u + 42u)];
        let _e9588 = collided[(0u + 43u)];
        let _e9594 = collided[(0u + 44u)];
        let _e9600 = collided[(0u + 45u)];
        let _e9606 = collided[(0u + 46u)];
        let _e9612 = collided[(0u + 47u)];
        let _e9618 = collided[(0u + 48u)];
        let _e9624 = collided[(0u + 49u)];
        let _e9630 = collided[(0u + 50u)];
        let _e9636 = collided[(0u + 52u)];
        let _e9642 = collided[(0u + 53u)];
        let _e9648 = collided[(0u + 54u)];
        let _e9654 = collided[(0u + 55u)];
        let _e9657 = (0u + 56u);
        let _e9660 = collided[_e9657];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[0u] = _e9660;
        let _e9667 = collided[(_e9657 + 1u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 1u)] = _e9667;
        let _e9676 = collided[(_e9657 + 2u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 2u)] = _e9676;
        let _e9685 = collided[(_e9657 + 3u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 3u)] = _e9685;
        let _e9694 = collided[(_e9657 + 4u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 4u)] = _e9694;
        let _e9703 = collided[(_e9657 + 5u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 5u)] = _e9703;
        let _e9712 = collided[(_e9657 + 6u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 6u)] = _e9712;
        let _e9721 = collided[(0u + 63u)];
        let _e9723 = (0u + 64u);
        let _e9726 = collided[_e9723];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[0u] = _e9726;
        let _e9733 = collided[(_e9723 + 1u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 1u)] = _e9733;
        let _e9742 = collided[(_e9723 + 2u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 2u)] = _e9742;
        let _e9751 = collided[(_e9723 + 3u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 3u)] = _e9751;
        let _e9760 = collided[(_e9723 + 4u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 4u)] = _e9760;
        let _e9769 = collided[(_e9723 + 5u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 5u)] = _e9769;
        let _e9778 = collided[(_e9723 + 6u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 6u)] = _e9778;
        let _e9787 = collided[(_e9723 + 7u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 7u)] = _e9787;
        let _e9796 = collided[(_e9723 + 8u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 8u)] = _e9796;
        let _e9805 = collided[(_e9723 + 9u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 9u)] = _e9805;
        let _e9814 = collided[(_e9723 + 10u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 10u)] = _e9814;
        let _e9823 = collided[(_e9723 + 11u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 11u)] = _e9823;
        let _e9832 = collided[(_e9723 + 12u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 12u)] = _e9832;
        let _e9841 = collided[(_e9723 + 13u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 13u)] = _e9841;
        let _e9850 = collided[(_e9723 + 14u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 14u)] = _e9850;
        let _e9859 = collided[(_e9723 + 15u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 15u)] = _e9859;
        let _e9868 = collided[(_e9723 + 16u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 16u)] = _e9868;
        let _e9877 = collided[(_e9723 + 17u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 17u)] = _e9877;
        let _e9886 = collided[(_e9723 + 18u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 18u)] = _e9886;
        let _e9895 = collided[(_e9723 + 19u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 19u)] = _e9895;
        let _e9904 = collided[(_e9723 + 20u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 20u)] = _e9904;
        let _e9913 = collided[(_e9723 + 21u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 21u)] = _e9913;
        let _e9922 = collided[(_e9723 + 22u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 22u)] = _e9922;
        let _e9931 = collided[(_e9723 + 23u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 23u)] = _e9931;
        let _e9940 = collided[(_e9723 + 24u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 24u)] = _e9940;
        let _e9949 = collided[(0u + 89u)];
        let _e9954 = collided[(0u + 90u)];
        let _e9959 = collided[(0u + 91u)];
        let _e9962 = collided[0u];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[0u] = _e9962;
        let _e9969 = collided[(0u + 1u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 1u)] = _e9969;
        let _e9978 = collided[(0u + 2u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 2u)] = _e9978;
        let _e9987 = collided[(0u + 3u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 3u)] = _e9987;
        let _e9996 = collided[(0u + 4u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 4u)] = _e9996;
        let _e10005 = collided[(0u + 5u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 5u)] = _e10005;
        let _e10014 = collided[(0u + 6u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 6u)] = _e10014;
        let _e10023 = collided[(0u + 7u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 7u)] = _e10023;
        let _e10032 = collided[(0u + 8u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 8u)] = _e10032;
        let _e10041 = collided[(0u + 9u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 9u)] = _e10041;
        let _e10050 = collided[(0u + 10u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 10u)] = _e10050;
        let _e10059 = collided[(0u + 11u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 11u)] = _e10059;
        let _e10068 = collided[(0u + 12u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 12u)] = _e10068;
        let _e10077 = collided[(0u + 13u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 13u)] = _e10077;
        let _e10086 = collided[(0u + 14u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 14u)] = _e10086;
        let _e10095 = collided[(0u + 15u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 15u)] = _e10095;
        let _e10104 = collided[(0u + 16u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 16u)] = _e10104;
        let _e10113 = collided[(0u + 17u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 17u)] = _e10113;
        let _e10122 = collided[(0u + 18u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 18u)] = _e10122;
        let _e10131 = collided[(0u + 19u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 19u)] = _e10131;
        let _e10140 = collided[(0u + 20u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 20u)] = _e10140;
        let _e10149 = collided[(0u + 21u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 21u)] = _e10149;
        let _e10158 = collided[(0u + 22u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 22u)] = _e10158;
        let _e10167 = collided[(0u + 23u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 23u)] = _e10167;
        let _e10176 = collided[(0u + 24u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 24u)] = _e10176;
        let _e10185 = collided[(0u + 25u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 25u)] = _e10185;
        let _e10194 = collided[(0u + 26u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 26u)] = _e10194;
        let _e10203 = collided[(0u + 27u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 27u)] = _e10203;
        let _e10212 = collided[(0u + 28u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 28u)] = _e10212;
        let _e10221 = collided[(0u + 29u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 29u)] = _e10221;
        let _e10230 = collided[(0u + 30u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 30u)] = _e10230;
        let _e10239 = collided[(0u + 31u)];
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 31u)] = _e10239;
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_5_u002e_0_ = _e9541;
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_6_u002e_0_ = _e9543;
        body_u002e_sroa_u002e_5_u002e_0_ = _e9555;
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_0_ = _e9545;
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_0_ = bitcast<f32>(_e9564);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_10_u002e_0_ = _e9553;
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_0_ = bitcast<f32>(_e9570);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_0_ = bitcast<f32>(_e9576);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_0_ = bitcast<f32>(_e9582);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_14_u002e_0_ = bitcast<f32>(_e9588);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_0_ = bitcast<f32>(_e9594);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_16_u002e_0_ = bitcast<f32>(_e9600);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_0_ = bitcast<f32>(_e9606);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_18_u002e_0_ = bitcast<f32>(_e9612);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_0_ = bitcast<f32>(_e9618);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_20_u002e_0_ = bitcast<f32>(_e9624);
        _0_ = bitcast<f32>(_e9630);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_0_ = bitcast<f32>(_e9636);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_0_ = bitcast<f32>(_e9642);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_0_ = bitcast<f32>(_e9648);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_26_u002e_0_ = bitcast<f32>(_e9654);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_28_u002e_0_ = _e9721;
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_0_ = _e9949;
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_31_u002e_0_ = _e9954;
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_32_u002e_0_ = _e9959;
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_ = _e9547;
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_ = _e9549;
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_ = _e9551;
    }
    let _e10273 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_5_u002e_0_;
    let _e10275 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_6_u002e_0_;
    let _e10277 = body_u002e_sroa_u002e_5_u002e_0_;
    let _e10279 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_7_u002e_0_;
    let _e10281 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_0_;
    let _e10283 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_10_u002e_0_;
    let _e10285 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_0_;
    let _e10287 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_0_;
    let _e10289 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_0_;
    let _e10291 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_14_u002e_0_;
    let _e10293 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_0_;
    let _e10295 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_16_u002e_0_;
    let _e10297 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_0_;
    let _e10299 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_18_u002e_0_;
    let _e10301 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_0_;
    let _e10303 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_20_u002e_0_;
    let _e10305 = _0_;
    let _e10307 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_23_u002e_0_;
    let _e10309 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_24_u002e_0_;
    let _e10311 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_25_u002e_0_;
    let _e10313 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_26_u002e_0_;
    let _e10315 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_28_u002e_0_;
    let _e10317 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_30_u002e_0_;
    let _e10319 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_31_u002e_0_;
    let _e10321 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_32_u002e_0_;
    let _e10323 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_0_u002e_0_;
    let _e10325 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_5_u002e_0_;
    let _e10327 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_8_u002e_sroa_u002e_6_u002e_0_;
    if ((((global_invocation_id_3.x & 63u) == 0u) & !((((_e111 <= _e111) && (0f <= 0f)) && (_e111 == 0f)))) & (_e142 != 0u)) {
        let _e10350 = atomicAdd((&atomic_storage_0_3_[4u]), (min((_e220 - global_invocation_id_3.x), 64u) * _e144));
    }
    let _e10354 = uniform_struct_0_0_.f44_.x;
    let _e10358 = uniform_struct_0_0_.f44_.y;
    let _e10362 = uniform_struct_0_0_.f44_.z;
    let _e10376 = -(dot(vec3<f32>(((_e10273 - _e10354) - _e148), ((_e10275 - _e10358) - _e152), ((_e10279 - _e10362) - _e156)), vec3<f32>(_e160, _e164, _e168)));
    if (_e10317 == 0u) {
        trail_head_u002e_sroa_u002e_0_u002e_0_ = _e10321;
        trail_count_u002e_sroa_u002e_0_u002e_0_ = _e10319;
    } else {
        let _e10382 = (_e10321 + 1u);
        let _e10386 = select(0u, _e10382, (_e10382 < 8u));
        let _e10391 = (0u + ((_e10386 << 4u) / 4u));
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[_e10391] = bitcast<u32>(_e10273);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(_e10391 + 1u)] = bitcast<u32>(_e10275);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(_e10391 + 2u)] = bitcast<u32>(_e10279);
        body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(_e10391 + 3u)] = bitcast<u32>(_e10281);
        trail_head_u002e_sroa_u002e_0_u002e_0_ = _e10386;
        trail_count_u002e_sroa_u002e_0_u002e_0_ = (_e10319 + select(0u, 1u, (_e10319 < _e10317)));
    }
    let _e10418 = trail_head_u002e_sroa_u002e_0_u002e_0_;
    let _e10420 = trail_count_u002e_sroa_u002e_0_u002e_0_;
    bounced[(0u + 32u)] = bitcast<u32>(_e10273);
    bounced[(0u + 33u)] = bitcast<u32>(_e10275);
    bounced[(0u + 34u)] = bitcast<u32>(_e10279);
    bounced[(0u + 35u)] = bitcast<u32>(_e10323);
    bounced[(0u + 36u)] = bitcast<u32>(_e10325);
    bounced[(0u + 37u)] = bitcast<u32>(_e10327);
    let _e10452 = (0u + 56u);
    let _e10455 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[0u];
    bounced[_e10452] = _e10455;
    let _e10462 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 1u)];
    bounced[(_e10452 + 1u)] = _e10462;
    let _e10471 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 2u)];
    bounced[(_e10452 + 2u)] = _e10471;
    let _e10480 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 3u)];
    bounced[(_e10452 + 3u)] = _e10480;
    let _e10489 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 4u)];
    bounced[(_e10452 + 4u)] = _e10489;
    let _e10498 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 5u)];
    bounced[(_e10452 + 5u)] = _e10498;
    let _e10507 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_27_[(0u + 6u)];
    bounced[(_e10452 + 6u)] = _e10507;
    let _e10513 = (0u + 64u);
    let _e10516 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[0u];
    bounced[_e10513] = _e10516;
    let _e10523 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 1u)];
    bounced[(_e10513 + 1u)] = _e10523;
    let _e10532 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 2u)];
    bounced[(_e10513 + 2u)] = _e10532;
    let _e10541 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 3u)];
    bounced[(_e10513 + 3u)] = _e10541;
    let _e10550 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 4u)];
    bounced[(_e10513 + 4u)] = _e10550;
    let _e10559 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 5u)];
    bounced[(_e10513 + 5u)] = _e10559;
    let _e10568 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 6u)];
    bounced[(_e10513 + 6u)] = _e10568;
    let _e10577 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 7u)];
    bounced[(_e10513 + 7u)] = _e10577;
    let _e10586 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 8u)];
    bounced[(_e10513 + 8u)] = _e10586;
    let _e10595 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 9u)];
    bounced[(_e10513 + 9u)] = _e10595;
    let _e10604 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 10u)];
    bounced[(_e10513 + 10u)] = _e10604;
    let _e10613 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 11u)];
    bounced[(_e10513 + 11u)] = _e10613;
    let _e10622 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 12u)];
    bounced[(_e10513 + 12u)] = _e10622;
    let _e10631 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 13u)];
    bounced[(_e10513 + 13u)] = _e10631;
    let _e10640 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 14u)];
    bounced[(_e10513 + 14u)] = _e10640;
    let _e10649 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 15u)];
    bounced[(_e10513 + 15u)] = _e10649;
    let _e10658 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 16u)];
    bounced[(_e10513 + 16u)] = _e10658;
    let _e10667 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 17u)];
    bounced[(_e10513 + 17u)] = _e10667;
    let _e10676 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 18u)];
    bounced[(_e10513 + 18u)] = _e10676;
    let _e10685 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 19u)];
    bounced[(_e10513 + 19u)] = _e10685;
    let _e10694 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 20u)];
    bounced[(_e10513 + 20u)] = _e10694;
    let _e10703 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 21u)];
    bounced[(_e10513 + 21u)] = _e10703;
    let _e10712 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 22u)];
    bounced[(_e10513 + 22u)] = _e10712;
    let _e10721 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 23u)];
    bounced[(_e10513 + 23u)] = _e10721;
    let _e10730 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_29_[(0u + 24u)];
    bounced[(_e10513 + 24u)] = _e10730;
    bounced[(0u + 38u)] = bitcast<u32>(_e10281);
    bounced[(0u + 39u)] = bitcast<u32>(_e10283);
    bounced[(0u + 40u)] = bitcast<u32>(_e10285);
    bounced[(0u + 41u)] = bitcast<u32>(_e10287);
    bounced[(0u + 42u)] = bitcast<u32>(_e10289);
    bounced[(0u + 43u)] = bitcast<u32>(_e10291);
    bounced[(0u + 44u)] = bitcast<u32>(_e10293);
    bounced[(0u + 45u)] = bitcast<u32>(_e10295);
    bounced[(0u + 46u)] = bitcast<u32>(_e10297);
    bounced[(0u + 47u)] = bitcast<u32>(_e10299);
    bounced[(0u + 48u)] = bitcast<u32>(_e10301);
    bounced[(0u + 49u)] = bitcast<u32>(_e10303);
    bounced[(0u + 50u)] = bitcast<u32>(_e10305);
    bounced[(0u + 51u)] = bitcast<u32>(_e10376);
    bounced[(0u + 52u)] = bitcast<u32>(_e10307);
    bounced[(0u + 53u)] = bitcast<u32>(_e10309);
    bounced[(0u + 54u)] = bitcast<u32>(_e10311);
    bounced[(0u + 55u)] = bitcast<u32>(_e10313);
    bounced[(0u + 63u)] = _e10315;
    bounced[(0u + 89u)] = _e10317;
    bounced[(0u + 90u)] = _e10420;
    bounced[(0u + 91u)] = _e10418;
    let _e10843 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[0u];
    bounced[0u] = _e10843;
    let _e10850 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 1u)];
    bounced[(0u + 1u)] = _e10850;
    let _e10859 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 2u)];
    bounced[(0u + 2u)] = _e10859;
    let _e10868 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 3u)];
    bounced[(0u + 3u)] = _e10868;
    let _e10877 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 4u)];
    bounced[(0u + 4u)] = _e10877;
    let _e10886 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 5u)];
    bounced[(0u + 5u)] = _e10886;
    let _e10895 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 6u)];
    bounced[(0u + 6u)] = _e10895;
    let _e10904 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 7u)];
    bounced[(0u + 7u)] = _e10904;
    let _e10913 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 8u)];
    bounced[(0u + 8u)] = _e10913;
    let _e10922 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 9u)];
    bounced[(0u + 9u)] = _e10922;
    let _e10931 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 10u)];
    bounced[(0u + 10u)] = _e10931;
    let _e10940 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 11u)];
    bounced[(0u + 11u)] = _e10940;
    let _e10949 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 12u)];
    bounced[(0u + 12u)] = _e10949;
    let _e10958 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 13u)];
    bounced[(0u + 13u)] = _e10958;
    let _e10967 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 14u)];
    bounced[(0u + 14u)] = _e10967;
    let _e10976 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 15u)];
    bounced[(0u + 15u)] = _e10976;
    let _e10985 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 16u)];
    bounced[(0u + 16u)] = _e10985;
    let _e10994 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 17u)];
    bounced[(0u + 17u)] = _e10994;
    let _e11003 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 18u)];
    bounced[(0u + 18u)] = _e11003;
    let _e11012 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 19u)];
    bounced[(0u + 19u)] = _e11012;
    let _e11021 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 20u)];
    bounced[(0u + 20u)] = _e11021;
    let _e11030 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 21u)];
    bounced[(0u + 21u)] = _e11030;
    let _e11039 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 22u)];
    bounced[(0u + 22u)] = _e11039;
    let _e11048 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 23u)];
    bounced[(0u + 23u)] = _e11048;
    let _e11057 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 24u)];
    bounced[(0u + 24u)] = _e11057;
    let _e11066 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 25u)];
    bounced[(0u + 25u)] = _e11066;
    let _e11075 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 26u)];
    bounced[(0u + 26u)] = _e11075;
    let _e11084 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 27u)];
    bounced[(0u + 27u)] = _e11084;
    let _e11093 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 28u)];
    bounced[(0u + 28u)] = _e11093;
    let _e11102 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 29u)];
    bounced[(0u + 29u)] = _e11102;
    let _e11111 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 30u)];
    bounced[(0u + 30u)] = _e11111;
    let _e11120 = body_u002e_sroa_u002e_0_u002e_sroa_u002e_0_[(0u + 31u)];
    bounced[(0u + 31u)] = _e11120;
    let _e11127 = (_e10281 < _e10283);
    if (_e3925 > 0f) {
        if _e11127 {
            let _e11143 = uniform_struct_0_0_.f41_.w;
            let _e11144 = u32(_e11143);
            if (_e11144 == 0u) {
            } else {
                let _e11151 = atomicAdd((&atomic_storage_0_3_[2u]), 1u);
                if (_e11151 < _e11144) {
                    let _e11154 = (_e11151 << 3u);
                    storage_0_9_[_e11154] = 1f;
                    storage_0_9_[(_e11154 | 1u)] = _e10305;
                    storage_0_9_[(_e11154 | 2u)] = f32(_e10315);
                    storage_0_9_[(_e11154 | 3u)] = _e10273;
                    storage_0_9_[(_e11154 | 4u)] = _e10275;
                    storage_0_9_[(_e11154 | 5u)] = _e10279;
                    storage_0_9_[(_e11154 | 6u)] = _e10281;
                    storage_0_9_[(_e11154 | 7u)] = 0f;
                } else {
                    let _e11192 = atomicAdd((&atomic_storage_0_3_[3u]), 1u);
                }
            }
            let _e11200 = uniform_struct_0_0_.f1_.y;
            let _e11213 = atomicAdd((&atomic_storage_0_3_[u32(_e11200)]), 1u);
            if (_e11213 < _e219) {
                let _e11216 = (_e11213 * 92u);
                storage_0_2_[_e11216] = _e10273;
                storage_0_2_[(_e11216 | 1u)] = _e10275;
                storage_0_2_[(_e11216 | 2u)] = _e10279;
                storage_0_2_[(_e11216 | 3u)] = _e10323;
                storage_0_2_[(_e11216 + 4u)] = _e10325;
                storage_0_2_[(_e11216 + 5u)] = _e10327;
                storage_0_2_[(_e11216 + 6u)] = _e10281;
                storage_0_2_[(_e11216 + 7u)] = _e10283;
                storage_0_2_[(_e11216 + 8u)] = _e10285;
                storage_0_2_[(_e11216 + 9u)] = _e10287;
                storage_0_2_[(_e11216 + 10u)] = _e10289;
                storage_0_2_[(_e11216 + 11u)] = _e10291;
                storage_0_2_[(_e11216 + 12u)] = _e10293;
                storage_0_2_[(_e11216 + 13u)] = _e10295;
                storage_0_2_[(_e11216 + 14u)] = _e10297;
                storage_0_2_[(_e11216 + 15u)] = _e10299;
                storage_0_2_[(_e11216 + 16u)] = _e10301;
                storage_0_2_[(_e11216 + 17u)] = _e10303;
                storage_0_2_[(_e11216 + 18u)] = _e10305;
                storage_0_2_[(_e11216 + 19u)] = _e10376;
                storage_0_2_[(_e11216 + 20u)] = _e10307;
                storage_0_2_[(_e11216 + 21u)] = _e10309;
                storage_0_2_[(_e11216 + 22u)] = _e10311;
                storage_0_2_[(_e11216 + 23u)] = _e10313;
                let _e11315 = bounced[_e10452];
                storage_0_2_[(_e11216 + 24u)] = bitcast<f32>(_e11315);
                let _e11325 = bounced[(0u + 57u)];
                storage_0_2_[(_e11216 + 25u)] = bitcast<f32>(_e11325);
                let _e11335 = bounced[(0u + 58u)];
                storage_0_2_[(_e11216 + 26u)] = bitcast<f32>(_e11335);
                let _e11345 = bounced[(0u + 59u)];
                storage_0_2_[(_e11216 + 27u)] = bitcast<f32>(_e11345);
                let _e11355 = bounced[(0u + 60u)];
                storage_0_2_[(_e11216 + 28u)] = bitcast<f32>(_e11355);
                let _e11365 = bounced[(0u + 61u)];
                storage_0_2_[(_e11216 + 29u)] = bitcast<f32>(_e11365);
                let _e11375 = bounced[(0u + 62u)];
                storage_0_2_[(_e11216 + 30u)] = f32(_e11375);
                storage_0_2_[(_e11216 + 31u)] = f32(_e10315);
                let _e11386 = bounced[_e10513];
                let _e11392 = bounced[(0u + 65u)];
                let _e11398 = bounced[(0u + 66u)];
                let _e11404 = bounced[(0u + 67u)];
                let _e11410 = bounced[(0u + 68u)];
                let _e11416 = bounced[(0u + 69u)];
                let _e11422 = bounced[(0u + 70u)];
                let _e11428 = bounced[(0u + 71u)];
                let _e11434 = bounced[(0u + 72u)];
                let _e11440 = bounced[(0u + 73u)];
                let _e11446 = bounced[(0u + 74u)];
                let _e11452 = bounced[(0u + 75u)];
                let _e11458 = bounced[(0u + 76u)];
                let _e11464 = bounced[(0u + 77u)];
                let _e11470 = bounced[(0u + 78u)];
                let _e11476 = bounced[(0u + 79u)];
                let _e11482 = bounced[(0u + 80u)];
                let _e11488 = bounced[(0u + 81u)];
                let _e11494 = bounced[(0u + 82u)];
                let _e11500 = bounced[(0u + 83u)];
                let _e11506 = bounced[(0u + 84u)];
                let _e11512 = bounced[(0u + 85u)];
                let _e11518 = bounced[(0u + 86u)];
                let _e11524 = bounced[(0u + 87u)];
                let _e11530 = bounced[(0u + 88u)];
                storage_0_2_[(_e11216 + 32u)] = bitcast<f32>(_e11530);
                storage_0_2_[(_e11216 + 33u)] = bitcast<f32>(_e11386);
                storage_0_2_[(_e11216 + 34u)] = bitcast<f32>(_e11392);
                storage_0_2_[(_e11216 + 35u)] = bitcast<f32>(_e11398);
                storage_0_2_[(_e11216 + 36u)] = bitcast<f32>(_e11404);
                storage_0_2_[(_e11216 + 37u)] = bitcast<f32>(_e11410);
                storage_0_2_[(_e11216 + 38u)] = bitcast<f32>(_e11416);
                storage_0_2_[(_e11216 + 39u)] = bitcast<f32>(_e11422);
                storage_0_2_[(_e11216 + 40u)] = bitcast<f32>(_e11428);
                storage_0_2_[(_e11216 + 41u)] = bitcast<f32>(_e11434);
                storage_0_2_[(_e11216 + 42u)] = bitcast<f32>(_e11440);
                storage_0_2_[(_e11216 + 43u)] = bitcast<f32>(_e11446);
                storage_0_2_[(_e11216 + 44u)] = bitcast<f32>(_e11452);
                storage_0_2_[(_e11216 + 45u)] = bitcast<f32>(_e11458);
                storage_0_2_[(_e11216 + 46u)] = bitcast<f32>(_e11464);
                storage_0_2_[(_e11216 + 47u)] = bitcast<f32>(_e11470);
                storage_0_2_[(_e11216 + 48u)] = bitcast<f32>(_e11476);
                storage_0_2_[(_e11216 + 49u)] = bitcast<f32>(_e11482);
                storage_0_2_[(_e11216 + 50u)] = bitcast<f32>(_e11488);
                storage_0_2_[(_e11216 + 51u)] = bitcast<f32>(_e11494);
                storage_0_2_[(_e11216 + 52u)] = bitcast<f32>(_e11500);
                storage_0_2_[(_e11216 + 53u)] = bitcast<f32>(_e11506);
                storage_0_2_[(_e11216 + 54u)] = bitcast<f32>(_e11512);
                storage_0_2_[(_e11216 + 55u)] = bitcast<f32>(_e11518);
                storage_0_2_[(_e11216 + 56u)] = bitcast<f32>(_e11524);
                storage_0_2_[(_e11216 + 57u)] = f32(_e10317);
                storage_0_2_[(_e11216 + 58u)] = f32(_e10420);
                storage_0_2_[(_e11216 + 59u)] = f32(_e10418);
                word_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                loop {
                    let _e11652 = word_u002e_sroa_u002e_0_u002e_0_1;
                    let _e11657 = bounced[(0u + _e11652)];
                    storage_0_2_[((_e11216 + 60u) + _e11652)] = bitcast<f32>(_e11657);
                    let _e11662 = (_e11652 + 1u);
                    if (_e11662 == 32u) {
                        break;
                    } else {
                        word_u002e_sroa_u002e_0_u002e_0_1 = _e11662;
                        continue;
                    }
                }
            }
        } else {
            if _e3505 {
                let _e11741 = uniform_struct_0_0_.f41_.w;
                let _e11742 = u32(_e11741);
                if (_e11742 == 0u) {
                } else {
                    let _e11749 = atomicAdd((&atomic_storage_0_3_[2u]), 1u);
                    if (_e11749 < _e11742) {
                        let _e11752 = (_e11749 << 3u);
                        storage_0_9_[_e11752] = 0f;
                        storage_0_9_[(_e11752 | 1u)] = _e10305;
                        storage_0_9_[(_e11752 | 2u)] = f32(_e10315);
                        storage_0_9_[(_e11752 | 3u)] = _e10273;
                        storage_0_9_[(_e11752 | 4u)] = _e10275;
                        storage_0_9_[(_e11752 | 5u)] = _e10279;
                        storage_0_9_[(_e11752 | 6u)] = _e10281;
                        storage_0_9_[(_e11752 | 7u)] = 0f;
                    } else {
                        let _e11790 = atomicAdd((&atomic_storage_0_3_[3u]), 1u);
                    }
                }
            } else {
                let _e11806 = uniform_struct_0_0_.f41_.w;
                let _e11807 = u32(_e11806);
                if (_e11807 == 0u) {
                } else {
                    let _e11814 = atomicAdd((&atomic_storage_0_3_[2u]), 1u);
                    if (_e11814 < _e11807) {
                        let _e11817 = (_e11814 << 3u);
                        storage_0_9_[_e11817] = 1f;
                        storage_0_9_[(_e11817 | 1u)] = _e10305;
                        storage_0_9_[(_e11817 | 2u)] = f32(_e10315);
                        storage_0_9_[(_e11817 | 3u)] = _e10273;
                        storage_0_9_[(_e11817 | 4u)] = _e10275;
                        storage_0_9_[(_e11817 | 5u)] = _e10279;
                        storage_0_9_[(_e11817 | 6u)] = _e10281;
                        storage_0_9_[(_e11817 | 7u)] = 0f;
                    } else {
                        let _e11855 = atomicAdd((&atomic_storage_0_3_[3u]), 1u);
                    }
                }
            }
        }
    } else {
        if _e11127 {
            if _e10277 {
            } else {
                let _e11871 = uniform_struct_0_0_.f41_.w;
                let _e11872 = u32(_e11871);
                if (_e11872 == 0u) {
                } else {
                    let _e11879 = atomicAdd((&atomic_storage_0_3_[2u]), 1u);
                    if (_e11879 < _e11872) {
                        let _e11882 = (_e11879 << 3u);
                        storage_0_9_[_e11882] = 1f;
                        storage_0_9_[(_e11882 | 1u)] = _e10305;
                        storage_0_9_[(_e11882 | 2u)] = f32(_e10315);
                        storage_0_9_[(_e11882 | 3u)] = _e10273;
                        storage_0_9_[(_e11882 | 4u)] = _e10275;
                        storage_0_9_[(_e11882 | 5u)] = _e10279;
                        storage_0_9_[(_e11882 | 6u)] = _e10281;
                        storage_0_9_[(_e11882 | 7u)] = 0f;
                    } else {
                        let _e11920 = atomicAdd((&atomic_storage_0_3_[3u]), 1u);
                    }
                }
            }
            let _e11928 = uniform_struct_0_0_.f1_.y;
            let _e11941 = atomicAdd((&atomic_storage_0_3_[u32(_e11928)]), 1u);
            if (_e11941 < _e219) {
                let _e11944 = (_e11941 * 92u);
                storage_0_2_[_e11944] = _e10273;
                storage_0_2_[(_e11944 | 1u)] = _e10275;
                storage_0_2_[(_e11944 | 2u)] = _e10279;
                storage_0_2_[(_e11944 | 3u)] = _e10323;
                storage_0_2_[(_e11944 + 4u)] = _e10325;
                storage_0_2_[(_e11944 + 5u)] = _e10327;
                storage_0_2_[(_e11944 + 6u)] = _e10281;
                storage_0_2_[(_e11944 + 7u)] = _e10283;
                storage_0_2_[(_e11944 + 8u)] = _e10285;
                storage_0_2_[(_e11944 + 9u)] = _e10287;
                storage_0_2_[(_e11944 + 10u)] = _e10289;
                storage_0_2_[(_e11944 + 11u)] = _e10291;
                storage_0_2_[(_e11944 + 12u)] = _e10293;
                storage_0_2_[(_e11944 + 13u)] = _e10295;
                storage_0_2_[(_e11944 + 14u)] = _e10297;
                storage_0_2_[(_e11944 + 15u)] = _e10299;
                storage_0_2_[(_e11944 + 16u)] = _e10301;
                storage_0_2_[(_e11944 + 17u)] = _e10303;
                storage_0_2_[(_e11944 + 18u)] = _e10305;
                storage_0_2_[(_e11944 + 19u)] = _e10376;
                storage_0_2_[(_e11944 + 20u)] = _e10307;
                storage_0_2_[(_e11944 + 21u)] = _e10309;
                storage_0_2_[(_e11944 + 22u)] = _e10311;
                storage_0_2_[(_e11944 + 23u)] = _e10313;
                let _e12043 = bounced[_e10452];
                storage_0_2_[(_e11944 + 24u)] = bitcast<f32>(_e12043);
                let _e12053 = bounced[(0u + 57u)];
                storage_0_2_[(_e11944 + 25u)] = bitcast<f32>(_e12053);
                let _e12063 = bounced[(0u + 58u)];
                storage_0_2_[(_e11944 + 26u)] = bitcast<f32>(_e12063);
                let _e12073 = bounced[(0u + 59u)];
                storage_0_2_[(_e11944 + 27u)] = bitcast<f32>(_e12073);
                let _e12083 = bounced[(0u + 60u)];
                storage_0_2_[(_e11944 + 28u)] = bitcast<f32>(_e12083);
                let _e12093 = bounced[(0u + 61u)];
                storage_0_2_[(_e11944 + 29u)] = bitcast<f32>(_e12093);
                let _e12103 = bounced[(0u + 62u)];
                storage_0_2_[(_e11944 + 30u)] = f32(_e12103);
                storage_0_2_[(_e11944 + 31u)] = f32(_e10315);
                let _e12114 = bounced[_e10513];
                let _e12120 = bounced[(0u + 65u)];
                let _e12126 = bounced[(0u + 66u)];
                let _e12132 = bounced[(0u + 67u)];
                let _e12138 = bounced[(0u + 68u)];
                let _e12144 = bounced[(0u + 69u)];
                let _e12150 = bounced[(0u + 70u)];
                let _e12156 = bounced[(0u + 71u)];
                let _e12162 = bounced[(0u + 72u)];
                let _e12168 = bounced[(0u + 73u)];
                let _e12174 = bounced[(0u + 74u)];
                let _e12180 = bounced[(0u + 75u)];
                let _e12186 = bounced[(0u + 76u)];
                let _e12192 = bounced[(0u + 77u)];
                let _e12198 = bounced[(0u + 78u)];
                let _e12204 = bounced[(0u + 79u)];
                let _e12210 = bounced[(0u + 80u)];
                let _e12216 = bounced[(0u + 81u)];
                let _e12222 = bounced[(0u + 82u)];
                let _e12228 = bounced[(0u + 83u)];
                let _e12234 = bounced[(0u + 84u)];
                let _e12240 = bounced[(0u + 85u)];
                let _e12246 = bounced[(0u + 86u)];
                let _e12252 = bounced[(0u + 87u)];
                let _e12258 = bounced[(0u + 88u)];
                storage_0_2_[(_e11944 + 32u)] = bitcast<f32>(_e12258);
                storage_0_2_[(_e11944 + 33u)] = bitcast<f32>(_e12114);
                storage_0_2_[(_e11944 + 34u)] = bitcast<f32>(_e12120);
                storage_0_2_[(_e11944 + 35u)] = bitcast<f32>(_e12126);
                storage_0_2_[(_e11944 + 36u)] = bitcast<f32>(_e12132);
                storage_0_2_[(_e11944 + 37u)] = bitcast<f32>(_e12138);
                storage_0_2_[(_e11944 + 38u)] = bitcast<f32>(_e12144);
                storage_0_2_[(_e11944 + 39u)] = bitcast<f32>(_e12150);
                storage_0_2_[(_e11944 + 40u)] = bitcast<f32>(_e12156);
                storage_0_2_[(_e11944 + 41u)] = bitcast<f32>(_e12162);
                storage_0_2_[(_e11944 + 42u)] = bitcast<f32>(_e12168);
                storage_0_2_[(_e11944 + 43u)] = bitcast<f32>(_e12174);
                storage_0_2_[(_e11944 + 44u)] = bitcast<f32>(_e12180);
                storage_0_2_[(_e11944 + 45u)] = bitcast<f32>(_e12186);
                storage_0_2_[(_e11944 + 46u)] = bitcast<f32>(_e12192);
                storage_0_2_[(_e11944 + 47u)] = bitcast<f32>(_e12198);
                storage_0_2_[(_e11944 + 48u)] = bitcast<f32>(_e12204);
                storage_0_2_[(_e11944 + 49u)] = bitcast<f32>(_e12210);
                storage_0_2_[(_e11944 + 50u)] = bitcast<f32>(_e12216);
                storage_0_2_[(_e11944 + 51u)] = bitcast<f32>(_e12222);
                storage_0_2_[(_e11944 + 52u)] = bitcast<f32>(_e12228);
                storage_0_2_[(_e11944 + 53u)] = bitcast<f32>(_e12234);
                storage_0_2_[(_e11944 + 54u)] = bitcast<f32>(_e12240);
                storage_0_2_[(_e11944 + 55u)] = bitcast<f32>(_e12246);
                storage_0_2_[(_e11944 + 56u)] = bitcast<f32>(_e12252);
                storage_0_2_[(_e11944 + 57u)] = f32(_e10317);
                storage_0_2_[(_e11944 + 58u)] = f32(_e10420);
                storage_0_2_[(_e11944 + 59u)] = f32(_e10418);
                word_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                loop {
                    let _e12380 = word_u002e_sroa_u002e_0_u002e_0_1;
                    let _e12385 = bounced[(0u + _e12380)];
                    storage_0_2_[((_e11944 + 60u) + _e12380)] = bitcast<f32>(_e12385);
                    let _e12390 = (_e12380 + 1u);
                    if (_e12390 == 32u) {
                        break;
                    } else {
                        word_u002e_sroa_u002e_0_u002e_0_1 = _e12390;
                        continue;
                    }
                }
            }
        } else {
            if (_e3505 | _e10277) {
                let _e12470 = uniform_struct_0_0_.f41_.w;
                let _e12471 = u32(_e12470);
                if (_e12471 == 0u) {
                } else {
                    let _e12478 = atomicAdd((&atomic_storage_0_3_[2u]), 1u);
                    if (_e12478 < _e12471) {
                        let _e12481 = (_e12478 << 3u);
                        storage_0_9_[_e12481] = 0f;
                        storage_0_9_[(_e12481 | 1u)] = _e10305;
                        storage_0_9_[(_e12481 | 2u)] = f32(_e10315);
                        storage_0_9_[(_e12481 | 3u)] = _e10273;
                        storage_0_9_[(_e12481 | 4u)] = _e10275;
                        storage_0_9_[(_e12481 | 5u)] = _e10279;
                        storage_0_9_[(_e12481 | 6u)] = _e10281;
                        storage_0_9_[(_e12481 | 7u)] = 0f;
                    } else {
                        let _e12519 = atomicAdd((&atomic_storage_0_3_[3u]), 1u);
                    }
                }
            } else {
                let _e12535 = uniform_struct_0_0_.f41_.w;
                let _e12536 = u32(_e12535);
                if (_e12536 == 0u) {
                } else {
                    let _e12543 = atomicAdd((&atomic_storage_0_3_[2u]), 1u);
                    if (_e12543 < _e12536) {
                        let _e12546 = (_e12543 << 3u);
                        storage_0_9_[_e12546] = 1f;
                        storage_0_9_[(_e12546 | 1u)] = _e10305;
                        storage_0_9_[(_e12546 | 2u)] = f32(_e10315);
                        storage_0_9_[(_e12546 | 3u)] = _e10273;
                        storage_0_9_[(_e12546 | 4u)] = _e10275;
                        storage_0_9_[(_e12546 | 5u)] = _e10279;
                        storage_0_9_[(_e12546 | 6u)] = _e10281;
                        storage_0_9_[(_e12546 | 7u)] = 0f;
                    } else {
                        let _e12584 = atomicAdd((&atomic_storage_0_3_[3u]), 1u);
                    }
                }
            }
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_sort(@builtin(global_invocation_id) global_invocation_id_4: vec3<u32>) {
    var word_u002e_sroa_u002e_0_u002e_0_2: u32;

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
    let _e42 = (_e33 * 92u);
    let _e44 = ((_e33 ^ _e23) * 92u);
    let _e49 = storage_0_2_[(_e42 + 19u)];
    let _e54 = storage_0_2_[(_e44 + 19u)];
    if ((_e33 & (1u << (u32(_e13) & 31u))) == 0u) {
        if (_e49 > _e54) {
        } else {
            return;
        }
        word_u002e_sroa_u002e_0_u002e_0_2 = 0u;
        loop {
            let _e62 = word_u002e_sroa_u002e_0_u002e_0_2;
            let _e63 = (_e62 + _e42);
            let _e66 = storage_0_2_[_e63];
            let _e67 = (_e62 + _e44);
            let _e70 = storage_0_2_[_e67];
            storage_0_2_[_e63] = _e70;
            storage_0_2_[_e67] = _e66;
            let _e76 = (_e62 + 1u);
            if (_e76 == 92u) {
                break;
            } else {
                word_u002e_sroa_u002e_0_u002e_0_2 = _e76;
                continue;
            }
        }
    } else {
        if (_e49 < _e54) {
        } else {
            return;
        }
        word_u002e_sroa_u002e_0_u002e_0_2 = 0u;
        loop {
            let _e84 = word_u002e_sroa_u002e_0_u002e_0_2;
            let _e85 = (_e84 + _e42);
            let _e88 = storage_0_2_[_e85];
            let _e89 = (_e84 + _e44);
            let _e92 = storage_0_2_[_e89];
            storage_0_2_[_e85] = _e92;
            storage_0_2_[_e89] = _e88;
            let _e98 = (_e84 + 1u);
            if (_e98 == 92u) {
                break;
            } else {
                word_u002e_sroa_u002e_0_u002e_0_2 = _e98;
                continue;
            }
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_spawn(@builtin(global_invocation_id) global_invocation_id_5: vec3<u32>) {
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_16_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_16_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_16_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_direction_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_direction_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_direction_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_offset_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_offset_u002e_sroa_u002e_6_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_offset_u002e_sroa_u002e_9_u002e_0_: f32;
    var desc: array<u32, 69>;
    var spawned: array<u32, 92>;
    var word_u002e_sroa_u002e_0_u002e_0_3: u32;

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
    let _e262 = uniform_struct_0_0_.f45_.x;
    let _e278 = uniform_struct_0_0_.f40_.x;
    let _e294 = uniform_struct_0_0_.f19_.x;
    let _e298 = uniform_struct_0_0_.f19_.y;
    let _e302 = uniform_struct_0_0_.f19_.z;
    let _e306 = uniform_struct_0_0_.f19_.w;
    let _e310 = uniform_struct_0_0_.f20_.x;
    let _e314 = uniform_struct_0_0_.f20_.y;
    let _e328 = uniform_struct_0_0_.f31_.x;
    let _e344 = uniform_struct_0_0_.f32_.x;
    let _e348 = uniform_struct_0_0_.f32_.y;
    let _e352 = uniform_struct_0_0_.f32_.z;
    let _e356 = uniform_struct_0_0_.f32_.w;
    let _e360 = uniform_struct_0_0_.f33_.x;
    let _e364 = uniform_struct_0_0_.f33_.y;
    let _e376 = uniform_struct_0_0_.f34_.x;
    let _e380 = uniform_struct_0_0_.f34_.y;
    let _e384 = uniform_struct_0_0_.f34_.z;
    let _e388 = uniform_struct_0_0_.f34_.w;
    let _e392 = uniform_struct_0_0_.f35_.x;
    let _e396 = uniform_struct_0_0_.f35_.y;
    let _e408 = uniform_struct_0_0_.f36_.x;
    let _e412 = uniform_struct_0_0_.f36_.y;
    let _e416 = uniform_struct_0_0_.f36_.z;
    let _e420 = uniform_struct_0_0_.f36_.w;
    let _e424 = uniform_struct_0_0_.f37_.x;
    let _e428 = uniform_struct_0_0_.f37_.y;
    let _e440 = uniform_struct_0_0_.f38_.x;
    let _e444 = uniform_struct_0_0_.f38_.y;
    let _e448 = uniform_struct_0_0_.f38_.z;
    let _e452 = uniform_struct_0_0_.f38_.w;
    let _e456 = uniform_struct_0_0_.f39_.x;
    let _e460 = uniform_struct_0_0_.f39_.y;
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
    desc[(0u + 35u)] = u32(_e262);
    desc[(0u + 36u)] = bitcast<u32>(_e344);
    desc[(0u + 37u)] = bitcast<u32>(_e348);
    desc[(0u + 38u)] = bitcast<u32>(_e352);
    desc[(0u + 39u)] = bitcast<u32>(_e356);
    desc[(0u + 40u)] = bitcast<u32>(_e360);
    desc[(0u + 41u)] = bitcast<u32>(_e364);
    desc[(0u + 42u)] = bitcast<u32>(_e376);
    desc[(0u + 43u)] = bitcast<u32>(_e380);
    desc[(0u + 44u)] = bitcast<u32>(_e384);
    desc[(0u + 45u)] = bitcast<u32>(_e388);
    desc[(0u + 46u)] = bitcast<u32>(_e392);
    desc[(0u + 47u)] = bitcast<u32>(_e396);
    desc[(0u + 48u)] = bitcast<u32>(_e408);
    desc[(0u + 49u)] = bitcast<u32>(_e412);
    desc[(0u + 50u)] = bitcast<u32>(_e416);
    desc[(0u + 51u)] = bitcast<u32>(_e420);
    desc[(0u + 52u)] = bitcast<u32>(_e424);
    desc[(0u + 53u)] = bitcast<u32>(_e428);
    desc[(0u + 54u)] = bitcast<u32>(_e440);
    desc[(0u + 55u)] = bitcast<u32>(_e444);
    desc[(0u + 56u)] = bitcast<u32>(_e448);
    desc[(0u + 57u)] = bitcast<u32>(_e452);
    desc[(0u + 58u)] = bitcast<u32>(_e456);
    desc[(0u + 59u)] = bitcast<u32>(_e460);
    desc[(0u + 60u)] = bitcast<u32>(_e328);
    desc[(0u + 61u)] = u32(_e278);
    desc[(0u + 62u)] = bitcast<u32>(_e294);
    desc[(0u + 63u)] = bitcast<u32>(_e298);
    desc[(0u + 64u)] = bitcast<u32>(_e302);
    desc[(0u + 65u)] = bitcast<u32>(_e306);
    desc[(0u + 66u)] = bitcast<u32>(_e310);
    desc[(0u + 67u)] = bitcast<u32>(_e314);
    desc[(0u + 68u)] = u32(_e31);
    let _e813 = desc[(0u + 8u)];
    let _e815 = (_e97 << 4u);
    let _e817 = (_e815 + 2654435769u);
    let _e822 = (((_e817 >> 16u) ^ _e817) * 2146121005u);
    let _e827 = (((_e822 >> 15u) ^ _e822) * 2221713035u);
    let _e831 = (((_e827 >> 16u) ^ _e827) ^ _e813);
    let _e836 = (((_e831 >> 16u) ^ _e831) * 2146121005u);
    let _e841 = (((_e836 >> 15u) ^ _e836) * 2221713035u);
    let _e849 = (f32(((_e841 >> 24u) ^ (_e841 >> 8u))) * 0.000000059604645f);
    let _e851 = (_e815 + 2654435770u);
    let _e856 = (((_e851 >> 16u) ^ _e851) * 2146121005u);
    let _e861 = (((_e856 >> 15u) ^ _e856) * 2221713035u);
    let _e865 = (((_e861 >> 16u) ^ _e861) ^ _e813);
    let _e870 = (((_e865 >> 16u) ^ _e865) * 2146121005u);
    let _e875 = (((_e870 >> 15u) ^ _e870) * 2221713035u);
    let _e883 = (f32(((_e875 >> 24u) ^ (_e875 >> 8u))) * 0.000000059604645f);
    let _e885 = (_e815 + 2654435771u);
    let _e890 = (((_e885 >> 16u) ^ _e885) * 2146121005u);
    let _e895 = (((_e890 >> 15u) ^ _e890) * 2221713035u);
    let _e899 = (((_e895 >> 16u) ^ _e895) ^ _e813);
    let _e904 = (((_e899 >> 16u) ^ _e899) * 2146121005u);
    let _e909 = (((_e904 >> 15u) ^ _e904) * 2221713035u);
    let _e917 = (f32(((_e909 >> 24u) ^ (_e909 >> 8u))) * 0.000000059604645f);
    let _e919 = (_e815 + 2654435772u);
    let _e924 = (((_e919 >> 16u) ^ _e919) * 2146121005u);
    let _e929 = (((_e924 >> 15u) ^ _e924) * 2221713035u);
    let _e933 = (((_e929 >> 16u) ^ _e929) ^ _e813);
    let _e938 = (((_e933 >> 16u) ^ _e933) * 2146121005u);
    let _e943 = (((_e938 >> 15u) ^ _e938) * 2221713035u);
    let _e951 = (f32(((_e943 >> 24u) ^ (_e943 >> 8u))) * 0.000000059604645f);
    let _e956 = desc[(0u + 12u)];
    let _e961 = desc[(0u + 13u)];
    let _e962 = bitcast<f32>(_e961);
    switch _e956 {
        case 1u: {
            let _e966 = ((_e849 * 2f) + -1f);
            let _e970 = ((_e883 * 2f) + -1f);
            let _e974 = ((_e917 * 2f) + -1f);
            if (((_e974 * _e974) + ((_e966 * _e966) + (_e970 * _e970))) > 0.000000000001f) {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_16_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e966, _e970, _e974)).x;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_16_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e966, _e970, _e974)).y;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_16_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e966, _e970, _e974)).z;
            } else {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_16_u002e_sroa_u002e_0_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_16_u002e_sroa_u002e_5_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_16_u002e_sroa_u002e_7_u002e_0_ = 0f;
            }
            let _e1001 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_16_u002e_sroa_u002e_0_u002e_0_;
            let _e1003 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_16_u002e_sroa_u002e_5_u002e_0_;
            let _e1005 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_16_u002e_sroa_u002e_7_u002e_0_;
            let _e1006 = (_e962 * _e951);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = (_e1006 * _e1005);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = (_e1006 * _e1003);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e1006 * _e1001);
        }
        case 2u: {
            let _e1017 = desc[(0u + 15u)];
            let _e1023 = desc[(0u + 14u)];
            let _e1026 = (_e815 + 2654435774u);
            let _e1031 = (((_e1026 >> 16u) ^ _e1026) * 2146121005u);
            let _e1036 = (((_e1031 >> 15u) ^ _e1031) * 2221713035u);
            let _e1040 = (((_e1036 >> 16u) ^ _e1036) ^ _e813);
            let _e1045 = (((_e1040 >> 16u) ^ _e1040) * 2146121005u);
            let _e1050 = (((_e1045 >> 15u) ^ _e1045) * 2221713035u);
            let _e1060 = (_e815 + 2654435773u);
            let _e1065 = (((_e1060 >> 16u) ^ _e1060) * 2146121005u);
            let _e1070 = (((_e1065 >> 15u) ^ _e1065) * 2221713035u);
            let _e1074 = (((_e1070 >> 16u) ^ _e1070) ^ _e813);
            let _e1079 = (((_e1074 >> 16u) ^ _e1074) * 2146121005u);
            let _e1084 = (((_e1079 >> 15u) ^ _e1079) * 2221713035u);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = ((((f32(((_e1050 >> 24u) ^ (_e1050 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e1017));
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = ((((f32(((_e1084 >> 24u) ^ (_e1084 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e1023));
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e962 * ((_e951 * 2f) + -1f));
        }
        default: {
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    }
    let _e1118 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_offset_u002e_sroa_u002e_9_u002e_0_;
    let _e1120 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_offset_u002e_sroa_u002e_6_u002e_0_;
    let _e1122 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_offset_u002e_sroa_u002e_0_u002e_0_;
    let _e1139 = desc[(0u + 19u)];
    let _e1142 = (1f - bitcast<f32>(_e1139));
    let _e1147 = desc[(0u + 16u)];
    let _e1153 = desc[(0u + 17u)];
    let _e1159 = desc[(0u + 18u)];
    let _e1164 = (bitcast<f32>(_e1147) + (((_e849 * 2f) + -1f) * _e1142));
    let _e1165 = (bitcast<f32>(_e1153) + (((_e883 * 2f) + -1f) * _e1142));
    let _e1166 = ((((_e917 * 2f) + -1f) * _e1142) + bitcast<f32>(_e1159));
    if ((((_e1164 * _e1164) + (_e1165 * _e1165)) + (_e1166 * _e1166)) > 0.000000000001f) {
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e1164, _e1165, _e1166)).x;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e1164, _e1165, _e1166)).y;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e1164, _e1165, _e1166)).z;
    } else {
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = 0f;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = 0f;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = 0f;
    }
    let _e1193 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_direction_u002e_sroa_u002e_0_u002e_0_;
    let _e1195 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_direction_u002e_sroa_u002e_5_u002e_0_;
    let _e1197 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_238_u002e_direction_u002e_sroa_u002e_7_u002e_0_;
    let _e1199 = (_e815 + 2654435778u);
    let _e1204 = (((_e1199 >> 16u) ^ _e1199) * 2146121005u);
    let _e1209 = (((_e1204 >> 15u) ^ _e1204) * 2221713035u);
    let _e1213 = (((_e1209 >> 16u) ^ _e1209) ^ _e813);
    let _e1218 = (((_e1213 >> 16u) ^ _e1213) * 2146121005u);
    let _e1223 = (((_e1218 >> 15u) ^ _e1218) * 2221713035u);
    let _e1233 = (_e815 + 2654435776u);
    let _e1238 = (((_e1233 >> 16u) ^ _e1233) * 2146121005u);
    let _e1243 = (((_e1238 >> 15u) ^ _e1238) * 2221713035u);
    let _e1247 = (((_e1243 >> 16u) ^ _e1243) ^ _e813);
    let _e1252 = (((_e1247 >> 16u) ^ _e1247) * 2146121005u);
    let _e1257 = (((_e1252 >> 15u) ^ _e1252) * 2221713035u);
    let _e1267 = (_e815 + 2654435775u);
    let _e1272 = (((_e1267 >> 16u) ^ _e1267) * 2146121005u);
    let _e1277 = (((_e1272 >> 15u) ^ _e1272) * 2221713035u);
    let _e1281 = (((_e1277 >> 16u) ^ _e1277) ^ _e813);
    let _e1286 = (((_e1281 >> 16u) ^ _e1281) * 2146121005u);
    let _e1291 = (((_e1286 >> 15u) ^ _e1286) * 2221713035u);
    let _e1304 = desc[(0u + 20u)];
    let _e1310 = desc[(0u + 21u)];
    let _e1312 = mix(bitcast<f32>(_e1304), bitcast<f32>(_e1310), (f32(((_e1291 >> 24u) ^ (_e1291 >> 8u))) * 0.000000059604645f));
    let _e1317 = desc[(0u + 22u)];
    let _e1323 = desc[(0u + 23u)];
    let _e1330 = desc[(0u + 29u)];
    let _e1331 = bitcast<f32>(_e1330);
    let _e1336 = desc[(0u + 9u)];
    let _e1342 = desc[(0u + 10u)];
    let _e1348 = desc[(0u + 11u)];
    let _e1350 = (_e1122 + bitcast<f32>(_e1336));
    let _e1351 = (_e1120 + bitcast<f32>(_e1342));
    let _e1352 = (_e1118 + bitcast<f32>(_e1348));
    let _e1357 = desc[(0u + 24u)];
    let _e1363 = desc[(0u + 25u)];
    let _e1367 = desc[0u];
    let _e1373 = desc[(0u + 1u)];
    let _e1379 = desc[(0u + 2u)];
    let _e1385 = desc[(0u + 3u)];
    let _e1391 = desc[(0u + 4u)];
    let _e1397 = desc[(0u + 5u)];
    let _e1403 = desc[(0u + 6u)];
    let _e1409 = desc[(0u + 7u)];
    let _e1415 = desc[(0u + 62u)];
    let _e1421 = desc[(0u + 63u)];
    let _e1427 = desc[(0u + 64u)];
    let _e1433 = desc[(0u + 65u)];
    let _e1439 = desc[(0u + 66u)];
    let _e1445 = desc[(0u + 67u)];
    let _e1457 = desc[(0u + 26u)];
    let _e1463 = desc[(0u + 27u)];
    let _e1469 = desc[(0u + 28u)];
    let _e1476 = desc[(0u + 61u)];
    let _e1478 = (0u + 36u);
    let _e1483 = desc[(0u + 68u)];
    let _e1488 = desc[(0u + 35u)];
    let _e1493 = desc[(0u + 34u)];
    let _e1499 = desc[(0u + 33u)];
    let _e1505 = desc[(0u + 32u)];
    let _e1511 = desc[(0u + 31u)];
    let _e1517 = desc[(0u + 30u)];
    let _e1531 = (_e815 + 2654435777u);
    let _e1536 = (((_e1531 >> 16u) ^ _e1531) * 2146121005u);
    let _e1541 = (((_e1536 >> 15u) ^ _e1536) * 2221713035u);
    let _e1545 = (((_e1541 >> 16u) ^ _e1541) ^ _e813);
    let _e1550 = (((_e1545 >> 16u) ^ _e1545) * 2146121005u);
    let _e1555 = (((_e1550 >> 15u) ^ _e1550) * 2221713035u);
    spawned[(0u + 32u)] = bitcast<u32>(_e1350);
    spawned[(0u + 33u)] = bitcast<u32>(_e1351);
    spawned[(0u + 34u)] = bitcast<u32>(_e1352);
    spawned[(0u + 35u)] = bitcast<u32>((_e1193 * _e1312));
    spawned[(0u + 36u)] = bitcast<u32>((_e1195 * _e1312));
    spawned[(0u + 37u)] = bitcast<u32>((_e1197 * _e1312));
    spawned[(0u + 38u)] = bitcast<u32>(0f);
    spawned[(0u + 39u)] = bitcast<u32>(mix(bitcast<f32>(_e1317), bitcast<f32>(_e1323), (f32(((_e1257 >> 24u) ^ (_e1257 >> 8u))) * 0.000000059604645f)));
    spawned[(0u + 40u)] = bitcast<u32>(bitcast<f32>(_e1357));
    spawned[(0u + 41u)] = bitcast<u32>(bitcast<f32>(_e1363));
    spawned[(0u + 42u)] = bitcast<u32>(bitcast<f32>(_e1367));
    spawned[(0u + 43u)] = bitcast<u32>(bitcast<f32>(_e1373));
    spawned[(0u + 44u)] = bitcast<u32>(bitcast<f32>(_e1379));
    spawned[(0u + 45u)] = bitcast<u32>(bitcast<f32>(_e1385));
    spawned[(0u + 46u)] = bitcast<u32>(bitcast<f32>(_e1391));
    spawned[(0u + 47u)] = bitcast<u32>(bitcast<f32>(_e1397));
    spawned[(0u + 48u)] = bitcast<u32>(bitcast<f32>(_e1403));
    spawned[(0u + 49u)] = bitcast<u32>(bitcast<f32>(_e1409));
    spawned[(0u + 50u)] = _e97;
    spawned[(0u + 51u)] = bitcast<u32>(-(dot(vec3<f32>((_e1350 - bitcast<f32>(_e1415)), (_e1351 - bitcast<f32>(_e1421)), (_e1352 - bitcast<f32>(_e1427))), vec3<f32>(bitcast<f32>(_e1433), bitcast<f32>(_e1439), bitcast<f32>(_e1445)))));
    spawned[(0u + 52u)] = bitcast<u32>(bitcast<f32>(_e1457));
    spawned[(0u + 53u)] = bitcast<u32>(bitcast<f32>(_e1463));
    spawned[(0u + 54u)] = bitcast<u32>(select(0f, ((f32(((_e1555 >> 24u) ^ (_e1555 >> 8u))) * 0.000000059604645f) * 6.2831855f), (_e1331 > 0f)));
    spawned[(0u + 55u)] = bitcast<u32>(mix(bitcast<f32>(_e1469), _e1331, (f32(((_e1223 >> 24u) ^ (_e1223 >> 8u))) * 0.000000059604645f)));
    spawned[(0u + 56u)] = bitcast<u32>(0f);
    spawned[(0u + 57u)] = bitcast<u32>(bitcast<f32>(_e1517));
    spawned[(0u + 58u)] = bitcast<u32>(bitcast<f32>(_e1511));
    spawned[(0u + 59u)] = bitcast<u32>(bitcast<f32>(_e1505));
    spawned[(0u + 60u)] = bitcast<u32>(bitcast<f32>(_e1499));
    spawned[(0u + 61u)] = bitcast<u32>(bitcast<f32>(_e1493));
    spawned[(0u + 62u)] = _e1488;
    spawned[(0u + 63u)] = _e1483;
    let _e1728 = (0u + 64u);
    let _e1731 = desc[_e1478];
    spawned[_e1728] = _e1731;
    let _e1738 = desc[(_e1478 + 1u)];
    spawned[(_e1728 + 1u)] = _e1738;
    let _e1747 = desc[(_e1478 + 2u)];
    spawned[(_e1728 + 2u)] = _e1747;
    let _e1756 = desc[(_e1478 + 3u)];
    spawned[(_e1728 + 3u)] = _e1756;
    let _e1765 = desc[(_e1478 + 4u)];
    spawned[(_e1728 + 4u)] = _e1765;
    let _e1774 = desc[(_e1478 + 5u)];
    spawned[(_e1728 + 5u)] = _e1774;
    let _e1783 = desc[(_e1478 + 6u)];
    spawned[(_e1728 + 6u)] = _e1783;
    let _e1792 = desc[(_e1478 + 7u)];
    spawned[(_e1728 + 7u)] = _e1792;
    let _e1801 = desc[(_e1478 + 8u)];
    spawned[(_e1728 + 8u)] = _e1801;
    let _e1810 = desc[(_e1478 + 9u)];
    spawned[(_e1728 + 9u)] = _e1810;
    let _e1819 = desc[(_e1478 + 10u)];
    spawned[(_e1728 + 10u)] = _e1819;
    let _e1828 = desc[(_e1478 + 11u)];
    spawned[(_e1728 + 11u)] = _e1828;
    let _e1837 = desc[(_e1478 + 12u)];
    spawned[(_e1728 + 12u)] = _e1837;
    let _e1846 = desc[(_e1478 + 13u)];
    spawned[(_e1728 + 13u)] = _e1846;
    let _e1855 = desc[(_e1478 + 14u)];
    spawned[(_e1728 + 14u)] = _e1855;
    let _e1864 = desc[(_e1478 + 15u)];
    spawned[(_e1728 + 15u)] = _e1864;
    let _e1873 = desc[(_e1478 + 16u)];
    spawned[(_e1728 + 16u)] = _e1873;
    let _e1882 = desc[(_e1478 + 17u)];
    spawned[(_e1728 + 17u)] = _e1882;
    let _e1891 = desc[(_e1478 + 18u)];
    spawned[(_e1728 + 18u)] = _e1891;
    let _e1900 = desc[(_e1478 + 19u)];
    spawned[(_e1728 + 19u)] = _e1900;
    let _e1909 = desc[(_e1478 + 20u)];
    spawned[(_e1728 + 20u)] = _e1909;
    let _e1918 = desc[(_e1478 + 21u)];
    spawned[(_e1728 + 21u)] = _e1918;
    let _e1927 = desc[(_e1478 + 22u)];
    spawned[(_e1728 + 22u)] = _e1927;
    let _e1936 = desc[(_e1478 + 23u)];
    spawned[(_e1728 + 23u)] = _e1936;
    let _e1945 = desc[(_e1478 + 24u)];
    spawned[(_e1728 + 24u)] = _e1945;
    spawned[(0u + 89u)] = _e1476;
    spawned[(0u + 90u)] = select(0u, 1u, (_e1476 != 0u));
    spawned[(0u + 91u)] = 0u;
    spawned[0u] = bitcast<u32>(_e1350);
    spawned[(0u + 1u)] = bitcast<u32>(_e1351);
    spawned[(0u + 2u)] = bitcast<u32>(_e1352);
    let _e1977 = (0u + 3u);
    spawned[_e1977] = 0u;
    spawned[(_e1977 + 1u)] = 0u;
    spawned[(_e1977 + 2u)] = 0u;
    spawned[(_e1977 + 3u)] = 0u;
    spawned[(_e1977 + 4u)] = 0u;
    spawned[(_e1977 + 5u)] = 0u;
    spawned[(_e1977 + 6u)] = 0u;
    spawned[(_e1977 + 7u)] = 0u;
    spawned[(_e1977 + 8u)] = 0u;
    spawned[(_e1977 + 9u)] = 0u;
    spawned[(_e1977 + 10u)] = 0u;
    spawned[(_e1977 + 11u)] = 0u;
    spawned[(_e1977 + 12u)] = 0u;
    spawned[(_e1977 + 13u)] = 0u;
    spawned[(_e1977 + 14u)] = 0u;
    spawned[(_e1977 + 15u)] = 0u;
    spawned[(_e1977 + 16u)] = 0u;
    spawned[(_e1977 + 17u)] = 0u;
    spawned[(_e1977 + 18u)] = 0u;
    spawned[(_e1977 + 19u)] = 0u;
    spawned[(_e1977 + 20u)] = 0u;
    spawned[(_e1977 + 21u)] = 0u;
    spawned[(_e1977 + 22u)] = 0u;
    spawned[(_e1977 + 23u)] = 0u;
    spawned[(_e1977 + 24u)] = 0u;
    spawned[(_e1977 + 25u)] = 0u;
    spawned[(_e1977 + 26u)] = 0u;
    spawned[(_e1977 + 27u)] = 0u;
    spawned[(_e1977 + 28u)] = 0u;
    let _e2096 = uniform_struct_0_0_.f19_.x;
    let _e2100 = uniform_struct_0_0_.f19_.y;
    let _e2104 = uniform_struct_0_0_.f19_.z;
    let _e2108 = uniform_struct_0_0_.f19_.w;
    let _e2112 = uniform_struct_0_0_.f20_.x;
    let _e2116 = uniform_struct_0_0_.f20_.y;
    let _e2126 = (0u + 32u);
    let _e2129 = spawned[_e2126];
    let _e2135 = spawned[(0u + 33u)];
    let _e2141 = spawned[(0u + 34u)];
    let _e2146 = uniform_struct_0_0_.f44_.x;
    let _e2150 = uniform_struct_0_0_.f44_.y;
    let _e2154 = uniform_struct_0_0_.f44_.z;
    let _e2168 = -(dot(vec3<f32>(((bitcast<f32>(_e2129) - _e2146) - _e2096), ((bitcast<f32>(_e2135) - _e2150) - _e2100), ((bitcast<f32>(_e2141) - _e2154) - _e2104)), vec3<f32>(_e2108, _e2112, _e2116)));
    spawned[(0u + 51u)] = bitcast<u32>(_e2168);
    let _e2175 = (_e77 * 92u);
    let _e2178 = spawned[_e2126];
    storage_0_2_[_e2175] = bitcast<f32>(_e2178);
    let _e2188 = spawned[(0u + 33u)];
    storage_0_2_[(_e2175 | 1u)] = bitcast<f32>(_e2188);
    let _e2198 = spawned[(0u + 34u)];
    storage_0_2_[(_e2175 | 2u)] = bitcast<f32>(_e2198);
    let _e2208 = spawned[(0u + 35u)];
    storage_0_2_[(_e2175 | 3u)] = bitcast<f32>(_e2208);
    let _e2218 = spawned[(0u + 36u)];
    storage_0_2_[(_e2175 + 4u)] = bitcast<f32>(_e2218);
    let _e2228 = spawned[(0u + 37u)];
    storage_0_2_[(_e2175 + 5u)] = bitcast<f32>(_e2228);
    let _e2238 = spawned[(0u + 38u)];
    storage_0_2_[(_e2175 + 6u)] = bitcast<f32>(_e2238);
    let _e2248 = spawned[(0u + 39u)];
    storage_0_2_[(_e2175 + 7u)] = bitcast<f32>(_e2248);
    let _e2258 = spawned[(0u + 40u)];
    storage_0_2_[(_e2175 + 8u)] = bitcast<f32>(_e2258);
    let _e2268 = spawned[(0u + 41u)];
    storage_0_2_[(_e2175 + 9u)] = bitcast<f32>(_e2268);
    let _e2278 = spawned[(0u + 42u)];
    storage_0_2_[(_e2175 + 10u)] = bitcast<f32>(_e2278);
    let _e2288 = spawned[(0u + 43u)];
    storage_0_2_[(_e2175 + 11u)] = bitcast<f32>(_e2288);
    let _e2298 = spawned[(0u + 44u)];
    storage_0_2_[(_e2175 + 12u)] = bitcast<f32>(_e2298);
    let _e2308 = spawned[(0u + 45u)];
    storage_0_2_[(_e2175 + 13u)] = bitcast<f32>(_e2308);
    let _e2318 = spawned[(0u + 46u)];
    storage_0_2_[(_e2175 + 14u)] = bitcast<f32>(_e2318);
    let _e2328 = spawned[(0u + 47u)];
    storage_0_2_[(_e2175 + 15u)] = bitcast<f32>(_e2328);
    let _e2338 = spawned[(0u + 48u)];
    storage_0_2_[(_e2175 + 16u)] = bitcast<f32>(_e2338);
    let _e2348 = spawned[(0u + 49u)];
    storage_0_2_[(_e2175 + 17u)] = bitcast<f32>(_e2348);
    let _e2358 = spawned[(0u + 50u)];
    storage_0_2_[(_e2175 + 18u)] = bitcast<f32>(_e2358);
    storage_0_2_[(_e2175 + 19u)] = _e2168;
    let _e2372 = spawned[(0u + 52u)];
    storage_0_2_[(_e2175 + 20u)] = bitcast<f32>(_e2372);
    let _e2382 = spawned[(0u + 53u)];
    storage_0_2_[(_e2175 + 21u)] = bitcast<f32>(_e2382);
    let _e2392 = spawned[(0u + 54u)];
    storage_0_2_[(_e2175 + 22u)] = bitcast<f32>(_e2392);
    let _e2402 = spawned[(0u + 55u)];
    storage_0_2_[(_e2175 + 23u)] = bitcast<f32>(_e2402);
    let _e2412 = spawned[(0u + 56u)];
    storage_0_2_[(_e2175 + 24u)] = bitcast<f32>(_e2412);
    let _e2422 = spawned[(0u + 57u)];
    storage_0_2_[(_e2175 + 25u)] = bitcast<f32>(_e2422);
    let _e2432 = spawned[(0u + 58u)];
    storage_0_2_[(_e2175 + 26u)] = bitcast<f32>(_e2432);
    let _e2442 = spawned[(0u + 59u)];
    storage_0_2_[(_e2175 + 27u)] = bitcast<f32>(_e2442);
    let _e2452 = spawned[(0u + 60u)];
    storage_0_2_[(_e2175 + 28u)] = bitcast<f32>(_e2452);
    let _e2462 = spawned[(0u + 61u)];
    storage_0_2_[(_e2175 + 29u)] = bitcast<f32>(_e2462);
    let _e2472 = spawned[(0u + 62u)];
    storage_0_2_[(_e2175 + 30u)] = f32(_e2472);
    let _e2482 = spawned[(0u + 63u)];
    storage_0_2_[(_e2175 + 31u)] = f32(_e2482);
    let _e2490 = spawned[(0u + 64u)];
    let _e2496 = spawned[(0u + 65u)];
    let _e2502 = spawned[(0u + 66u)];
    let _e2508 = spawned[(0u + 67u)];
    let _e2514 = spawned[(0u + 68u)];
    let _e2520 = spawned[(0u + 69u)];
    let _e2526 = spawned[(0u + 70u)];
    let _e2532 = spawned[(0u + 71u)];
    let _e2538 = spawned[(0u + 72u)];
    let _e2544 = spawned[(0u + 73u)];
    let _e2550 = spawned[(0u + 74u)];
    let _e2556 = spawned[(0u + 75u)];
    let _e2562 = spawned[(0u + 76u)];
    let _e2568 = spawned[(0u + 77u)];
    let _e2574 = spawned[(0u + 78u)];
    let _e2580 = spawned[(0u + 79u)];
    let _e2586 = spawned[(0u + 80u)];
    let _e2592 = spawned[(0u + 81u)];
    let _e2598 = spawned[(0u + 82u)];
    let _e2604 = spawned[(0u + 83u)];
    let _e2610 = spawned[(0u + 84u)];
    let _e2616 = spawned[(0u + 85u)];
    let _e2622 = spawned[(0u + 86u)];
    let _e2628 = spawned[(0u + 87u)];
    let _e2634 = spawned[(0u + 88u)];
    storage_0_2_[(_e2175 + 32u)] = bitcast<f32>(_e2634);
    storage_0_2_[(_e2175 + 33u)] = bitcast<f32>(_e2490);
    storage_0_2_[(_e2175 + 34u)] = bitcast<f32>(_e2496);
    storage_0_2_[(_e2175 + 35u)] = bitcast<f32>(_e2502);
    storage_0_2_[(_e2175 + 36u)] = bitcast<f32>(_e2508);
    storage_0_2_[(_e2175 + 37u)] = bitcast<f32>(_e2514);
    storage_0_2_[(_e2175 + 38u)] = bitcast<f32>(_e2520);
    storage_0_2_[(_e2175 + 39u)] = bitcast<f32>(_e2526);
    storage_0_2_[(_e2175 + 40u)] = bitcast<f32>(_e2532);
    storage_0_2_[(_e2175 + 41u)] = bitcast<f32>(_e2538);
    storage_0_2_[(_e2175 + 42u)] = bitcast<f32>(_e2544);
    storage_0_2_[(_e2175 + 43u)] = bitcast<f32>(_e2550);
    storage_0_2_[(_e2175 + 44u)] = bitcast<f32>(_e2556);
    storage_0_2_[(_e2175 + 45u)] = bitcast<f32>(_e2562);
    storage_0_2_[(_e2175 + 46u)] = bitcast<f32>(_e2568);
    storage_0_2_[(_e2175 + 47u)] = bitcast<f32>(_e2574);
    storage_0_2_[(_e2175 + 48u)] = bitcast<f32>(_e2580);
    storage_0_2_[(_e2175 + 49u)] = bitcast<f32>(_e2586);
    storage_0_2_[(_e2175 + 50u)] = bitcast<f32>(_e2592);
    storage_0_2_[(_e2175 + 51u)] = bitcast<f32>(_e2598);
    storage_0_2_[(_e2175 + 52u)] = bitcast<f32>(_e2604);
    storage_0_2_[(_e2175 + 53u)] = bitcast<f32>(_e2610);
    storage_0_2_[(_e2175 + 54u)] = bitcast<f32>(_e2616);
    storage_0_2_[(_e2175 + 55u)] = bitcast<f32>(_e2622);
    storage_0_2_[(_e2175 + 56u)] = bitcast<f32>(_e2628);
    let _e2742 = spawned[(0u + 89u)];
    storage_0_2_[(_e2175 + 57u)] = f32(_e2742);
    let _e2752 = spawned[(0u + 90u)];
    storage_0_2_[(_e2175 + 58u)] = f32(_e2752);
    let _e2762 = spawned[(0u + 91u)];
    storage_0_2_[(_e2175 + 59u)] = f32(_e2762);
    word_u002e_sroa_u002e_0_u002e_0_3 = 0u;
    loop {
        let _e2771 = word_u002e_sroa_u002e_0_u002e_0_3;
        let _e2776 = spawned[(0u + _e2771)];
        storage_0_2_[((_e2175 + 60u) + _e2771)] = bitcast<f32>(_e2776);
        let _e2781 = (_e2771 + 1u);
        if (_e2781 == 32u) {
            break;
        } else {
            word_u002e_sroa_u002e_0_u002e_0_3 = _e2781;
            continue;
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_subevents(@builtin(global_invocation_id) global_invocation_id_6: vec3<u32>) {
    var _27_: array<u32, 92>;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_16_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_16_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_16_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_direction_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_direction_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_direction_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_offset_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_offset_u002e_sroa_u002e_6_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_offset_u002e_sroa_u002e_9_u002e_0_: f32;
    var desc_1: array<u32, 69>;
    var index_u002e_sroa_u002e_0_u002e_0_1: u32;
    var word_u002e_sroa_u002e_0_u002e_0_4: u32;

    let _e7 = uniform_struct_0_0_.f41_.x;
    let _e11 = uniform_struct_0_0_.f41_.y;
    let _e15 = uniform_struct_0_0_.f41_.z;
    let _e19 = uniform_struct_0_0_.f41_.w;
    let _e23 = uniform_struct_0_0_.f42_.x;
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
    index_u002e_sroa_u002e_0_u002e_0_1 = 0u;
    loop {
        let _e428 = index_u002e_sroa_u002e_0_u002e_0_1;
        let _e436 = uniform_struct_0_0_.f1_.y;
        let _e449 = atomicAdd((&atomic_storage_0_3_[u32(_e436)]), 1u);
        let _e450 = (_e449 + bitcast<u32>(_e122));
        if (_e450 < u32(_e153)) {
            let _e455 = uniform_struct_0_0_.f6_.x;
            let _e459 = uniform_struct_0_0_.f6_.y;
            let _e463 = uniform_struct_0_0_.f6_.z;
            let _e467 = uniform_struct_0_0_.f6_.w;
            let _e471 = uniform_struct_0_0_.f8_.x;
            let _e475 = uniform_struct_0_0_.f8_.y;
            let _e479 = uniform_struct_0_0_.f8_.z;
            let _e487 = uniform_struct_0_0_.f3_.x;
            let _e491 = uniform_struct_0_0_.f3_.y;
            let _e495 = uniform_struct_0_0_.f3_.z;
            let _e499 = uniform_struct_0_0_.f3_.w;
            let _e507 = uniform_struct_0_0_.f2_.y;
            let _e511 = uniform_struct_0_0_.f2_.z;
            let _e515 = uniform_struct_0_0_.f2_.w;
            let _e519 = uniform_struct_0_0_.f9_.x;
            let _e523 = uniform_struct_0_0_.f9_.y;
            let _e527 = uniform_struct_0_0_.f9_.z;
            let _e531 = uniform_struct_0_0_.f9_.w;
            let _e535 = uniform_struct_0_0_.f10_.x;
            let _e539 = uniform_struct_0_0_.f10_.y;
            let _e543 = uniform_struct_0_0_.f10_.z;
            let _e547 = uniform_struct_0_0_.f10_.w;
            let _e551 = uniform_struct_0_0_.f7_.x;
            let _e563 = uniform_struct_0_0_.f7_.w;
            let _e567 = uniform_struct_0_0_.f26_.x;
            let _e571 = uniform_struct_0_0_.f26_.y;
            let _e583 = uniform_struct_0_0_.f28_.x;
            let _e587 = uniform_struct_0_0_.f28_.y;
            let _e591 = uniform_struct_0_0_.f28_.z;
            let _e595 = uniform_struct_0_0_.f28_.w;
            let _e599 = uniform_struct_0_0_.f29_.x;
            let _e615 = uniform_struct_0_0_.f45_.x;
            let _e631 = uniform_struct_0_0_.f40_.x;
            let _e647 = uniform_struct_0_0_.f19_.x;
            let _e651 = uniform_struct_0_0_.f19_.y;
            let _e655 = uniform_struct_0_0_.f19_.z;
            let _e659 = uniform_struct_0_0_.f19_.w;
            let _e663 = uniform_struct_0_0_.f20_.x;
            let _e667 = uniform_struct_0_0_.f20_.y;
            let _e681 = uniform_struct_0_0_.f31_.x;
            let _e697 = uniform_struct_0_0_.f32_.x;
            let _e701 = uniform_struct_0_0_.f32_.y;
            let _e705 = uniform_struct_0_0_.f32_.z;
            let _e709 = uniform_struct_0_0_.f32_.w;
            let _e713 = uniform_struct_0_0_.f33_.x;
            let _e717 = uniform_struct_0_0_.f33_.y;
            let _e729 = uniform_struct_0_0_.f34_.x;
            let _e733 = uniform_struct_0_0_.f34_.y;
            let _e737 = uniform_struct_0_0_.f34_.z;
            let _e741 = uniform_struct_0_0_.f34_.w;
            let _e745 = uniform_struct_0_0_.f35_.x;
            let _e749 = uniform_struct_0_0_.f35_.y;
            let _e761 = uniform_struct_0_0_.f36_.x;
            let _e765 = uniform_struct_0_0_.f36_.y;
            let _e769 = uniform_struct_0_0_.f36_.z;
            let _e773 = uniform_struct_0_0_.f36_.w;
            let _e777 = uniform_struct_0_0_.f37_.x;
            let _e781 = uniform_struct_0_0_.f37_.y;
            let _e793 = uniform_struct_0_0_.f38_.x;
            let _e797 = uniform_struct_0_0_.f38_.y;
            let _e801 = uniform_struct_0_0_.f38_.z;
            let _e805 = uniform_struct_0_0_.f38_.w;
            let _e809 = uniform_struct_0_0_.f39_.x;
            let _e813 = uniform_struct_0_0_.f39_.y;
            desc_1[(0u + 8u)] = (_e114 ^ bitcast<u32>(_e147));
            desc_1[(0u + 9u)] = bitcast<u32>(_e72);
            desc_1[(0u + 10u)] = bitcast<u32>(_e77);
            desc_1[(0u + 11u)] = bitcast<u32>(_e82);
            desc_1[(0u + 12u)] = u32(_e467);
            desc_1[(0u + 13u)] = bitcast<u32>(_e455);
            desc_1[(0u + 14u)] = bitcast<u32>(_e459);
            desc_1[(0u + 15u)] = bitcast<u32>(_e463);
            desc_1[(0u + 16u)] = bitcast<u32>(_e471);
            desc_1[(0u + 17u)] = bitcast<u32>(_e475);
            desc_1[(0u + 18u)] = bitcast<u32>(_e479);
            desc_1[(0u + 19u)] = bitcast<u32>(_e515);
            desc_1[(0u + 20u)] = bitcast<u32>(_e487);
            desc_1[(0u + 21u)] = bitcast<u32>(_e491);
            desc_1[(0u + 22u)] = bitcast<u32>(_e507);
            desc_1[(0u + 23u)] = bitcast<u32>(_e511);
            desc_1[(0u + 24u)] = bitcast<u32>(_e495);
            desc_1[(0u + 25u)] = bitcast<u32>(_e499);
            desc_1[0u] = bitcast<u32>(_e519);
            desc_1[(0u + 1u)] = bitcast<u32>(_e523);
            desc_1[(0u + 2u)] = bitcast<u32>(_e527);
            desc_1[(0u + 3u)] = bitcast<u32>(_e531);
            desc_1[(0u + 4u)] = bitcast<u32>(_e535);
            desc_1[(0u + 5u)] = bitcast<u32>(_e539);
            desc_1[(0u + 6u)] = bitcast<u32>(_e543);
            desc_1[(0u + 7u)] = bitcast<u32>(_e547);
            desc_1[(0u + 26u)] = bitcast<u32>(_e563);
            desc_1[(0u + 27u)] = bitcast<u32>(_e551);
            desc_1[(0u + 28u)] = bitcast<u32>(_e567);
            desc_1[(0u + 29u)] = bitcast<u32>(_e571);
            desc_1[(0u + 30u)] = bitcast<u32>(_e583);
            desc_1[(0u + 31u)] = bitcast<u32>(_e587);
            desc_1[(0u + 32u)] = bitcast<u32>(_e599);
            desc_1[(0u + 33u)] = bitcast<u32>(_e591);
            desc_1[(0u + 34u)] = bitcast<u32>(_e595);
            desc_1[(0u + 35u)] = u32(_e615);
            desc_1[(0u + 36u)] = bitcast<u32>(_e697);
            desc_1[(0u + 37u)] = bitcast<u32>(_e701);
            desc_1[(0u + 38u)] = bitcast<u32>(_e705);
            desc_1[(0u + 39u)] = bitcast<u32>(_e709);
            desc_1[(0u + 40u)] = bitcast<u32>(_e713);
            desc_1[(0u + 41u)] = bitcast<u32>(_e717);
            desc_1[(0u + 42u)] = bitcast<u32>(_e729);
            desc_1[(0u + 43u)] = bitcast<u32>(_e733);
            desc_1[(0u + 44u)] = bitcast<u32>(_e737);
            desc_1[(0u + 45u)] = bitcast<u32>(_e741);
            desc_1[(0u + 46u)] = bitcast<u32>(_e745);
            desc_1[(0u + 47u)] = bitcast<u32>(_e749);
            desc_1[(0u + 48u)] = bitcast<u32>(_e761);
            desc_1[(0u + 49u)] = bitcast<u32>(_e765);
            desc_1[(0u + 50u)] = bitcast<u32>(_e769);
            desc_1[(0u + 51u)] = bitcast<u32>(_e773);
            desc_1[(0u + 52u)] = bitcast<u32>(_e777);
            desc_1[(0u + 53u)] = bitcast<u32>(_e781);
            desc_1[(0u + 54u)] = bitcast<u32>(_e793);
            desc_1[(0u + 55u)] = bitcast<u32>(_e797);
            desc_1[(0u + 56u)] = bitcast<u32>(_e801);
            desc_1[(0u + 57u)] = bitcast<u32>(_e805);
            desc_1[(0u + 58u)] = bitcast<u32>(_e809);
            desc_1[(0u + 59u)] = bitcast<u32>(_e813);
            desc_1[(0u + 60u)] = bitcast<u32>(_e681);
            desc_1[(0u + 61u)] = u32(_e631);
            desc_1[(0u + 62u)] = bitcast<u32>(_e647);
            desc_1[(0u + 63u)] = bitcast<u32>(_e651);
            desc_1[(0u + 64u)] = bitcast<u32>(_e655);
            desc_1[(0u + 65u)] = bitcast<u32>(_e659);
            desc_1[(0u + 66u)] = bitcast<u32>(_e663);
            desc_1[(0u + 67u)] = bitcast<u32>(_e667);
            desc_1[(0u + 68u)] = _e85;
            let _e1026 = (_e450 * 92u);
            let _e1027 = (_e428 + _e114);
            let _e1032 = desc_1[(0u + 8u)];
            let _e1034 = (_e1027 << 4u);
            let _e1036 = (_e1034 + 2654435769u);
            let _e1041 = (((_e1036 >> 16u) ^ _e1036) * 2146121005u);
            let _e1046 = (((_e1041 >> 15u) ^ _e1041) * 2221713035u);
            let _e1050 = (((_e1046 >> 16u) ^ _e1046) ^ _e1032);
            let _e1055 = (((_e1050 >> 16u) ^ _e1050) * 2146121005u);
            let _e1060 = (((_e1055 >> 15u) ^ _e1055) * 2221713035u);
            let _e1068 = (f32(((_e1060 >> 24u) ^ (_e1060 >> 8u))) * 0.000000059604645f);
            let _e1070 = (_e1034 + 2654435770u);
            let _e1075 = (((_e1070 >> 16u) ^ _e1070) * 2146121005u);
            let _e1080 = (((_e1075 >> 15u) ^ _e1075) * 2221713035u);
            let _e1084 = (((_e1080 >> 16u) ^ _e1080) ^ _e1032);
            let _e1089 = (((_e1084 >> 16u) ^ _e1084) * 2146121005u);
            let _e1094 = (((_e1089 >> 15u) ^ _e1089) * 2221713035u);
            let _e1102 = (f32(((_e1094 >> 24u) ^ (_e1094 >> 8u))) * 0.000000059604645f);
            let _e1104 = (_e1034 + 2654435771u);
            let _e1109 = (((_e1104 >> 16u) ^ _e1104) * 2146121005u);
            let _e1114 = (((_e1109 >> 15u) ^ _e1109) * 2221713035u);
            let _e1118 = (((_e1114 >> 16u) ^ _e1114) ^ _e1032);
            let _e1123 = (((_e1118 >> 16u) ^ _e1118) * 2146121005u);
            let _e1128 = (((_e1123 >> 15u) ^ _e1123) * 2221713035u);
            let _e1136 = (f32(((_e1128 >> 24u) ^ (_e1128 >> 8u))) * 0.000000059604645f);
            let _e1138 = (_e1034 + 2654435772u);
            let _e1143 = (((_e1138 >> 16u) ^ _e1138) * 2146121005u);
            let _e1148 = (((_e1143 >> 15u) ^ _e1143) * 2221713035u);
            let _e1152 = (((_e1148 >> 16u) ^ _e1148) ^ _e1032);
            let _e1157 = (((_e1152 >> 16u) ^ _e1152) * 2146121005u);
            let _e1162 = (((_e1157 >> 15u) ^ _e1157) * 2221713035u);
            let _e1170 = (f32(((_e1162 >> 24u) ^ (_e1162 >> 8u))) * 0.000000059604645f);
            let _e1175 = desc_1[(0u + 12u)];
            let _e1180 = desc_1[(0u + 13u)];
            let _e1181 = bitcast<f32>(_e1180);
            switch _e1175 {
                case 1u: {
                    let _e1185 = ((_e1068 * 2f) + -1f);
                    let _e1189 = ((_e1102 * 2f) + -1f);
                    let _e1193 = ((_e1136 * 2f) + -1f);
                    if (((_e1193 * _e1193) + ((_e1185 * _e1185) + (_e1189 * _e1189))) > 0.000000000001f) {
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_16_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e1185, _e1189, _e1193)).x;
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_16_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e1185, _e1189, _e1193)).y;
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_16_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e1185, _e1189, _e1193)).z;
                    } else {
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_16_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_16_u002e_sroa_u002e_5_u002e_0_ = 0f;
                        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_16_u002e_sroa_u002e_7_u002e_0_ = 0f;
                    }
                    let _e1220 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_16_u002e_sroa_u002e_0_u002e_0_;
                    let _e1222 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_16_u002e_sroa_u002e_5_u002e_0_;
                    let _e1224 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_16_u002e_sroa_u002e_7_u002e_0_;
                    let _e1225 = (_e1181 * _e1170);
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = (_e1225 * _e1224);
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = (_e1225 * _e1222);
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e1225 * _e1220);
                }
                case 2u: {
                    let _e1236 = desc_1[(0u + 15u)];
                    let _e1242 = desc_1[(0u + 14u)];
                    let _e1245 = (_e1034 + 2654435774u);
                    let _e1250 = (((_e1245 >> 16u) ^ _e1245) * 2146121005u);
                    let _e1255 = (((_e1250 >> 15u) ^ _e1250) * 2221713035u);
                    let _e1259 = (((_e1255 >> 16u) ^ _e1255) ^ _e1032);
                    let _e1264 = (((_e1259 >> 16u) ^ _e1259) * 2146121005u);
                    let _e1269 = (((_e1264 >> 15u) ^ _e1264) * 2221713035u);
                    let _e1279 = (_e1034 + 2654435773u);
                    let _e1284 = (((_e1279 >> 16u) ^ _e1279) * 2146121005u);
                    let _e1289 = (((_e1284 >> 15u) ^ _e1284) * 2221713035u);
                    let _e1293 = (((_e1289 >> 16u) ^ _e1289) ^ _e1032);
                    let _e1298 = (((_e1293 >> 16u) ^ _e1293) * 2146121005u);
                    let _e1303 = (((_e1298 >> 15u) ^ _e1298) * 2221713035u);
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = ((((f32(((_e1269 >> 24u) ^ (_e1269 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e1236));
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = ((((f32(((_e1303 >> 24u) ^ (_e1303 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e1242));
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e1181 * ((_e1170 * 2f) + -1f));
                }
                default: {
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = 0f;
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = 0f;
                    _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
            }
            let _e1337 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_offset_u002e_sroa_u002e_9_u002e_0_;
            let _e1339 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_offset_u002e_sroa_u002e_6_u002e_0_;
            let _e1341 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_offset_u002e_sroa_u002e_0_u002e_0_;
            let _e1358 = desc_1[(0u + 19u)];
            let _e1361 = (1f - bitcast<f32>(_e1358));
            let _e1366 = desc_1[(0u + 16u)];
            let _e1372 = desc_1[(0u + 17u)];
            let _e1378 = desc_1[(0u + 18u)];
            let _e1383 = (bitcast<f32>(_e1366) + (((_e1068 * 2f) + -1f) * _e1361));
            let _e1384 = (bitcast<f32>(_e1372) + (((_e1102 * 2f) + -1f) * _e1361));
            let _e1385 = ((((_e1136 * 2f) + -1f) * _e1361) + bitcast<f32>(_e1378));
            if ((((_e1383 * _e1383) + (_e1384 * _e1384)) + (_e1385 * _e1385)) > 0.000000000001f) {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e1383, _e1384, _e1385)).x;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e1383, _e1384, _e1385)).y;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e1383, _e1384, _e1385)).z;
            } else {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = 0f;
            }
            let _e1412 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_direction_u002e_sroa_u002e_0_u002e_0_;
            let _e1414 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_direction_u002e_sroa_u002e_5_u002e_0_;
            let _e1416 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_170_u002e_direction_u002e_sroa_u002e_7_u002e_0_;
            let _e1418 = (_e1034 + 2654435778u);
            let _e1423 = (((_e1418 >> 16u) ^ _e1418) * 2146121005u);
            let _e1428 = (((_e1423 >> 15u) ^ _e1423) * 2221713035u);
            let _e1432 = (((_e1428 >> 16u) ^ _e1428) ^ _e1032);
            let _e1437 = (((_e1432 >> 16u) ^ _e1432) * 2146121005u);
            let _e1442 = (((_e1437 >> 15u) ^ _e1437) * 2221713035u);
            let _e1452 = (_e1034 + 2654435776u);
            let _e1457 = (((_e1452 >> 16u) ^ _e1452) * 2146121005u);
            let _e1462 = (((_e1457 >> 15u) ^ _e1457) * 2221713035u);
            let _e1466 = (((_e1462 >> 16u) ^ _e1462) ^ _e1032);
            let _e1471 = (((_e1466 >> 16u) ^ _e1466) * 2146121005u);
            let _e1476 = (((_e1471 >> 15u) ^ _e1471) * 2221713035u);
            let _e1486 = (_e1034 + 2654435775u);
            let _e1491 = (((_e1486 >> 16u) ^ _e1486) * 2146121005u);
            let _e1496 = (((_e1491 >> 15u) ^ _e1491) * 2221713035u);
            let _e1500 = (((_e1496 >> 16u) ^ _e1496) ^ _e1032);
            let _e1505 = (((_e1500 >> 16u) ^ _e1500) * 2146121005u);
            let _e1510 = (((_e1505 >> 15u) ^ _e1505) * 2221713035u);
            let _e1523 = desc_1[(0u + 20u)];
            let _e1529 = desc_1[(0u + 21u)];
            let _e1531 = mix(bitcast<f32>(_e1523), bitcast<f32>(_e1529), (f32(((_e1510 >> 24u) ^ (_e1510 >> 8u))) * 0.000000059604645f));
            let _e1536 = desc_1[(0u + 22u)];
            let _e1542 = desc_1[(0u + 23u)];
            let _e1549 = desc_1[(0u + 29u)];
            let _e1550 = bitcast<f32>(_e1549);
            let _e1555 = desc_1[(0u + 9u)];
            let _e1561 = desc_1[(0u + 10u)];
            let _e1567 = desc_1[(0u + 11u)];
            let _e1569 = (_e1341 + bitcast<f32>(_e1555));
            let _e1570 = (_e1339 + bitcast<f32>(_e1561));
            let _e1571 = (_e1337 + bitcast<f32>(_e1567));
            let _e1576 = desc_1[(0u + 24u)];
            let _e1582 = desc_1[(0u + 25u)];
            let _e1586 = desc_1[0u];
            let _e1592 = desc_1[(0u + 1u)];
            let _e1598 = desc_1[(0u + 2u)];
            let _e1604 = desc_1[(0u + 3u)];
            let _e1610 = desc_1[(0u + 4u)];
            let _e1616 = desc_1[(0u + 5u)];
            let _e1622 = desc_1[(0u + 6u)];
            let _e1628 = desc_1[(0u + 7u)];
            let _e1634 = desc_1[(0u + 62u)];
            let _e1640 = desc_1[(0u + 63u)];
            let _e1646 = desc_1[(0u + 64u)];
            let _e1652 = desc_1[(0u + 65u)];
            let _e1658 = desc_1[(0u + 66u)];
            let _e1664 = desc_1[(0u + 67u)];
            let _e1676 = desc_1[(0u + 26u)];
            let _e1682 = desc_1[(0u + 27u)];
            let _e1688 = desc_1[(0u + 28u)];
            let _e1695 = desc_1[(0u + 61u)];
            let _e1697 = (0u + 36u);
            let _e1702 = desc_1[(0u + 68u)];
            let _e1707 = desc_1[(0u + 35u)];
            let _e1712 = desc_1[(0u + 34u)];
            let _e1718 = desc_1[(0u + 33u)];
            let _e1724 = desc_1[(0u + 32u)];
            let _e1730 = desc_1[(0u + 31u)];
            let _e1736 = desc_1[(0u + 30u)];
            let _e1750 = (_e1034 + 2654435777u);
            let _e1755 = (((_e1750 >> 16u) ^ _e1750) * 2146121005u);
            let _e1760 = (((_e1755 >> 15u) ^ _e1755) * 2221713035u);
            let _e1764 = (((_e1760 >> 16u) ^ _e1760) ^ _e1032);
            let _e1769 = (((_e1764 >> 16u) ^ _e1764) * 2146121005u);
            let _e1774 = (((_e1769 >> 15u) ^ _e1769) * 2221713035u);
            _27_[(0u + 32u)] = bitcast<u32>(_e1569);
            _27_[(0u + 33u)] = bitcast<u32>(_e1570);
            _27_[(0u + 34u)] = bitcast<u32>(_e1571);
            _27_[(0u + 35u)] = bitcast<u32>((_e1412 * _e1531));
            _27_[(0u + 36u)] = bitcast<u32>((_e1414 * _e1531));
            _27_[(0u + 37u)] = bitcast<u32>((_e1416 * _e1531));
            _27_[(0u + 38u)] = bitcast<u32>(0f);
            _27_[(0u + 39u)] = bitcast<u32>(mix(bitcast<f32>(_e1536), bitcast<f32>(_e1542), (f32(((_e1476 >> 24u) ^ (_e1476 >> 8u))) * 0.000000059604645f)));
            _27_[(0u + 40u)] = bitcast<u32>(bitcast<f32>(_e1576));
            _27_[(0u + 41u)] = bitcast<u32>(bitcast<f32>(_e1582));
            _27_[(0u + 42u)] = bitcast<u32>(bitcast<f32>(_e1586));
            _27_[(0u + 43u)] = bitcast<u32>(bitcast<f32>(_e1592));
            _27_[(0u + 44u)] = bitcast<u32>(bitcast<f32>(_e1598));
            _27_[(0u + 45u)] = bitcast<u32>(bitcast<f32>(_e1604));
            _27_[(0u + 46u)] = bitcast<u32>(bitcast<f32>(_e1610));
            _27_[(0u + 47u)] = bitcast<u32>(bitcast<f32>(_e1616));
            _27_[(0u + 48u)] = bitcast<u32>(bitcast<f32>(_e1622));
            _27_[(0u + 49u)] = bitcast<u32>(bitcast<f32>(_e1628));
            _27_[(0u + 50u)] = _e1027;
            _27_[(0u + 51u)] = bitcast<u32>(-(dot(vec3<f32>((_e1569 - bitcast<f32>(_e1634)), (_e1570 - bitcast<f32>(_e1640)), (_e1571 - bitcast<f32>(_e1646))), vec3<f32>(bitcast<f32>(_e1652), bitcast<f32>(_e1658), bitcast<f32>(_e1664)))));
            _27_[(0u + 52u)] = bitcast<u32>(bitcast<f32>(_e1676));
            _27_[(0u + 53u)] = bitcast<u32>(bitcast<f32>(_e1682));
            _27_[(0u + 54u)] = bitcast<u32>(select(0f, ((f32(((_e1774 >> 24u) ^ (_e1774 >> 8u))) * 0.000000059604645f) * 6.2831855f), (_e1550 > 0f)));
            _27_[(0u + 55u)] = bitcast<u32>(mix(bitcast<f32>(_e1688), _e1550, (f32(((_e1442 >> 24u) ^ (_e1442 >> 8u))) * 0.000000059604645f)));
            _27_[(0u + 56u)] = bitcast<u32>(0f);
            _27_[(0u + 57u)] = bitcast<u32>(bitcast<f32>(_e1736));
            _27_[(0u + 58u)] = bitcast<u32>(bitcast<f32>(_e1730));
            _27_[(0u + 59u)] = bitcast<u32>(bitcast<f32>(_e1724));
            _27_[(0u + 60u)] = bitcast<u32>(bitcast<f32>(_e1718));
            _27_[(0u + 61u)] = bitcast<u32>(bitcast<f32>(_e1712));
            _27_[(0u + 62u)] = _e1707;
            _27_[(0u + 63u)] = _e1702;
            let _e1947 = (0u + 64u);
            let _e1950 = desc_1[_e1697];
            _27_[_e1947] = _e1950;
            let _e1957 = desc_1[(_e1697 + 1u)];
            _27_[(_e1947 + 1u)] = _e1957;
            let _e1966 = desc_1[(_e1697 + 2u)];
            _27_[(_e1947 + 2u)] = _e1966;
            let _e1975 = desc_1[(_e1697 + 3u)];
            _27_[(_e1947 + 3u)] = _e1975;
            let _e1984 = desc_1[(_e1697 + 4u)];
            _27_[(_e1947 + 4u)] = _e1984;
            let _e1993 = desc_1[(_e1697 + 5u)];
            _27_[(_e1947 + 5u)] = _e1993;
            let _e2002 = desc_1[(_e1697 + 6u)];
            _27_[(_e1947 + 6u)] = _e2002;
            let _e2011 = desc_1[(_e1697 + 7u)];
            _27_[(_e1947 + 7u)] = _e2011;
            let _e2020 = desc_1[(_e1697 + 8u)];
            _27_[(_e1947 + 8u)] = _e2020;
            let _e2029 = desc_1[(_e1697 + 9u)];
            _27_[(_e1947 + 9u)] = _e2029;
            let _e2038 = desc_1[(_e1697 + 10u)];
            _27_[(_e1947 + 10u)] = _e2038;
            let _e2047 = desc_1[(_e1697 + 11u)];
            _27_[(_e1947 + 11u)] = _e2047;
            let _e2056 = desc_1[(_e1697 + 12u)];
            _27_[(_e1947 + 12u)] = _e2056;
            let _e2065 = desc_1[(_e1697 + 13u)];
            _27_[(_e1947 + 13u)] = _e2065;
            let _e2074 = desc_1[(_e1697 + 14u)];
            _27_[(_e1947 + 14u)] = _e2074;
            let _e2083 = desc_1[(_e1697 + 15u)];
            _27_[(_e1947 + 15u)] = _e2083;
            let _e2092 = desc_1[(_e1697 + 16u)];
            _27_[(_e1947 + 16u)] = _e2092;
            let _e2101 = desc_1[(_e1697 + 17u)];
            _27_[(_e1947 + 17u)] = _e2101;
            let _e2110 = desc_1[(_e1697 + 18u)];
            _27_[(_e1947 + 18u)] = _e2110;
            let _e2119 = desc_1[(_e1697 + 19u)];
            _27_[(_e1947 + 19u)] = _e2119;
            let _e2128 = desc_1[(_e1697 + 20u)];
            _27_[(_e1947 + 20u)] = _e2128;
            let _e2137 = desc_1[(_e1697 + 21u)];
            _27_[(_e1947 + 21u)] = _e2137;
            let _e2146 = desc_1[(_e1697 + 22u)];
            _27_[(_e1947 + 22u)] = _e2146;
            let _e2155 = desc_1[(_e1697 + 23u)];
            _27_[(_e1947 + 23u)] = _e2155;
            let _e2164 = desc_1[(_e1697 + 24u)];
            _27_[(_e1947 + 24u)] = _e2164;
            _27_[(0u + 89u)] = _e1695;
            _27_[(0u + 90u)] = select(0u, 1u, (_e1695 != 0u));
            _27_[(0u + 91u)] = 0u;
            _27_[0u] = bitcast<u32>(_e1569);
            _27_[(0u + 1u)] = bitcast<u32>(_e1570);
            _27_[(0u + 2u)] = bitcast<u32>(_e1571);
            let _e2196 = (0u + 3u);
            _27_[_e2196] = 0u;
            _27_[(_e2196 + 1u)] = 0u;
            _27_[(_e2196 + 2u)] = 0u;
            _27_[(_e2196 + 3u)] = 0u;
            _27_[(_e2196 + 4u)] = 0u;
            _27_[(_e2196 + 5u)] = 0u;
            _27_[(_e2196 + 6u)] = 0u;
            _27_[(_e2196 + 7u)] = 0u;
            _27_[(_e2196 + 8u)] = 0u;
            _27_[(_e2196 + 9u)] = 0u;
            _27_[(_e2196 + 10u)] = 0u;
            _27_[(_e2196 + 11u)] = 0u;
            _27_[(_e2196 + 12u)] = 0u;
            _27_[(_e2196 + 13u)] = 0u;
            _27_[(_e2196 + 14u)] = 0u;
            _27_[(_e2196 + 15u)] = 0u;
            _27_[(_e2196 + 16u)] = 0u;
            _27_[(_e2196 + 17u)] = 0u;
            _27_[(_e2196 + 18u)] = 0u;
            _27_[(_e2196 + 19u)] = 0u;
            _27_[(_e2196 + 20u)] = 0u;
            _27_[(_e2196 + 21u)] = 0u;
            _27_[(_e2196 + 22u)] = 0u;
            _27_[(_e2196 + 23u)] = 0u;
            _27_[(_e2196 + 24u)] = 0u;
            _27_[(_e2196 + 25u)] = 0u;
            _27_[(_e2196 + 26u)] = 0u;
            _27_[(_e2196 + 27u)] = 0u;
            _27_[(_e2196 + 28u)] = 0u;
            let _e2314 = _27_[(0u + 32u)];
            storage_0_2_[_e1026] = bitcast<f32>(_e2314);
            let _e2322 = _27_[(0u + 33u)];
            storage_0_2_[(_e1026 | 1u)] = bitcast<f32>(_e2322);
            let _e2330 = _27_[(0u + 34u)];
            storage_0_2_[(_e1026 | 2u)] = bitcast<f32>(_e2330);
            let _e2338 = _27_[(0u + 35u)];
            storage_0_2_[(_e1026 | 3u)] = bitcast<f32>(_e2338);
            let _e2346 = _27_[(0u + 36u)];
            storage_0_2_[(_e1026 + 4u)] = bitcast<f32>(_e2346);
            let _e2354 = _27_[(0u + 37u)];
            storage_0_2_[(_e1026 + 5u)] = bitcast<f32>(_e2354);
            let _e2362 = _27_[(0u + 38u)];
            storage_0_2_[(_e1026 + 6u)] = bitcast<f32>(_e2362);
            let _e2370 = _27_[(0u + 39u)];
            storage_0_2_[(_e1026 + 7u)] = bitcast<f32>(_e2370);
            let _e2378 = _27_[(0u + 40u)];
            storage_0_2_[(_e1026 + 8u)] = bitcast<f32>(_e2378);
            let _e2386 = _27_[(0u + 41u)];
            storage_0_2_[(_e1026 + 9u)] = bitcast<f32>(_e2386);
            let _e2394 = _27_[(0u + 42u)];
            storage_0_2_[(_e1026 + 10u)] = bitcast<f32>(_e2394);
            let _e2402 = _27_[(0u + 43u)];
            storage_0_2_[(_e1026 + 11u)] = bitcast<f32>(_e2402);
            let _e2410 = _27_[(0u + 44u)];
            storage_0_2_[(_e1026 + 12u)] = bitcast<f32>(_e2410);
            let _e2418 = _27_[(0u + 45u)];
            storage_0_2_[(_e1026 + 13u)] = bitcast<f32>(_e2418);
            let _e2426 = _27_[(0u + 46u)];
            storage_0_2_[(_e1026 + 14u)] = bitcast<f32>(_e2426);
            let _e2434 = _27_[(0u + 47u)];
            storage_0_2_[(_e1026 + 15u)] = bitcast<f32>(_e2434);
            let _e2442 = _27_[(0u + 48u)];
            storage_0_2_[(_e1026 + 16u)] = bitcast<f32>(_e2442);
            let _e2450 = _27_[(0u + 49u)];
            storage_0_2_[(_e1026 + 17u)] = bitcast<f32>(_e2450);
            let _e2458 = _27_[(0u + 50u)];
            storage_0_2_[(_e1026 + 18u)] = bitcast<f32>(_e2458);
            let _e2466 = _27_[(0u + 51u)];
            storage_0_2_[(_e1026 + 19u)] = bitcast<f32>(_e2466);
            let _e2474 = _27_[(0u + 52u)];
            storage_0_2_[(_e1026 + 20u)] = bitcast<f32>(_e2474);
            let _e2482 = _27_[(0u + 53u)];
            storage_0_2_[(_e1026 + 21u)] = bitcast<f32>(_e2482);
            let _e2490 = _27_[(0u + 54u)];
            storage_0_2_[(_e1026 + 22u)] = bitcast<f32>(_e2490);
            let _e2498 = _27_[(0u + 55u)];
            storage_0_2_[(_e1026 + 23u)] = bitcast<f32>(_e2498);
            let _e2506 = _27_[(0u + 56u)];
            storage_0_2_[(_e1026 + 24u)] = bitcast<f32>(_e2506);
            let _e2514 = _27_[(0u + 57u)];
            storage_0_2_[(_e1026 + 25u)] = bitcast<f32>(_e2514);
            let _e2522 = _27_[(0u + 58u)];
            storage_0_2_[(_e1026 + 26u)] = bitcast<f32>(_e2522);
            let _e2530 = _27_[(0u + 59u)];
            storage_0_2_[(_e1026 + 27u)] = bitcast<f32>(_e2530);
            let _e2538 = _27_[(0u + 60u)];
            storage_0_2_[(_e1026 + 28u)] = bitcast<f32>(_e2538);
            let _e2546 = _27_[(0u + 61u)];
            storage_0_2_[(_e1026 + 29u)] = bitcast<f32>(_e2546);
            let _e2554 = _27_[(0u + 62u)];
            storage_0_2_[(_e1026 + 30u)] = f32(_e2554);
            let _e2562 = _27_[(0u + 63u)];
            storage_0_2_[(_e1026 + 31u)] = f32(_e2562);
            let _e2568 = _27_[(0u + 64u)];
            let _e2572 = _27_[(0u + 65u)];
            let _e2576 = _27_[(0u + 66u)];
            let _e2580 = _27_[(0u + 67u)];
            let _e2584 = _27_[(0u + 68u)];
            let _e2588 = _27_[(0u + 69u)];
            let _e2592 = _27_[(0u + 70u)];
            let _e2596 = _27_[(0u + 71u)];
            let _e2600 = _27_[(0u + 72u)];
            let _e2604 = _27_[(0u + 73u)];
            let _e2608 = _27_[(0u + 74u)];
            let _e2612 = _27_[(0u + 75u)];
            let _e2616 = _27_[(0u + 76u)];
            let _e2620 = _27_[(0u + 77u)];
            let _e2624 = _27_[(0u + 78u)];
            let _e2628 = _27_[(0u + 79u)];
            let _e2632 = _27_[(0u + 80u)];
            let _e2636 = _27_[(0u + 81u)];
            let _e2640 = _27_[(0u + 82u)];
            let _e2644 = _27_[(0u + 83u)];
            let _e2648 = _27_[(0u + 84u)];
            let _e2652 = _27_[(0u + 85u)];
            let _e2656 = _27_[(0u + 86u)];
            let _e2660 = _27_[(0u + 87u)];
            let _e2664 = _27_[(0u + 88u)];
            storage_0_2_[(_e1026 + 32u)] = bitcast<f32>(_e2664);
            storage_0_2_[(_e1026 + 33u)] = bitcast<f32>(_e2568);
            storage_0_2_[(_e1026 + 34u)] = bitcast<f32>(_e2572);
            storage_0_2_[(_e1026 + 35u)] = bitcast<f32>(_e2576);
            storage_0_2_[(_e1026 + 36u)] = bitcast<f32>(_e2580);
            storage_0_2_[(_e1026 + 37u)] = bitcast<f32>(_e2584);
            storage_0_2_[(_e1026 + 38u)] = bitcast<f32>(_e2588);
            storage_0_2_[(_e1026 + 39u)] = bitcast<f32>(_e2592);
            storage_0_2_[(_e1026 + 40u)] = bitcast<f32>(_e2596);
            storage_0_2_[(_e1026 + 41u)] = bitcast<f32>(_e2600);
            storage_0_2_[(_e1026 + 42u)] = bitcast<f32>(_e2604);
            storage_0_2_[(_e1026 + 43u)] = bitcast<f32>(_e2608);
            storage_0_2_[(_e1026 + 44u)] = bitcast<f32>(_e2612);
            storage_0_2_[(_e1026 + 45u)] = bitcast<f32>(_e2616);
            storage_0_2_[(_e1026 + 46u)] = bitcast<f32>(_e2620);
            storage_0_2_[(_e1026 + 47u)] = bitcast<f32>(_e2624);
            storage_0_2_[(_e1026 + 48u)] = bitcast<f32>(_e2628);
            storage_0_2_[(_e1026 + 49u)] = bitcast<f32>(_e2632);
            storage_0_2_[(_e1026 + 50u)] = bitcast<f32>(_e2636);
            storage_0_2_[(_e1026 + 51u)] = bitcast<f32>(_e2640);
            storage_0_2_[(_e1026 + 52u)] = bitcast<f32>(_e2644);
            storage_0_2_[(_e1026 + 53u)] = bitcast<f32>(_e2648);
            storage_0_2_[(_e1026 + 54u)] = bitcast<f32>(_e2652);
            storage_0_2_[(_e1026 + 55u)] = bitcast<f32>(_e2656);
            storage_0_2_[(_e1026 + 56u)] = bitcast<f32>(_e2660);
            let _e2770 = _27_[(0u + 89u)];
            storage_0_2_[(_e1026 + 57u)] = f32(_e2770);
            let _e2778 = _27_[(0u + 90u)];
            storage_0_2_[(_e1026 + 58u)] = f32(_e2778);
            let _e2786 = _27_[(0u + 91u)];
            storage_0_2_[(_e1026 + 59u)] = f32(_e2786);
            word_u002e_sroa_u002e_0_u002e_0_4 = 0u;
            loop {
                let _e2795 = word_u002e_sroa_u002e_0_u002e_0_4;
                let _e2800 = _27_[(0u + _e2795)];
                storage_0_2_[((_e1026 + 60u) + _e2795)] = bitcast<f32>(_e2800);
                let _e2805 = (_e2795 + 1u);
                if (_e2805 == 32u) {
                    break;
                } else {
                    word_u002e_sroa_u002e_0_u002e_0_4 = _e2805;
                    continue;
                }
            }
        }
        let _e2810 = (_e428 + 1u);
        if (_e2810 == _e84) {
            break;
        } else {
            index_u002e_sroa_u002e_0_u002e_0_1 = _e2810;
            continue;
        }
    }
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
    let _e93 = uniform_struct_0_0_.f5_.w;
    if select((_e61 >= _e93), (_e61 <= 0f), (_e93 < 0.5f)) {
        _0_u002e_sroa_u002e_0_u002e_0_6 = 1f;
        let _e103 = _0_u002e_sroa_u002e_0_u002e_0_6;
        let _e108 = (((in1_.w * _e15.w) * (1f - _e32)) * _e103);
        fragment_out = vec4<f32>(((in1_.x * _e15.x) * _e108), ((in1_.y * _e15.y) * _e108), ((in1_.z * _e15.z) * _e108), (in2_.y * _e108));
        let _e119 = fragment_out;
        return _e119;
    }
    let _e131 = ((((f32(_e47) + 0.5f) / _e39) * 2f) + -1f);
    let _e135 = (1f - (((f32(_e56) + 0.5f) / _e48) * 2f));
    let _e139 = uniform_struct_0_0_.f15_.w;
    let _e144 = uniform_struct_0_0_.f16_.w;
    let _e150 = uniform_struct_0_0_.f17_.w;
    let _e156 = uniform_struct_0_0_.f18_.w;
    let _e157 = (_e156 + (((_e131 * _e139) + (_e135 * _e144)) + (_e61 * _e150)));
    let _e161 = select(0.000001f, _e157, (_e157 > 0.000001f));
    let _e165 = uniform_struct_0_0_.f15_.x;
    let _e170 = uniform_struct_0_0_.f16_.x;
    let _e176 = uniform_struct_0_0_.f17_.x;
    let _e182 = uniform_struct_0_0_.f18_.x;
    let _e188 = uniform_struct_0_0_.f15_.y;
    let _e193 = uniform_struct_0_0_.f16_.y;
    let _e199 = uniform_struct_0_0_.f17_.y;
    let _e205 = uniform_struct_0_0_.f18_.y;
    let _e211 = uniform_struct_0_0_.f15_.z;
    let _e216 = uniform_struct_0_0_.f16_.z;
    let _e222 = uniform_struct_0_0_.f17_.z;
    let _e228 = uniform_struct_0_0_.f18_.z;
    let _e234 = uniform_struct_0_0_.f19_.x;
    let _e238 = uniform_struct_0_0_.f19_.y;
    let _e242 = uniform_struct_0_0_.f19_.z;
    let _e246 = uniform_struct_0_0_.f19_.w;
    let _e250 = uniform_struct_0_0_.f20_.x;
    let _e254 = uniform_struct_0_0_.f20_.y;
    _0_u002e_sroa_u002e_0_u002e_0_6 = clamp((select(1e30f, (1f / _e77), (_e77 > 0f)) * (((((((_e182 + (((_e131 * _e165) + (_e135 * _e170)) + (_e61 * _e176))) / _e161) - _e234) * _e246) + ((((_e205 + (((_e131 * _e188) + (_e135 * _e193)) + (_e61 * _e199))) / _e161) - _e238) * _e250)) + ((((_e228 + (((_e131 * _e211) + (_e135 * _e216)) + (_e61 * _e222))) / _e161) - _e242) * _e254)) - in2_.x)), 0f, 1f);
    let _e284 = _0_u002e_sroa_u002e_0_u002e_0_6;
    let _e289 = (((in1_.w * _e15.w) * (1f - _e32)) * _e284);
    fragment_out = vec4<f32>(((in1_.x * _e15.x) * _e289), ((in1_.y * _e15.y) * _e289), ((in1_.z * _e15.z) * _e289), (in2_.y * _e289));
    let _e300 = fragment_out;
    return _e300;
}

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32, @builtin(instance_index) instance_index: u32) -> VertexOut {
    var _0_u002e_sroa_u002e_0_u002e_0_7: f32;
    var _11_: array<u32, 5>;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_alpha_u002e_sroa_u002e_0_u002e_055_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_alpha_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_blue_u002e_sroa_u002e_0_u002e_056_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_blue_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_green_u002e_sroa_u002e_0_u002e_057_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_green_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_index_u002e_sroa_u002e_0_u002e_060_: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_local1_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_local_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_red_u002e_sroa_u002e_0_u002e_058_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_red_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_size_u002e_sroa_u002e_0_u002e_059_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_size_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_time_u002e_sroa_u002e_0_u002e_061_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_alpha_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_blue_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_green_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_0_u002e_0_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_red_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_size_u002e_sroa_u002e_0_u002e_1_: f32;
    var unnamed: array<u32, 92>;
    var vertex_out: VertexOut;

    let _e5 = (instance_index * 92u);
    let _e8 = storage_0_5_[_e5];
    let _e13 = storage_0_5_[(_e5 | 1u)];
    let _e18 = storage_0_5_[(_e5 | 2u)];
    let _e23 = storage_0_5_[(_e5 | 3u)];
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
    let _e283 = storage_0_5_[(_e5 + 55u)];
    let _e288 = storage_0_5_[(_e5 + 56u)];
    let _e293 = storage_0_5_[(_e5 + 57u)];
    let _e298 = storage_0_5_[(_e5 + 58u)];
    let _e303 = storage_0_5_[(_e5 + 59u)];
    let _e308 = u32(_e158);
    let _e336 = uniform_struct_0_0_.f20_.z;
    let _e340 = uniform_struct_0_0_.f20_.w;
    let _e344 = uniform_struct_0_0_.f21_.x;
    let _e348 = uniform_struct_0_0_.f21_.y;
    let _e352 = uniform_struct_0_0_.f21_.z;
    let _e356 = uniform_struct_0_0_.f21_.w;
    unnamed[0u] = 0u;
    unnamed[(0u + 1u)] = 0u;
    unnamed[(0u + 2u)] = 0u;
    unnamed[(0u + 3u)] = 0u;
    unnamed[(0u + 4u)] = 0u;
    unnamed[(0u + 5u)] = 0u;
    unnamed[(0u + 6u)] = 0u;
    unnamed[(0u + 7u)] = 0u;
    unnamed[(0u + 8u)] = 0u;
    unnamed[(0u + 9u)] = 0u;
    unnamed[(0u + 10u)] = 0u;
    unnamed[(0u + 11u)] = 0u;
    unnamed[(0u + 12u)] = 0u;
    unnamed[(0u + 13u)] = 0u;
    unnamed[(0u + 14u)] = 0u;
    unnamed[(0u + 15u)] = 0u;
    unnamed[(0u + 16u)] = 0u;
    unnamed[(0u + 17u)] = 0u;
    unnamed[(0u + 18u)] = 0u;
    unnamed[(0u + 19u)] = 0u;
    unnamed[(0u + 20u)] = 0u;
    unnamed[(0u + 21u)] = 0u;
    unnamed[(0u + 22u)] = 0u;
    unnamed[(0u + 23u)] = 0u;
    unnamed[(0u + 24u)] = 0u;
    unnamed[(0u + 25u)] = 0u;
    unnamed[(0u + 26u)] = 0u;
    unnamed[(0u + 27u)] = 0u;
    unnamed[(0u + 28u)] = 0u;
    unnamed[(0u + 29u)] = 0u;
    unnamed[(0u + 30u)] = 0u;
    unnamed[(0u + 31u)] = 0u;
    unnamed[(0u + 32u)] = bitcast<u32>(_e8);
    unnamed[(0u + 33u)] = bitcast<u32>(_e13);
    unnamed[(0u + 34u)] = bitcast<u32>(_e18);
    unnamed[(0u + 35u)] = bitcast<u32>(_e23);
    unnamed[(0u + 36u)] = bitcast<u32>(_e28);
    unnamed[(0u + 37u)] = bitcast<u32>(_e33);
    unnamed[(0u + 38u)] = bitcast<u32>(_e38);
    unnamed[(0u + 39u)] = bitcast<u32>(_e43);
    unnamed[(0u + 40u)] = bitcast<u32>(_e48);
    unnamed[(0u + 41u)] = bitcast<u32>(_e53);
    unnamed[(0u + 42u)] = bitcast<u32>(_e58);
    unnamed[(0u + 43u)] = bitcast<u32>(_e63);
    unnamed[(0u + 44u)] = bitcast<u32>(_e68);
    unnamed[(0u + 45u)] = bitcast<u32>(_e73);
    unnamed[(0u + 46u)] = bitcast<u32>(_e78);
    unnamed[(0u + 47u)] = bitcast<u32>(_e83);
    unnamed[(0u + 48u)] = bitcast<u32>(_e88);
    unnamed[(0u + 49u)] = bitcast<u32>(_e93);
    unnamed[(0u + 50u)] = bitcast<u32>(_e98);
    unnamed[(0u + 51u)] = bitcast<u32>(_e103);
    unnamed[(0u + 52u)] = bitcast<u32>(_e108);
    unnamed[(0u + 53u)] = bitcast<u32>(_e113);
    unnamed[(0u + 54u)] = bitcast<u32>(_e118);
    unnamed[(0u + 55u)] = bitcast<u32>(_e123);
    unnamed[(0u + 56u)] = bitcast<u32>(_e128);
    unnamed[(0u + 57u)] = bitcast<u32>(_e133);
    unnamed[(0u + 58u)] = bitcast<u32>(_e138);
    unnamed[(0u + 59u)] = bitcast<u32>(_e143);
    unnamed[(0u + 60u)] = bitcast<u32>(_e148);
    unnamed[(0u + 61u)] = bitcast<u32>(_e153);
    unnamed[(0u + 62u)] = _e308;
    unnamed[(0u + 63u)] = u32(_e163);
    unnamed[(0u + 64u)] = bitcast<u32>(_e173);
    unnamed[(0u + 65u)] = bitcast<u32>(_e178);
    unnamed[(0u + 66u)] = bitcast<u32>(_e183);
    unnamed[(0u + 67u)] = bitcast<u32>(_e188);
    unnamed[(0u + 68u)] = bitcast<u32>(_e193);
    unnamed[(0u + 69u)] = bitcast<u32>(_e198);
    unnamed[(0u + 70u)] = bitcast<u32>(_e203);
    unnamed[(0u + 71u)] = bitcast<u32>(_e208);
    unnamed[(0u + 72u)] = bitcast<u32>(_e213);
    unnamed[(0u + 73u)] = bitcast<u32>(_e218);
    unnamed[(0u + 74u)] = bitcast<u32>(_e223);
    unnamed[(0u + 75u)] = bitcast<u32>(_e228);
    unnamed[(0u + 76u)] = bitcast<u32>(_e233);
    unnamed[(0u + 77u)] = bitcast<u32>(_e238);
    unnamed[(0u + 78u)] = bitcast<u32>(_e243);
    unnamed[(0u + 79u)] = bitcast<u32>(_e248);
    unnamed[(0u + 80u)] = bitcast<u32>(_e253);
    unnamed[(0u + 81u)] = bitcast<u32>(_e258);
    unnamed[(0u + 82u)] = bitcast<u32>(_e263);
    unnamed[(0u + 83u)] = bitcast<u32>(_e268);
    unnamed[(0u + 84u)] = bitcast<u32>(_e273);
    unnamed[(0u + 85u)] = bitcast<u32>(_e278);
    unnamed[(0u + 86u)] = bitcast<u32>(_e283);
    unnamed[(0u + 87u)] = bitcast<u32>(_e288);
    unnamed[(0u + 88u)] = bitcast<u32>(_e168);
    unnamed[(0u + 89u)] = u32(_e293);
    unnamed[(0u + 90u)] = u32(_e298);
    unnamed[(0u + 91u)] = u32(_e303);
    let _e782 = uniform_struct_0_0_.f7_.x;
    let _e790 = uniform_struct_0_0_.f7_.z;
    if (_e43 > 0f) {
        _0_u002e_sroa_u002e_0_u002e_0_7 = clamp((_e38 / _e43), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_7 = 1f;
    }
    let _e805 = _0_u002e_sroa_u002e_0_u002e_0_7;
    let _e812 = select(1f, -1f, ((vertex_index & 2u) == 0u));
    let _e819 = select(1f, -1f, ((vertex_index & 1u) == 0u));
    let _e826 = unnamed[(0u + 88u)];
    let _e828 = u32(bitcast<f32>(_e826));
    let _e833 = unnamed[(0u + 40u)];
    let _e834 = bitcast<f32>(_e833);
    let _e839 = unnamed[(0u + 42u)];
    let _e840 = bitcast<f32>(_e839);
    let _e845 = unnamed[(0u + 43u)];
    let _e846 = bitcast<f32>(_e845);
    let _e851 = unnamed[(0u + 44u)];
    let _e852 = bitcast<f32>(_e851);
    let _e857 = unnamed[(0u + 45u)];
    let _e858 = bitcast<f32>(_e857);
    if (_e828 == 0u) {
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e858;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e852;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e846;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e840;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e834;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
    } else {
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_time_u002e_sroa_u002e_0_u002e_061_ = 0f;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_index_u002e_sroa_u002e_0_u002e_060_ = 0u;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_size_u002e_sroa_u002e_0_u002e_059_ = _e834;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_red_u002e_sroa_u002e_0_u002e_058_ = _e840;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_green_u002e_sroa_u002e_0_u002e_057_ = _e846;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_blue_u002e_sroa_u002e_0_u002e_056_ = _e852;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_alpha_u002e_sroa_u002e_0_u002e_055_ = _e858;
        loop {
            let _e924 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_time_u002e_sroa_u002e_0_u002e_061_;
            let _e926 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_index_u002e_sroa_u002e_0_u002e_060_;
            let _e928 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_size_u002e_sroa_u002e_0_u002e_059_;
            let _e930 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_red_u002e_sroa_u002e_0_u002e_058_;
            let _e932 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_green_u002e_sroa_u002e_0_u002e_057_;
            let _e934 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_blue_u002e_sroa_u002e_0_u002e_056_;
            let _e936 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_alpha_u002e_sroa_u002e_0_u002e_055_;
            switch _e926 {
                case 0u: {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 69u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 68u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 67u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 66u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 65u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 64u);
                }
                case 1u: {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 75u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 74u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 73u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 72u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 71u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 70u);
                }
                case 2u: {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 81u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 80u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 79u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 78u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 77u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 76u);
                }
                default: {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 87u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 86u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 85u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 84u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 83u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 82u);
                }
            }
            let _e962 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in;
            let _e964 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in;
            let _e966 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in;
            let _e968 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in;
            let _e970 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in;
            let _e972 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e975 = unnamed[_e972];
            let _e976 = bitcast<f32>(_e975);
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_key_u002e_sroa_u002e_0_u002e_0_ = _e976;
            let _e980 = unnamed[_e970];
            let _e981 = bitcast<f32>(_e980);
            let _e984 = unnamed[_e968];
            let _e985 = bitcast<f32>(_e984);
            let _e988 = unnamed[_e966];
            let _e989 = bitcast<f32>(_e988);
            let _e992 = unnamed[_e964];
            let _e993 = bitcast<f32>(_e992);
            let _e996 = unnamed[_e962];
            let _e997 = bitcast<f32>(_e996);
            if !((_e805 <= _e976)) {
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_alpha_u002e_sroa_u002e_0_u002e_1_ = _e997;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_blue_u002e_sroa_u002e_0_u002e_1_ = _e993;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_green_u002e_sroa_u002e_0_u002e_1_ = _e989;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_red_u002e_sroa_u002e_0_u002e_1_ = _e985;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_size_u002e_sroa_u002e_0_u002e_1_ = _e981;
            } else {
                let _e1005 = (_e976 - _e924);
                if (_e1005 > 0f) {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_local_u002e_sroa_u002e_0_u002e_0_ = clamp(((_e805 - _e924) / _e1005), 0f, 1f);
                } else {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_local_u002e_sroa_u002e_0_u002e_0_ = 1f;
                }
                let _e1017 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_local_u002e_sroa_u002e_0_u002e_0_;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_alpha_u002e_sroa_u002e_0_u002e_1_ = mix(_e936, _e997, _e1017);
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_blue_u002e_sroa_u002e_0_u002e_1_ = mix(_e934, _e993, _e1017);
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_green_u002e_sroa_u002e_0_u002e_1_ = mix(_e932, _e989, _e1017);
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_red_u002e_sroa_u002e_0_u002e_1_ = mix(_e930, _e985, _e1017);
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_size_u002e_sroa_u002e_0_u002e_1_ = mix(_e928, _e981, _e1017);
            }
            let _e1029 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_alpha_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_alpha_u002e_sroa_u002e_0_u002e_1_ = _e1029;
            let _e1032 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_blue_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_blue_u002e_sroa_u002e_0_u002e_1_ = _e1032;
            let _e1035 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_green_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_green_u002e_sroa_u002e_0_u002e_1_ = _e1035;
            let _e1038 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_red_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_red_u002e_sroa_u002e_0_u002e_1_ = _e1038;
            let _e1041 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_size_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_size_u002e_sroa_u002e_0_u002e_1_ = _e1041;
            let _e1044 = (_e926 + 1u);
            if (_e1044 == _e828) {
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1029;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1032;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1035;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1038;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1041;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e976;
                break;
            } else {
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_time_u002e_sroa_u002e_0_u002e_061_ = _e976;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_index_u002e_sroa_u002e_0_u002e_060_ = _e1044;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_size_u002e_sroa_u002e_0_u002e_059_ = _e1041;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_red_u002e_sroa_u002e_0_u002e_058_ = _e1038;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_green_u002e_sroa_u002e_0_u002e_057_ = _e1035;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_blue_u002e_sroa_u002e_0_u002e_056_ = _e1032;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_alpha_u002e_sroa_u002e_0_u002e_055_ = _e1029;
                continue;
            }
        }
    }
    let _e1072 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e1074 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e1076 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e1078 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e1080 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e1082 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e1084 = (1f - _e1082);
    if (_e1084 > 0f) {
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_local1_u002e_sroa_u002e_0_u002e_0_ = clamp(((_e805 - _e1082) / _e1084), 0f, 1f);
    } else {
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_local1_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e1096 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_7_u002e_local1_u002e_sroa_u002e_0_u002e_0_;
    let _e1101 = unnamed[(0u + 41u)];
    let _e1108 = unnamed[(0u + 46u)];
    let _e1115 = unnamed[(0u + 47u)];
    let _e1122 = unnamed[(0u + 48u)];
    let _e1129 = unnamed[(0u + 49u)];
    _11_[0u] = bitcast<u32>(mix(_e1080, bitcast<f32>(_e1101), _e1096));
    _11_[(0u + 1u)] = bitcast<u32>(mix(_e1078, bitcast<f32>(_e1108), _e1096));
    _11_[(0u + 2u)] = bitcast<u32>(mix(_e1076, bitcast<f32>(_e1115), _e1096));
    _11_[(0u + 3u)] = bitcast<u32>(mix(_e1074, bitcast<f32>(_e1122), _e1096));
    _11_[(0u + 4u)] = bitcast<u32>(mix(_e1072, bitcast<f32>(_e1129), _e1096));
    let _e1157 = _11_[0u];
    let _e1163 = _11_[(0u + 1u)];
    let _e1169 = _11_[(0u + 2u)];
    let _e1175 = _11_[(0u + 3u)];
    let _e1181 = _11_[(0u + 4u)];
    let _e1198 = (select(0f, 1f, ((_e790 == -1f) | (_e108 == _e790))) * (select(0f, 1f, ((_e782 == -1f) | (_e113 == _e782))) * bitcast<f32>(_e1157)));
    let _e1199 = cos(_e118);
    let _e1200 = sin(_e118);
    let _e1203 = ((_e819 * _e1199) - (_e812 * _e1200));
    let _e1206 = ((_e812 * _e1199) + (_e819 * _e1200));
    let _e1211 = (_e8 + (_e1198 * ((_e336 * _e1203) + (_e348 * _e1206))));
    let _e1216 = (_e13 + (_e1198 * ((_e340 * _e1203) + (_e352 * _e1206))));
    let _e1221 = (_e18 + (_e1198 * ((_e344 * _e1203) + (_e356 * _e1206))));
    let _e1225 = uniform_struct_0_0_.f44_.x;
    let _e1229 = uniform_struct_0_0_.f44_.y;
    let _e1233 = uniform_struct_0_0_.f44_.z;
    let _e1244 = uniform_struct_0_0_.f11_.x;
    let _e1249 = uniform_struct_0_0_.f12_.x;
    let _e1255 = uniform_struct_0_0_.f13_.x;
    let _e1261 = uniform_struct_0_0_.f14_.x;
    let _e1266 = uniform_struct_0_0_.f44_.x;
    let _e1270 = uniform_struct_0_0_.f44_.y;
    let _e1274 = uniform_struct_0_0_.f44_.z;
    let _e1285 = uniform_struct_0_0_.f11_.y;
    let _e1290 = uniform_struct_0_0_.f12_.y;
    let _e1296 = uniform_struct_0_0_.f13_.y;
    let _e1302 = uniform_struct_0_0_.f14_.y;
    let _e1307 = uniform_struct_0_0_.f44_.x;
    let _e1311 = uniform_struct_0_0_.f44_.y;
    let _e1315 = uniform_struct_0_0_.f44_.z;
    let _e1326 = uniform_struct_0_0_.f11_.z;
    let _e1331 = uniform_struct_0_0_.f12_.z;
    let _e1337 = uniform_struct_0_0_.f13_.z;
    let _e1343 = uniform_struct_0_0_.f14_.z;
    let _e1348 = uniform_struct_0_0_.f44_.x;
    let _e1352 = uniform_struct_0_0_.f44_.y;
    let _e1356 = uniform_struct_0_0_.f44_.z;
    let _e1367 = uniform_struct_0_0_.f11_.w;
    let _e1372 = uniform_struct_0_0_.f12_.w;
    let _e1378 = uniform_struct_0_0_.f13_.w;
    let _e1384 = uniform_struct_0_0_.f14_.w;
    vertex_out.position = vec4<f32>((_e1261 + ((_e1255 * (_e1221 - _e1233)) + ((_e1244 * (_e1211 - _e1225)) + (_e1249 * (_e1216 - _e1229))))), (_e1302 + ((((_e1211 - _e1266) * _e1285) + ((_e1216 - _e1270) * _e1290)) + ((_e1221 - _e1274) * _e1296))), (_e1343 + ((((_e1211 - _e1307) * _e1326) + ((_e1216 - _e1311) * _e1331)) + ((_e1221 - _e1315) * _e1337))), (_e1384 + ((((_e1211 - _e1348) * _e1367) + ((_e1216 - _e1352) * _e1372)) + ((_e1221 - _e1356) * _e1378))));
    let _e1398 = floor((_e128 / _e148));
    let _e1408 = uniform_struct_0_0_.f46_.x;
    let _e1412 = uniform_struct_0_0_.f46_.y;
    let _e1416 = uniform_struct_0_0_.f46_.z;
    let _e1420 = uniform_struct_0_0_.f46_.w;
    let _e1425 = select(0f, 1f, (_e308 == 0u));
    let _e1429 = uniform_struct_0_0_.f47_.x;
    let _e1433 = uniform_struct_0_0_.f47_.y;
    let _e1437 = uniform_struct_0_0_.f47_.z;
    let _e1441 = uniform_struct_0_0_.f47_.w;
    let _e1446 = select(0f, 1f, (_e308 == 1u));
    let _e1450 = uniform_struct_0_0_.f48_.x;
    let _e1454 = uniform_struct_0_0_.f48_.y;
    let _e1458 = uniform_struct_0_0_.f48_.z;
    let _e1462 = uniform_struct_0_0_.f48_.w;
    let _e1467 = select(0f, 1f, (_e308 == 2u));
    let _e1471 = uniform_struct_0_0_.f49_.x;
    let _e1475 = uniform_struct_0_0_.f49_.y;
    let _e1479 = uniform_struct_0_0_.f49_.z;
    let _e1483 = uniform_struct_0_0_.f49_.w;
    let _e1488 = select(0f, 1f, (_e308 == 3u));
    let _e1492 = uniform_struct_0_0_.f50_.x;
    let _e1496 = uniform_struct_0_0_.f50_.y;
    let _e1500 = uniform_struct_0_0_.f50_.z;
    let _e1504 = uniform_struct_0_0_.f50_.w;
    let _e1509 = select(0f, 1f, (_e308 == 4u));
    let _e1513 = uniform_struct_0_0_.f51_.x;
    let _e1517 = uniform_struct_0_0_.f51_.y;
    let _e1521 = uniform_struct_0_0_.f51_.z;
    let _e1525 = uniform_struct_0_0_.f51_.w;
    let _e1530 = select(0f, 1f, (_e308 == 5u));
    let _e1534 = uniform_struct_0_0_.f52_.x;
    let _e1538 = uniform_struct_0_0_.f52_.y;
    let _e1542 = uniform_struct_0_0_.f52_.z;
    let _e1546 = uniform_struct_0_0_.f52_.w;
    let _e1551 = select(0f, 1f, (_e308 == 6u));
    let _e1555 = uniform_struct_0_0_.f53_.x;
    let _e1559 = uniform_struct_0_0_.f53_.y;
    let _e1563 = uniform_struct_0_0_.f53_.z;
    let _e1567 = uniform_struct_0_0_.f53_.w;
    let _e1572 = select(0f, 1f, (_e308 == 7u));
    let _e1576 = uniform_struct_0_0_.f54_.x;
    let _e1580 = uniform_struct_0_0_.f54_.y;
    let _e1584 = uniform_struct_0_0_.f54_.z;
    let _e1588 = uniform_struct_0_0_.f54_.w;
    let _e1593 = select(0f, 1f, (_e308 == 8u));
    let _e1597 = uniform_struct_0_0_.f55_.x;
    let _e1601 = uniform_struct_0_0_.f55_.y;
    let _e1605 = uniform_struct_0_0_.f55_.z;
    let _e1609 = uniform_struct_0_0_.f55_.w;
    let _e1614 = select(0f, 1f, (_e308 == 9u));
    let _e1618 = uniform_struct_0_0_.f56_.x;
    let _e1622 = uniform_struct_0_0_.f56_.y;
    let _e1626 = uniform_struct_0_0_.f56_.z;
    let _e1630 = uniform_struct_0_0_.f56_.w;
    let _e1635 = select(0f, 1f, (_e308 == 10u));
    let _e1639 = uniform_struct_0_0_.f57_.x;
    let _e1643 = uniform_struct_0_0_.f57_.y;
    let _e1647 = uniform_struct_0_0_.f57_.z;
    let _e1651 = uniform_struct_0_0_.f57_.w;
    let _e1656 = select(0f, 1f, (_e308 == 11u));
    let _e1660 = uniform_struct_0_0_.f58_.x;
    let _e1664 = uniform_struct_0_0_.f58_.y;
    let _e1668 = uniform_struct_0_0_.f58_.z;
    let _e1672 = uniform_struct_0_0_.f58_.w;
    let _e1677 = select(0f, 1f, (_e308 == 12u));
    let _e1681 = uniform_struct_0_0_.f59_.x;
    let _e1685 = uniform_struct_0_0_.f59_.y;
    let _e1689 = uniform_struct_0_0_.f59_.z;
    let _e1693 = uniform_struct_0_0_.f59_.w;
    let _e1698 = select(0f, 1f, (_e308 == 13u));
    let _e1702 = uniform_struct_0_0_.f60_.x;
    let _e1706 = uniform_struct_0_0_.f60_.y;
    let _e1710 = uniform_struct_0_0_.f60_.z;
    let _e1714 = uniform_struct_0_0_.f60_.w;
    let _e1719 = select(0f, 1f, (_e308 == 14u));
    let _e1723 = uniform_struct_0_0_.f61_.x;
    let _e1727 = uniform_struct_0_0_.f61_.y;
    let _e1731 = uniform_struct_0_0_.f61_.z;
    let _e1735 = uniform_struct_0_0_.f61_.w;
    let _e1740 = select(0f, 1f, (_e308 == 15u));
    vertex_out.o0_ = vec2<f32>(((((((((((((((((((_e1425 * _e1408) + 0f) + (_e1446 * _e1429)) + (_e1467 * _e1450)) + (_e1488 * _e1471)) + (_e1509 * _e1492)) + (_e1530 * _e1513)) + (_e1551 * _e1534)) + (_e1572 * _e1555)) + (_e1593 * _e1576)) + (_e1614 * _e1597)) + (_e1635 * _e1618)) + (_e1656 * _e1639)) + (_e1677 * _e1660)) + (_e1698 * _e1681)) + (_e1719 * _e1702)) + (_e1740 * _e1723)) + (((((_e819 * 0.5f) + 0.5f) + (_e128 - (_e148 * _e1398))) / _e148) * (((((((((((((((((_e1425 * _e1416) + 0f) + (_e1446 * _e1437)) + (_e1467 * _e1458)) + (_e1488 * _e1479)) + (_e1509 * _e1500)) + (_e1530 * _e1521)) + (_e1551 * _e1542)) + (_e1572 * _e1563)) + (_e1593 * _e1584)) + (_e1614 * _e1605)) + (_e1635 * _e1626)) + (_e1656 * _e1647)) + (_e1677 * _e1668)) + (_e1698 * _e1689)) + (_e1719 * _e1710)) + (_e1740 * _e1731)))), ((((((((((((((((((_e1425 * _e1412) + 0f) + (_e1446 * _e1433)) + (_e1467 * _e1454)) + (_e1488 * _e1475)) + (_e1509 * _e1496)) + (_e1530 * _e1517)) + (_e1551 * _e1538)) + (_e1572 * _e1559)) + (_e1593 * _e1580)) + (_e1614 * _e1601)) + (_e1635 * _e1622)) + (_e1656 * _e1643)) + (_e1677 * _e1664)) + (_e1698 * _e1685)) + (_e1719 * _e1706)) + (_e1740 * _e1727)) + ((((0.5f - (_e812 * 0.5f)) + _e1398) / _e153) * (((((((((((((((((_e1425 * _e1420) + 0f) + (_e1446 * _e1441)) + (_e1467 * _e1462)) + (_e1488 * _e1483)) + (_e1509 * _e1504)) + (_e1530 * _e1525)) + (_e1551 * _e1546)) + (_e1572 * _e1567)) + (_e1593 * _e1588)) + (_e1614 * _e1609)) + (_e1635 * _e1630)) + (_e1656 * _e1651)) + (_e1677 * _e1672)) + (_e1698 * _e1693)) + (_e1719 * _e1714)) + (_e1740 * _e1735)))));
    vertex_out.o1_ = vec4<f32>(bitcast<f32>(_e1163), bitcast<f32>(_e1169), bitcast<f32>(_e1175), bitcast<f32>(_e1181));
    vertex_out.o2_ = vec4<f32>(-(_e103), _e108, _e819, _e812);
    let _e1888 = vertex_out;
    return _e1888;
}

@vertex
fn vs_main_mesh(@builtin(instance_index) instance_index_1: u32, @location(0) in0_: vec3<f32>, @location(2) in2_1: vec2<f32>) -> VertexOut {
    var _0_u002e_sroa_u002e_0_u002e_0_8: f32;
    var _11_1: array<u32, 5>;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_055_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_1_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_056_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_1_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_057_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_1_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_index_u002e_sroa_u002e_0_u002e_060_1: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in_1: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in_1: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in_1: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in_1: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in_1: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in_1: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_local1_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_local_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_058_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_1_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_059_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_1_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_time_u002e_sroa_u002e_0_u002e_061_1: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_1_1: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_1_1: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_1_1: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_0_u002e_0_1: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_1_1: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_1_1: f32;
    var unnamed_1: array<u32, 92>;
    var vertex_out_1: VertexOut;

    let _e6 = (instance_index_1 * 92u);
    let _e9 = storage_0_5_[_e6];
    let _e14 = storage_0_5_[(_e6 | 1u)];
    let _e19 = storage_0_5_[(_e6 | 2u)];
    let _e24 = storage_0_5_[(_e6 | 3u)];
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
    let _e284 = storage_0_5_[(_e6 + 55u)];
    let _e289 = storage_0_5_[(_e6 + 56u)];
    let _e294 = storage_0_5_[(_e6 + 57u)];
    let _e299 = storage_0_5_[(_e6 + 58u)];
    let _e304 = storage_0_5_[(_e6 + 59u)];
    let _e309 = u32(_e159);
    let _e325 = uniform_struct_0_0_.f19_.w;
    let _e329 = uniform_struct_0_0_.f20_.x;
    let _e333 = uniform_struct_0_0_.f20_.y;
    let _e337 = uniform_struct_0_0_.f20_.z;
    let _e341 = uniform_struct_0_0_.f20_.w;
    let _e345 = uniform_struct_0_0_.f21_.x;
    let _e349 = uniform_struct_0_0_.f21_.y;
    let _e353 = uniform_struct_0_0_.f21_.z;
    let _e357 = uniform_struct_0_0_.f21_.w;
    unnamed_1[0u] = 0u;
    unnamed_1[(0u + 1u)] = 0u;
    unnamed_1[(0u + 2u)] = 0u;
    unnamed_1[(0u + 3u)] = 0u;
    unnamed_1[(0u + 4u)] = 0u;
    unnamed_1[(0u + 5u)] = 0u;
    unnamed_1[(0u + 6u)] = 0u;
    unnamed_1[(0u + 7u)] = 0u;
    unnamed_1[(0u + 8u)] = 0u;
    unnamed_1[(0u + 9u)] = 0u;
    unnamed_1[(0u + 10u)] = 0u;
    unnamed_1[(0u + 11u)] = 0u;
    unnamed_1[(0u + 12u)] = 0u;
    unnamed_1[(0u + 13u)] = 0u;
    unnamed_1[(0u + 14u)] = 0u;
    unnamed_1[(0u + 15u)] = 0u;
    unnamed_1[(0u + 16u)] = 0u;
    unnamed_1[(0u + 17u)] = 0u;
    unnamed_1[(0u + 18u)] = 0u;
    unnamed_1[(0u + 19u)] = 0u;
    unnamed_1[(0u + 20u)] = 0u;
    unnamed_1[(0u + 21u)] = 0u;
    unnamed_1[(0u + 22u)] = 0u;
    unnamed_1[(0u + 23u)] = 0u;
    unnamed_1[(0u + 24u)] = 0u;
    unnamed_1[(0u + 25u)] = 0u;
    unnamed_1[(0u + 26u)] = 0u;
    unnamed_1[(0u + 27u)] = 0u;
    unnamed_1[(0u + 28u)] = 0u;
    unnamed_1[(0u + 29u)] = 0u;
    unnamed_1[(0u + 30u)] = 0u;
    unnamed_1[(0u + 31u)] = 0u;
    unnamed_1[(0u + 32u)] = bitcast<u32>(_e9);
    unnamed_1[(0u + 33u)] = bitcast<u32>(_e14);
    unnamed_1[(0u + 34u)] = bitcast<u32>(_e19);
    unnamed_1[(0u + 35u)] = bitcast<u32>(_e24);
    unnamed_1[(0u + 36u)] = bitcast<u32>(_e29);
    unnamed_1[(0u + 37u)] = bitcast<u32>(_e34);
    unnamed_1[(0u + 38u)] = bitcast<u32>(_e39);
    unnamed_1[(0u + 39u)] = bitcast<u32>(_e44);
    unnamed_1[(0u + 40u)] = bitcast<u32>(_e49);
    unnamed_1[(0u + 41u)] = bitcast<u32>(_e54);
    unnamed_1[(0u + 42u)] = bitcast<u32>(_e59);
    unnamed_1[(0u + 43u)] = bitcast<u32>(_e64);
    unnamed_1[(0u + 44u)] = bitcast<u32>(_e69);
    unnamed_1[(0u + 45u)] = bitcast<u32>(_e74);
    unnamed_1[(0u + 46u)] = bitcast<u32>(_e79);
    unnamed_1[(0u + 47u)] = bitcast<u32>(_e84);
    unnamed_1[(0u + 48u)] = bitcast<u32>(_e89);
    unnamed_1[(0u + 49u)] = bitcast<u32>(_e94);
    unnamed_1[(0u + 50u)] = bitcast<u32>(_e99);
    unnamed_1[(0u + 51u)] = bitcast<u32>(_e104);
    unnamed_1[(0u + 52u)] = bitcast<u32>(_e109);
    unnamed_1[(0u + 53u)] = bitcast<u32>(_e114);
    unnamed_1[(0u + 54u)] = bitcast<u32>(_e119);
    unnamed_1[(0u + 55u)] = bitcast<u32>(_e124);
    unnamed_1[(0u + 56u)] = bitcast<u32>(_e129);
    unnamed_1[(0u + 57u)] = bitcast<u32>(_e134);
    unnamed_1[(0u + 58u)] = bitcast<u32>(_e139);
    unnamed_1[(0u + 59u)] = bitcast<u32>(_e144);
    unnamed_1[(0u + 60u)] = bitcast<u32>(_e149);
    unnamed_1[(0u + 61u)] = bitcast<u32>(_e154);
    unnamed_1[(0u + 62u)] = _e309;
    unnamed_1[(0u + 63u)] = u32(_e164);
    unnamed_1[(0u + 64u)] = bitcast<u32>(_e174);
    unnamed_1[(0u + 65u)] = bitcast<u32>(_e179);
    unnamed_1[(0u + 66u)] = bitcast<u32>(_e184);
    unnamed_1[(0u + 67u)] = bitcast<u32>(_e189);
    unnamed_1[(0u + 68u)] = bitcast<u32>(_e194);
    unnamed_1[(0u + 69u)] = bitcast<u32>(_e199);
    unnamed_1[(0u + 70u)] = bitcast<u32>(_e204);
    unnamed_1[(0u + 71u)] = bitcast<u32>(_e209);
    unnamed_1[(0u + 72u)] = bitcast<u32>(_e214);
    unnamed_1[(0u + 73u)] = bitcast<u32>(_e219);
    unnamed_1[(0u + 74u)] = bitcast<u32>(_e224);
    unnamed_1[(0u + 75u)] = bitcast<u32>(_e229);
    unnamed_1[(0u + 76u)] = bitcast<u32>(_e234);
    unnamed_1[(0u + 77u)] = bitcast<u32>(_e239);
    unnamed_1[(0u + 78u)] = bitcast<u32>(_e244);
    unnamed_1[(0u + 79u)] = bitcast<u32>(_e249);
    unnamed_1[(0u + 80u)] = bitcast<u32>(_e254);
    unnamed_1[(0u + 81u)] = bitcast<u32>(_e259);
    unnamed_1[(0u + 82u)] = bitcast<u32>(_e264);
    unnamed_1[(0u + 83u)] = bitcast<u32>(_e269);
    unnamed_1[(0u + 84u)] = bitcast<u32>(_e274);
    unnamed_1[(0u + 85u)] = bitcast<u32>(_e279);
    unnamed_1[(0u + 86u)] = bitcast<u32>(_e284);
    unnamed_1[(0u + 87u)] = bitcast<u32>(_e289);
    unnamed_1[(0u + 88u)] = bitcast<u32>(_e169);
    unnamed_1[(0u + 89u)] = u32(_e294);
    unnamed_1[(0u + 90u)] = u32(_e299);
    unnamed_1[(0u + 91u)] = u32(_e304);
    let _e783 = uniform_struct_0_0_.f7_.x;
    let _e791 = uniform_struct_0_0_.f7_.z;
    if (_e44 > 0f) {
        _0_u002e_sroa_u002e_0_u002e_0_8 = clamp((_e39 / _e44), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_8 = 1f;
    }
    let _e806 = _0_u002e_sroa_u002e_0_u002e_0_8;
    let _e813 = unnamed_1[(0u + 88u)];
    let _e815 = u32(bitcast<f32>(_e813));
    let _e820 = unnamed_1[(0u + 40u)];
    let _e821 = bitcast<f32>(_e820);
    let _e826 = unnamed_1[(0u + 42u)];
    let _e827 = bitcast<f32>(_e826);
    let _e832 = unnamed_1[(0u + 43u)];
    let _e833 = bitcast<f32>(_e832);
    let _e838 = unnamed_1[(0u + 44u)];
    let _e839 = bitcast<f32>(_e838);
    let _e844 = unnamed_1[(0u + 45u)];
    let _e845 = bitcast<f32>(_e844);
    if (_e815 == 0u) {
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e845;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e839;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e833;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e827;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e821;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = 0f;
    } else {
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_time_u002e_sroa_u002e_0_u002e_061_1 = 0f;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_index_u002e_sroa_u002e_0_u002e_060_1 = 0u;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_059_1 = _e821;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_058_1 = _e827;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_057_1 = _e833;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_056_1 = _e839;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_055_1 = _e845;
        loop {
            let _e911 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_time_u002e_sroa_u002e_0_u002e_061_1;
            let _e913 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_index_u002e_sroa_u002e_0_u002e_060_1;
            let _e915 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_059_1;
            let _e917 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_058_1;
            let _e919 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_057_1;
            let _e921 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_056_1;
            let _e923 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_055_1;
            switch _e913 {
                case 0u: {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in_1 = (0u + 69u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in_1 = (0u + 68u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in_1 = (0u + 67u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in_1 = (0u + 66u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in_1 = (0u + 65u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in_1 = (0u + 64u);
                }
                case 1u: {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in_1 = (0u + 75u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in_1 = (0u + 74u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in_1 = (0u + 73u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in_1 = (0u + 72u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in_1 = (0u + 71u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in_1 = (0u + 70u);
                }
                case 2u: {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in_1 = (0u + 81u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in_1 = (0u + 80u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in_1 = (0u + 79u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in_1 = (0u + 78u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in_1 = (0u + 77u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in_1 = (0u + 76u);
                }
                default: {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in_1 = (0u + 87u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in_1 = (0u + 86u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in_1 = (0u + 85u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in_1 = (0u + 84u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in_1 = (0u + 83u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in_1 = (0u + 82u);
                }
            }
            let _e949 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in_1;
            let _e951 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in_1;
            let _e953 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in_1;
            let _e955 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in_1;
            let _e957 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in_1;
            let _e959 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in_1;
            let _e962 = unnamed_1[_e959];
            let _e963 = bitcast<f32>(_e962);
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_key_u002e_sroa_u002e_0_u002e_0_1 = _e963;
            let _e967 = unnamed_1[_e957];
            let _e968 = bitcast<f32>(_e967);
            let _e971 = unnamed_1[_e955];
            let _e972 = bitcast<f32>(_e971);
            let _e975 = unnamed_1[_e953];
            let _e976 = bitcast<f32>(_e975);
            let _e979 = unnamed_1[_e951];
            let _e980 = bitcast<f32>(_e979);
            let _e983 = unnamed_1[_e949];
            let _e984 = bitcast<f32>(_e983);
            if !((_e806 <= _e963)) {
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_1_1 = _e984;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_1_1 = _e980;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_1_1 = _e976;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_1_1 = _e972;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_1_1 = _e968;
            } else {
                let _e992 = (_e963 - _e911);
                if (_e992 > 0f) {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_local_u002e_sroa_u002e_0_u002e_0_1 = clamp(((_e806 - _e911) / _e992), 0f, 1f);
                } else {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_local_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                }
                let _e1004 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_local_u002e_sroa_u002e_0_u002e_0_1;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_1_1 = mix(_e923, _e984, _e1004);
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_1_1 = mix(_e921, _e980, _e1004);
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_1_1 = mix(_e919, _e976, _e1004);
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_1_1 = mix(_e917, _e972, _e1004);
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_1_1 = mix(_e915, _e968, _e1004);
            }
            let _e1016 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_1_1;
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_1_1 = _e1016;
            let _e1019 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_1_1;
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_1_1 = _e1019;
            let _e1022 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_1_1;
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_1_1 = _e1022;
            let _e1025 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_1_1;
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_1_1 = _e1025;
            let _e1028 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_1_1;
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_1_1 = _e1028;
            let _e1031 = (_e913 + 1u);
            if (_e1031 == _e815) {
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e1016;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e1019;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e1022;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e1025;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e1028;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e963;
                break;
            } else {
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_time_u002e_sroa_u002e_0_u002e_061_1 = _e963;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_index_u002e_sroa_u002e_0_u002e_060_1 = _e1031;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_059_1 = _e1028;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_058_1 = _e1025;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_057_1 = _e1022;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_056_1 = _e1019;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_055_1 = _e1016;
                continue;
            }
        }
    }
    let _e1059 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1;
    let _e1061 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1;
    let _e1063 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1;
    let _e1065 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1;
    let _e1067 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1;
    let _e1069 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1;
    let _e1071 = (1f - _e1069);
    if (_e1071 > 0f) {
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_local1_u002e_sroa_u002e_0_u002e_0_1 = clamp(((_e806 - _e1069) / _e1071), 0f, 1f);
    } else {
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_local1_u002e_sroa_u002e_0_u002e_0_1 = 1f;
    }
    let _e1083 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_1_u002e_local1_u002e_sroa_u002e_0_u002e_0_1;
    let _e1088 = unnamed_1[(0u + 41u)];
    let _e1095 = unnamed_1[(0u + 46u)];
    let _e1102 = unnamed_1[(0u + 47u)];
    let _e1109 = unnamed_1[(0u + 48u)];
    let _e1116 = unnamed_1[(0u + 49u)];
    _11_1[0u] = bitcast<u32>(mix(_e1067, bitcast<f32>(_e1088), _e1083));
    _11_1[(0u + 1u)] = bitcast<u32>(mix(_e1065, bitcast<f32>(_e1095), _e1083));
    _11_1[(0u + 2u)] = bitcast<u32>(mix(_e1063, bitcast<f32>(_e1102), _e1083));
    _11_1[(0u + 3u)] = bitcast<u32>(mix(_e1061, bitcast<f32>(_e1109), _e1083));
    _11_1[(0u + 4u)] = bitcast<u32>(mix(_e1059, bitcast<f32>(_e1116), _e1083));
    let _e1144 = _11_1[0u];
    let _e1150 = _11_1[(0u + 1u)];
    let _e1156 = _11_1[(0u + 2u)];
    let _e1162 = _11_1[(0u + 3u)];
    let _e1168 = _11_1[(0u + 4u)];
    let _e1185 = (select(0f, 1f, ((_e791 == -1f) | (_e109 == _e791))) * (select(0f, 1f, ((_e783 == -1f) | (_e114 == _e783))) * bitcast<f32>(_e1144)));
    let _e1189 = (_e1185 * in0_.x);
    let _e1190 = (_e1185 * in0_.y);
    let _e1191 = (_e1185 * in0_.z);
    let _e1196 = (((_e337 * _e1189) + (_e341 * _e1190)) + (_e345 * _e1191));
    let _e1201 = (((_e349 * _e1189) + (_e353 * _e1190)) + (_e357 * _e1191));
    let _e1206 = (((_e325 * _e1189) + (_e329 * _e1190)) + (_e333 * _e1191));
    let _e1207 = cos(_e119);
    let _e1208 = sin(_e119);
    let _e1211 = ((_e1207 * _e1196) - (_e1208 * _e1201));
    let _e1214 = ((_e1208 * _e1196) + (_e1207 * _e1201));
    let _e1230 = (_e9 + ((_e325 * _e1206) + ((_e337 * _e1211) + (_e349 * _e1214))));
    let _e1231 = (_e14 + ((_e329 * _e1206) + ((_e341 * _e1211) + (_e353 * _e1214))));
    let _e1232 = (_e19 + ((_e333 * _e1206) + ((_e345 * _e1211) + (_e357 * _e1214))));
    let _e1236 = uniform_struct_0_0_.f44_.x;
    let _e1240 = uniform_struct_0_0_.f44_.y;
    let _e1244 = uniform_struct_0_0_.f44_.z;
    let _e1255 = uniform_struct_0_0_.f11_.x;
    let _e1260 = uniform_struct_0_0_.f12_.x;
    let _e1266 = uniform_struct_0_0_.f13_.x;
    let _e1272 = uniform_struct_0_0_.f14_.x;
    let _e1277 = uniform_struct_0_0_.f44_.x;
    let _e1281 = uniform_struct_0_0_.f44_.y;
    let _e1285 = uniform_struct_0_0_.f44_.z;
    let _e1296 = uniform_struct_0_0_.f11_.y;
    let _e1301 = uniform_struct_0_0_.f12_.y;
    let _e1307 = uniform_struct_0_0_.f13_.y;
    let _e1313 = uniform_struct_0_0_.f14_.y;
    let _e1318 = uniform_struct_0_0_.f44_.x;
    let _e1322 = uniform_struct_0_0_.f44_.y;
    let _e1326 = uniform_struct_0_0_.f44_.z;
    let _e1337 = uniform_struct_0_0_.f11_.z;
    let _e1342 = uniform_struct_0_0_.f12_.z;
    let _e1348 = uniform_struct_0_0_.f13_.z;
    let _e1354 = uniform_struct_0_0_.f14_.z;
    let _e1359 = uniform_struct_0_0_.f44_.x;
    let _e1363 = uniform_struct_0_0_.f44_.y;
    let _e1367 = uniform_struct_0_0_.f44_.z;
    let _e1378 = uniform_struct_0_0_.f11_.w;
    let _e1383 = uniform_struct_0_0_.f12_.w;
    let _e1389 = uniform_struct_0_0_.f13_.w;
    let _e1395 = uniform_struct_0_0_.f14_.w;
    vertex_out_1.position = vec4<f32>((_e1272 + ((_e1266 * (_e1232 - _e1244)) + ((_e1255 * (_e1230 - _e1236)) + (_e1260 * (_e1231 - _e1240))))), (_e1313 + ((((_e1230 - _e1277) * _e1296) + ((_e1231 - _e1281) * _e1301)) + ((_e1232 - _e1285) * _e1307))), (_e1354 + ((((_e1230 - _e1318) * _e1337) + ((_e1231 - _e1322) * _e1342)) + ((_e1232 - _e1326) * _e1348))), (_e1395 + ((((_e1230 - _e1359) * _e1378) + ((_e1231 - _e1363) * _e1383)) + ((_e1232 - _e1367) * _e1389))));
    let _e1403 = floor((_e129 / _e149));
    let _e1413 = uniform_struct_0_0_.f46_.x;
    let _e1417 = uniform_struct_0_0_.f46_.y;
    let _e1421 = uniform_struct_0_0_.f46_.z;
    let _e1425 = uniform_struct_0_0_.f46_.w;
    let _e1430 = select(0f, 1f, (_e309 == 0u));
    let _e1434 = uniform_struct_0_0_.f47_.x;
    let _e1438 = uniform_struct_0_0_.f47_.y;
    let _e1442 = uniform_struct_0_0_.f47_.z;
    let _e1446 = uniform_struct_0_0_.f47_.w;
    let _e1451 = select(0f, 1f, (_e309 == 1u));
    let _e1455 = uniform_struct_0_0_.f48_.x;
    let _e1459 = uniform_struct_0_0_.f48_.y;
    let _e1463 = uniform_struct_0_0_.f48_.z;
    let _e1467 = uniform_struct_0_0_.f48_.w;
    let _e1472 = select(0f, 1f, (_e309 == 2u));
    let _e1476 = uniform_struct_0_0_.f49_.x;
    let _e1480 = uniform_struct_0_0_.f49_.y;
    let _e1484 = uniform_struct_0_0_.f49_.z;
    let _e1488 = uniform_struct_0_0_.f49_.w;
    let _e1493 = select(0f, 1f, (_e309 == 3u));
    let _e1497 = uniform_struct_0_0_.f50_.x;
    let _e1501 = uniform_struct_0_0_.f50_.y;
    let _e1505 = uniform_struct_0_0_.f50_.z;
    let _e1509 = uniform_struct_0_0_.f50_.w;
    let _e1514 = select(0f, 1f, (_e309 == 4u));
    let _e1518 = uniform_struct_0_0_.f51_.x;
    let _e1522 = uniform_struct_0_0_.f51_.y;
    let _e1526 = uniform_struct_0_0_.f51_.z;
    let _e1530 = uniform_struct_0_0_.f51_.w;
    let _e1535 = select(0f, 1f, (_e309 == 5u));
    let _e1539 = uniform_struct_0_0_.f52_.x;
    let _e1543 = uniform_struct_0_0_.f52_.y;
    let _e1547 = uniform_struct_0_0_.f52_.z;
    let _e1551 = uniform_struct_0_0_.f52_.w;
    let _e1556 = select(0f, 1f, (_e309 == 6u));
    let _e1560 = uniform_struct_0_0_.f53_.x;
    let _e1564 = uniform_struct_0_0_.f53_.y;
    let _e1568 = uniform_struct_0_0_.f53_.z;
    let _e1572 = uniform_struct_0_0_.f53_.w;
    let _e1577 = select(0f, 1f, (_e309 == 7u));
    let _e1581 = uniform_struct_0_0_.f54_.x;
    let _e1585 = uniform_struct_0_0_.f54_.y;
    let _e1589 = uniform_struct_0_0_.f54_.z;
    let _e1593 = uniform_struct_0_0_.f54_.w;
    let _e1598 = select(0f, 1f, (_e309 == 8u));
    let _e1602 = uniform_struct_0_0_.f55_.x;
    let _e1606 = uniform_struct_0_0_.f55_.y;
    let _e1610 = uniform_struct_0_0_.f55_.z;
    let _e1614 = uniform_struct_0_0_.f55_.w;
    let _e1619 = select(0f, 1f, (_e309 == 9u));
    let _e1623 = uniform_struct_0_0_.f56_.x;
    let _e1627 = uniform_struct_0_0_.f56_.y;
    let _e1631 = uniform_struct_0_0_.f56_.z;
    let _e1635 = uniform_struct_0_0_.f56_.w;
    let _e1640 = select(0f, 1f, (_e309 == 10u));
    let _e1644 = uniform_struct_0_0_.f57_.x;
    let _e1648 = uniform_struct_0_0_.f57_.y;
    let _e1652 = uniform_struct_0_0_.f57_.z;
    let _e1656 = uniform_struct_0_0_.f57_.w;
    let _e1661 = select(0f, 1f, (_e309 == 11u));
    let _e1665 = uniform_struct_0_0_.f58_.x;
    let _e1669 = uniform_struct_0_0_.f58_.y;
    let _e1673 = uniform_struct_0_0_.f58_.z;
    let _e1677 = uniform_struct_0_0_.f58_.w;
    let _e1682 = select(0f, 1f, (_e309 == 12u));
    let _e1686 = uniform_struct_0_0_.f59_.x;
    let _e1690 = uniform_struct_0_0_.f59_.y;
    let _e1694 = uniform_struct_0_0_.f59_.z;
    let _e1698 = uniform_struct_0_0_.f59_.w;
    let _e1703 = select(0f, 1f, (_e309 == 13u));
    let _e1707 = uniform_struct_0_0_.f60_.x;
    let _e1711 = uniform_struct_0_0_.f60_.y;
    let _e1715 = uniform_struct_0_0_.f60_.z;
    let _e1719 = uniform_struct_0_0_.f60_.w;
    let _e1724 = select(0f, 1f, (_e309 == 14u));
    let _e1728 = uniform_struct_0_0_.f61_.x;
    let _e1732 = uniform_struct_0_0_.f61_.y;
    let _e1736 = uniform_struct_0_0_.f61_.z;
    let _e1740 = uniform_struct_0_0_.f61_.w;
    let _e1745 = select(0f, 1f, (_e309 == 15u));
    vertex_out_1.o0_ = vec2<f32>(((((((((((((((((((_e1430 * _e1413) + 0f) + (_e1451 * _e1434)) + (_e1472 * _e1455)) + (_e1493 * _e1476)) + (_e1514 * _e1497)) + (_e1535 * _e1518)) + (_e1556 * _e1539)) + (_e1577 * _e1560)) + (_e1598 * _e1581)) + (_e1619 * _e1602)) + (_e1640 * _e1623)) + (_e1661 * _e1644)) + (_e1682 * _e1665)) + (_e1703 * _e1686)) + (_e1724 * _e1707)) + (_e1745 * _e1728)) + (((in2_1.x + (_e129 - (_e149 * _e1403))) / _e149) * (((((((((((((((((_e1430 * _e1421) + 0f) + (_e1451 * _e1442)) + (_e1472 * _e1463)) + (_e1493 * _e1484)) + (_e1514 * _e1505)) + (_e1535 * _e1526)) + (_e1556 * _e1547)) + (_e1577 * _e1568)) + (_e1598 * _e1589)) + (_e1619 * _e1610)) + (_e1640 * _e1631)) + (_e1661 * _e1652)) + (_e1682 * _e1673)) + (_e1703 * _e1694)) + (_e1724 * _e1715)) + (_e1745 * _e1736)))), ((((((((((((((((((_e1430 * _e1417) + 0f) + (_e1451 * _e1438)) + (_e1472 * _e1459)) + (_e1493 * _e1480)) + (_e1514 * _e1501)) + (_e1535 * _e1522)) + (_e1556 * _e1543)) + (_e1577 * _e1564)) + (_e1598 * _e1585)) + (_e1619 * _e1606)) + (_e1640 * _e1627)) + (_e1661 * _e1648)) + (_e1682 * _e1669)) + (_e1703 * _e1690)) + (_e1724 * _e1711)) + (_e1745 * _e1732)) + (((in2_1.y + _e1403) / _e154) * (((((((((((((((((_e1430 * _e1425) + 0f) + (_e1451 * _e1446)) + (_e1472 * _e1467)) + (_e1493 * _e1488)) + (_e1514 * _e1509)) + (_e1535 * _e1530)) + (_e1556 * _e1551)) + (_e1577 * _e1572)) + (_e1598 * _e1593)) + (_e1619 * _e1614)) + (_e1640 * _e1635)) + (_e1661 * _e1656)) + (_e1682 * _e1677)) + (_e1703 * _e1698)) + (_e1724 * _e1719)) + (_e1745 * _e1740)))));
    vertex_out_1.o1_ = vec4<f32>(bitcast<f32>(_e1150), bitcast<f32>(_e1156), bitcast<f32>(_e1162), bitcast<f32>(_e1168));
    vertex_out_1.o2_ = vec4<f32>(-(_e104), _e109, 0f, 0f);
    let _e1895 = vertex_out_1;
    return _e1895;
}

@vertex
fn vs_main_trail(@builtin(vertex_index) vertex_index_1: u32, @builtin(instance_index) instance_index_2: u32) -> VertexOut {
    var _0_u002e_sroa_u002e_0_u002e_0_9: f32;
    var _55_: array<u32, 5>;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_alpha_u002e_sroa_u002e_0_u002e_055_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_alpha_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_blue_u002e_sroa_u002e_0_u002e_056_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_blue_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_green_u002e_sroa_u002e_0_u002e_057_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_green_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_index_u002e_sroa_u002e_0_u002e_060_: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in: u32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_local1_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_local_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_red_u002e_sroa_u002e_0_u002e_058_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_red_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_size_u002e_sroa_u002e_0_u002e_059_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_size_u002e_sroa_u002e_0_u002e_1_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_time_u002e_sroa_u002e_0_u002e_061_: f32;
    var _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var across_u002e_sroa_u002e_0_u002e_0_: f32;
    var across_u002e_sroa_u002e_5_u002e_0_: f32;
    var across_u002e_sroa_u002e_7_u002e_0_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_alpha_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_blue_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_green_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_0_u002e_0_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_red_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_size_u002e_sroa_u002e_0_u002e_1_: f32;
    var particle: array<u32, 92>;
    var tangent_u002e_sroa_u002e_0_u002e_0_: f32;
    var tangent_u002e_sroa_u002e_5_u002e_0_: f32;
    var tangent_u002e_sroa_u002e_7_u002e_0_: f32;
    var trail_1: array<u32, 32>;
    var vertex_out_2: VertexOut;
    var word_u002e_sroa_u002e_0_u002e_0_5: u32;

    let _e6 = (instance_index_2 * 92u);
    let _e9 = storage_0_5_[_e6];
    let _e14 = storage_0_5_[(_e6 | 1u)];
    let _e19 = storage_0_5_[(_e6 | 2u)];
    let _e24 = storage_0_5_[(_e6 | 3u)];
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
    let _e284 = storage_0_5_[(_e6 + 55u)];
    let _e289 = storage_0_5_[(_e6 + 56u)];
    let _e294 = storage_0_5_[(_e6 + 57u)];
    let _e299 = storage_0_5_[(_e6 + 58u)];
    let _e304 = storage_0_5_[(_e6 + 59u)];
    let _e305 = u32(_e304);
    let _e306 = u32(_e299);
    let _e307 = u32(_e294);
    let _e309 = u32(_e159);
    particle[(0u + 32u)] = bitcast<u32>(_e9);
    particle[(0u + 33u)] = bitcast<u32>(_e14);
    particle[(0u + 34u)] = bitcast<u32>(_e19);
    particle[(0u + 35u)] = bitcast<u32>(_e24);
    particle[(0u + 36u)] = bitcast<u32>(_e29);
    particle[(0u + 37u)] = bitcast<u32>(_e34);
    particle[(0u + 38u)] = bitcast<u32>(_e39);
    particle[(0u + 39u)] = bitcast<u32>(_e44);
    particle[(0u + 40u)] = bitcast<u32>(_e49);
    particle[(0u + 41u)] = bitcast<u32>(_e54);
    particle[(0u + 42u)] = bitcast<u32>(_e59);
    particle[(0u + 43u)] = bitcast<u32>(_e64);
    particle[(0u + 44u)] = bitcast<u32>(_e69);
    particle[(0u + 45u)] = bitcast<u32>(_e74);
    particle[(0u + 46u)] = bitcast<u32>(_e79);
    particle[(0u + 47u)] = bitcast<u32>(_e84);
    particle[(0u + 48u)] = bitcast<u32>(_e89);
    particle[(0u + 49u)] = bitcast<u32>(_e94);
    particle[(0u + 50u)] = bitcast<u32>(_e99);
    particle[(0u + 51u)] = bitcast<u32>(_e104);
    particle[(0u + 52u)] = bitcast<u32>(_e109);
    particle[(0u + 53u)] = bitcast<u32>(_e114);
    particle[(0u + 54u)] = bitcast<u32>(_e119);
    particle[(0u + 55u)] = bitcast<u32>(_e124);
    particle[(0u + 56u)] = bitcast<u32>(_e129);
    particle[(0u + 57u)] = bitcast<u32>(_e134);
    particle[(0u + 58u)] = bitcast<u32>(_e139);
    particle[(0u + 59u)] = bitcast<u32>(_e144);
    particle[(0u + 60u)] = bitcast<u32>(_e149);
    particle[(0u + 61u)] = bitcast<u32>(_e154);
    particle[(0u + 62u)] = _e309;
    particle[(0u + 63u)] = u32(_e164);
    particle[(0u + 64u)] = bitcast<u32>(_e174);
    particle[(0u + 65u)] = bitcast<u32>(_e179);
    particle[(0u + 66u)] = bitcast<u32>(_e184);
    particle[(0u + 67u)] = bitcast<u32>(_e189);
    particle[(0u + 68u)] = bitcast<u32>(_e194);
    particle[(0u + 69u)] = bitcast<u32>(_e199);
    particle[(0u + 70u)] = bitcast<u32>(_e204);
    particle[(0u + 71u)] = bitcast<u32>(_e209);
    particle[(0u + 72u)] = bitcast<u32>(_e214);
    particle[(0u + 73u)] = bitcast<u32>(_e219);
    particle[(0u + 74u)] = bitcast<u32>(_e224);
    particle[(0u + 75u)] = bitcast<u32>(_e229);
    particle[(0u + 76u)] = bitcast<u32>(_e234);
    particle[(0u + 77u)] = bitcast<u32>(_e239);
    particle[(0u + 78u)] = bitcast<u32>(_e244);
    particle[(0u + 79u)] = bitcast<u32>(_e249);
    particle[(0u + 80u)] = bitcast<u32>(_e254);
    particle[(0u + 81u)] = bitcast<u32>(_e259);
    particle[(0u + 82u)] = bitcast<u32>(_e264);
    particle[(0u + 83u)] = bitcast<u32>(_e269);
    particle[(0u + 84u)] = bitcast<u32>(_e274);
    particle[(0u + 85u)] = bitcast<u32>(_e279);
    particle[(0u + 86u)] = bitcast<u32>(_e284);
    particle[(0u + 87u)] = bitcast<u32>(_e289);
    particle[(0u + 88u)] = bitcast<u32>(_e169);
    particle[(0u + 89u)] = _e307;
    particle[(0u + 90u)] = _e306;
    particle[(0u + 91u)] = _e305;
    particle[0u] = 0u;
    particle[(0u + 1u)] = 0u;
    particle[(0u + 2u)] = 0u;
    particle[(0u + 3u)] = 0u;
    particle[(0u + 4u)] = 0u;
    particle[(0u + 5u)] = 0u;
    particle[(0u + 6u)] = 0u;
    particle[(0u + 7u)] = 0u;
    particle[(0u + 8u)] = 0u;
    particle[(0u + 9u)] = 0u;
    particle[(0u + 10u)] = 0u;
    particle[(0u + 11u)] = 0u;
    particle[(0u + 12u)] = 0u;
    particle[(0u + 13u)] = 0u;
    particle[(0u + 14u)] = 0u;
    particle[(0u + 15u)] = 0u;
    particle[(0u + 16u)] = 0u;
    particle[(0u + 17u)] = 0u;
    particle[(0u + 18u)] = 0u;
    particle[(0u + 19u)] = 0u;
    particle[(0u + 20u)] = 0u;
    particle[(0u + 21u)] = 0u;
    particle[(0u + 22u)] = 0u;
    particle[(0u + 23u)] = 0u;
    particle[(0u + 24u)] = 0u;
    particle[(0u + 25u)] = 0u;
    particle[(0u + 26u)] = 0u;
    particle[(0u + 27u)] = 0u;
    particle[(0u + 28u)] = 0u;
    particle[(0u + 29u)] = 0u;
    particle[(0u + 30u)] = 0u;
    particle[(0u + 31u)] = 0u;
    trail_1[0u] = 0u;
    trail_1[(0u + 1u)] = 0u;
    trail_1[(0u + 2u)] = 0u;
    trail_1[(0u + 3u)] = 0u;
    trail_1[(0u + 4u)] = 0u;
    trail_1[(0u + 5u)] = 0u;
    trail_1[(0u + 6u)] = 0u;
    trail_1[(0u + 7u)] = 0u;
    trail_1[(0u + 8u)] = 0u;
    trail_1[(0u + 9u)] = 0u;
    trail_1[(0u + 10u)] = 0u;
    trail_1[(0u + 11u)] = 0u;
    trail_1[(0u + 12u)] = 0u;
    trail_1[(0u + 13u)] = 0u;
    trail_1[(0u + 14u)] = 0u;
    trail_1[(0u + 15u)] = 0u;
    trail_1[(0u + 16u)] = 0u;
    trail_1[(0u + 17u)] = 0u;
    trail_1[(0u + 18u)] = 0u;
    trail_1[(0u + 19u)] = 0u;
    trail_1[(0u + 20u)] = 0u;
    trail_1[(0u + 21u)] = 0u;
    trail_1[(0u + 22u)] = 0u;
    trail_1[(0u + 23u)] = 0u;
    trail_1[(0u + 24u)] = 0u;
    trail_1[(0u + 25u)] = 0u;
    trail_1[(0u + 26u)] = 0u;
    trail_1[(0u + 27u)] = 0u;
    trail_1[(0u + 28u)] = 0u;
    trail_1[(0u + 29u)] = 0u;
    trail_1[(0u + 30u)] = 0u;
    trail_1[(0u + 31u)] = 0u;
    word_u002e_sroa_u002e_0_u002e_0_5 = 0u;
    loop {
        let _e864 = word_u002e_sroa_u002e_0_u002e_0_5;
        let _e868 = storage_0_5_[((_e6 + 60u) + _e864)];
        trail_1[(0u + _e864)] = bitcast<u32>(_e868);
        let _e874 = (_e864 + 1u);
        if (_e874 == 32u) {
            break;
        } else {
            word_u002e_sroa_u002e_0_u002e_0_5 = _e874;
            continue;
        }
    }
    let _e879 = (vertex_index_1 >> 1u);
    let _e882 = max(min(_e306, _e307), 1u);
    let _e884 = f32(_e882);
    let _e889 = u32(clamp(f32(_e879), 0f, (_e884 + -1f)));
    let _e901 = uniform_struct_0_0_.f7_.z;
    let _e907 = (_e889 + 1u);
    let _e915 = (0u + (((_e305 - _e889) << 2u) & 28u));
    let _e918 = trail_1[_e915];
    let _e919 = bitcast<f32>(_e918);
    let _e924 = trail_1[(_e915 + 1u)];
    let _e925 = bitcast<f32>(_e924);
    let _e930 = trail_1[(_e915 + 2u)];
    let _e931 = bitcast<f32>(_e930);
    let _e937 = (0u + (((_e305 - select(_e889, _e907, (_e907 < _e882))) << 2u) & 28u));
    let _e940 = trail_1[_e937];
    let _e946 = trail_1[(_e937 + 1u)];
    let _e952 = trail_1[(_e937 + 2u)];
    let _e969 = uniform_struct_0_0_.f19_.w;
    let _e973 = uniform_struct_0_0_.f20_.x;
    let _e977 = uniform_struct_0_0_.f20_.y;
    let _e981 = uniform_struct_0_0_.f20_.z;
    let _e985 = uniform_struct_0_0_.f20_.w;
    let _e989 = uniform_struct_0_0_.f21_.x;
    let _e1002 = (_e919 - bitcast<f32>(_e940));
    let _e1003 = (_e925 - bitcast<f32>(_e946));
    let _e1004 = (_e931 - bitcast<f32>(_e952));
    if ((((_e1002 * _e1002) + (_e1003 * _e1003)) + (_e1004 * _e1004)) > 0.000000000001f) {
        tangent_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e1002, _e1003, _e1004)).x;
        tangent_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e1002, _e1003, _e1004)).y;
        tangent_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e1002, _e1003, _e1004)).z;
    } else {
        tangent_u002e_sroa_u002e_0_u002e_0_ = _e969;
        tangent_u002e_sroa_u002e_5_u002e_0_ = _e973;
        tangent_u002e_sroa_u002e_7_u002e_0_ = _e977;
    }
    let _e1028 = tangent_u002e_sroa_u002e_0_u002e_0_;
    let _e1030 = tangent_u002e_sroa_u002e_5_u002e_0_;
    let _e1032 = tangent_u002e_sroa_u002e_7_u002e_0_;
    if ((((cross(vec3<f32>(_e1028, _e1030, _e1032), vec3<f32>(_e969, _e973, _e977)).x * cross(vec3<f32>(_e1028, _e1030, _e1032), vec3<f32>(_e969, _e973, _e977)).x) + (cross(vec3<f32>(_e1028, _e1030, _e1032), vec3<f32>(_e969, _e973, _e977)).y * cross(vec3<f32>(_e1028, _e1030, _e1032), vec3<f32>(_e969, _e973, _e977)).y)) + (cross(vec3<f32>(_e1028, _e1030, _e1032), vec3<f32>(_e969, _e973, _e977)).z * cross(vec3<f32>(_e1028, _e1030, _e1032), vec3<f32>(_e969, _e973, _e977)).z)) > 0.000000000001f) {
        across_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(cross(vec3<f32>(_e1028, _e1030, _e1032), vec3<f32>(_e969, _e973, _e977)).x, cross(vec3<f32>(_e1028, _e1030, _e1032), vec3<f32>(_e969, _e973, _e977)).y, cross(vec3<f32>(_e1028, _e1030, _e1032), vec3<f32>(_e969, _e973, _e977)).z)).x;
        across_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(cross(vec3<f32>(_e1028, _e1030, _e1032), vec3<f32>(_e969, _e973, _e977)).x, cross(vec3<f32>(_e1028, _e1030, _e1032), vec3<f32>(_e969, _e973, _e977)).y, cross(vec3<f32>(_e1028, _e1030, _e1032), vec3<f32>(_e969, _e973, _e977)).z)).y;
        across_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(cross(vec3<f32>(_e1028, _e1030, _e1032), vec3<f32>(_e969, _e973, _e977)).x, cross(vec3<f32>(_e1028, _e1030, _e1032), vec3<f32>(_e969, _e973, _e977)).y, cross(vec3<f32>(_e1028, _e1030, _e1032), vec3<f32>(_e969, _e973, _e977)).z)).z;
    } else {
        across_u002e_sroa_u002e_0_u002e_0_ = _e981;
        across_u002e_sroa_u002e_5_u002e_0_ = _e985;
        across_u002e_sroa_u002e_7_u002e_0_ = _e989;
    }
    let _e1068 = across_u002e_sroa_u002e_0_u002e_0_;
    let _e1070 = across_u002e_sroa_u002e_5_u002e_0_;
    let _e1072 = across_u002e_sroa_u002e_7_u002e_0_;
    if (_e44 > 0f) {
        let _e1079 = trail_1[(_e915 + 3u)];
        _0_u002e_sroa_u002e_0_u002e_0_9 = clamp((bitcast<f32>(_e1079) / _e44), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_9 = 1f;
    }
    let _e1089 = _0_u002e_sroa_u002e_0_u002e_0_9;
    let _e1110 = particle[(0u + 88u)];
    let _e1112 = u32(bitcast<f32>(_e1110));
    let _e1117 = particle[(0u + 40u)];
    let _e1118 = bitcast<f32>(_e1117);
    let _e1123 = particle[(0u + 42u)];
    let _e1124 = bitcast<f32>(_e1123);
    let _e1129 = particle[(0u + 43u)];
    let _e1130 = bitcast<f32>(_e1129);
    let _e1135 = particle[(0u + 44u)];
    let _e1136 = bitcast<f32>(_e1135);
    let _e1141 = particle[(0u + 45u)];
    let _e1142 = bitcast<f32>(_e1141);
    if (_e1112 == 0u) {
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1142;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1136;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1130;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1124;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1118;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
    } else {
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_time_u002e_sroa_u002e_0_u002e_061_ = 0f;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_index_u002e_sroa_u002e_0_u002e_060_ = 0u;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_size_u002e_sroa_u002e_0_u002e_059_ = _e1118;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_red_u002e_sroa_u002e_0_u002e_058_ = _e1124;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_green_u002e_sroa_u002e_0_u002e_057_ = _e1130;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_blue_u002e_sroa_u002e_0_u002e_056_ = _e1136;
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_alpha_u002e_sroa_u002e_0_u002e_055_ = _e1142;
        loop {
            let _e1208 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_time_u002e_sroa_u002e_0_u002e_061_;
            let _e1210 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_index_u002e_sroa_u002e_0_u002e_060_;
            let _e1212 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_size_u002e_sroa_u002e_0_u002e_059_;
            let _e1214 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_red_u002e_sroa_u002e_0_u002e_058_;
            let _e1216 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_green_u002e_sroa_u002e_0_u002e_057_;
            let _e1218 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_blue_u002e_sroa_u002e_0_u002e_056_;
            let _e1220 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_alpha_u002e_sroa_u002e_0_u002e_055_;
            switch _e1210 {
                case 0u: {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 69u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 68u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 67u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 66u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 65u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 64u);
                }
                case 1u: {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 75u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 74u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 73u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 72u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 71u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 70u);
                }
                case 2u: {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 81u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 80u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 79u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 78u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 77u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 76u);
                }
                default: {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in = (0u + 87u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in = (0u + 86u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in = (0u + 85u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in = (0u + 84u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in = (0u + 83u);
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in = (0u + 82u);
                }
            }
            let _e1246 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_15_u002e_0_u002e_in;
            let _e1248 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_13_u002e_0_u002e_in;
            let _e1250 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_11_u002e_0_u002e_in;
            let _e1252 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_9_u002e_0_u002e_in;
            let _e1254 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_7_u002e_0_u002e_in;
            let _e1256 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_0_u002e_0_u002e_in;
            let _e1259 = particle[_e1256];
            let _e1260 = bitcast<f32>(_e1259);
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_key_u002e_sroa_u002e_0_u002e_0_ = _e1260;
            let _e1264 = particle[_e1254];
            let _e1265 = bitcast<f32>(_e1264);
            let _e1268 = particle[_e1252];
            let _e1269 = bitcast<f32>(_e1268);
            let _e1272 = particle[_e1250];
            let _e1273 = bitcast<f32>(_e1272);
            let _e1276 = particle[_e1248];
            let _e1277 = bitcast<f32>(_e1276);
            let _e1280 = particle[_e1246];
            let _e1281 = bitcast<f32>(_e1280);
            if !((_e1089 <= _e1260)) {
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_alpha_u002e_sroa_u002e_0_u002e_1_ = _e1281;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_blue_u002e_sroa_u002e_0_u002e_1_ = _e1277;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_green_u002e_sroa_u002e_0_u002e_1_ = _e1273;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_red_u002e_sroa_u002e_0_u002e_1_ = _e1269;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_size_u002e_sroa_u002e_0_u002e_1_ = _e1265;
            } else {
                let _e1289 = (_e1260 - _e1208);
                if (_e1289 > 0f) {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_local_u002e_sroa_u002e_0_u002e_0_ = clamp(((_e1089 - _e1208) / _e1289), 0f, 1f);
                } else {
                    _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_local_u002e_sroa_u002e_0_u002e_0_ = 1f;
                }
                let _e1301 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_local_u002e_sroa_u002e_0_u002e_0_;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_alpha_u002e_sroa_u002e_0_u002e_1_ = mix(_e1220, _e1281, _e1301);
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_blue_u002e_sroa_u002e_0_u002e_1_ = mix(_e1218, _e1277, _e1301);
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_green_u002e_sroa_u002e_0_u002e_1_ = mix(_e1216, _e1273, _e1301);
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_red_u002e_sroa_u002e_0_u002e_1_ = mix(_e1214, _e1269, _e1301);
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_size_u002e_sroa_u002e_0_u002e_1_ = mix(_e1212, _e1265, _e1301);
            }
            let _e1313 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_alpha_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_alpha_u002e_sroa_u002e_0_u002e_1_ = _e1313;
            let _e1316 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_blue_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_blue_u002e_sroa_u002e_0_u002e_1_ = _e1316;
            let _e1319 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_green_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_green_u002e_sroa_u002e_0_u002e_1_ = _e1319;
            let _e1322 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_red_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_red_u002e_sroa_u002e_0_u002e_1_ = _e1322;
            let _e1325 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_size_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_size_u002e_sroa_u002e_0_u002e_1_ = _e1325;
            let _e1328 = (_e1210 + 1u);
            if (_e1328 == _e1112) {
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1313;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1316;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1319;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1322;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1325;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1260;
                break;
            } else {
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_time_u002e_sroa_u002e_0_u002e_061_ = _e1260;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_index_u002e_sroa_u002e_0_u002e_060_ = _e1328;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_size_u002e_sroa_u002e_0_u002e_059_ = _e1325;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_red_u002e_sroa_u002e_0_u002e_058_ = _e1322;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_green_u002e_sroa_u002e_0_u002e_057_ = _e1319;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_blue_u002e_sroa_u002e_0_u002e_056_ = _e1316;
                _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_alpha_u002e_sroa_u002e_0_u002e_055_ = _e1313;
                continue;
            }
        }
    }
    let _e1356 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_alpha_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e1358 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_blue_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e1360 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_green_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e1362 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_red_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e1364 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_size_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e1366 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_time_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e1368 = (1f - _e1366);
    if (_e1368 > 0f) {
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_local1_u002e_sroa_u002e_0_u002e_0_ = clamp(((_e1089 - _e1366) / _e1368), 0f, 1f);
    } else {
        _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_local1_u002e_sroa_u002e_0_u002e_0_ = 1f;
    }
    let _e1380 = _RNvMs1_NtCs_19ornis_gpu_particles8particleNtB5_8Particle7look_at_u0023_10_u002e_local1_u002e_sroa_u002e_0_u002e_0_;
    let _e1385 = particle[(0u + 41u)];
    let _e1392 = particle[(0u + 46u)];
    let _e1399 = particle[(0u + 47u)];
    let _e1406 = particle[(0u + 48u)];
    let _e1413 = particle[(0u + 49u)];
    _55_[0u] = bitcast<u32>(mix(_e1364, bitcast<f32>(_e1385), _e1380));
    _55_[(0u + 1u)] = bitcast<u32>(mix(_e1362, bitcast<f32>(_e1392), _e1380));
    _55_[(0u + 2u)] = bitcast<u32>(mix(_e1360, bitcast<f32>(_e1399), _e1380));
    _55_[(0u + 3u)] = bitcast<u32>(mix(_e1358, bitcast<f32>(_e1406), _e1380));
    _55_[(0u + 4u)] = bitcast<u32>(mix(_e1356, bitcast<f32>(_e1413), _e1380));
    let _e1441 = _55_[0u];
    let _e1447 = _55_[(0u + 1u)];
    let _e1453 = _55_[(0u + 2u)];
    let _e1459 = _55_[(0u + 3u)];
    let _e1465 = _55_[(0u + 4u)];
    let _e1471 = select(1f, -1f, ((vertex_index_1 & 1u) == 0u));
    let _e1473 = select(0f, select(select(0f, 1f, (_e879 < _e882)), 0f, (_e307 == 0u)), ((_e901 == -1f) | (_e109 == _e901)));
    let _e1475 = (_e1473 * (_e1471 * bitcast<f32>(_e1441)));
    let _e1479 = (_e919 + (_e1068 * _e1475));
    let _e1480 = (_e925 + (_e1070 * _e1475));
    let _e1481 = (_e931 + (_e1072 * _e1475));
    let _e1485 = uniform_struct_0_0_.f44_.x;
    let _e1489 = uniform_struct_0_0_.f44_.y;
    let _e1493 = uniform_struct_0_0_.f44_.z;
    let _e1504 = uniform_struct_0_0_.f11_.x;
    let _e1509 = uniform_struct_0_0_.f12_.x;
    let _e1515 = uniform_struct_0_0_.f13_.x;
    let _e1521 = uniform_struct_0_0_.f14_.x;
    let _e1526 = uniform_struct_0_0_.f44_.x;
    let _e1530 = uniform_struct_0_0_.f44_.y;
    let _e1534 = uniform_struct_0_0_.f44_.z;
    let _e1545 = uniform_struct_0_0_.f11_.y;
    let _e1550 = uniform_struct_0_0_.f12_.y;
    let _e1556 = uniform_struct_0_0_.f13_.y;
    let _e1562 = uniform_struct_0_0_.f14_.y;
    let _e1567 = uniform_struct_0_0_.f44_.x;
    let _e1571 = uniform_struct_0_0_.f44_.y;
    let _e1575 = uniform_struct_0_0_.f44_.z;
    let _e1586 = uniform_struct_0_0_.f11_.z;
    let _e1591 = uniform_struct_0_0_.f12_.z;
    let _e1597 = uniform_struct_0_0_.f13_.z;
    let _e1603 = uniform_struct_0_0_.f14_.z;
    let _e1608 = uniform_struct_0_0_.f44_.x;
    let _e1612 = uniform_struct_0_0_.f44_.y;
    let _e1616 = uniform_struct_0_0_.f44_.z;
    let _e1627 = uniform_struct_0_0_.f11_.w;
    let _e1632 = uniform_struct_0_0_.f12_.w;
    let _e1638 = uniform_struct_0_0_.f13_.w;
    let _e1644 = uniform_struct_0_0_.f14_.w;
    vertex_out_2.position = vec4<f32>((_e1521 + ((((_e1479 - _e1485) * _e1504) + ((_e1480 - _e1489) * _e1509)) + ((_e1481 - _e1493) * _e1515))), (_e1562 + ((((_e1479 - _e1526) * _e1545) + ((_e1480 - _e1530) * _e1550)) + ((_e1481 - _e1534) * _e1556))), (_e1603 + ((((_e1479 - _e1567) * _e1586) + ((_e1480 - _e1571) * _e1591)) + ((_e1481 - _e1575) * _e1597))), (_e1644 + ((((_e1479 - _e1608) * _e1627) + ((_e1480 - _e1612) * _e1632)) + ((_e1481 - _e1616) * _e1638))));
    let _e1656 = floor((_e129 / _e149));
    let _e1666 = uniform_struct_0_0_.f46_.x;
    let _e1670 = uniform_struct_0_0_.f46_.y;
    let _e1674 = uniform_struct_0_0_.f46_.z;
    let _e1678 = uniform_struct_0_0_.f46_.w;
    let _e1683 = select(0f, 1f, (_e309 == 0u));
    let _e1687 = uniform_struct_0_0_.f47_.x;
    let _e1691 = uniform_struct_0_0_.f47_.y;
    let _e1695 = uniform_struct_0_0_.f47_.z;
    let _e1699 = uniform_struct_0_0_.f47_.w;
    let _e1704 = select(0f, 1f, (_e309 == 1u));
    let _e1708 = uniform_struct_0_0_.f48_.x;
    let _e1712 = uniform_struct_0_0_.f48_.y;
    let _e1716 = uniform_struct_0_0_.f48_.z;
    let _e1720 = uniform_struct_0_0_.f48_.w;
    let _e1725 = select(0f, 1f, (_e309 == 2u));
    let _e1729 = uniform_struct_0_0_.f49_.x;
    let _e1733 = uniform_struct_0_0_.f49_.y;
    let _e1737 = uniform_struct_0_0_.f49_.z;
    let _e1741 = uniform_struct_0_0_.f49_.w;
    let _e1746 = select(0f, 1f, (_e309 == 3u));
    let _e1750 = uniform_struct_0_0_.f50_.x;
    let _e1754 = uniform_struct_0_0_.f50_.y;
    let _e1758 = uniform_struct_0_0_.f50_.z;
    let _e1762 = uniform_struct_0_0_.f50_.w;
    let _e1767 = select(0f, 1f, (_e309 == 4u));
    let _e1771 = uniform_struct_0_0_.f51_.x;
    let _e1775 = uniform_struct_0_0_.f51_.y;
    let _e1779 = uniform_struct_0_0_.f51_.z;
    let _e1783 = uniform_struct_0_0_.f51_.w;
    let _e1788 = select(0f, 1f, (_e309 == 5u));
    let _e1792 = uniform_struct_0_0_.f52_.x;
    let _e1796 = uniform_struct_0_0_.f52_.y;
    let _e1800 = uniform_struct_0_0_.f52_.z;
    let _e1804 = uniform_struct_0_0_.f52_.w;
    let _e1809 = select(0f, 1f, (_e309 == 6u));
    let _e1813 = uniform_struct_0_0_.f53_.x;
    let _e1817 = uniform_struct_0_0_.f53_.y;
    let _e1821 = uniform_struct_0_0_.f53_.z;
    let _e1825 = uniform_struct_0_0_.f53_.w;
    let _e1830 = select(0f, 1f, (_e309 == 7u));
    let _e1834 = uniform_struct_0_0_.f54_.x;
    let _e1838 = uniform_struct_0_0_.f54_.y;
    let _e1842 = uniform_struct_0_0_.f54_.z;
    let _e1846 = uniform_struct_0_0_.f54_.w;
    let _e1851 = select(0f, 1f, (_e309 == 8u));
    let _e1855 = uniform_struct_0_0_.f55_.x;
    let _e1859 = uniform_struct_0_0_.f55_.y;
    let _e1863 = uniform_struct_0_0_.f55_.z;
    let _e1867 = uniform_struct_0_0_.f55_.w;
    let _e1872 = select(0f, 1f, (_e309 == 9u));
    let _e1876 = uniform_struct_0_0_.f56_.x;
    let _e1880 = uniform_struct_0_0_.f56_.y;
    let _e1884 = uniform_struct_0_0_.f56_.z;
    let _e1888 = uniform_struct_0_0_.f56_.w;
    let _e1893 = select(0f, 1f, (_e309 == 10u));
    let _e1897 = uniform_struct_0_0_.f57_.x;
    let _e1901 = uniform_struct_0_0_.f57_.y;
    let _e1905 = uniform_struct_0_0_.f57_.z;
    let _e1909 = uniform_struct_0_0_.f57_.w;
    let _e1914 = select(0f, 1f, (_e309 == 11u));
    let _e1918 = uniform_struct_0_0_.f58_.x;
    let _e1922 = uniform_struct_0_0_.f58_.y;
    let _e1926 = uniform_struct_0_0_.f58_.z;
    let _e1930 = uniform_struct_0_0_.f58_.w;
    let _e1935 = select(0f, 1f, (_e309 == 12u));
    let _e1939 = uniform_struct_0_0_.f59_.x;
    let _e1943 = uniform_struct_0_0_.f59_.y;
    let _e1947 = uniform_struct_0_0_.f59_.z;
    let _e1951 = uniform_struct_0_0_.f59_.w;
    let _e1956 = select(0f, 1f, (_e309 == 13u));
    let _e1960 = uniform_struct_0_0_.f60_.x;
    let _e1964 = uniform_struct_0_0_.f60_.y;
    let _e1968 = uniform_struct_0_0_.f60_.z;
    let _e1972 = uniform_struct_0_0_.f60_.w;
    let _e1977 = select(0f, 1f, (_e309 == 14u));
    let _e1981 = uniform_struct_0_0_.f61_.x;
    let _e1985 = uniform_struct_0_0_.f61_.y;
    let _e1989 = uniform_struct_0_0_.f61_.z;
    let _e1993 = uniform_struct_0_0_.f61_.w;
    let _e1998 = select(0f, 1f, (_e309 == 15u));
    vertex_out_2.o0_ = vec2<f32>(((((((((((((((((((_e1683 * _e1666) + 0f) + (_e1704 * _e1687)) + (_e1725 * _e1708)) + (_e1746 * _e1729)) + (_e1767 * _e1750)) + (_e1788 * _e1771)) + (_e1809 * _e1792)) + (_e1830 * _e1813)) + (_e1851 * _e1834)) + (_e1872 * _e1855)) + (_e1893 * _e1876)) + (_e1914 * _e1897)) + (_e1935 * _e1918)) + (_e1956 * _e1939)) + (_e1977 * _e1960)) + (_e1998 * _e1981)) + (((((_e1471 * 0.5f) + 0.5f) + (_e129 - (_e149 * _e1656))) / _e149) * (((((((((((((((((_e1683 * _e1674) + 0f) + (_e1704 * _e1695)) + (_e1725 * _e1716)) + (_e1746 * _e1737)) + (_e1767 * _e1758)) + (_e1788 * _e1779)) + (_e1809 * _e1800)) + (_e1830 * _e1821)) + (_e1851 * _e1842)) + (_e1872 * _e1863)) + (_e1893 * _e1884)) + (_e1914 * _e1905)) + (_e1935 * _e1926)) + (_e1956 * _e1947)) + (_e1977 * _e1968)) + (_e1998 * _e1989)))), ((((((((((((((((((_e1683 * _e1670) + 0f) + (_e1704 * _e1691)) + (_e1725 * _e1712)) + (_e1746 * _e1733)) + (_e1767 * _e1754)) + (_e1788 * _e1775)) + (_e1809 * _e1796)) + (_e1830 * _e1817)) + (_e1851 * _e1838)) + (_e1872 * _e1859)) + (_e1893 * _e1880)) + (_e1914 * _e1901)) + (_e1935 * _e1922)) + (_e1956 * _e1943)) + (_e1977 * _e1964)) + (_e1998 * _e1985)) + ((((f32(_e889) / _e884) + _e1656) / _e154) * (((((((((((((((((_e1683 * _e1678) + 0f) + (_e1704 * _e1699)) + (_e1725 * _e1720)) + (_e1746 * _e1741)) + (_e1767 * _e1762)) + (_e1788 * _e1783)) + (_e1809 * _e1804)) + (_e1830 * _e1825)) + (_e1851 * _e1846)) + (_e1872 * _e1867)) + (_e1893 * _e1888)) + (_e1914 * _e1909)) + (_e1935 * _e1930)) + (_e1956 * _e1951)) + (_e1977 * _e1972)) + (_e1998 * _e1993)))));
    vertex_out_2.o1_ = vec4<f32>(bitcast<f32>(_e1447), bitcast<f32>(_e1453), bitcast<f32>(_e1459), bitcast<f32>(_e1465));
    let _e2144 = uniform_struct_0_0_.f19_.x;
    let _e2148 = uniform_struct_0_0_.f19_.y;
    let _e2152 = uniform_struct_0_0_.f19_.z;
    let _e2160 = uniform_struct_0_0_.f44_.x;
    let _e2164 = uniform_struct_0_0_.f44_.y;
    let _e2168 = uniform_struct_0_0_.f44_.z;
    vertex_out_2.o2_ = vec4<f32>(dot(vec3<f32>(((_e919 - _e2160) - _e2144), ((_e925 - _e2164) - _e2148), ((_e931 - _e2168) - _e2152)), vec3<f32>(_e969, _e973, _e977)), _e109, (_e1471 * _e1473), 0f);
    let _e2188 = vertex_out_2;
    return _e2188;
}
