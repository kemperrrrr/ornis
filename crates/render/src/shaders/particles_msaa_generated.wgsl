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
    storage_0_4_[9u] = 18u;
    storage_0_4_[10u] = _e60;
    storage_0_4_[11u] = 0u;
    storage_0_4_[12u] = 0u;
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
    let _e44 = (_e41 * 65u);
    storage_0_2_[(_e44 + 19u)] = 1e30f;
    let _e53 = opaque_zero;
    storage_0_2_[(_e44 + 18u)] = bitcast<f32>((_e53 ^ 4294967295u));
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_simulate(@builtin(global_invocation_id) global_invocation_id_3: vec3<u32>) {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_1: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_2: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_3: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_4: u32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_72_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_cursor_u002e_sink: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_10_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_7_u002e_0_: f32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail: array<u32, 32>;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail_count_u002e_sroa_u002e_0_u002e_0_: u32;
    var _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail_head_u002e_sroa_u002e_0_u002e_0_: u32;
    var collided: array<u32, 65>;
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
    var word_u002e_sroa_u002e_0_u002e_0_: u32;
    var word_u002e_sroa_u002e_0_u002e_0_1: u32;

    let _e10 = uniform_struct_0_0_.f0_.x;
    let _e26 = uniform_struct_0_0_.f4_.x;
    let _e30 = uniform_struct_0_0_.f4_.y;
    let _e34 = uniform_struct_0_0_.f4_.z;
    let _e42 = uniform_struct_0_0_.f5_.x;
    let _e46 = uniform_struct_0_0_.f5_.y;
    let _e50 = uniform_struct_0_0_.f5_.z;
    let _e58 = uniform_struct_0_0_.f2_.x;
    let _e74 = uniform_struct_0_0_.f24_.x;
    let _e78 = uniform_struct_0_0_.f24_.y;
    let _e82 = uniform_struct_0_0_.f24_.z;
    let _e86 = uniform_struct_0_0_.f24_.w;
    let _e90 = uniform_struct_0_0_.f25_.x;
    let _e94 = uniform_struct_0_0_.f25_.y;
    let _e98 = uniform_struct_0_0_.f25_.z;
    let _e102 = uniform_struct_0_0_.f25_.w;
    let _e106 = uniform_struct_0_0_.f19_.x;
    let _e110 = uniform_struct_0_0_.f19_.y;
    let _e114 = uniform_struct_0_0_.f19_.z;
    let _e118 = uniform_struct_0_0_.f19_.w;
    let _e122 = uniform_struct_0_0_.f20_.x;
    let _e126 = uniform_struct_0_0_.f20_.y;
    let _e142 = uniform_struct_0_0_.f1_.y;
    let _e160 = atomicAdd((&atomic_storage_0_3_[select(0u, 1u, (u32(_e142) == 0u))]), 0u);
    let _e164 = uniform_struct_0_0_.f1_.x;
    let _e177 = u32(_e164);
    if (global_invocation_id_3.x < min(_e160, _e177)) {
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
    let _e308 = (global_invocation_id_3.x * 65u);
    word_u002e_sroa_u002e_0_u002e_0_ = 0u;
    loop {
        let _e314 = word_u002e_sroa_u002e_0_u002e_0_;
        let _e318 = storage_0_1_[((_e308 + 33u) + _e314)];
        trail[(0u + _e314)] = bitcast<u32>(_e318);
        let _e324 = (_e314 + 1u);
        if (_e324 == 32u) {
            break;
        } else {
            word_u002e_sroa_u002e_0_u002e_0_ = _e324;
            continue;
        }
    }
    let _e330 = storage_0_1_[_e308];
    let _e335 = storage_0_1_[(_e308 + 1u)];
    let _e340 = storage_0_1_[(_e308 + 2u)];
    let _e345 = storage_0_1_[(_e308 + 3u)];
    let _e350 = storage_0_1_[(_e308 + 4u)];
    let _e355 = storage_0_1_[(_e308 + 5u)];
    let _e360 = storage_0_1_[(_e308 + 6u)];
    let _e365 = storage_0_1_[(_e308 + 7u)];
    let _e370 = storage_0_1_[(_e308 + 8u)];
    let _e375 = storage_0_1_[(_e308 + 9u)];
    let _e380 = storage_0_1_[(_e308 + 10u)];
    let _e385 = storage_0_1_[(_e308 + 11u)];
    let _e390 = storage_0_1_[(_e308 + 12u)];
    let _e395 = storage_0_1_[(_e308 + 13u)];
    let _e400 = storage_0_1_[(_e308 + 14u)];
    let _e405 = storage_0_1_[(_e308 + 15u)];
    let _e410 = storage_0_1_[(_e308 + 16u)];
    let _e415 = storage_0_1_[(_e308 + 17u)];
    let _e420 = storage_0_1_[(_e308 + 18u)];
    let _e425 = storage_0_1_[(_e308 + 19u)];
    let _e430 = storage_0_1_[(_e308 + 20u)];
    let _e435 = storage_0_1_[(_e308 + 21u)];
    let _e440 = storage_0_1_[(_e308 + 22u)];
    let _e445 = storage_0_1_[(_e308 + 23u)];
    let _e450 = storage_0_1_[(_e308 + 24u)];
    let _e455 = storage_0_1_[(_e308 + 25u)];
    let _e460 = storage_0_1_[(_e308 + 26u)];
    let _e465 = storage_0_1_[(_e308 + 27u)];
    let _e470 = storage_0_1_[(_e308 + 28u)];
    let _e475 = storage_0_1_[(_e308 + 29u)];
    let _e480 = storage_0_1_[(_e308 + 30u)];
    let _e486 = storage_0_1_[(_e308 + 31u)];
    let _e492 = storage_0_1_[(_e308 + 32u)];
    previous[(0u + 38u)] = bitcast<u32>(_e330);
    previous[(0u + 39u)] = bitcast<u32>(_e335);
    previous[(0u + 40u)] = bitcast<u32>(_e340);
    previous[(0u + 41u)] = bitcast<u32>(_e345);
    previous[(0u + 42u)] = bitcast<u32>(_e350);
    previous[(0u + 43u)] = bitcast<u32>(_e355);
    previous[(0u + 44u)] = bitcast<u32>(_e360);
    previous[(0u + 45u)] = bitcast<u32>(_e365);
    previous[(0u + 46u)] = bitcast<u32>(_e370);
    previous[(0u + 47u)] = bitcast<u32>(_e375);
    previous[(0u + 48u)] = bitcast<u32>(_e380);
    previous[(0u + 49u)] = bitcast<u32>(_e385);
    previous[(0u + 50u)] = bitcast<u32>(_e390);
    previous[(0u + 51u)] = bitcast<u32>(_e395);
    previous[(0u + 52u)] = bitcast<u32>(_e400);
    previous[(0u + 53u)] = bitcast<u32>(_e405);
    previous[(0u + 54u)] = bitcast<u32>(_e410);
    previous[(0u + 55u)] = bitcast<u32>(_e415);
    previous[(0u + 56u)] = bitcast<u32>(_e420);
    previous[(0u + 57u)] = bitcast<u32>(_e425);
    previous[(0u + 58u)] = bitcast<u32>(_e430);
    previous[(0u + 59u)] = bitcast<u32>(_e435);
    previous[(0u + 60u)] = bitcast<u32>(_e440);
    previous[(0u + 61u)] = bitcast<u32>(_e445);
    previous[(0u + 32u)] = bitcast<u32>(_e450);
    previous[(0u + 33u)] = bitcast<u32>(_e455);
    previous[(0u + 34u)] = bitcast<u32>(_e460);
    previous[(0u + 35u)] = bitcast<u32>(_e465);
    previous[(0u + 36u)] = bitcast<u32>(_e470);
    previous[(0u + 37u)] = bitcast<u32>(_e475);
    previous[(0u + 62u)] = u32(_e480);
    previous[(0u + 63u)] = u32(_e486);
    previous[(0u + 64u)] = u32(_e492);
    let _e658 = trail[0u];
    previous[0u] = _e658;
    let _e665 = trail[(0u + 1u)];
    previous[(0u + 1u)] = _e665;
    let _e674 = trail[(0u + 2u)];
    previous[(0u + 2u)] = _e674;
    let _e683 = trail[(0u + 3u)];
    previous[(0u + 3u)] = _e683;
    let _e692 = trail[(0u + 4u)];
    previous[(0u + 4u)] = _e692;
    let _e701 = trail[(0u + 5u)];
    previous[(0u + 5u)] = _e701;
    let _e710 = trail[(0u + 6u)];
    previous[(0u + 6u)] = _e710;
    let _e719 = trail[(0u + 7u)];
    previous[(0u + 7u)] = _e719;
    let _e728 = trail[(0u + 8u)];
    previous[(0u + 8u)] = _e728;
    let _e737 = trail[(0u + 9u)];
    previous[(0u + 9u)] = _e737;
    let _e746 = trail[(0u + 10u)];
    previous[(0u + 10u)] = _e746;
    let _e755 = trail[(0u + 11u)];
    previous[(0u + 11u)] = _e755;
    let _e764 = trail[(0u + 12u)];
    previous[(0u + 12u)] = _e764;
    let _e773 = trail[(0u + 13u)];
    previous[(0u + 13u)] = _e773;
    let _e782 = trail[(0u + 14u)];
    previous[(0u + 14u)] = _e782;
    let _e791 = trail[(0u + 15u)];
    previous[(0u + 15u)] = _e791;
    let _e800 = trail[(0u + 16u)];
    previous[(0u + 16u)] = _e800;
    let _e809 = trail[(0u + 17u)];
    previous[(0u + 17u)] = _e809;
    let _e818 = trail[(0u + 18u)];
    previous[(0u + 18u)] = _e818;
    let _e827 = trail[(0u + 19u)];
    previous[(0u + 19u)] = _e827;
    let _e836 = trail[(0u + 20u)];
    previous[(0u + 20u)] = _e836;
    let _e845 = trail[(0u + 21u)];
    previous[(0u + 21u)] = _e845;
    let _e854 = trail[(0u + 22u)];
    previous[(0u + 22u)] = _e854;
    let _e863 = trail[(0u + 23u)];
    previous[(0u + 23u)] = _e863;
    let _e872 = trail[(0u + 24u)];
    previous[(0u + 24u)] = _e872;
    let _e881 = trail[(0u + 25u)];
    previous[(0u + 25u)] = _e881;
    let _e890 = trail[(0u + 26u)];
    previous[(0u + 26u)] = _e890;
    let _e899 = trail[(0u + 27u)];
    previous[(0u + 27u)] = _e899;
    let _e908 = trail[(0u + 28u)];
    previous[(0u + 28u)] = _e908;
    let _e917 = trail[(0u + 29u)];
    previous[(0u + 29u)] = _e917;
    let _e926 = trail[(0u + 30u)];
    previous[(0u + 30u)] = _e926;
    let _e935 = trail[(0u + 31u)];
    previous[(0u + 31u)] = _e935;
    step_[(0u + 8u)] = bitcast<u32>(_e10);
    step_[(0u + 9u)] = bitcast<u32>(_e26);
    step_[(0u + 10u)] = bitcast<u32>(_e30);
    step_[(0u + 11u)] = bitcast<u32>(_e34);
    step_[(0u + 12u)] = bitcast<u32>(_e42);
    step_[(0u + 13u)] = bitcast<u32>(_e46);
    step_[(0u + 14u)] = bitcast<u32>(_e50);
    step_[(0u + 15u)] = bitcast<u32>(_e58);
    step_[0u] = u32(_e74);
    step_[(0u + 1u)] = bitcast<u32>(_e78);
    step_[(0u + 2u)] = bitcast<u32>(_e82);
    step_[(0u + 3u)] = bitcast<u32>(_e86);
    step_[(0u + 4u)] = bitcast<u32>(_e90);
    step_[(0u + 5u)] = bitcast<u32>(_e94);
    step_[(0u + 6u)] = bitcast<u32>(_e98);
    step_[(0u + 7u)] = bitcast<u32>(_e102);
    step_[(0u + 16u)] = bitcast<u32>(_e106);
    step_[(0u + 17u)] = bitcast<u32>(_e110);
    step_[(0u + 18u)] = bitcast<u32>(_e114);
    step_[(0u + 19u)] = bitcast<u32>(_e118);
    step_[(0u + 20u)] = bitcast<u32>(_e122);
    step_[(0u + 21u)] = bitcast<u32>(_e126);
    let _e1053 = previous[(0u + 38u)];
    let _e1054 = bitcast<f32>(_e1053);
    let _e1059 = previous[(0u + 39u)];
    let _e1060 = bitcast<f32>(_e1059);
    let _e1065 = previous[(0u + 40u)];
    let _e1066 = bitcast<f32>(_e1065);
    let _e1069 = step_[0u];
    let _e1074 = step_[(0u + 1u)];
    let _e1075 = bitcast<f32>(_e1074);
    let _e1080 = step_[(0u + 2u)];
    let _e1081 = bitcast<f32>(_e1080);
    let _e1086 = step_[(0u + 3u)];
    let _e1087 = bitcast<f32>(_e1086);
    let _e1092 = step_[(0u + 4u)];
    let _e1093 = bitcast<f32>(_e1092);
    let _e1098 = step_[(0u + 5u)];
    let _e1099 = bitcast<f32>(_e1098);
    switch _e1069 {
        case 1u: {
            let _e1100 = (_e1075 - _e1054);
            let _e1101 = (_e1081 - _e1060);
            let _e1102 = (_e1087 - _e1066);
            let _e1105 = dot(vec3<f32>(_e1100, _e1101, _e1102), vec3<f32>(_e1100, _e1101, _e1102));
            if !((_e1105 <= 0.00000001f)) {
                let _e1119 = ((_e1093 * (1f / ((_e1105 / (_e1099 * _e1099)) + 1f))) * (1f / sqrt(_e1105)));
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (_e1102 * _e1119);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (_e1101 * _e1119);
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (_e1100 * _e1119);
            } else {
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
                _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        }
        case 2u: {
            let _e1136 = step_[(0u + 7u)];
            let _e1137 = bitcast<f32>(_e1136);
            let _e1142 = step_[(0u + 6u)];
            let _e1143 = bitcast<f32>(_e1142);
            let _e1144 = (_e1054 - _e1075);
            let _e1145 = (_e1060 - _e1081);
            let _e1146 = (_e1066 - _e1087);
            let _e1165 = (_e1093 * (1f / ((_e1143 * (_e1143 * dot(vec3<f32>(_e1144, _e1145, _e1146), vec3<f32>(_e1144, _e1145, _e1146)))) + 1f)));
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_10_u002e_0_ = (sin((_e1137 + (_e1144 * _e1143))) * _e1165);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_7_u002e_0_ = (sin((_e1137 + (_e1146 * _e1143))) * _e1165);
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_0_u002e_0_ = (sin((_e1137 + (_e1145 * _e1143))) * _e1165);
        }
        default: {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_10_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_7_u002e_0_ = 0f;
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    }
    let _e1179 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_10_u002e_0_;
    let _e1181 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_7_u002e_0_;
    let _e1183 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_field_u002e_sroa_u002e_0_u002e_0_;
    let _e1188 = step_[(0u + 9u)];
    let _e1194 = step_[(0u + 10u)];
    let _e1200 = step_[(0u + 11u)];
    let _e1206 = step_[(0u + 12u)];
    let _e1212 = step_[(0u + 13u)];
    let _e1218 = step_[(0u + 14u)];
    let _e1230 = previous[(0u + 41u)];
    let _e1231 = bitcast<f32>(_e1230);
    let _e1236 = step_[(0u + 15u)];
    let _e1237 = bitcast<f32>(_e1236);
    let _e1242 = step_[(0u + 8u)];
    let _e1243 = bitcast<f32>(_e1242);
    let _e1247 = (_e1231 + (_e1243 * ((_e1183 + (bitcast<f32>(_e1188) + bitcast<f32>(_e1206))) - (_e1231 * _e1237))));
    let _e1252 = previous[(0u + 42u)];
    let _e1253 = bitcast<f32>(_e1252);
    let _e1257 = (_e1253 + (_e1243 * ((_e1181 + (bitcast<f32>(_e1194) + bitcast<f32>(_e1212))) - (_e1237 * _e1253))));
    let _e1262 = previous[(0u + 43u)];
    let _e1263 = bitcast<f32>(_e1262);
    let _e1267 = (_e1263 + (_e1243 * ((_e1179 + (bitcast<f32>(_e1200) + bitcast<f32>(_e1218))) - (_e1237 * _e1263))));
    let _e1271 = (_e1054 + (_e1243 * _e1247));
    let _e1272 = (_e1060 + (_e1243 * _e1257));
    let _e1273 = (_e1066 + (_e1243 * _e1267));
    let _e1278 = previous[(0u + 44u)];
    let _e1280 = (_e1243 + bitcast<f32>(_e1278));
    let _e1283 = previous[0u];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[0u] = _e1283;
    let _e1290 = previous[(0u + 1u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 1u)] = _e1290;
    let _e1299 = previous[(0u + 2u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 2u)] = _e1299;
    let _e1308 = previous[(0u + 3u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 3u)] = _e1308;
    let _e1317 = previous[(0u + 4u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 4u)] = _e1317;
    let _e1326 = previous[(0u + 5u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 5u)] = _e1326;
    let _e1335 = previous[(0u + 6u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 6u)] = _e1335;
    let _e1344 = previous[(0u + 7u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 7u)] = _e1344;
    let _e1353 = previous[(0u + 8u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 8u)] = _e1353;
    let _e1362 = previous[(0u + 9u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 9u)] = _e1362;
    let _e1371 = previous[(0u + 10u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 10u)] = _e1371;
    let _e1380 = previous[(0u + 11u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 11u)] = _e1380;
    let _e1389 = previous[(0u + 12u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 12u)] = _e1389;
    let _e1398 = previous[(0u + 13u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 13u)] = _e1398;
    let _e1407 = previous[(0u + 14u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 14u)] = _e1407;
    let _e1416 = previous[(0u + 15u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 15u)] = _e1416;
    let _e1425 = previous[(0u + 16u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 16u)] = _e1425;
    let _e1434 = previous[(0u + 17u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 17u)] = _e1434;
    let _e1443 = previous[(0u + 18u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 18u)] = _e1443;
    let _e1452 = previous[(0u + 19u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 19u)] = _e1452;
    let _e1461 = previous[(0u + 20u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 20u)] = _e1461;
    let _e1470 = previous[(0u + 21u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 21u)] = _e1470;
    let _e1479 = previous[(0u + 22u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 22u)] = _e1479;
    let _e1488 = previous[(0u + 23u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 23u)] = _e1488;
    let _e1497 = previous[(0u + 24u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 24u)] = _e1497;
    let _e1506 = previous[(0u + 25u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 25u)] = _e1506;
    let _e1515 = previous[(0u + 26u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 26u)] = _e1515;
    let _e1524 = previous[(0u + 27u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 27u)] = _e1524;
    let _e1533 = previous[(0u + 28u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 28u)] = _e1533;
    let _e1542 = previous[(0u + 29u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 29u)] = _e1542;
    let _e1551 = previous[(0u + 30u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 30u)] = _e1551;
    let _e1560 = previous[(0u + 31u)];
    _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 31u)] = _e1560;
    let _e1569 = previous[(0u + 63u)];
    let _e1574 = previous[(0u + 64u)];
    let _e1579 = previous[(0u + 62u)];
    if (_e1579 == 0u) {
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail_head_u002e_sroa_u002e_0_u002e_0_ = _e1574;
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail_count_u002e_sroa_u002e_0_u002e_0_ = _e1569;
    } else {
        let _e1585 = (_e1574 + 1u);
        let _e1589 = select(0u, _e1585, (_e1585 < 8u));
        let _e1594 = (0u + ((_e1589 << 4u) / 4u));
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[_e1594] = bitcast<u32>(_e1271);
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(_e1594 + 1u)] = bitcast<u32>(_e1272);
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(_e1594 + 2u)] = bitcast<u32>(_e1273);
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(_e1594 + 3u)] = bitcast<u32>(_e1280);
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail_head_u002e_sroa_u002e_0_u002e_0_ = _e1589;
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail_count_u002e_sroa_u002e_0_u002e_0_ = (_e1569 + select(0u, 1u, (_e1569 < _e1579)));
    }
    let _e1621 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail_head_u002e_sroa_u002e_0_u002e_0_;
    let _e1623 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail_count_u002e_sroa_u002e_0_u002e_0_;
    let _e1628 = previous[(0u + 45u)];
    let _e1634 = previous[(0u + 46u)];
    let _e1640 = previous[(0u + 47u)];
    let _e1646 = previous[(0u + 48u)];
    let _e1652 = previous[(0u + 49u)];
    let _e1658 = previous[(0u + 50u)];
    let _e1664 = previous[(0u + 51u)];
    let _e1670 = previous[(0u + 52u)];
    let _e1676 = previous[(0u + 53u)];
    let _e1682 = previous[(0u + 54u)];
    let _e1688 = previous[(0u + 55u)];
    let _e1694 = previous[(0u + 56u)];
    let _e1699 = step_[(0u + 16u)];
    let _e1705 = step_[(0u + 17u)];
    let _e1711 = step_[(0u + 18u)];
    let _e1717 = step_[(0u + 19u)];
    let _e1723 = step_[(0u + 20u)];
    let _e1729 = step_[(0u + 21u)];
    let _e1741 = previous[(0u + 58u)];
    let _e1747 = previous[(0u + 59u)];
    let _e1753 = previous[(0u + 60u)];
    let _e1759 = previous[(0u + 61u)];
    let _e1760 = bitcast<f32>(_e1759);
    let _e1770 = previous[(0u + 32u)];
    let _e1776 = previous[(0u + 33u)];
    let _e1777 = bitcast<f32>(_e1776);
    let _e1782 = previous[(0u + 34u)];
    let _e1783 = bitcast<f32>(_e1782);
    let _e1788 = previous[(0u + 35u)];
    let _e1789 = bitcast<f32>(_e1788);
    let _e1794 = previous[(0u + 36u)];
    let _e1800 = previous[(0u + 37u)];
    if !((_e1783 <= 1f)) {
        let _e1806 = (_e1694 ^ 1603805692u);
        let _e1811 = (((_e1806 >> 16u) ^ _e1806) * 2146121005u);
        let _e1816 = (((_e1811 >> 15u) ^ _e1811) * 2221713035u);
        let _e1826 = ((f32(((_e1816 >> 24u) ^ (_e1816 >> 8u))) * 0.000000059604645f) + (_e1280 * _e1777));
        if (_e1789 == 1f) {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_cursor_u002e_sink = _e1826;
        } else {
            _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_cursor_u002e_sink = (_e1783 * fract((_e1826 / _e1783)));
        }
        let _e1835 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_cursor_u002e_sink;
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_72_u002e_sroa_u002e_0_u002e_0_ = min(floor(_e1835), (_e1783 + -1f));
    } else {
        _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_72_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1770);
    }
    let _e1843 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_72_u002e_sroa_u002e_0_u002e_0_;
    next[(0u + 38u)] = bitcast<u32>(_e1271);
    next[(0u + 39u)] = bitcast<u32>(_e1272);
    next[(0u + 40u)] = bitcast<u32>(_e1273);
    next[(0u + 41u)] = bitcast<u32>(_e1247);
    next[(0u + 42u)] = bitcast<u32>(_e1257);
    next[(0u + 43u)] = bitcast<u32>(_e1267);
    next[(0u + 44u)] = bitcast<u32>(_e1280);
    next[(0u + 45u)] = bitcast<u32>(bitcast<f32>(_e1628));
    next[(0u + 46u)] = bitcast<u32>(bitcast<f32>(_e1634));
    next[(0u + 47u)] = bitcast<u32>(bitcast<f32>(_e1640));
    next[(0u + 48u)] = bitcast<u32>(bitcast<f32>(_e1646));
    next[(0u + 49u)] = bitcast<u32>(bitcast<f32>(_e1652));
    next[(0u + 50u)] = bitcast<u32>(bitcast<f32>(_e1658));
    next[(0u + 51u)] = bitcast<u32>(bitcast<f32>(_e1664));
    next[(0u + 52u)] = bitcast<u32>(bitcast<f32>(_e1670));
    next[(0u + 53u)] = bitcast<u32>(bitcast<f32>(_e1676));
    next[(0u + 54u)] = bitcast<u32>(bitcast<f32>(_e1682));
    next[(0u + 55u)] = bitcast<u32>(bitcast<f32>(_e1688));
    next[(0u + 56u)] = _e1694;
    next[(0u + 57u)] = bitcast<u32>(-(dot(vec3<f32>((_e1271 - bitcast<f32>(_e1699)), (_e1272 - bitcast<f32>(_e1705)), (_e1273 - bitcast<f32>(_e1711))), vec3<f32>(bitcast<f32>(_e1717), bitcast<f32>(_e1723), bitcast<f32>(_e1729)))));
    next[(0u + 58u)] = bitcast<u32>(bitcast<f32>(_e1741));
    next[(0u + 59u)] = bitcast<u32>(bitcast<f32>(_e1747));
    next[(0u + 60u)] = bitcast<u32>((fract(((bitcast<f32>(_e1753) + (_e1243 * _e1760)) / 6.2831855f)) * 6.2831855f));
    next[(0u + 61u)] = bitcast<u32>(_e1760);
    next[(0u + 32u)] = bitcast<u32>(_e1843);
    next[(0u + 33u)] = bitcast<u32>(_e1777);
    next[(0u + 34u)] = bitcast<u32>(_e1783);
    next[(0u + 35u)] = bitcast<u32>(_e1789);
    next[(0u + 36u)] = bitcast<u32>(bitcast<f32>(_e1794));
    next[(0u + 37u)] = bitcast<u32>(bitcast<f32>(_e1800));
    next[(0u + 62u)] = _e1579;
    next[(0u + 63u)] = _e1623;
    next[(0u + 64u)] = _e1621;
    let _e2010 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[0u];
    next[0u] = _e2010;
    let _e2017 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 1u)];
    next[(0u + 1u)] = _e2017;
    let _e2026 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 2u)];
    next[(0u + 2u)] = _e2026;
    let _e2035 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 3u)];
    next[(0u + 3u)] = _e2035;
    let _e2044 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 4u)];
    next[(0u + 4u)] = _e2044;
    let _e2053 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 5u)];
    next[(0u + 5u)] = _e2053;
    let _e2062 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 6u)];
    next[(0u + 6u)] = _e2062;
    let _e2071 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 7u)];
    next[(0u + 7u)] = _e2071;
    let _e2080 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 8u)];
    next[(0u + 8u)] = _e2080;
    let _e2089 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 9u)];
    next[(0u + 9u)] = _e2089;
    let _e2098 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 10u)];
    next[(0u + 10u)] = _e2098;
    let _e2107 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 11u)];
    next[(0u + 11u)] = _e2107;
    let _e2116 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 12u)];
    next[(0u + 12u)] = _e2116;
    let _e2125 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 13u)];
    next[(0u + 13u)] = _e2125;
    let _e2134 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 14u)];
    next[(0u + 14u)] = _e2134;
    let _e2143 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 15u)];
    next[(0u + 15u)] = _e2143;
    let _e2152 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 16u)];
    next[(0u + 16u)] = _e2152;
    let _e2161 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 17u)];
    next[(0u + 17u)] = _e2161;
    let _e2170 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 18u)];
    next[(0u + 18u)] = _e2170;
    let _e2179 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 19u)];
    next[(0u + 19u)] = _e2179;
    let _e2188 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 20u)];
    next[(0u + 20u)] = _e2188;
    let _e2197 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 21u)];
    next[(0u + 21u)] = _e2197;
    let _e2206 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 22u)];
    next[(0u + 22u)] = _e2206;
    let _e2215 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 23u)];
    next[(0u + 23u)] = _e2215;
    let _e2224 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 24u)];
    next[(0u + 24u)] = _e2224;
    let _e2233 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 25u)];
    next[(0u + 25u)] = _e2233;
    let _e2242 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 26u)];
    next[(0u + 26u)] = _e2242;
    let _e2251 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 27u)];
    next[(0u + 27u)] = _e2251;
    let _e2260 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 28u)];
    next[(0u + 28u)] = _e2260;
    let _e2269 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 29u)];
    next[(0u + 29u)] = _e2269;
    let _e2278 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 30u)];
    next[(0u + 30u)] = _e2278;
    let _e2287 = _RNvCs_19ornis_gpu_particles18integrate_particle_u0023_182_u002e_trail[(0u + 31u)];
    next[(0u + 31u)] = _e2287;
    let _e2295 = uniform_struct_0_0_.f23_.x;
    let _e2299 = uniform_struct_0_0_.f23_.y;
    let _e2303 = uniform_struct_0_0_.f23_.z;
    if (_e2295 == 0f) {
        let _e2312 = next[0u];
        collided[0u] = _e2312;
        let _e2319 = next[(0u + 1u)];
        collided[(0u + 1u)] = _e2319;
        let _e2328 = next[(0u + 2u)];
        collided[(0u + 2u)] = _e2328;
        let _e2337 = next[(0u + 3u)];
        collided[(0u + 3u)] = _e2337;
        let _e2346 = next[(0u + 4u)];
        collided[(0u + 4u)] = _e2346;
        let _e2355 = next[(0u + 5u)];
        collided[(0u + 5u)] = _e2355;
        let _e2364 = next[(0u + 6u)];
        collided[(0u + 6u)] = _e2364;
        let _e2373 = next[(0u + 7u)];
        collided[(0u + 7u)] = _e2373;
        let _e2382 = next[(0u + 8u)];
        collided[(0u + 8u)] = _e2382;
        let _e2391 = next[(0u + 9u)];
        collided[(0u + 9u)] = _e2391;
        let _e2400 = next[(0u + 10u)];
        collided[(0u + 10u)] = _e2400;
        let _e2409 = next[(0u + 11u)];
        collided[(0u + 11u)] = _e2409;
        let _e2418 = next[(0u + 12u)];
        collided[(0u + 12u)] = _e2418;
        let _e2427 = next[(0u + 13u)];
        collided[(0u + 13u)] = _e2427;
        let _e2436 = next[(0u + 14u)];
        collided[(0u + 14u)] = _e2436;
        let _e2445 = next[(0u + 15u)];
        collided[(0u + 15u)] = _e2445;
        let _e2454 = next[(0u + 16u)];
        collided[(0u + 16u)] = _e2454;
        let _e2463 = next[(0u + 17u)];
        collided[(0u + 17u)] = _e2463;
        let _e2472 = next[(0u + 18u)];
        collided[(0u + 18u)] = _e2472;
        let _e2481 = next[(0u + 19u)];
        collided[(0u + 19u)] = _e2481;
        let _e2490 = next[(0u + 20u)];
        collided[(0u + 20u)] = _e2490;
        let _e2499 = next[(0u + 21u)];
        collided[(0u + 21u)] = _e2499;
        let _e2508 = next[(0u + 22u)];
        collided[(0u + 22u)] = _e2508;
        let _e2517 = next[(0u + 23u)];
        collided[(0u + 23u)] = _e2517;
        let _e2526 = next[(0u + 24u)];
        collided[(0u + 24u)] = _e2526;
        let _e2535 = next[(0u + 25u)];
        collided[(0u + 25u)] = _e2535;
        let _e2544 = next[(0u + 26u)];
        collided[(0u + 26u)] = _e2544;
        let _e2553 = next[(0u + 27u)];
        collided[(0u + 27u)] = _e2553;
        let _e2562 = next[(0u + 28u)];
        collided[(0u + 28u)] = _e2562;
        let _e2571 = next[(0u + 29u)];
        collided[(0u + 29u)] = _e2571;
        let _e2580 = next[(0u + 30u)];
        collided[(0u + 30u)] = _e2580;
        let _e2589 = next[(0u + 31u)];
        collided[(0u + 31u)] = _e2589;
        let _e2598 = next[(0u + 32u)];
        collided[(0u + 32u)] = _e2598;
        let _e2607 = next[(0u + 33u)];
        collided[(0u + 33u)] = _e2607;
        let _e2616 = next[(0u + 34u)];
        collided[(0u + 34u)] = _e2616;
        let _e2625 = next[(0u + 35u)];
        collided[(0u + 35u)] = _e2625;
        let _e2634 = next[(0u + 36u)];
        collided[(0u + 36u)] = _e2634;
        let _e2643 = next[(0u + 37u)];
        collided[(0u + 37u)] = _e2643;
        let _e2652 = next[(0u + 38u)];
        collided[(0u + 38u)] = _e2652;
        let _e2661 = next[(0u + 39u)];
        collided[(0u + 39u)] = _e2661;
        let _e2670 = next[(0u + 40u)];
        collided[(0u + 40u)] = _e2670;
        let _e2679 = next[(0u + 41u)];
        collided[(0u + 41u)] = _e2679;
        let _e2688 = next[(0u + 42u)];
        collided[(0u + 42u)] = _e2688;
        let _e2697 = next[(0u + 43u)];
        collided[(0u + 43u)] = _e2697;
        let _e2706 = next[(0u + 44u)];
        collided[(0u + 44u)] = _e2706;
        let _e2715 = next[(0u + 45u)];
        collided[(0u + 45u)] = _e2715;
        let _e2724 = next[(0u + 46u)];
        collided[(0u + 46u)] = _e2724;
        let _e2733 = next[(0u + 47u)];
        collided[(0u + 47u)] = _e2733;
        let _e2742 = next[(0u + 48u)];
        collided[(0u + 48u)] = _e2742;
        let _e2751 = next[(0u + 49u)];
        collided[(0u + 49u)] = _e2751;
        let _e2760 = next[(0u + 50u)];
        collided[(0u + 50u)] = _e2760;
        let _e2769 = next[(0u + 51u)];
        collided[(0u + 51u)] = _e2769;
        let _e2778 = next[(0u + 52u)];
        collided[(0u + 52u)] = _e2778;
        let _e2787 = next[(0u + 53u)];
        collided[(0u + 53u)] = _e2787;
        let _e2796 = next[(0u + 54u)];
        collided[(0u + 54u)] = _e2796;
        let _e2805 = next[(0u + 55u)];
        collided[(0u + 55u)] = _e2805;
        let _e2814 = next[(0u + 56u)];
        collided[(0u + 56u)] = _e2814;
        let _e2823 = next[(0u + 57u)];
        collided[(0u + 57u)] = _e2823;
        let _e2832 = next[(0u + 58u)];
        collided[(0u + 58u)] = _e2832;
        let _e2841 = next[(0u + 59u)];
        collided[(0u + 59u)] = _e2841;
        let _e2850 = next[(0u + 60u)];
        collided[(0u + 60u)] = _e2850;
        let _e2859 = next[(0u + 61u)];
        collided[(0u + 61u)] = _e2859;
        let _e2868 = next[(0u + 62u)];
        collided[(0u + 62u)] = _e2868;
        let _e2877 = next[(0u + 63u)];
        collided[(0u + 63u)] = _e2877;
        let _e2886 = next[(0u + 64u)];
        collided[(0u + 64u)] = _e2886;
    } else {
        let _e2895 = next[(0u + 38u)];
        let _e2896 = bitcast<f32>(_e2895);
        let _e2901 = next[(0u + 39u)];
        let _e2902 = bitcast<f32>(_e2901);
        let _e2907 = next[(0u + 40u)];
        let _e2908 = bitcast<f32>(_e2907);
        let _e2912 = uniform_struct_0_0_.f11_.x;
        let _e2917 = uniform_struct_0_0_.f12_.x;
        let _e2923 = uniform_struct_0_0_.f13_.x;
        let _e2929 = uniform_struct_0_0_.f14_.x;
        let _e2934 = uniform_struct_0_0_.f11_.y;
        let _e2939 = uniform_struct_0_0_.f12_.y;
        let _e2945 = uniform_struct_0_0_.f13_.y;
        let _e2951 = uniform_struct_0_0_.f14_.y;
        let _e2956 = uniform_struct_0_0_.f11_.w;
        let _e2961 = uniform_struct_0_0_.f12_.w;
        let _e2967 = uniform_struct_0_0_.f13_.w;
        let _e2973 = uniform_struct_0_0_.f14_.w;
        let _e2974 = (_e2973 + (((_e2896 * _e2956) + (_e2902 * _e2961)) + (_e2908 * _e2967)));
        let _e2980 = select(0f, (1f / _e2974), (_e2974 > 0.000001f));
        let _e2981 = ((_e2929 + (((_e2896 * _e2912) + (_e2902 * _e2917)) + (_e2908 * _e2923))) * _e2980);
        let _e2982 = ((_e2951 + (((_e2896 * _e2934) + (_e2902 * _e2939)) + (_e2908 * _e2945))) * _e2980);
        let _e2984 = textureDimensions(tex_0_6_);
        let _e2991 = f32(_e2984.x);
        let _e2992 = (((_e2981 * 0.5f) + 0.5f) * _e2991);
        if ((_e2984.x != 0u) & !((_e2992 <= 0f))) {
            if (_e2992 < _e2991) {
                _0_u002e_sroa_u002e_0_u002e_0_2 = u32(_e2992);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_2 = (_e2984.x + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_2 = 0u;
        }
        let _e3008 = _0_u002e_sroa_u002e_0_u002e_0_2;
        let _e3013 = f32(_e2984.y);
        let _e3014 = ((0.5f - (_e2982 * 0.5f)) * _e3013);
        if ((_e2984.y != 0u) & !((_e3014 <= 0f))) {
            if (_e3014 < _e3013) {
                _0_u002e_sroa_u002e_0_u002e_0_4 = u32(_e3014);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_4 = (_e2984.y + 4294967295u);
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_4 = 0u;
        }
        let _e3030 = _0_u002e_sroa_u002e_0_u002e_0_4;
        if (_e2980 == 0f) {
            _0_u002e_sroa_u002e_0_u002e_0_ = -1f;
        } else {
            let _e3040 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e3008), bitcast<i32>(_e3030)), 0u);
            if !((_e3040 >= 1f)) {
                let _e3047 = uniform_struct_0_0_.f15_.w;
                let _e3052 = uniform_struct_0_0_.f16_.w;
                let _e3058 = uniform_struct_0_0_.f17_.w;
                let _e3064 = uniform_struct_0_0_.f18_.w;
                let _e3065 = (_e3064 + (((_e2981 * _e3047) + (_e2982 * _e3052)) + (_e3040 * _e3058)));
                let _e3069 = select(0.000001f, _e3065, (_e3065 > 0.000001f));
                let _e3073 = uniform_struct_0_0_.f15_.x;
                let _e3078 = uniform_struct_0_0_.f16_.x;
                let _e3084 = uniform_struct_0_0_.f17_.x;
                let _e3090 = uniform_struct_0_0_.f18_.x;
                let _e3096 = uniform_struct_0_0_.f15_.y;
                let _e3101 = uniform_struct_0_0_.f16_.y;
                let _e3107 = uniform_struct_0_0_.f17_.y;
                let _e3113 = uniform_struct_0_0_.f18_.y;
                let _e3119 = uniform_struct_0_0_.f15_.z;
                let _e3124 = uniform_struct_0_0_.f16_.z;
                let _e3130 = uniform_struct_0_0_.f17_.z;
                let _e3136 = uniform_struct_0_0_.f18_.z;
                let _e3142 = uniform_struct_0_0_.f19_.x;
                let _e3146 = uniform_struct_0_0_.f19_.y;
                let _e3150 = uniform_struct_0_0_.f19_.z;
                let _e3154 = uniform_struct_0_0_.f19_.w;
                let _e3158 = uniform_struct_0_0_.f20_.x;
                let _e3162 = uniform_struct_0_0_.f20_.y;
                _0_u002e_sroa_u002e_0_u002e_0_ = dot(vec3<f32>((((_e3090 + (((_e2981 * _e3073) + (_e2982 * _e3078)) + (_e3040 * _e3084))) / _e3069) - _e3142), (((_e3113 + (((_e2981 * _e3096) + (_e2982 * _e3101)) + (_e3040 * _e3107))) / _e3069) - _e3146), (((_e3136 + (((_e2981 * _e3119) + (_e2982 * _e3124)) + (_e3040 * _e3130))) / _e3069) - _e3150)), vec3<f32>(_e3154, _e3158, _e3162));
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = -1f;
            }
        }
        let _e3181 = _0_u002e_sroa_u002e_0_u002e_0_;
        if !((_e3181 <= 0f)) {
            let _e3188 = uniform_struct_0_0_.f19_.x;
            let _e3192 = uniform_struct_0_0_.f19_.y;
            let _e3196 = uniform_struct_0_0_.f19_.z;
            let _e3200 = uniform_struct_0_0_.f19_.w;
            let _e3204 = uniform_struct_0_0_.f20_.x;
            let _e3208 = uniform_struct_0_0_.f20_.y;
            let _e3220 = uniform_struct_0_0_.f19_.x;
            let _e3224 = uniform_struct_0_0_.f19_.y;
            let _e3228 = uniform_struct_0_0_.f19_.z;
            let _e3232 = uniform_struct_0_0_.f19_.w;
            let _e3236 = uniform_struct_0_0_.f20_.x;
            let _e3240 = uniform_struct_0_0_.f20_.y;
            let _e3254 = dot(vec3<f32>((_e2896 - _e3220), (_e2902 - _e3224), (_e2908 - _e3228)), vec3<f32>(_e3232, _e3236, _e3240));
            if !((_e3254 <= _e3181)) {
                if (_e2295 == 1f) {
                    let _e3260 = (0u + 41u);
                    let _e3262 = (0u + 41u);
                    let _e3265 = next[_e3260];
                    collided[_e3262] = _e3265;
                    let _e3272 = next[(_e3260 + 1u)];
                    collided[(_e3262 + 1u)] = _e3272;
                    let _e3281 = next[(_e3260 + 2u)];
                    collided[(_e3262 + 2u)] = _e3281;
                    let _e3290 = next[(0u + 44u)];
                    let _e3291 = bitcast<f32>(_e3290);
                    let _e3296 = next[(0u + 57u)];
                    let _e3302 = next[(0u + 46u)];
                    let _e3308 = next[(0u + 47u)];
                    let _e3314 = next[(0u + 48u)];
                    let _e3320 = next[(0u + 49u)];
                    let _e3326 = next[(0u + 50u)];
                    let _e3332 = next[(0u + 51u)];
                    let _e3338 = next[(0u + 52u)];
                    let _e3344 = next[(0u + 53u)];
                    let _e3350 = next[(0u + 54u)];
                    let _e3356 = next[(0u + 55u)];
                    let _e3362 = next[(0u + 56u)];
                    let _e3367 = next[(0u + 58u)];
                    let _e3373 = next[(0u + 59u)];
                    let _e3379 = next[(0u + 60u)];
                    let _e3385 = next[(0u + 61u)];
                    let _e3388 = (0u + 32u);
                    let _e3390 = (0u + 32u);
                    let _e3393 = next[_e3388];
                    collided[_e3390] = _e3393;
                    let _e3400 = next[(_e3388 + 1u)];
                    collided[(_e3390 + 1u)] = _e3400;
                    let _e3409 = next[(_e3388 + 2u)];
                    collided[(_e3390 + 2u)] = _e3409;
                    let _e3418 = next[(_e3388 + 3u)];
                    collided[(_e3390 + 3u)] = _e3418;
                    let _e3427 = next[(_e3388 + 4u)];
                    collided[(_e3390 + 4u)] = _e3427;
                    let _e3436 = next[(_e3388 + 5u)];
                    collided[(_e3390 + 5u)] = _e3436;
                    let _e3445 = next[(0u + 62u)];
                    let _e3450 = next[(0u + 63u)];
                    let _e3455 = next[(0u + 64u)];
                    collided[(0u + 38u)] = bitcast<u32>(_e2896);
                    collided[(0u + 39u)] = bitcast<u32>(_e2902);
                    collided[(0u + 40u)] = bitcast<u32>(_e2908);
                    collided[(0u + 44u)] = bitcast<u32>(_e3291);
                    collided[(0u + 45u)] = bitcast<u32>(_e3291);
                    collided[(0u + 46u)] = bitcast<u32>(bitcast<f32>(_e3302));
                    collided[(0u + 47u)] = bitcast<u32>(bitcast<f32>(_e3308));
                    collided[(0u + 48u)] = bitcast<u32>(bitcast<f32>(_e3314));
                    collided[(0u + 49u)] = bitcast<u32>(bitcast<f32>(_e3320));
                    collided[(0u + 50u)] = bitcast<u32>(bitcast<f32>(_e3326));
                    collided[(0u + 51u)] = bitcast<u32>(bitcast<f32>(_e3332));
                    collided[(0u + 52u)] = bitcast<u32>(bitcast<f32>(_e3338));
                    collided[(0u + 53u)] = bitcast<u32>(bitcast<f32>(_e3344));
                    collided[(0u + 54u)] = bitcast<u32>(bitcast<f32>(_e3350));
                    collided[(0u + 55u)] = bitcast<u32>(bitcast<f32>(_e3356));
                    collided[(0u + 56u)] = _e3362;
                    collided[(0u + 57u)] = bitcast<u32>(bitcast<f32>(_e3296));
                    collided[(0u + 58u)] = bitcast<u32>(bitcast<f32>(_e3367));
                    collided[(0u + 59u)] = bitcast<u32>(bitcast<f32>(_e3373));
                    collided[(0u + 60u)] = bitcast<u32>(bitcast<f32>(_e3379));
                    collided[(0u + 61u)] = bitcast<u32>(bitcast<f32>(_e3385));
                    collided[(0u + 62u)] = _e3445;
                    collided[(0u + 63u)] = _e3450;
                    collided[(0u + 64u)] = _e3455;
                    let _e3574 = next[0u];
                    collided[0u] = _e3574;
                    let _e3581 = next[(0u + 1u)];
                    collided[(0u + 1u)] = _e3581;
                    let _e3590 = next[(0u + 2u)];
                    collided[(0u + 2u)] = _e3590;
                    let _e3599 = next[(0u + 3u)];
                    collided[(0u + 3u)] = _e3599;
                    let _e3608 = next[(0u + 4u)];
                    collided[(0u + 4u)] = _e3608;
                    let _e3617 = next[(0u + 5u)];
                    collided[(0u + 5u)] = _e3617;
                    let _e3626 = next[(0u + 6u)];
                    collided[(0u + 6u)] = _e3626;
                    let _e3635 = next[(0u + 7u)];
                    collided[(0u + 7u)] = _e3635;
                    let _e3644 = next[(0u + 8u)];
                    collided[(0u + 8u)] = _e3644;
                    let _e3653 = next[(0u + 9u)];
                    collided[(0u + 9u)] = _e3653;
                    let _e3662 = next[(0u + 10u)];
                    collided[(0u + 10u)] = _e3662;
                    let _e3671 = next[(0u + 11u)];
                    collided[(0u + 11u)] = _e3671;
                    let _e3680 = next[(0u + 12u)];
                    collided[(0u + 12u)] = _e3680;
                    let _e3689 = next[(0u + 13u)];
                    collided[(0u + 13u)] = _e3689;
                    let _e3698 = next[(0u + 14u)];
                    collided[(0u + 14u)] = _e3698;
                    let _e3707 = next[(0u + 15u)];
                    collided[(0u + 15u)] = _e3707;
                    let _e3716 = next[(0u + 16u)];
                    collided[(0u + 16u)] = _e3716;
                    let _e3725 = next[(0u + 17u)];
                    collided[(0u + 17u)] = _e3725;
                    let _e3734 = next[(0u + 18u)];
                    collided[(0u + 18u)] = _e3734;
                    let _e3743 = next[(0u + 19u)];
                    collided[(0u + 19u)] = _e3743;
                    let _e3752 = next[(0u + 20u)];
                    collided[(0u + 20u)] = _e3752;
                    let _e3761 = next[(0u + 21u)];
                    collided[(0u + 21u)] = _e3761;
                    let _e3770 = next[(0u + 22u)];
                    collided[(0u + 22u)] = _e3770;
                    let _e3779 = next[(0u + 23u)];
                    collided[(0u + 23u)] = _e3779;
                    let _e3788 = next[(0u + 24u)];
                    collided[(0u + 24u)] = _e3788;
                    let _e3797 = next[(0u + 25u)];
                    collided[(0u + 25u)] = _e3797;
                    let _e3806 = next[(0u + 26u)];
                    collided[(0u + 26u)] = _e3806;
                    let _e3815 = next[(0u + 27u)];
                    collided[(0u + 27u)] = _e3815;
                    let _e3824 = next[(0u + 28u)];
                    collided[(0u + 28u)] = _e3824;
                    let _e3833 = next[(0u + 29u)];
                    collided[(0u + 29u)] = _e3833;
                    let _e3842 = next[(0u + 30u)];
                    collided[(0u + 30u)] = _e3842;
                    let _e3851 = next[(0u + 31u)];
                    collided[(0u + 31u)] = _e3851;
                } else {
                    let _e3871 = uniform_struct_0_0_.f19_.w;
                    let _e3875 = uniform_struct_0_0_.f20_.x;
                    let _e3879 = uniform_struct_0_0_.f20_.y;
                    let _e3891 = uniform_struct_0_0_.f11_.x;
                    let _e3896 = uniform_struct_0_0_.f12_.x;
                    let _e3902 = uniform_struct_0_0_.f13_.x;
                    let _e3908 = uniform_struct_0_0_.f14_.x;
                    let _e3913 = uniform_struct_0_0_.f11_.y;
                    let _e3918 = uniform_struct_0_0_.f12_.y;
                    let _e3924 = uniform_struct_0_0_.f13_.y;
                    let _e3930 = uniform_struct_0_0_.f14_.y;
                    let _e3935 = uniform_struct_0_0_.f11_.w;
                    let _e3940 = uniform_struct_0_0_.f12_.w;
                    let _e3946 = uniform_struct_0_0_.f13_.w;
                    let _e3952 = uniform_struct_0_0_.f14_.w;
                    let _e3953 = (_e3952 + (((_e2896 * _e3935) + (_e2902 * _e3940)) + (_e2908 * _e3946)));
                    let _e3959 = select(0f, (1f / _e3953), (_e3953 > 0.000001f));
                    let _e3963 = textureDimensions(tex_0_6_);
                    let _e3970 = f32(_e3963.x);
                    let _e3971 = (((((_e3908 + (((_e2896 * _e3891) + (_e2902 * _e3896)) + (_e2908 * _e3902))) * _e3959) * 0.5f) + 0.5f) * _e3970);
                    if ((_e3963.x != 0u) & !((_e3971 <= 0f))) {
                        if (_e3971 < _e3970) {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = u32(_e3971);
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_1 = (_e3963.x + 4294967295u);
                        }
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                    }
                    let _e3987 = _0_u002e_sroa_u002e_0_u002e_0_1;
                    let _e3992 = f32(_e3963.y);
                    let _e3993 = ((0.5f - (((_e3930 + (((_e2896 * _e3913) + (_e2902 * _e3918)) + (_e2908 * _e3924))) * _e3959) * 0.5f)) * _e3992);
                    if ((_e3963.y != 0u) & !((_e3993 <= 0f))) {
                        if (_e3993 < _e3992) {
                            _0_u002e_sroa_u002e_0_u002e_0_3 = u32(_e3993);
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_3 = (_e3963.y + 4294967295u);
                        }
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                    }
                    let _e4009 = _0_u002e_sroa_u002e_0_u002e_0_3;
                    if (_e3959 == 0f) {
                        recovered_u002e_sroa_u002e_0_u002e_1_ = _e3871;
                        recovered_u002e_sroa_u002e_9_u002e_1_ = _e3875;
                        recovered_u002e_sroa_u002e_11_u002e_1_ = _e3879;
                    } else {
                        let _e4016 = textureDimensions(tex_0_6_);
                        let _e4023 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e3987), bitcast<i32>(_e4009)), 0u);
                        if !((_e4023 >= 1f)) {
                            let _e4027 = f32(_e3987);
                            let _e4032 = u32(max((_e4027 + -1f), 0f));
                            let _e4039 = u32(min((_e4027 + 1f), (f32(_e4016.x) + -1f)));
                            let _e4040 = f32(_e4009);
                            let _e4045 = u32(max((_e4040 + -1f), 0f));
                            let _e4052 = u32(min((_e4040 + 1f), (f32(_e4016.y) + -1f)));
                            let _e4058 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e4032), bitcast<i32>(_e4009)), 0u);
                            let _e4063 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e4039), bitcast<i32>(_e4009)), 0u);
                            let _e4070 = !((_e4058 < 1f));
                            if (_e4070 | !((_e4063 < 1f))) {
                                low_raw_u002e_sroa_u002e_0_u002e_1_1 = select(_e4058, _e4063, _e4070);
                                low_u002e_sroa_u002e_0_u002e_2_1 = select(_e4032, _e4039, _e4070);
                            } else {
                                let _e4079 = (abs((_e4058 - _e4023)) < abs((_e4063 - _e4023)));
                                let _e4080 = select(_e4039, _e4032, _e4079);
                                if _e4079 {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e4058;
                                    low_u002e_sroa_u002e_0_u002e_2_1 = _e4080;
                                } else {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_1 = _e4063;
                                    low_u002e_sroa_u002e_0_u002e_2_1 = _e4080;
                                }
                            }
                            let _e4086 = low_raw_u002e_sroa_u002e_0_u002e_1_1;
                            let _e4088 = low_u002e_sroa_u002e_0_u002e_2_1;
                            let _e4093 = select(0f, 1f, (_e4086 < 1f));
                            let _e4099 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e3987), bitcast<i32>(_e4045)), 0u);
                            let _e4104 = textureLoad(tex_0_6_, vec2<i32>(bitcast<i32>(_e3987), bitcast<i32>(_e4052)), 0u);
                            let _e4111 = !((_e4099 < 1f));
                            if (_e4111 | !((_e4104 < 1f))) {
                                low_raw_u002e_sroa_u002e_0_u002e_1_ = select(_e4099, _e4104, _e4111);
                                low_u002e_sroa_u002e_0_u002e_2_ = select(_e4045, _e4052, _e4111);
                            } else {
                                let _e4120 = (abs((_e4099 - _e4023)) < abs((_e4104 - _e4023)));
                                let _e4121 = select(_e4052, _e4045, _e4120);
                                if _e4120 {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_ = _e4099;
                                    low_u002e_sroa_u002e_0_u002e_2_ = _e4121;
                                } else {
                                    low_raw_u002e_sroa_u002e_0_u002e_1_ = _e4104;
                                    low_u002e_sroa_u002e_0_u002e_2_ = _e4121;
                                }
                            }
                            let _e4127 = low_raw_u002e_sroa_u002e_0_u002e_1_;
                            let _e4129 = low_u002e_sroa_u002e_0_u002e_2_;
                            let _e4134 = select(0f, 1f, (_e4127 < 1f));
                            let _e4136 = textureDimensions(tex_0_6_);
                            let _e4144 = (_e4027 + 0.5f);
                            let _e4149 = (((_e4144 / f32(bitcast<i32>(_e4136.x))) * 2f) + -1f);
                            let _e4151 = (_e4040 + 0.5f);
                            let _e4156 = (1f - ((_e4151 / f32(bitcast<i32>(_e4136.y))) * 2f));
                            let _e4160 = uniform_struct_0_0_.f15_.w;
                            let _e4165 = uniform_struct_0_0_.f16_.w;
                            let _e4171 = uniform_struct_0_0_.f17_.w;
                            let _e4177 = uniform_struct_0_0_.f18_.w;
                            let _e4178 = (_e4177 + ((_e4023 * _e4171) + ((_e4160 * _e4149) + (_e4165 * _e4156))));
                            let _e4182 = select(0.000001f, _e4178, (_e4178 > 0.000001f));
                            let _e4186 = uniform_struct_0_0_.f15_.x;
                            let _e4191 = uniform_struct_0_0_.f16_.x;
                            let _e4197 = uniform_struct_0_0_.f17_.x;
                            let _e4203 = uniform_struct_0_0_.f18_.x;
                            let _e4205 = ((_e4203 + (((_e4149 * _e4186) + (_e4156 * _e4191)) + (_e4023 * _e4197))) / _e4182);
                            let _e4209 = uniform_struct_0_0_.f15_.y;
                            let _e4214 = uniform_struct_0_0_.f16_.y;
                            let _e4220 = uniform_struct_0_0_.f17_.y;
                            let _e4226 = uniform_struct_0_0_.f18_.y;
                            let _e4228 = ((_e4226 + (((_e4149 * _e4209) + (_e4156 * _e4214)) + (_e4023 * _e4220))) / _e4182);
                            let _e4232 = uniform_struct_0_0_.f15_.z;
                            let _e4237 = uniform_struct_0_0_.f16_.z;
                            let _e4243 = uniform_struct_0_0_.f17_.z;
                            let _e4249 = uniform_struct_0_0_.f18_.z;
                            let _e4251 = ((_e4249 + (((_e4149 * _e4232) + (_e4156 * _e4237)) + (_e4023 * _e4243))) / _e4182);
                            let _e4265 = ((((f32(_e4088) + 0.5f) / f32(bitcast<i32>(_e4136.x))) * 2f) + -1f);
                            let _e4270 = (1f - ((_e4151 / f32(bitcast<i32>(_e4136.y))) * 2f));
                            let _e4274 = uniform_struct_0_0_.f15_.w;
                            let _e4279 = uniform_struct_0_0_.f16_.w;
                            let _e4285 = uniform_struct_0_0_.f17_.w;
                            let _e4291 = uniform_struct_0_0_.f18_.w;
                            let _e4292 = (_e4291 + ((_e4086 * _e4285) + ((_e4274 * _e4265) + (_e4279 * _e4270))));
                            let _e4296 = select(0.000001f, _e4292, (_e4292 > 0.000001f));
                            let _e4300 = uniform_struct_0_0_.f15_.x;
                            let _e4305 = uniform_struct_0_0_.f16_.x;
                            let _e4311 = uniform_struct_0_0_.f17_.x;
                            let _e4317 = uniform_struct_0_0_.f18_.x;
                            let _e4323 = uniform_struct_0_0_.f15_.y;
                            let _e4328 = uniform_struct_0_0_.f16_.y;
                            let _e4334 = uniform_struct_0_0_.f17_.y;
                            let _e4340 = uniform_struct_0_0_.f18_.y;
                            let _e4346 = uniform_struct_0_0_.f15_.z;
                            let _e4351 = uniform_struct_0_0_.f16_.z;
                            let _e4357 = uniform_struct_0_0_.f17_.z;
                            let _e4363 = uniform_struct_0_0_.f18_.z;
                            let _e4376 = (((_e4144 / f32(bitcast<i32>(_e4136.x))) * 2f) + -1f);
                            let _e4384 = (1f - (((f32(_e4129) + 0.5f) / f32(bitcast<i32>(_e4136.y))) * 2f));
                            let _e4388 = uniform_struct_0_0_.f15_.w;
                            let _e4393 = uniform_struct_0_0_.f16_.w;
                            let _e4399 = uniform_struct_0_0_.f17_.w;
                            let _e4405 = uniform_struct_0_0_.f18_.w;
                            let _e4406 = (_e4405 + ((_e4127 * _e4399) + ((_e4388 * _e4376) + (_e4393 * _e4384))));
                            let _e4410 = select(0.000001f, _e4406, (_e4406 > 0.000001f));
                            let _e4414 = uniform_struct_0_0_.f15_.x;
                            let _e4419 = uniform_struct_0_0_.f16_.x;
                            let _e4425 = uniform_struct_0_0_.f17_.x;
                            let _e4431 = uniform_struct_0_0_.f18_.x;
                            let _e4437 = uniform_struct_0_0_.f15_.y;
                            let _e4442 = uniform_struct_0_0_.f16_.y;
                            let _e4448 = uniform_struct_0_0_.f17_.y;
                            let _e4454 = uniform_struct_0_0_.f18_.y;
                            let _e4460 = uniform_struct_0_0_.f15_.z;
                            let _e4465 = uniform_struct_0_0_.f16_.z;
                            let _e4471 = uniform_struct_0_0_.f17_.z;
                            let _e4477 = uniform_struct_0_0_.f18_.z;
                            let _e4483 = (_e4093 * (((_e4317 + (((_e4265 * _e4300) + (_e4270 * _e4305)) + (_e4086 * _e4311))) / _e4296) - _e4205));
                            let _e4484 = (_e4093 * (((_e4340 + (((_e4265 * _e4323) + (_e4270 * _e4328)) + (_e4086 * _e4334))) / _e4296) - _e4228));
                            let _e4485 = (_e4093 * (((_e4363 + (((_e4265 * _e4346) + (_e4270 * _e4351)) + (_e4086 * _e4357))) / _e4296) - _e4251));
                            let _e4489 = (_e4134 * (((_e4431 + (((_e4376 * _e4414) + (_e4384 * _e4419)) + (_e4127 * _e4425))) / _e4410) - _e4205));
                            let _e4490 = (_e4134 * (((_e4454 + (((_e4376 * _e4437) + (_e4384 * _e4442)) + (_e4127 * _e4448))) / _e4410) - _e4228));
                            let _e4491 = (_e4134 * (((_e4477 + (((_e4376 * _e4460) + (_e4384 * _e4465)) + (_e4127 * _e4471))) / _e4410) - _e4251));
                            let _e4508 = (((cross(vec3<f32>(_e4483, _e4484, _e4485), vec3<f32>(_e4489, _e4490, _e4491)).x * cross(vec3<f32>(_e4483, _e4484, _e4485), vec3<f32>(_e4489, _e4490, _e4491)).x) + (cross(vec3<f32>(_e4483, _e4484, _e4485), vec3<f32>(_e4489, _e4490, _e4491)).y * cross(vec3<f32>(_e4483, _e4484, _e4485), vec3<f32>(_e4489, _e4490, _e4491)).y)) + (cross(vec3<f32>(_e4483, _e4484, _e4485), vec3<f32>(_e4489, _e4490, _e4491)).z * cross(vec3<f32>(_e4483, _e4484, _e4485), vec3<f32>(_e4489, _e4490, _e4491)).z));
                            if (_e4508 > 0.000000000000000000000000000001f) {
                                let _e4513 = (1f / sqrt(_e4508));
                                recovered_u002e_sroa_u002e_0_u002e_1_ = (cross(vec3<f32>(_e4483, _e4484, _e4485), vec3<f32>(_e4489, _e4490, _e4491)).x * _e4513);
                                recovered_u002e_sroa_u002e_9_u002e_1_ = (cross(vec3<f32>(_e4483, _e4484, _e4485), vec3<f32>(_e4489, _e4490, _e4491)).y * _e4513);
                                recovered_u002e_sroa_u002e_11_u002e_1_ = (cross(vec3<f32>(_e4483, _e4484, _e4485), vec3<f32>(_e4489, _e4490, _e4491)).z * _e4513);
                            } else {
                                recovered_u002e_sroa_u002e_0_u002e_1_ = _e3871;
                                recovered_u002e_sroa_u002e_9_u002e_1_ = _e3875;
                                recovered_u002e_sroa_u002e_11_u002e_1_ = _e3879;
                            }
                        } else {
                            recovered_u002e_sroa_u002e_0_u002e_1_ = _e3871;
                            recovered_u002e_sroa_u002e_9_u002e_1_ = _e3875;
                            recovered_u002e_sroa_u002e_11_u002e_1_ = _e3879;
                        }
                    }
                    let _e4527 = recovered_u002e_sroa_u002e_0_u002e_1_;
                    let _e4529 = recovered_u002e_sroa_u002e_9_u002e_1_;
                    let _e4531 = recovered_u002e_sroa_u002e_11_u002e_1_;
                    let _e4536 = (dot(vec3<f32>(_e4527, _e4529, _e4531), vec3<f32>(_e3200, _e3204, _e3208)) > 0f);
                    let _e4540 = select(_e4527, -(_e4527), _e4536);
                    let _e4541 = select(_e4529, -(_e4529), _e4536);
                    let _e4542 = select(_e4531, -(_e4531), _e4536);
                    let _e4547 = ((_e3254 - _e3181) * dot(vec3<f32>(_e3200, _e3204, _e3208), vec3<f32>(_e4540, _e4541, _e4542)));
                    let _e4552 = select(0f, -(_e4547), (_e4547 < 0f));
                    let _e4556 = select(1f, _e4552, (_e4552 < 1f));
                    let _e4560 = (_e2896 + (_e4540 * _e4556));
                    let _e4561 = (_e2902 + (_e4541 * _e4556));
                    let _e4562 = (_e2908 + (_e4542 * _e4556));
                    let _e4567 = next[(0u + 41u)];
                    let _e4568 = bitcast<f32>(_e4567);
                    let _e4573 = next[(0u + 42u)];
                    let _e4574 = bitcast<f32>(_e4573);
                    let _e4579 = next[(0u + 43u)];
                    let _e4580 = bitcast<f32>(_e4579);
                    let _e4583 = dot(vec3<f32>(_e4568, _e4574, _e4580), vec3<f32>(_e4540, _e4541, _e4542));
                    let _e4595 = (1f - _e2303);
                    let _e4599 = (_e2299 * select(0f, _e4583, (_e4583 < 0f)));
                    let _e4610 = next[(0u + 45u)];
                    let _e4623 = next[(0u + 44u)];
                    let _e4629 = next[(0u + 46u)];
                    let _e4635 = next[(0u + 47u)];
                    let _e4641 = next[(0u + 48u)];
                    let _e4647 = next[(0u + 49u)];
                    let _e4653 = next[(0u + 50u)];
                    let _e4659 = next[(0u + 51u)];
                    let _e4665 = next[(0u + 52u)];
                    let _e4671 = next[(0u + 53u)];
                    let _e4677 = next[(0u + 54u)];
                    let _e4683 = next[(0u + 55u)];
                    let _e4689 = next[(0u + 56u)];
                    let _e4694 = next[(0u + 58u)];
                    let _e4700 = next[(0u + 59u)];
                    let _e4706 = next[(0u + 60u)];
                    let _e4712 = next[(0u + 61u)];
                    let _e4715 = (0u + 32u);
                    let _e4717 = (0u + 32u);
                    let _e4720 = next[_e4715];
                    collided[_e4717] = _e4720;
                    let _e4727 = next[(_e4715 + 1u)];
                    collided[(_e4717 + 1u)] = _e4727;
                    let _e4736 = next[(_e4715 + 2u)];
                    collided[(_e4717 + 2u)] = _e4736;
                    let _e4745 = next[(_e4715 + 3u)];
                    collided[(_e4717 + 3u)] = _e4745;
                    let _e4754 = next[(_e4715 + 4u)];
                    collided[(_e4717 + 4u)] = _e4754;
                    let _e4763 = next[(_e4715 + 5u)];
                    collided[(_e4717 + 5u)] = _e4763;
                    let _e4772 = next[(0u + 62u)];
                    let _e4777 = next[(0u + 63u)];
                    let _e4782 = next[(0u + 64u)];
                    collided[(0u + 38u)] = bitcast<u32>(_e4560);
                    collided[(0u + 39u)] = bitcast<u32>(_e4561);
                    collided[(0u + 40u)] = bitcast<u32>(_e4562);
                    collided[(0u + 41u)] = bitcast<u32>(((_e4595 * (_e4568 - (_e4540 * _e4583))) - (_e4540 * _e4599)));
                    collided[(0u + 42u)] = bitcast<u32>(((_e4595 * (_e4574 - (_e4541 * _e4583))) - (_e4541 * _e4599)));
                    collided[(0u + 43u)] = bitcast<u32>(((_e4595 * (_e4580 - (_e4542 * _e4583))) - (_e4542 * _e4599)));
                    collided[(0u + 44u)] = bitcast<u32>(bitcast<f32>(_e4623));
                    collided[(0u + 45u)] = bitcast<u32>(bitcast<f32>(_e4610));
                    collided[(0u + 46u)] = bitcast<u32>(bitcast<f32>(_e4629));
                    collided[(0u + 47u)] = bitcast<u32>(bitcast<f32>(_e4635));
                    collided[(0u + 48u)] = bitcast<u32>(bitcast<f32>(_e4641));
                    collided[(0u + 49u)] = bitcast<u32>(bitcast<f32>(_e4647));
                    collided[(0u + 50u)] = bitcast<u32>(bitcast<f32>(_e4653));
                    collided[(0u + 51u)] = bitcast<u32>(bitcast<f32>(_e4659));
                    collided[(0u + 52u)] = bitcast<u32>(bitcast<f32>(_e4665));
                    collided[(0u + 53u)] = bitcast<u32>(bitcast<f32>(_e4671));
                    collided[(0u + 54u)] = bitcast<u32>(bitcast<f32>(_e4677));
                    collided[(0u + 55u)] = bitcast<u32>(bitcast<f32>(_e4683));
                    collided[(0u + 56u)] = _e4689;
                    collided[(0u + 57u)] = bitcast<u32>(-(dot(vec3<f32>((_e4560 - _e3188), (_e4561 - _e3192), (_e4562 - _e3196)), vec3<f32>(_e3200, _e3204, _e3208))));
                    collided[(0u + 58u)] = bitcast<u32>(bitcast<f32>(_e4694));
                    collided[(0u + 59u)] = bitcast<u32>(bitcast<f32>(_e4700));
                    collided[(0u + 60u)] = bitcast<u32>(bitcast<f32>(_e4706));
                    collided[(0u + 61u)] = bitcast<u32>(bitcast<f32>(_e4712));
                    collided[(0u + 62u)] = _e4772;
                    collided[(0u + 63u)] = _e4777;
                    collided[(0u + 64u)] = _e4782;
                    let _e4916 = next[0u];
                    collided[0u] = _e4916;
                    let _e4923 = next[(0u + 1u)];
                    collided[(0u + 1u)] = _e4923;
                    let _e4932 = next[(0u + 2u)];
                    collided[(0u + 2u)] = _e4932;
                    let _e4941 = next[(0u + 3u)];
                    collided[(0u + 3u)] = _e4941;
                    let _e4950 = next[(0u + 4u)];
                    collided[(0u + 4u)] = _e4950;
                    let _e4959 = next[(0u + 5u)];
                    collided[(0u + 5u)] = _e4959;
                    let _e4968 = next[(0u + 6u)];
                    collided[(0u + 6u)] = _e4968;
                    let _e4977 = next[(0u + 7u)];
                    collided[(0u + 7u)] = _e4977;
                    let _e4986 = next[(0u + 8u)];
                    collided[(0u + 8u)] = _e4986;
                    let _e4995 = next[(0u + 9u)];
                    collided[(0u + 9u)] = _e4995;
                    let _e5004 = next[(0u + 10u)];
                    collided[(0u + 10u)] = _e5004;
                    let _e5013 = next[(0u + 11u)];
                    collided[(0u + 11u)] = _e5013;
                    let _e5022 = next[(0u + 12u)];
                    collided[(0u + 12u)] = _e5022;
                    let _e5031 = next[(0u + 13u)];
                    collided[(0u + 13u)] = _e5031;
                    let _e5040 = next[(0u + 14u)];
                    collided[(0u + 14u)] = _e5040;
                    let _e5049 = next[(0u + 15u)];
                    collided[(0u + 15u)] = _e5049;
                    let _e5058 = next[(0u + 16u)];
                    collided[(0u + 16u)] = _e5058;
                    let _e5067 = next[(0u + 17u)];
                    collided[(0u + 17u)] = _e5067;
                    let _e5076 = next[(0u + 18u)];
                    collided[(0u + 18u)] = _e5076;
                    let _e5085 = next[(0u + 19u)];
                    collided[(0u + 19u)] = _e5085;
                    let _e5094 = next[(0u + 20u)];
                    collided[(0u + 20u)] = _e5094;
                    let _e5103 = next[(0u + 21u)];
                    collided[(0u + 21u)] = _e5103;
                    let _e5112 = next[(0u + 22u)];
                    collided[(0u + 22u)] = _e5112;
                    let _e5121 = next[(0u + 23u)];
                    collided[(0u + 23u)] = _e5121;
                    let _e5130 = next[(0u + 24u)];
                    collided[(0u + 24u)] = _e5130;
                    let _e5139 = next[(0u + 25u)];
                    collided[(0u + 25u)] = _e5139;
                    let _e5148 = next[(0u + 26u)];
                    collided[(0u + 26u)] = _e5148;
                    let _e5157 = next[(0u + 27u)];
                    collided[(0u + 27u)] = _e5157;
                    let _e5166 = next[(0u + 28u)];
                    collided[(0u + 28u)] = _e5166;
                    let _e5175 = next[(0u + 29u)];
                    collided[(0u + 29u)] = _e5175;
                    let _e5184 = next[(0u + 30u)];
                    collided[(0u + 30u)] = _e5184;
                    let _e5193 = next[(0u + 31u)];
                    collided[(0u + 31u)] = _e5193;
                }
            } else {
                let _e5200 = next[0u];
                collided[0u] = _e5200;
                let _e5207 = next[(0u + 1u)];
                collided[(0u + 1u)] = _e5207;
                let _e5216 = next[(0u + 2u)];
                collided[(0u + 2u)] = _e5216;
                let _e5225 = next[(0u + 3u)];
                collided[(0u + 3u)] = _e5225;
                let _e5234 = next[(0u + 4u)];
                collided[(0u + 4u)] = _e5234;
                let _e5243 = next[(0u + 5u)];
                collided[(0u + 5u)] = _e5243;
                let _e5252 = next[(0u + 6u)];
                collided[(0u + 6u)] = _e5252;
                let _e5261 = next[(0u + 7u)];
                collided[(0u + 7u)] = _e5261;
                let _e5270 = next[(0u + 8u)];
                collided[(0u + 8u)] = _e5270;
                let _e5279 = next[(0u + 9u)];
                collided[(0u + 9u)] = _e5279;
                let _e5288 = next[(0u + 10u)];
                collided[(0u + 10u)] = _e5288;
                let _e5297 = next[(0u + 11u)];
                collided[(0u + 11u)] = _e5297;
                let _e5306 = next[(0u + 12u)];
                collided[(0u + 12u)] = _e5306;
                let _e5315 = next[(0u + 13u)];
                collided[(0u + 13u)] = _e5315;
                let _e5324 = next[(0u + 14u)];
                collided[(0u + 14u)] = _e5324;
                let _e5333 = next[(0u + 15u)];
                collided[(0u + 15u)] = _e5333;
                let _e5342 = next[(0u + 16u)];
                collided[(0u + 16u)] = _e5342;
                let _e5351 = next[(0u + 17u)];
                collided[(0u + 17u)] = _e5351;
                let _e5360 = next[(0u + 18u)];
                collided[(0u + 18u)] = _e5360;
                let _e5369 = next[(0u + 19u)];
                collided[(0u + 19u)] = _e5369;
                let _e5378 = next[(0u + 20u)];
                collided[(0u + 20u)] = _e5378;
                let _e5387 = next[(0u + 21u)];
                collided[(0u + 21u)] = _e5387;
                let _e5396 = next[(0u + 22u)];
                collided[(0u + 22u)] = _e5396;
                let _e5405 = next[(0u + 23u)];
                collided[(0u + 23u)] = _e5405;
                let _e5414 = next[(0u + 24u)];
                collided[(0u + 24u)] = _e5414;
                let _e5423 = next[(0u + 25u)];
                collided[(0u + 25u)] = _e5423;
                let _e5432 = next[(0u + 26u)];
                collided[(0u + 26u)] = _e5432;
                let _e5441 = next[(0u + 27u)];
                collided[(0u + 27u)] = _e5441;
                let _e5450 = next[(0u + 28u)];
                collided[(0u + 28u)] = _e5450;
                let _e5459 = next[(0u + 29u)];
                collided[(0u + 29u)] = _e5459;
                let _e5468 = next[(0u + 30u)];
                collided[(0u + 30u)] = _e5468;
                let _e5477 = next[(0u + 31u)];
                collided[(0u + 31u)] = _e5477;
                let _e5486 = next[(0u + 32u)];
                collided[(0u + 32u)] = _e5486;
                let _e5495 = next[(0u + 33u)];
                collided[(0u + 33u)] = _e5495;
                let _e5504 = next[(0u + 34u)];
                collided[(0u + 34u)] = _e5504;
                let _e5513 = next[(0u + 35u)];
                collided[(0u + 35u)] = _e5513;
                let _e5522 = next[(0u + 36u)];
                collided[(0u + 36u)] = _e5522;
                let _e5531 = next[(0u + 37u)];
                collided[(0u + 37u)] = _e5531;
                let _e5540 = next[(0u + 38u)];
                collided[(0u + 38u)] = _e5540;
                let _e5549 = next[(0u + 39u)];
                collided[(0u + 39u)] = _e5549;
                let _e5558 = next[(0u + 40u)];
                collided[(0u + 40u)] = _e5558;
                let _e5567 = next[(0u + 41u)];
                collided[(0u + 41u)] = _e5567;
                let _e5576 = next[(0u + 42u)];
                collided[(0u + 42u)] = _e5576;
                let _e5585 = next[(0u + 43u)];
                collided[(0u + 43u)] = _e5585;
                let _e5594 = next[(0u + 44u)];
                collided[(0u + 44u)] = _e5594;
                let _e5603 = next[(0u + 45u)];
                collided[(0u + 45u)] = _e5603;
                let _e5612 = next[(0u + 46u)];
                collided[(0u + 46u)] = _e5612;
                let _e5621 = next[(0u + 47u)];
                collided[(0u + 47u)] = _e5621;
                let _e5630 = next[(0u + 48u)];
                collided[(0u + 48u)] = _e5630;
                let _e5639 = next[(0u + 49u)];
                collided[(0u + 49u)] = _e5639;
                let _e5648 = next[(0u + 50u)];
                collided[(0u + 50u)] = _e5648;
                let _e5657 = next[(0u + 51u)];
                collided[(0u + 51u)] = _e5657;
                let _e5666 = next[(0u + 52u)];
                collided[(0u + 52u)] = _e5666;
                let _e5675 = next[(0u + 53u)];
                collided[(0u + 53u)] = _e5675;
                let _e5684 = next[(0u + 54u)];
                collided[(0u + 54u)] = _e5684;
                let _e5693 = next[(0u + 55u)];
                collided[(0u + 55u)] = _e5693;
                let _e5702 = next[(0u + 56u)];
                collided[(0u + 56u)] = _e5702;
                let _e5711 = next[(0u + 57u)];
                collided[(0u + 57u)] = _e5711;
                let _e5720 = next[(0u + 58u)];
                collided[(0u + 58u)] = _e5720;
                let _e5729 = next[(0u + 59u)];
                collided[(0u + 59u)] = _e5729;
                let _e5738 = next[(0u + 60u)];
                collided[(0u + 60u)] = _e5738;
                let _e5747 = next[(0u + 61u)];
                collided[(0u + 61u)] = _e5747;
                let _e5756 = next[(0u + 62u)];
                collided[(0u + 62u)] = _e5756;
                let _e5765 = next[(0u + 63u)];
                collided[(0u + 63u)] = _e5765;
                let _e5774 = next[(0u + 64u)];
                collided[(0u + 64u)] = _e5774;
            }
        } else {
            let _e5781 = next[0u];
            collided[0u] = _e5781;
            let _e5788 = next[(0u + 1u)];
            collided[(0u + 1u)] = _e5788;
            let _e5797 = next[(0u + 2u)];
            collided[(0u + 2u)] = _e5797;
            let _e5806 = next[(0u + 3u)];
            collided[(0u + 3u)] = _e5806;
            let _e5815 = next[(0u + 4u)];
            collided[(0u + 4u)] = _e5815;
            let _e5824 = next[(0u + 5u)];
            collided[(0u + 5u)] = _e5824;
            let _e5833 = next[(0u + 6u)];
            collided[(0u + 6u)] = _e5833;
            let _e5842 = next[(0u + 7u)];
            collided[(0u + 7u)] = _e5842;
            let _e5851 = next[(0u + 8u)];
            collided[(0u + 8u)] = _e5851;
            let _e5860 = next[(0u + 9u)];
            collided[(0u + 9u)] = _e5860;
            let _e5869 = next[(0u + 10u)];
            collided[(0u + 10u)] = _e5869;
            let _e5878 = next[(0u + 11u)];
            collided[(0u + 11u)] = _e5878;
            let _e5887 = next[(0u + 12u)];
            collided[(0u + 12u)] = _e5887;
            let _e5896 = next[(0u + 13u)];
            collided[(0u + 13u)] = _e5896;
            let _e5905 = next[(0u + 14u)];
            collided[(0u + 14u)] = _e5905;
            let _e5914 = next[(0u + 15u)];
            collided[(0u + 15u)] = _e5914;
            let _e5923 = next[(0u + 16u)];
            collided[(0u + 16u)] = _e5923;
            let _e5932 = next[(0u + 17u)];
            collided[(0u + 17u)] = _e5932;
            let _e5941 = next[(0u + 18u)];
            collided[(0u + 18u)] = _e5941;
            let _e5950 = next[(0u + 19u)];
            collided[(0u + 19u)] = _e5950;
            let _e5959 = next[(0u + 20u)];
            collided[(0u + 20u)] = _e5959;
            let _e5968 = next[(0u + 21u)];
            collided[(0u + 21u)] = _e5968;
            let _e5977 = next[(0u + 22u)];
            collided[(0u + 22u)] = _e5977;
            let _e5986 = next[(0u + 23u)];
            collided[(0u + 23u)] = _e5986;
            let _e5995 = next[(0u + 24u)];
            collided[(0u + 24u)] = _e5995;
            let _e6004 = next[(0u + 25u)];
            collided[(0u + 25u)] = _e6004;
            let _e6013 = next[(0u + 26u)];
            collided[(0u + 26u)] = _e6013;
            let _e6022 = next[(0u + 27u)];
            collided[(0u + 27u)] = _e6022;
            let _e6031 = next[(0u + 28u)];
            collided[(0u + 28u)] = _e6031;
            let _e6040 = next[(0u + 29u)];
            collided[(0u + 29u)] = _e6040;
            let _e6049 = next[(0u + 30u)];
            collided[(0u + 30u)] = _e6049;
            let _e6058 = next[(0u + 31u)];
            collided[(0u + 31u)] = _e6058;
            let _e6067 = next[(0u + 32u)];
            collided[(0u + 32u)] = _e6067;
            let _e6076 = next[(0u + 33u)];
            collided[(0u + 33u)] = _e6076;
            let _e6085 = next[(0u + 34u)];
            collided[(0u + 34u)] = _e6085;
            let _e6094 = next[(0u + 35u)];
            collided[(0u + 35u)] = _e6094;
            let _e6103 = next[(0u + 36u)];
            collided[(0u + 36u)] = _e6103;
            let _e6112 = next[(0u + 37u)];
            collided[(0u + 37u)] = _e6112;
            let _e6121 = next[(0u + 38u)];
            collided[(0u + 38u)] = _e6121;
            let _e6130 = next[(0u + 39u)];
            collided[(0u + 39u)] = _e6130;
            let _e6139 = next[(0u + 40u)];
            collided[(0u + 40u)] = _e6139;
            let _e6148 = next[(0u + 41u)];
            collided[(0u + 41u)] = _e6148;
            let _e6157 = next[(0u + 42u)];
            collided[(0u + 42u)] = _e6157;
            let _e6166 = next[(0u + 43u)];
            collided[(0u + 43u)] = _e6166;
            let _e6175 = next[(0u + 44u)];
            collided[(0u + 44u)] = _e6175;
            let _e6184 = next[(0u + 45u)];
            collided[(0u + 45u)] = _e6184;
            let _e6193 = next[(0u + 46u)];
            collided[(0u + 46u)] = _e6193;
            let _e6202 = next[(0u + 47u)];
            collided[(0u + 47u)] = _e6202;
            let _e6211 = next[(0u + 48u)];
            collided[(0u + 48u)] = _e6211;
            let _e6220 = next[(0u + 49u)];
            collided[(0u + 49u)] = _e6220;
            let _e6229 = next[(0u + 50u)];
            collided[(0u + 50u)] = _e6229;
            let _e6238 = next[(0u + 51u)];
            collided[(0u + 51u)] = _e6238;
            let _e6247 = next[(0u + 52u)];
            collided[(0u + 52u)] = _e6247;
            let _e6256 = next[(0u + 53u)];
            collided[(0u + 53u)] = _e6256;
            let _e6265 = next[(0u + 54u)];
            collided[(0u + 54u)] = _e6265;
            let _e6274 = next[(0u + 55u)];
            collided[(0u + 55u)] = _e6274;
            let _e6283 = next[(0u + 56u)];
            collided[(0u + 56u)] = _e6283;
            let _e6292 = next[(0u + 57u)];
            collided[(0u + 57u)] = _e6292;
            let _e6301 = next[(0u + 58u)];
            collided[(0u + 58u)] = _e6301;
            let _e6310 = next[(0u + 59u)];
            collided[(0u + 59u)] = _e6310;
            let _e6319 = next[(0u + 60u)];
            collided[(0u + 60u)] = _e6319;
            let _e6328 = next[(0u + 61u)];
            collided[(0u + 61u)] = _e6328;
            let _e6337 = next[(0u + 62u)];
            collided[(0u + 62u)] = _e6337;
            let _e6346 = next[(0u + 63u)];
            collided[(0u + 63u)] = _e6346;
            let _e6355 = next[(0u + 64u)];
            collided[(0u + 64u)] = _e6355;
        }
    }
    let _e6361 = (0u + 44u);
    let _e6364 = collided[_e6361];
    let _e6367 = (0u + 45u);
    let _e6370 = collided[_e6367];
    if (bitcast<f32>(_e6364) < bitcast<f32>(_e6370)) {
        let _e6380 = uniform_struct_0_0_.f1_.y;
        let _e6393 = atomicAdd((&atomic_storage_0_3_[u32(_e6380)]), 1u);
        if (_e6393 < _e177) {
            let _e6396 = (_e6393 * 65u);
            let _e6401 = collided[(0u + 38u)];
            storage_0_2_[_e6396] = bitcast<f32>(_e6401);
            let _e6411 = collided[(0u + 39u)];
            storage_0_2_[(_e6396 + 1u)] = bitcast<f32>(_e6411);
            let _e6421 = collided[(0u + 40u)];
            storage_0_2_[(_e6396 + 2u)] = bitcast<f32>(_e6421);
            let _e6431 = collided[(0u + 41u)];
            storage_0_2_[(_e6396 + 3u)] = bitcast<f32>(_e6431);
            let _e6441 = collided[(0u + 42u)];
            storage_0_2_[(_e6396 + 4u)] = bitcast<f32>(_e6441);
            let _e6451 = collided[(0u + 43u)];
            storage_0_2_[(_e6396 + 5u)] = bitcast<f32>(_e6451);
            let _e6459 = collided[_e6361];
            storage_0_2_[(_e6396 + 6u)] = bitcast<f32>(_e6459);
            let _e6467 = collided[_e6367];
            storage_0_2_[(_e6396 + 7u)] = bitcast<f32>(_e6467);
            let _e6477 = collided[(0u + 46u)];
            storage_0_2_[(_e6396 + 8u)] = bitcast<f32>(_e6477);
            let _e6487 = collided[(0u + 47u)];
            storage_0_2_[(_e6396 + 9u)] = bitcast<f32>(_e6487);
            let _e6497 = collided[(0u + 48u)];
            storage_0_2_[(_e6396 + 10u)] = bitcast<f32>(_e6497);
            let _e6507 = collided[(0u + 49u)];
            storage_0_2_[(_e6396 + 11u)] = bitcast<f32>(_e6507);
            let _e6517 = collided[(0u + 50u)];
            storage_0_2_[(_e6396 + 12u)] = bitcast<f32>(_e6517);
            let _e6527 = collided[(0u + 51u)];
            storage_0_2_[(_e6396 + 13u)] = bitcast<f32>(_e6527);
            let _e6537 = collided[(0u + 52u)];
            storage_0_2_[(_e6396 + 14u)] = bitcast<f32>(_e6537);
            let _e6547 = collided[(0u + 53u)];
            storage_0_2_[(_e6396 + 15u)] = bitcast<f32>(_e6547);
            let _e6557 = collided[(0u + 54u)];
            storage_0_2_[(_e6396 + 16u)] = bitcast<f32>(_e6557);
            let _e6567 = collided[(0u + 55u)];
            storage_0_2_[(_e6396 + 17u)] = bitcast<f32>(_e6567);
            let _e6577 = collided[(0u + 56u)];
            storage_0_2_[(_e6396 + 18u)] = bitcast<f32>(_e6577);
            let _e6587 = collided[(0u + 57u)];
            storage_0_2_[(_e6396 + 19u)] = bitcast<f32>(_e6587);
            let _e6597 = collided[(0u + 58u)];
            storage_0_2_[(_e6396 + 20u)] = bitcast<f32>(_e6597);
            let _e6607 = collided[(0u + 59u)];
            storage_0_2_[(_e6396 + 21u)] = bitcast<f32>(_e6607);
            let _e6617 = collided[(0u + 60u)];
            storage_0_2_[(_e6396 + 22u)] = bitcast<f32>(_e6617);
            let _e6627 = collided[(0u + 61u)];
            storage_0_2_[(_e6396 + 23u)] = bitcast<f32>(_e6627);
            let _e6637 = collided[(0u + 32u)];
            storage_0_2_[(_e6396 + 24u)] = bitcast<f32>(_e6637);
            let _e6647 = collided[(0u + 33u)];
            storage_0_2_[(_e6396 + 25u)] = bitcast<f32>(_e6647);
            let _e6657 = collided[(0u + 34u)];
            storage_0_2_[(_e6396 + 26u)] = bitcast<f32>(_e6657);
            let _e6667 = collided[(0u + 35u)];
            storage_0_2_[(_e6396 + 27u)] = bitcast<f32>(_e6667);
            let _e6677 = collided[(0u + 36u)];
            storage_0_2_[(_e6396 + 28u)] = bitcast<f32>(_e6677);
            let _e6687 = collided[(0u + 37u)];
            storage_0_2_[(_e6396 + 29u)] = bitcast<f32>(_e6687);
            let _e6697 = collided[(0u + 62u)];
            storage_0_2_[(_e6396 + 30u)] = f32(_e6697);
            let _e6707 = collided[(0u + 63u)];
            storage_0_2_[(_e6396 + 31u)] = f32(_e6707);
            let _e6717 = collided[(0u + 64u)];
            storage_0_2_[(_e6396 + 32u)] = f32(_e6717);
            word_u002e_sroa_u002e_0_u002e_0_1 = 0u;
            loop {
                let _e6726 = word_u002e_sroa_u002e_0_u002e_0_1;
                let _e6731 = collided[(0u + _e6726)];
                storage_0_2_[((_e6396 + 33u) + _e6726)] = bitcast<f32>(_e6731);
                let _e6736 = (_e6726 + 1u);
                if (_e6736 == 32u) {
                    break;
                } else {
                    word_u002e_sroa_u002e_0_u002e_0_1 = _e6736;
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
    var word_u002e_sroa_u002e_0_u002e_0_4: u32;

    let _e3 = (instance_index * 65u);
    word_u002e_sroa_u002e_0_u002e_0_4 = 0u;
    loop {
        let _e9 = word_u002e_sroa_u002e_0_u002e_0_4;
        let _e15 = (_e9 + 1u);
        if (_e15 == 32u) {
            break;
        } else {
            word_u002e_sroa_u002e_0_u002e_0_4 = _e15;
            continue;
        }
    }
    let _e21 = storage_0_5_[_e3];
    let _e26 = storage_0_5_[(_e3 + 1u)];
    let _e31 = storage_0_5_[(_e3 + 2u)];
    let _e51 = storage_0_5_[(_e3 + 6u)];
    let _e56 = storage_0_5_[(_e3 + 7u)];
    let _e61 = storage_0_5_[(_e3 + 8u)];
    let _e66 = storage_0_5_[(_e3 + 9u)];
    let _e71 = storage_0_5_[(_e3 + 10u)];
    let _e76 = storage_0_5_[(_e3 + 11u)];
    let _e81 = storage_0_5_[(_e3 + 12u)];
    let _e86 = storage_0_5_[(_e3 + 13u)];
    let _e91 = storage_0_5_[(_e3 + 14u)];
    let _e96 = storage_0_5_[(_e3 + 15u)];
    let _e101 = storage_0_5_[(_e3 + 16u)];
    let _e106 = storage_0_5_[(_e3 + 17u)];
    let _e116 = storage_0_5_[(_e3 + 19u)];
    let _e121 = storage_0_5_[(_e3 + 20u)];
    let _e126 = storage_0_5_[(_e3 + 21u)];
    let _e131 = storage_0_5_[(_e3 + 22u)];
    let _e141 = storage_0_5_[(_e3 + 24u)];
    let _e161 = storage_0_5_[(_e3 + 28u)];
    let _e166 = storage_0_5_[(_e3 + 29u)];
    let _e190 = select(1f, -1f, ((vertex_index & 1u) == 0u));
    let _e195 = select(1f, -1f, ((vertex_index & 2u) == 0u));
    let _e223 = uniform_struct_0_0_.f20_.z;
    let _e227 = uniform_struct_0_0_.f20_.w;
    let _e231 = uniform_struct_0_0_.f21_.x;
    let _e235 = uniform_struct_0_0_.f21_.y;
    let _e239 = uniform_struct_0_0_.f21_.z;
    let _e243 = uniform_struct_0_0_.f21_.w;
    let _e247 = uniform_struct_0_0_.f7_.x;
    let _e255 = uniform_struct_0_0_.f7_.z;
    let _e275 = (_e56 > 0f);
    if _e275 {
        _0_u002e_sroa_u002e_0_u002e_0_10 = clamp((_e51 / _e56), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_10 = 1f;
    }
    let _e284 = _0_u002e_sroa_u002e_0_u002e_0_10;
    let _e287 = (select(0f, 1f, ((_e255 == -1f) | (_e121 == _e255))) * (select(0f, 1f, ((_e247 == -1f) | (_e126 == _e247))) * mix(_e61, _e66, _e284)));
    let _e288 = cos(_e131);
    let _e289 = sin(_e131);
    let _e292 = ((_e190 * _e288) - (_e195 * _e289));
    let _e295 = ((_e195 * _e288) + (_e190 * _e289));
    let _e300 = (_e21 + (_e287 * ((_e223 * _e292) + (_e235 * _e295))));
    let _e305 = (_e26 + (_e287 * ((_e227 * _e292) + (_e239 * _e295))));
    let _e310 = (_e31 + (_e287 * ((_e231 * _e292) + (_e243 * _e295))));
    let _e314 = uniform_struct_0_0_.f11_.x;
    let _e319 = uniform_struct_0_0_.f12_.x;
    let _e325 = uniform_struct_0_0_.f13_.x;
    let _e331 = uniform_struct_0_0_.f14_.x;
    let _e336 = uniform_struct_0_0_.f11_.y;
    let _e341 = uniform_struct_0_0_.f12_.y;
    let _e347 = uniform_struct_0_0_.f13_.y;
    let _e353 = uniform_struct_0_0_.f14_.y;
    let _e358 = uniform_struct_0_0_.f11_.z;
    let _e363 = uniform_struct_0_0_.f12_.z;
    let _e369 = uniform_struct_0_0_.f13_.z;
    let _e375 = uniform_struct_0_0_.f14_.z;
    let _e380 = uniform_struct_0_0_.f11_.w;
    let _e385 = uniform_struct_0_0_.f12_.w;
    let _e391 = uniform_struct_0_0_.f13_.w;
    let _e397 = uniform_struct_0_0_.f14_.w;
    vertex_out.position = vec4<f32>((_e331 + ((_e325 * _e310) + ((_e314 * _e300) + (_e319 * _e305)))), (_e353 + (((_e336 * _e300) + (_e341 * _e305)) + (_e310 * _e347))), (_e375 + (((_e300 * _e358) + (_e305 * _e363)) + (_e310 * _e369))), (_e397 + (((_e300 * _e380) + (_e305 * _e385)) + (_e310 * _e391))));
    let _e411 = floor((_e141 / _e161));
    vertex_out.o0_ = vec2<f32>(((((_e190 * 0.5f) + 0.5f) + (_e141 - (_e161 * _e411))) / _e161), (((0.5f - (_e195 * 0.5f)) + _e411) / _e166));
    if _e275 {
        _0_u002e_sroa_u002e_0_u002e_0_6 = clamp((_e51 / _e56), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_6 = 1f;
    }
    let _e429 = _0_u002e_sroa_u002e_0_u002e_0_6;
    let _e430 = mix(_e71, _e91, _e429);
    if _e275 {
        _0_u002e_sroa_u002e_0_u002e_0_7 = clamp((_e51 / _e56), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_7 = 1f;
    }
    let _e439 = _0_u002e_sroa_u002e_0_u002e_0_7;
    let _e440 = mix(_e76, _e96, _e439);
    if _e275 {
        _0_u002e_sroa_u002e_0_u002e_0_8 = clamp((_e51 / _e56), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_8 = 1f;
    }
    let _e449 = _0_u002e_sroa_u002e_0_u002e_0_8;
    let _e450 = mix(_e81, _e101, _e449);
    if _e275 {
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_9 = 1f;
        let _e454 = _0_u002e_sroa_u002e_0_u002e_0_9;
        vertex_out.o1_ = vec4<f32>(_e430, _e440, _e450, mix(_e86, _e106, _e454));
        vertex_out.o2_ = vec4<f32>(-(_e116), _e121, _e190, _e195);
        let _e464 = vertex_out;
        return _e464;
    }
    _0_u002e_sroa_u002e_0_u002e_0_9 = clamp((_e51 / _e56), 0f, 1f);
    let _e471 = _0_u002e_sroa_u002e_0_u002e_0_9;
    vertex_out.o1_ = vec4<f32>(_e430, _e440, _e450, mix(_e86, _e106, _e471));
    vertex_out.o2_ = vec4<f32>(-(_e116), _e121, _e190, _e195);
    let _e481 = vertex_out;
    return _e481;
}

@vertex
fn vs_main_mesh(@builtin(instance_index) instance_index_1: u32, @location(0) in0_: vec3<f32>, @location(2) in2_1: vec2<f32>) -> VertexOut {
    var _0_u002e_sroa_u002e_0_u002e_0_11: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_12: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_13: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_14: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_15: f32;
    var vertex_out_1: VertexOut;
    var word_u002e_sroa_u002e_0_u002e_0_5: u32;

    let _e4 = (instance_index_1 * 65u);
    word_u002e_sroa_u002e_0_u002e_0_5 = 0u;
    loop {
        let _e10 = word_u002e_sroa_u002e_0_u002e_0_5;
        let _e16 = (_e10 + 1u);
        if (_e16 == 32u) {
            break;
        } else {
            word_u002e_sroa_u002e_0_u002e_0_5 = _e16;
            continue;
        }
    }
    let _e22 = storage_0_5_[_e4];
    let _e27 = storage_0_5_[(_e4 + 1u)];
    let _e32 = storage_0_5_[(_e4 + 2u)];
    let _e52 = storage_0_5_[(_e4 + 6u)];
    let _e57 = storage_0_5_[(_e4 + 7u)];
    let _e62 = storage_0_5_[(_e4 + 8u)];
    let _e67 = storage_0_5_[(_e4 + 9u)];
    let _e72 = storage_0_5_[(_e4 + 10u)];
    let _e77 = storage_0_5_[(_e4 + 11u)];
    let _e82 = storage_0_5_[(_e4 + 12u)];
    let _e87 = storage_0_5_[(_e4 + 13u)];
    let _e92 = storage_0_5_[(_e4 + 14u)];
    let _e97 = storage_0_5_[(_e4 + 15u)];
    let _e102 = storage_0_5_[(_e4 + 16u)];
    let _e107 = storage_0_5_[(_e4 + 17u)];
    let _e117 = storage_0_5_[(_e4 + 19u)];
    let _e122 = storage_0_5_[(_e4 + 20u)];
    let _e127 = storage_0_5_[(_e4 + 21u)];
    let _e132 = storage_0_5_[(_e4 + 22u)];
    let _e142 = storage_0_5_[(_e4 + 24u)];
    let _e162 = storage_0_5_[(_e4 + 28u)];
    let _e167 = storage_0_5_[(_e4 + 29u)];
    let _e198 = uniform_struct_0_0_.f19_.w;
    let _e202 = uniform_struct_0_0_.f20_.x;
    let _e206 = uniform_struct_0_0_.f20_.y;
    let _e210 = uniform_struct_0_0_.f20_.z;
    let _e214 = uniform_struct_0_0_.f20_.w;
    let _e218 = uniform_struct_0_0_.f21_.x;
    let _e222 = uniform_struct_0_0_.f21_.y;
    let _e226 = uniform_struct_0_0_.f21_.z;
    let _e230 = uniform_struct_0_0_.f21_.w;
    let _e234 = uniform_struct_0_0_.f7_.x;
    let _e242 = uniform_struct_0_0_.f7_.z;
    let _e262 = (_e57 > 0f);
    if _e262 {
        _0_u002e_sroa_u002e_0_u002e_0_15 = clamp((_e52 / _e57), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_15 = 1f;
    }
    let _e271 = _0_u002e_sroa_u002e_0_u002e_0_15;
    let _e274 = (select(0f, 1f, ((_e242 == -1f) | (_e122 == _e242))) * (select(0f, 1f, ((_e234 == -1f) | (_e127 == _e234))) * mix(_e62, _e67, _e271)));
    let _e278 = (in0_.x * _e274);
    let _e279 = (in0_.y * _e274);
    let _e280 = (_e274 * in0_.z);
    let _e285 = (((_e210 * _e278) + (_e214 * _e279)) + (_e218 * _e280));
    let _e290 = (((_e222 * _e278) + (_e226 * _e279)) + (_e230 * _e280));
    let _e295 = (((_e198 * _e278) + (_e202 * _e279)) + (_e206 * _e280));
    let _e296 = cos(_e132);
    let _e297 = sin(_e132);
    let _e300 = ((_e296 * _e285) - (_e297 * _e290));
    let _e303 = ((_e297 * _e285) + (_e296 * _e290));
    let _e319 = (_e22 + ((_e198 * _e295) + ((_e210 * _e300) + (_e222 * _e303))));
    let _e320 = (_e27 + ((_e202 * _e295) + ((_e214 * _e300) + (_e226 * _e303))));
    let _e321 = (_e32 + ((_e206 * _e295) + ((_e218 * _e300) + (_e230 * _e303))));
    let _e325 = uniform_struct_0_0_.f11_.x;
    let _e330 = uniform_struct_0_0_.f12_.x;
    let _e336 = uniform_struct_0_0_.f13_.x;
    let _e342 = uniform_struct_0_0_.f14_.x;
    let _e347 = uniform_struct_0_0_.f11_.y;
    let _e352 = uniform_struct_0_0_.f12_.y;
    let _e358 = uniform_struct_0_0_.f13_.y;
    let _e364 = uniform_struct_0_0_.f14_.y;
    let _e369 = uniform_struct_0_0_.f11_.z;
    let _e374 = uniform_struct_0_0_.f12_.z;
    let _e380 = uniform_struct_0_0_.f13_.z;
    let _e386 = uniform_struct_0_0_.f14_.z;
    let _e391 = uniform_struct_0_0_.f11_.w;
    let _e396 = uniform_struct_0_0_.f12_.w;
    let _e402 = uniform_struct_0_0_.f13_.w;
    let _e408 = uniform_struct_0_0_.f14_.w;
    vertex_out_1.position = vec4<f32>((_e342 + ((_e336 * _e321) + ((_e325 * _e319) + (_e330 * _e320)))), (_e364 + ((_e358 * _e321) + ((_e347 * _e319) + (_e352 * _e320)))), (_e386 + (((_e319 * _e369) + (_e320 * _e374)) + (_e321 * _e380))), (_e408 + (((_e319 * _e391) + (_e320 * _e396)) + (_e321 * _e402))));
    let _e416 = floor((_e142 / _e162));
    vertex_out_1.o0_ = vec2<f32>(((in2_1.x + (_e142 - (_e162 * _e416))) / _e162), ((in2_1.y + _e416) / _e167));
    if _e262 {
        _0_u002e_sroa_u002e_0_u002e_0_11 = clamp((_e52 / _e57), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_11 = 1f;
    }
    let _e434 = _0_u002e_sroa_u002e_0_u002e_0_11;
    let _e435 = mix(_e72, _e92, _e434);
    if _e262 {
        _0_u002e_sroa_u002e_0_u002e_0_12 = clamp((_e52 / _e57), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_12 = 1f;
    }
    let _e444 = _0_u002e_sroa_u002e_0_u002e_0_12;
    let _e445 = mix(_e77, _e97, _e444);
    if _e262 {
        _0_u002e_sroa_u002e_0_u002e_0_13 = clamp((_e52 / _e57), 0f, 1f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_13 = 1f;
    }
    let _e454 = _0_u002e_sroa_u002e_0_u002e_0_13;
    let _e455 = mix(_e82, _e102, _e454);
    if _e262 {
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_14 = 1f;
        let _e459 = _0_u002e_sroa_u002e_0_u002e_0_14;
        vertex_out_1.o1_ = vec4<f32>(_e435, _e445, _e455, mix(_e87, _e107, _e459));
        vertex_out_1.o2_ = vec4<f32>(-(_e117), _e122, 0f, 0f);
        let _e471 = vertex_out_1;
        return _e471;
    }
    _0_u002e_sroa_u002e_0_u002e_0_14 = clamp((_e52 / _e57), 0f, 1f);
    let _e478 = _0_u002e_sroa_u002e_0_u002e_0_14;
    vertex_out_1.o1_ = vec4<f32>(_e435, _e445, _e455, mix(_e87, _e107, _e478));
    vertex_out_1.o2_ = vec4<f32>(-(_e117), _e122, 0f, 0f);
    let _e490 = vertex_out_1;
    return _e490;
}

@vertex
fn vs_main_trail(@builtin(vertex_index) vertex_index_1: u32, @builtin(instance_index) instance_index_2: u32) -> VertexOut {
    var _0_u002e_sroa_u002e_0_u002e_0_16: f32;
    var across_u002e_sroa_u002e_0_u002e_0_: f32;
    var across_u002e_sroa_u002e_5_u002e_0_: f32;
    var across_u002e_sroa_u002e_7_u002e_0_: f32;
    var particle: array<u32, 65>;
    var tangent_u002e_sroa_u002e_0_u002e_0_: f32;
    var tangent_u002e_sroa_u002e_5_u002e_0_: f32;
    var tangent_u002e_sroa_u002e_7_u002e_0_: f32;
    var trail_1: array<u32, 32>;
    var vertex_out_2: VertexOut;
    var word_u002e_sroa_u002e_0_u002e_0_6: u32;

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
    let _e132 = (instance_index_2 * 65u);
    word_u002e_sroa_u002e_0_u002e_0_6 = 0u;
    loop {
        let _e138 = word_u002e_sroa_u002e_0_u002e_0_6;
        let _e142 = storage_0_5_[((_e132 + 33u) + _e138)];
        trail_1[(0u + _e138)] = bitcast<u32>(_e142);
        let _e148 = (_e138 + 1u);
        if (_e148 == 32u) {
            break;
        } else {
            word_u002e_sroa_u002e_0_u002e_0_6 = _e148;
            continue;
        }
    }
    let _e154 = storage_0_5_[_e132];
    let _e159 = storage_0_5_[(_e132 + 1u)];
    let _e164 = storage_0_5_[(_e132 + 2u)];
    let _e169 = storage_0_5_[(_e132 + 3u)];
    let _e174 = storage_0_5_[(_e132 + 4u)];
    let _e179 = storage_0_5_[(_e132 + 5u)];
    let _e184 = storage_0_5_[(_e132 + 6u)];
    let _e189 = storage_0_5_[(_e132 + 7u)];
    let _e194 = storage_0_5_[(_e132 + 8u)];
    let _e199 = storage_0_5_[(_e132 + 9u)];
    let _e204 = storage_0_5_[(_e132 + 10u)];
    let _e209 = storage_0_5_[(_e132 + 11u)];
    let _e214 = storage_0_5_[(_e132 + 12u)];
    let _e219 = storage_0_5_[(_e132 + 13u)];
    let _e224 = storage_0_5_[(_e132 + 14u)];
    let _e229 = storage_0_5_[(_e132 + 15u)];
    let _e234 = storage_0_5_[(_e132 + 16u)];
    let _e239 = storage_0_5_[(_e132 + 17u)];
    let _e244 = storage_0_5_[(_e132 + 18u)];
    let _e249 = storage_0_5_[(_e132 + 19u)];
    let _e254 = storage_0_5_[(_e132 + 20u)];
    let _e259 = storage_0_5_[(_e132 + 21u)];
    let _e264 = storage_0_5_[(_e132 + 22u)];
    let _e269 = storage_0_5_[(_e132 + 23u)];
    let _e274 = storage_0_5_[(_e132 + 24u)];
    let _e279 = storage_0_5_[(_e132 + 25u)];
    let _e284 = storage_0_5_[(_e132 + 26u)];
    let _e289 = storage_0_5_[(_e132 + 27u)];
    let _e294 = storage_0_5_[(_e132 + 28u)];
    let _e299 = storage_0_5_[(_e132 + 29u)];
    let _e304 = storage_0_5_[(_e132 + 30u)];
    let _e305 = u32(_e304);
    let _e310 = storage_0_5_[(_e132 + 31u)];
    let _e311 = u32(_e310);
    let _e316 = storage_0_5_[(_e132 + 32u)];
    let _e317 = u32(_e316);
    particle[(0u + 38u)] = bitcast<u32>(_e154);
    particle[(0u + 39u)] = bitcast<u32>(_e159);
    particle[(0u + 40u)] = bitcast<u32>(_e164);
    particle[(0u + 41u)] = bitcast<u32>(_e169);
    particle[(0u + 42u)] = bitcast<u32>(_e174);
    particle[(0u + 43u)] = bitcast<u32>(_e179);
    particle[(0u + 44u)] = bitcast<u32>(_e184);
    particle[(0u + 45u)] = bitcast<u32>(_e189);
    particle[(0u + 46u)] = bitcast<u32>(_e194);
    particle[(0u + 47u)] = bitcast<u32>(_e199);
    particle[(0u + 48u)] = bitcast<u32>(_e204);
    particle[(0u + 49u)] = bitcast<u32>(_e209);
    particle[(0u + 50u)] = bitcast<u32>(_e214);
    particle[(0u + 51u)] = bitcast<u32>(_e219);
    particle[(0u + 52u)] = bitcast<u32>(_e224);
    particle[(0u + 53u)] = bitcast<u32>(_e229);
    particle[(0u + 54u)] = bitcast<u32>(_e234);
    particle[(0u + 55u)] = bitcast<u32>(_e239);
    particle[(0u + 56u)] = bitcast<u32>(_e244);
    particle[(0u + 57u)] = bitcast<u32>(_e249);
    particle[(0u + 58u)] = bitcast<u32>(_e254);
    particle[(0u + 59u)] = bitcast<u32>(_e259);
    particle[(0u + 60u)] = bitcast<u32>(_e264);
    particle[(0u + 61u)] = bitcast<u32>(_e269);
    particle[(0u + 32u)] = bitcast<u32>(_e274);
    particle[(0u + 33u)] = bitcast<u32>(_e279);
    particle[(0u + 34u)] = bitcast<u32>(_e284);
    particle[(0u + 35u)] = bitcast<u32>(_e289);
    particle[(0u + 36u)] = bitcast<u32>(_e294);
    particle[(0u + 37u)] = bitcast<u32>(_e299);
    particle[(0u + 62u)] = _e305;
    particle[(0u + 63u)] = _e311;
    particle[(0u + 64u)] = _e317;
    let _e482 = trail_1[0u];
    particle[0u] = _e482;
    let _e489 = trail_1[(0u + 1u)];
    particle[(0u + 1u)] = _e489;
    let _e498 = trail_1[(0u + 2u)];
    particle[(0u + 2u)] = _e498;
    let _e507 = trail_1[(0u + 3u)];
    particle[(0u + 3u)] = _e507;
    let _e516 = trail_1[(0u + 4u)];
    particle[(0u + 4u)] = _e516;
    let _e525 = trail_1[(0u + 5u)];
    particle[(0u + 5u)] = _e525;
    let _e534 = trail_1[(0u + 6u)];
    particle[(0u + 6u)] = _e534;
    let _e543 = trail_1[(0u + 7u)];
    particle[(0u + 7u)] = _e543;
    let _e552 = trail_1[(0u + 8u)];
    particle[(0u + 8u)] = _e552;
    let _e561 = trail_1[(0u + 9u)];
    particle[(0u + 9u)] = _e561;
    let _e570 = trail_1[(0u + 10u)];
    particle[(0u + 10u)] = _e570;
    let _e579 = trail_1[(0u + 11u)];
    particle[(0u + 11u)] = _e579;
    let _e588 = trail_1[(0u + 12u)];
    particle[(0u + 12u)] = _e588;
    let _e597 = trail_1[(0u + 13u)];
    particle[(0u + 13u)] = _e597;
    let _e606 = trail_1[(0u + 14u)];
    particle[(0u + 14u)] = _e606;
    let _e615 = trail_1[(0u + 15u)];
    particle[(0u + 15u)] = _e615;
    let _e624 = trail_1[(0u + 16u)];
    particle[(0u + 16u)] = _e624;
    let _e633 = trail_1[(0u + 17u)];
    particle[(0u + 17u)] = _e633;
    let _e642 = trail_1[(0u + 18u)];
    particle[(0u + 18u)] = _e642;
    let _e651 = trail_1[(0u + 19u)];
    particle[(0u + 19u)] = _e651;
    let _e660 = trail_1[(0u + 20u)];
    particle[(0u + 20u)] = _e660;
    let _e669 = trail_1[(0u + 21u)];
    particle[(0u + 21u)] = _e669;
    let _e678 = trail_1[(0u + 22u)];
    particle[(0u + 22u)] = _e678;
    let _e687 = trail_1[(0u + 23u)];
    particle[(0u + 23u)] = _e687;
    let _e696 = trail_1[(0u + 24u)];
    particle[(0u + 24u)] = _e696;
    let _e705 = trail_1[(0u + 25u)];
    particle[(0u + 25u)] = _e705;
    let _e714 = trail_1[(0u + 26u)];
    particle[(0u + 26u)] = _e714;
    let _e723 = trail_1[(0u + 27u)];
    particle[(0u + 27u)] = _e723;
    let _e732 = trail_1[(0u + 28u)];
    particle[(0u + 28u)] = _e732;
    let _e741 = trail_1[(0u + 29u)];
    particle[(0u + 29u)] = _e741;
    let _e750 = trail_1[(0u + 30u)];
    particle[(0u + 30u)] = _e750;
    let _e759 = trail_1[(0u + 31u)];
    particle[(0u + 31u)] = _e759;
    let _e765 = (vertex_index_1 >> 1u);
    let _e768 = max(min(_e311, _e305), 1u);
    let _e770 = f32(_e768);
    let _e775 = u32(clamp(f32(_e765), 0f, (_e770 + -1f)));
    let _e779 = uniform_struct_0_0_.f7_.x;
    let _e787 = uniform_struct_0_0_.f7_.z;
    let _e793 = (_e775 + 1u);
    let _e801 = (0u + (((_e317 - _e775) << 2u) & 28u));
    let _e804 = particle[_e801];
    let _e805 = bitcast<f32>(_e804);
    let _e810 = particle[(_e801 + 1u)];
    let _e811 = bitcast<f32>(_e810);
    let _e816 = particle[(_e801 + 2u)];
    let _e817 = bitcast<f32>(_e816);
    let _e823 = (0u + (((_e317 - select(_e775, _e793, (_e793 < _e768))) << 2u) & 28u));
    let _e826 = particle[_e823];
    let _e832 = particle[(_e823 + 1u)];
    let _e838 = particle[(_e823 + 2u)];
    let _e855 = uniform_struct_0_0_.f19_.w;
    let _e859 = uniform_struct_0_0_.f20_.x;
    let _e863 = uniform_struct_0_0_.f20_.y;
    let _e867 = uniform_struct_0_0_.f20_.z;
    let _e871 = uniform_struct_0_0_.f20_.w;
    let _e875 = uniform_struct_0_0_.f21_.x;
    let _e888 = (_e805 - bitcast<f32>(_e826));
    let _e889 = (_e811 - bitcast<f32>(_e832));
    let _e890 = (_e817 - bitcast<f32>(_e838));
    if ((((_e888 * _e888) + (_e889 * _e889)) + (_e890 * _e890)) > 0.000000000001f) {
        tangent_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(_e888, _e889, _e890)).x;
        tangent_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(_e888, _e889, _e890)).y;
        tangent_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(_e888, _e889, _e890)).z;
    } else {
        tangent_u002e_sroa_u002e_0_u002e_0_ = _e855;
        tangent_u002e_sroa_u002e_5_u002e_0_ = _e859;
        tangent_u002e_sroa_u002e_7_u002e_0_ = _e863;
    }
    let _e914 = tangent_u002e_sroa_u002e_0_u002e_0_;
    let _e916 = tangent_u002e_sroa_u002e_5_u002e_0_;
    let _e918 = tangent_u002e_sroa_u002e_7_u002e_0_;
    if ((((cross(vec3<f32>(_e914, _e916, _e918), vec3<f32>(_e855, _e859, _e863)).x * cross(vec3<f32>(_e914, _e916, _e918), vec3<f32>(_e855, _e859, _e863)).x) + (cross(vec3<f32>(_e914, _e916, _e918), vec3<f32>(_e855, _e859, _e863)).y * cross(vec3<f32>(_e914, _e916, _e918), vec3<f32>(_e855, _e859, _e863)).y)) + (cross(vec3<f32>(_e914, _e916, _e918), vec3<f32>(_e855, _e859, _e863)).z * cross(vec3<f32>(_e914, _e916, _e918), vec3<f32>(_e855, _e859, _e863)).z)) > 0.000000000001f) {
        across_u002e_sroa_u002e_0_u002e_0_ = normalize(vec3<f32>(cross(vec3<f32>(_e914, _e916, _e918), vec3<f32>(_e855, _e859, _e863)).x, cross(vec3<f32>(_e914, _e916, _e918), vec3<f32>(_e855, _e859, _e863)).y, cross(vec3<f32>(_e914, _e916, _e918), vec3<f32>(_e855, _e859, _e863)).z)).x;
        across_u002e_sroa_u002e_5_u002e_0_ = normalize(vec3<f32>(cross(vec3<f32>(_e914, _e916, _e918), vec3<f32>(_e855, _e859, _e863)).x, cross(vec3<f32>(_e914, _e916, _e918), vec3<f32>(_e855, _e859, _e863)).y, cross(vec3<f32>(_e914, _e916, _e918), vec3<f32>(_e855, _e859, _e863)).z)).y;
        across_u002e_sroa_u002e_7_u002e_0_ = normalize(vec3<f32>(cross(vec3<f32>(_e914, _e916, _e918), vec3<f32>(_e855, _e859, _e863)).x, cross(vec3<f32>(_e914, _e916, _e918), vec3<f32>(_e855, _e859, _e863)).y, cross(vec3<f32>(_e914, _e916, _e918), vec3<f32>(_e855, _e859, _e863)).z)).z;
    } else {
        across_u002e_sroa_u002e_0_u002e_0_ = _e867;
        across_u002e_sroa_u002e_5_u002e_0_ = _e871;
        across_u002e_sroa_u002e_7_u002e_0_ = _e875;
    }
    let _e954 = across_u002e_sroa_u002e_0_u002e_0_;
    let _e956 = across_u002e_sroa_u002e_5_u002e_0_;
    let _e958 = across_u002e_sroa_u002e_7_u002e_0_;
    if (_e189 > 0f) {
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_16 = 1f;
        let _e964 = _0_u002e_sroa_u002e_0_u002e_0_16;
        let _e988 = select(1f, -1f, ((vertex_index_1 & 1u) == 0u));
        let _e991 = select(0f, select(select(0f, 1f, (_e765 < _e768)), 0f, (_e305 == 0u)), (((_e779 == -1f) | (_e259 == _e779)) & ((_e787 == -1f) | (_e254 == _e787))));
        let _e993 = (_e991 * (_e988 * mix(_e194, _e199, _e964)));
        let _e997 = (_e805 + (_e954 * _e993));
        let _e998 = (_e811 + (_e956 * _e993));
        let _e999 = (_e817 + (_e958 * _e993));
        let _e1003 = uniform_struct_0_0_.f11_.x;
        let _e1008 = uniform_struct_0_0_.f12_.x;
        let _e1014 = uniform_struct_0_0_.f13_.x;
        let _e1020 = uniform_struct_0_0_.f14_.x;
        let _e1025 = uniform_struct_0_0_.f11_.y;
        let _e1030 = uniform_struct_0_0_.f12_.y;
        let _e1036 = uniform_struct_0_0_.f13_.y;
        let _e1042 = uniform_struct_0_0_.f14_.y;
        let _e1047 = uniform_struct_0_0_.f11_.z;
        let _e1052 = uniform_struct_0_0_.f12_.z;
        let _e1058 = uniform_struct_0_0_.f13_.z;
        let _e1064 = uniform_struct_0_0_.f14_.z;
        let _e1069 = uniform_struct_0_0_.f11_.w;
        let _e1074 = uniform_struct_0_0_.f12_.w;
        let _e1080 = uniform_struct_0_0_.f13_.w;
        let _e1086 = uniform_struct_0_0_.f14_.w;
        vertex_out_2.position = vec4<f32>((_e1020 + ((_e1014 * _e999) + ((_e1003 * _e997) + (_e1008 * _e998)))), (_e1042 + (((_e997 * _e1025) + (_e998 * _e1030)) + (_e999 * _e1036))), (_e1064 + (((_e997 * _e1047) + (_e998 * _e1052)) + (_e999 * _e1058))), (_e1086 + (((_e997 * _e1069) + (_e998 * _e1074)) + (_e999 * _e1080))));
        vertex_out_2.o0_ = vec2<f32>(((_e988 * 0.5f) + 0.5f), (f32(_e775) / _e770));
        vertex_out_2.o1_ = vec4<f32>(mix(_e204, _e224, _e964), mix(_e209, _e229, _e964), mix(_e214, _e234, _e964), mix(_e219, _e239, _e964));
        let _e1110 = uniform_struct_0_0_.f19_.x;
        let _e1114 = uniform_struct_0_0_.f19_.y;
        let _e1118 = uniform_struct_0_0_.f19_.z;
        vertex_out_2.o2_ = vec4<f32>(dot(vec3<f32>((_e805 - _e1110), (_e811 - _e1114), (_e817 - _e1118)), vec3<f32>(_e855, _e859, _e863)), _e254, (_e988 * _e991), 0f);
        let _e1135 = vertex_out_2;
        return _e1135;
    }
    let _e1140 = particle[(_e801 + 3u)];
    _0_u002e_sroa_u002e_0_u002e_0_16 = clamp((bitcast<f32>(_e1140) / _e189), 0f, 1f);
    let _e1148 = _0_u002e_sroa_u002e_0_u002e_0_16;
    let _e1172 = select(1f, -1f, ((vertex_index_1 & 1u) == 0u));
    let _e1175 = select(0f, select(select(0f, 1f, (_e765 < _e768)), 0f, (_e305 == 0u)), (((_e779 == -1f) | (_e259 == _e779)) & ((_e787 == -1f) | (_e254 == _e787))));
    let _e1177 = (_e1175 * (_e1172 * mix(_e194, _e199, _e1148)));
    let _e1181 = (_e805 + (_e954 * _e1177));
    let _e1182 = (_e811 + (_e956 * _e1177));
    let _e1183 = (_e817 + (_e958 * _e1177));
    let _e1187 = uniform_struct_0_0_.f11_.x;
    let _e1192 = uniform_struct_0_0_.f12_.x;
    let _e1198 = uniform_struct_0_0_.f13_.x;
    let _e1204 = uniform_struct_0_0_.f14_.x;
    let _e1209 = uniform_struct_0_0_.f11_.y;
    let _e1214 = uniform_struct_0_0_.f12_.y;
    let _e1220 = uniform_struct_0_0_.f13_.y;
    let _e1226 = uniform_struct_0_0_.f14_.y;
    let _e1231 = uniform_struct_0_0_.f11_.z;
    let _e1236 = uniform_struct_0_0_.f12_.z;
    let _e1242 = uniform_struct_0_0_.f13_.z;
    let _e1248 = uniform_struct_0_0_.f14_.z;
    let _e1253 = uniform_struct_0_0_.f11_.w;
    let _e1258 = uniform_struct_0_0_.f12_.w;
    let _e1264 = uniform_struct_0_0_.f13_.w;
    let _e1270 = uniform_struct_0_0_.f14_.w;
    vertex_out_2.position = vec4<f32>((_e1204 + ((_e1198 * _e1183) + ((_e1187 * _e1181) + (_e1192 * _e1182)))), (_e1226 + (((_e1181 * _e1209) + (_e1182 * _e1214)) + (_e1183 * _e1220))), (_e1248 + (((_e1181 * _e1231) + (_e1182 * _e1236)) + (_e1183 * _e1242))), (_e1270 + (((_e1181 * _e1253) + (_e1182 * _e1258)) + (_e1183 * _e1264))));
    vertex_out_2.o0_ = vec2<f32>(((_e1172 * 0.5f) + 0.5f), (f32(_e775) / _e770));
    vertex_out_2.o1_ = vec4<f32>(mix(_e204, _e224, _e1148), mix(_e209, _e229, _e1148), mix(_e214, _e234, _e1148), mix(_e219, _e239, _e1148));
    let _e1294 = uniform_struct_0_0_.f19_.x;
    let _e1298 = uniform_struct_0_0_.f19_.y;
    let _e1302 = uniform_struct_0_0_.f19_.z;
    vertex_out_2.o2_ = vec4<f32>(dot(vec3<f32>((_e805 - _e1294), (_e811 - _e1298), (_e817 - _e1302)), vec3<f32>(_e855, _e859, _e863)), _e254, (_e1172 * _e1175), 0f);
    let _e1319 = vertex_out_2;
    return _e1319;
}
