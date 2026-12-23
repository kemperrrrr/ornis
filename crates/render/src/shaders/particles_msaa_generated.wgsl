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
    var requested_u002e_sroa_u002e_0_u002e_0_: u32;
    var window_u002e_sroa_u002e_0_u002e_057_: u32;

    let _e9 = uniform_struct_0_0_.f1_.y;
    let _e22 = atomicAdd((&atomic_storage_0_3_[u32(_e9)]), 0u);
    let _e26 = uniform_struct_0_0_.f1_.x;
    let _e39 = u32(_e26);
    let _e47 = uniform_struct_0_0_.f27_.y;
    let _e60 = select(_e39, min((_e22 + bitcast<u32>(_e47)), _e39), (_e22 < _e39));
    let _e68 = uniform_struct_0_0_.f1_.y;
    let _e81 = atomicAdd((&atomic_storage_0_3_[u32(_e68)]), (_e60 - _e22));
    let _e89 = uniform_struct_0_0_.f7_.y;
    let _e105 = uniform_struct_0_0_.f30_.y;
    if !((_e105 >= 1f)) {
        requested_u002e_sroa_u002e_0_u002e_0_ = 1u;
    } else {
        requested_u002e_sroa_u002e_0_u002e_0_ = min(u32(_e105), 16u);
    }
    let _e124 = requested_u002e_sroa_u002e_0_u002e_0_;
    if (_e124 == 0u) {
        return;
    } else {
        let _e130 = (((_e60 + 4294967295u) + _e124) / _e124);
        window_u002e_sroa_u002e_0_u002e_057_ = 0u;
        loop {
            let _e134 = window_u002e_sroa_u002e_0_u002e_057_;
            let _e135 = (_e134 * _e130);
            let _e140 = select(0u, min((_e60 - _e135), _e130), (_e135 < _e60));
            let _e142 = (_e134 << 3u);
            storage_0_4_[_e142] = 4u;
            storage_0_4_[(_e142 | 1u)] = _e140;
            storage_0_4_[(_e142 | 2u)] = 0u;
            storage_0_4_[(_e142 | 3u)] = _e135;
            storage_0_4_[(_e142 | 4u)] = 16u;
            storage_0_4_[(_e142 | 5u)] = _e140;
            storage_0_4_[(_e142 | 6u)] = 0u;
            storage_0_4_[(_e142 | 7u)] = _e135;
            let _e178 = (_e134 + 1u);
            if (_e178 == _e124) {
                break;
            } else {
                window_u002e_sroa_u002e_0_u002e_057_ = _e178;
                continue;
            }
        }
        storage_0_4_[128u] = bitcast<u32>(_e89);
        storage_0_4_[129u] = _e60;
        storage_0_4_[130u] = 0u;
        storage_0_4_[131u] = 0u;
        storage_0_4_[132u] = 0u;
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
    let _e44 = (_e41 * 65u);
    storage_0_2_[(_e44 + 19u)] = 1e30f;
    storage_0_2_[(_e44 + 18u)] = 4294967300.0f;
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_simulate(@builtin(global_invocation_id) global_invocation_id_3: vec3<u32>) {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_1: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_2: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_3: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_4: u32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_48_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_cursor_u002e_sink: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_10_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_7_u002e_0_: f32;
    var collided1_: array<u32, 65>;
    var collided_u002e_sroa_u002e_0_: array<u32, 38>;
    var collided_u002e_sroa_u002e_11_u002e_1_: f32;
    var collided_u002e_sroa_u002e_15_u002e_1_: f32;
    var collided_u002e_sroa_u002e_16_u002e_1_: f32;
    var collided_u002e_sroa_u002e_17_u002e_sroa_u002e_0_u002e_1_: f32;
    var collided_u002e_sroa_u002e_17_u002e_sroa_u002e_8_u002e_1_: f32;
    var collided_u002e_sroa_u002e_17_u002e_sroa_u002e_9_u002e_1_: f32;
    var collided_u002e_sroa_u002e_20_u002e_1_: f32;
    var collided_u002e_sroa_u002e_24_u002e_1_: f32;
    var collided_u002e_sroa_u002e_27_u002e_1_: f32;
    var collided_u002e_sroa_u002e_30_u002e_1_: f32;
    var collided_u002e_sroa_u002e_33_u002e_1_: f32;
    var collided_u002e_sroa_u002e_36_u002e_1_: f32;
    var collided_u002e_sroa_u002e_39_u002e_1_: f32;
    var collided_u002e_sroa_u002e_42_u002e_1_: f32;
    var collided_u002e_sroa_u002e_45_u002e_1_: f32;
    var collided_u002e_sroa_u002e_48_u002e_1_: f32;
    var collided_u002e_sroa_u002e_51_u002e_1_: f32;
    var collided_u002e_sroa_u002e_54_u002e_1_: f32;
    var collided_u002e_sroa_u002e_60_u002e_1_: f32;
    var collided_u002e_sroa_u002e_63_u002e_1_: f32;
    var collided_u002e_sroa_u002e_66_u002e_1_: f32;
    var collided_u002e_sroa_u002e_69_u002e_1_: f32;
    var collided_u002e_sroa_u002e_72_u002e_1_: f32;
    var collided_u002e_sroa_u002e_75_u002e_1_: u32;
    var collided_u002e_sroa_u002e_78_u002e_1_: u32;
    var collided_u002e_sroa_u002e_81_u002e_1_: u32;
    var low_raw_u002e_sroa_u002e_0_u002e_1_: f32;
    var low_raw_u002e_sroa_u002e_0_u002e_1_1: f32;
    var low_u002e_sroa_u002e_0_u002e_2_: u32;
    var low_u002e_sroa_u002e_0_u002e_2_1: u32;
    var next: array<u32, 65>;
    var previous: array<u32, 65>;
    var recovered_u002e_sroa_u002e_0_u002e_1_: f32;
    var recovered_u002e_sroa_u002e_11_u002e_1_: f32;
    var recovered_u002e_sroa_u002e_9_u002e_1_: f32;
    var step_: array<u32, 22>;
    var trail: array<u32, 32>;
    var trail_1: array<u32, 32>;
    var trail_count_u002e_sroa_u002e_0_u002e_0_: u32;
    var trail_head_u002e_sroa_u002e_0_u002e_0_: u32;
    var unnamed: f32;
    var word_u002e_sroa_u002e_0_u002e_0_: u32;
    var word_u002e_sroa_u002e_0_u002e_0_1: u32;

    let _e12 = uniform_struct_0_0_.f0_.x;
    let _e28 = uniform_struct_0_0_.f4_.x;
    let _e32 = uniform_struct_0_0_.f4_.y;
    let _e36 = uniform_struct_0_0_.f4_.z;
    let _e44 = uniform_struct_0_0_.f5_.x;
    let _e48 = uniform_struct_0_0_.f5_.y;
    let _e52 = uniform_struct_0_0_.f5_.z;
    let _e60 = uniform_struct_0_0_.f2_.x;
    let _e76 = uniform_struct_0_0_.f24_.x;
    let _e80 = uniform_struct_0_0_.f24_.y;
    let _e84 = uniform_struct_0_0_.f24_.z;
    let _e88 = uniform_struct_0_0_.f24_.w;
    let _e92 = uniform_struct_0_0_.f25_.x;
    let _e96 = uniform_struct_0_0_.f25_.y;
    let _e100 = uniform_struct_0_0_.f25_.z;
    let _e104 = uniform_struct_0_0_.f25_.w;
    let _e108 = uniform_struct_0_0_.f19_.x;
    let _e112 = uniform_struct_0_0_.f19_.y;
    let _e116 = uniform_struct_0_0_.f19_.z;
    let _e120 = uniform_struct_0_0_.f19_.w;
    let _e124 = uniform_struct_0_0_.f20_.x;
    let _e128 = uniform_struct_0_0_.f20_.y;
    let _e144 = uniform_struct_0_0_.f1_.y;
    let _e162 = atomicAdd((&atomic_storage_0_3_[select(0u, 1u, (u32(_e144) == 0u))]), 0u);
    let _e166 = uniform_struct_0_0_.f1_.x;
    let _e179 = u32(_e166);
    if (global_invocation_id_3.x < min(_e162, _e179)) {
    } else {
        return;
    }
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
    let _e310 = (global_invocation_id_3.x * 65u);
    word_u002e_sroa_u002e_0_u002e_0_ = 0u;
    loop {
        let _e316 = word_u002e_sroa_u002e_0_u002e_0_;
        let _e320 = storage_0_1_[((_e310 + 33u) + _e316)];
        trail_1[(0u + _e316)] = bitcast<u32>(_e320);
        let _e326 = (_e316 + 1u);
        if (_e326 == 32u) {
            break;
        } else {
            word_u002e_sroa_u002e_0_u002e_0_ = _e326;
            continue;
        }
    }
    let _e332 = storage_0_1_[_e310];
    let _e337 = storage_0_1_[(_e310 + 1u)];
    let _e342 = storage_0_1_[(_e310 + 2u)];
    let _e347 = storage_0_1_[(_e310 + 3u)];
    let _e352 = storage_0_1_[(_e310 + 4u)];
    let _e357 = storage_0_1_[(_e310 + 5u)];
    let _e362 = storage_0_1_[(_e310 + 6u)];
    let _e367 = storage_0_1_[(_e310 + 7u)];
    let _e372 = storage_0_1_[(_e310 + 8u)];
    let _e377 = storage_0_1_[(_e310 + 9u)];
    let _e382 = storage_0_1_[(_e310 + 10u)];
    let _e387 = storage_0_1_[(_e310 + 11u)];
    let _e392 = storage_0_1_[(_e310 + 12u)];
    let _e397 = storage_0_1_[(_e310 + 13u)];
    let _e402 = storage_0_1_[(_e310 + 14u)];
    let _e407 = storage_0_1_[(_e310 + 15u)];
    let _e412 = storage_0_1_[(_e310 + 16u)];
    let _e417 = storage_0_1_[(_e310 + 17u)];
    let _e422 = storage_0_1_[(_e310 + 18u)];
    let _e427 = storage_0_1_[(_e310 + 19u)];
    let _e432 = storage_0_1_[(_e310 + 20u)];
    let _e437 = storage_0_1_[(_e310 + 21u)];
    let _e442 = storage_0_1_[(_e310 + 22u)];
    let _e447 = storage_0_1_[(_e310 + 23u)];
    let _e452 = storage_0_1_[(_e310 + 24u)];
    let _e457 = storage_0_1_[(_e310 + 25u)];
    let _e462 = storage_0_1_[(_e310 + 26u)];
    let _e467 = storage_0_1_[(_e310 + 27u)];
    let _e472 = storage_0_1_[(_e310 + 28u)];
    let _e477 = storage_0_1_[(_e310 + 29u)];
    let _e482 = storage_0_1_[(_e310 + 30u)];
    let _e488 = storage_0_1_[(_e310 + 31u)];
    let _e494 = storage_0_1_[(_e310 + 32u)];
    previous[(0u + 38u)] = bitcast<u32>(_e332);
    previous[(0u + 39u)] = bitcast<u32>(_e337);
    previous[(0u + 40u)] = bitcast<u32>(_e342);
    previous[(0u + 41u)] = bitcast<u32>(_e347);
    previous[(0u + 42u)] = bitcast<u32>(_e352);
    previous[(0u + 43u)] = bitcast<u32>(_e357);
    previous[(0u + 44u)] = bitcast<u32>(_e362);
    previous[(0u + 45u)] = bitcast<u32>(_e367);
    previous[(0u + 46u)] = bitcast<u32>(_e372);
    previous[(0u + 47u)] = bitcast<u32>(_e377);
    previous[(0u + 48u)] = bitcast<u32>(_e382);
    previous[(0u + 49u)] = bitcast<u32>(_e387);
    previous[(0u + 50u)] = bitcast<u32>(_e392);
    previous[(0u + 51u)] = bitcast<u32>(_e397);
    previous[(0u + 52u)] = bitcast<u32>(_e402);
    previous[(0u + 53u)] = bitcast<u32>(_e407);
    previous[(0u + 54u)] = bitcast<u32>(_e412);
    previous[(0u + 55u)] = bitcast<u32>(_e417);
    previous[(0u + 56u)] = bitcast<u32>(_e422);
    previous[(0u + 57u)] = bitcast<u32>(_e427);
    previous[(0u + 58u)] = bitcast<u32>(_e432);
    previous[(0u + 59u)] = bitcast<u32>(_e437);
    previous[(0u + 60u)] = bitcast<u32>(_e442);
    previous[(0u + 61u)] = bitcast<u32>(_e447);
    previous[(0u + 32u)] = bitcast<u32>(_e452);
    previous[(0u + 33u)] = bitcast<u32>(_e457);
    previous[(0u + 34u)] = bitcast<u32>(_e462);
    previous[(0u + 35u)] = bitcast<u32>(_e467);
    previous[(0u + 36u)] = bitcast<u32>(_e472);
    previous[(0u + 37u)] = bitcast<u32>(_e477);
    previous[(0u + 62u)] = u32(_e482);
    previous[(0u + 63u)] = u32(_e488);
    previous[(0u + 64u)] = u32(_e494);
    let _e660 = trail_1[0u];
    previous[0u] = _e660;
    let _e667 = trail_1[(0u + 1u)];
    previous[(0u + 1u)] = _e667;
    let _e676 = trail_1[(0u + 2u)];
    previous[(0u + 2u)] = _e676;
    let _e685 = trail_1[(0u + 3u)];
    previous[(0u + 3u)] = _e685;
    let _e694 = trail_1[(0u + 4u)];
    previous[(0u + 4u)] = _e694;
    let _e703 = trail_1[(0u + 5u)];
    previous[(0u + 5u)] = _e703;
    let _e712 = trail_1[(0u + 6u)];
    previous[(0u + 6u)] = _e712;
    let _e721 = trail_1[(0u + 7u)];
    previous[(0u + 7u)] = _e721;
    let _e730 = trail_1[(0u + 8u)];
    previous[(0u + 8u)] = _e730;
    let _e739 = trail_1[(0u + 9u)];
    previous[(0u + 9u)] = _e739;
    let _e748 = trail_1[(0u + 10u)];
    previous[(0u + 10u)] = _e748;
    let _e757 = trail_1[(0u + 11u)];
    previous[(0u + 11u)] = _e757;
    let _e766 = trail_1[(0u + 12u)];
    previous[(0u + 12u)] = _e766;
    let _e775 = trail_1[(0u + 13u)];
    previous[(0u + 13u)] = _e775;
    let _e784 = trail_1[(0u + 14u)];
    previous[(0u + 14u)] = _e784;
    let _e793 = trail_1[(0u + 15u)];
    previous[(0u + 15u)] = _e793;
    let _e802 = trail_1[(0u + 16u)];
    previous[(0u + 16u)] = _e802;
    let _e811 = trail_1[(0u + 17u)];
    previous[(0u + 17u)] = _e811;
    let _e820 = trail_1[(0u + 18u)];
    previous[(0u + 18u)] = _e820;
    let _e829 = trail_1[(0u + 19u)];
    previous[(0u + 19u)] = _e829;
    let _e838 = trail_1[(0u + 20u)];
    previous[(0u + 20u)] = _e838;
    let _e847 = trail_1[(0u + 21u)];
    previous[(0u + 21u)] = _e847;
    let _e856 = trail_1[(0u + 22u)];
    previous[(0u + 22u)] = _e856;
    let _e865 = trail_1[(0u + 23u)];
    previous[(0u + 23u)] = _e865;
    let _e874 = trail_1[(0u + 24u)];
    previous[(0u + 24u)] = _e874;
    let _e883 = trail_1[(0u + 25u)];
    previous[(0u + 25u)] = _e883;
    let _e892 = trail_1[(0u + 26u)];
    previous[(0u + 26u)] = _e892;
    let _e901 = trail_1[(0u + 27u)];
    previous[(0u + 27u)] = _e901;
    let _e910 = trail_1[(0u + 28u)];
    previous[(0u + 28u)] = _e910;
    let _e919 = trail_1[(0u + 29u)];
    previous[(0u + 29u)] = _e919;
    let _e928 = trail_1[(0u + 30u)];
    previous[(0u + 30u)] = _e928;
    let _e937 = trail_1[(0u + 31u)];
    previous[(0u + 31u)] = _e937;
    step_[(0u + 8u)] = bitcast<u32>(_e12);
    step_[(0u + 9u)] = bitcast<u32>(_e28);
    step_[(0u + 10u)] = bitcast<u32>(_e32);
    step_[(0u + 11u)] = bitcast<u32>(_e36);
    step_[(0u + 12u)] = bitcast<u32>(_e44);
    step_[(0u + 13u)] = bitcast<u32>(_e48);
    step_[(0u + 14u)] = bitcast<u32>(_e52);
    step_[(0u + 15u)] = bitcast<u32>(_e60);
    step_[0u] = u32(_e76);
    step_[(0u + 1u)] = bitcast<u32>(_e80);
    step_[(0u + 2u)] = bitcast<u32>(_e84);
    step_[(0u + 3u)] = bitcast<u32>(_e88);
    step_[(0u + 4u)] = bitcast<u32>(_e92);
    step_[(0u + 5u)] = bitcast<u32>(_e96);
    step_[(0u + 6u)] = bitcast<u32>(_e100);
    step_[(0u + 7u)] = bitcast<u32>(_e104);
    step_[(0u + 16u)] = bitcast<u32>(_e108);
    step_[(0u + 17u)] = bitcast<u32>(_e112);
    step_[(0u + 18u)] = bitcast<u32>(_e116);
    step_[(0u + 19u)] = bitcast<u32>(_e120);
    step_[(0u + 20u)] = bitcast<u32>(_e124);
    step_[(0u + 21u)] = bitcast<u32>(_e128);
    let _e1054 = previous[(0u + 38u)];
    let _e1055 = bitcast<f32>(_e1054);
    let _e1060 = previous[(0u + 39u)];
    let _e1061 = bitcast<f32>(_e1060);
    let _e1066 = previous[(0u + 40u)];
    let _e1067 = bitcast<f32>(_e1066);
    let _e1070 = step_[0u];
    let _e1075 = step_[(0u + 1u)];
    let _e1076 = bitcast<f32>(_e1075);
    let _e1081 = step_[(0u + 2u)];
    let _e1082 = bitcast<f32>(_e1081);
    let _e1087 = step_[(0u + 3u)];
    let _e1088 = bitcast<f32>(_e1087);
    let _e1093 = step_[(0u + 4u)];
    let _e1094 = bitcast<f32>(_e1093);
    let _e1099 = step_[(0u + 5u)];
    let _e1100 = bitcast<f32>(_e1099);
    switch _e1070 {
        case 1u: {
            let _e1101 = (_e1076 - _e1055);
            let _e1102 = (_e1082 - _e1061);
            let _e1103 = (_e1088 - _e1067);
            let _e1106 = dot(vec3<f32>(_e1101, _e1102, _e1103), vec3<f32>(_e1101, _e1102, _e1103));
            if !((_e1106 <= 0.00000001f)) {
                let _e1120 = ((_e1094 * (1f / ((_e1106 / (_e1100 * _e1100)) + 1f))) * (1f / sqrt(_e1106)));
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (_e1103 * _e1120);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (_e1102 * _e1120);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (_e1101 * _e1120);
            } else {
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        }
        case 2u: {
            let _e1137 = step_[(0u + 7u)];
            let _e1138 = bitcast<f32>(_e1137);
            let _e1143 = step_[(0u + 6u)];
            let _e1144 = bitcast<f32>(_e1143);
            let _e1145 = (_e1055 - _e1076);
            let _e1146 = (_e1061 - _e1082);
            let _e1147 = (_e1067 - _e1088);
            let _e1166 = (_e1094 * (1f / ((_e1144 * (_e1144 * dot(vec3<f32>(_e1145, _e1146, _e1147), vec3<f32>(_e1145, _e1146, _e1147)))) + 1f)));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (sin((_e1138 + (_e1145 * _e1144))) * _e1166);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (sin((_e1138 + (_e1147 * _e1144))) * _e1166);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (sin((_e1138 + (_e1146 * _e1144))) * _e1166);
        }
        default: {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    }
    let _e1180 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_10_u002e_0_;
    let _e1182 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_7_u002e_0_;
    let _e1184 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_0_u002e_0_;
    let _e1189 = step_[(0u + 9u)];
    let _e1195 = step_[(0u + 10u)];
    let _e1201 = step_[(0u + 11u)];
    let _e1207 = step_[(0u + 12u)];
    let _e1213 = step_[(0u + 13u)];
    let _e1219 = step_[(0u + 14u)];
    let _e1231 = previous[(0u + 41u)];
    let _e1232 = bitcast<f32>(_e1231);
    let _e1237 = step_[(0u + 15u)];
    let _e1238 = bitcast<f32>(_e1237);
    let _e1243 = step_[(0u + 8u)];
    let _e1244 = bitcast<f32>(_e1243);
    let _e1248 = (_e1232 + (_e1244 * ((_e1184 + (bitcast<f32>(_e1189) + bitcast<f32>(_e1207))) - (_e1232 * _e1238))));
    let _e1253 = previous[(0u + 42u)];
    let _e1254 = bitcast<f32>(_e1253);
    let _e1258 = (_e1254 + (_e1244 * ((_e1182 + (bitcast<f32>(_e1195) + bitcast<f32>(_e1213))) - (_e1238 * _e1254))));
    let _e1263 = previous[(0u + 43u)];
    let _e1264 = bitcast<f32>(_e1263);
    let _e1268 = (_e1264 + (_e1244 * ((_e1180 + (bitcast<f32>(_e1201) + bitcast<f32>(_e1219))) - (_e1238 * _e1264))));
    let _e1272 = (_e1055 + (_e1244 * _e1248));
    let _e1273 = (_e1061 + (_e1244 * _e1258));
    let _e1274 = (_e1067 + (_e1244 * _e1268));
    let _e1279 = previous[(0u + 44u)];
    let _e1281 = (_e1244 + bitcast<f32>(_e1279));
    let _e1286 = previous[(0u + 45u)];
    let _e1292 = previous[(0u + 46u)];
    let _e1298 = previous[(0u + 47u)];
    let _e1304 = previous[(0u + 48u)];
    let _e1310 = previous[(0u + 49u)];
    let _e1316 = previous[(0u + 50u)];
    let _e1322 = previous[(0u + 51u)];
    let _e1328 = previous[(0u + 52u)];
    let _e1334 = previous[(0u + 53u)];
    let _e1340 = previous[(0u + 54u)];
    let _e1346 = previous[(0u + 55u)];
    let _e1352 = previous[(0u + 56u)];
    let _e1357 = step_[(0u + 16u)];
    let _e1363 = step_[(0u + 17u)];
    let _e1369 = step_[(0u + 18u)];
    let _e1375 = step_[(0u + 19u)];
    let _e1381 = step_[(0u + 20u)];
    let _e1387 = step_[(0u + 21u)];
    let _e1399 = previous[(0u + 58u)];
    let _e1405 = previous[(0u + 59u)];
    let _e1411 = previous[(0u + 60u)];
    let _e1417 = previous[(0u + 61u)];
    let _e1418 = bitcast<f32>(_e1417);
    let _e1428 = previous[(0u + 32u)];
    let _e1434 = previous[(0u + 33u)];
    let _e1435 = bitcast<f32>(_e1434);
    let _e1440 = previous[(0u + 34u)];
    let _e1441 = bitcast<f32>(_e1440);
    let _e1446 = previous[(0u + 35u)];
    let _e1447 = bitcast<f32>(_e1446);
    let _e1452 = previous[(0u + 36u)];
    let _e1458 = previous[(0u + 37u)];
    if !((_e1441 <= 1f)) {
        let _e1464 = (_e1352 ^ 1603805692u);
        let _e1469 = (((_e1464 >> 16u) ^ _e1464) * 2146121005u);
        let _e1474 = (((_e1469 >> 15u) ^ _e1469) * 2221713035u);
        let _e1484 = ((f32(((_e1474 >> 24u) ^ (_e1474 >> 8u))) * 0.000000059604645f) + (_e1281 * _e1435));
        if (_e1447 == 1f) {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_cursor_u002e_sink = _e1484;
        } else {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_cursor_u002e_sink = (_e1441 * fract((_e1484 / _e1441)));
        }
        let _e1493 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_cursor_u002e_sink;
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_48_u002e_sroa_u002e_0_u002e_0_ = min(floor(_e1493), (_e1441 + -1f));
    } else {
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_48_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1428);
    }
    let _e1501 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_48_u002e_sroa_u002e_0_u002e_0_;
    let _e1509 = previous[(0u + 62u)];
    let _e1514 = previous[(0u + 63u)];
    let _e1519 = previous[(0u + 64u)];
    next[(0u + 38u)] = bitcast<u32>(_e1272);
    next[(0u + 39u)] = bitcast<u32>(_e1273);
    next[(0u + 40u)] = bitcast<u32>(_e1274);
    next[(0u + 41u)] = bitcast<u32>(_e1248);
    next[(0u + 42u)] = bitcast<u32>(_e1258);
    next[(0u + 43u)] = bitcast<u32>(_e1268);
    next[(0u + 44u)] = bitcast<u32>(_e1281);
    next[(0u + 45u)] = bitcast<u32>(bitcast<f32>(_e1286));
    next[(0u + 46u)] = bitcast<u32>(bitcast<f32>(_e1292));
    next[(0u + 47u)] = bitcast<u32>(bitcast<f32>(_e1298));
    next[(0u + 48u)] = bitcast<u32>(bitcast<f32>(_e1304));
    next[(0u + 49u)] = bitcast<u32>(bitcast<f32>(_e1310));
    next[(0u + 50u)] = bitcast<u32>(bitcast<f32>(_e1316));
    next[(0u + 51u)] = bitcast<u32>(bitcast<f32>(_e1322));
    next[(0u + 52u)] = bitcast<u32>(bitcast<f32>(_e1328));
    next[(0u + 53u)] = bitcast<u32>(bitcast<f32>(_e1334));
    next[(0u + 54u)] = bitcast<u32>(bitcast<f32>(_e1340));
    next[(0u + 55u)] = bitcast<u32>(bitcast<f32>(_e1346));
    next[(0u + 56u)] = _e1352;
    next[(0u + 57u)] = bitcast<u32>(-(dot(vec3<f32>((_e1272 - bitcast<f32>(_e1357)), (_e1273 - bitcast<f32>(_e1363)), (_e1274 - bitcast<f32>(_e1369))), vec3<f32>(bitcast<f32>(_e1375), bitcast<f32>(_e1381), bitcast<f32>(_e1387)))));
    next[(0u + 58u)] = bitcast<u32>(bitcast<f32>(_e1399));
    next[(0u + 59u)] = bitcast<u32>(bitcast<f32>(_e1405));
    next[(0u + 60u)] = bitcast<u32>((fract(((bitcast<f32>(_e1411) + (_e1244 * _e1418)) / 6.2831855f)) * 6.2831855f));
    next[(0u + 61u)] = bitcast<u32>(_e1418);
    next[(0u + 32u)] = bitcast<u32>(_e1501);
    next[(0u + 33u)] = bitcast<u32>(_e1435);
    next[(0u + 34u)] = bitcast<u32>(_e1441);
    next[(0u + 35u)] = bitcast<u32>(_e1447);
    next[(0u + 36u)] = bitcast<u32>(bitcast<f32>(_e1452));
    next[(0u + 37u)] = bitcast<u32>(bitcast<f32>(_e1458));
    next[(0u + 62u)] = _e1509;
    next[(0u + 63u)] = _e1514;
    next[(0u + 64u)] = _e1519;
    let _e1683 = previous[0u];
    next[0u] = _e1683;
    let _e1690 = previous[(0u + 1u)];
    next[(0u + 1u)] = _e1690;
    let _e1699 = previous[(0u + 2u)];
    next[(0u + 2u)] = _e1699;
    let _e1708 = previous[(0u + 3u)];
    next[(0u + 3u)] = _e1708;
    let _e1717 = previous[(0u + 4u)];
    next[(0u + 4u)] = _e1717;
    let _e1726 = previous[(0u + 5u)];
    next[(0u + 5u)] = _e1726;
    let _e1735 = previous[(0u + 6u)];
    next[(0u + 6u)] = _e1735;
    let _e1744 = previous[(0u + 7u)];
    next[(0u + 7u)] = _e1744;
    let _e1753 = previous[(0u + 8u)];
    next[(0u + 8u)] = _e1753;
    let _e1762 = previous[(0u + 9u)];
    next[(0u + 9u)] = _e1762;
    let _e1771 = previous[(0u + 10u)];
    next[(0u + 10u)] = _e1771;
    let _e1780 = previous[(0u + 11u)];
    next[(0u + 11u)] = _e1780;
    let _e1789 = previous[(0u + 12u)];
    next[(0u + 12u)] = _e1789;
    let _e1798 = previous[(0u + 13u)];
    next[(0u + 13u)] = _e1798;
    let _e1807 = previous[(0u + 14u)];
    next[(0u + 14u)] = _e1807;
    let _e1816 = previous[(0u + 15u)];
    next[(0u + 15u)] = _e1816;
    let _e1825 = previous[(0u + 16u)];
    next[(0u + 16u)] = _e1825;
    let _e1834 = previous[(0u + 17u)];
    next[(0u + 17u)] = _e1834;
    let _e1843 = previous[(0u + 18u)];
    next[(0u + 18u)] = _e1843;
    let _e1852 = previous[(0u + 19u)];
    next[(0u + 19u)] = _e1852;
    let _e1861 = previous[(0u + 20u)];
    next[(0u + 20u)] = _e1861;
    let _e1870 = previous[(0u + 21u)];
    next[(0u + 21u)] = _e1870;
    let _e1879 = previous[(0u + 22u)];
    next[(0u + 22u)] = _e1879;
    let _e1888 = previous[(0u + 23u)];
    next[(0u + 23u)] = _e1888;
    let _e1897 = previous[(0u + 24u)];
    next[(0u + 24u)] = _e1897;
    let _e1906 = previous[(0u + 25u)];
    next[(0u + 25u)] = _e1906;
    let _e1915 = previous[(0u + 26u)];
    next[(0u + 26u)] = _e1915;
    let _e1924 = previous[(0u + 27u)];
    next[(0u + 27u)] = _e1924;
    let _e1933 = previous[(0u + 28u)];
    next[(0u + 28u)] = _e1933;
    let _e1942 = previous[(0u + 29u)];
    next[(0u + 29u)] = _e1942;
    let _e1951 = previous[(0u + 30u)];
    next[(0u + 30u)] = _e1951;
    let _e1960 = previous[(0u + 31u)];
    next[(0u + 31u)] = _e1960;
    let _e1968 = uniform_struct_0_0_.f23_.x;
    let _e1972 = uniform_struct_0_0_.f23_.y;
    let _e1976 = uniform_struct_0_0_.f23_.z;
    if (_e1968 == 0f) {
        let _e1985 = next[0u];
        collided_u002e_sroa_u002e_0_[0u] = _e1985;
        let _e1992 = next[(0u + 1u)];
        collided_u002e_sroa_u002e_0_[(0u + 1u)] = _e1992;
        let _e2001 = next[(0u + 2u)];
        collided_u002e_sroa_u002e_0_[(0u + 2u)] = _e2001;
        let _e2010 = next[(0u + 3u)];
        collided_u002e_sroa_u002e_0_[(0u + 3u)] = _e2010;
        let _e2019 = next[(0u + 4u)];
        collided_u002e_sroa_u002e_0_[(0u + 4u)] = _e2019;
        let _e2028 = next[(0u + 5u)];
        collided_u002e_sroa_u002e_0_[(0u + 5u)] = _e2028;
        let _e2037 = next[(0u + 6u)];
        collided_u002e_sroa_u002e_0_[(0u + 6u)] = _e2037;
        let _e2046 = next[(0u + 7u)];
        collided_u002e_sroa_u002e_0_[(0u + 7u)] = _e2046;
        let _e2055 = next[(0u + 8u)];
        collided_u002e_sroa_u002e_0_[(0u + 8u)] = _e2055;
        let _e2064 = next[(0u + 9u)];
        collided_u002e_sroa_u002e_0_[(0u + 9u)] = _e2064;
        let _e2073 = next[(0u + 10u)];
        collided_u002e_sroa_u002e_0_[(0u + 10u)] = _e2073;
        let _e2082 = next[(0u + 11u)];
        collided_u002e_sroa_u002e_0_[(0u + 11u)] = _e2082;
        let _e2091 = next[(0u + 12u)];
        collided_u002e_sroa_u002e_0_[(0u + 12u)] = _e2091;
        let _e2100 = next[(0u + 13u)];
        collided_u002e_sroa_u002e_0_[(0u + 13u)] = _e2100;
        let _e2109 = next[(0u + 14u)];
        collided_u002e_sroa_u002e_0_[(0u + 14u)] = _e2109;
        let _e2118 = next[(0u + 15u)];
        collided_u002e_sroa_u002e_0_[(0u + 15u)] = _e2118;
        let _e2127 = next[(0u + 16u)];
        collided_u002e_sroa_u002e_0_[(0u + 16u)] = _e2127;
        let _e2136 = next[(0u + 17u)];
        collided_u002e_sroa_u002e_0_[(0u + 17u)] = _e2136;
        let _e2145 = next[(0u + 18u)];
        collided_u002e_sroa_u002e_0_[(0u + 18u)] = _e2145;
        let _e2154 = next[(0u + 19u)];
        collided_u002e_sroa_u002e_0_[(0u + 19u)] = _e2154;
        let _e2163 = next[(0u + 20u)];
        collided_u002e_sroa_u002e_0_[(0u + 20u)] = _e2163;
        let _e2172 = next[(0u + 21u)];
        collided_u002e_sroa_u002e_0_[(0u + 21u)] = _e2172;
        let _e2181 = next[(0u + 22u)];
        collided_u002e_sroa_u002e_0_[(0u + 22u)] = _e2181;
        let _e2190 = next[(0u + 23u)];
        collided_u002e_sroa_u002e_0_[(0u + 23u)] = _e2190;
        let _e2199 = next[(0u + 24u)];
        collided_u002e_sroa_u002e_0_[(0u + 24u)] = _e2199;
        let _e2208 = next[(0u + 25u)];
        collided_u002e_sroa_u002e_0_[(0u + 25u)] = _e2208;
        let _e2217 = next[(0u + 26u)];
        collided_u002e_sroa_u002e_0_[(0u + 26u)] = _e2217;
        let _e2226 = next[(0u + 27u)];
        collided_u002e_sroa_u002e_0_[(0u + 27u)] = _e2226;
        let _e2235 = next[(0u + 28u)];
        collided_u002e_sroa_u002e_0_[(0u + 28u)] = _e2235;
        let _e2244 = next[(0u + 29u)];
        collided_u002e_sroa_u002e_0_[(0u + 29u)] = _e2244;
        let _e2253 = next[(0u + 30u)];
        collided_u002e_sroa_u002e_0_[(0u + 30u)] = _e2253;
        let _e2262 = next[(0u + 31u)];
        collided_u002e_sroa_u002e_0_[(0u + 31u)] = _e2262;
        let _e2271 = next[(0u + 32u)];
        collided_u002e_sroa_u002e_0_[(0u + 32u)] = _e2271;
        let _e2280 = next[(0u + 33u)];
        collided_u002e_sroa_u002e_0_[(0u + 33u)] = _e2280;
        let _e2289 = next[(0u + 34u)];
        collided_u002e_sroa_u002e_0_[(0u + 34u)] = _e2289;
        let _e2298 = next[(0u + 35u)];
        collided_u002e_sroa_u002e_0_[(0u + 35u)] = _e2298;
        let _e2307 = next[(0u + 36u)];
        collided_u002e_sroa_u002e_0_[(0u + 36u)] = _e2307;
        let _e2316 = next[(0u + 37u)];
        collided_u002e_sroa_u002e_0_[(0u + 37u)] = _e2316;
        let _e2325 = next[(0u + 38u)];
        let _e2331 = next[(0u + 39u)];
        let _e2337 = next[(0u + 40u)];
        let _e2343 = next[(0u + 41u)];
        let _e2349 = next[(0u + 42u)];
        let _e2355 = next[(0u + 43u)];
        let _e2361 = next[(0u + 44u)];
        let _e2367 = next[(0u + 45u)];
        let _e2373 = next[(0u + 46u)];
        let _e2379 = next[(0u + 47u)];
        let _e2385 = next[(0u + 48u)];
        let _e2391 = next[(0u + 49u)];
        let _e2397 = next[(0u + 50u)];
        let _e2403 = next[(0u + 51u)];
        let _e2409 = next[(0u + 52u)];
        let _e2415 = next[(0u + 53u)];
        let _e2421 = next[(0u + 54u)];
        let _e2427 = next[(0u + 55u)];
        let _e2433 = next[(0u + 56u)];
        let _e2439 = next[(0u + 57u)];
        let _e2445 = next[(0u + 58u)];
        let _e2451 = next[(0u + 59u)];
        let _e2457 = next[(0u + 60u)];
        let _e2463 = next[(0u + 61u)];
        let _e2469 = next[(0u + 62u)];
        let _e2474 = next[(0u + 63u)];
        let _e2479 = next[(0u + 64u)];
        collided_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e2325);
        collided_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e2331);
        collided_u002e_sroa_u002e_16_u002e_1_ = bitcast<f32>(_e2337);
        collided_u002e_sroa_u002e_20_u002e_1_ = bitcast<f32>(_e2361);
        collided_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e2367);
        collided_u002e_sroa_u002e_27_u002e_1_ = bitcast<f32>(_e2373);
        collided_u002e_sroa_u002e_30_u002e_1_ = bitcast<f32>(_e2379);
        collided_u002e_sroa_u002e_33_u002e_1_ = bitcast<f32>(_e2385);
        collided_u002e_sroa_u002e_36_u002e_1_ = bitcast<f32>(_e2391);
        collided_u002e_sroa_u002e_39_u002e_1_ = bitcast<f32>(_e2397);
        collided_u002e_sroa_u002e_42_u002e_1_ = bitcast<f32>(_e2403);
        collided_u002e_sroa_u002e_45_u002e_1_ = bitcast<f32>(_e2409);
        collided_u002e_sroa_u002e_48_u002e_1_ = bitcast<f32>(_e2415);
        collided_u002e_sroa_u002e_51_u002e_1_ = bitcast<f32>(_e2421);
        collided_u002e_sroa_u002e_54_u002e_1_ = bitcast<f32>(_e2427);
        unnamed = bitcast<f32>(_e2433);
        collided_u002e_sroa_u002e_60_u002e_1_ = bitcast<f32>(_e2439);
        collided_u002e_sroa_u002e_63_u002e_1_ = bitcast<f32>(_e2445);
        collided_u002e_sroa_u002e_66_u002e_1_ = bitcast<f32>(_e2451);
        collided_u002e_sroa_u002e_69_u002e_1_ = bitcast<f32>(_e2457);
        collided_u002e_sroa_u002e_72_u002e_1_ = bitcast<f32>(_e2463);
        collided_u002e_sroa_u002e_75_u002e_1_ = _e2469;
        collided_u002e_sroa_u002e_78_u002e_1_ = _e2474;
        collided_u002e_sroa_u002e_81_u002e_1_ = _e2479;
        collided_u002e_sroa_u002e_17_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e2343);
        collided_u002e_sroa_u002e_17_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e2349);
        collided_u002e_sroa_u002e_17_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e2355);
    } else {
        let _e2508 = (0u + 38u);
        let _e2511 = next[_e2508];
        let _e2512 = bitcast<f32>(_e2511);
        let _e2517 = next[(0u + 39u)];
        let _e2518 = bitcast<f32>(_e2517);
        let _e2523 = next[(0u + 40u)];
        let _e2524 = bitcast<f32>(_e2523);
        let _e2528 = uniform_struct_0_0_.f11_.x;
        let _e2533 = uniform_struct_0_0_.f12_.x;
        let _e2539 = uniform_struct_0_0_.f13_.x;
        let _e2545 = uniform_struct_0_0_.f14_.x;
        let _e2550 = uniform_struct_0_0_.f11_.y;
        let _e2555 = uniform_struct_0_0_.f12_.y;
        let _e2561 = uniform_struct_0_0_.f13_.y;
        let _e2567 = uniform_struct_0_0_.f14_.y;
        let _e2572 = uniform_struct_0_0_.f11_.w;
        let _e2577 = uniform_struct_0_0_.f12_.w;
        let _e2583 = uniform_struct_0_0_.f13_.w;
        let _e2589 = uniform_struct_0_0_.f14_.w;
        let _e2590 = (_e2589 + (((_e2512 * _e2572) + (_e2518 * _e2577)) + (_e2524 * _e2583)));
        let _e2596 = select(0f, (1f / _e2590), (_e2590 > 0.000001f));
        let _e2597 = ((_e2545 + (((_e2512 * _e2528) + (_e2518 * _e2533)) + (_e2524 * _e2539))) * _e2596);
        let _e2598 = ((_e2567 + (((_e2512 * _e2550) + (_e2518 * _e2555)) + (_e2524 * _e2561))) * _e2596);
        let _e2600 = textureDimensions(tex_0_6_);
        let _e2607 = f32(_e2600.x);
        let _e2608 = (((_e2597 * 0.5f) + 0.5f) * _e2607);
        if ((_e2600.x != 0u) & !((_e2608 <= 0f))) {
            if (_e2608 < _e2607) {
                _0_u002e_sroa_u002e_0_u002e_0_2 = u32(_e2608);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_2 = (_e2600.x + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_2 = 0u;
        }
        let _e2624 = _0_u002e_sroa_u002e_0_u002e_0_2;
        let _e2629 = f32(_e2600.y);
        let _e2630 = ((0.5f - (_e2598 * 0.5f)) * _e2629);
        if ((_e2600.y != 0u) & !((_e2630 <= 0f))) {
            if (_e2630 < _e2629) {
                _0_u002e_sroa_u002e_0_u002e_0_4 = u32(_e2630);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_4 = (_e2600.y + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_4 = 0u;
        }
        let _e2646 = _0_u002e_sroa_u002e_0_u002e_0_4;
        if (_e2596 == 0f) {
            _0_u002e_sroa_u002e_0_u002e_0_ = -1f;
        } else {
            let _e2656 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e2624), bitcast<i32>(_e2646)), 0u);
            if !((_e2656 >= 1f)) {
                let _e2663 = uniform_struct_0_0_.f15_.w;
                let _e2668 = uniform_struct_0_0_.f16_.w;
                let _e2674 = uniform_struct_0_0_.f17_.w;
                let _e2680 = uniform_struct_0_0_.f18_.w;
                let _e2681 = (_e2680 + (((_e2597 * _e2663) + (_e2598 * _e2668)) + (_e2656 * _e2674)));
                let _e2685 = select(0.000001f, _e2681, (_e2681 > 0.000001f));
                let _e2689 = uniform_struct_0_0_.f15_.x;
                let _e2694 = uniform_struct_0_0_.f16_.x;
                let _e2700 = uniform_struct_0_0_.f17_.x;
                let _e2706 = uniform_struct_0_0_.f18_.x;
                let _e2712 = uniform_struct_0_0_.f15_.y;
                let _e2717 = uniform_struct_0_0_.f16_.y;
                let _e2723 = uniform_struct_0_0_.f17_.y;
                let _e2729 = uniform_struct_0_0_.f18_.y;
                let _e2735 = uniform_struct_0_0_.f15_.z;
                let _e2740 = uniform_struct_0_0_.f16_.z;
                let _e2746 = uniform_struct_0_0_.f17_.z;
                let _e2752 = uniform_struct_0_0_.f18_.z;
                let _e2758 = uniform_struct_0_0_.f19_.x;
                let _e2762 = uniform_struct_0_0_.f19_.y;
                let _e2766 = uniform_struct_0_0_.f19_.z;
                let _e2770 = uniform_struct_0_0_.f19_.w;
                let _e2774 = uniform_struct_0_0_.f20_.x;
                let _e2778 = uniform_struct_0_0_.f20_.y;
                _0_u002e_sroa_u002e_0_u002e_0_ = dot(vec3<f32>((((_e2706 + (((_e2597 * _e2689) + (_e2598 * _e2694)) + (_e2656 * _e2700))) / _e2685) - _e2758), (((_e2729 + (((_e2597 * _e2712) + (_e2598 * _e2717)) + (_e2656 * _e2723))) / _e2685) - _e2762), (((_e2752 + (((_e2597 * _e2735) + (_e2598 * _e2740)) + (_e2656 * _e2746))) / _e2685) - _e2766)), vec3<f32>(_e2770, _e2774, _e2778));
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = -1f;
            }
        }
        let _e2797 = _0_u002e_sroa_u002e_0_u002e_0_;
        if !((_e2797 <= 0f)) {
            let _e2804 = uniform_struct_0_0_.f19_.x;
            let _e2808 = uniform_struct_0_0_.f19_.y;
            let _e2812 = uniform_struct_0_0_.f19_.z;
            let _e2816 = uniform_struct_0_0_.f19_.w;
            let _e2820 = uniform_struct_0_0_.f20_.x;
            let _e2824 = uniform_struct_0_0_.f20_.y;
            let _e2836 = uniform_struct_0_0_.f19_.x;
            let _e2840 = uniform_struct_0_0_.f19_.y;
            let _e2844 = uniform_struct_0_0_.f19_.z;
            let _e2848 = uniform_struct_0_0_.f19_.w;
            let _e2852 = uniform_struct_0_0_.f20_.x;
            let _e2856 = uniform_struct_0_0_.f20_.y;
            let _e2870 = dot(vec3<f32>((_e2512 - _e2836), (_e2518 - _e2840), (_e2524 - _e2844)), vec3<f32>(_e2848, _e2852, _e2856));
            if !((_e2870 <= _e2797)) {
                if (_e1968 == 1f) {
                    let _e2879 = next[(0u + 41u)];
                    let _e2885 = next[(0u + 42u)];
                    let _e2891 = next[(0u + 43u)];
                    let _e2897 = next[(0u + 44u)];
                    let _e2898 = bitcast<f32>(_e2897);
                    let _e2903 = next[(0u + 57u)];
                    let _e2909 = next[(0u + 46u)];
                    let _e2915 = next[(0u + 47u)];
                    let _e2921 = next[(0u + 48u)];
                    let _e2927 = next[(0u + 49u)];
                    let _e2933 = next[(0u + 50u)];
                    let _e2939 = next[(0u + 51u)];
                    let _e2945 = next[(0u + 52u)];
                    let _e2951 = next[(0u + 53u)];
                    let _e2957 = next[(0u + 54u)];
                    let _e2963 = next[(0u + 55u)];
                    let _e2969 = next[(0u + 56u)];
                    let _e2975 = next[(0u + 58u)];
                    let _e2981 = next[(0u + 59u)];
                    let _e2987 = next[(0u + 60u)];
                    let _e2993 = next[(0u + 61u)];
                    let _e2996 = (0u + 32u);
                    let _e2998 = (0u + 32u);
                    let _e3001 = next[_e2996];
                    collided_u002e_sroa_u002e_0_[_e2998] = _e3001;
                    let _e3008 = next[(_e2996 + 1u)];
                    collided_u002e_sroa_u002e_0_[(_e2998 + 1u)] = _e3008;
                    let _e3017 = next[(_e2996 + 2u)];
                    collided_u002e_sroa_u002e_0_[(_e2998 + 2u)] = _e3017;
                    let _e3026 = next[(_e2996 + 3u)];
                    collided_u002e_sroa_u002e_0_[(_e2998 + 3u)] = _e3026;
                    let _e3035 = next[(_e2996 + 4u)];
                    collided_u002e_sroa_u002e_0_[(_e2998 + 4u)] = _e3035;
                    let _e3044 = next[(_e2996 + 5u)];
                    collided_u002e_sroa_u002e_0_[(_e2998 + 5u)] = _e3044;
                    let _e3053 = next[(0u + 62u)];
                    let _e3058 = next[(0u + 63u)];
                    let _e3063 = next[(0u + 64u)];
                    let _e3066 = next[0u];
                    collided_u002e_sroa_u002e_0_[0u] = _e3066;
                    let _e3073 = next[(0u + 1u)];
                    collided_u002e_sroa_u002e_0_[(0u + 1u)] = _e3073;
                    let _e3082 = next[(0u + 2u)];
                    collided_u002e_sroa_u002e_0_[(0u + 2u)] = _e3082;
                    let _e3091 = next[(0u + 3u)];
                    collided_u002e_sroa_u002e_0_[(0u + 3u)] = _e3091;
                    let _e3100 = next[(0u + 4u)];
                    collided_u002e_sroa_u002e_0_[(0u + 4u)] = _e3100;
                    let _e3109 = next[(0u + 5u)];
                    collided_u002e_sroa_u002e_0_[(0u + 5u)] = _e3109;
                    let _e3118 = next[(0u + 6u)];
                    collided_u002e_sroa_u002e_0_[(0u + 6u)] = _e3118;
                    let _e3127 = next[(0u + 7u)];
                    collided_u002e_sroa_u002e_0_[(0u + 7u)] = _e3127;
                    let _e3136 = next[(0u + 8u)];
                    collided_u002e_sroa_u002e_0_[(0u + 8u)] = _e3136;
                    let _e3145 = next[(0u + 9u)];
                    collided_u002e_sroa_u002e_0_[(0u + 9u)] = _e3145;
                    let _e3154 = next[(0u + 10u)];
                    collided_u002e_sroa_u002e_0_[(0u + 10u)] = _e3154;
                    let _e3163 = next[(0u + 11u)];
                    collided_u002e_sroa_u002e_0_[(0u + 11u)] = _e3163;
                    let _e3172 = next[(0u + 12u)];
                    collided_u002e_sroa_u002e_0_[(0u + 12u)] = _e3172;
                    let _e3181 = next[(0u + 13u)];
                    collided_u002e_sroa_u002e_0_[(0u + 13u)] = _e3181;
                    let _e3190 = next[(0u + 14u)];
                    collided_u002e_sroa_u002e_0_[(0u + 14u)] = _e3190;
                    let _e3199 = next[(0u + 15u)];
                    collided_u002e_sroa_u002e_0_[(0u + 15u)] = _e3199;
                    let _e3208 = next[(0u + 16u)];
                    collided_u002e_sroa_u002e_0_[(0u + 16u)] = _e3208;
                    let _e3217 = next[(0u + 17u)];
                    collided_u002e_sroa_u002e_0_[(0u + 17u)] = _e3217;
                    let _e3226 = next[(0u + 18u)];
                    collided_u002e_sroa_u002e_0_[(0u + 18u)] = _e3226;
                    let _e3235 = next[(0u + 19u)];
                    collided_u002e_sroa_u002e_0_[(0u + 19u)] = _e3235;
                    let _e3244 = next[(0u + 20u)];
                    collided_u002e_sroa_u002e_0_[(0u + 20u)] = _e3244;
                    let _e3253 = next[(0u + 21u)];
                    collided_u002e_sroa_u002e_0_[(0u + 21u)] = _e3253;
                    let _e3262 = next[(0u + 22u)];
                    collided_u002e_sroa_u002e_0_[(0u + 22u)] = _e3262;
                    let _e3271 = next[(0u + 23u)];
                    collided_u002e_sroa_u002e_0_[(0u + 23u)] = _e3271;
                    let _e3280 = next[(0u + 24u)];
                    collided_u002e_sroa_u002e_0_[(0u + 24u)] = _e3280;
                    let _e3289 = next[(0u + 25u)];
                    collided_u002e_sroa_u002e_0_[(0u + 25u)] = _e3289;
                    let _e3298 = next[(0u + 26u)];
                    collided_u002e_sroa_u002e_0_[(0u + 26u)] = _e3298;
                    let _e3307 = next[(0u + 27u)];
                    collided_u002e_sroa_u002e_0_[(0u + 27u)] = _e3307;
                    let _e3316 = next[(0u + 28u)];
                    collided_u002e_sroa_u002e_0_[(0u + 28u)] = _e3316;
                    let _e3325 = next[(0u + 29u)];
                    collided_u002e_sroa_u002e_0_[(0u + 29u)] = _e3325;
                    let _e3334 = next[(0u + 30u)];
                    collided_u002e_sroa_u002e_0_[(0u + 30u)] = _e3334;
                    let _e3343 = next[(0u + 31u)];
                    collided_u002e_sroa_u002e_0_[(0u + 31u)] = _e3343;
                    collided_u002e_sroa_u002e_11_u002e_1_ = _e2512;
                    collided_u002e_sroa_u002e_15_u002e_1_ = _e2518;
                    collided_u002e_sroa_u002e_16_u002e_1_ = _e2524;
                    collided_u002e_sroa_u002e_20_u002e_1_ = _e2898;
                    collided_u002e_sroa_u002e_24_u002e_1_ = _e2898;
                    collided_u002e_sroa_u002e_27_u002e_1_ = bitcast<f32>(_e2909);
                    collided_u002e_sroa_u002e_30_u002e_1_ = bitcast<f32>(_e2915);
                    collided_u002e_sroa_u002e_33_u002e_1_ = bitcast<f32>(_e2921);
                    collided_u002e_sroa_u002e_36_u002e_1_ = bitcast<f32>(_e2927);
                    collided_u002e_sroa_u002e_39_u002e_1_ = bitcast<f32>(_e2933);
                    collided_u002e_sroa_u002e_42_u002e_1_ = bitcast<f32>(_e2939);
                    collided_u002e_sroa_u002e_45_u002e_1_ = bitcast<f32>(_e2945);
                    collided_u002e_sroa_u002e_48_u002e_1_ = bitcast<f32>(_e2951);
                    collided_u002e_sroa_u002e_51_u002e_1_ = bitcast<f32>(_e2957);
                    collided_u002e_sroa_u002e_54_u002e_1_ = bitcast<f32>(_e2963);
                    unnamed = bitcast<f32>(_e2969);
                    collided_u002e_sroa_u002e_60_u002e_1_ = bitcast<f32>(_e2903);
                    collided_u002e_sroa_u002e_63_u002e_1_ = bitcast<f32>(_e2975);
                    collided_u002e_sroa_u002e_66_u002e_1_ = bitcast<f32>(_e2981);
                    collided_u002e_sroa_u002e_69_u002e_1_ = bitcast<f32>(_e2987);
                    collided_u002e_sroa_u002e_72_u002e_1_ = bitcast<f32>(_e2993);
                    collided_u002e_sroa_u002e_75_u002e_1_ = _e3053;
                    collided_u002e_sroa_u002e_78_u002e_1_ = _e3058;
                    collided_u002e_sroa_u002e_81_u002e_1_ = _e3063;
                    collided_u002e_sroa_u002e_17_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e2879);
                    collided_u002e_sroa_u002e_17_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e2885);
                    collided_u002e_sroa_u002e_17_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e2891);
                } else {
                    let _e3390 = uniform_struct_0_0_.f19_.w;
                    let _e3394 = uniform_struct_0_0_.f20_.x;
                    let _e3398 = uniform_struct_0_0_.f20_.y;
                    let _e3410 = uniform_struct_0_0_.f11_.x;
                    let _e3415 = uniform_struct_0_0_.f12_.x;
                    let _e3421 = uniform_struct_0_0_.f13_.x;
                    let _e3427 = uniform_struct_0_0_.f14_.x;
                    let _e3432 = uniform_struct_0_0_.f11_.y;
                    let _e3437 = uniform_struct_0_0_.f12_.y;
                    let _e3443 = uniform_struct_0_0_.f13_.y;
                    let _e3449 = uniform_struct_0_0_.f14_.y;
                    let _e3454 = uniform_struct_0_0_.f11_.w;
                    let _e3459 = uniform_struct_0_0_.f12_.w;
                    let _e3465 = uniform_struct_0_0_.f13_.w;
                    let _e3471 = uniform_struct_0_0_.f14_.w;
                    let _e3472 = (_e3471 + (((_e2512 * _e3454) + (_e2518 * _e3459)) + (_e2524 * _e3465)));
                    let _e3478 = select(0f, (1f / _e3472), (_e3472 > 0.000001f));
                    let _e3482 = textureDimensions(tex_0_6_);
                    let _e3489 = f32(_e3482.x);
                    let _e3490 = (((((_e3427 + (((_e2512 * _e3410) + (_e2518 * _e3415)) + (_e2524 * _e3421))) * _e3478) * 0.5f) + 0.5f) * _e3489);
                    if ((_e3482.x != 0u) & !((_e3490 <= 0f))) {
                        if (_e3490 < _e3489) {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = u32(_e3490);
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = (_e3482.x + 4294967295u);
                        }
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                    }
                    let _e3506 = _0_u002e_sroa_u002e_0_u002e_0_1;
                    let _e3511 = f32(_e3482.y);
                    let _e3512 = ((0.5f - (((_e3449 + (((_e2512 * _e3432) + (_e2518 * _e3437)) + (_e2524 * _e3443))) * _e3478) * 0.5f)) * _e3511);
                    if ((_e3482.y != 0u) & !((_e3512 <= 0f))) {
                        if (_e3512 < _e3511) {
                            _0_u002e_sroa_u002e_0_u002e_0_3 = u32(_e3512);
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_3 = (_e3482.y + 4294967295u);
                        }
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                    }
                    let _e3528 = _0_u002e_sroa_u002e_0_u002e_0_3;
                    if (_e3478 == 0f) {
                        recovered_u002e_sroa_u002e_0_u002e_1_ = _e3390;
                        recovered_u002e_sroa_u002e_9_u002e_1_ = _e3394;
                        recovered_u002e_sroa_u002e_11_u002e_1_ = _e3398;
                    } else {
                        let _e3535 = textureDimensions(tex_0_6_);
                        let _e3542 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e3506), bitcast<i32>(_e3528)), 0u);
                        if !((_e3542 >= 1f)) {
                            let _e3546 = f32(_e3506);
                            let _e3551 = u32(max((_e3546 + -1f), 0f));
                            let _e3558 = u32(min((_e3546 + 1f), (f32(_e3535.x) + -1f)));
                            let _e3559 = f32(_e3528);
                            let _e3564 = u32(max((_e3559 + -1f), 0f));
                            let _e3571 = u32(min((_e3559 + 1f), (f32(_e3535.y) + -1f)));
                            let _e3577 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e3551), bitcast<i32>(_e3528)), 0u);
                            let _e3582 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e3558), bitcast<i32>(_e3528)), 0u);
                            let _e3589 = !((_e3577 < 1f));
                            if (_e3589 | !((_e3582 < 1f))) {
                                low_raw_u002e_sroa_u002e_0_u002e_1_1 = select(_e3577, _e3582, _e3589);
                                low_u002e_sroa_u002e_0_u002e_2_1 = select(_e3551, _e3558, _e3589);
                            } else {
                                let _e3598 = (abs((_e3577 - _e3542)) < abs((_e3582 - _e3542)));
                                let _e3599 = select(_e3558, _e3551, _e3598);
                                if _e3598 {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e3577;
                                    low_u002e_sroa_u002e_0_u002e_2_1 = _e3599;
                                } else {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e3582;
                                    low_u002e_sroa_u002e_0_u002e_2_1 = _e3599;
                                }
                            }
                            let _e3605 = low_raw_u002e_sroa_u002e_0_u002e_1_1;
                            let _e3607 = low_u002e_sroa_u002e_0_u002e_2_1;
                            let _e3612 = select(0f, 1f, (_e3605 < 1f));
                            let _e3618 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e3506), bitcast<i32>(_e3564)), 0u);
                            let _e3623 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e3506), bitcast<i32>(_e3571)), 0u);
                            let _e3630 = !((_e3618 < 1f));
                            if (_e3630 | !((_e3623 < 1f))) {
                                low_raw_u002e_sroa_u002e_0_u002e_1_ = select(_e3618, _e3623, _e3630);
                                low_u002e_sroa_u002e_0_u002e_2_ = select(_e3564, _e3571, _e3630);
                            } else {
                                let _e3639 = (abs((_e3618 - _e3542)) < abs((_e3623 - _e3542)));
                                let _e3640 = select(_e3571, _e3564, _e3639);
                                if _e3639 {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_ = _e3618;
                                    low_u002e_sroa_u002e_0_u002e_2_ = _e3640;
                                } else {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_ = _e3623;
                                    low_u002e_sroa_u002e_0_u002e_2_ = _e3640;
                                }
                            }
                            let _e3646 = low_raw_u002e_sroa_u002e_0_u002e_1_;
                            let _e3648 = low_u002e_sroa_u002e_0_u002e_2_;
                            let _e3653 = select(0f, 1f, (_e3646 < 1f));
                            let _e3655 = textureDimensions(tex_0_6_);
                            let _e3663 = (_e3546 + 0.5f);
                            let _e3668 = (((_e3663 / f32(bitcast<i32>(_e3655.x))) * 2f) + -1f);
                            let _e3670 = (_e3559 + 0.5f);
                            let _e3675 = (1f - ((_e3670 / f32(bitcast<i32>(_e3655.y))) * 2f));
                            let _e3679 = uniform_struct_0_0_.f15_.w;
                            let _e3684 = uniform_struct_0_0_.f16_.w;
                            let _e3690 = uniform_struct_0_0_.f17_.w;
                            let _e3696 = uniform_struct_0_0_.f18_.w;
                            let _e3697 = (_e3696 + ((_e3542 * _e3690) + ((_e3679 * _e3668) + (_e3684 * _e3675))));
                            let _e3701 = select(0.000001f, _e3697, (_e3697 > 0.000001f));
                            let _e3705 = uniform_struct_0_0_.f15_.x;
                            let _e3710 = uniform_struct_0_0_.f16_.x;
                            let _e3716 = uniform_struct_0_0_.f17_.x;
                            let _e3722 = uniform_struct_0_0_.f18_.x;
                            let _e3724 = ((_e3722 + (((_e3668 * _e3705) + (_e3675 * _e3710)) + (_e3542 * _e3716))) / _e3701);
                            let _e3728 = uniform_struct_0_0_.f15_.y;
                            let _e3733 = uniform_struct_0_0_.f16_.y;
                            let _e3739 = uniform_struct_0_0_.f17_.y;
                            let _e3745 = uniform_struct_0_0_.f18_.y;
                            let _e3747 = ((_e3745 + (((_e3668 * _e3728) + (_e3675 * _e3733)) + (_e3542 * _e3739))) / _e3701);
                            let _e3751 = uniform_struct_0_0_.f15_.z;
                            let _e3756 = uniform_struct_0_0_.f16_.z;
                            let _e3762 = uniform_struct_0_0_.f17_.z;
                            let _e3768 = uniform_struct_0_0_.f18_.z;
                            let _e3770 = ((_e3768 + (((_e3668 * _e3751) + (_e3675 * _e3756)) + (_e3542 * _e3762))) / _e3701);
                            let _e3784 = ((((f32(_e3607) + 0.5f) / f32(bitcast<i32>(_e3655.x))) * 2f) + -1f);
                            let _e3789 = (1f - ((_e3670 / f32(bitcast<i32>(_e3655.y))) * 2f));
                            let _e3793 = uniform_struct_0_0_.f15_.w;
                            let _e3798 = uniform_struct_0_0_.f16_.w;
                            let _e3804 = uniform_struct_0_0_.f17_.w;
                            let _e3810 = uniform_struct_0_0_.f18_.w;
                            let _e3811 = (_e3810 + ((_e3605 * _e3804) + ((_e3793 * _e3784) + (_e3798 * _e3789))));
                            let _e3815 = select(0.000001f, _e3811, (_e3811 > 0.000001f));
                            let _e3819 = uniform_struct_0_0_.f15_.x;
                            let _e3824 = uniform_struct_0_0_.f16_.x;
                            let _e3830 = uniform_struct_0_0_.f17_.x;
                            let _e3836 = uniform_struct_0_0_.f18_.x;
                            let _e3842 = uniform_struct_0_0_.f15_.y;
                            let _e3847 = uniform_struct_0_0_.f16_.y;
                            let _e3853 = uniform_struct_0_0_.f17_.y;
                            let _e3859 = uniform_struct_0_0_.f18_.y;
                            let _e3865 = uniform_struct_0_0_.f15_.z;
                            let _e3870 = uniform_struct_0_0_.f16_.z;
                            let _e3876 = uniform_struct_0_0_.f17_.z;
                            let _e3882 = uniform_struct_0_0_.f18_.z;
                            let _e3895 = (((_e3663 / f32(bitcast<i32>(_e3655.x))) * 2f) + -1f);
                            let _e3903 = (1f - (((f32(_e3648) + 0.5f) / f32(bitcast<i32>(_e3655.y))) * 2f));
                            let _e3907 = uniform_struct_0_0_.f15_.w;
                            let _e3912 = uniform_struct_0_0_.f16_.w;
                            let _e3918 = uniform_struct_0_0_.f17_.w;
                            let _e3924 = uniform_struct_0_0_.f18_.w;
                            let _e3925 = (_e3924 + ((_e3646 * _e3918) + ((_e3907 * _e3895) + (_e3912 * _e3903))));
                            let _e3929 = select(0.000001f, _e3925, (_e3925 > 0.000001f));
                            let _e3933 = uniform_struct_0_0_.f15_.x;
                            let _e3938 = uniform_struct_0_0_.f16_.x;
                            let _e3944 = uniform_struct_0_0_.f17_.x;
                            let _e3950 = uniform_struct_0_0_.f18_.x;
                            let _e3956 = uniform_struct_0_0_.f15_.y;
                            let _e3961 = uniform_struct_0_0_.f16_.y;
                            let _e3967 = uniform_struct_0_0_.f17_.y;
                            let _e3973 = uniform_struct_0_0_.f18_.y;
                            let _e3979 = uniform_struct_0_0_.f15_.z;
                            let _e3984 = uniform_struct_0_0_.f16_.z;
                            let _e3990 = uniform_struct_0_0_.f17_.z;
                            let _e3996 = uniform_struct_0_0_.f18_.z;
                            let _e4002 = (_e3612 * (((_e3836 + (((_e3784 * _e3819) + (_e3789 * _e3824)) + (_e3605 * _e3830))) / _e3815) - _e3724));
                            let _e4003 = (_e3612 * (((_e3859 + (((_e3784 * _e3842) + (_e3789 * _e3847)) + (_e3605 * _e3853))) / _e3815) - _e3747));
                            let _e4004 = (_e3612 * (((_e3882 + (((_e3784 * _e3865) + (_e3789 * _e3870)) + (_e3605 * _e3876))) / _e3815) - _e3770));
                            let _e4008 = (_e3653 * (((_e3950 + (((_e3895 * _e3933) + (_e3903 * _e3938)) + (_e3646 * _e3944))) / _e3929) - _e3724));
                            let _e4009 = (_e3653 * (((_e3973 + (((_e3895 * _e3956) + (_e3903 * _e3961)) + (_e3646 * _e3967))) / _e3929) - _e3747));
                            let _e4010 = (_e3653 * (((_e3996 + (((_e3895 * _e3979) + (_e3903 * _e3984)) + (_e3646 * _e3990))) / _e3929) - _e3770));
                            let _e4027 = (((cross(vec3<f32>(_e4002, _e4003, _e4004), vec3<f32>(_e4008, _e4009, _e4010)).x * cross(vec3<f32>(_e4002, _e4003, _e4004), vec3<f32>(_e4008, _e4009, _e4010)).x) + (cross(vec3<f32>(_e4002, _e4003, _e4004), vec3<f32>(_e4008, _e4009, _e4010)).y * cross(vec3<f32>(_e4002, _e4003, _e4004), vec3<f32>(_e4008, _e4009, _e4010)).y)) + (cross(vec3<f32>(_e4002, _e4003, _e4004), vec3<f32>(_e4008, _e4009, _e4010)).z * cross(vec3<f32>(_e4002, _e4003, _e4004), vec3<f32>(_e4008, _e4009, _e4010)).z));
                            if (_e4027 > 0.000000000000000000000000000001f) {
                                let _e4032 = (1f / sqrt(_e4027));
                                recovered_u002e_sroa_u002e_0_u002e_1_ = (cross(vec3<f32>(_e4002, _e4003, _e4004), vec3<f32>(_e4008, _e4009, _e4010)).x * _e4032);
                                recovered_u002e_sroa_u002e_9_u002e_1_ = (cross(vec3<f32>(_e4002, _e4003, _e4004), vec3<f32>(_e4008, _e4009, _e4010)).y * _e4032);
                                recovered_u002e_sroa_u002e_11_u002e_1_ = (cross(vec3<f32>(_e4002, _e4003, _e4004), vec3<f32>(_e4008, _e4009, _e4010)).z * _e4032);
                            } else {
                                recovered_u002e_sroa_u002e_0_u002e_1_ = _e3390;
                                recovered_u002e_sroa_u002e_9_u002e_1_ = _e3394;
                                recovered_u002e_sroa_u002e_11_u002e_1_ = _e3398;
                            }
                        } else {
                            recovered_u002e_sroa_u002e_0_u002e_1_ = _e3390;
                            recovered_u002e_sroa_u002e_9_u002e_1_ = _e3394;
                            recovered_u002e_sroa_u002e_11_u002e_1_ = _e3398;
                        }
                    }
                    let _e4046 = recovered_u002e_sroa_u002e_0_u002e_1_;
                    let _e4048 = recovered_u002e_sroa_u002e_9_u002e_1_;
                    let _e4050 = recovered_u002e_sroa_u002e_11_u002e_1_;
                    let _e4055 = (dot(vec3<f32>(_e4046, _e4048, _e4050), vec3<f32>(_e2816, _e2820, _e2824)) > 0f);
                    let _e4059 = select(_e4046, -(_e4046), _e4055);
                    let _e4060 = select(_e4048, -(_e4048), _e4055);
                    let _e4061 = select(_e4050, -(_e4050), _e4055);
                    let _e4066 = ((_e2870 - _e2797) * dot(vec3<f32>(_e2816, _e2820, _e2824), vec3<f32>(_e4059, _e4060, _e4061)));
                    let _e4071 = select(0f, -(_e4066), (_e4066 < 0f));
                    let _e4075 = select(1f, _e4071, (_e4071 < 1f));
                    let _e4079 = (_e2512 + (_e4059 * _e4075));
                    let _e4080 = (_e2518 + (_e4060 * _e4075));
                    let _e4081 = (_e2524 + (_e4061 * _e4075));
                    let _e4086 = next[(0u + 41u)];
                    let _e4087 = bitcast<f32>(_e4086);
                    let _e4092 = next[(0u + 42u)];
                    let _e4093 = bitcast<f32>(_e4092);
                    let _e4098 = next[(0u + 43u)];
                    let _e4099 = bitcast<f32>(_e4098);
                    let _e4102 = dot(vec3<f32>(_e4087, _e4093, _e4099), vec3<f32>(_e4059, _e4060, _e4061));
                    let _e4114 = (1f - _e1976);
                    let _e4118 = (_e1972 * select(0f, _e4102, (_e4102 < 0f)));
                    let _e4129 = next[(0u + 45u)];
                    let _e4142 = next[(0u + 44u)];
                    let _e4148 = next[(0u + 46u)];
                    let _e4154 = next[(0u + 47u)];
                    let _e4160 = next[(0u + 48u)];
                    let _e4166 = next[(0u + 49u)];
                    let _e4172 = next[(0u + 50u)];
                    let _e4178 = next[(0u + 51u)];
                    let _e4184 = next[(0u + 52u)];
                    let _e4190 = next[(0u + 53u)];
                    let _e4196 = next[(0u + 54u)];
                    let _e4202 = next[(0u + 55u)];
                    let _e4208 = next[(0u + 56u)];
                    let _e4214 = next[(0u + 58u)];
                    let _e4220 = next[(0u + 59u)];
                    let _e4226 = next[(0u + 60u)];
                    let _e4232 = next[(0u + 61u)];
                    let _e4235 = (0u + 32u);
                    let _e4237 = (0u + 32u);
                    let _e4240 = next[_e4235];
                    collided_u002e_sroa_u002e_0_[_e4237] = _e4240;
                    let _e4247 = next[(_e4235 + 1u)];
                    collided_u002e_sroa_u002e_0_[(_e4237 + 1u)] = _e4247;
                    let _e4256 = next[(_e4235 + 2u)];
                    collided_u002e_sroa_u002e_0_[(_e4237 + 2u)] = _e4256;
                    let _e4265 = next[(_e4235 + 3u)];
                    collided_u002e_sroa_u002e_0_[(_e4237 + 3u)] = _e4265;
                    let _e4274 = next[(_e4235 + 4u)];
                    collided_u002e_sroa_u002e_0_[(_e4237 + 4u)] = _e4274;
                    let _e4283 = next[(_e4235 + 5u)];
                    collided_u002e_sroa_u002e_0_[(_e4237 + 5u)] = _e4283;
                    let _e4292 = next[(0u + 62u)];
                    let _e4297 = next[(0u + 63u)];
                    let _e4302 = next[(0u + 64u)];
                    let _e4305 = next[0u];
                    collided_u002e_sroa_u002e_0_[0u] = _e4305;
                    let _e4312 = next[(0u + 1u)];
                    collided_u002e_sroa_u002e_0_[(0u + 1u)] = _e4312;
                    let _e4321 = next[(0u + 2u)];
                    collided_u002e_sroa_u002e_0_[(0u + 2u)] = _e4321;
                    let _e4330 = next[(0u + 3u)];
                    collided_u002e_sroa_u002e_0_[(0u + 3u)] = _e4330;
                    let _e4339 = next[(0u + 4u)];
                    collided_u002e_sroa_u002e_0_[(0u + 4u)] = _e4339;
                    let _e4348 = next[(0u + 5u)];
                    collided_u002e_sroa_u002e_0_[(0u + 5u)] = _e4348;
                    let _e4357 = next[(0u + 6u)];
                    collided_u002e_sroa_u002e_0_[(0u + 6u)] = _e4357;
                    let _e4366 = next[(0u + 7u)];
                    collided_u002e_sroa_u002e_0_[(0u + 7u)] = _e4366;
                    let _e4375 = next[(0u + 8u)];
                    collided_u002e_sroa_u002e_0_[(0u + 8u)] = _e4375;
                    let _e4384 = next[(0u + 9u)];
                    collided_u002e_sroa_u002e_0_[(0u + 9u)] = _e4384;
                    let _e4393 = next[(0u + 10u)];
                    collided_u002e_sroa_u002e_0_[(0u + 10u)] = _e4393;
                    let _e4402 = next[(0u + 11u)];
                    collided_u002e_sroa_u002e_0_[(0u + 11u)] = _e4402;
                    let _e4411 = next[(0u + 12u)];
                    collided_u002e_sroa_u002e_0_[(0u + 12u)] = _e4411;
                    let _e4420 = next[(0u + 13u)];
                    collided_u002e_sroa_u002e_0_[(0u + 13u)] = _e4420;
                    let _e4429 = next[(0u + 14u)];
                    collided_u002e_sroa_u002e_0_[(0u + 14u)] = _e4429;
                    let _e4438 = next[(0u + 15u)];
                    collided_u002e_sroa_u002e_0_[(0u + 15u)] = _e4438;
                    let _e4447 = next[(0u + 16u)];
                    collided_u002e_sroa_u002e_0_[(0u + 16u)] = _e4447;
                    let _e4456 = next[(0u + 17u)];
                    collided_u002e_sroa_u002e_0_[(0u + 17u)] = _e4456;
                    let _e4465 = next[(0u + 18u)];
                    collided_u002e_sroa_u002e_0_[(0u + 18u)] = _e4465;
                    let _e4474 = next[(0u + 19u)];
                    collided_u002e_sroa_u002e_0_[(0u + 19u)] = _e4474;
                    let _e4483 = next[(0u + 20u)];
                    collided_u002e_sroa_u002e_0_[(0u + 20u)] = _e4483;
                    let _e4492 = next[(0u + 21u)];
                    collided_u002e_sroa_u002e_0_[(0u + 21u)] = _e4492;
                    let _e4501 = next[(0u + 22u)];
                    collided_u002e_sroa_u002e_0_[(0u + 22u)] = _e4501;
                    let _e4510 = next[(0u + 23u)];
                    collided_u002e_sroa_u002e_0_[(0u + 23u)] = _e4510;
                    let _e4519 = next[(0u + 24u)];
                    collided_u002e_sroa_u002e_0_[(0u + 24u)] = _e4519;
                    let _e4528 = next[(0u + 25u)];
                    collided_u002e_sroa_u002e_0_[(0u + 25u)] = _e4528;
                    let _e4537 = next[(0u + 26u)];
                    collided_u002e_sroa_u002e_0_[(0u + 26u)] = _e4537;
                    let _e4546 = next[(0u + 27u)];
                    collided_u002e_sroa_u002e_0_[(0u + 27u)] = _e4546;
                    let _e4555 = next[(0u + 28u)];
                    collided_u002e_sroa_u002e_0_[(0u + 28u)] = _e4555;
                    let _e4564 = next[(0u + 29u)];
                    collided_u002e_sroa_u002e_0_[(0u + 29u)] = _e4564;
                    let _e4573 = next[(0u + 30u)];
                    collided_u002e_sroa_u002e_0_[(0u + 30u)] = _e4573;
                    let _e4582 = next[(0u + 31u)];
                    collided_u002e_sroa_u002e_0_[(0u + 31u)] = _e4582;
                    collided_u002e_sroa_u002e_11_u002e_1_ = _e4079;
                    collided_u002e_sroa_u002e_15_u002e_1_ = _e4080;
                    collided_u002e_sroa_u002e_16_u002e_1_ = _e4081;
                    collided_u002e_sroa_u002e_20_u002e_1_ = bitcast<f32>(_e4142);
                    collided_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e4129);
                    collided_u002e_sroa_u002e_27_u002e_1_ = bitcast<f32>(_e4148);
                    collided_u002e_sroa_u002e_30_u002e_1_ = bitcast<f32>(_e4154);
                    collided_u002e_sroa_u002e_33_u002e_1_ = bitcast<f32>(_e4160);
                    collided_u002e_sroa_u002e_36_u002e_1_ = bitcast<f32>(_e4166);
                    collided_u002e_sroa_u002e_39_u002e_1_ = bitcast<f32>(_e4172);
                    collided_u002e_sroa_u002e_42_u002e_1_ = bitcast<f32>(_e4178);
                    collided_u002e_sroa_u002e_45_u002e_1_ = bitcast<f32>(_e4184);
                    collided_u002e_sroa_u002e_48_u002e_1_ = bitcast<f32>(_e4190);
                    collided_u002e_sroa_u002e_51_u002e_1_ = bitcast<f32>(_e4196);
                    collided_u002e_sroa_u002e_54_u002e_1_ = bitcast<f32>(_e4202);
                    unnamed = bitcast<f32>(_e4208);
                    collided_u002e_sroa_u002e_60_u002e_1_ = -(dot(vec3<f32>((_e4079 - _e2804), (_e4080 - _e2808), (_e4081 - _e2812)), vec3<f32>(_e2816, _e2820, _e2824)));
                    collided_u002e_sroa_u002e_63_u002e_1_ = bitcast<f32>(_e4214);
                    collided_u002e_sroa_u002e_66_u002e_1_ = bitcast<f32>(_e4220);
                    collided_u002e_sroa_u002e_69_u002e_1_ = bitcast<f32>(_e4226);
                    collided_u002e_sroa_u002e_72_u002e_1_ = bitcast<f32>(_e4232);
                    collided_u002e_sroa_u002e_75_u002e_1_ = _e4292;
                    collided_u002e_sroa_u002e_78_u002e_1_ = _e4297;
                    collided_u002e_sroa_u002e_81_u002e_1_ = _e4302;
                    collided_u002e_sroa_u002e_17_u002e_sroa_u002e_0_u002e_1_ = ((_e4114 * (_e4087 - (_e4059 * _e4102))) - (_e4059 * _e4118));
                    collided_u002e_sroa_u002e_17_u002e_sroa_u002e_8_u002e_1_ = ((_e4114 * (_e4093 - (_e4060 * _e4102))) - (_e4060 * _e4118));
                    collided_u002e_sroa_u002e_17_u002e_sroa_u002e_9_u002e_1_ = ((_e4114 * (_e4099 - (_e4061 * _e4102))) - (_e4061 * _e4118));
                }
            } else {
                let _e4616 = next[0u];
                collided_u002e_sroa_u002e_0_[0u] = _e4616;
                let _e4623 = next[(0u + 1u)];
                collided_u002e_sroa_u002e_0_[(0u + 1u)] = _e4623;
                let _e4632 = next[(0u + 2u)];
                collided_u002e_sroa_u002e_0_[(0u + 2u)] = _e4632;
                let _e4641 = next[(0u + 3u)];
                collided_u002e_sroa_u002e_0_[(0u + 3u)] = _e4641;
                let _e4650 = next[(0u + 4u)];
                collided_u002e_sroa_u002e_0_[(0u + 4u)] = _e4650;
                let _e4659 = next[(0u + 5u)];
                collided_u002e_sroa_u002e_0_[(0u + 5u)] = _e4659;
                let _e4668 = next[(0u + 6u)];
                collided_u002e_sroa_u002e_0_[(0u + 6u)] = _e4668;
                let _e4677 = next[(0u + 7u)];
                collided_u002e_sroa_u002e_0_[(0u + 7u)] = _e4677;
                let _e4686 = next[(0u + 8u)];
                collided_u002e_sroa_u002e_0_[(0u + 8u)] = _e4686;
                let _e4695 = next[(0u + 9u)];
                collided_u002e_sroa_u002e_0_[(0u + 9u)] = _e4695;
                let _e4704 = next[(0u + 10u)];
                collided_u002e_sroa_u002e_0_[(0u + 10u)] = _e4704;
                let _e4713 = next[(0u + 11u)];
                collided_u002e_sroa_u002e_0_[(0u + 11u)] = _e4713;
                let _e4722 = next[(0u + 12u)];
                collided_u002e_sroa_u002e_0_[(0u + 12u)] = _e4722;
                let _e4731 = next[(0u + 13u)];
                collided_u002e_sroa_u002e_0_[(0u + 13u)] = _e4731;
                let _e4740 = next[(0u + 14u)];
                collided_u002e_sroa_u002e_0_[(0u + 14u)] = _e4740;
                let _e4749 = next[(0u + 15u)];
                collided_u002e_sroa_u002e_0_[(0u + 15u)] = _e4749;
                let _e4758 = next[(0u + 16u)];
                collided_u002e_sroa_u002e_0_[(0u + 16u)] = _e4758;
                let _e4767 = next[(0u + 17u)];
                collided_u002e_sroa_u002e_0_[(0u + 17u)] = _e4767;
                let _e4776 = next[(0u + 18u)];
                collided_u002e_sroa_u002e_0_[(0u + 18u)] = _e4776;
                let _e4785 = next[(0u + 19u)];
                collided_u002e_sroa_u002e_0_[(0u + 19u)] = _e4785;
                let _e4794 = next[(0u + 20u)];
                collided_u002e_sroa_u002e_0_[(0u + 20u)] = _e4794;
                let _e4803 = next[(0u + 21u)];
                collided_u002e_sroa_u002e_0_[(0u + 21u)] = _e4803;
                let _e4812 = next[(0u + 22u)];
                collided_u002e_sroa_u002e_0_[(0u + 22u)] = _e4812;
                let _e4821 = next[(0u + 23u)];
                collided_u002e_sroa_u002e_0_[(0u + 23u)] = _e4821;
                let _e4830 = next[(0u + 24u)];
                collided_u002e_sroa_u002e_0_[(0u + 24u)] = _e4830;
                let _e4839 = next[(0u + 25u)];
                collided_u002e_sroa_u002e_0_[(0u + 25u)] = _e4839;
                let _e4848 = next[(0u + 26u)];
                collided_u002e_sroa_u002e_0_[(0u + 26u)] = _e4848;
                let _e4857 = next[(0u + 27u)];
                collided_u002e_sroa_u002e_0_[(0u + 27u)] = _e4857;
                let _e4866 = next[(0u + 28u)];
                collided_u002e_sroa_u002e_0_[(0u + 28u)] = _e4866;
                let _e4875 = next[(0u + 29u)];
                collided_u002e_sroa_u002e_0_[(0u + 29u)] = _e4875;
                let _e4884 = next[(0u + 30u)];
                collided_u002e_sroa_u002e_0_[(0u + 30u)] = _e4884;
                let _e4893 = next[(0u + 31u)];
                collided_u002e_sroa_u002e_0_[(0u + 31u)] = _e4893;
                let _e4902 = next[(0u + 32u)];
                collided_u002e_sroa_u002e_0_[(0u + 32u)] = _e4902;
                let _e4911 = next[(0u + 33u)];
                collided_u002e_sroa_u002e_0_[(0u + 33u)] = _e4911;
                let _e4920 = next[(0u + 34u)];
                collided_u002e_sroa_u002e_0_[(0u + 34u)] = _e4920;
                let _e4929 = next[(0u + 35u)];
                collided_u002e_sroa_u002e_0_[(0u + 35u)] = _e4929;
                let _e4938 = next[(0u + 36u)];
                collided_u002e_sroa_u002e_0_[(0u + 36u)] = _e4938;
                let _e4947 = next[(0u + 37u)];
                collided_u002e_sroa_u002e_0_[(0u + 37u)] = _e4947;
                let _e4954 = next[_e2508];
                let _e4960 = next[(0u + 39u)];
                let _e4966 = next[(0u + 40u)];
                let _e4972 = next[(0u + 41u)];
                let _e4978 = next[(0u + 42u)];
                let _e4984 = next[(0u + 43u)];
                let _e4990 = next[(0u + 44u)];
                let _e4996 = next[(0u + 45u)];
                let _e5002 = next[(0u + 46u)];
                let _e5008 = next[(0u + 47u)];
                let _e5014 = next[(0u + 48u)];
                let _e5020 = next[(0u + 49u)];
                let _e5026 = next[(0u + 50u)];
                let _e5032 = next[(0u + 51u)];
                let _e5038 = next[(0u + 52u)];
                let _e5044 = next[(0u + 53u)];
                let _e5050 = next[(0u + 54u)];
                let _e5056 = next[(0u + 55u)];
                let _e5062 = next[(0u + 56u)];
                let _e5068 = next[(0u + 57u)];
                let _e5074 = next[(0u + 58u)];
                let _e5080 = next[(0u + 59u)];
                let _e5086 = next[(0u + 60u)];
                let _e5092 = next[(0u + 61u)];
                let _e5098 = next[(0u + 62u)];
                let _e5103 = next[(0u + 63u)];
                let _e5108 = next[(0u + 64u)];
                collided_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e4954);
                collided_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e4960);
                collided_u002e_sroa_u002e_16_u002e_1_ = bitcast<f32>(_e4966);
                collided_u002e_sroa_u002e_20_u002e_1_ = bitcast<f32>(_e4990);
                collided_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e4996);
                collided_u002e_sroa_u002e_27_u002e_1_ = bitcast<f32>(_e5002);
                collided_u002e_sroa_u002e_30_u002e_1_ = bitcast<f32>(_e5008);
                collided_u002e_sroa_u002e_33_u002e_1_ = bitcast<f32>(_e5014);
                collided_u002e_sroa_u002e_36_u002e_1_ = bitcast<f32>(_e5020);
                collided_u002e_sroa_u002e_39_u002e_1_ = bitcast<f32>(_e5026);
                collided_u002e_sroa_u002e_42_u002e_1_ = bitcast<f32>(_e5032);
                collided_u002e_sroa_u002e_45_u002e_1_ = bitcast<f32>(_e5038);
                collided_u002e_sroa_u002e_48_u002e_1_ = bitcast<f32>(_e5044);
                collided_u002e_sroa_u002e_51_u002e_1_ = bitcast<f32>(_e5050);
                collided_u002e_sroa_u002e_54_u002e_1_ = bitcast<f32>(_e5056);
                unnamed = bitcast<f32>(_e5062);
                collided_u002e_sroa_u002e_60_u002e_1_ = bitcast<f32>(_e5068);
                collided_u002e_sroa_u002e_63_u002e_1_ = bitcast<f32>(_e5074);
                collided_u002e_sroa_u002e_66_u002e_1_ = bitcast<f32>(_e5080);
                collided_u002e_sroa_u002e_69_u002e_1_ = bitcast<f32>(_e5086);
                collided_u002e_sroa_u002e_72_u002e_1_ = bitcast<f32>(_e5092);
                collided_u002e_sroa_u002e_75_u002e_1_ = _e5098;
                collided_u002e_sroa_u002e_78_u002e_1_ = _e5103;
                collided_u002e_sroa_u002e_81_u002e_1_ = _e5108;
                collided_u002e_sroa_u002e_17_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e4972);
                collided_u002e_sroa_u002e_17_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e4978);
                collided_u002e_sroa_u002e_17_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e4984);
            }
        } else {
            let _e5138 = next[0u];
            collided_u002e_sroa_u002e_0_[0u] = _e5138;
            let _e5145 = next[(0u + 1u)];
            collided_u002e_sroa_u002e_0_[(0u + 1u)] = _e5145;
            let _e5154 = next[(0u + 2u)];
            collided_u002e_sroa_u002e_0_[(0u + 2u)] = _e5154;
            let _e5163 = next[(0u + 3u)];
            collided_u002e_sroa_u002e_0_[(0u + 3u)] = _e5163;
            let _e5172 = next[(0u + 4u)];
            collided_u002e_sroa_u002e_0_[(0u + 4u)] = _e5172;
            let _e5181 = next[(0u + 5u)];
            collided_u002e_sroa_u002e_0_[(0u + 5u)] = _e5181;
            let _e5190 = next[(0u + 6u)];
            collided_u002e_sroa_u002e_0_[(0u + 6u)] = _e5190;
            let _e5199 = next[(0u + 7u)];
            collided_u002e_sroa_u002e_0_[(0u + 7u)] = _e5199;
            let _e5208 = next[(0u + 8u)];
            collided_u002e_sroa_u002e_0_[(0u + 8u)] = _e5208;
            let _e5217 = next[(0u + 9u)];
            collided_u002e_sroa_u002e_0_[(0u + 9u)] = _e5217;
            let _e5226 = next[(0u + 10u)];
            collided_u002e_sroa_u002e_0_[(0u + 10u)] = _e5226;
            let _e5235 = next[(0u + 11u)];
            collided_u002e_sroa_u002e_0_[(0u + 11u)] = _e5235;
            let _e5244 = next[(0u + 12u)];
            collided_u002e_sroa_u002e_0_[(0u + 12u)] = _e5244;
            let _e5253 = next[(0u + 13u)];
            collided_u002e_sroa_u002e_0_[(0u + 13u)] = _e5253;
            let _e5262 = next[(0u + 14u)];
            collided_u002e_sroa_u002e_0_[(0u + 14u)] = _e5262;
            let _e5271 = next[(0u + 15u)];
            collided_u002e_sroa_u002e_0_[(0u + 15u)] = _e5271;
            let _e5280 = next[(0u + 16u)];
            collided_u002e_sroa_u002e_0_[(0u + 16u)] = _e5280;
            let _e5289 = next[(0u + 17u)];
            collided_u002e_sroa_u002e_0_[(0u + 17u)] = _e5289;
            let _e5298 = next[(0u + 18u)];
            collided_u002e_sroa_u002e_0_[(0u + 18u)] = _e5298;
            let _e5307 = next[(0u + 19u)];
            collided_u002e_sroa_u002e_0_[(0u + 19u)] = _e5307;
            let _e5316 = next[(0u + 20u)];
            collided_u002e_sroa_u002e_0_[(0u + 20u)] = _e5316;
            let _e5325 = next[(0u + 21u)];
            collided_u002e_sroa_u002e_0_[(0u + 21u)] = _e5325;
            let _e5334 = next[(0u + 22u)];
            collided_u002e_sroa_u002e_0_[(0u + 22u)] = _e5334;
            let _e5343 = next[(0u + 23u)];
            collided_u002e_sroa_u002e_0_[(0u + 23u)] = _e5343;
            let _e5352 = next[(0u + 24u)];
            collided_u002e_sroa_u002e_0_[(0u + 24u)] = _e5352;
            let _e5361 = next[(0u + 25u)];
            collided_u002e_sroa_u002e_0_[(0u + 25u)] = _e5361;
            let _e5370 = next[(0u + 26u)];
            collided_u002e_sroa_u002e_0_[(0u + 26u)] = _e5370;
            let _e5379 = next[(0u + 27u)];
            collided_u002e_sroa_u002e_0_[(0u + 27u)] = _e5379;
            let _e5388 = next[(0u + 28u)];
            collided_u002e_sroa_u002e_0_[(0u + 28u)] = _e5388;
            let _e5397 = next[(0u + 29u)];
            collided_u002e_sroa_u002e_0_[(0u + 29u)] = _e5397;
            let _e5406 = next[(0u + 30u)];
            collided_u002e_sroa_u002e_0_[(0u + 30u)] = _e5406;
            let _e5415 = next[(0u + 31u)];
            collided_u002e_sroa_u002e_0_[(0u + 31u)] = _e5415;
            let _e5424 = next[(0u + 32u)];
            collided_u002e_sroa_u002e_0_[(0u + 32u)] = _e5424;
            let _e5433 = next[(0u + 33u)];
            collided_u002e_sroa_u002e_0_[(0u + 33u)] = _e5433;
            let _e5442 = next[(0u + 34u)];
            collided_u002e_sroa_u002e_0_[(0u + 34u)] = _e5442;
            let _e5451 = next[(0u + 35u)];
            collided_u002e_sroa_u002e_0_[(0u + 35u)] = _e5451;
            let _e5460 = next[(0u + 36u)];
            collided_u002e_sroa_u002e_0_[(0u + 36u)] = _e5460;
            let _e5469 = next[(0u + 37u)];
            collided_u002e_sroa_u002e_0_[(0u + 37u)] = _e5469;
            let _e5476 = next[_e2508];
            let _e5482 = next[(0u + 39u)];
            let _e5488 = next[(0u + 40u)];
            let _e5494 = next[(0u + 41u)];
            let _e5500 = next[(0u + 42u)];
            let _e5506 = next[(0u + 43u)];
            let _e5512 = next[(0u + 44u)];
            let _e5518 = next[(0u + 45u)];
            let _e5524 = next[(0u + 46u)];
            let _e5530 = next[(0u + 47u)];
            let _e5536 = next[(0u + 48u)];
            let _e5542 = next[(0u + 49u)];
            let _e5548 = next[(0u + 50u)];
            let _e5554 = next[(0u + 51u)];
            let _e5560 = next[(0u + 52u)];
            let _e5566 = next[(0u + 53u)];
            let _e5572 = next[(0u + 54u)];
            let _e5578 = next[(0u + 55u)];
            let _e5584 = next[(0u + 56u)];
            let _e5590 = next[(0u + 57u)];
            let _e5596 = next[(0u + 58u)];
            let _e5602 = next[(0u + 59u)];
            let _e5608 = next[(0u + 60u)];
            let _e5614 = next[(0u + 61u)];
            let _e5620 = next[(0u + 62u)];
            let _e5625 = next[(0u + 63u)];
            let _e5630 = next[(0u + 64u)];
            collided_u002e_sroa_u002e_11_u002e_1_ = bitcast<f32>(_e5476);
            collided_u002e_sroa_u002e_15_u002e_1_ = bitcast<f32>(_e5482);
            collided_u002e_sroa_u002e_16_u002e_1_ = bitcast<f32>(_e5488);
            collided_u002e_sroa_u002e_20_u002e_1_ = bitcast<f32>(_e5512);
            collided_u002e_sroa_u002e_24_u002e_1_ = bitcast<f32>(_e5518);
            collided_u002e_sroa_u002e_27_u002e_1_ = bitcast<f32>(_e5524);
            collided_u002e_sroa_u002e_30_u002e_1_ = bitcast<f32>(_e5530);
            collided_u002e_sroa_u002e_33_u002e_1_ = bitcast<f32>(_e5536);
            collided_u002e_sroa_u002e_36_u002e_1_ = bitcast<f32>(_e5542);
            collided_u002e_sroa_u002e_39_u002e_1_ = bitcast<f32>(_e5548);
            collided_u002e_sroa_u002e_42_u002e_1_ = bitcast<f32>(_e5554);
            collided_u002e_sroa_u002e_45_u002e_1_ = bitcast<f32>(_e5560);
            collided_u002e_sroa_u002e_48_u002e_1_ = bitcast<f32>(_e5566);
            collided_u002e_sroa_u002e_51_u002e_1_ = bitcast<f32>(_e5572);
            collided_u002e_sroa_u002e_54_u002e_1_ = bitcast<f32>(_e5578);
            unnamed = bitcast<f32>(_e5584);
            collided_u002e_sroa_u002e_60_u002e_1_ = bitcast<f32>(_e5590);
            collided_u002e_sroa_u002e_63_u002e_1_ = bitcast<f32>(_e5596);
            collided_u002e_sroa_u002e_66_u002e_1_ = bitcast<f32>(_e5602);
            collided_u002e_sroa_u002e_69_u002e_1_ = bitcast<f32>(_e5608);
            collided_u002e_sroa_u002e_72_u002e_1_ = bitcast<f32>(_e5614);
            collided_u002e_sroa_u002e_75_u002e_1_ = _e5620;
            collided_u002e_sroa_u002e_78_u002e_1_ = _e5625;
            collided_u002e_sroa_u002e_81_u002e_1_ = _e5630;
            collided_u002e_sroa_u002e_17_u002e_sroa_u002e_0_u002e_1_ = bitcast<f32>(_e5494);
            collided_u002e_sroa_u002e_17_u002e_sroa_u002e_8_u002e_1_ = bitcast<f32>(_e5500);
            collided_u002e_sroa_u002e_17_u002e_sroa_u002e_9_u002e_1_ = bitcast<f32>(_e5506);
        }
    }
    let _e5659 = collided_u002e_sroa_u002e_11_u002e_1_;
    let _e5661 = collided_u002e_sroa_u002e_15_u002e_1_;
    let _e5663 = collided_u002e_sroa_u002e_16_u002e_1_;
    let _e5665 = collided_u002e_sroa_u002e_20_u002e_1_;
    let _e5667 = collided_u002e_sroa_u002e_24_u002e_1_;
    let _e5669 = collided_u002e_sroa_u002e_27_u002e_1_;
    let _e5671 = collided_u002e_sroa_u002e_30_u002e_1_;
    let _e5673 = collided_u002e_sroa_u002e_33_u002e_1_;
    let _e5675 = collided_u002e_sroa_u002e_36_u002e_1_;
    let _e5677 = collided_u002e_sroa_u002e_39_u002e_1_;
    let _e5679 = collided_u002e_sroa_u002e_42_u002e_1_;
    let _e5681 = collided_u002e_sroa_u002e_45_u002e_1_;
    let _e5683 = collided_u002e_sroa_u002e_48_u002e_1_;
    let _e5685 = collided_u002e_sroa_u002e_51_u002e_1_;
    let _e5687 = collided_u002e_sroa_u002e_54_u002e_1_;
    let _e5689 = unnamed;
    let _e5691 = collided_u002e_sroa_u002e_60_u002e_1_;
    let _e5693 = collided_u002e_sroa_u002e_63_u002e_1_;
    let _e5695 = collided_u002e_sroa_u002e_66_u002e_1_;
    let _e5697 = collided_u002e_sroa_u002e_69_u002e_1_;
    let _e5699 = collided_u002e_sroa_u002e_72_u002e_1_;
    let _e5701 = collided_u002e_sroa_u002e_75_u002e_1_;
    let _e5703 = collided_u002e_sroa_u002e_78_u002e_1_;
    let _e5705 = collided_u002e_sroa_u002e_81_u002e_1_;
    let _e5707 = collided_u002e_sroa_u002e_17_u002e_sroa_u002e_0_u002e_1_;
    let _e5709 = collided_u002e_sroa_u002e_17_u002e_sroa_u002e_8_u002e_1_;
    let _e5711 = collided_u002e_sroa_u002e_17_u002e_sroa_u002e_9_u002e_1_;
    let _e5714 = collided_u002e_sroa_u002e_0_[0u];
    trail[0u] = _e5714;
    let _e5721 = collided_u002e_sroa_u002e_0_[(0u + 1u)];
    trail[(0u + 1u)] = _e5721;
    let _e5730 = collided_u002e_sroa_u002e_0_[(0u + 2u)];
    trail[(0u + 2u)] = _e5730;
    let _e5739 = collided_u002e_sroa_u002e_0_[(0u + 3u)];
    trail[(0u + 3u)] = _e5739;
    let _e5748 = collided_u002e_sroa_u002e_0_[(0u + 4u)];
    trail[(0u + 4u)] = _e5748;
    let _e5757 = collided_u002e_sroa_u002e_0_[(0u + 5u)];
    trail[(0u + 5u)] = _e5757;
    let _e5766 = collided_u002e_sroa_u002e_0_[(0u + 6u)];
    trail[(0u + 6u)] = _e5766;
    let _e5775 = collided_u002e_sroa_u002e_0_[(0u + 7u)];
    trail[(0u + 7u)] = _e5775;
    let _e5784 = collided_u002e_sroa_u002e_0_[(0u + 8u)];
    trail[(0u + 8u)] = _e5784;
    let _e5793 = collided_u002e_sroa_u002e_0_[(0u + 9u)];
    trail[(0u + 9u)] = _e5793;
    let _e5802 = collided_u002e_sroa_u002e_0_[(0u + 10u)];
    trail[(0u + 10u)] = _e5802;
    let _e5811 = collided_u002e_sroa_u002e_0_[(0u + 11u)];
    trail[(0u + 11u)] = _e5811;
    let _e5820 = collided_u002e_sroa_u002e_0_[(0u + 12u)];
    trail[(0u + 12u)] = _e5820;
    let _e5829 = collided_u002e_sroa_u002e_0_[(0u + 13u)];
    trail[(0u + 13u)] = _e5829;
    let _e5838 = collided_u002e_sroa_u002e_0_[(0u + 14u)];
    trail[(0u + 14u)] = _e5838;
    let _e5847 = collided_u002e_sroa_u002e_0_[(0u + 15u)];
    trail[(0u + 15u)] = _e5847;
    let _e5856 = collided_u002e_sroa_u002e_0_[(0u + 16u)];
    trail[(0u + 16u)] = _e5856;
    let _e5865 = collided_u002e_sroa_u002e_0_[(0u + 17u)];
    trail[(0u + 17u)] = _e5865;
    let _e5874 = collided_u002e_sroa_u002e_0_[(0u + 18u)];
    trail[(0u + 18u)] = _e5874;
    let _e5883 = collided_u002e_sroa_u002e_0_[(0u + 19u)];
    trail[(0u + 19u)] = _e5883;
    let _e5892 = collided_u002e_sroa_u002e_0_[(0u + 20u)];
    trail[(0u + 20u)] = _e5892;
    let _e5901 = collided_u002e_sroa_u002e_0_[(0u + 21u)];
    trail[(0u + 21u)] = _e5901;
    let _e5910 = collided_u002e_sroa_u002e_0_[(0u + 22u)];
    trail[(0u + 22u)] = _e5910;
    let _e5919 = collided_u002e_sroa_u002e_0_[(0u + 23u)];
    trail[(0u + 23u)] = _e5919;
    let _e5928 = collided_u002e_sroa_u002e_0_[(0u + 24u)];
    trail[(0u + 24u)] = _e5928;
    let _e5937 = collided_u002e_sroa_u002e_0_[(0u + 25u)];
    trail[(0u + 25u)] = _e5937;
    let _e5946 = collided_u002e_sroa_u002e_0_[(0u + 26u)];
    trail[(0u + 26u)] = _e5946;
    let _e5955 = collided_u002e_sroa_u002e_0_[(0u + 27u)];
    trail[(0u + 27u)] = _e5955;
    let _e5964 = collided_u002e_sroa_u002e_0_[(0u + 28u)];
    trail[(0u + 28u)] = _e5964;
    let _e5973 = collided_u002e_sroa_u002e_0_[(0u + 29u)];
    trail[(0u + 29u)] = _e5973;
    let _e5982 = collided_u002e_sroa_u002e_0_[(0u + 30u)];
    trail[(0u + 30u)] = _e5982;
    let _e5991 = collided_u002e_sroa_u002e_0_[(0u + 31u)];
    trail[(0u + 31u)] = _e5991;
    if (_e5701 == 0u) {
        trail_head_u002e_sroa_u002e_0_u002e_0_ = _e5705;
        trail_count_u002e_sroa_u002e_0_u002e_0_ = _e5703;
    } else {
        let _e6001 = (_e5705 + 1u);
        let _e6005 = select(0u, _e6001, (_e6001 < 8u));
        let _e6010 = (0u + ((_e6005 << 4u) / 4u));
        trail[_e6010] = bitcast<u32>(_e5659);
        trail[(_e6010 + 1u)] = bitcast<u32>(_e5661);
        trail[(_e6010 + 2u)] = bitcast<u32>(_e5663);
        trail[(_e6010 + 3u)] = bitcast<u32>(_e5665);
        trail_head_u002e_sroa_u002e_0_u002e_0_ = _e6005;
        trail_count_u002e_sroa_u002e_0_u002e_0_ = (_e5703 + select(0u, 1u, (_e5703 < _e5701)));
    }
    let _e6037 = trail_head_u002e_sroa_u002e_0_u002e_0_;
    let _e6039 = trail_count_u002e_sroa_u002e_0_u002e_0_;
    collided1_[(0u + 38u)] = bitcast<u32>(_e5659);
    collided1_[(0u + 39u)] = bitcast<u32>(_e5661);
    collided1_[(0u + 40u)] = bitcast<u32>(_e5663);
    collided1_[(0u + 41u)] = bitcast<u32>(_e5707);
    collided1_[(0u + 42u)] = bitcast<u32>(_e5709);
    collided1_[(0u + 43u)] = bitcast<u32>(_e5711);
    let _e6071 = (0u + 32u);
    let _e6073 = (0u + 32u);
    let _e6076 = collided_u002e_sroa_u002e_0_[_e6073];
    collided1_[_e6071] = _e6076;
    let _e6083 = collided_u002e_sroa_u002e_0_[(_e6073 + 1u)];
    collided1_[(_e6071 + 1u)] = _e6083;
    let _e6092 = collided_u002e_sroa_u002e_0_[(_e6073 + 2u)];
    collided1_[(_e6071 + 2u)] = _e6092;
    let _e6101 = collided_u002e_sroa_u002e_0_[(_e6073 + 3u)];
    collided1_[(_e6071 + 3u)] = _e6101;
    let _e6110 = collided_u002e_sroa_u002e_0_[(_e6073 + 4u)];
    collided1_[(_e6071 + 4u)] = _e6110;
    let _e6119 = collided_u002e_sroa_u002e_0_[(_e6073 + 5u)];
    collided1_[(_e6071 + 5u)] = _e6119;
    collided1_[(0u + 44u)] = bitcast<u32>(_e5665);
    collided1_[(0u + 45u)] = bitcast<u32>(_e5667);
    collided1_[(0u + 46u)] = bitcast<u32>(_e5669);
    collided1_[(0u + 47u)] = bitcast<u32>(_e5671);
    collided1_[(0u + 48u)] = bitcast<u32>(_e5673);
    collided1_[(0u + 49u)] = bitcast<u32>(_e5675);
    collided1_[(0u + 50u)] = bitcast<u32>(_e5677);
    collided1_[(0u + 51u)] = bitcast<u32>(_e5679);
    collided1_[(0u + 52u)] = bitcast<u32>(_e5681);
    collided1_[(0u + 53u)] = bitcast<u32>(_e5683);
    collided1_[(0u + 54u)] = bitcast<u32>(_e5685);
    collided1_[(0u + 55u)] = bitcast<u32>(_e5687);
    collided1_[(0u + 56u)] = bitcast<u32>(_e5689);
    collided1_[(0u + 57u)] = bitcast<u32>(_e5691);
    collided1_[(0u + 58u)] = bitcast<u32>(_e5693);
    collided1_[(0u + 59u)] = bitcast<u32>(_e5695);
    collided1_[(0u + 60u)] = bitcast<u32>(_e5697);
    collided1_[(0u + 61u)] = bitcast<u32>(_e5699);
    collided1_[(0u + 62u)] = _e5701;
    collided1_[(0u + 63u)] = _e6039;
    collided1_[(0u + 64u)] = _e6037;
    let _e6228 = trail[0u];
    collided1_[0u] = _e6228;
    let _e6235 = trail[(0u + 1u)];
    collided1_[(0u + 1u)] = _e6235;
    let _e6244 = trail[(0u + 2u)];
    collided1_[(0u + 2u)] = _e6244;
    let _e6253 = trail[(0u + 3u)];
    collided1_[(0u + 3u)] = _e6253;
    let _e6262 = trail[(0u + 4u)];
    collided1_[(0u + 4u)] = _e6262;
    let _e6271 = trail[(0u + 5u)];
    collided1_[(0u + 5u)] = _e6271;
    let _e6280 = trail[(0u + 6u)];
    collided1_[(0u + 6u)] = _e6280;
    let _e6289 = trail[(0u + 7u)];
    collided1_[(0u + 7u)] = _e6289;
    let _e6298 = trail[(0u + 8u)];
    collided1_[(0u + 8u)] = _e6298;
    let _e6307 = trail[(0u + 9u)];
    collided1_[(0u + 9u)] = _e6307;
    let _e6316 = trail[(0u + 10u)];
    collided1_[(0u + 10u)] = _e6316;
    let _e6325 = trail[(0u + 11u)];
    collided1_[(0u + 11u)] = _e6325;
    let _e6334 = trail[(0u + 12u)];
    collided1_[(0u + 12u)] = _e6334;
    let _e6343 = trail[(0u + 13u)];
    collided1_[(0u + 13u)] = _e6343;
    let _e6352 = trail[(0u + 14u)];
    collided1_[(0u + 14u)] = _e6352;
    let _e6361 = trail[(0u + 15u)];
    collided1_[(0u + 15u)] = _e6361;
    let _e6370 = trail[(0u + 16u)];
    collided1_[(0u + 16u)] = _e6370;
    let _e6379 = trail[(0u + 17u)];
    collided1_[(0u + 17u)] = _e6379;
    let _e6388 = trail[(0u + 18u)];
    collided1_[(0u + 18u)] = _e6388;
    let _e6397 = trail[(0u + 19u)];
    collided1_[(0u + 19u)] = _e6397;
    let _e6406 = trail[(0u + 20u)];
    collided1_[(0u + 20u)] = _e6406;
    let _e6415 = trail[(0u + 21u)];
    collided1_[(0u + 21u)] = _e6415;
    let _e6424 = trail[(0u + 22u)];
    collided1_[(0u + 22u)] = _e6424;
    let _e6433 = trail[(0u + 23u)];
    collided1_[(0u + 23u)] = _e6433;
    let _e6442 = trail[(0u + 24u)];
    collided1_[(0u + 24u)] = _e6442;
    let _e6451 = trail[(0u + 25u)];
    collided1_[(0u + 25u)] = _e6451;
    let _e6460 = trail[(0u + 26u)];
    collided1_[(0u + 26u)] = _e6460;
    let _e6469 = trail[(0u + 27u)];
    collided1_[(0u + 27u)] = _e6469;
    let _e6478 = trail[(0u + 28u)];
    collided1_[(0u + 28u)] = _e6478;
    let _e6487 = trail[(0u + 29u)];
    collided1_[(0u + 29u)] = _e6487;
    let _e6496 = trail[(0u + 30u)];
    collided1_[(0u + 30u)] = _e6496;
    let _e6505 = trail[(0u + 31u)];
    collided1_[(0u + 31u)] = _e6505;
    if (_e5665 < _e5667) {
        let _e6518 = uniform_struct_0_0_.f1_.y;
        let _e6531 = atomicAdd((&atomic_storage_0_3_[u32(_e6518)]), 1u);
        if (_e6531 < _e179) {
            let _e6534 = (_e6531 * 65u);
            storage_0_2_[_e6534] = _e5659;
            storage_0_2_[(_e6534 + 1u)] = _e5661;
            storage_0_2_[(_e6534 + 2u)] = _e5663;
            storage_0_2_[(_e6534 + 3u)] = _e5707;
            storage_0_2_[(_e6534 + 4u)] = _e5709;
            storage_0_2_[(_e6534 + 5u)] = _e5711;
            storage_0_2_[(_e6534 + 6u)] = _e5665;
            storage_0_2_[(_e6534 + 7u)] = _e5667;
            storage_0_2_[(_e6534 + 8u)] = _e5669;
            storage_0_2_[(_e6534 + 9u)] = _e5671;
            storage_0_2_[(_e6534 + 10u)] = _e5673;
            storage_0_2_[(_e6534 + 11u)] = _e5675;
            storage_0_2_[(_e6534 + 12u)] = _e5677;
            storage_0_2_[(_e6534 + 13u)] = _e5679;
            storage_0_2_[(_e6534 + 14u)] = _e5681;
            storage_0_2_[(_e6534 + 15u)] = _e5683;
            storage_0_2_[(_e6534 + 16u)] = _e5685;
            storage_0_2_[(_e6534 + 17u)] = _e5687;
            storage_0_2_[(_e6534 + 18u)] = _e5689;
            storage_0_2_[(_e6534 + 19u)] = _e5691;
            storage_0_2_[(_e6534 + 20u)] = _e5693;
            storage_0_2_[(_e6534 + 21u)] = _e5695;
            storage_0_2_[(_e6534 + 22u)] = _e5697;
            storage_0_2_[(_e6534 + 23u)] = _e5699;
            let _e6633 = collided1_[_e6071];
            storage_0_2_[(_e6534 + 24u)] = bitcast<f32>(_e6633);
            let _e6643 = collided1_[(0u + 33u)];
            storage_0_2_[(_e6534 + 25u)] = bitcast<f32>(_e6643);
            let _e6653 = collided1_[(0u + 34u)];
            storage_0_2_[(_e6534 + 26u)] = bitcast<f32>(_e6653);
            let _e6663 = collided1_[(0u + 35u)];
            storage_0_2_[(_e6534 + 27u)] = bitcast<f32>(_e6663);
            let _e6673 = collided1_[(0u + 36u)];
            storage_0_2_[(_e6534 + 28u)] = bitcast<f32>(_e6673);
            let _e6683 = collided1_[(0u + 37u)];
            storage_0_2_[(_e6534 + 29u)] = bitcast<f32>(_e6683);
            storage_0_2_[(_e6534 + 30u)] = f32(_e5701);
            storage_0_2_[(_e6534 + 31u)] = f32(_e6039);
            storage_0_2_[(_e6534 + 32u)] = f32(_e6037);
            word_u002e_sroa_u002e_0_u002e_0_1 = 0u;
            loop {
                let _e6707 = word_u002e_sroa_u002e_0_u002e_0_1;
                let _e6712 = collided1_[(0u + _e6707)];
                storage_0_2_[((_e6534 + 33u) + _e6707)] = bitcast<f32>(_e6712);
                let _e6717 = (_e6707 + 1u);
                if (_e6717 == 32u) {
                    break;
                } else {
                    word_u002e_sroa_u002e_0_u002e_0_1 = _e6717;
                    continue;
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
    let _e42 = (_e33 * 65u);
    let _e44 = ((_e33 ^ _e23) * 65u);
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
            if (_e76 == 65u) {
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
            if (_e98 == 65u) {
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
    var _82_: array<u32, 65>;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_16_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_16_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_16_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_direction_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_direction_u002e_sroa_u002e_5_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_direction_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_offset_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_offset_u002e_sroa_u002e_6_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_offset_u002e_sroa_u002e_9_u002e_0_: f32;
    var desc: array<u32, 42>;
    var word_u002e_sroa_u002e_0_u002e_0_3: u32;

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
    let _e215 = uniform_struct_0_0_.f30_.x;
    let _e231 = uniform_struct_0_0_.f19_.x;
    let _e235 = uniform_struct_0_0_.f19_.y;
    let _e239 = uniform_struct_0_0_.f19_.z;
    let _e243 = uniform_struct_0_0_.f19_.w;
    let _e247 = uniform_struct_0_0_.f20_.x;
    let _e251 = uniform_struct_0_0_.f20_.y;
    if (global_invocation_id_5.x < u32(_e11)) {
    } else {
        return;
    }
    let _e269 = uniform_struct_0_0_.f1_.y;
    let _e282 = atomicAdd((&atomic_storage_0_3_[u32(_e269)]), 0u);
    let _e285 = ((global_invocation_id_5.x + bitcast<u32>(_e23)) + _e282);
    let _e289 = uniform_struct_0_0_.f1_.x;
    if (_e285 < u32(_e289)) {
    } else {
        return;
    }
    let _e305 = (global_invocation_id_5.x + bitcast<u32>(_e15));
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
    desc[(0u + 35u)] = u32(_e215);
    desc[(0u + 36u)] = bitcast<u32>(_e231);
    desc[(0u + 37u)] = bitcast<u32>(_e235);
    desc[(0u + 38u)] = bitcast<u32>(_e239);
    desc[(0u + 39u)] = bitcast<u32>(_e243);
    desc[(0u + 40u)] = bitcast<u32>(_e247);
    desc[(0u + 41u)] = bitcast<u32>(_e251);
    let _e515 = (_e285 * 65u);
    let _e520 = desc[(0u + 8u)];
    let _e522 = (_e305 << 4u);
    let _e524 = (_e522 + 2654435769u);
    let _e529 = (((_e524 >> 16u) ^ _e524) * 2146121005u);
    let _e534 = (((_e529 >> 15u) ^ _e529) * 2221713035u);
    let _e538 = (((_e534 >> 16u) ^ _e534) ^ _e520);
    let _e543 = (((_e538 >> 16u) ^ _e538) * 2146121005u);
    let _e548 = (((_e543 >> 15u) ^ _e543) * 2221713035u);
    let _e556 = (f32(((_e548 >> 24u) ^ (_e548 >> 8u))) * 0.000000059604645f);
    let _e558 = (_e522 + 2654435770u);
    let _e563 = (((_e558 >> 16u) ^ _e558) * 2146121005u);
    let _e568 = (((_e563 >> 15u) ^ _e563) * 2221713035u);
    let _e572 = (((_e568 >> 16u) ^ _e568) ^ _e520);
    let _e577 = (((_e572 >> 16u) ^ _e572) * 2146121005u);
    let _e582 = (((_e577 >> 15u) ^ _e577) * 2221713035u);
    let _e590 = (f32(((_e582 >> 24u) ^ (_e582 >> 8u))) * 0.000000059604645f);
    let _e592 = (_e522 + 2654435771u);
    let _e597 = (((_e592 >> 16u) ^ _e592) * 2146121005u);
    let _e602 = (((_e597 >> 15u) ^ _e597) * 2221713035u);
    let _e606 = (((_e602 >> 16u) ^ _e602) ^ _e520);
    let _e611 = (((_e606 >> 16u) ^ _e606) * 2146121005u);
    let _e616 = (((_e611 >> 15u) ^ _e611) * 2221713035u);
    let _e624 = (f32(((_e616 >> 24u) ^ (_e616 >> 8u))) * 0.000000059604645f);
    let _e626 = (_e522 + 2654435772u);
    let _e631 = (((_e626 >> 16u) ^ _e626) * 2146121005u);
    let _e636 = (((_e631 >> 15u) ^ _e631) * 2221713035u);
    let _e640 = (((_e636 >> 16u) ^ _e636) ^ _e520);
    let _e645 = (((_e640 >> 16u) ^ _e640) * 2146121005u);
    let _e650 = (((_e645 >> 15u) ^ _e645) * 2221713035u);
    let _e658 = (f32(((_e650 >> 24u) ^ (_e650 >> 8u))) * 0.000000059604645f);
    let _e663 = desc[(0u + 12u)];
    let _e668 = desc[(0u + 13u)];
    let _e669 = bitcast<f32>(_e668);
    switch _e663 {
        case 1u: {
            let _e673 = ((_e556 * 2f) + -1f);
            let _e677 = ((_e590 * 2f) + -1f);
            let _e681 = ((_e624 * 2f) + -1f);
            if (((_e681 * _e681) + ((_e673 * _e673) + (_e677 * _e677))) > 0.000000000001f) {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_16_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e673, _e677, _e681)).x;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_16_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e673, _e677, _e681)).y;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_16_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e673, _e677, _e681)).z;
            } else {
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_16_u002e_sroa_u002e_0_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_16_u002e_sroa_u002e_5_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_16_u002e_sroa_u002e_7_u002e_0_ = 0f;
            }
            let _e708 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_16_u002e_sroa_u002e_0_u002e_0_;
            let _e710 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_16_u002e_sroa_u002e_5_u002e_0_;
            let _e712 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_16_u002e_sroa_u002e_7_u002e_0_;
            let _e713 = (_e669 * _e658);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = (_e713 * _e712);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = (_e713 * _e710);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e713 * _e708);
        }
        case 2u: {
            let _e724 = desc[(0u + 15u)];
            let _e730 = desc[(0u + 14u)];
            let _e733 = (_e522 + 2654435774u);
            let _e738 = (((_e733 >> 16u) ^ _e733) * 2146121005u);
            let _e743 = (((_e738 >> 15u) ^ _e738) * 2221713035u);
            let _e747 = (((_e743 >> 16u) ^ _e743) ^ _e520);
            let _e752 = (((_e747 >> 16u) ^ _e747) * 2146121005u);
            let _e757 = (((_e752 >> 15u) ^ _e752) * 2221713035u);
            let _e767 = (_e522 + 2654435773u);
            let _e772 = (((_e767 >> 16u) ^ _e767) * 2146121005u);
            let _e777 = (((_e772 >> 15u) ^ _e772) * 2221713035u);
            let _e781 = (((_e777 >> 16u) ^ _e777) ^ _e520);
            let _e786 = (((_e781 >> 16u) ^ _e781) * 2146121005u);
            let _e791 = (((_e786 >> 15u) ^ _e786) * 2221713035u);
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = ((((f32(((_e757 >> 24u) ^ (_e757 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e724));
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = ((((f32(((_e791 >> 24u) ^ (_e791 >> 8u))) * 0.000000059604645f) * 2f) + -1f) * bitcast<f32>(_e730));
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = (_e669 * ((_e658 * 2f) + -1f));
        }
        default: {
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_offset_u002e_sroa_u002e_9_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_offset_u002e_sroa_u002e_6_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_offset_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    }
    let _e825 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_offset_u002e_sroa_u002e_9_u002e_0_;
    let _e827 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_offset_u002e_sroa_u002e_6_u002e_0_;
    let _e829 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_offset_u002e_sroa_u002e_0_u002e_0_;
    let _e846 = desc[(0u + 19u)];
    let _e849 = (1f - bitcast<f32>(_e846));
    let _e854 = desc[(0u + 16u)];
    let _e860 = desc[(0u + 17u)];
    let _e866 = desc[(0u + 18u)];
    let _e871 = (bitcast<f32>(_e854) + (((_e556 * 2f) + -1f) * _e849));
    let _e872 = (bitcast<f32>(_e860) + (((_e590 * 2f) + -1f) * _e849));
    let _e873 = ((((_e624 * 2f) + -1f) * _e849) + bitcast<f32>(_e866));
    if ((((_e871 * _e871) + (_e872 * _e872)) + (_e873 * _e873)) > 0.000000000001f) {
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e871, _e872, _e873)).x;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e871, _e872, _e873)).y;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e871, _e872, _e873)).z;
    } else {
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_direction_u002e_sroa_u002e_0_u002e_0_ = 0f;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_direction_u002e_sroa_u002e_5_u002e_0_ = 0f;
        _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_direction_u002e_sroa_u002e_7_u002e_0_ = 0f;
    }
    let _e900 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_direction_u002e_sroa_u002e_0_u002e_0_;
    let _e902 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_direction_u002e_sroa_u002e_5_u002e_0_;
    let _e904 = _RNvCs_19ornis_gpu_particles14spawn_particle_u0023_90_u002e_direction_u002e_sroa_u002e_7_u002e_0_;
    let _e906 = (_e522 + 2654435778u);
    let _e911 = (((_e906 >> 16u) ^ _e906) * 2146121005u);
    let _e916 = (((_e911 >> 15u) ^ _e911) * 2221713035u);
    let _e920 = (((_e916 >> 16u) ^ _e916) ^ _e520);
    let _e925 = (((_e920 >> 16u) ^ _e920) * 2146121005u);
    let _e930 = (((_e925 >> 15u) ^ _e925) * 2221713035u);
    let _e940 = (_e522 + 2654435776u);
    let _e945 = (((_e940 >> 16u) ^ _e940) * 2146121005u);
    let _e950 = (((_e945 >> 15u) ^ _e945) * 2221713035u);
    let _e954 = (((_e950 >> 16u) ^ _e950) ^ _e520);
    let _e959 = (((_e954 >> 16u) ^ _e954) * 2146121005u);
    let _e964 = (((_e959 >> 15u) ^ _e959) * 2221713035u);
    let _e974 = (_e522 + 2654435775u);
    let _e979 = (((_e974 >> 16u) ^ _e974) * 2146121005u);
    let _e984 = (((_e979 >> 15u) ^ _e979) * 2221713035u);
    let _e988 = (((_e984 >> 16u) ^ _e984) ^ _e520);
    let _e993 = (((_e988 >> 16u) ^ _e988) * 2146121005u);
    let _e998 = (((_e993 >> 15u) ^ _e993) * 2221713035u);
    let _e1011 = desc[(0u + 20u)];
    let _e1017 = desc[(0u + 21u)];
    let _e1019 = mix(bitcast<f32>(_e1011), bitcast<f32>(_e1017), (f32(((_e998 >> 24u) ^ (_e998 >> 8u))) * 0.000000059604645f));
    let _e1024 = desc[(0u + 22u)];
    let _e1030 = desc[(0u + 23u)];
    let _e1037 = desc[(0u + 29u)];
    let _e1038 = bitcast<f32>(_e1037);
    let _e1043 = desc[(0u + 9u)];
    let _e1049 = desc[(0u + 10u)];
    let _e1055 = desc[(0u + 11u)];
    let _e1057 = (_e829 + bitcast<f32>(_e1043));
    let _e1058 = (_e827 + bitcast<f32>(_e1049));
    let _e1059 = (_e825 + bitcast<f32>(_e1055));
    let _e1064 = desc[(0u + 24u)];
    let _e1070 = desc[(0u + 25u)];
    let _e1074 = desc[0u];
    let _e1080 = desc[(0u + 1u)];
    let _e1086 = desc[(0u + 2u)];
    let _e1092 = desc[(0u + 3u)];
    let _e1098 = desc[(0u + 4u)];
    let _e1104 = desc[(0u + 5u)];
    let _e1110 = desc[(0u + 6u)];
    let _e1116 = desc[(0u + 7u)];
    let _e1122 = desc[(0u + 36u)];
    let _e1128 = desc[(0u + 37u)];
    let _e1134 = desc[(0u + 38u)];
    let _e1140 = desc[(0u + 39u)];
    let _e1146 = desc[(0u + 40u)];
    let _e1152 = desc[(0u + 41u)];
    let _e1164 = desc[(0u + 26u)];
    let _e1170 = desc[(0u + 27u)];
    let _e1176 = desc[(0u + 28u)];
    let _e1183 = desc[(0u + 35u)];
    let _e1188 = desc[(0u + 34u)];
    let _e1194 = desc[(0u + 33u)];
    let _e1200 = desc[(0u + 32u)];
    let _e1206 = desc[(0u + 31u)];
    let _e1212 = desc[(0u + 30u)];
    let _e1226 = (_e522 + 2654435777u);
    let _e1231 = (((_e1226 >> 16u) ^ _e1226) * 2146121005u);
    let _e1236 = (((_e1231 >> 15u) ^ _e1231) * 2221713035u);
    let _e1240 = (((_e1236 >> 16u) ^ _e1236) ^ _e520);
    let _e1245 = (((_e1240 >> 16u) ^ _e1240) * 2146121005u);
    let _e1250 = (((_e1245 >> 15u) ^ _e1245) * 2221713035u);
    _82_[(0u + 38u)] = bitcast<u32>(_e1057);
    _82_[(0u + 39u)] = bitcast<u32>(_e1058);
    _82_[(0u + 40u)] = bitcast<u32>(_e1059);
    _82_[(0u + 41u)] = bitcast<u32>((_e900 * _e1019));
    _82_[(0u + 42u)] = bitcast<u32>((_e902 * _e1019));
    _82_[(0u + 43u)] = bitcast<u32>((_e904 * _e1019));
    _82_[(0u + 44u)] = bitcast<u32>(0f);
    _82_[(0u + 45u)] = bitcast<u32>(mix(bitcast<f32>(_e1024), bitcast<f32>(_e1030), (f32(((_e964 >> 24u) ^ (_e964 >> 8u))) * 0.000000059604645f)));
    _82_[(0u + 46u)] = bitcast<u32>(bitcast<f32>(_e1064));
    _82_[(0u + 47u)] = bitcast<u32>(bitcast<f32>(_e1070));
    _82_[(0u + 48u)] = bitcast<u32>(bitcast<f32>(_e1074));
    _82_[(0u + 49u)] = bitcast<u32>(bitcast<f32>(_e1080));
    _82_[(0u + 50u)] = bitcast<u32>(bitcast<f32>(_e1086));
    _82_[(0u + 51u)] = bitcast<u32>(bitcast<f32>(_e1092));
    _82_[(0u + 52u)] = bitcast<u32>(bitcast<f32>(_e1098));
    _82_[(0u + 53u)] = bitcast<u32>(bitcast<f32>(_e1104));
    _82_[(0u + 54u)] = bitcast<u32>(bitcast<f32>(_e1110));
    _82_[(0u + 55u)] = bitcast<u32>(bitcast<f32>(_e1116));
    _82_[(0u + 56u)] = _e305;
    _82_[(0u + 57u)] = bitcast<u32>(-(dot(vec3<f32>((_e1057 - bitcast<f32>(_e1122)), (_e1058 - bitcast<f32>(_e1128)), (_e1059 - bitcast<f32>(_e1134))), vec3<f32>(bitcast<f32>(_e1140), bitcast<f32>(_e1146), bitcast<f32>(_e1152)))));
    _82_[(0u + 58u)] = bitcast<u32>(bitcast<f32>(_e1164));
    _82_[(0u + 59u)] = bitcast<u32>(bitcast<f32>(_e1170));
    _82_[(0u + 60u)] = bitcast<u32>(select(0f, ((f32(((_e1250 >> 24u) ^ (_e1250 >> 8u))) * 0.000000059604645f) * 6.2831855f), (_e1038 > 0f)));
    _82_[(0u + 61u)] = bitcast<u32>(mix(bitcast<f32>(_e1176), _e1038, (f32(((_e930 >> 24u) ^ (_e930 >> 8u))) * 0.000000059604645f)));
    _82_[(0u + 32u)] = bitcast<u32>(0f);
    _82_[(0u + 33u)] = bitcast<u32>(bitcast<f32>(_e1212));
    _82_[(0u + 34u)] = bitcast<u32>(bitcast<f32>(_e1206));
    _82_[(0u + 35u)] = bitcast<u32>(bitcast<f32>(_e1200));
    _82_[(0u + 36u)] = bitcast<u32>(bitcast<f32>(_e1194));
    _82_[(0u + 37u)] = bitcast<u32>(bitcast<f32>(_e1188));
    _82_[(0u + 62u)] = _e1183;
    _82_[(0u + 63u)] = select(0u, 1u, (_e1183 != 0u));
    _82_[(0u + 64u)] = 0u;
    _82_[0u] = bitcast<u32>(_e1057);
    _82_[(0u + 1u)] = bitcast<u32>(_e1058);
    _82_[(0u + 2u)] = bitcast<u32>(_e1059);
    let _e1441 = (0u + 3u);
    _82_[_e1441] = 0u;
    _82_[(_e1441 + 1u)] = 0u;
    _82_[(_e1441 + 2u)] = 0u;
    _82_[(_e1441 + 3u)] = 0u;
    _82_[(_e1441 + 4u)] = 0u;
    _82_[(_e1441 + 5u)] = 0u;
    _82_[(_e1441 + 6u)] = 0u;
    _82_[(_e1441 + 7u)] = 0u;
    _82_[(_e1441 + 8u)] = 0u;
    _82_[(_e1441 + 9u)] = 0u;
    _82_[(_e1441 + 10u)] = 0u;
    _82_[(_e1441 + 11u)] = 0u;
    _82_[(_e1441 + 12u)] = 0u;
    _82_[(_e1441 + 13u)] = 0u;
    _82_[(_e1441 + 14u)] = 0u;
    _82_[(_e1441 + 15u)] = 0u;
    _82_[(_e1441 + 16u)] = 0u;
    _82_[(_e1441 + 17u)] = 0u;
    _82_[(_e1441 + 18u)] = 0u;
    _82_[(_e1441 + 19u)] = 0u;
    _82_[(_e1441 + 20u)] = 0u;
    _82_[(_e1441 + 21u)] = 0u;
    _82_[(_e1441 + 22u)] = 0u;
    _82_[(_e1441 + 23u)] = 0u;
    _82_[(_e1441 + 24u)] = 0u;
    _82_[(_e1441 + 25u)] = 0u;
    _82_[(_e1441 + 26u)] = 0u;
    _82_[(_e1441 + 27u)] = 0u;
    _82_[(_e1441 + 28u)] = 0u;
    let _e1561 = _82_[(0u + 38u)];
    storage_0_2_[_e515] = bitcast<f32>(_e1561);
    let _e1571 = _82_[(0u + 39u)];
    storage_0_2_[(_e515 + 1u)] = bitcast<f32>(_e1571);
    let _e1581 = _82_[(0u + 40u)];
    storage_0_2_[(_e515 + 2u)] = bitcast<f32>(_e1581);
    let _e1591 = _82_[(0u + 41u)];
    storage_0_2_[(_e515 + 3u)] = bitcast<f32>(_e1591);
    let _e1601 = _82_[(0u + 42u)];
    storage_0_2_[(_e515 + 4u)] = bitcast<f32>(_e1601);
    let _e1611 = _82_[(0u + 43u)];
    storage_0_2_[(_e515 + 5u)] = bitcast<f32>(_e1611);
    let _e1621 = _82_[(0u + 44u)];
    storage_0_2_[(_e515 + 6u)] = bitcast<f32>(_e1621);
    let _e1631 = _82_[(0u + 45u)];
    storage_0_2_[(_e515 + 7u)] = bitcast<f32>(_e1631);
    let _e1641 = _82_[(0u + 46u)];
    storage_0_2_[(_e515 + 8u)] = bitcast<f32>(_e1641);
    let _e1651 = _82_[(0u + 47u)];
    storage_0_2_[(_e515 + 9u)] = bitcast<f32>(_e1651);
    let _e1661 = _82_[(0u + 48u)];
    storage_0_2_[(_e515 + 10u)] = bitcast<f32>(_e1661);
    let _e1671 = _82_[(0u + 49u)];
    storage_0_2_[(_e515 + 11u)] = bitcast<f32>(_e1671);
    let _e1681 = _82_[(0u + 50u)];
    storage_0_2_[(_e515 + 12u)] = bitcast<f32>(_e1681);
    let _e1691 = _82_[(0u + 51u)];
    storage_0_2_[(_e515 + 13u)] = bitcast<f32>(_e1691);
    let _e1701 = _82_[(0u + 52u)];
    storage_0_2_[(_e515 + 14u)] = bitcast<f32>(_e1701);
    let _e1711 = _82_[(0u + 53u)];
    storage_0_2_[(_e515 + 15u)] = bitcast<f32>(_e1711);
    let _e1721 = _82_[(0u + 54u)];
    storage_0_2_[(_e515 + 16u)] = bitcast<f32>(_e1721);
    let _e1731 = _82_[(0u + 55u)];
    storage_0_2_[(_e515 + 17u)] = bitcast<f32>(_e1731);
    let _e1741 = _82_[(0u + 56u)];
    storage_0_2_[(_e515 + 18u)] = bitcast<f32>(_e1741);
    let _e1751 = _82_[(0u + 57u)];
    storage_0_2_[(_e515 + 19u)] = bitcast<f32>(_e1751);
    let _e1761 = _82_[(0u + 58u)];
    storage_0_2_[(_e515 + 20u)] = bitcast<f32>(_e1761);
    let _e1771 = _82_[(0u + 59u)];
    storage_0_2_[(_e515 + 21u)] = bitcast<f32>(_e1771);
    let _e1781 = _82_[(0u + 60u)];
    storage_0_2_[(_e515 + 22u)] = bitcast<f32>(_e1781);
    let _e1791 = _82_[(0u + 61u)];
    storage_0_2_[(_e515 + 23u)] = bitcast<f32>(_e1791);
    let _e1801 = _82_[(0u + 32u)];
    storage_0_2_[(_e515 + 24u)] = bitcast<f32>(_e1801);
    let _e1811 = _82_[(0u + 33u)];
    storage_0_2_[(_e515 + 25u)] = bitcast<f32>(_e1811);
    let _e1821 = _82_[(0u + 34u)];
    storage_0_2_[(_e515 + 26u)] = bitcast<f32>(_e1821);
    let _e1831 = _82_[(0u + 35u)];
    storage_0_2_[(_e515 + 27u)] = bitcast<f32>(_e1831);
    let _e1841 = _82_[(0u + 36u)];
    storage_0_2_[(_e515 + 28u)] = bitcast<f32>(_e1841);
    let _e1851 = _82_[(0u + 37u)];
    storage_0_2_[(_e515 + 29u)] = bitcast<f32>(_e1851);
    let _e1861 = _82_[(0u + 62u)];
    storage_0_2_[(_e515 + 30u)] = f32(_e1861);
    let _e1871 = _82_[(0u + 63u)];
    storage_0_2_[(_e515 + 31u)] = f32(_e1871);
    let _e1881 = _82_[(0u + 64u)];
    storage_0_2_[(_e515 + 32u)] = f32(_e1881);
    word_u002e_sroa_u002e_0_u002e_0_3 = 0u;
    loop {
        let _e1890 = word_u002e_sroa_u002e_0_u002e_0_3;
        let _e1895 = _82_[(0u + _e1890)];
        storage_0_2_[((_e515 + 33u) + _e1890)] = bitcast<f32>(_e1895);
        let _e1900 = (_e1890 + 1u);
        if (_e1900 == 32u) {
            break;
        } else {
            word_u002e_sroa_u002e_0_u002e_0_3 = _e1900;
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

    let _e3 = (instance_index * 65u);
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
    let _e175 = select(1f, -1f, ((vertex_index & 1u) == 0u));
    let _e180 = select(1f, -1f, ((vertex_index & 2u) == 0u));
    let _e208 = uniform_struct_0_0_.f20_.z;
    let _e212 = uniform_struct_0_0_.f20_.w;
    let _e216 = uniform_struct_0_0_.f21_.x;
    let _e220 = uniform_struct_0_0_.f21_.y;
    let _e224 = uniform_struct_0_0_.f21_.z;
    let _e228 = uniform_struct_0_0_.f21_.w;
    let _e232 = uniform_struct_0_0_.f7_.x;
    let _e240 = uniform_struct_0_0_.f7_.z;
    let _e260 = (_e41 > 0f);
    if _e260 {
        _0_u002e_sroa_u002e_0_u002e_0_10 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_10 = 1f;
    }
    let _e269 = _0_u002e_sroa_u002e_0_u002e_0_10;
    let _e272 = (select(0f, 1f, ((_e240 == -1f) | (_e106 == _e240))) * (select(0f, 1f, ((_e232 == -1f) | (_e111 == _e232))) * mix(_e46, _e51, _e269)));
    let _e273 = cos(_e116);
    let _e274 = sin(_e116);
    let _e277 = ((_e175 * _e273) - (_e180 * _e274));
    let _e280 = ((_e180 * _e273) + (_e175 * _e274));
    let _e285 = (_e6 + (_e272 * ((_e208 * _e277) + (_e220 * _e280))));
    let _e290 = (_e11 + (_e272 * ((_e212 * _e277) + (_e224 * _e280))));
    let _e295 = (_e16 + (_e272 * ((_e216 * _e277) + (_e228 * _e280))));
    let _e299 = uniform_struct_0_0_.f11_.x;
    let _e304 = uniform_struct_0_0_.f12_.x;
    let _e310 = uniform_struct_0_0_.f13_.x;
    let _e316 = uniform_struct_0_0_.f14_.x;
    let _e321 = uniform_struct_0_0_.f11_.y;
    let _e326 = uniform_struct_0_0_.f12_.y;
    let _e332 = uniform_struct_0_0_.f13_.y;
    let _e338 = uniform_struct_0_0_.f14_.y;
    let _e343 = uniform_struct_0_0_.f11_.z;
    let _e348 = uniform_struct_0_0_.f12_.z;
    let _e354 = uniform_struct_0_0_.f13_.z;
    let _e360 = uniform_struct_0_0_.f14_.z;
    let _e365 = uniform_struct_0_0_.f11_.w;
    let _e370 = uniform_struct_0_0_.f12_.w;
    let _e376 = uniform_struct_0_0_.f13_.w;
    let _e382 = uniform_struct_0_0_.f14_.w;
    vertex_out.position = vec4<f32>((_e316 + ((_e310 * _e295) + ((_e299 * _e285) + (_e304 * _e290)))), (_e338 + (((_e321 * _e285) + (_e326 * _e290)) + (_e295 * _e332))), (_e360 + (((_e285 * _e343) + (_e290 * _e348)) + (_e295 * _e354))), (_e382 + (((_e285 * _e365) + (_e290 * _e370)) + (_e295 * _e376))));
    let _e396 = floor((_e126 / _e146));
    vertex_out.o0_ = vec2<f32>(((((_e175 * 0.5f) + 0.5f) + (_e126 - (_e146 * _e396))) / _e146), (((0.5f - (_e180 * 0.5f)) + _e396) / _e151));
    if _e260 {
        _0_u002e_sroa_u002e_0_u002e_0_6 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_6 = 1f;
    }
    let _e414 = _0_u002e_sroa_u002e_0_u002e_0_6;
    let _e415 = mix(_e56, _e76, _e414);
    if _e260 {
        _0_u002e_sroa_u002e_0_u002e_0_7 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_7 = 1f;
    }
    let _e424 = _0_u002e_sroa_u002e_0_u002e_0_7;
    let _e425 = mix(_e61, _e81, _e424);
    if _e260 {
        _0_u002e_sroa_u002e_0_u002e_0_8 = clamp((_e36 / _e41), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_8 = 1f;
    }
    let _e434 = _0_u002e_sroa_u002e_0_u002e_0_8;
    let _e435 = mix(_e66, _e86, _e434);
    if _e260 {
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_9 = 1f;
        let _e439 = _0_u002e_sroa_u002e_0_u002e_0_9;
        vertex_out.o1_ = vec4<f32>(_e415, _e425, _e435, mix(_e71, _e91, _e439));
        vertex_out.o2_ = vec4<f32>(-(_e101), _e106, _e175, _e180);
        let _e449 = vertex_out;
        return _e449;
    }
    _0_u002e_sroa_u002e_0_u002e_0_9 = clamp((_e36 / _e41), 0f, 1f);
    let _e456 = _0_u002e_sroa_u002e_0_u002e_0_9;
    vertex_out.o1_ = vec4<f32>(_e415, _e425, _e435, mix(_e71, _e91, _e456));
    vertex_out.o2_ = vec4<f32>(-(_e101), _e106, _e175, _e180);
    let _e466 = vertex_out;
    return _e466;
}

@vertex
fn vs_main_mesh(@builtin(instance_index) instance_index_1: u32, @location(0) in0_: vec3<f32>, @location(2) in2_1: vec2<f32>) -> VertexOut {
    var _0_u002e_sroa_u002e_0_u002e_0_11: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_12: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_13: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_14: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_15: f32;
    var vertex_out_1: VertexOut;

    let _e4 = (instance_index_1 * 65u);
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
    let _e183 = uniform_struct_0_0_.f19_.w;
    let _e187 = uniform_struct_0_0_.f20_.x;
    let _e191 = uniform_struct_0_0_.f20_.y;
    let _e195 = uniform_struct_0_0_.f20_.z;
    let _e199 = uniform_struct_0_0_.f20_.w;
    let _e203 = uniform_struct_0_0_.f21_.x;
    let _e207 = uniform_struct_0_0_.f21_.y;
    let _e211 = uniform_struct_0_0_.f21_.z;
    let _e215 = uniform_struct_0_0_.f21_.w;
    let _e219 = uniform_struct_0_0_.f7_.x;
    let _e227 = uniform_struct_0_0_.f7_.z;
    let _e247 = (_e42 > 0f);
    if _e247 {
        _0_u002e_sroa_u002e_0_u002e_0_15 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_15 = 1f;
    }
    let _e256 = _0_u002e_sroa_u002e_0_u002e_0_15;
    let _e259 = (select(0f, 1f, ((_e227 == -1f) | (_e107 == _e227))) * (select(0f, 1f, ((_e219 == -1f) | (_e112 == _e219))) * mix(_e47, _e52, _e256)));
    let _e263 = (in0_.x * _e259);
    let _e264 = (in0_.y * _e259);
    let _e265 = (_e259 * in0_.z);
    let _e270 = (((_e195 * _e263) + (_e199 * _e264)) + (_e203 * _e265));
    let _e275 = (((_e207 * _e263) + (_e211 * _e264)) + (_e215 * _e265));
    let _e280 = (((_e183 * _e263) + (_e187 * _e264)) + (_e191 * _e265));
    let _e281 = cos(_e117);
    let _e282 = sin(_e117);
    let _e285 = ((_e281 * _e270) - (_e282 * _e275));
    let _e288 = ((_e282 * _e270) + (_e281 * _e275));
    let _e304 = (_e7 + ((_e183 * _e280) + ((_e195 * _e285) + (_e207 * _e288))));
    let _e305 = (_e12 + ((_e187 * _e280) + ((_e199 * _e285) + (_e211 * _e288))));
    let _e306 = (_e17 + ((_e191 * _e280) + ((_e203 * _e285) + (_e215 * _e288))));
    let _e310 = uniform_struct_0_0_.f11_.x;
    let _e315 = uniform_struct_0_0_.f12_.x;
    let _e321 = uniform_struct_0_0_.f13_.x;
    let _e327 = uniform_struct_0_0_.f14_.x;
    let _e332 = uniform_struct_0_0_.f11_.y;
    let _e337 = uniform_struct_0_0_.f12_.y;
    let _e343 = uniform_struct_0_0_.f13_.y;
    let _e349 = uniform_struct_0_0_.f14_.y;
    let _e354 = uniform_struct_0_0_.f11_.z;
    let _e359 = uniform_struct_0_0_.f12_.z;
    let _e365 = uniform_struct_0_0_.f13_.z;
    let _e371 = uniform_struct_0_0_.f14_.z;
    let _e376 = uniform_struct_0_0_.f11_.w;
    let _e381 = uniform_struct_0_0_.f12_.w;
    let _e387 = uniform_struct_0_0_.f13_.w;
    let _e393 = uniform_struct_0_0_.f14_.w;
    vertex_out_1.position = vec4<f32>((_e327 + ((_e321 * _e306) + ((_e310 * _e304) + (_e315 * _e305)))), (_e349 + ((_e343 * _e306) + ((_e332 * _e304) + (_e337 * _e305)))), (_e371 + (((_e304 * _e354) + (_e305 * _e359)) + (_e306 * _e365))), (_e393 + (((_e304 * _e376) + (_e305 * _e381)) + (_e306 * _e387))));
    let _e401 = floor((_e127 / _e147));
    vertex_out_1.o0_ = vec2<f32>(((in2_1.x + (_e127 - (_e147 * _e401))) / _e147), ((in2_1.y + _e401) / _e152));
    if _e247 {
        _0_u002e_sroa_u002e_0_u002e_0_11 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_11 = 1f;
    }
    let _e419 = _0_u002e_sroa_u002e_0_u002e_0_11;
    let _e420 = mix(_e57, _e77, _e419);
    if _e247 {
        _0_u002e_sroa_u002e_0_u002e_0_12 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_12 = 1f;
    }
    let _e429 = _0_u002e_sroa_u002e_0_u002e_0_12;
    let _e430 = mix(_e62, _e82, _e429);
    if _e247 {
        _0_u002e_sroa_u002e_0_u002e_0_13 = clamp((_e37 / _e42), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_13 = 1f;
    }
    let _e439 = _0_u002e_sroa_u002e_0_u002e_0_13;
    let _e440 = mix(_e67, _e87, _e439);
    if _e247 {
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_14 = 1f;
        let _e444 = _0_u002e_sroa_u002e_0_u002e_0_14;
        vertex_out_1.o1_ = vec4<f32>(_e420, _e430, _e440, mix(_e72, _e92, _e444));
        vertex_out_1.o2_ = vec4<f32>(-(_e102), _e107, 0f, 0f);
        let _e456 = vertex_out_1;
        return _e456;
    }
    _0_u002e_sroa_u002e_0_u002e_0_14 = clamp((_e37 / _e42), 0f, 1f);
    let _e463 = _0_u002e_sroa_u002e_0_u002e_0_14;
    vertex_out_1.o1_ = vec4<f32>(_e420, _e430, _e440, mix(_e72, _e92, _e463));
    vertex_out_1.o2_ = vec4<f32>(-(_e102), _e107, 0f, 0f);
    let _e475 = vertex_out_1;
    return _e475;
}

@vertex
fn vs_main_trail(@builtin(vertex_index) vertex_index_1: u32, @builtin(instance_index) instance_index_2: u32) -> VertexOut {
    var _0_u002e_sroa_u002e_0_u002e_0_16: f32;
    var across_u002e_sroa_u002e_0_u002e_0_: f32;
    var across_u002e_sroa_u002e_5_u002e_0_: f32;
    var across_u002e_sroa_u002e_7_u002e_0_: f32;
    var tangent_u002e_sroa_u002e_0_u002e_0_: f32;
    var tangent_u002e_sroa_u002e_5_u002e_0_: f32;
    var tangent_u002e_sroa_u002e_7_u002e_0_: f32;
    var trail_2: array<u32, 32>;
    var vertex_out_2: VertexOut;
    var word_u002e_sroa_u002e_0_u002e_0_4: u32;

    let _e4 = (instance_index_2 * 65u);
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
    let _e107 = storage_0_5_[(_e4 + 20u)];
    let _e112 = storage_0_5_[(_e4 + 21u)];
    let _e127 = storage_0_5_[(_e4 + 24u)];
    let _e147 = storage_0_5_[(_e4 + 28u)];
    let _e152 = storage_0_5_[(_e4 + 29u)];
    let _e157 = storage_0_5_[(_e4 + 30u)];
    let _e162 = storage_0_5_[(_e4 + 31u)];
    let _e167 = storage_0_5_[(_e4 + 32u)];
    trail_2[0u] = 0u;
    trail_2[(0u + 1u)] = 0u;
    trail_2[(0u + 2u)] = 0u;
    trail_2[(0u + 3u)] = 0u;
    trail_2[(0u + 4u)] = 0u;
    trail_2[(0u + 5u)] = 0u;
    trail_2[(0u + 6u)] = 0u;
    trail_2[(0u + 7u)] = 0u;
    trail_2[(0u + 8u)] = 0u;
    trail_2[(0u + 9u)] = 0u;
    trail_2[(0u + 10u)] = 0u;
    trail_2[(0u + 11u)] = 0u;
    trail_2[(0u + 12u)] = 0u;
    trail_2[(0u + 13u)] = 0u;
    trail_2[(0u + 14u)] = 0u;
    trail_2[(0u + 15u)] = 0u;
    trail_2[(0u + 16u)] = 0u;
    trail_2[(0u + 17u)] = 0u;
    trail_2[(0u + 18u)] = 0u;
    trail_2[(0u + 19u)] = 0u;
    trail_2[(0u + 20u)] = 0u;
    trail_2[(0u + 21u)] = 0u;
    trail_2[(0u + 22u)] = 0u;
    trail_2[(0u + 23u)] = 0u;
    trail_2[(0u + 24u)] = 0u;
    trail_2[(0u + 25u)] = 0u;
    trail_2[(0u + 26u)] = 0u;
    trail_2[(0u + 27u)] = 0u;
    trail_2[(0u + 28u)] = 0u;
    trail_2[(0u + 29u)] = 0u;
    trail_2[(0u + 30u)] = 0u;
    trail_2[(0u + 31u)] = 0u;
    word_u002e_sroa_u002e_0_u002e_0_4 = 0u;
    loop {
        let _e300 = word_u002e_sroa_u002e_0_u002e_0_4;
        let _e304 = storage_0_5_[((_e4 + 33u) + _e300)];
        trail_2[(0u + _e300)] = bitcast<u32>(_e304);
        let _e310 = (_e300 + 1u);
        if (_e310 == 32u) {
            break;
        } else {
            word_u002e_sroa_u002e_0_u002e_0_4 = _e310;
            continue;
        }
    }
    let _e314 = u32(_e167);
    let _e316 = u32(_e157);
    let _e318 = (vertex_index_1 >> 1u);
    let _e321 = max(min(u32(_e162), _e316), 1u);
    let _e323 = f32(_e321);
    let _e328 = u32(clamp(f32(_e318), 0f, (_e323 + -1f)));
    let _e332 = uniform_struct_0_0_.f7_.x;
    let _e340 = uniform_struct_0_0_.f7_.z;
    let _e346 = (_e328 + 1u);
    let _e354 = (0u + (((_e314 - _e328) << 2u) & 28u));
    let _e357 = trail_2[_e354];
    let _e358 = bitcast<f32>(_e357);
    let _e363 = trail_2[(_e354 + 1u)];
    let _e364 = bitcast<f32>(_e363);
    let _e369 = trail_2[(_e354 + 2u)];
    let _e370 = bitcast<f32>(_e369);
    let _e376 = (0u + (((_e314 - select(_e328, _e346, (_e346 < _e321))) << 2u) & 28u));
    let _e379 = trail_2[_e376];
    let _e385 = trail_2[(_e376 + 1u)];
    let _e391 = trail_2[(_e376 + 2u)];
    let _e408 = uniform_struct_0_0_.f19_.w;
    let _e412 = uniform_struct_0_0_.f20_.x;
    let _e416 = uniform_struct_0_0_.f20_.y;
    let _e420 = uniform_struct_0_0_.f20_.z;
    let _e424 = uniform_struct_0_0_.f20_.w;
    let _e428 = uniform_struct_0_0_.f21_.x;
    let _e441 = (_e358 - bitcast<f32>(_e379));
    let _e442 = (_e364 - bitcast<f32>(_e385));
    let _e443 = (_e370 - bitcast<f32>(_e391));
    if ((((_e441 * _e441) + (_e442 * _e442)) + (_e443 * _e443)) > 0.000000000001f) {
        tangent_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e441, _e442, _e443)).x;
        tangent_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e441, _e442, _e443)).y;
        tangent_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e441, _e442, _e443)).z;
    } else {
        tangent_u002e_sroa_u002e_0_u002e_0_ = _e408;
        tangent_u002e_sroa_u002e_5_u002e_0_ = _e412;
        tangent_u002e_sroa_u002e_7_u002e_0_ = _e416;
    }
    let _e467 = tangent_u002e_sroa_u002e_0_u002e_0_;
    let _e469 = tangent_u002e_sroa_u002e_5_u002e_0_;
    let _e471 = tangent_u002e_sroa_u002e_7_u002e_0_;
    if ((((cross(vec3<f32>(_e467, _e469, _e471), vec3<f32>(_e408, _e412, _e416)).x * cross(vec3<f32>(_e467, _e469, _e471), vec3<f32>(_e408, _e412, _e416)).x) + (cross(vec3<f32>(_e467, _e469, _e471), vec3<f32>(_e408, _e412, _e416)).y * cross(vec3<f32>(_e467, _e469, _e471), vec3<f32>(_e408, _e412, _e416)).y)) + (cross(vec3<f32>(_e467, _e469, _e471), vec3<f32>(_e408, _e412, _e416)).z * cross(vec3<f32>(_e467, _e469, _e471), vec3<f32>(_e408, _e412, _e416)).z)) > 0.000000000001f) {
        across_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(cross(vec3<f32>(_e467, _e469, _e471), vec3<f32>(_e408, _e412, _e416)).x, cross(vec3<f32>(_e467, _e469, _e471), vec3<f32>(_e408, _e412, _e416)).y, cross(vec3<f32>(_e467, _e469, _e471), vec3<f32>(_e408, _e412, _e416)).z)).x;
        across_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(cross(vec3<f32>(_e467, _e469, _e471), vec3<f32>(_e408, _e412, _e416)).x, cross(vec3<f32>(_e467, _e469, _e471), vec3<f32>(_e408, _e412, _e416)).y, cross(vec3<f32>(_e467, _e469, _e471), vec3<f32>(_e408, _e412, _e416)).z)).y;
        across_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(cross(vec3<f32>(_e467, _e469, _e471), vec3<f32>(_e408, _e412, _e416)).x, cross(vec3<f32>(_e467, _e469, _e471), vec3<f32>(_e408, _e412, _e416)).y, cross(vec3<f32>(_e467, _e469, _e471), vec3<f32>(_e408, _e412, _e416)).z)).z;
    } else {
        across_u002e_sroa_u002e_0_u002e_0_ = _e420;
        across_u002e_sroa_u002e_5_u002e_0_ = _e424;
        across_u002e_sroa_u002e_7_u002e_0_ = _e428;
    }
    let _e507 = across_u002e_sroa_u002e_0_u002e_0_;
    let _e509 = across_u002e_sroa_u002e_5_u002e_0_;
    let _e511 = across_u002e_sroa_u002e_7_u002e_0_;
    if (_e42 > 0f) {
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_16 = 1f;
        let _e517 = _0_u002e_sroa_u002e_0_u002e_0_16;
        let _e541 = select(1f, -1f, ((vertex_index_1 & 1u) == 0u));
        let _e544 = select(0f, select(select(0f, 1f, (_e318 < _e321)), 0f, (_e316 == 0u)), (((_e332 == -1f) | (_e112 == _e332)) & ((_e340 == -1f) | (_e107 == _e340))));
        let _e546 = (_e544 * (_e541 * mix(_e47, _e52, _e517)));
        let _e550 = (_e358 + (_e507 * _e546));
        let _e551 = (_e364 + (_e509 * _e546));
        let _e552 = (_e370 + (_e511 * _e546));
        let _e556 = uniform_struct_0_0_.f11_.x;
        let _e561 = uniform_struct_0_0_.f12_.x;
        let _e567 = uniform_struct_0_0_.f13_.x;
        let _e573 = uniform_struct_0_0_.f14_.x;
        let _e578 = uniform_struct_0_0_.f11_.y;
        let _e583 = uniform_struct_0_0_.f12_.y;
        let _e589 = uniform_struct_0_0_.f13_.y;
        let _e595 = uniform_struct_0_0_.f14_.y;
        let _e600 = uniform_struct_0_0_.f11_.z;
        let _e605 = uniform_struct_0_0_.f12_.z;
        let _e611 = uniform_struct_0_0_.f13_.z;
        let _e617 = uniform_struct_0_0_.f14_.z;
        let _e622 = uniform_struct_0_0_.f11_.w;
        let _e627 = uniform_struct_0_0_.f12_.w;
        let _e633 = uniform_struct_0_0_.f13_.w;
        let _e639 = uniform_struct_0_0_.f14_.w;
        vertex_out_2.position = vec4<f32>((_e573 + ((_e567 * _e552) + ((_e556 * _e550) + (_e561 * _e551)))), (_e595 + (((_e550 * _e578) + (_e551 * _e583)) + (_e552 * _e589))), (_e617 + (((_e550 * _e600) + (_e551 * _e605)) + (_e552 * _e611))), (_e639 + (((_e550 * _e622) + (_e551 * _e627)) + (_e552 * _e633))));
        let _e651 = floor((_e127 / _e147));
        vertex_out_2.o0_ = vec2<f32>(((((_e541 * 0.5f) + 0.5f) + (_e127 - (_e147 * _e651))) / _e147), (((f32(_e328) / _e323) + _e651) / _e152));
        vertex_out_2.o1_ = vec4<f32>(mix(_e57, _e77, _e517), mix(_e62, _e82, _e517), mix(_e67, _e87, _e517), mix(_e72, _e92, _e517));
        let _e671 = uniform_struct_0_0_.f19_.x;
        let _e675 = uniform_struct_0_0_.f19_.y;
        let _e679 = uniform_struct_0_0_.f19_.z;
        vertex_out_2.o2_ = vec4<f32>(dot(vec3<f32>((_e358 - _e671), (_e364 - _e675), (_e370 - _e679)), vec3<f32>(_e408, _e412, _e416)), _e107, (_e541 * _e544), 0f);
        let _e696 = vertex_out_2;
        return _e696;
    }
    let _e701 = trail_2[(_e354 + 3u)];
    _0_u002e_sroa_u002e_0_u002e_0_16 = clamp((bitcast<f32>(_e701) / _e42), 0f, 1f);
    let _e709 = _0_u002e_sroa_u002e_0_u002e_0_16;
    let _e733 = select(1f, -1f, ((vertex_index_1 & 1u) == 0u));
    let _e736 = select(0f, select(select(0f, 1f, (_e318 < _e321)), 0f, (_e316 == 0u)), (((_e332 == -1f) | (_e112 == _e332)) & ((_e340 == -1f) | (_e107 == _e340))));
    let _e738 = (_e736 * (_e733 * mix(_e47, _e52, _e709)));
    let _e742 = (_e358 + (_e507 * _e738));
    let _e743 = (_e364 + (_e509 * _e738));
    let _e744 = (_e370 + (_e511 * _e738));
    let _e748 = uniform_struct_0_0_.f11_.x;
    let _e753 = uniform_struct_0_0_.f12_.x;
    let _e759 = uniform_struct_0_0_.f13_.x;
    let _e765 = uniform_struct_0_0_.f14_.x;
    let _e770 = uniform_struct_0_0_.f11_.y;
    let _e775 = uniform_struct_0_0_.f12_.y;
    let _e781 = uniform_struct_0_0_.f13_.y;
    let _e787 = uniform_struct_0_0_.f14_.y;
    let _e792 = uniform_struct_0_0_.f11_.z;
    let _e797 = uniform_struct_0_0_.f12_.z;
    let _e803 = uniform_struct_0_0_.f13_.z;
    let _e809 = uniform_struct_0_0_.f14_.z;
    let _e814 = uniform_struct_0_0_.f11_.w;
    let _e819 = uniform_struct_0_0_.f12_.w;
    let _e825 = uniform_struct_0_0_.f13_.w;
    let _e831 = uniform_struct_0_0_.f14_.w;
    vertex_out_2.position = vec4<f32>((_e765 + ((_e759 * _e744) + ((_e748 * _e742) + (_e753 * _e743)))), (_e787 + (((_e742 * _e770) + (_e743 * _e775)) + (_e744 * _e781))), (_e809 + (((_e742 * _e792) + (_e743 * _e797)) + (_e744 * _e803))), (_e831 + (((_e742 * _e814) + (_e743 * _e819)) + (_e744 * _e825))));
    let _e843 = floor((_e127 / _e147));
    vertex_out_2.o0_ = vec2<f32>(((((_e733 * 0.5f) + 0.5f) + (_e127 - (_e147 * _e843))) / _e147), (((f32(_e328) / _e323) + _e843) / _e152));
    vertex_out_2.o1_ = vec4<f32>(mix(_e57, _e77, _e709), mix(_e62, _e82, _e709), mix(_e67, _e87, _e709), mix(_e72, _e92, _e709));
    let _e863 = uniform_struct_0_0_.f19_.x;
    let _e867 = uniform_struct_0_0_.f19_.y;
    let _e871 = uniform_struct_0_0_.f19_.z;
    vertex_out_2.o2_ = vec4<f32>(dot(vec3<f32>((_e358 - _e863), (_e364 - _e867), (_e370 - _e871)), vec3<f32>(_e408, _e412, _e416)), _e107, (_e733 * _e736), 0f);
    let _e888 = vertex_out_2;
    return _e888;
}
