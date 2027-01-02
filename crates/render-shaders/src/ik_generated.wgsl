@group(0) @binding(0)
var<storage> storage_0_0_: array<u32>;
@group(0) @binding(4)
var<storage, read_write> storage_0_4_: array<u32>;
@group(0) @binding(7)
var<storage, read_write> storage_0_7_: array<u32>;
@group(0) @binding(2)
var<storage> storage_0_2_: array<u32>;
@group(0) @binding(3)
var<storage> storage_0_3_: array<u32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<u32>;
@group(0) @binding(6)
var<storage> storage_0_6_: array<u32>;
@group(0) @binding(5)
var<storage, read_write> storage_0_5_: array<u32>;

fn _RINvNtCs_12ornis_gpu_ik7history6rotateKm0_Km4_Km7_EB4_(id: u32, publish: u32) {
    var word_u002e_sroa_u002e_0_u002e_05_1: u32;
    var word_u002e_sroa_u002e_0_u002e_05_2: u32;
    var word_u002e_sroa_u002e_0_u002e_05_3: u32;

    let _e5 = storage_0_0_[0u];
    if (id < _e5) {
    } else {
        return;
    }
    if (publish == 0u) {
        let _e12 = storage_0_0_[1u];
        if (_e12 == 0u) {
            word_u002e_sroa_u002e_0_u002e_05_3 = 0u;
            loop {
                let _e24 = word_u002e_sroa_u002e_0_u002e_05_3;
                let _e29 = storage_0_4_[(_e24 + (id << 4u))];
                storage_0_7_[(((id * 52u) + 32u) + _e24)] = _e29;
                let _e33 = (_e24 + 1u);
                if (_e33 == 16u) {
                    break;
                } else {
                    word_u002e_sroa_u002e_0_u002e_05_3 = _e33;
                    continue;
                }
            }
        } else {
            let _e41 = storage_0_0_[(id + 3u)];
            if (_e41 == 4294967295u) {
                return;
            }
            word_u002e_sroa_u002e_0_u002e_05_2 = 0u;
            loop {
                let _e53 = word_u002e_sroa_u002e_0_u002e_05_2;
                let _e58 = storage_0_4_[(_e53 + (_e41 << 4u))];
                storage_0_7_[(((id * 52u) + 32u) + _e53)] = _e58;
                let _e62 = (_e53 + 1u);
                if (_e62 == 16u) {
                    break;
                } else {
                    word_u002e_sroa_u002e_0_u002e_05_2 = _e62;
                    continue;
                }
            }
        }
    } else {
        word_u002e_sroa_u002e_0_u002e_05_1 = 0u;
        loop {
            let _e73 = word_u002e_sroa_u002e_0_u002e_05_1;
            let _e78 = storage_0_7_[(_e73 + (id * 52u))];
            storage_0_4_[(_e73 + (id << 4u))] = _e78;
            let _e82 = (_e73 + 1u);
            if (_e82 == 16u) {
                break;
            } else {
                word_u002e_sroa_u002e_0_u002e_05_1 = _e82;
                continue;
            }
        }
    }
    return;
}

fn _RNvNtCs_12ornis_gpu_ik6solver16ik_triangle_area(unnamed_4: f32, unnamed_5: f32, unnamed_6: f32) -> f32 {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e3 = (unnamed_4 < unnamed_5);
    let _e4 = select(unnamed_5, unnamed_4, _e3);
    let _e5 = select(unnamed_4, unnamed_5, _e3);
    let _e6 = (_e5 < unnamed_6);
    let _e7 = select(unnamed_6, _e5, _e6);
    let _e8 = select(_e5, unnamed_6, _e6);
    let _e9 = (_e4 < _e7);
    let _e10 = select(_e7, _e4, _e9);
    let _e11 = select(_e4, _e7, _e9);
    let _e14 = (_e8 - _e11);
    let _e21 = ((_e8 + (_e11 - _e10)) * ((_e10 + _e14) * ((_e8 + (_e4 + _e7)) * (_e10 - _e14))));
    if !((_e21 <= 0f)) {
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
        let _e28 = _0_u002e_sroa_u002e_0_u002e_0_;
        return _e28;
    }
    _0_u002e_sroa_u002e_0_u002e_0_ = (sqrt(_e21) * 0.25f);
    let _e34 = _0_u002e_sroa_u002e_0_u002e_0_;
    return _e34;
}

fn _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base: u32, skeleton_base: u32, joint_count: u32) {
    var _21_: array<u32, 3>;
    var joint_u002e_sroa_u002e_0_4: u32;
    var local_t: array<u32, 3>;
    var origin_u002e_sroa_u002e_0_u002e_0_: u32;
    var origin_u002e_sroa_u002e_3_u002e_0_: u32;
    var origin_u002e_sroa_u002e_5_u002e_0_: u32;
    var parent_r: array<u32, 4>;
    var rotation_u002e_sroa_u002e_0_u002e_0_: u32;
    var rotation_u002e_sroa_u002e_3_u002e_0_: u32;
    var rotation_u002e_sroa_u002e_6_u002e_0_: u32;
    var rotation_u002e_sroa_u002e_9_u002e_0_: u32;

    if (joint_count == 0u) {
        return;
    }
    joint_u002e_sroa_u002e_0_4 = 0u;
    loop {
        let _e25 = joint_u002e_sroa_u002e_0_4;
        let _e31 = storage_0_2_[((_e25 * 20u) + skeleton_base)];
        let _e34 = ((_e25 * 36u) + base);
        let _e37 = storage_0_4_[_e34];
        let _e42 = storage_0_4_[(_e34 + 1u)];
        let _e47 = storage_0_4_[(_e34 + 2u)];
        local_t[0u] = _e37;
        local_t[(0u + 1u)] = _e42;
        local_t[(0u + 2u)] = _e47;
        let _e58 = storage_0_4_[(_e34 + 4u)];
        let _e63 = storage_0_4_[(_e34 + 5u)];
        let _e68 = storage_0_4_[(_e34 + 6u)];
        let _e73 = storage_0_4_[(_e34 + 7u)];
        if (_e31 < _e25) {
            let _e75 = bitcast<f32>(_e73);
            let _e76 = bitcast<f32>(_e68);
            let _e77 = bitcast<f32>(_e63);
            let _e78 = bitcast<f32>(_e58);
            let _e81 = ((_e31 * 36u) + base);
            let _e86 = storage_0_4_[(_e81 + 16u)];
            let _e87 = bitcast<f32>(_e86);
            let _e92 = storage_0_4_[(_e81 + 17u)];
            let _e93 = bitcast<f32>(_e92);
            let _e98 = storage_0_4_[(_e81 + 18u)];
            let _e99 = bitcast<f32>(_e98);
            let _e104 = storage_0_4_[(_e81 + 19u)];
            let _e105 = bitcast<f32>(_e104);
            parent_r[0u] = _e86;
            parent_r[(0u + 1u)] = _e92;
            parent_r[(0u + 2u)] = _e98;
            parent_r[(0u + 3u)] = _e104;
            let _e146 = storage_0_4_[(_e81 + 12u)];
            let _e152 = storage_0_4_[(_e81 + 13u)];
            let _e158 = storage_0_4_[(_e81 + 14u)];
            let _e164 = parent_r[(0u + 3u)];
            let _e165 = bitcast<f32>(_e164);
            let _e168 = parent_r[0u];
            let _e169 = bitcast<f32>(_e168);
            let _e174 = parent_r[(0u + 1u)];
            let _e175 = bitcast<f32>(_e174);
            let _e180 = parent_r[(0u + 2u)];
            let _e181 = bitcast<f32>(_e180);
            let _e186 = ((_e165 * _e165) - dot(vec3<f32>(_e169, _e175, _e181), vec3<f32>(_e169, _e175, _e181)));
            let _e189 = local_t[0u];
            let _e190 = bitcast<f32>(_e189);
            let _e195 = local_t[(0u + 1u)];
            let _e196 = bitcast<f32>(_e195);
            let _e201 = local_t[(0u + 2u)];
            let _e202 = bitcast<f32>(_e201);
            let _e210 = (dot(vec3<f32>(_e190, _e196, _e202), vec3<f32>(_e169, _e175, _e181)) * 2f);
            let _e230 = (_e165 * 2f);
            _21_[0u] = bitcast<u32>(((_e230 * cross(vec3<f32>(_e169, _e175, _e181), vec3<f32>(_e190, _e196, _e202)).x) + ((_e186 * _e190) + (_e169 * _e210))));
            _21_[(0u + 1u)] = bitcast<u32>((((_e186 * _e196) + (_e175 * _e210)) + (_e230 * cross(vec3<f32>(_e169, _e175, _e181), vec3<f32>(_e190, _e196, _e202)).y)));
            _21_[(0u + 2u)] = bitcast<u32>((((_e186 * _e202) + (_e181 * _e210)) + (_e230 * cross(vec3<f32>(_e169, _e175, _e181), vec3<f32>(_e190, _e196, _e202)).z)));
            let _e252 = _21_[0u];
            let _e257 = _21_[(0u + 1u)];
            let _e262 = _21_[(0u + 2u)];
            rotation_u002e_sroa_u002e_6_u002e_0_ = bitcast<u32>(((_e75 * _e99) + (((_e77 * _e87) + (_e76 * _e105)) - (_e78 * _e93))));
            rotation_u002e_sroa_u002e_3_u002e_0_ = bitcast<u32>(((_e78 * _e99) + ((_e75 * _e93) + ((_e77 * _e105) - (_e76 * _e87)))));
            rotation_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>((((_e76 * _e93) + ((_e75 * _e87) + (_e78 * _e105))) - (_e77 * _e99)));
            rotation_u002e_sroa_u002e_9_u002e_0_ = bitcast<u32>(((((_e75 * _e105) - (_e78 * _e87)) - (_e77 * _e93)) - (_e76 * _e99)));
            origin_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>((bitcast<f32>(_e252) + bitcast<f32>(_e146)));
            origin_u002e_sroa_u002e_3_u002e_0_ = bitcast<u32>((bitcast<f32>(_e257) + bitcast<f32>(_e152)));
            origin_u002e_sroa_u002e_5_u002e_0_ = bitcast<u32>((bitcast<f32>(_e262) + bitcast<f32>(_e158)));
        } else {
            rotation_u002e_sroa_u002e_6_u002e_0_ = _e68;
            rotation_u002e_sroa_u002e_3_u002e_0_ = _e63;
            rotation_u002e_sroa_u002e_0_u002e_0_ = _e58;
            rotation_u002e_sroa_u002e_9_u002e_0_ = _e73;
            origin_u002e_sroa_u002e_0_u002e_0_ = _e37;
            origin_u002e_sroa_u002e_3_u002e_0_ = _e42;
            origin_u002e_sroa_u002e_5_u002e_0_ = _e47;
        }
        let _e287 = rotation_u002e_sroa_u002e_6_u002e_0_;
        let _e289 = rotation_u002e_sroa_u002e_3_u002e_0_;
        let _e291 = rotation_u002e_sroa_u002e_0_u002e_0_;
        let _e293 = rotation_u002e_sroa_u002e_9_u002e_0_;
        let _e295 = origin_u002e_sroa_u002e_0_u002e_0_;
        let _e297 = origin_u002e_sroa_u002e_3_u002e_0_;
        let _e299 = origin_u002e_sroa_u002e_5_u002e_0_;
        storage_0_4_[(_e34 + 16u)] = _e291;
        storage_0_4_[(_e34 + 17u)] = _e289;
        storage_0_4_[(_e34 + 18u)] = _e287;
        storage_0_4_[(_e34 + 19u)] = _e293;
        storage_0_4_[(_e34 + 12u)] = _e295;
        storage_0_4_[(_e34 + 13u)] = _e297;
        storage_0_4_[(_e34 + 14u)] = _e299;
        let _e329 = (_e25 + 1u);
        if (_e329 == joint_count) {
            break;
        } else {
            joint_u002e_sroa_u002e_0_4 = _e329;
            continue;
        }
    }
    return;
}

fn _RNvNtCs_12ornis_gpu_ik6solver15apply_effectors(base_1: u32, skeleton_base_1: u32, joint_count_1: u32, effector_offset: u32, effector_count: u32) {
    var _0_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _0_u002e_sroa_u002e_0_u002e_1_: u32;
    var _0_u002e_sroa_u002e_0_u002e_1_u002e_ph: u32;
    var _14_: array<u32, 3>;
    var _25_1: array<u32, 3>;
    var _29_: array<u32, 4>;
    var _32_1: array<u32, 4>;
    var _68_: array<u32, 4>;
    var _81_u002e_sroa_u002e_0_u002e_3_: f32;
    var _81_u002e_sroa_u002e_5_u002e_3_: f32;
    var _81_u002e_sroa_u002e_7_u002e_3_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_1: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_2: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_3: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_4: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_5: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_6: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_7: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_cursor_u002e_sroa_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_ret: array<u32, 1>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_step_u002e_sroa_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_10_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_9_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_current: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_current: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_delta: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_local: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_solved: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_value: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_current: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var aim: array<u32, 3>;
    var angle_u002e_sroa_u002e_0_u002e_0_: f32;
    var axis1_u002e_sroa_u002e_0_u002e_0_: f32;
    var axis1_u002e_sroa_u002e_0_u002e_0_1: f32;
    var axis1_u002e_sroa_u002e_10_u002e_0_: f32;
    var axis1_u002e_sroa_u002e_10_u002e_0_1: f32;
    var axis1_u002e_sroa_u002e_12_u002e_0_: f32;
    var axis1_u002e_sroa_u002e_8_u002e_0_: f32;
    var axis_u002e_sroa_u002e_0_u002e_0_: f32;
    var axis_u002e_sroa_u002e_0_u002e_0_1: f32;
    var axis_u002e_sroa_u002e_12_u002e_0_: f32;
    var axis_u002e_sroa_u002e_7_u002e_0_: f32;
    var axis_u002e_sroa_u002e_9_u002e_0_: f32;
    var axis_u002e_sroa_u002e_9_u002e_0_1: f32;
    var best_err_u002e_sroa_u002e_0_: f32;
    var best_err_u002e_sroa_u002e_0_u002e_1_: f32;
    var best_hi_u002e_sroa_u002e_0_: f32;
    var best_hi_u002e_sroa_u002e_0_1: f32;
    var best_hi_u002e_sroa_u002e_0_u002e_4_: f32;
    var best_lo_u002e_sroa_u002e_0_: f32;
    var best_lo_u002e_sroa_u002e_0_1: f32;
    var best_lo_u002e_sroa_u002e_0_u002e_4_: f32;
    var boundary: array<u32, 3>;
    var chain: array<u32, 128>;
    var count_u002e_sroa_u002e_0_: u32;
    var current: array<u32, 4>;
    var current_1: array<u32, 3>;
    var current_u002e_sroa_u002e_0_u002e_0_: f32;
    var current_u002e_sroa_u002e_11_u002e_0_: f32;
    var current_u002e_sroa_u002e_9_u002e_0_: f32;
    var cursor_u002e_sroa_u002e_0_: u32;
    var cursor_u002e_sroa_u002e_0_1: u32;
    var cursor_u002e_sroa_u002e_0_u002e_014_: u32;
    var cursor_u002e_sroa_u002e_0_u002e_024_: u32;
    var cursor_u002e_sroa_u002e_0_u002e_1_: u32;
    var cursor_u002e_sroa_u002e_0_u002e_1_1: u32;
    var direction_u002e_sroa_u002e_0_u002e_0_: f32;
    var direction_u002e_sroa_u002e_10_u002e_0_: f32;
    var direction_u002e_sroa_u002e_7_u002e_0_: f32;
    var end_u002e_sroa_u002e_0_: u32;
    var end_u002e_sroa_u002e_0_u002e_1_: u32;
    var exit_id: u32;
    var found_root_u002e_sroa_u002e_0_: u32;
    var found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var found_u002e_sroa_u002e_0_: u32;
    var found_u002e_sroa_u002e_0_u002e_1_: u32;
    var index_u002e_sroa_u002e_0_2: u32;
    var index_u002e_sroa_u002e_0_3: u32;
    var index_u002e_sroa_u002e_0_4: u32;
    var indvars_u002e_iv: u32;
    var iteration_u002e_sroa_u002e_0_: u32;
    var iteration_u002e_sroa_u002e_0_u002e_1_: u32;
    var joint_u002e_sroa_u002e_0_5: u32;
    var lo_sign1_u002e_sroa_u002e_0_: f32;
    var lo_sign_u002e_sroa_u002e_0_: f32;
    var lo_u002e_sroa_u002e_0_: f32;
    var local_1: array<u32, 4>;
    var local_2: array<u32, 4>;
    var max_r_u002e_sroa_u002e_0_: f32;
    var mid_local: array<u32, 4>;
    var mid_value: array<u32, 4>;
    var min_r_u002e_sroa_u002e_0_: f32;
    var moved_u002e_sroa_u002e_0_: u32;
    var moved_u002e_sroa_u002e_0_u002e_026_: u32;
    var moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: u32;
    var moved_u002e_sroa_u002e_0_u002e_1_: u32;
    var nearest_err_u002e_sroa_u002e_0_: f32;
    var nearest_u002e_sroa_u002e_0_: f32;
    var offset: array<u32, 3>;
    var original: array<u32, 4>;
    var out_u002e_0_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_101_: u32;
    var out_u002e_109_: f32;
    var out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_best_hi_u002e_sroa_u002e_0_u002e_2_u002e_mid: f32;
    var out_u002e_best_hi_u002e_sroa_u002e_0_u002e_4_: f32;
    var out_u002e_best_lo_u002e_sroa_u002e_0_u002e_4_: f32;
    var out_u002e_count_u002e_sroa_u002e_0_: u32;
    var out_u002e_found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_found_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_indvars_u002e_iv: u32;
    var out_u002e_max_r_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_mid_u002e_best_lo_u002e_sroa_u002e_0_u002e_2_: f32;
    var out_u002e_min_r_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_moved_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_nearest_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_valid_u002e_sroa_u002e_0_u002e_1_: u32;
    var perpendicular_u002e_sroa_u002e_0_u002e_0_: f32;
    var perpendicular_u002e_sroa_u002e_7_u002e_0_: f32;
    var perpendicular_u002e_sroa_u002e_9_u002e_0_: f32;
    var pole: array<u32, 3>;
    var position_u002e_sroa_u002e_0_: u32;
    var root_local: array<u32, 4>;
    var root_value: array<u32, 4>;
    var running_u002e_sroa_u002e_0_u002e_1_: bool;
    var shares: array<u32, 128>;
    var side_u002e_sroa_u002e_0_u002e_0_: f32;
    var side_u002e_sroa_u002e_0_u002e_1_: f32;
    var side_u002e_sroa_u002e_0_u002e_2_: f32;
    var side_u002e_sroa_u002e_10_u002e_0_: f32;
    var side_u002e_sroa_u002e_10_u002e_1_: f32;
    var side_u002e_sroa_u002e_10_u002e_2_: f32;
    var side_u002e_sroa_u002e_18_u002e_0_: f32;
    var side_u002e_sroa_u002e_18_u002e_1_: f32;
    var side_u002e_sroa_u002e_18_u002e_2_: f32;
    var slot_u002e_sroa_u002e_0_: u32;
    var solved: array<u32, 4>;
    var solved_1: array<u32, 4>;
    var solved_2: array<u32, 4>;
    var solved_mid: array<u32, 4>;
    var solved_root: array<u32, 4>;
    var stage_u002e_sroa_u002e_0_: u32;
    var stage_u002e_sroa_u002e_0_u002e_1_: u32;
    var step_u002e_sroa_u002e_0_: u32;
    var step_u002e_sroa_u002e_0_1: u32;
    var step_u002e_sroa_u002e_0_2: u32;
    var step_u002e_sroa_u002e_0_u002e_013_: u32;
    var step_u002e_sroa_u002e_0_u002e_022_: u32;
    var sw_u002e_sroa_u002e_0_u002e_0_: f32;
    var sx_u002e_sroa_u002e_0_u002e_0_1: f32;
    var sy_u002e_sroa_u002e_0_u002e_0_1: f32;
    var sz_u002e_sroa_u002e_0_u002e_0_1: f32;
    var to_target: array<u32, 3>;
    var to_tip: array<u32, 3>;
    var total_u002e_sroa_u002e_0_: f32;
    var tw_u002e_sroa_u002e_0_u002e_0_: f32;
    var tx_u002e_sroa_u002e_0_u002e_0_1: f32;
    var ty_u002e_sroa_u002e_0_u002e_0_1: f32;
    var tz_u002e_sroa_u002e_0_u002e_0_1: f32;
    var u1_: array<u32, 3>;
    var u2_: array<u32, 3>;
    var u3_: array<u32, 3>;
    var unnamed_10: array<u32, 3>;
    var unnamed_7: array<u32, 3>;
    var unnamed_8: array<u32, 3>;
    var unnamed_9: array<u32, 4>;
    var valid_u002e_sroa_u002e_0_: u32;
    var valid_u002e_sroa_u002e_0_u002e_1_: u32;
    var value: array<u32, 4>;
    var value_1: array<u32, 4>;
    var w_u002e_sroa_u002e_0_u002e_0_1: f32;
    var x_u002e_sroa_u002e_0_u002e_0_1: f32;
    var y_u002e_sroa_u002e_0_u002e_0_1: f32;
    var z_u002e_sroa_u002e_0_u002e_0_1: f32;

    if (effector_count == 0u) {
        return;
    }
    let _e143 = ((joint_count_1 * 36u) + base_1);
    let _e159 = (_e143 + 8u);
    let _e161 = (_e143 + 9u);
    let _e163 = (_e143 + 10u);
    let _e165 = (_e143 + 11u);
    index_u002e_sroa_u002e_0_2 = 0u;
    loop {
        let _e249 = index_u002e_sroa_u002e_0_2;
        let _e252 = ((_e249 << 4u) + effector_offset);
        let _e255 = storage_0_3_[_e252];
        switch _e255 {
            case 0u, 3u: {
                let _e260 = storage_0_3_[(_e252 + 1u)];
                let _e265 = storage_0_3_[(_e252 + 2u)];
                let _e270 = storage_0_3_[(_e252 + 3u)];
                _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                let _e275 = storage_0_3_[(_e252 + 12u)];
                let _e276 = bitcast<f32>(_e275);
                let _e279 = storage_0_3_[_e252];
                let _e289 = storage_0_3_[(_e252 + 8u)];
                let _e294 = storage_0_3_[(_e252 + 9u)];
                let _e299 = storage_0_3_[(_e252 + 10u)];
                pole[0u] = _e289;
                pole[(0u + 1u)] = _e294;
                pole[(0u + 2u)] = _e299;
                let _e310 = storage_0_3_[(_e252 + 4u)];
                let _e315 = storage_0_3_[(_e252 + 5u)];
                let _e320 = storage_0_3_[(_e252 + 6u)];
                _25_1[0u] = _e310;
                _25_1[(0u + 1u)] = _e315;
                _25_1[(0u + 2u)] = _e320;
                unnamed_10[0u] = _e260;
                unnamed_10[(0u + 1u)] = _e265;
                unnamed_10[(0u + 2u)] = _e270;
                let _e349 = unnamed_10[0u];
                let _e354 = unnamed_10[(0u + 1u)];
                let _e359 = unnamed_10[(0u + 2u)];
                if (((_e349 >= joint_count_1) | (_e354 >= joint_count_1)) | (_e359 >= joint_count_1)) {
                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                } else {
                    let _e369 = _25_1[0u];
                    let _e370 = bitcast<f32>(_e369);
                    if !((abs(_e370) <= 1e30f)) {
                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                    } else {
                        let _e381 = _25_1[(0u + 1u)];
                        let _e382 = bitcast<f32>(_e381);
                        if !((abs(_e382) <= 1e30f)) {
                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        } else {
                            let _e393 = _25_1[(0u + 2u)];
                            let _e394 = bitcast<f32>(_e393);
                            if ((_e276 <= 0f) | !((abs(_e394) <= 1e30f))) {
                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                            } else {
                                let _e409 = storage_0_2_[((_e359 * 20u) + skeleton_base_1)];
                                if (_e409 < joint_count_1) {
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_ = 0u;
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_ = 0u;
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_cursor_u002e_sroa_u002e_0_ = _e409;
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_step_u002e_sroa_u002e_0_ = 0u;
                                    loop {
                                        let _e419 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_;
                                        let _e421 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_;
                                        let _e423 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_cursor_u002e_sroa_u002e_0_;
                                        let _e425 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_step_u002e_sroa_u002e_0_;
                                        let _e427 = (_e423 == _e349);
                                        if (_e423 == _e354) {
                                            if _e427 {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                            } else {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e421;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                            }
                                        } else {
                                            if _e427 {
                                                if (_e419 == 1u) {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e421;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 0u;
                                                }
                                            } else {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e421;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = _e419;
                                            }
                                        }
                                        let _e447 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                        out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e447;
                                        let _e450 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_;
                                        let _e456 = storage_0_2_[((_e423 * 20u) + skeleton_base_1)];
                                        let _e458 = (_e425 + 1u);
                                        if ((_e458 < joint_count_1) & (_e456 < joint_count_1)) {
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_ = _e450;
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_ = _e447;
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_cursor_u002e_sroa_u002e_0_ = _e456;
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_step_u002e_sroa_u002e_0_ = _e458;
                                            continue;
                                        } else {
                                            break;
                                        }
                                    }
                                    let _e467 = out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                    if (_e467 == 0u) {
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                    } else {
                                        let _e474 = ((_e349 * 36u) + base_1);
                                        let _e479 = storage_0_4_[(_e474 + 12u)];
                                        let _e480 = bitcast<f32>(_e479);
                                        let _e485 = storage_0_4_[(_e474 + 13u)];
                                        let _e486 = bitcast<f32>(_e485);
                                        let _e491 = storage_0_4_[(_e474 + 14u)];
                                        let _e492 = bitcast<f32>(_e491);
                                        let _e495 = ((_e354 * 36u) + base_1);
                                        let _e497 = (_e495 + 12u);
                                        let _e500 = storage_0_4_[_e497];
                                        let _e503 = (_e495 + 13u);
                                        let _e506 = storage_0_4_[_e503];
                                        let _e509 = (_e495 + 14u);
                                        let _e512 = storage_0_4_[_e509];
                                        let _e514 = (bitcast<f32>(_e500) - _e480);
                                        let _e515 = (bitcast<f32>(_e506) - _e486);
                                        let _e516 = (bitcast<f32>(_e512) - _e492);
                                        let _e519 = ((_e359 * 36u) + base_1);
                                        let _e524 = storage_0_4_[(_e519 + 12u)];
                                        let _e530 = storage_0_4_[(_e519 + 13u)];
                                        let _e536 = storage_0_4_[(_e519 + 14u)];
                                        let _e540 = storage_0_4_[_e497];
                                        let _e544 = storage_0_4_[_e503];
                                        let _e548 = storage_0_4_[_e509];
                                        let _e550 = (bitcast<f32>(_e524) - bitcast<f32>(_e540));
                                        let _e551 = (bitcast<f32>(_e530) - bitcast<f32>(_e544));
                                        let _e552 = (bitcast<f32>(_e536) - bitcast<f32>(_e548));
                                        let _e554 = length(vec3<f32>(_e514, _e515, _e516));
                                        let _e556 = length(vec3<f32>(_e550, _e551, _e552));
                                        if ((_e554 <= 0.000001f) | (_e556 <= 0.000001f)) {
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                        } else {
                                            let _e564 = (_e370 - _e480);
                                            let _e565 = (_e382 - _e486);
                                            let _e566 = (_e394 - _e492);
                                            let _e568 = length(vec3<f32>(_e564, _e565, _e566));
                                            if !((_e568 <= 0.000001f)) {
                                                let _e573 = (1f / _e568);
                                                let _e574 = (_e564 * _e573);
                                                let _e575 = (_e565 * _e573);
                                                let _e576 = (_e566 * _e573);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[0u] = bitcast<u32>(_e514);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[(0u + 1u)] = bitcast<u32>(_e515);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[(0u + 2u)] = bitcast<u32>(_e516);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[0u] = bitcast<u32>(_e550);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[(0u + 1u)] = bitcast<u32>(_e551);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[(0u + 2u)] = bitcast<u32>(_e552);
                                                let _e605 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[0u];
                                                let _e606 = bitcast<f32>(_e605);
                                                let _e611 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[(0u + 1u)];
                                                let _e612 = bitcast<f32>(_e611);
                                                let _e617 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[(0u + 2u)];
                                                let _e618 = bitcast<f32>(_e617);
                                                let _e621 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[0u];
                                                let _e622 = bitcast<f32>(_e621);
                                                let _e627 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[(0u + 1u)];
                                                let _e628 = bitcast<f32>(_e627);
                                                let _e633 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[(0u + 2u)];
                                                let _e634 = bitcast<f32>(_e633);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[0u] = bitcast<u32>(cross(vec3<f32>(_e606, _e612, _e618), vec3<f32>(_e622, _e628, _e634)).x);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e606, _e612, _e618), vec3<f32>(_e622, _e628, _e634)).y);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e606, _e612, _e618), vec3<f32>(_e622, _e628, _e634)).z);
                                                let _e660 = (_e554 * _e556);
                                                let _e663 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[0u];
                                                let _e670 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[(0u + 1u)];
                                                let _e677 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[(0u + 2u)];
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[0u] = bitcast<u32>((bitcast<f32>(_e663) / _e660));
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[(0u + 1u)] = bitcast<u32>((bitcast<f32>(_e670) / _e660));
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[(0u + 2u)] = bitcast<u32>((bitcast<f32>(_e677) / _e660));
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[0u] = bitcast<u32>(_e574);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[(0u + 1u)] = bitcast<u32>(_e575);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[(0u + 2u)] = bitcast<u32>(_e576);
                                                let _e708 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[0u];
                                                let _e709 = bitcast<f32>(_e708);
                                                let _e714 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[(0u + 1u)];
                                                let _e715 = bitcast<f32>(_e714);
                                                let _e720 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[(0u + 2u)];
                                                let _e721 = bitcast<f32>(_e720);
                                                let _e724 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[0u];
                                                let _e725 = bitcast<f32>(_e724);
                                                let _e730 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[(0u + 1u)];
                                                let _e731 = bitcast<f32>(_e730);
                                                let _e736 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[(0u + 2u)];
                                                let _e737 = bitcast<f32>(_e736);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u] = bitcast<u32>(cross(vec3<f32>(_e709, _e715, _e721), vec3<f32>(_e725, _e731, _e737)).x);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e709, _e715, _e721), vec3<f32>(_e725, _e731, _e737)).y);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e709, _e715, _e721), vec3<f32>(_e725, _e731, _e737)).z);
                                                if (select(0u, 1u, (_e279 == 3u)) == 0u) {
                                                } else {
                                                    let _e767 = pole[0u];
                                                    let _e768 = bitcast<f32>(_e767);
                                                    let _e773 = pole[(0u + 1u)];
                                                    let _e774 = bitcast<f32>(_e773);
                                                    let _e779 = pole[(0u + 2u)];
                                                    let _e780 = bitcast<f32>(_e779);
                                                    let _e783 = dot(vec3<f32>(_e768, _e774, _e780), vec3<f32>(_e574, _e575, _e576));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u] = bitcast<u32>((_e768 - (_e574 * _e783)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[(0u + 1u)] = bitcast<u32>((_e774 - (_e575 * _e783)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[(0u + 2u)] = bitcast<u32>((_e780 - (_e576 * _e783)));
                                                }
                                                let _e803 = (_e514 / _e554);
                                                let _e804 = (_e515 / _e554);
                                                let _e805 = (_e516 / _e554);
                                                let _e808 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u];
                                                let _e809 = bitcast<f32>(_e808);
                                                let _e811 = (0u + 1u);
                                                let _e814 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e811];
                                                let _e815 = bitcast<f32>(_e814);
                                                let _e817 = (0u + 2u);
                                                let _e820 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e817];
                                                let _e821 = bitcast<f32>(_e820);
                                                if !((dot(vec3<f32>(_e809, _e815, _e821), vec3<f32>(_e809, _e815, _e821)) <= 0.000000000001f)) {
                                                } else {
                                                    let _e830 = dot(vec3<f32>(_e803, _e804, _e805), vec3<f32>(_e574, _e575, _e576));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u] = bitcast<u32>((_e803 - (_e574 * _e830)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e811] = bitcast<u32>((_e804 - (_e575 * _e830)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e817] = bitcast<u32>((_e805 - (_e576 * _e830)));
                                                }
                                                let _e846 = (_e550 / _e556);
                                                let _e847 = (_e551 / _e556);
                                                let _e848 = (_e552 / _e556);
                                                let _e851 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u];
                                                let _e852 = bitcast<f32>(_e851);
                                                let _e855 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e811];
                                                let _e856 = bitcast<f32>(_e855);
                                                let _e859 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e817];
                                                let _e860 = bitcast<f32>(_e859);
                                                if !((dot(vec3<f32>(_e852, _e856, _e860), vec3<f32>(_e852, _e856, _e860)) <= 0.000000000001f)) {
                                                } else {
                                                    let _e869 = dot(vec3<f32>(_e846, _e847, _e848), vec3<f32>(_e574, _e575, _e576));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u] = bitcast<u32>((_e846 - (_e574 * _e869)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e811] = bitcast<u32>((_e847 - (_e575 * _e869)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e817] = bitcast<u32>((_e848 - (_e576 * _e869)));
                                                }
                                                let _e887 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u];
                                                let _e888 = bitcast<f32>(_e887);
                                                let _e891 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e811];
                                                let _e892 = bitcast<f32>(_e891);
                                                let _e895 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e817];
                                                let _e896 = bitcast<f32>(_e895);
                                                if !((dot(vec3<f32>(_e888, _e892, _e896), vec3<f32>(_e888, _e892, _e896)) <= 0.000000000001f)) {
                                                } else {
                                                    let _e911 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e576) & 2147483648u)));
                                                    let _e914 = (-1f / (_e576 + _e911));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u] = bitcast<u32>(((_e574 * _e575) * _e914));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e811] = bitcast<u32>((_e911 + ((_e575 * _e575) * _e914)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e817] = bitcast<u32>(-(_e575));
                                                }
                                                let _e932 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u];
                                                let _e933 = bitcast<f32>(_e932);
                                                let _e936 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e811];
                                                let _e937 = bitcast<f32>(_e936);
                                                let _e940 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e817];
                                                let _e941 = bitcast<f32>(_e940);
                                                let _e945 = (1f / length(vec3<f32>(_e933, _e937, _e941)));
                                                let _e949 = (_e554 - _e556);
                                                let _e955 = (select(_e949, -(_e949), (_e949 < 0f)) + 0.000001f);
                                                let _e958 = ((_e554 + _e556) + -0.000001f);
                                                let _e961 = clamp(_e568, _e955, select(_e955, _e958, (_e958 > _e955)));
                                                let _e973 = clamp(((((_e554 * _e554) + (_e961 * _e961)) - (_e556 * _e556)) / ((_e554 * 2f) * _e961)), -1f, 1f);
                                                let _e974 = _RNvNtCs_12ornis_gpu_ik6solver16ik_triangle_area(_e554, _e556, _e961);
                                                let _e978 = ((_e974 * 2f) / (_e554 * _e961));
                                                let _e985 = ((_e574 * _e973) + ((_e933 * _e945) * _e978));
                                                let _e986 = ((_e575 * _e973) + ((_e937 * _e945) * _e978));
                                                let _e987 = ((_e576 * _e973) + ((_e941 * _e945) * _e978));
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[0u] = bitcast<u32>(_e985);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[(0u + 1u)] = bitcast<u32>(_e986);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[(0u + 2u)] = bitcast<u32>(_e987);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[0u] = bitcast<u32>(((_e574 * _e961) - (_e554 * _e985)));
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[(0u + 1u)] = bitcast<u32>(((_e575 * _e961) - (_e554 * _e986)));
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[(0u + 2u)] = bitcast<u32>(((_e576 * _e961) - (_e554 * _e987)));
                                                let _e1025 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[0u];
                                                let _e1026 = bitcast<f32>(_e1025);
                                                let _e1031 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[(0u + 1u)];
                                                let _e1032 = bitcast<f32>(_e1031);
                                                let _e1037 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[(0u + 2u)];
                                                let _e1038 = bitcast<f32>(_e1037);
                                                let _e1040 = length(vec3<f32>(_e1026, _e1032, _e1038));
                                                if (_e1040 > 0f) {
                                                    if !((abs(_e1040) <= 1e30f)) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[0u] = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 1u)] = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 2u)] = 0u;
                                                    } else {
                                                        let _e1059 = (1f / _e1040);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[0u] = bitcast<u32>((_e1026 * _e1059));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 1u)] = bitcast<u32>((_e1032 * _e1059));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 2u)] = bitcast<u32>((_e1038 * _e1059));
                                                    }
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[0u] = 0u;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 1u)] = 0u;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 2u)] = 0u;
                                                }
                                                let _e1089 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[0u];
                                                let _e1097 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 1u)];
                                                let _e1107 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 2u)];
                                                if select(false, (bitcast<f32>(_e1107) == 0f), select(false, (bitcast<f32>(_e1097) == 0f), (bitcast<f32>(_e1089) == 0f))) {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 0u;
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[0u] = bitcast<u32>(_e803);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[(0u + 1u)] = bitcast<u32>(_e804);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[(0u + 2u)] = bitcast<u32>(_e805);
                                                    let _e1130 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[0u];
                                                    let _e1131 = bitcast<f32>(_e1130);
                                                    let _e1136 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[(0u + 1u)];
                                                    let _e1137 = bitcast<f32>(_e1136);
                                                    let _e1142 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[(0u + 2u)];
                                                    let _e1143 = bitcast<f32>(_e1142);
                                                    let _e1146 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[0u];
                                                    let _e1147 = bitcast<f32>(_e1146);
                                                    let _e1152 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[(0u + 1u)];
                                                    let _e1153 = bitcast<f32>(_e1152);
                                                    let _e1158 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[(0u + 2u)];
                                                    let _e1159 = bitcast<f32>(_e1158);
                                                    let _e1162 = dot(vec3<f32>(_e1131, _e1137, _e1143), vec3<f32>(_e1147, _e1153, _e1159));
                                                    if (_e1162 > 0.99999976f) {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                    } else {
                                                        if (_e1162 < -0.99999976f) {
                                                            let _e1197 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1143) & 2147483648u)));
                                                            let _e1200 = (-1f / (_e1143 + _e1197));
                                                            let _e1208 = sin(1.5707964f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_1 = cos(1.5707964f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_1 = (_e1208 * -(_e1137));
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_1 = ((_e1197 + ((_e1137 * _e1137) * _e1200)) * _e1208);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_1 = (((_e1131 * _e1137) * _e1200) * _e1208);
                                                        } else {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_1 = (_e1162 + 1f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_1 = cross(vec3<f32>(_e1131, _e1137, _e1143), vec3<f32>(_e1147, _e1153, _e1159)).z;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_1 = cross(vec3<f32>(_e1131, _e1137, _e1143), vec3<f32>(_e1147, _e1153, _e1159)).y;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_1 = cross(vec3<f32>(_e1131, _e1137, _e1143), vec3<f32>(_e1147, _e1153, _e1159)).x;
                                                        }
                                                    }
                                                    let _e1223 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1225 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1227 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1229 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1239 = (1f / sqrt(((_e1223 * _e1223) + ((_e1225 * _e1225) + ((_e1227 * _e1227) + (_e1229 * _e1229))))));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[0u] = bitcast<u32>((_e1229 * _e1239));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 1u)] = bitcast<u32>((_e1227 * _e1239));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 2u)] = bitcast<u32>((_e1225 * _e1239));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 3u)] = bitcast<u32>((_e1223 * _e1239));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[0u] = bitcast<u32>(_e846);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[(0u + 1u)] = bitcast<u32>(_e847);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[(0u + 2u)] = bitcast<u32>(_e848);
                                                    let _e1279 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 3u)];
                                                    let _e1280 = bitcast<f32>(_e1279);
                                                    let _e1283 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[0u];
                                                    let _e1284 = bitcast<f32>(_e1283);
                                                    let _e1289 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 1u)];
                                                    let _e1290 = bitcast<f32>(_e1289);
                                                    let _e1295 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 2u)];
                                                    let _e1296 = bitcast<f32>(_e1295);
                                                    let _e1301 = ((_e1280 * _e1280) - dot(vec3<f32>(_e1284, _e1290, _e1296), vec3<f32>(_e1284, _e1290, _e1296)));
                                                    let _e1304 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[0u];
                                                    let _e1305 = bitcast<f32>(_e1304);
                                                    let _e1310 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[(0u + 1u)];
                                                    let _e1311 = bitcast<f32>(_e1310);
                                                    let _e1316 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[(0u + 2u)];
                                                    let _e1317 = bitcast<f32>(_e1316);
                                                    let _e1325 = (dot(vec3<f32>(_e1305, _e1311, _e1317), vec3<f32>(_e1284, _e1290, _e1296)) * 2f);
                                                    let _e1345 = (_e1280 * 2f);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[0u] = bitcast<u32>(((_e1345 * cross(vec3<f32>(_e1284, _e1290, _e1296), vec3<f32>(_e1305, _e1311, _e1317)).x) + ((_e1301 * _e1305) + (_e1284 * _e1325))));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[(0u + 1u)] = bitcast<u32>((((_e1301 * _e1311) + (_e1290 * _e1325)) + (_e1345 * cross(vec3<f32>(_e1284, _e1290, _e1296), vec3<f32>(_e1305, _e1311, _e1317)).y)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[(0u + 2u)] = bitcast<u32>((((_e1301 * _e1317) + (_e1296 * _e1325)) + (_e1345 * cross(vec3<f32>(_e1284, _e1290, _e1296), vec3<f32>(_e1305, _e1311, _e1317)).z)));
                                                    let _e1367 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[0u];
                                                    let _e1368 = bitcast<f32>(_e1367);
                                                    let _e1373 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[(0u + 1u)];
                                                    let _e1374 = bitcast<f32>(_e1373);
                                                    let _e1379 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[(0u + 2u)];
                                                    let _e1380 = bitcast<f32>(_e1379);
                                                    let _e1383 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[0u];
                                                    let _e1384 = bitcast<f32>(_e1383);
                                                    let _e1389 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 1u)];
                                                    let _e1390 = bitcast<f32>(_e1389);
                                                    let _e1395 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 2u)];
                                                    let _e1396 = bitcast<f32>(_e1395);
                                                    let _e1399 = dot(vec3<f32>(_e1368, _e1374, _e1380), vec3<f32>(_e1384, _e1390, _e1396));
                                                    if (_e1399 > 0.99999976f) {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                    } else {
                                                        if (_e1399 < -0.99999976f) {
                                                            let _e1434 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1380) & 2147483648u)));
                                                            let _e1437 = (-1f / (_e1380 + _e1434));
                                                            let _e1445 = sin(1.5707964f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_1 = cos(1.5707964f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_1 = (_e1445 * -(_e1374));
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_1 = ((_e1434 + ((_e1374 * _e1374) * _e1437)) * _e1445);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_1 = (((_e1368 * _e1374) * _e1437) * _e1445);
                                                        } else {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_1 = (_e1399 + 1f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_1 = cross(vec3<f32>(_e1368, _e1374, _e1380), vec3<f32>(_e1384, _e1390, _e1396)).z;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_1 = cross(vec3<f32>(_e1368, _e1374, _e1380), vec3<f32>(_e1384, _e1390, _e1396)).y;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_1 = cross(vec3<f32>(_e1368, _e1374, _e1380), vec3<f32>(_e1384, _e1390, _e1396)).x;
                                                        }
                                                    }
                                                    let _e1460 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1462 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1464 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1466 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1476 = (1f / sqrt(((_e1460 * _e1460) + ((_e1462 * _e1462) + ((_e1464 * _e1464) + (_e1466 * _e1466))))));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[0u] = bitcast<u32>((_e1466 * _e1476));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 1u)] = bitcast<u32>((_e1464 * _e1476));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 2u)] = bitcast<u32>((_e1462 * _e1476));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 3u)] = bitcast<u32>((_e1460 * _e1476));
                                                    let _e1503 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[0u];
                                                    storage_0_4_[(_e143 + 8u)] = _e1503;
                                                    let _e1512 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 1u)];
                                                    storage_0_4_[(_e143 + 9u)] = _e1512;
                                                    let _e1521 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 2u)];
                                                    storage_0_4_[(_e143 + 10u)] = _e1521;
                                                    let _e1530 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 3u)];
                                                    storage_0_4_[(_e143 + 11u)] = _e1530;
                                                    let _e1537 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[0u];
                                                    storage_0_4_[(_e143 + 12u)] = _e1537;
                                                    let _e1546 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 1u)];
                                                    storage_0_4_[(_e143 + 13u)] = _e1546;
                                                    let _e1555 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 2u)];
                                                    storage_0_4_[(_e143 + 14u)] = _e1555;
                                                    let _e1564 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 3u)];
                                                    storage_0_4_[(_e143 + 15u)] = _e1564;
                                                    let _e1572 = storage_0_2_[((_e349 * 20u) + skeleton_base_1)];
                                                    if (_e1572 < _e349) {
                                                        let _e1576 = ((_e1572 * 36u) + base_1);
                                                        let _e1581 = storage_0_4_[(_e1576 + 16u)];
                                                        let _e1586 = storage_0_4_[(_e1576 + 17u)];
                                                        let _e1591 = storage_0_4_[(_e1576 + 18u)];
                                                        let _e1596 = storage_0_4_[(_e1576 + 19u)];
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_4 = _e1596;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_5 = _e1591;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_6 = _e1586;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_7 = _e1581;
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_4 = 1065353216u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_5 = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_6 = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_7 = 0u;
                                                    }
                                                    let _e1610 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_4;
                                                    let _e1612 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_5;
                                                    let _e1614 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_6;
                                                    let _e1616 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_7;
                                                    storage_0_4_[_e143] = _e1616;
                                                    storage_0_4_[(_e143 + 1u)] = _e1614;
                                                    storage_0_4_[(_e143 + 2u)] = _e1612;
                                                    storage_0_4_[(_e143 + 3u)] = _e1610;
                                                    let _e1638 = storage_0_2_[((_e354 * 20u) + skeleton_base_1)];
                                                    if (_e1638 < _e354) {
                                                        let _e1642 = ((_e1638 * 36u) + base_1);
                                                        let _e1647 = storage_0_4_[(_e1642 + 16u)];
                                                        let _e1652 = storage_0_4_[(_e1642 + 17u)];
                                                        let _e1657 = storage_0_4_[(_e1642 + 18u)];
                                                        let _e1662 = storage_0_4_[(_e1642 + 19u)];
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_ = _e1662;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_1 = _e1657;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_2 = _e1652;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_3 = _e1647;
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_ = 1065353216u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_1 = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_2 = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_3 = 0u;
                                                    }
                                                    let _e1676 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_;
                                                    let _e1678 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_1;
                                                    let _e1680 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_2;
                                                    let _e1682 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_3;
                                                    storage_0_4_[(_e143 + 4u)] = _e1682;
                                                    storage_0_4_[(_e143 + 5u)] = _e1680;
                                                    storage_0_4_[(_e143 + 6u)] = _e1678;
                                                    storage_0_4_[(_e143 + 7u)] = _e1676;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                }
                                                let _e1700 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e1700;
                                            } else {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                            }
                                        }
                                    }
                                } else {
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                }
                            }
                        }
                    }
                }
                let _e1707 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_ret[0u] = _e1707;
                let _e1712 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_ret[0u];
                if (_e1712 == 0u) {
                } else {
                    let _e1717 = storage_0_4_[_e143];
                    let _e1718 = bitcast<f32>(_e1717);
                    let _e1721 = storage_0_4_[(_e143 + 1u)];
                    let _e1722 = bitcast<f32>(_e1721);
                    let _e1725 = storage_0_4_[(_e143 + 2u)];
                    let _e1726 = bitcast<f32>(_e1725);
                    let _e1729 = storage_0_4_[(_e143 + 3u)];
                    let _e1730 = bitcast<f32>(_e1729);
                    let _e1733 = storage_0_4_[_e159];
                    let _e1734 = bitcast<f32>(_e1733);
                    let _e1737 = storage_0_4_[_e161];
                    let _e1738 = bitcast<f32>(_e1737);
                    let _e1741 = storage_0_4_[_e163];
                    let _e1742 = bitcast<f32>(_e1741);
                    let _e1745 = storage_0_4_[_e165];
                    let _e1746 = bitcast<f32>(_e1745);
                    let _e1749 = storage_0_4_[(_e143 + 4u)];
                    let _e1750 = bitcast<f32>(_e1749);
                    let _e1753 = storage_0_4_[(_e143 + 5u)];
                    let _e1754 = bitcast<f32>(_e1753);
                    let _e1757 = storage_0_4_[(_e143 + 6u)];
                    let _e1758 = bitcast<f32>(_e1757);
                    let _e1761 = storage_0_4_[(_e143 + 7u)];
                    let _e1762 = bitcast<f32>(_e1761);
                    let _e1769 = (((_e1738 * _e1758) + ((_e1746 * _e1750) + (_e1734 * _e1762))) - (_e1742 * _e1754));
                    let _e1776 = ((_e1742 * _e1750) + (((_e1746 * _e1754) - (_e1734 * _e1758)) + (_e1738 * _e1762)));
                    let _e1783 = ((_e1742 * _e1762) + (((_e1734 * _e1754) + (_e1746 * _e1758)) - (_e1738 * _e1750)));
                    let _e1790 = ((((_e1746 * _e1762) - (_e1734 * _e1750)) - (_e1738 * _e1754)) - (_e1742 * _e1758));
                    let _e1793 = storage_0_4_[_e159];
                    let _e1794 = bitcast<f32>(_e1793);
                    let _e1797 = storage_0_4_[_e161];
                    let _e1798 = bitcast<f32>(_e1797);
                    let _e1801 = storage_0_4_[_e163];
                    let _e1802 = bitcast<f32>(_e1801);
                    let _e1805 = storage_0_4_[_e165];
                    let _e1806 = bitcast<f32>(_e1805);
                    let _e1809 = storage_0_4_[(_e143 + 12u)];
                    let _e1810 = bitcast<f32>(_e1809);
                    let _e1813 = storage_0_4_[(_e143 + 13u)];
                    let _e1814 = bitcast<f32>(_e1813);
                    let _e1817 = storage_0_4_[(_e143 + 14u)];
                    let _e1818 = bitcast<f32>(_e1817);
                    let _e1821 = storage_0_4_[(_e143 + 15u)];
                    let _e1822 = bitcast<f32>(_e1821);
                    let _e1825 = ((_e260 * 36u) + base_1);
                    let _e1827 = (_e1825 + 4u);
                    let _e1830 = storage_0_4_[_e1827];
                    let _e1831 = bitcast<f32>(_e1830);
                    let _e1833 = (_e1825 + 5u);
                    let _e1836 = storage_0_4_[_e1833];
                    let _e1837 = bitcast<f32>(_e1836);
                    let _e1839 = (_e1825 + 6u);
                    let _e1842 = storage_0_4_[_e1839];
                    let _e1843 = bitcast<f32>(_e1842);
                    let _e1845 = (_e1825 + 7u);
                    let _e1848 = storage_0_4_[_e1845];
                    let _e1849 = bitcast<f32>(_e1848);
                    root_local[0u] = _e1830;
                    root_local[(0u + 1u)] = _e1836;
                    root_local[(0u + 2u)] = _e1842;
                    root_local[(0u + 3u)] = _e1848;
                    let _e1860 = ((_e265 * 36u) + base_1);
                    let _e1862 = (_e1860 + 4u);
                    let _e1865 = storage_0_4_[_e1862];
                    let _e1866 = bitcast<f32>(_e1865);
                    let _e1868 = (_e1860 + 5u);
                    let _e1871 = storage_0_4_[_e1868];
                    let _e1872 = bitcast<f32>(_e1871);
                    let _e1874 = (_e1860 + 6u);
                    let _e1877 = storage_0_4_[_e1874];
                    let _e1878 = bitcast<f32>(_e1877);
                    let _e1880 = (_e1860 + 7u);
                    let _e1883 = storage_0_4_[_e1880];
                    let _e1884 = bitcast<f32>(_e1883);
                    mid_local[0u] = _e1865;
                    mid_local[(0u + 1u)] = _e1871;
                    mid_local[(0u + 2u)] = _e1877;
                    mid_local[(0u + 3u)] = _e1883;
                    let _e1899 = ((((_e1718 * _e1718) + (_e1722 * _e1722)) + (_e1726 * _e1726)) + (_e1730 * _e1730));
                    let _e1901 = (-(_e1718) / _e1899);
                    let _e1903 = (-(_e1722) / _e1899);
                    let _e1905 = (-(_e1726) / _e1899);
                    let _e1906 = (_e1730 / _e1899);
                    let _e1913 = (((_e1903 * _e1802) + ((_e1906 * _e1794) + (_e1901 * _e1806))) - (_e1905 * _e1798));
                    let _e1920 = ((_e1905 * _e1794) + (((_e1906 * _e1798) - (_e1901 * _e1802)) + (_e1903 * _e1806)));
                    let _e1927 = ((_e1905 * _e1806) + (((_e1901 * _e1798) + (_e1906 * _e1802)) - (_e1903 * _e1794)));
                    let _e1934 = ((((_e1906 * _e1806) - (_e1901 * _e1794)) - (_e1903 * _e1798)) - (_e1905 * _e1802));
                    let _e1941 = (((_e1920 * _e1726) + ((_e1934 * _e1718) + (_e1913 * _e1730))) - (_e1927 * _e1722));
                    let _e1948 = ((_e1927 * _e1718) + ((_e1920 * _e1730) + ((_e1934 * _e1722) - (_e1913 * _e1726))));
                    let _e1955 = ((_e1927 * _e1730) + (((_e1913 * _e1722) + (_e1934 * _e1726)) - (_e1920 * _e1718)));
                    let _e1962 = ((((_e1934 * _e1730) - (_e1913 * _e1718)) - (_e1920 * _e1722)) - (_e1927 * _e1726));
                    solved_root[0u] = bitcast<u32>((((_e1948 * _e1843) + ((_e1962 * _e1831) + (_e1941 * _e1849))) - (_e1955 * _e1837)));
                    solved_root[(0u + 1u)] = bitcast<u32>(((_e1955 * _e1831) + (((_e1962 * _e1837) - (_e1941 * _e1843)) + (_e1948 * _e1849))));
                    solved_root[(0u + 2u)] = bitcast<u32>(((_e1955 * _e1849) + (((_e1941 * _e1837) + (_e1962 * _e1843)) - (_e1948 * _e1831))));
                    solved_root[(0u + 3u)] = bitcast<u32>(((((_e1962 * _e1849) - (_e1941 * _e1831)) - (_e1948 * _e1837)) - (_e1955 * _e1843)));
                    let _e2009 = ((_e1790 * _e1790) + ((_e1783 * _e1783) + ((_e1776 * _e1776) + (_e1769 * _e1769))));
                    let _e2011 = (-(_e1769) / _e2009);
                    let _e2013 = (-(_e1776) / _e2009);
                    let _e2015 = (-(_e1783) / _e2009);
                    let _e2016 = (_e1790 / _e2009);
                    let _e2023 = (((_e2013 * _e1818) + ((_e2016 * _e1810) + (_e2011 * _e1822))) - (_e2015 * _e1814));
                    let _e2030 = ((_e2015 * _e1810) + ((_e2013 * _e1822) + ((_e2016 * _e1814) - (_e2011 * _e1818))));
                    let _e2037 = ((_e2015 * _e1822) + (((_e2011 * _e1814) + (_e2016 * _e1818)) - (_e2013 * _e1810)));
                    let _e2044 = ((((_e2016 * _e1822) - (_e2011 * _e1810)) - (_e2013 * _e1814)) - (_e2015 * _e1818));
                    let _e2051 = (((_e1783 * _e2030) + ((_e1769 * _e2044) + (_e1790 * _e2023))) - (_e1776 * _e2037));
                    let _e2058 = ((_e1769 * _e2037) + ((_e1790 * _e2030) + ((_e1776 * _e2044) - (_e1783 * _e2023))));
                    let _e2065 = ((_e1790 * _e2037) + (((_e1776 * _e2023) + (_e1783 * _e2044)) - (_e1769 * _e2030)));
                    let _e2072 = ((((_e1790 * _e2044) - (_e1769 * _e2023)) - (_e1776 * _e2030)) - (_e1783 * _e2037));
                    solved_mid[0u] = bitcast<u32>((((_e2058 * _e1878) + ((_e2072 * _e1866) + (_e2051 * _e1884))) - (_e2065 * _e1872)));
                    solved_mid[(0u + 1u)] = bitcast<u32>(((_e2065 * _e1866) + (((_e2072 * _e1872) - (_e2051 * _e1878)) + (_e2058 * _e1884))));
                    solved_mid[(0u + 2u)] = bitcast<u32>(((_e2065 * _e1884) + (((_e2051 * _e1872) + (_e2072 * _e1878)) - (_e2058 * _e1866))));
                    solved_mid[(0u + 3u)] = bitcast<u32>(((((_e2072 * _e1884) - (_e2051 * _e1866)) - (_e2058 * _e1872)) - (_e2065 * _e1878)));
                    if !((_e276 >= 1f)) {
                        let _e2118 = root_local[0u];
                        let _e2119 = bitcast<f32>(_e2118);
                        let _e2122 = solved_root[0u];
                        let _e2123 = bitcast<f32>(_e2122);
                        let _e2129 = root_local[(0u + 1u)];
                        let _e2130 = bitcast<f32>(_e2129);
                        let _e2135 = solved_root[(0u + 1u)];
                        let _e2136 = bitcast<f32>(_e2135);
                        let _e2143 = root_local[(0u + 2u)];
                        let _e2144 = bitcast<f32>(_e2143);
                        let _e2149 = solved_root[(0u + 2u)];
                        let _e2150 = bitcast<f32>(_e2149);
                        let _e2157 = root_local[(0u + 3u)];
                        let _e2158 = bitcast<f32>(_e2157);
                        let _e2163 = solved_root[(0u + 3u)];
                        let _e2164 = bitcast<f32>(_e2163);
                        let _e2166 = ((((_e2119 * _e2123) + (_e2130 * _e2136)) + (_e2144 * _e2150)) + (_e2158 * _e2164));
                        if (_e2166 < 0f) {
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e2164);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e2150);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e2136);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e2123);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e2166);
                        } else {
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e2164;
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e2150;
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e2136;
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e2123;
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e2166;
                        }
                        let _e2185 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                        let _e2187 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                        let _e2189 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                        let _e2191 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                        let _e2193 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                        if (_e2193 > 0.9999999f) {
                            let _e2197 = (1f - _e276);
                            let _e2200 = ((_e2197 * _e2119) + (_e276 * _e2191));
                            let _e2203 = ((_e2197 * _e2130) + (_e276 * _e2189));
                            let _e2206 = ((_e2197 * _e2144) + (_e276 * _e2187));
                            let _e2209 = ((_e2197 * _e2158) + (_e276 * _e2185));
                            let _e2219 = (1f / sqrt(((_e2209 * _e2209) + ((_e2206 * _e2206) + ((_e2203 * _e2203) + (_e2200 * _e2200))))));
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e2209 * _e2219);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e2206 * _e2219);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e2203 * _e2219);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e2200 * _e2219);
                        } else {
                            let _e2234 = select(_e2193, -(_e2193), (_e2193 < 0f));
                            let _e2236 = (1f - _e2234);
                            let _e2264 = (((_e2234 * ((_e2234 * ((_e2234 * ((_e2234 * ((_e2234 * ((_e2234 * (0.00667009f - (_e2234 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e2236, 0f, (_e2236 < 0f))));
                            let _e2267 = select(_e2264, (3.1415927f - _e2264), !((_e2193 >= 0f)));
                            let _e2271 = sin(((1f - _e276) * _e2267));
                            let _e2273 = sin((_e276 * _e2267));
                            let _e2276 = (1f / sin(_e2267));
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e2158 * _e2271) + (_e2185 * _e2273)) * _e2276);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e2144 * _e2271) + (_e2187 * _e2273)) * _e2276);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e2130 * _e2271) + (_e2189 * _e2273)) * _e2276);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e2119 * _e2271) + (_e2191 * _e2273)) * _e2276);
                        }
                        let _e2298 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                        let _e2300 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                        let _e2302 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                        let _e2304 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                        root_value[0u] = bitcast<u32>(_e2304);
                        root_value[(0u + 1u)] = bitcast<u32>(_e2302);
                        root_value[(0u + 2u)] = bitcast<u32>(_e2300);
                        root_value[(0u + 3u)] = bitcast<u32>(_e2298);
                        let _e2325 = mid_local[0u];
                        let _e2326 = bitcast<f32>(_e2325);
                        let _e2329 = solved_mid[0u];
                        let _e2330 = bitcast<f32>(_e2329);
                        let _e2336 = mid_local[(0u + 1u)];
                        let _e2337 = bitcast<f32>(_e2336);
                        let _e2342 = solved_mid[(0u + 1u)];
                        let _e2343 = bitcast<f32>(_e2342);
                        let _e2350 = mid_local[(0u + 2u)];
                        let _e2351 = bitcast<f32>(_e2350);
                        let _e2356 = solved_mid[(0u + 2u)];
                        let _e2357 = bitcast<f32>(_e2356);
                        let _e2364 = mid_local[(0u + 3u)];
                        let _e2365 = bitcast<f32>(_e2364);
                        let _e2370 = solved_mid[(0u + 3u)];
                        let _e2371 = bitcast<f32>(_e2370);
                        let _e2373 = ((((_e2326 * _e2330) + (_e2337 * _e2343)) + (_e2351 * _e2357)) + (_e2365 * _e2371));
                        if (_e2373 < 0f) {
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e2371);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e2357);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e2343);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e2330);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e2373);
                        } else {
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e2371;
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e2357;
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e2343;
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e2330;
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e2373;
                        }
                        let _e2392 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                        let _e2394 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                        let _e2396 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                        let _e2398 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                        let _e2400 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                        if (_e2400 > 0.9999999f) {
                            let _e2404 = (1f - _e276);
                            let _e2407 = ((_e2404 * _e2326) + (_e276 * _e2398));
                            let _e2410 = ((_e2404 * _e2337) + (_e276 * _e2396));
                            let _e2413 = ((_e2404 * _e2351) + (_e276 * _e2394));
                            let _e2416 = ((_e2404 * _e2365) + (_e276 * _e2392));
                            let _e2426 = (1f / sqrt(((_e2416 * _e2416) + ((_e2413 * _e2413) + ((_e2410 * _e2410) + (_e2407 * _e2407))))));
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e2416 * _e2426);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e2413 * _e2426);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e2410 * _e2426);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e2407 * _e2426);
                        } else {
                            let _e2441 = select(_e2400, -(_e2400), (_e2400 < 0f));
                            let _e2443 = (1f - _e2441);
                            let _e2471 = (((_e2441 * ((_e2441 * ((_e2441 * ((_e2441 * ((_e2441 * ((_e2441 * (0.00667009f - (_e2441 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e2443, 0f, (_e2443 < 0f))));
                            let _e2474 = select(_e2471, (3.1415927f - _e2471), !((_e2400 >= 0f)));
                            let _e2478 = sin(((1f - _e276) * _e2474));
                            let _e2480 = sin((_e276 * _e2474));
                            let _e2483 = (1f / sin(_e2474));
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e2365 * _e2478) + (_e2392 * _e2480)) * _e2483);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e2351 * _e2478) + (_e2394 * _e2480)) * _e2483);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e2337 * _e2478) + (_e2396 * _e2480)) * _e2483);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e2326 * _e2478) + (_e2398 * _e2480)) * _e2483);
                        }
                        let _e2505 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                        let _e2507 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                        let _e2509 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                        let _e2511 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_197_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                        mid_value[0u] = bitcast<u32>(_e2511);
                        mid_value[(0u + 1u)] = bitcast<u32>(_e2509);
                        mid_value[(0u + 2u)] = bitcast<u32>(_e2507);
                        mid_value[(0u + 3u)] = bitcast<u32>(_e2505);
                    } else {
                        let _e2532 = solved_root[0u];
                        root_value[0u] = _e2532;
                        let _e2539 = solved_root[(0u + 1u)];
                        root_value[(0u + 1u)] = _e2539;
                        let _e2548 = solved_root[(0u + 2u)];
                        root_value[(0u + 2u)] = _e2548;
                        let _e2557 = solved_root[(0u + 3u)];
                        root_value[(0u + 3u)] = _e2557;
                        let _e2564 = solved_mid[0u];
                        mid_value[0u] = _e2564;
                        let _e2571 = solved_mid[(0u + 1u)];
                        mid_value[(0u + 1u)] = _e2571;
                        let _e2580 = solved_mid[(0u + 2u)];
                        mid_value[(0u + 2u)] = _e2580;
                        let _e2589 = solved_mid[(0u + 3u)];
                        mid_value[(0u + 3u)] = _e2589;
                    }
                    let _e2596 = root_value[0u];
                    storage_0_4_[_e1827] = _e2596;
                    let _e2601 = root_value[(0u + 1u)];
                    storage_0_4_[_e1833] = _e2601;
                    let _e2606 = root_value[(0u + 2u)];
                    storage_0_4_[_e1839] = _e2606;
                    let _e2611 = root_value[(0u + 3u)];
                    storage_0_4_[_e1845] = _e2611;
                    let _e2616 = mid_value[0u];
                    storage_0_4_[_e1862] = _e2616;
                    let _e2621 = mid_value[(0u + 1u)];
                    storage_0_4_[_e1868] = _e2621;
                    let _e2626 = mid_value[(0u + 2u)];
                    storage_0_4_[_e1874] = _e2626;
                    let _e2631 = mid_value[(0u + 3u)];
                    storage_0_4_[_e1880] = _e2631;
                }
            }
            case 1u: {
                let _e2638 = storage_0_3_[(_e252 + 1u)];
                let _e2643 = storage_0_3_[(_e252 + 12u)];
                let _e2644 = bitcast<f32>(_e2643);
                let _e2649 = storage_0_3_[(_e252 + 4u)];
                let _e2650 = bitcast<f32>(_e2649);
                let _e2655 = storage_0_3_[(_e252 + 5u)];
                let _e2656 = bitcast<f32>(_e2655);
                let _e2661 = storage_0_3_[(_e252 + 6u)];
                let _e2662 = bitcast<f32>(_e2661);
                let _e2667 = storage_0_3_[(_e252 + 8u)];
                let _e2668 = bitcast<f32>(_e2667);
                let _e2673 = storage_0_3_[(_e252 + 9u)];
                let _e2674 = bitcast<f32>(_e2673);
                let _e2679 = storage_0_3_[(_e252 + 10u)];
                let _e2680 = bitcast<f32>(_e2679);
                aim[0u] = _e2667;
                aim[(0u + 1u)] = _e2673;
                aim[(0u + 2u)] = _e2679;
                if ((_e2638 >= joint_count_1) | (_e2644 <= 0f)) {
                } else {
                    if !((abs(_e2650) <= 1e30f)) {
                    } else {
                        if !((abs(_e2656) <= 1e30f)) {
                        } else {
                            if !((abs(_e2662) <= 1e30f)) {
                            } else {
                                if ((!((abs(_e2668) <= 1e30f)) | !((abs(_e2674) <= 1e30f))) | !((abs(_e2680) <= 1e30f))) {
                                } else {
                                    if (dot(vec3<f32>(_e2668, _e2674, _e2680), vec3<f32>(_e2668, _e2674, _e2680)) > 0.000000000001f) {
                                        _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                        let _e2724 = ((_e2638 * 36u) + base_1);
                                        let _e2729 = storage_0_4_[(_e2724 + 12u)];
                                        let _e2735 = storage_0_4_[(_e2724 + 13u)];
                                        let _e2741 = storage_0_4_[(_e2724 + 14u)];
                                        let _e2743 = (_e2650 - bitcast<f32>(_e2729));
                                        let _e2744 = (_e2656 - bitcast<f32>(_e2735));
                                        let _e2745 = (_e2662 - bitcast<f32>(_e2741));
                                        offset[0u] = bitcast<u32>(_e2743);
                                        offset[(0u + 1u)] = bitcast<u32>(_e2744);
                                        offset[(0u + 2u)] = bitcast<u32>(_e2745);
                                        let _e2759 = storage_0_4_[(_e2724 + 16u)];
                                        let _e2764 = storage_0_4_[(_e2724 + 17u)];
                                        let _e2769 = storage_0_4_[(_e2724 + 18u)];
                                        let _e2774 = storage_0_4_[(_e2724 + 19u)];
                                        _29_[0u] = _e2759;
                                        _29_[(0u + 1u)] = _e2764;
                                        _29_[(0u + 2u)] = _e2769;
                                        _29_[(0u + 3u)] = _e2774;
                                        let _e2787 = _29_[(0u + 3u)];
                                        let _e2788 = bitcast<f32>(_e2787);
                                        let _e2791 = _29_[0u];
                                        let _e2792 = bitcast<f32>(_e2791);
                                        let _e2797 = _29_[(0u + 1u)];
                                        let _e2798 = bitcast<f32>(_e2797);
                                        let _e2803 = _29_[(0u + 2u)];
                                        let _e2804 = bitcast<f32>(_e2803);
                                        let _e2809 = ((_e2788 * _e2788) - dot(vec3<f32>(_e2792, _e2798, _e2804), vec3<f32>(_e2792, _e2798, _e2804)));
                                        let _e2812 = aim[0u];
                                        let _e2813 = bitcast<f32>(_e2812);
                                        let _e2818 = aim[(0u + 1u)];
                                        let _e2819 = bitcast<f32>(_e2818);
                                        let _e2824 = aim[(0u + 2u)];
                                        let _e2825 = bitcast<f32>(_e2824);
                                        let _e2833 = (dot(vec3<f32>(_e2813, _e2819, _e2825), vec3<f32>(_e2792, _e2798, _e2804)) * 2f);
                                        let _e2853 = (_e2788 * 2f);
                                        current_1[0u] = bitcast<u32>(((_e2853 * cross(vec3<f32>(_e2792, _e2798, _e2804), vec3<f32>(_e2813, _e2819, _e2825)).x) + ((_e2809 * _e2813) + (_e2792 * _e2833))));
                                        current_1[(0u + 1u)] = bitcast<u32>((((_e2809 * _e2819) + (_e2798 * _e2833)) + (_e2853 * cross(vec3<f32>(_e2792, _e2798, _e2804), vec3<f32>(_e2813, _e2819, _e2825)).y)));
                                        current_1[(0u + 2u)] = bitcast<u32>((((_e2809 * _e2825) + (_e2804 * _e2833)) + (_e2853 * cross(vec3<f32>(_e2792, _e2798, _e2804), vec3<f32>(_e2813, _e2819, _e2825)).z)));
                                        if ((!((abs(_e2743) <= 1e30f)) | !((abs(_e2744) <= 1e30f))) | !((abs(_e2745) <= 1e30f))) {
                                        } else {
                                            if (dot(vec3<f32>(_e2743, _e2744, _e2745), vec3<f32>(_e2743, _e2744, _e2745)) > 0.000000000001f) {
                                                let _e2894 = current_1[0u];
                                                let _e2895 = bitcast<f32>(_e2894);
                                                let _e2898 = current_1[(0u + 1u)];
                                                let _e2899 = bitcast<f32>(_e2898);
                                                let _e2902 = current_1[(0u + 2u)];
                                                let _e2903 = bitcast<f32>(_e2902);
                                                if ((!((abs(_e2895) <= 1e30f)) | !((abs(_e2899) <= 1e30f))) | !((abs(_e2903) <= 1e30f))) {
                                                } else {
                                                    if (dot(vec3<f32>(_e2895, _e2899, _e2903), vec3<f32>(_e2895, _e2899, _e2903)) > 0.000000000001f) {
                                                        let _e2928 = current_1[0u];
                                                        let _e2929 = bitcast<f32>(_e2928);
                                                        let _e2934 = current_1[(0u + 1u)];
                                                        let _e2935 = bitcast<f32>(_e2934);
                                                        let _e2940 = current_1[(0u + 2u)];
                                                        let _e2941 = bitcast<f32>(_e2940);
                                                        let _e2945 = (1f / length(vec3<f32>(_e2929, _e2935, _e2941)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[0u] = bitcast<u32>((_e2929 * _e2945));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 1u)] = bitcast<u32>((_e2935 * _e2945));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 2u)] = bitcast<u32>((_e2941 * _e2945));
                                                        let _e2964 = offset[0u];
                                                        let _e2965 = bitcast<f32>(_e2964);
                                                        let _e2970 = offset[(0u + 1u)];
                                                        let _e2971 = bitcast<f32>(_e2970);
                                                        let _e2976 = offset[(0u + 2u)];
                                                        let _e2977 = bitcast<f32>(_e2976);
                                                        let _e2981 = (1f / length(vec3<f32>(_e2965, _e2971, _e2977)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[0u] = bitcast<u32>((_e2965 * _e2981));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 1u)] = bitcast<u32>((_e2971 * _e2981));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 2u)] = bitcast<u32>((_e2977 * _e2981));
                                                        let _e3000 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[0u];
                                                        let _e3001 = bitcast<f32>(_e3000);
                                                        let _e3006 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 1u)];
                                                        let _e3007 = bitcast<f32>(_e3006);
                                                        let _e3012 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 2u)];
                                                        let _e3013 = bitcast<f32>(_e3012);
                                                        let _e3016 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[0u];
                                                        let _e3017 = bitcast<f32>(_e3016);
                                                        let _e3022 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 1u)];
                                                        let _e3023 = bitcast<f32>(_e3022);
                                                        let _e3028 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 2u)];
                                                        let _e3029 = bitcast<f32>(_e3028);
                                                        let _e3032 = dot(vec3<f32>(_e3001, _e3007, _e3013), vec3<f32>(_e3017, _e3023, _e3029));
                                                        if (_e3032 > 0.99999976f) {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        } else {
                                                            if (_e3032 < -0.99999976f) {
                                                                let _e3067 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e3013) & 2147483648u)));
                                                                let _e3070 = (-1f / (_e3013 + _e3067));
                                                                let _e3078 = sin(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e3078 * -(_e3007));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e3067 + ((_e3007 * _e3007) * _e3070)) * _e3078);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e3001 * _e3007) * _e3070) * _e3078);
                                                            } else {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e3032 + 1f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3001, _e3007, _e3013), vec3<f32>(_e3017, _e3023, _e3029)).z;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3001, _e3007, _e3013), vec3<f32>(_e3017, _e3023, _e3029)).y;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3001, _e3007, _e3013), vec3<f32>(_e3017, _e3023, _e3029)).x;
                                                            }
                                                        }
                                                        let _e3093 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3095 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3097 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3099 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3109 = (1f / sqrt(((_e3093 * _e3093) + ((_e3095 * _e3095) + ((_e3097 * _e3097) + (_e3099 * _e3099))))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[0u] = bitcast<u32>((_e3099 * _e3109));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 1u)] = bitcast<u32>((_e3097 * _e3109));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 2u)] = bitcast<u32>((_e3095 * _e3109));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 3u)] = bitcast<u32>((_e3093 * _e3109));
                                                        let _e3137 = storage_0_2_[((_e2638 * 20u) + skeleton_base_1)];
                                                        if (_e3137 < _e2638) {
                                                            let _e3141 = ((_e3137 * 36u) + base_1);
                                                            let _e3146 = storage_0_4_[(_e3141 + 16u)];
                                                            let _e3152 = storage_0_4_[(_e3141 + 17u)];
                                                            let _e3158 = storage_0_4_[(_e3141 + 18u)];
                                                            let _e3164 = storage_0_4_[(_e3141 + 19u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3164);
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3158);
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3152);
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3146);
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        }
                                                        let _e3179 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3181 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3183 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3185 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3192 = ((_e3179 * _e3179) + ((_e3181 * _e3181) + ((_e3183 * _e3183) + (_e3185 * _e3185))));
                                                        let _e3194 = (-(_e3185) / _e3192);
                                                        let _e3196 = (-(_e3183) / _e3192);
                                                        let _e3198 = (-(_e3181) / _e3192);
                                                        let _e3199 = (_e3179 / _e3192);
                                                        let _e3202 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[0u];
                                                        let _e3203 = bitcast<f32>(_e3202);
                                                        let _e3208 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 1u)];
                                                        let _e3209 = bitcast<f32>(_e3208);
                                                        let _e3214 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 2u)];
                                                        let _e3215 = bitcast<f32>(_e3214);
                                                        let _e3220 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 3u)];
                                                        let _e3221 = bitcast<f32>(_e3220);
                                                        let _e3228 = (((_e3215 * _e3196) + ((_e3203 * _e3199) + (_e3221 * _e3194))) - (_e3209 * _e3198));
                                                        let _e3235 = ((_e3203 * _e3198) + ((_e3221 * _e3196) + ((_e3209 * _e3199) - (_e3215 * _e3194))));
                                                        let _e3242 = ((_e3221 * _e3198) + (((_e3209 * _e3194) + (_e3215 * _e3199)) - (_e3203 * _e3196)));
                                                        let _e3249 = ((((_e3221 * _e3199) - (_e3203 * _e3194)) - (_e3209 * _e3196)) - (_e3215 * _e3198));
                                                        let _e3252 = ((_e2638 * 36u) + base_1);
                                                        let _e3257 = storage_0_4_[(_e3252 + 16u)];
                                                        let _e3258 = bitcast<f32>(_e3257);
                                                        let _e3263 = storage_0_4_[(_e3252 + 17u)];
                                                        let _e3264 = bitcast<f32>(_e3263);
                                                        let _e3269 = storage_0_4_[(_e3252 + 18u)];
                                                        let _e3270 = bitcast<f32>(_e3269);
                                                        let _e3275 = storage_0_4_[(_e3252 + 19u)];
                                                        let _e3276 = bitcast<f32>(_e3275);
                                                        solved_2[0u] = bitcast<u32>((((_e3235 * _e3270) + ((_e3249 * _e3258) + (_e3228 * _e3276))) - (_e3242 * _e3264)));
                                                        solved_2[(0u + 1u)] = bitcast<u32>(((_e3242 * _e3258) + ((_e3235 * _e3276) + ((_e3249 * _e3264) - (_e3228 * _e3270)))));
                                                        solved_2[(0u + 2u)] = bitcast<u32>(((_e3242 * _e3276) + (((_e3228 * _e3264) + (_e3249 * _e3270)) - (_e3235 * _e3258))));
                                                        solved_2[(0u + 3u)] = bitcast<u32>(((((_e3249 * _e3276) - (_e3228 * _e3258)) - (_e3235 * _e3264)) - (_e3242 * _e3270)));
                                                        let _e3324 = (_e2724 + 4u);
                                                        let _e3327 = storage_0_4_[_e3324];
                                                        let _e3329 = (_e2724 + 5u);
                                                        let _e3332 = storage_0_4_[_e3329];
                                                        let _e3334 = (_e2724 + 6u);
                                                        let _e3337 = storage_0_4_[_e3334];
                                                        let _e3339 = (_e2724 + 7u);
                                                        let _e3342 = storage_0_4_[_e3339];
                                                        local_2[0u] = _e3327;
                                                        local_2[(0u + 1u)] = _e3332;
                                                        local_2[(0u + 2u)] = _e3337;
                                                        local_2[(0u + 3u)] = _e3342;
                                                        if !((_e2644 >= 1f)) {
                                                            let _e3356 = local_2[0u];
                                                            let _e3357 = bitcast<f32>(_e3356);
                                                            let _e3360 = solved_2[0u];
                                                            let _e3361 = bitcast<f32>(_e3360);
                                                            let _e3367 = local_2[(0u + 1u)];
                                                            let _e3368 = bitcast<f32>(_e3367);
                                                            let _e3373 = solved_2[(0u + 1u)];
                                                            let _e3374 = bitcast<f32>(_e3373);
                                                            let _e3381 = local_2[(0u + 2u)];
                                                            let _e3382 = bitcast<f32>(_e3381);
                                                            let _e3387 = solved_2[(0u + 2u)];
                                                            let _e3388 = bitcast<f32>(_e3387);
                                                            let _e3395 = local_2[(0u + 3u)];
                                                            let _e3396 = bitcast<f32>(_e3395);
                                                            let _e3401 = solved_2[(0u + 3u)];
                                                            let _e3402 = bitcast<f32>(_e3401);
                                                            let _e3404 = ((((_e3357 * _e3361) + (_e3368 * _e3374)) + (_e3382 * _e3388)) + (_e3396 * _e3402));
                                                            if (_e3404 < 0f) {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e3402);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e3388);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e3374);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e3361);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e3404);
                                                            } else {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e3402;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e3388;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e3374;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e3361;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e3404;
                                                            }
                                                            let _e3423 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e3425 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e3427 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e3429 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e3431 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                            if (_e3431 > 0.9999999f) {
                                                                let _e3435 = (1f - _e2644);
                                                                let _e3438 = ((_e3435 * _e3357) + (_e2644 * _e3429));
                                                                let _e3441 = ((_e3435 * _e3368) + (_e2644 * _e3427));
                                                                let _e3444 = ((_e3435 * _e3382) + (_e2644 * _e3425));
                                                                let _e3447 = ((_e3435 * _e3396) + (_e2644 * _e3423));
                                                                let _e3457 = (1f / sqrt(((_e3447 * _e3447) + ((_e3444 * _e3444) + ((_e3441 * _e3441) + (_e3438 * _e3438))))));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e3447 * _e3457);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e3444 * _e3457);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e3441 * _e3457);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e3438 * _e3457);
                                                            } else {
                                                                let _e3472 = select(_e3431, -(_e3431), (_e3431 < 0f));
                                                                let _e3474 = (1f - _e3472);
                                                                let _e3502 = (((_e3472 * ((_e3472 * ((_e3472 * ((_e3472 * ((_e3472 * ((_e3472 * (0.00667009f - (_e3472 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e3474, 0f, (_e3474 < 0f))));
                                                                let _e3505 = select(_e3502, (3.1415927f - _e3502), !((_e3431 >= 0f)));
                                                                let _e3509 = sin(((1f - _e2644) * _e3505));
                                                                let _e3511 = sin((_e2644 * _e3505));
                                                                let _e3514 = (1f / sin(_e3505));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e3396 * _e3509) + (_e3423 * _e3511)) * _e3514);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e3382 * _e3509) + (_e3425 * _e3511)) * _e3514);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e3368 * _e3509) + (_e3427 * _e3511)) * _e3514);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e3357 * _e3509) + (_e3429 * _e3511)) * _e3514);
                                                            }
                                                            let _e3536 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e3538 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e3540 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e3542 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                            value_1[0u] = bitcast<u32>(_e3542);
                                                            value_1[(0u + 1u)] = bitcast<u32>(_e3540);
                                                            value_1[(0u + 2u)] = bitcast<u32>(_e3538);
                                                            value_1[(0u + 3u)] = bitcast<u32>(_e3536);
                                                        } else {
                                                            let _e3563 = solved_2[0u];
                                                            value_1[0u] = _e3563;
                                                            let _e3570 = solved_2[(0u + 1u)];
                                                            value_1[(0u + 1u)] = _e3570;
                                                            let _e3579 = solved_2[(0u + 2u)];
                                                            value_1[(0u + 2u)] = _e3579;
                                                            let _e3588 = solved_2[(0u + 3u)];
                                                            value_1[(0u + 3u)] = _e3588;
                                                        }
                                                        let _e3595 = value_1[0u];
                                                        storage_0_4_[_e3324] = _e3595;
                                                        let _e3600 = value_1[(0u + 1u)];
                                                        storage_0_4_[_e3329] = _e3600;
                                                        let _e3605 = value_1[(0u + 2u)];
                                                        storage_0_4_[_e3334] = _e3605;
                                                        let _e3610 = value_1[(0u + 3u)];
                                                        storage_0_4_[_e3339] = _e3610;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            case 2u: {
                let _e3614 = (_e252 + 1u);
                let _e3617 = storage_0_3_[_e3614];
                let _e3619 = (_e252 + 2u);
                let _e3622 = storage_0_3_[_e3619];
                let _e3627 = storage_0_3_[(_e252 + 12u)];
                let _e3628 = bitcast<f32>(_e3627);
                let _e3630 = (_e252 + 4u);
                let _e3633 = storage_0_3_[_e3630];
                let _e3634 = bitcast<f32>(_e3633);
                let _e3636 = (_e252 + 5u);
                let _e3639 = storage_0_3_[_e3636];
                let _e3640 = bitcast<f32>(_e3639);
                let _e3642 = (_e252 + 6u);
                let _e3645 = storage_0_3_[_e3642];
                let _e3646 = bitcast<f32>(_e3645);
                if !((_e3628 <= 0f)) {
                    if ((_e3617 == _e3622) | ((_e3622 >= joint_count_1) | ((_e3617 >= joint_count_1) | ((!((abs(_e3634) <= 1e30f)) | !((abs(_e3640) <= 1e30f))) | !((abs(_e3646) <= 1e30f)))))) {
                    } else {
                        let _e3672 = ((_e3622 * 20u) + skeleton_base_1);
                        let _e3675 = storage_0_2_[_e3672];
                        if (_e3675 < joint_count_1) {
                            cursor_u002e_sroa_u002e_0_u002e_014_ = _e3675;
                            step_u002e_sroa_u002e_0_u002e_013_ = 0u;
                            loop {
                                let _e3681 = cursor_u002e_sroa_u002e_0_u002e_014_;
                                let _e3683 = step_u002e_sroa_u002e_0_u002e_013_;
                                if (_e3681 == _e3617) {
                                    joint_u002e_sroa_u002e_0_5 = 0u;
                                    exit_id = 1u;
                                    break;
                                } else {
                                    let _e3690 = storage_0_2_[((_e3681 * 20u) + skeleton_base_1)];
                                    let _e3692 = (_e3683 + 1u);
                                    if ((_e3692 < joint_count_1) & (_e3690 < joint_count_1)) {
                                        cursor_u002e_sroa_u002e_0_u002e_014_ = _e3690;
                                        step_u002e_sroa_u002e_0_u002e_013_ = _e3692;
                                        continue;
                                    } else {
                                        exit_id = 2u;
                                        break;
                                    }
                                }
                            }
                            let _e3707 = exit_id;
                            if (_e3707 == 1u) {
                                loop {
                                    let _e3711 = joint_u002e_sroa_u002e_0_5;
                                    let _e3714 = ((_e3711 * 36u) + base_1);
                                    let _e3719 = storage_0_4_[(_e3714 + 4u)];
                                    let _e3724 = storage_0_4_[(_e3714 + 5u)];
                                    let _e3729 = storage_0_4_[(_e3714 + 6u)];
                                    let _e3734 = storage_0_4_[(_e3714 + 7u)];
                                    storage_0_4_[(_e3714 + 20u)] = _e3719;
                                    storage_0_4_[(_e3714 + 21u)] = _e3724;
                                    storage_0_4_[(_e3714 + 22u)] = _e3729;
                                    storage_0_4_[(_e3714 + 23u)] = _e3734;
                                    let _e3752 = (_e3711 + 1u);
                                    if (_e3752 == joint_count_1) {
                                        break;
                                    } else {
                                        joint_u002e_sroa_u002e_0_5 = _e3752;
                                        continue;
                                    }
                                }
                                let _e3757 = ((_e3622 * 36u) + base_1);
                                moved_u002e_sroa_u002e_0_ = 0u;
                                iteration_u002e_sroa_u002e_0_ = 0u;
                                loop {
                                    let _e3769 = moved_u002e_sroa_u002e_0_;
                                    let _e3771 = iteration_u002e_sroa_u002e_0_;
                                    _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                    let _e3774 = storage_0_4_[(_e3757 + 12u)];
                                    let _e3778 = storage_0_4_[(_e3757 + 13u)];
                                    let _e3782 = storage_0_4_[(_e3757 + 14u)];
                                    if !((length(vec3<f32>((bitcast<f32>(_e3774) - _e3634), (bitcast<f32>(_e3778) - _e3640), (bitcast<f32>(_e3782) - _e3646))) <= 0.0001f)) {
                                        let _e3794 = storage_0_3_[_e3614];
                                        let _e3797 = storage_0_3_[_e3619];
                                        let _e3803 = storage_0_2_[((_e3797 * 20u) + skeleton_base_1)];
                                        if (_e3803 < joint_count_1) {
                                            moved_u002e_sroa_u002e_0_u002e_026_ = 0u;
                                            cursor_u002e_sroa_u002e_0_u002e_024_ = _e3803;
                                            step_u002e_sroa_u002e_0_u002e_022_ = 0u;
                                            loop {
                                                let _e3811 = moved_u002e_sroa_u002e_0_u002e_026_;
                                                let _e3813 = cursor_u002e_sroa_u002e_0_u002e_024_;
                                                let _e3815 = step_u002e_sroa_u002e_0_u002e_022_;
                                                let _e3818 = storage_0_3_[_e3619];
                                                let _e3821 = storage_0_3_[_e3630];
                                                let _e3825 = storage_0_3_[_e3636];
                                                let _e3829 = storage_0_3_[_e3642];
                                                let _e3833 = ((_e3818 * 36u) + base_1);
                                                let _e3838 = storage_0_4_[(_e3833 + 12u)];
                                                let _e3844 = storage_0_4_[(_e3833 + 13u)];
                                                let _e3850 = storage_0_4_[(_e3833 + 14u)];
                                                let _e3854 = ((_e3813 * 36u) + base_1);
                                                let _e3859 = storage_0_4_[(_e3854 + 12u)];
                                                let _e3860 = bitcast<f32>(_e3859);
                                                let _e3865 = storage_0_4_[(_e3854 + 13u)];
                                                let _e3866 = bitcast<f32>(_e3865);
                                                let _e3871 = storage_0_4_[(_e3854 + 14u)];
                                                let _e3872 = bitcast<f32>(_e3871);
                                                let _e3873 = (bitcast<f32>(_e3838) - _e3860);
                                                let _e3874 = (bitcast<f32>(_e3844) - _e3866);
                                                let _e3875 = (bitcast<f32>(_e3850) - _e3872);
                                                to_tip[0u] = bitcast<u32>(_e3873);
                                                to_tip[(0u + 1u)] = bitcast<u32>(_e3874);
                                                to_tip[(0u + 2u)] = bitcast<u32>(_e3875);
                                                let _e3885 = (bitcast<f32>(_e3821) - _e3860);
                                                let _e3886 = (bitcast<f32>(_e3825) - _e3866);
                                                let _e3887 = (bitcast<f32>(_e3829) - _e3872);
                                                to_target[0u] = bitcast<u32>(_e3885);
                                                to_target[(0u + 1u)] = bitcast<u32>(_e3886);
                                                to_target[(0u + 2u)] = bitcast<u32>(_e3887);
                                                if ((!((abs(_e3873) <= 1e30f)) | !((abs(_e3874) <= 1e30f))) | !((abs(_e3875) <= 1e30f))) {
                                                    _0_u002e_sroa_u002e_0_u002e_1_ = _e3811;
                                                } else {
                                                    if (dot(vec3<f32>(_e3873, _e3874, _e3875), vec3<f32>(_e3873, _e3874, _e3875)) > 0.000000000001f) {
                                                        if ((!((abs(_e3885) <= 1e30f)) | !((abs(_e3886) <= 1e30f))) | !((abs(_e3887) <= 1e30f))) {
                                                            _0_u002e_sroa_u002e_0_u002e_1_ = _e3811;
                                                        } else {
                                                            if (dot(vec3<f32>(_e3885, _e3886, _e3887), vec3<f32>(_e3885, _e3886, _e3887)) > 0.000000000001f) {
                                                                let _e3942 = to_tip[0u];
                                                                let _e3943 = bitcast<f32>(_e3942);
                                                                let _e3948 = to_tip[(0u + 1u)];
                                                                let _e3949 = bitcast<f32>(_e3948);
                                                                let _e3954 = to_tip[(0u + 2u)];
                                                                let _e3955 = bitcast<f32>(_e3954);
                                                                let _e3959 = (1f / length(vec3<f32>(_e3943, _e3949, _e3955)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_9_[0u] = bitcast<u32>((_e3943 * _e3959));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_9_[(0u + 1u)] = bitcast<u32>((_e3949 * _e3959));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_9_[(0u + 2u)] = bitcast<u32>((_e3955 * _e3959));
                                                                let _e3978 = to_target[0u];
                                                                let _e3979 = bitcast<f32>(_e3978);
                                                                let _e3984 = to_target[(0u + 1u)];
                                                                let _e3985 = bitcast<f32>(_e3984);
                                                                let _e3990 = to_target[(0u + 2u)];
                                                                let _e3991 = bitcast<f32>(_e3990);
                                                                let _e3995 = (1f / length(vec3<f32>(_e3979, _e3985, _e3991)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_10_[0u] = bitcast<u32>((_e3979 * _e3995));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_10_[(0u + 1u)] = bitcast<u32>((_e3985 * _e3995));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_10_[(0u + 2u)] = bitcast<u32>((_e3991 * _e3995));
                                                                let _e4014 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_9_[0u];
                                                                let _e4015 = bitcast<f32>(_e4014);
                                                                let _e4020 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_9_[(0u + 1u)];
                                                                let _e4021 = bitcast<f32>(_e4020);
                                                                let _e4026 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_9_[(0u + 2u)];
                                                                let _e4027 = bitcast<f32>(_e4026);
                                                                let _e4030 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_10_[0u];
                                                                let _e4031 = bitcast<f32>(_e4030);
                                                                let _e4036 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_10_[(0u + 1u)];
                                                                let _e4037 = bitcast<f32>(_e4036);
                                                                let _e4042 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_10_[(0u + 2u)];
                                                                let _e4043 = bitcast<f32>(_e4042);
                                                                let _e4046 = dot(vec3<f32>(_e4015, _e4021, _e4027), vec3<f32>(_e4031, _e4037, _e4043));
                                                                if (_e4046 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e4046 < -0.99999976f) {
                                                                        let _e4081 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e4027) & 2147483648u)));
                                                                        let _e4084 = (-1f / (_e4027 + _e4081));
                                                                        let _e4092 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e4092 * -(_e4021));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e4081 + ((_e4021 * _e4021) * _e4084)) * _e4092);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4015 * _e4021) * _e4084) * _e4092);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4046 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e4015, _e4021, _e4027), vec3<f32>(_e4031, _e4037, _e4043)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e4015, _e4021, _e4027), vec3<f32>(_e4031, _e4037, _e4043)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e4015, _e4021, _e4027), vec3<f32>(_e4031, _e4037, _e4043)).x;
                                                                    }
                                                                }
                                                                let _e4107 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e4109 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e4111 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e4113 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e4123 = (1f / sqrt(((_e4107 * _e4107) + ((_e4109 * _e4109) + ((_e4111 * _e4111) + (_e4113 * _e4113))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta[0u] = bitcast<u32>((_e4113 * _e4123));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta[(0u + 1u)] = bitcast<u32>((_e4111 * _e4123));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta[(0u + 2u)] = bitcast<u32>((_e4109 * _e4123));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta[(0u + 3u)] = bitcast<u32>((_e4107 * _e4123));
                                                                let _e4151 = storage_0_2_[((_e3813 * 20u) + skeleton_base_1)];
                                                                if (_e4151 < _e3813) {
                                                                    let _e4155 = ((_e4151 * 36u) + base_1);
                                                                    let _e4160 = storage_0_4_[(_e4155 + 16u)];
                                                                    let _e4166 = storage_0_4_[(_e4155 + 17u)];
                                                                    let _e4172 = storage_0_4_[(_e4155 + 18u)];
                                                                    let _e4178 = storage_0_4_[(_e4155 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4178);
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4172);
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4166);
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4160);
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                }
                                                                let _e4193 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e4195 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e4197 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e4199 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e4206 = ((_e4193 * _e4193) + ((_e4195 * _e4195) + ((_e4197 * _e4197) + (_e4199 * _e4199))));
                                                                let _e4208 = (-(_e4199) / _e4206);
                                                                let _e4210 = (-(_e4197) / _e4206);
                                                                let _e4212 = (-(_e4195) / _e4206);
                                                                let _e4213 = (_e4193 / _e4206);
                                                                let _e4216 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta[0u];
                                                                let _e4217 = bitcast<f32>(_e4216);
                                                                let _e4222 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta[(0u + 1u)];
                                                                let _e4223 = bitcast<f32>(_e4222);
                                                                let _e4228 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta[(0u + 2u)];
                                                                let _e4229 = bitcast<f32>(_e4228);
                                                                let _e4234 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta[(0u + 3u)];
                                                                let _e4235 = bitcast<f32>(_e4234);
                                                                let _e4242 = (((_e4229 * _e4210) + ((_e4217 * _e4213) + (_e4235 * _e4208))) - (_e4223 * _e4212));
                                                                let _e4249 = ((_e4217 * _e4212) + ((_e4235 * _e4210) + ((_e4223 * _e4213) - (_e4229 * _e4208))));
                                                                let _e4256 = ((_e4235 * _e4212) + (((_e4223 * _e4208) + (_e4229 * _e4213)) - (_e4217 * _e4210)));
                                                                let _e4263 = ((((_e4235 * _e4213) - (_e4217 * _e4208)) - (_e4223 * _e4210)) - (_e4229 * _e4212));
                                                                let _e4266 = ((_e3813 * 36u) + base_1);
                                                                let _e4271 = storage_0_4_[(_e4266 + 16u)];
                                                                let _e4272 = bitcast<f32>(_e4271);
                                                                let _e4277 = storage_0_4_[(_e4266 + 17u)];
                                                                let _e4278 = bitcast<f32>(_e4277);
                                                                let _e4283 = storage_0_4_[(_e4266 + 18u)];
                                                                let _e4284 = bitcast<f32>(_e4283);
                                                                let _e4289 = storage_0_4_[(_e4266 + 19u)];
                                                                let _e4290 = bitcast<f32>(_e4289);
                                                                solved_1[0u] = bitcast<u32>((((_e4249 * _e4284) + ((_e4263 * _e4272) + (_e4242 * _e4290))) - (_e4256 * _e4278)));
                                                                solved_1[(0u + 1u)] = bitcast<u32>(((_e4256 * _e4272) + ((_e4249 * _e4290) + ((_e4263 * _e4278) - (_e4242 * _e4284)))));
                                                                solved_1[(0u + 2u)] = bitcast<u32>(((_e4256 * _e4290) + (((_e4242 * _e4278) + (_e4263 * _e4284)) - (_e4249 * _e4272))));
                                                                solved_1[(0u + 3u)] = bitcast<u32>(((((_e4263 * _e4290) - (_e4242 * _e4272)) - (_e4249 * _e4278)) - (_e4256 * _e4284)));
                                                                let _e4338 = (_e3854 + 4u);
                                                                let _e4341 = storage_0_4_[_e4338];
                                                                let _e4344 = (_e3854 + 5u);
                                                                let _e4347 = storage_0_4_[_e4344];
                                                                let _e4349 = (_e3854 + 6u);
                                                                let _e4352 = storage_0_4_[_e4349];
                                                                let _e4355 = (_e3854 + 7u);
                                                                let _e4358 = storage_0_4_[_e4355];
                                                                let _e4362 = solved_1[0u];
                                                                let _e4363 = bitcast<f32>(_e4362);
                                                                let _e4366 = solved_1[(0u + 1u)];
                                                                let _e4367 = bitcast<f32>(_e4366);
                                                                let _e4370 = solved_1[(0u + 2u)];
                                                                let _e4371 = bitcast<f32>(_e4370);
                                                                let _e4374 = solved_1[(0u + 3u)];
                                                                let _e4375 = bitcast<f32>(_e4374);
                                                                if !((abs((_e4363 - bitcast<f32>(_e4341))) <= 0.000001f)) {
                                                                    storage_0_4_[_e4338] = bitcast<u32>(_e4363);
                                                                    storage_0_4_[_e4344] = bitcast<u32>(_e4367);
                                                                    storage_0_4_[_e4349] = bitcast<u32>(_e4371);
                                                                    storage_0_4_[_e4355] = bitcast<u32>(_e4375);
                                                                    _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                                                    _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                } else {
                                                                    if !((abs((_e4367 - bitcast<f32>(_e4347))) <= 0.000001f)) {
                                                                        storage_0_4_[_e4338] = bitcast<u32>(_e4363);
                                                                        storage_0_4_[_e4344] = bitcast<u32>(_e4367);
                                                                        storage_0_4_[_e4349] = bitcast<u32>(_e4371);
                                                                        storage_0_4_[_e4355] = bitcast<u32>(_e4375);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                                                        _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                    } else {
                                                                        if !((abs((_e4371 - bitcast<f32>(_e4352))) <= 0.000001f)) {
                                                                            storage_0_4_[_e4338] = bitcast<u32>(_e4363);
                                                                            storage_0_4_[_e4344] = bitcast<u32>(_e4367);
                                                                            storage_0_4_[_e4349] = bitcast<u32>(_e4371);
                                                                            storage_0_4_[_e4355] = bitcast<u32>(_e4375);
                                                                            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                                                            _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                        } else {
                                                                            if !((abs((_e4375 - bitcast<f32>(_e4358))) <= 0.000001f)) {
                                                                                storage_0_4_[_e4338] = bitcast<u32>(_e4363);
                                                                                storage_0_4_[_e4344] = bitcast<u32>(_e4367);
                                                                                storage_0_4_[_e4349] = bitcast<u32>(_e4371);
                                                                                storage_0_4_[_e4355] = bitcast<u32>(_e4375);
                                                                                _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                                                                _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                            } else {
                                                                                _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = _e3811;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                let _e4455 = _0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                                _0_u002e_sroa_u002e_0_u002e_1_ = _e4455;
                                                            } else {
                                                                _0_u002e_sroa_u002e_0_u002e_1_ = _e3811;
                                                            }
                                                        }
                                                    } else {
                                                        _0_u002e_sroa_u002e_0_u002e_1_ = _e3811;
                                                    }
                                                }
                                                let _e4460 = _0_u002e_sroa_u002e_0_u002e_1_;
                                                out_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e4460;
                                                let _e4462 = (_e3813 != _e3794);
                                                if _e4462 {
                                                    let _e4468 = storage_0_2_[((_e3813 * 20u) + skeleton_base_1)];
                                                    cursor_u002e_sroa_u002e_0_u002e_1_ = _e4468;
                                                } else {
                                                    cursor_u002e_sroa_u002e_0_u002e_1_ = _e3813;
                                                }
                                                let _e4472 = cursor_u002e_sroa_u002e_0_u002e_1_;
                                                let _e4474 = (_e3815 + 1u);
                                                if select(false, (_e4474 < joint_count_1), (_e4462 & (_e4472 < joint_count_1))) {
                                                    moved_u002e_sroa_u002e_0_u002e_026_ = _e4460;
                                                    cursor_u002e_sroa_u002e_0_u002e_024_ = _e4472;
                                                    step_u002e_sroa_u002e_0_u002e_022_ = _e4474;
                                                    continue;
                                                } else {
                                                    break;
                                                }
                                            }
                                            let _e4486 = out_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                                            moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = (_e4486 | _e3769);
                                        } else {
                                            moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3769;
                                        }
                                        let _e4491 = moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                                        iteration_u002e_sroa_u002e_0_u002e_1_ = (_e3771 + 1u);
                                        moved_u002e_sroa_u002e_0_u002e_1_ = _e4491;
                                    } else {
                                        iteration_u002e_sroa_u002e_0_u002e_1_ = 8u;
                                        moved_u002e_sroa_u002e_0_u002e_1_ = _e3769;
                                    }
                                    let _e4500 = iteration_u002e_sroa_u002e_0_u002e_1_;
                                    let _e4502 = moved_u002e_sroa_u002e_0_u002e_1_;
                                    out_u002e_moved_u002e_sroa_u002e_0_u002e_1_ = _e4502;
                                    if (_e4500 < 8u) {
                                        moved_u002e_sroa_u002e_0_ = _e4502;
                                        iteration_u002e_sroa_u002e_0_ = _e4500;
                                        continue;
                                    } else {
                                        break;
                                    }
                                }
                                let _e4509 = out_u002e_moved_u002e_sroa_u002e_0_u002e_1_;
                                if ((_e3628 < 1f) & (_e4509 != 0u)) {
                                    let _e4517 = storage_0_2_[_e3672];
                                    if (_e4517 < joint_count_1) {
                                        cursor_u002e_sroa_u002e_0_1 = _e4517;
                                        step_u002e_sroa_u002e_0_1 = 0u;
                                        loop {
                                            let _e4523 = cursor_u002e_sroa_u002e_0_1;
                                            let _e4525 = step_u002e_sroa_u002e_0_1;
                                            let _e4528 = ((_e4523 * 36u) + base_1);
                                            let _e4533 = storage_0_4_[(_e4528 + 20u)];
                                            let _e4538 = storage_0_4_[(_e4528 + 21u)];
                                            let _e4543 = storage_0_4_[(_e4528 + 22u)];
                                            let _e4548 = storage_0_4_[(_e4528 + 23u)];
                                            original[0u] = _e4533;
                                            original[(0u + 1u)] = _e4538;
                                            original[(0u + 2u)] = _e4543;
                                            original[(0u + 3u)] = _e4548;
                                            let _e4558 = (_e4528 + 4u);
                                            let _e4561 = storage_0_4_[_e4558];
                                            let _e4563 = (_e4528 + 5u);
                                            let _e4566 = storage_0_4_[_e4563];
                                            let _e4568 = (_e4528 + 6u);
                                            let _e4571 = storage_0_4_[_e4568];
                                            let _e4573 = (_e4528 + 7u);
                                            let _e4576 = storage_0_4_[_e4573];
                                            current[0u] = _e4561;
                                            current[(0u + 1u)] = _e4566;
                                            current[(0u + 2u)] = _e4571;
                                            current[(0u + 3u)] = _e4576;
                                            let _e4587 = original[0u];
                                            let _e4588 = bitcast<f32>(_e4587);
                                            let _e4591 = current[0u];
                                            let _e4592 = bitcast<f32>(_e4591);
                                            let _e4598 = original[(0u + 1u)];
                                            let _e4599 = bitcast<f32>(_e4598);
                                            let _e4604 = current[(0u + 1u)];
                                            let _e4605 = bitcast<f32>(_e4604);
                                            let _e4612 = original[(0u + 2u)];
                                            let _e4613 = bitcast<f32>(_e4612);
                                            let _e4618 = current[(0u + 2u)];
                                            let _e4619 = bitcast<f32>(_e4618);
                                            let _e4626 = original[(0u + 3u)];
                                            let _e4627 = bitcast<f32>(_e4626);
                                            let _e4632 = current[(0u + 3u)];
                                            let _e4633 = bitcast<f32>(_e4632);
                                            let _e4635 = ((((_e4588 * _e4592) + (_e4599 * _e4605)) + (_e4613 * _e4619)) + (_e4627 * _e4633));
                                            if (_e4635 < 0f) {
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e4633);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e4619);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e4605);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e4592);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e4635);
                                            } else {
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e4633;
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e4619;
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e4605;
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e4592;
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e4635;
                                            }
                                            let _e4654 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                            let _e4656 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                            let _e4658 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                            let _e4660 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                            let _e4662 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                            if (_e4662 > 0.9999999f) {
                                                let _e4666 = (1f - _e3628);
                                                let _e4669 = ((_e4666 * _e4588) + (_e3628 * _e4660));
                                                let _e4672 = ((_e4666 * _e4599) + (_e3628 * _e4658));
                                                let _e4675 = ((_e4666 * _e4613) + (_e3628 * _e4656));
                                                let _e4678 = ((_e4666 * _e4627) + (_e3628 * _e4654));
                                                let _e4688 = (1f / sqrt(((_e4678 * _e4678) + ((_e4675 * _e4675) + ((_e4672 * _e4672) + (_e4669 * _e4669))))));
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4678 * _e4688);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e4675 * _e4688);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e4672 * _e4688);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e4669 * _e4688);
                                            } else {
                                                let _e4703 = select(_e4662, -(_e4662), (_e4662 < 0f));
                                                let _e4705 = (1f - _e4703);
                                                let _e4733 = (((_e4703 * ((_e4703 * ((_e4703 * ((_e4703 * ((_e4703 * ((_e4703 * (0.00667009f - (_e4703 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e4705, 0f, (_e4705 < 0f))));
                                                let _e4736 = select(_e4733, (3.1415927f - _e4733), !((_e4662 >= 0f)));
                                                let _e4740 = sin(((1f - _e3628) * _e4736));
                                                let _e4742 = sin((_e3628 * _e4736));
                                                let _e4745 = (1f / sin(_e4736));
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e4627 * _e4740) + (_e4654 * _e4742)) * _e4745);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e4613 * _e4740) + (_e4656 * _e4742)) * _e4745);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e4599 * _e4740) + (_e4658 * _e4742)) * _e4745);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4588 * _e4740) + (_e4660 * _e4742)) * _e4745);
                                            }
                                            let _e4767 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                            let _e4769 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                            let _e4771 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                            let _e4773 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                            _68_[0u] = bitcast<u32>(_e4773);
                                            _68_[(0u + 1u)] = bitcast<u32>(_e4771);
                                            _68_[(0u + 2u)] = bitcast<u32>(_e4769);
                                            _68_[(0u + 3u)] = bitcast<u32>(_e4767);
                                            let _e4794 = _68_[0u];
                                            storage_0_4_[_e4558] = _e4794;
                                            let _e4799 = _68_[(0u + 1u)];
                                            storage_0_4_[_e4563] = _e4799;
                                            let _e4804 = _68_[(0u + 2u)];
                                            storage_0_4_[_e4568] = _e4804;
                                            let _e4809 = _68_[(0u + 3u)];
                                            storage_0_4_[_e4573] = _e4809;
                                            let _e4812 = (_e4523 != _e3617);
                                            if _e4812 {
                                                let _e4818 = storage_0_2_[((_e4523 * 20u) + skeleton_base_1)];
                                                cursor_u002e_sroa_u002e_0_u002e_1_1 = _e4818;
                                            } else {
                                                cursor_u002e_sroa_u002e_0_u002e_1_1 = _e4523;
                                            }
                                            let _e4822 = cursor_u002e_sroa_u002e_0_u002e_1_1;
                                            let _e4824 = (_e4525 + 1u);
                                            if select(false, (_e4824 < joint_count_1), (_e4812 & (_e4822 < joint_count_1))) {
                                                cursor_u002e_sroa_u002e_0_1 = _e4822;
                                                step_u002e_sroa_u002e_0_1 = _e4824;
                                                continue;
                                            } else {
                                                exit_id = 2u;
                                                break;
                                            }
                                        }
                                    }
                                }
                            }
                            let _e4837 = exit_id;
                            if (_e4837 == 2u) {
                            }
                        }
                    }
                }
            }
            case 7u: {
                let _e4844 = storage_0_3_[(_e252 + 1u)];
                let _e4849 = storage_0_3_[(_e252 + 2u)];
                let _e4854 = storage_0_3_[(_e252 + 3u)];
                let _e4861 = storage_0_3_[(_e252 + 7u)];
                let _e4862 = bitcast<f32>(_e4861);
                let _e4867 = storage_0_3_[(_e252 + 12u)];
                let _e4868 = bitcast<f32>(_e4867);
                let _e4873 = storage_0_3_[(_e252 + 8u)];
                let _e4874 = bitcast<f32>(_e4873);
                let _e4877 = storage_0_3_[(_e252 + 4u)];
                let _e4878 = bitcast<f32>(_e4877);
                let _e4883 = storage_0_3_[(_e252 + 5u)];
                let _e4884 = bitcast<f32>(_e4883);
                let _e4889 = storage_0_3_[(_e252 + 6u)];
                let _e4890 = bitcast<f32>(_e4889);
                if (((_e4844 >= joint_count_1) | (_e4849 >= joint_count_1)) | (_e4854 >= joint_count_1)) {
                } else {
                    if ((_e4862 >= f32(joint_count_1)) | ((_e4862 < 0f) | !((abs(_e4862) <= 1e30f)))) {
                    } else {
                        if ((!((abs(_e4878) <= 1e30f)) | !((abs(_e4884) <= 1e30f))) | !((abs(_e4890) <= 1e30f))) {
                        } else {
                            if ((_e4868 <= 0f) | !((abs(_e4874) <= 1e30f))) {
                            } else {
                                let _e4926 = u32(_e4862);
                                let _e4932 = storage_0_2_[((_e4926 * 20u) + skeleton_base_1)];
                                if (_e4932 < joint_count_1) {
                                    stage_u002e_sroa_u002e_0_ = 0u;
                                    cursor_u002e_sroa_u002e_0_ = _e4932;
                                    step_u002e_sroa_u002e_0_ = 0u;
                                    valid_u002e_sroa_u002e_0_ = 0u;
                                    loop {
                                        let _e4942 = stage_u002e_sroa_u002e_0_;
                                        let _e4944 = cursor_u002e_sroa_u002e_0_;
                                        let _e4946 = step_u002e_sroa_u002e_0_;
                                        let _e4948 = valid_u002e_sroa_u002e_0_;
                                        if ((_e4942 == 0u) & (_e4944 == _e4854)) {
                                            valid_u002e_sroa_u002e_0_u002e_1_ = _e4948;
                                            stage_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                        } else {
                                            if ((_e4942 == 1u) & (_e4944 == _e4849)) {
                                                valid_u002e_sroa_u002e_0_u002e_1_ = _e4948;
                                                stage_u002e_sroa_u002e_0_u002e_1_ = 2u;
                                            } else {
                                                let _e4966 = ((_e4942 == 2u) & (_e4944 == _e4844));
                                                valid_u002e_sroa_u002e_0_u002e_1_ = select(_e4948, 1u, _e4966);
                                                stage_u002e_sroa_u002e_0_u002e_1_ = select(_e4942, 3u, _e4966);
                                            }
                                        }
                                        let _e4974 = valid_u002e_sroa_u002e_0_u002e_1_;
                                        out_u002e_valid_u002e_sroa_u002e_0_u002e_1_ = _e4974;
                                        let _e4977 = stage_u002e_sroa_u002e_0_u002e_1_;
                                        let _e4983 = storage_0_2_[((_e4944 * 20u) + skeleton_base_1)];
                                        let _e4985 = (_e4946 + 1u);
                                        if ((_e4985 < joint_count_1) & (_e4983 < joint_count_1)) {
                                            stage_u002e_sroa_u002e_0_ = _e4977;
                                            cursor_u002e_sroa_u002e_0_ = _e4983;
                                            step_u002e_sroa_u002e_0_ = _e4985;
                                            valid_u002e_sroa_u002e_0_ = _e4974;
                                            continue;
                                        } else {
                                            break;
                                        }
                                    }
                                    let _e4998 = out_u002e_valid_u002e_sroa_u002e_0_u002e_1_;
                                    if (_e4998 == 0u) {
                                    } else {
                                        _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                        let _e5005 = ((_e4844 * 36u) + base_1);
                                        let _e5010 = storage_0_4_[(_e5005 + 12u)];
                                        let _e5011 = bitcast<f32>(_e5010);
                                        let _e5016 = storage_0_4_[(_e5005 + 13u)];
                                        let _e5017 = bitcast<f32>(_e5016);
                                        let _e5022 = storage_0_4_[(_e5005 + 14u)];
                                        let _e5023 = bitcast<f32>(_e5022);
                                        let _e5026 = ((_e4849 * 36u) + base_1);
                                        let _e5031 = storage_0_4_[(_e5026 + 12u)];
                                        let _e5032 = bitcast<f32>(_e5031);
                                        let _e5037 = storage_0_4_[(_e5026 + 13u)];
                                        let _e5038 = bitcast<f32>(_e5037);
                                        let _e5043 = storage_0_4_[(_e5026 + 14u)];
                                        let _e5044 = bitcast<f32>(_e5043);
                                        let _e5047 = ((_e4854 * 36u) + base_1);
                                        let _e5052 = storage_0_4_[(_e5047 + 12u)];
                                        let _e5053 = bitcast<f32>(_e5052);
                                        let _e5058 = storage_0_4_[(_e5047 + 13u)];
                                        let _e5059 = bitcast<f32>(_e5058);
                                        let _e5064 = storage_0_4_[(_e5047 + 14u)];
                                        let _e5065 = bitcast<f32>(_e5064);
                                        let _e5068 = ((_e4926 * 36u) + base_1);
                                        let _e5073 = storage_0_4_[(_e5068 + 12u)];
                                        let _e5074 = bitcast<f32>(_e5073);
                                        let _e5079 = storage_0_4_[(_e5068 + 13u)];
                                        let _e5080 = bitcast<f32>(_e5079);
                                        let _e5085 = storage_0_4_[(_e5068 + 14u)];
                                        let _e5086 = bitcast<f32>(_e5085);
                                        let _e5087 = (_e5032 - _e5011);
                                        let _e5088 = (_e5038 - _e5017);
                                        let _e5089 = (_e5044 - _e5023);
                                        let _e5090 = (_e5053 - _e5032);
                                        let _e5091 = (_e5059 - _e5038);
                                        let _e5092 = (_e5065 - _e5044);
                                        let _e5097 = length(vec3<f32>(_e5087, _e5088, _e5089));
                                        let _e5099 = length(vec3<f32>(_e5090, _e5091, _e5092));
                                        let _e5101 = length(vec3<f32>((_e5074 - _e5053), (_e5080 - _e5059), (_e5086 - _e5065)));
                                        if (((_e5097 <= 0.000001f) | (_e5099 <= 0.000001f)) | (_e5101 <= 0.000001f)) {
                                        } else {
                                            let _e5110 = (_e4878 - _e5011);
                                            let _e5111 = (_e4884 - _e5017);
                                            let _e5112 = (_e4890 - _e5023);
                                            let _e5114 = length(vec3<f32>(_e5110, _e5111, _e5112));
                                            if !((_e5114 <= 0.000001f)) {
                                                let _e5118 = (_e5110 / _e5114);
                                                let _e5119 = (_e5111 / _e5114);
                                                let _e5120 = (_e5112 / _e5114);
                                                let _e5121 = (_e5074 - _e5032);
                                                let _e5122 = (_e5080 - _e5038);
                                                let _e5123 = (_e5086 - _e5044);
                                                let _e5127 = (1f / length(vec3<f32>(_e5087, _e5088, _e5089)));
                                                let _e5128 = (_e5087 * _e5127);
                                                let _e5129 = (_e5088 * _e5127);
                                                let _e5130 = (_e5089 * _e5127);
                                                let _e5134 = (1f / length(vec3<f32>(_e5090, _e5091, _e5092)));
                                                let _e5135 = (_e5090 * _e5134);
                                                let _e5136 = (_e5091 * _e5134);
                                                let _e5137 = (_e5092 * _e5134);
                                                let _e5139 = length(vec3<f32>(_e5121, _e5122, _e5123));
                                                if (_e5139 > 0f) {
                                                    if !((abs(_e5139) <= 1e30f)) {
                                                        _81_u002e_sroa_u002e_7_u002e_3_ = 0f;
                                                        _81_u002e_sroa_u002e_5_u002e_3_ = 0f;
                                                        _81_u002e_sroa_u002e_0_u002e_3_ = 0f;
                                                    } else {
                                                        let _e5153 = (1f / _e5139);
                                                        _81_u002e_sroa_u002e_7_u002e_3_ = (_e5123 * _e5153);
                                                        _81_u002e_sroa_u002e_5_u002e_3_ = (_e5122 * _e5153);
                                                        _81_u002e_sroa_u002e_0_u002e_3_ = (_e5121 * _e5153);
                                                    }
                                                } else {
                                                    _81_u002e_sroa_u002e_7_u002e_3_ = 0f;
                                                    _81_u002e_sroa_u002e_5_u002e_3_ = 0f;
                                                    _81_u002e_sroa_u002e_0_u002e_3_ = 0f;
                                                }
                                                let _e5167 = _81_u002e_sroa_u002e_7_u002e_3_;
                                                let _e5169 = _81_u002e_sroa_u002e_5_u002e_3_;
                                                let _e5171 = _81_u002e_sroa_u002e_0_u002e_3_;
                                                if !((dot(vec3<f32>(cross(vec3<f32>(_e5118, _e5119, _e5120), vec3<f32>(cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).x, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).y, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).z)).x, cross(vec3<f32>(_e5118, _e5119, _e5120), vec3<f32>(cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).x, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).y, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).z)).y, cross(vec3<f32>(_e5118, _e5119, _e5120), vec3<f32>(cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).x, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).y, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).z)).z), vec3<f32>(cross(vec3<f32>(_e5118, _e5119, _e5120), vec3<f32>(cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).x, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).y, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).z)).x, cross(vec3<f32>(_e5118, _e5119, _e5120), vec3<f32>(cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).x, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).y, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).z)).y, cross(vec3<f32>(_e5118, _e5119, _e5120), vec3<f32>(cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).x, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).y, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).z)).z)) <= 0.000000000001f)) {
                                                    side_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5118, _e5119, _e5120), vec3<f32>(cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).x, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).y, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).z)).x;
                                                    side_u002e_sroa_u002e_10_u002e_0_ = cross(vec3<f32>(_e5118, _e5119, _e5120), vec3<f32>(cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).x, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).y, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).z)).y;
                                                    side_u002e_sroa_u002e_18_u002e_0_ = cross(vec3<f32>(_e5118, _e5119, _e5120), vec3<f32>(cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).x, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).y, cross(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5171, _e5169, _e5167)).z)).z;
                                                } else {
                                                    let _e5207 = dot(vec3<f32>(_e5128, _e5129, _e5130), vec3<f32>(_e5118, _e5119, _e5120));
                                                    side_u002e_sroa_u002e_0_u002e_0_ = (_e5128 - (_e5118 * _e5207));
                                                    side_u002e_sroa_u002e_10_u002e_0_ = (_e5129 - (_e5119 * _e5207));
                                                    side_u002e_sroa_u002e_18_u002e_0_ = (_e5130 - (_e5120 * _e5207));
                                                }
                                                let _e5218 = side_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5220 = side_u002e_sroa_u002e_10_u002e_0_;
                                                let _e5222 = side_u002e_sroa_u002e_18_u002e_0_;
                                                if !((dot(vec3<f32>(_e5218, _e5220, _e5222), vec3<f32>(_e5218, _e5220, _e5222)) <= 0.000000000001f)) {
                                                    side_u002e_sroa_u002e_0_u002e_1_ = _e5218;
                                                    side_u002e_sroa_u002e_10_u002e_1_ = _e5220;
                                                    side_u002e_sroa_u002e_18_u002e_1_ = _e5222;
                                                } else {
                                                    let _e5234 = dot(vec3<f32>(_e5135, _e5136, _e5137), vec3<f32>(_e5118, _e5119, _e5120));
                                                    side_u002e_sroa_u002e_0_u002e_1_ = (_e5135 - (_e5118 * _e5234));
                                                    side_u002e_sroa_u002e_10_u002e_1_ = (_e5136 - (_e5119 * _e5234));
                                                    side_u002e_sroa_u002e_18_u002e_1_ = (_e5137 - (_e5120 * _e5234));
                                                }
                                                let _e5245 = side_u002e_sroa_u002e_0_u002e_1_;
                                                let _e5247 = side_u002e_sroa_u002e_10_u002e_1_;
                                                let _e5249 = side_u002e_sroa_u002e_18_u002e_1_;
                                                if !((dot(vec3<f32>(_e5245, _e5247, _e5249), vec3<f32>(_e5245, _e5247, _e5249)) <= 0.000000000001f)) {
                                                    side_u002e_sroa_u002e_0_u002e_2_ = _e5245;
                                                    side_u002e_sroa_u002e_10_u002e_2_ = _e5247;
                                                    side_u002e_sroa_u002e_18_u002e_2_ = _e5249;
                                                } else {
                                                    let _e5267 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e5120) & 2147483648u)));
                                                    let _e5270 = (-1f / (_e5120 + _e5267));
                                                    side_u002e_sroa_u002e_0_u002e_2_ = ((_e5118 * _e5119) * _e5270);
                                                    side_u002e_sroa_u002e_10_u002e_2_ = (_e5267 + ((_e5119 * _e5119) * _e5270));
                                                    side_u002e_sroa_u002e_18_u002e_2_ = -(_e5119);
                                                }
                                                let _e5281 = side_u002e_sroa_u002e_0_u002e_2_;
                                                let _e5283 = side_u002e_sroa_u002e_10_u002e_2_;
                                                let _e5285 = side_u002e_sroa_u002e_18_u002e_2_;
                                                let _e5289 = (_e4874 + 1f);
                                                let _e5291 = (_e5289 * 0f);
                                                let _e5298 = ((_e5097 + (_e5099 * cos(0f))) + (_e5101 * cos(_e5291)));
                                                let _e5304 = ((_e5099 * sin(0f)) + (_e5101 * sin(_e5291)));
                                                let _e5308 = sqrt(((_e5298 * _e5298) + (_e5304 * _e5304)));
                                                let _e5309 = (_e5308 - _e5114);
                                                min_r_u002e_sroa_u002e_0_ = _e5308;
                                                max_r_u002e_sroa_u002e_0_ = _e5308;
                                                nearest_u002e_sroa_u002e_0_ = 0f;
                                                nearest_err_u002e_sroa_u002e_0_ = select(_e5309, -(_e5309), (_e5309 < 0f));
                                                index_u002e_sroa_u002e_0_4 = 1u;
                                                loop {
                                                    let _e5322 = min_r_u002e_sroa_u002e_0_;
                                                    let _e5324 = max_r_u002e_sroa_u002e_0_;
                                                    let _e5326 = nearest_u002e_sroa_u002e_0_;
                                                    let _e5328 = nearest_err_u002e_sroa_u002e_0_;
                                                    let _e5330 = index_u002e_sroa_u002e_0_4;
                                                    let _e5335 = ((f32(_e5330) * 3.1415927f) / 15f);
                                                    let _e5336 = (_e5289 * _e5335);
                                                    let _e5342 = ((_e5097 + (_e5099 * cos(_e5335))) + (_e5101 * cos(_e5336)));
                                                    let _e5347 = ((_e5099 * sin(_e5335)) + (_e5101 * sin(_e5336)));
                                                    let _e5351 = sqrt(((_e5342 * _e5342) + (_e5347 * _e5347)));
                                                    let _e5353 = select(_e5322, _e5351, (_e5351 < _e5322));
                                                    out_u002e_min_r_u002e_sroa_u002e_0_u002e_1_ = _e5353;
                                                    let _e5356 = select(_e5324, _e5351, (_e5351 > _e5324));
                                                    out_u002e_max_r_u002e_sroa_u002e_0_u002e_1_ = _e5356;
                                                    let _e5358 = (_e5351 - _e5114);
                                                    let _e5362 = select(_e5358, -(_e5358), (_e5358 < 0f));
                                                    let _e5363 = (_e5362 < _e5328);
                                                    let _e5365 = select(_e5326, _e5335, _e5363);
                                                    out_u002e_nearest_u002e_sroa_u002e_0_u002e_1_ = _e5365;
                                                    let _e5368 = (_e5330 + 1u);
                                                    if (_e5368 == 16u) {
                                                        break;
                                                    } else {
                                                        min_r_u002e_sroa_u002e_0_ = _e5353;
                                                        max_r_u002e_sroa_u002e_0_ = _e5356;
                                                        nearest_u002e_sroa_u002e_0_ = _e5365;
                                                        nearest_err_u002e_sroa_u002e_0_ = select(_e5328, _e5362, _e5363);
                                                        index_u002e_sroa_u002e_0_4 = _e5368;
                                                        continue;
                                                    }
                                                }
                                                let _e5377 = out_u002e_min_r_u002e_sroa_u002e_0_u002e_1_;
                                                let _e5379 = out_u002e_max_r_u002e_sroa_u002e_0_u002e_1_;
                                                let _e5381 = out_u002e_nearest_u002e_sroa_u002e_0_u002e_1_;
                                                let _e5382 = clamp(_e5114, _e5377, _e5379);
                                                let _e5389 = ((_e5097 + (_e5099 * cos(0f))) + (_e5101 * cos(_e5291)));
                                                let _e5395 = ((_e5099 * sin(0f)) + (_e5101 * sin(_e5291)));
                                                index_u002e_sroa_u002e_0_3 = 1u;
                                                best_hi_u002e_sroa_u002e_0_ = 0f;
                                                best_err_u002e_sroa_u002e_0_ = 1e30f;
                                                found_u002e_sroa_u002e_0_ = 0u;
                                                lo_u002e_sroa_u002e_0_ = 0f;
                                                lo_sign_u002e_sroa_u002e_0_ = (sqrt(((_e5389 * _e5389) + (_e5395 * _e5395))) - _e5382);
                                                best_lo_u002e_sroa_u002e_0_ = 0f;
                                                loop {
                                                    let _e5415 = index_u002e_sroa_u002e_0_3;
                                                    let _e5417 = best_hi_u002e_sroa_u002e_0_;
                                                    let _e5419 = best_err_u002e_sroa_u002e_0_;
                                                    let _e5421 = found_u002e_sroa_u002e_0_;
                                                    let _e5423 = lo_u002e_sroa_u002e_0_;
                                                    let _e5425 = lo_sign_u002e_sroa_u002e_0_;
                                                    let _e5427 = best_lo_u002e_sroa_u002e_0_;
                                                    let _e5432 = ((f32(_e5415) * 3.1415927f) / 15f);
                                                    let _e5433 = (_e5289 * _e5432);
                                                    let _e5439 = ((_e5097 + (_e5099 * cos(_e5432))) + (_e5101 * cos(_e5433)));
                                                    let _e5444 = ((_e5099 * sin(_e5432)) + (_e5101 * sin(_e5433)));
                                                    let _e5449 = (sqrt(((_e5439 * _e5439) + (_e5444 * _e5444))) - _e5382);
                                                    if !(((_e5425 * _e5449) <= 0f)) {
                                                        best_lo_u002e_sroa_u002e_0_u002e_4_ = _e5427;
                                                        found_u002e_sroa_u002e_0_u002e_1_ = _e5421;
                                                        best_err_u002e_sroa_u002e_0_u002e_1_ = _e5419;
                                                        best_hi_u002e_sroa_u002e_0_u002e_4_ = _e5417;
                                                    } else {
                                                        let _e5461 = select(_e5425, -(_e5425), (_e5425 < 0f));
                                                        let _e5465 = select(_e5449, -(_e5449), (_e5449 < 0f));
                                                        let _e5467 = select(_e5465, _e5461, (_e5461 < _e5465));
                                                        if select((_e5467 < _e5419), true, (_e5421 == 0u)) {
                                                            best_lo_u002e_sroa_u002e_0_u002e_4_ = _e5423;
                                                            found_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                            best_err_u002e_sroa_u002e_0_u002e_1_ = _e5467;
                                                            best_hi_u002e_sroa_u002e_0_u002e_4_ = _e5432;
                                                        } else {
                                                            best_lo_u002e_sroa_u002e_0_u002e_4_ = _e5427;
                                                            found_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                            best_err_u002e_sroa_u002e_0_u002e_1_ = _e5419;
                                                            best_hi_u002e_sroa_u002e_0_u002e_4_ = _e5417;
                                                        }
                                                    }
                                                    let _e5484 = best_lo_u002e_sroa_u002e_0_u002e_4_;
                                                    out_u002e_best_lo_u002e_sroa_u002e_0_u002e_4_ = _e5484;
                                                    let _e5487 = found_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_found_u002e_sroa_u002e_0_u002e_1_ = _e5487;
                                                    let _e5490 = best_err_u002e_sroa_u002e_0_u002e_1_;
                                                    let _e5492 = best_hi_u002e_sroa_u002e_0_u002e_4_;
                                                    out_u002e_best_hi_u002e_sroa_u002e_0_u002e_4_ = _e5492;
                                                    let _e5495 = (_e5415 + 1u);
                                                    if (_e5495 == 16u) {
                                                        break;
                                                    } else {
                                                        index_u002e_sroa_u002e_0_3 = _e5495;
                                                        best_hi_u002e_sroa_u002e_0_ = _e5492;
                                                        best_err_u002e_sroa_u002e_0_ = _e5490;
                                                        found_u002e_sroa_u002e_0_ = _e5487;
                                                        lo_u002e_sroa_u002e_0_ = _e5432;
                                                        lo_sign_u002e_sroa_u002e_0_ = _e5449;
                                                        best_lo_u002e_sroa_u002e_0_ = _e5484;
                                                        continue;
                                                    }
                                                }
                                                let _e5506 = out_u002e_found_u002e_sroa_u002e_0_u002e_1_;
                                                let _e5508 = out_u002e_best_lo_u002e_sroa_u002e_0_u002e_4_;
                                                let _e5510 = out_u002e_best_hi_u002e_sroa_u002e_0_u002e_4_;
                                                let _e5512 = (_e5506 == 0u);
                                                let _e5513 = select(_e5508, _e5381, _e5512);
                                                let _e5515 = (_e5289 * _e5513);
                                                let _e5521 = ((_e5097 + (_e5099 * cos(_e5513))) + (_e5101 * cos(_e5515)));
                                                let _e5526 = ((_e5099 * sin(_e5513)) + (_e5101 * sin(_e5515)));
                                                best_hi_u002e_sroa_u002e_0_1 = select(_e5510, _e5381, _e5512);
                                                best_lo_u002e_sroa_u002e_0_1 = _e5513;
                                                lo_sign1_u002e_sroa_u002e_0_ = (sqrt(((_e5521 * _e5521) + (_e5526 * _e5526))) - _e5382);
                                                step_u002e_sroa_u002e_0_2 = 0u;
                                                loop {
                                                    let _e5538 = best_hi_u002e_sroa_u002e_0_1;
                                                    let _e5540 = best_lo_u002e_sroa_u002e_0_1;
                                                    let _e5542 = lo_sign1_u002e_sroa_u002e_0_;
                                                    let _e5544 = step_u002e_sroa_u002e_0_2;
                                                    let _e5547 = ((_e5538 + _e5540) * 0.5f);
                                                    let _e5548 = (_e5289 * _e5547);
                                                    let _e5554 = ((_e5097 + (_e5099 * cos(_e5547))) + (_e5101 * cos(_e5548)));
                                                    let _e5559 = ((_e5099 * sin(_e5547)) + (_e5101 * sin(_e5548)));
                                                    let _e5564 = (sqrt(((_e5554 * _e5554) + (_e5559 * _e5559))) - _e5382);
                                                    let _e5568 = !(((_e5542 * _e5564) <= 0f));
                                                    let _e5570 = select(_e5540, _e5547, _e5568);
                                                    out_u002e_mid_u002e_best_lo_u002e_sroa_u002e_0_u002e_2_ = _e5570;
                                                    let _e5572 = select(_e5547, _e5538, _e5568);
                                                    out_u002e_best_hi_u002e_sroa_u002e_0_u002e_2_u002e_mid = _e5572;
                                                    let _e5575 = (_e5544 + 1u);
                                                    if (_e5575 == 12u) {
                                                        break;
                                                    } else {
                                                        best_hi_u002e_sroa_u002e_0_1 = _e5572;
                                                        best_lo_u002e_sroa_u002e_0_1 = _e5570;
                                                        lo_sign1_u002e_sroa_u002e_0_ = select(_e5542, _e5564, _e5568);
                                                        step_u002e_sroa_u002e_0_2 = _e5575;
                                                        continue;
                                                    }
                                                }
                                                let _e5583 = out_u002e_mid_u002e_best_lo_u002e_sroa_u002e_0_u002e_2_;
                                                let _e5585 = out_u002e_best_hi_u002e_sroa_u002e_0_u002e_2_u002e_mid;
                                                let _e5587 = (1f / length(vec3<f32>(_e5281, _e5283, _e5285)));
                                                let _e5588 = (_e5281 * _e5587);
                                                let _e5589 = (_e5283 * _e5587);
                                                let _e5590 = (_e5285 * _e5587);
                                                let _e5593 = ((_e5583 + _e5585) * 0.5f);
                                                let _e5594 = (_e5289 * _e5593);
                                                let _e5600 = ((_e5097 + (_e5099 * cos(_e5593))) + (_e5101 * cos(_e5594)));
                                                let _e5605 = ((_e5099 * sin(_e5593)) + (_e5101 * sin(_e5594)));
                                                if (((_e5600 * _e5600) + (_e5605 * _e5605)) > 0.000000000001f) {
                                                    angle_u002e_sroa_u002e_0_u002e_0_ = atan2(_e5605, _e5600);
                                                } else {
                                                    angle_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                }
                                                let _e5616 = angle_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5617 = -(_e5616);
                                                let _e5618 = (_e5593 - _e5616);
                                                let _e5619 = (_e5594 - _e5616);
                                                let _e5620 = cos(_e5617);
                                                let _e5624 = sin(_e5617);
                                                u1_[0u] = bitcast<u32>(((_e5118 * _e5620) + (_e5588 * _e5624)));
                                                u1_[(0u + 1u)] = bitcast<u32>(((_e5119 * _e5620) + (_e5589 * _e5624)));
                                                u1_[(0u + 2u)] = bitcast<u32>(((_e5120 * _e5620) + (_e5590 * _e5624)));
                                                let _e5640 = cos(_e5618);
                                                let _e5644 = sin(_e5618);
                                                u2_[0u] = bitcast<u32>(((_e5118 * _e5640) + (_e5588 * _e5644)));
                                                u2_[(0u + 1u)] = bitcast<u32>(((_e5119 * _e5640) + (_e5589 * _e5644)));
                                                u2_[(0u + 2u)] = bitcast<u32>(((_e5120 * _e5640) + (_e5590 * _e5644)));
                                                let _e5660 = cos(_e5619);
                                                let _e5664 = sin(_e5619);
                                                u3_[0u] = bitcast<u32>(((_e5118 * _e5660) + (_e5588 * _e5664)));
                                                u3_[(0u + 1u)] = bitcast<u32>(((_e5119 * _e5660) + (_e5589 * _e5664)));
                                                u3_[(0u + 2u)] = bitcast<u32>(((_e5120 * _e5660) + (_e5590 * _e5664)));
                                                _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                                let _e5687 = ((_e4849 * 36u) + base_1);
                                                let _e5692 = storage_0_4_[(_e5687 + 12u)];
                                                let _e5698 = storage_0_4_[(_e5687 + 13u)];
                                                let _e5704 = storage_0_4_[(_e5687 + 14u)];
                                                let _e5708 = ((_e4844 * 36u) + base_1);
                                                let _e5713 = storage_0_4_[(_e5708 + 12u)];
                                                let _e5719 = storage_0_4_[(_e5708 + 13u)];
                                                let _e5725 = storage_0_4_[(_e5708 + 14u)];
                                                let _e5727 = (bitcast<f32>(_e5692) - bitcast<f32>(_e5713));
                                                let _e5728 = (bitcast<f32>(_e5698) - bitcast<f32>(_e5719));
                                                let _e5729 = (bitcast<f32>(_e5704) - bitcast<f32>(_e5725));
                                                let _e5733 = (1f / length(vec3<f32>(_e5727, _e5728, _e5729)));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_current[0u] = bitcast<u32>((_e5727 * _e5733));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_current[(0u + 1u)] = bitcast<u32>((_e5728 * _e5733));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_current[(0u + 2u)] = bitcast<u32>((_e5729 * _e5733));
                                                let _e5752 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_current[0u];
                                                let _e5753 = bitcast<f32>(_e5752);
                                                let _e5758 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_current[(0u + 1u)];
                                                let _e5759 = bitcast<f32>(_e5758);
                                                let _e5764 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_current[(0u + 2u)];
                                                let _e5765 = bitcast<f32>(_e5764);
                                                let _e5768 = u1_[0u];
                                                let _e5769 = bitcast<f32>(_e5768);
                                                let _e5774 = u1_[(0u + 1u)];
                                                let _e5775 = bitcast<f32>(_e5774);
                                                let _e5780 = u1_[(0u + 2u)];
                                                let _e5781 = bitcast<f32>(_e5780);
                                                let _e5784 = dot(vec3<f32>(_e5753, _e5759, _e5765), vec3<f32>(_e5769, _e5775, _e5781));
                                                if (_e5784 > 0.99999976f) {
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                } else {
                                                    if (_e5784 < -0.99999976f) {
                                                        let _e5819 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e5765) & 2147483648u)));
                                                        let _e5822 = (-1f / (_e5765 + _e5819));
                                                        let _e5830 = sin(1.5707964f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e5830 * -(_e5759));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e5819 + ((_e5759 * _e5759) * _e5822)) * _e5830);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e5753 * _e5759) * _e5822) * _e5830);
                                                    } else {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e5784 + 1f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5753, _e5759, _e5765), vec3<f32>(_e5769, _e5775, _e5781)).z;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5753, _e5759, _e5765), vec3<f32>(_e5769, _e5775, _e5781)).y;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5753, _e5759, _e5765), vec3<f32>(_e5769, _e5775, _e5781)).x;
                                                    }
                                                }
                                                let _e5845 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5847 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5849 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5851 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5861 = (1f / sqrt(((_e5845 * _e5845) + ((_e5847 * _e5847) + ((_e5849 * _e5849) + (_e5851 * _e5851))))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta[0u] = bitcast<u32>((_e5851 * _e5861));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta[(0u + 1u)] = bitcast<u32>((_e5849 * _e5861));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta[(0u + 2u)] = bitcast<u32>((_e5847 * _e5861));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta[(0u + 3u)] = bitcast<u32>((_e5845 * _e5861));
                                                let _e5889 = storage_0_2_[((_e4844 * 20u) + skeleton_base_1)];
                                                if (_e5889 < _e4844) {
                                                    let _e5893 = ((_e5889 * 36u) + base_1);
                                                    let _e5898 = storage_0_4_[(_e5893 + 16u)];
                                                    let _e5904 = storage_0_4_[(_e5893 + 17u)];
                                                    let _e5910 = storage_0_4_[(_e5893 + 18u)];
                                                    let _e5916 = storage_0_4_[(_e5893 + 19u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5916);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5910);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5904);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5898);
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                }
                                                let _e5931 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5933 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5935 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5937 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5939 = (_e5708 + 4u);
                                                let _e5942 = storage_0_4_[_e5939];
                                                let _e5943 = bitcast<f32>(_e5942);
                                                let _e5945 = (_e5708 + 5u);
                                                let _e5948 = storage_0_4_[_e5945];
                                                let _e5949 = bitcast<f32>(_e5948);
                                                let _e5951 = (_e5708 + 6u);
                                                let _e5954 = storage_0_4_[_e5951];
                                                let _e5955 = bitcast<f32>(_e5954);
                                                let _e5957 = (_e5708 + 7u);
                                                let _e5960 = storage_0_4_[_e5957];
                                                let _e5961 = bitcast<f32>(_e5960);
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local[0u] = _e5942;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local[(0u + 1u)] = _e5948;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local[(0u + 2u)] = _e5954;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local[(0u + 3u)] = _e5960;
                                                let _e5982 = ((_e5931 * _e5931) + ((_e5933 * _e5933) + ((_e5935 * _e5935) + (_e5937 * _e5937))));
                                                let _e5984 = (-(_e5937) / _e5982);
                                                let _e5986 = (-(_e5935) / _e5982);
                                                let _e5988 = (-(_e5933) / _e5982);
                                                let _e5989 = (_e5931 / _e5982);
                                                let _e5992 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta[0u];
                                                let _e5993 = bitcast<f32>(_e5992);
                                                let _e5998 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta[(0u + 1u)];
                                                let _e5999 = bitcast<f32>(_e5998);
                                                let _e6004 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta[(0u + 2u)];
                                                let _e6005 = bitcast<f32>(_e6004);
                                                let _e6010 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta[(0u + 3u)];
                                                let _e6011 = bitcast<f32>(_e6010);
                                                let _e6018 = (((_e5986 * _e6005) + ((_e5989 * _e5993) + (_e5984 * _e6011))) - (_e5988 * _e5999));
                                                let _e6025 = ((_e5988 * _e5993) + (((_e5989 * _e5999) - (_e5984 * _e6005)) + (_e5986 * _e6011)));
                                                let _e6032 = ((_e5988 * _e6011) + (((_e5984 * _e5999) + (_e5989 * _e6005)) - (_e5986 * _e5993)));
                                                let _e6039 = ((((_e5989 * _e6011) - (_e5984 * _e5993)) - (_e5986 * _e5999)) - (_e5988 * _e6005));
                                                let _e6046 = (((_e5933 * _e6025) + ((_e5937 * _e6039) + (_e5931 * _e6018))) - (_e5935 * _e6032));
                                                let _e6053 = ((_e5937 * _e6032) + ((_e5931 * _e6025) + ((_e5935 * _e6039) - (_e5933 * _e6018))));
                                                let _e6060 = ((_e5931 * _e6032) + (((_e5935 * _e6018) + (_e5933 * _e6039)) - (_e5937 * _e6025)));
                                                let _e6067 = ((((_e5931 * _e6039) - (_e5937 * _e6018)) - (_e5935 * _e6025)) - (_e5933 * _e6032));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[0u] = bitcast<u32>((((_e6053 * _e5955) + ((_e6067 * _e5943) + (_e6046 * _e5961))) - (_e6060 * _e5949)));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 1u)] = bitcast<u32>(((_e6060 * _e5943) + ((_e6053 * _e5961) + ((_e6067 * _e5949) - (_e6046 * _e5955)))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 2u)] = bitcast<u32>(((_e6060 * _e5961) + (((_e6046 * _e5949) + (_e6067 * _e5955)) - (_e6053 * _e5943))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 3u)] = bitcast<u32>(((((_e6067 * _e5961) - (_e6046 * _e5943)) - (_e6053 * _e5949)) - (_e6060 * _e5955)));
                                                if !((_e4868 >= 1f)) {
                                                    let _e6119 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local[0u];
                                                    let _e6120 = bitcast<f32>(_e6119);
                                                    let _e6123 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[0u];
                                                    let _e6124 = bitcast<f32>(_e6123);
                                                    let _e6130 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local[(0u + 1u)];
                                                    let _e6131 = bitcast<f32>(_e6130);
                                                    let _e6136 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 1u)];
                                                    let _e6137 = bitcast<f32>(_e6136);
                                                    let _e6144 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local[(0u + 2u)];
                                                    let _e6145 = bitcast<f32>(_e6144);
                                                    let _e6150 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 2u)];
                                                    let _e6151 = bitcast<f32>(_e6150);
                                                    let _e6158 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local[(0u + 3u)];
                                                    let _e6159 = bitcast<f32>(_e6158);
                                                    let _e6164 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 3u)];
                                                    let _e6165 = bitcast<f32>(_e6164);
                                                    let _e6167 = ((((_e6120 * _e6124) + (_e6131 * _e6137)) + (_e6145 * _e6151)) + (_e6159 * _e6165));
                                                    if (_e6167 < 0f) {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e6165);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e6151);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e6137);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e6124);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e6167);
                                                    } else {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e6165;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e6151;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e6137;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e6124;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e6167;
                                                    }
                                                    let _e6186 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6188 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6190 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6192 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6194 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                    if (_e6194 > 0.9999999f) {
                                                        let _e6198 = (1f - _e4868);
                                                        let _e6201 = ((_e6198 * _e6120) + (_e4868 * _e6192));
                                                        let _e6204 = ((_e6198 * _e6131) + (_e4868 * _e6190));
                                                        let _e6207 = ((_e6198 * _e6145) + (_e4868 * _e6188));
                                                        let _e6210 = ((_e6198 * _e6159) + (_e4868 * _e6186));
                                                        let _e6220 = (1f / sqrt(((_e6210 * _e6210) + ((_e6207 * _e6207) + ((_e6204 * _e6204) + (_e6201 * _e6201))))));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e6210 * _e6220);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e6207 * _e6220);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e6204 * _e6220);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e6201 * _e6220);
                                                    } else {
                                                        let _e6235 = select(_e6194, -(_e6194), (_e6194 < 0f));
                                                        let _e6237 = (1f - _e6235);
                                                        let _e6265 = (((_e6235 * ((_e6235 * ((_e6235 * ((_e6235 * ((_e6235 * ((_e6235 * (0.00667009f - (_e6235 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e6237, 0f, (_e6237 < 0f))));
                                                        let _e6268 = select(_e6265, (3.1415927f - _e6265), !((_e6194 >= 0f)));
                                                        let _e6272 = sin(((1f - _e4868) * _e6268));
                                                        let _e6274 = sin((_e4868 * _e6268));
                                                        let _e6277 = (1f / sin(_e6268));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e6159 * _e6272) + (_e6186 * _e6274)) * _e6277);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e6145 * _e6272) + (_e6188 * _e6274)) * _e6277);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e6131 * _e6272) + (_e6190 * _e6274)) * _e6277);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e6120 * _e6272) + (_e6192 * _e6274)) * _e6277);
                                                    }
                                                    let _e6299 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6301 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6303 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6305 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_225_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[0u] = bitcast<u32>(_e6305);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 1u)] = bitcast<u32>(_e6303);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 2u)] = bitcast<u32>(_e6301);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 3u)] = bitcast<u32>(_e6299);
                                                } else {
                                                    let _e6326 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[0u];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[0u] = _e6326;
                                                    let _e6333 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 1u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 1u)] = _e6333;
                                                    let _e6342 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 2u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 2u)] = _e6342;
                                                    let _e6351 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 3u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 3u)] = _e6351;
                                                }
                                                let _e6358 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[0u];
                                                storage_0_4_[_e5939] = _e6358;
                                                let _e6365 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 1u)];
                                                storage_0_4_[_e5945] = _e6365;
                                                let _e6372 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 2u)];
                                                storage_0_4_[_e5951] = _e6372;
                                                let _e6379 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 3u)];
                                                storage_0_4_[_e5957] = _e6379;
                                                _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                                let _e6389 = ((_e4854 * 36u) + base_1);
                                                let _e6394 = storage_0_4_[(_e6389 + 12u)];
                                                let _e6400 = storage_0_4_[(_e6389 + 13u)];
                                                let _e6406 = storage_0_4_[(_e6389 + 14u)];
                                                let _e6410 = ((_e4849 * 36u) + base_1);
                                                let _e6415 = storage_0_4_[(_e6410 + 12u)];
                                                let _e6421 = storage_0_4_[(_e6410 + 13u)];
                                                let _e6427 = storage_0_4_[(_e6410 + 14u)];
                                                let _e6429 = (bitcast<f32>(_e6394) - bitcast<f32>(_e6415));
                                                let _e6430 = (bitcast<f32>(_e6400) - bitcast<f32>(_e6421));
                                                let _e6431 = (bitcast<f32>(_e6406) - bitcast<f32>(_e6427));
                                                let _e6435 = (1f / length(vec3<f32>(_e6429, _e6430, _e6431)));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_current[0u] = bitcast<u32>((_e6429 * _e6435));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_current[(0u + 1u)] = bitcast<u32>((_e6430 * _e6435));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_current[(0u + 2u)] = bitcast<u32>((_e6431 * _e6435));
                                                let _e6454 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_current[0u];
                                                let _e6455 = bitcast<f32>(_e6454);
                                                let _e6460 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_current[(0u + 1u)];
                                                let _e6461 = bitcast<f32>(_e6460);
                                                let _e6466 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_current[(0u + 2u)];
                                                let _e6467 = bitcast<f32>(_e6466);
                                                let _e6470 = u2_[0u];
                                                let _e6471 = bitcast<f32>(_e6470);
                                                let _e6476 = u2_[(0u + 1u)];
                                                let _e6477 = bitcast<f32>(_e6476);
                                                let _e6482 = u2_[(0u + 2u)];
                                                let _e6483 = bitcast<f32>(_e6482);
                                                let _e6486 = dot(vec3<f32>(_e6455, _e6461, _e6467), vec3<f32>(_e6471, _e6477, _e6483));
                                                if (_e6486 > 0.99999976f) {
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                } else {
                                                    if (_e6486 < -0.99999976f) {
                                                        let _e6521 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e6467) & 2147483648u)));
                                                        let _e6524 = (-1f / (_e6467 + _e6521));
                                                        let _e6532 = sin(1.5707964f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e6532 * -(_e6461));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e6521 + ((_e6461 * _e6461) * _e6524)) * _e6532);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e6455 * _e6461) * _e6524) * _e6532);
                                                    } else {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e6486 + 1f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e6455, _e6461, _e6467), vec3<f32>(_e6471, _e6477, _e6483)).z;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e6455, _e6461, _e6467), vec3<f32>(_e6471, _e6477, _e6483)).y;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e6455, _e6461, _e6467), vec3<f32>(_e6471, _e6477, _e6483)).x;
                                                    }
                                                }
                                                let _e6547 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6549 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6551 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6553 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_285_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6563 = (1f / sqrt(((_e6547 * _e6547) + ((_e6549 * _e6549) + ((_e6551 * _e6551) + (_e6553 * _e6553))))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta[0u] = bitcast<u32>((_e6553 * _e6563));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta[(0u + 1u)] = bitcast<u32>((_e6551 * _e6563));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta[(0u + 2u)] = bitcast<u32>((_e6549 * _e6563));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta[(0u + 3u)] = bitcast<u32>((_e6547 * _e6563));
                                                let _e6591 = storage_0_2_[((_e4849 * 20u) + skeleton_base_1)];
                                                if (_e6591 < _e4849) {
                                                    let _e6595 = ((_e6591 * 36u) + base_1);
                                                    let _e6600 = storage_0_4_[(_e6595 + 16u)];
                                                    let _e6606 = storage_0_4_[(_e6595 + 17u)];
                                                    let _e6612 = storage_0_4_[(_e6595 + 18u)];
                                                    let _e6618 = storage_0_4_[(_e6595 + 19u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6618);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6612);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6606);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6600);
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                }
                                                let _e6633 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6635 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6637 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6639 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6641 = (_e6410 + 4u);
                                                let _e6644 = storage_0_4_[_e6641];
                                                let _e6645 = bitcast<f32>(_e6644);
                                                let _e6647 = (_e6410 + 5u);
                                                let _e6650 = storage_0_4_[_e6647];
                                                let _e6651 = bitcast<f32>(_e6650);
                                                let _e6653 = (_e6410 + 6u);
                                                let _e6656 = storage_0_4_[_e6653];
                                                let _e6657 = bitcast<f32>(_e6656);
                                                let _e6659 = (_e6410 + 7u);
                                                let _e6662 = storage_0_4_[_e6659];
                                                let _e6663 = bitcast<f32>(_e6662);
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local[0u] = _e6644;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local[(0u + 1u)] = _e6650;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local[(0u + 2u)] = _e6656;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local[(0u + 3u)] = _e6662;
                                                let _e6684 = ((_e6633 * _e6633) + ((_e6635 * _e6635) + ((_e6637 * _e6637) + (_e6639 * _e6639))));
                                                let _e6686 = (-(_e6639) / _e6684);
                                                let _e6688 = (-(_e6637) / _e6684);
                                                let _e6690 = (-(_e6635) / _e6684);
                                                let _e6691 = (_e6633 / _e6684);
                                                let _e6694 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta[0u];
                                                let _e6695 = bitcast<f32>(_e6694);
                                                let _e6700 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta[(0u + 1u)];
                                                let _e6701 = bitcast<f32>(_e6700);
                                                let _e6706 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta[(0u + 2u)];
                                                let _e6707 = bitcast<f32>(_e6706);
                                                let _e6712 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta[(0u + 3u)];
                                                let _e6713 = bitcast<f32>(_e6712);
                                                let _e6720 = (((_e6688 * _e6707) + ((_e6691 * _e6695) + (_e6686 * _e6713))) - (_e6690 * _e6701));
                                                let _e6727 = ((_e6690 * _e6695) + (((_e6691 * _e6701) - (_e6686 * _e6707)) + (_e6688 * _e6713)));
                                                let _e6734 = ((_e6690 * _e6713) + (((_e6686 * _e6701) + (_e6691 * _e6707)) - (_e6688 * _e6695)));
                                                let _e6741 = ((((_e6691 * _e6713) - (_e6686 * _e6695)) - (_e6688 * _e6701)) - (_e6690 * _e6707));
                                                let _e6748 = (((_e6635 * _e6727) + ((_e6639 * _e6741) + (_e6633 * _e6720))) - (_e6637 * _e6734));
                                                let _e6755 = ((_e6639 * _e6734) + ((_e6633 * _e6727) + ((_e6637 * _e6741) - (_e6635 * _e6720))));
                                                let _e6762 = ((_e6633 * _e6734) + (((_e6637 * _e6720) + (_e6635 * _e6741)) - (_e6639 * _e6727)));
                                                let _e6769 = ((((_e6633 * _e6741) - (_e6639 * _e6720)) - (_e6637 * _e6727)) - (_e6635 * _e6734));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[0u] = bitcast<u32>((((_e6755 * _e6657) + ((_e6769 * _e6645) + (_e6748 * _e6663))) - (_e6762 * _e6651)));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 1u)] = bitcast<u32>(((_e6762 * _e6645) + ((_e6755 * _e6663) + ((_e6769 * _e6651) - (_e6748 * _e6657)))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 2u)] = bitcast<u32>(((_e6762 * _e6663) + (((_e6748 * _e6651) + (_e6769 * _e6657)) - (_e6755 * _e6645))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 3u)] = bitcast<u32>(((((_e6769 * _e6663) - (_e6748 * _e6645)) - (_e6755 * _e6651)) - (_e6762 * _e6657)));
                                                if !((_e4868 >= 1f)) {
                                                    let _e6821 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local[0u];
                                                    let _e6822 = bitcast<f32>(_e6821);
                                                    let _e6825 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[0u];
                                                    let _e6826 = bitcast<f32>(_e6825);
                                                    let _e6832 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local[(0u + 1u)];
                                                    let _e6833 = bitcast<f32>(_e6832);
                                                    let _e6838 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 1u)];
                                                    let _e6839 = bitcast<f32>(_e6838);
                                                    let _e6846 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local[(0u + 2u)];
                                                    let _e6847 = bitcast<f32>(_e6846);
                                                    let _e6852 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 2u)];
                                                    let _e6853 = bitcast<f32>(_e6852);
                                                    let _e6860 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local[(0u + 3u)];
                                                    let _e6861 = bitcast<f32>(_e6860);
                                                    let _e6866 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 3u)];
                                                    let _e6867 = bitcast<f32>(_e6866);
                                                    let _e6869 = ((((_e6822 * _e6826) + (_e6833 * _e6839)) + (_e6847 * _e6853)) + (_e6861 * _e6867));
                                                    if (_e6869 < 0f) {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e6867);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e6853);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e6839);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e6826);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e6869);
                                                    } else {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e6867;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e6853;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e6839;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e6826;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e6869;
                                                    }
                                                    let _e6888 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6890 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6892 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6894 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6896 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                    if (_e6896 > 0.9999999f) {
                                                        let _e6900 = (1f - _e4868);
                                                        let _e6903 = ((_e6900 * _e6822) + (_e4868 * _e6894));
                                                        let _e6906 = ((_e6900 * _e6833) + (_e4868 * _e6892));
                                                        let _e6909 = ((_e6900 * _e6847) + (_e4868 * _e6890));
                                                        let _e6912 = ((_e6900 * _e6861) + (_e4868 * _e6888));
                                                        let _e6922 = (1f / sqrt(((_e6912 * _e6912) + ((_e6909 * _e6909) + ((_e6906 * _e6906) + (_e6903 * _e6903))))));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e6912 * _e6922);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e6909 * _e6922);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e6906 * _e6922);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e6903 * _e6922);
                                                    } else {
                                                        let _e6937 = select(_e6896, -(_e6896), (_e6896 < 0f));
                                                        let _e6939 = (1f - _e6937);
                                                        let _e6967 = (((_e6937 * ((_e6937 * ((_e6937 * ((_e6937 * ((_e6937 * ((_e6937 * (0.00667009f - (_e6937 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e6939, 0f, (_e6939 < 0f))));
                                                        let _e6970 = select(_e6967, (3.1415927f - _e6967), !((_e6896 >= 0f)));
                                                        let _e6974 = sin(((1f - _e4868) * _e6970));
                                                        let _e6976 = sin((_e4868 * _e6970));
                                                        let _e6979 = (1f / sin(_e6970));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e6861 * _e6974) + (_e6888 * _e6976)) * _e6979);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e6847 * _e6974) + (_e6890 * _e6976)) * _e6979);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e6833 * _e6974) + (_e6892 * _e6976)) * _e6979);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e6822 * _e6974) + (_e6894 * _e6976)) * _e6979);
                                                    }
                                                    let _e7001 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7003 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7005 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7007 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_288_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[0u] = bitcast<u32>(_e7007);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 1u)] = bitcast<u32>(_e7005);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 2u)] = bitcast<u32>(_e7003);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 3u)] = bitcast<u32>(_e7001);
                                                } else {
                                                    let _e7028 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[0u];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[0u] = _e7028;
                                                    let _e7035 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 1u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 1u)] = _e7035;
                                                    let _e7044 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 2u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 2u)] = _e7044;
                                                    let _e7053 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 3u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 3u)] = _e7053;
                                                }
                                                let _e7060 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[0u];
                                                storage_0_4_[_e6641] = _e7060;
                                                let _e7067 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 1u)];
                                                storage_0_4_[_e6647] = _e7067;
                                                let _e7074 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 2u)];
                                                storage_0_4_[_e6653] = _e7074;
                                                let _e7081 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 3u)];
                                                storage_0_4_[_e6659] = _e7081;
                                                _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                                let _e7091 = ((_e4926 * 36u) + base_1);
                                                let _e7096 = storage_0_4_[(_e7091 + 12u)];
                                                let _e7102 = storage_0_4_[(_e7091 + 13u)];
                                                let _e7108 = storage_0_4_[(_e7091 + 14u)];
                                                let _e7112 = ((_e4854 * 36u) + base_1);
                                                let _e7117 = storage_0_4_[(_e7112 + 12u)];
                                                let _e7123 = storage_0_4_[(_e7112 + 13u)];
                                                let _e7129 = storage_0_4_[(_e7112 + 14u)];
                                                let _e7131 = (bitcast<f32>(_e7096) - bitcast<f32>(_e7117));
                                                let _e7132 = (bitcast<f32>(_e7102) - bitcast<f32>(_e7123));
                                                let _e7133 = (bitcast<f32>(_e7108) - bitcast<f32>(_e7129));
                                                let _e7137 = (1f / length(vec3<f32>(_e7131, _e7132, _e7133)));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_current[0u] = bitcast<u32>((_e7131 * _e7137));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_current[(0u + 1u)] = bitcast<u32>((_e7132 * _e7137));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_current[(0u + 2u)] = bitcast<u32>((_e7133 * _e7137));
                                                let _e7156 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_current[0u];
                                                let _e7157 = bitcast<f32>(_e7156);
                                                let _e7162 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_current[(0u + 1u)];
                                                let _e7163 = bitcast<f32>(_e7162);
                                                let _e7168 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_current[(0u + 2u)];
                                                let _e7169 = bitcast<f32>(_e7168);
                                                let _e7172 = u3_[0u];
                                                let _e7173 = bitcast<f32>(_e7172);
                                                let _e7178 = u3_[(0u + 1u)];
                                                let _e7179 = bitcast<f32>(_e7178);
                                                let _e7184 = u3_[(0u + 2u)];
                                                let _e7185 = bitcast<f32>(_e7184);
                                                let _e7188 = dot(vec3<f32>(_e7157, _e7163, _e7169), vec3<f32>(_e7173, _e7179, _e7185));
                                                if (_e7188 > 0.99999976f) {
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                } else {
                                                    if (_e7188 < -0.99999976f) {
                                                        let _e7223 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e7169) & 2147483648u)));
                                                        let _e7226 = (-1f / (_e7169 + _e7223));
                                                        let _e7234 = sin(1.5707964f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e7234 * -(_e7163));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e7223 + ((_e7163 * _e7163) * _e7226)) * _e7234);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e7157 * _e7163) * _e7226) * _e7234);
                                                    } else {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e7188 + 1f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e7157, _e7163, _e7169), vec3<f32>(_e7173, _e7179, _e7185)).z;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e7157, _e7163, _e7169), vec3<f32>(_e7173, _e7179, _e7185)).y;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e7157, _e7163, _e7169), vec3<f32>(_e7173, _e7179, _e7185)).x;
                                                    }
                                                }
                                                let _e7249 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7251 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7253 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7255 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_308_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7265 = (1f / sqrt(((_e7249 * _e7249) + ((_e7251 * _e7251) + ((_e7253 * _e7253) + (_e7255 * _e7255))))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_delta[0u] = bitcast<u32>((_e7255 * _e7265));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_delta[(0u + 1u)] = bitcast<u32>((_e7253 * _e7265));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_delta[(0u + 2u)] = bitcast<u32>((_e7251 * _e7265));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_delta[(0u + 3u)] = bitcast<u32>((_e7249 * _e7265));
                                                let _e7293 = storage_0_2_[((_e4854 * 20u) + skeleton_base_1)];
                                                if (_e7293 < _e4854) {
                                                    let _e7297 = ((_e7293 * 36u) + base_1);
                                                    let _e7302 = storage_0_4_[(_e7297 + 16u)];
                                                    let _e7308 = storage_0_4_[(_e7297 + 17u)];
                                                    let _e7314 = storage_0_4_[(_e7297 + 18u)];
                                                    let _e7320 = storage_0_4_[(_e7297 + 19u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e7320);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e7314);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e7308);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e7302);
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                }
                                                let _e7335 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7337 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7339 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7341 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7343 = (_e7112 + 4u);
                                                let _e7346 = storage_0_4_[_e7343];
                                                let _e7347 = bitcast<f32>(_e7346);
                                                let _e7349 = (_e7112 + 5u);
                                                let _e7352 = storage_0_4_[_e7349];
                                                let _e7353 = bitcast<f32>(_e7352);
                                                let _e7355 = (_e7112 + 6u);
                                                let _e7358 = storage_0_4_[_e7355];
                                                let _e7359 = bitcast<f32>(_e7358);
                                                let _e7361 = (_e7112 + 7u);
                                                let _e7364 = storage_0_4_[_e7361];
                                                let _e7365 = bitcast<f32>(_e7364);
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_local[0u] = _e7346;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_local[(0u + 1u)] = _e7352;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_local[(0u + 2u)] = _e7358;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_local[(0u + 3u)] = _e7364;
                                                let _e7386 = ((_e7335 * _e7335) + ((_e7337 * _e7337) + ((_e7339 * _e7339) + (_e7341 * _e7341))));
                                                let _e7388 = (-(_e7341) / _e7386);
                                                let _e7390 = (-(_e7339) / _e7386);
                                                let _e7392 = (-(_e7337) / _e7386);
                                                let _e7393 = (_e7335 / _e7386);
                                                let _e7396 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_delta[0u];
                                                let _e7397 = bitcast<f32>(_e7396);
                                                let _e7402 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_delta[(0u + 1u)];
                                                let _e7403 = bitcast<f32>(_e7402);
                                                let _e7408 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_delta[(0u + 2u)];
                                                let _e7409 = bitcast<f32>(_e7408);
                                                let _e7414 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_delta[(0u + 3u)];
                                                let _e7415 = bitcast<f32>(_e7414);
                                                let _e7422 = (((_e7390 * _e7409) + ((_e7393 * _e7397) + (_e7388 * _e7415))) - (_e7392 * _e7403));
                                                let _e7429 = ((_e7392 * _e7397) + (((_e7393 * _e7403) - (_e7388 * _e7409)) + (_e7390 * _e7415)));
                                                let _e7436 = ((_e7392 * _e7415) + (((_e7388 * _e7403) + (_e7393 * _e7409)) - (_e7390 * _e7397)));
                                                let _e7443 = ((((_e7393 * _e7415) - (_e7388 * _e7397)) - (_e7390 * _e7403)) - (_e7392 * _e7409));
                                                let _e7450 = (((_e7337 * _e7429) + ((_e7341 * _e7443) + (_e7335 * _e7422))) - (_e7339 * _e7436));
                                                let _e7457 = ((_e7341 * _e7436) + ((_e7335 * _e7429) + ((_e7339 * _e7443) - (_e7337 * _e7422))));
                                                let _e7464 = ((_e7335 * _e7436) + (((_e7339 * _e7422) + (_e7337 * _e7443)) - (_e7341 * _e7429)));
                                                let _e7471 = ((((_e7335 * _e7443) - (_e7341 * _e7422)) - (_e7339 * _e7429)) - (_e7337 * _e7436));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_solved[0u] = bitcast<u32>((((_e7457 * _e7359) + ((_e7471 * _e7347) + (_e7450 * _e7365))) - (_e7464 * _e7353)));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_solved[(0u + 1u)] = bitcast<u32>(((_e7464 * _e7347) + ((_e7457 * _e7365) + ((_e7471 * _e7353) - (_e7450 * _e7359)))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_solved[(0u + 2u)] = bitcast<u32>(((_e7464 * _e7365) + (((_e7450 * _e7353) + (_e7471 * _e7359)) - (_e7457 * _e7347))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_solved[(0u + 3u)] = bitcast<u32>(((((_e7471 * _e7365) - (_e7450 * _e7347)) - (_e7457 * _e7353)) - (_e7464 * _e7359)));
                                                if !((_e4868 >= 1f)) {
                                                    let _e7523 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_local[0u];
                                                    let _e7524 = bitcast<f32>(_e7523);
                                                    let _e7527 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_solved[0u];
                                                    let _e7528 = bitcast<f32>(_e7527);
                                                    let _e7534 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_local[(0u + 1u)];
                                                    let _e7535 = bitcast<f32>(_e7534);
                                                    let _e7540 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_solved[(0u + 1u)];
                                                    let _e7541 = bitcast<f32>(_e7540);
                                                    let _e7548 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_local[(0u + 2u)];
                                                    let _e7549 = bitcast<f32>(_e7548);
                                                    let _e7554 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_solved[(0u + 2u)];
                                                    let _e7555 = bitcast<f32>(_e7554);
                                                    let _e7562 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_local[(0u + 3u)];
                                                    let _e7563 = bitcast<f32>(_e7562);
                                                    let _e7568 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_solved[(0u + 3u)];
                                                    let _e7569 = bitcast<f32>(_e7568);
                                                    let _e7571 = ((((_e7524 * _e7528) + (_e7535 * _e7541)) + (_e7549 * _e7555)) + (_e7563 * _e7569));
                                                    if (_e7571 < 0f) {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e7569);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e7555);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e7541);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e7528);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e7571);
                                                    } else {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e7569;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e7555;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e7541;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e7528;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e7571;
                                                    }
                                                    let _e7590 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7592 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7594 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7596 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7598 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                    if (_e7598 > 0.9999999f) {
                                                        let _e7602 = (1f - _e4868);
                                                        let _e7605 = ((_e7602 * _e7524) + (_e4868 * _e7596));
                                                        let _e7608 = ((_e7602 * _e7535) + (_e4868 * _e7594));
                                                        let _e7611 = ((_e7602 * _e7549) + (_e4868 * _e7592));
                                                        let _e7614 = ((_e7602 * _e7563) + (_e4868 * _e7590));
                                                        let _e7624 = (1f / sqrt(((_e7614 * _e7614) + ((_e7611 * _e7611) + ((_e7608 * _e7608) + (_e7605 * _e7605))))));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e7614 * _e7624);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e7611 * _e7624);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e7608 * _e7624);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e7605 * _e7624);
                                                    } else {
                                                        let _e7639 = select(_e7598, -(_e7598), (_e7598 < 0f));
                                                        let _e7641 = (1f - _e7639);
                                                        let _e7669 = (((_e7639 * ((_e7639 * ((_e7639 * ((_e7639 * ((_e7639 * ((_e7639 * (0.00667009f - (_e7639 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e7641, 0f, (_e7641 < 0f))));
                                                        let _e7672 = select(_e7669, (3.1415927f - _e7669), !((_e7598 >= 0f)));
                                                        let _e7676 = sin(((1f - _e4868) * _e7672));
                                                        let _e7678 = sin((_e4868 * _e7672));
                                                        let _e7681 = (1f / sin(_e7672));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e7563 * _e7676) + (_e7590 * _e7678)) * _e7681);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e7549 * _e7676) + (_e7592 * _e7678)) * _e7681);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e7535 * _e7676) + (_e7594 * _e7678)) * _e7681);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e7524 * _e7676) + (_e7596 * _e7678)) * _e7681);
                                                    }
                                                    let _e7703 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7705 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7707 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7709 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_311_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_value[0u] = bitcast<u32>(_e7709);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_value[(0u + 1u)] = bitcast<u32>(_e7707);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_value[(0u + 2u)] = bitcast<u32>(_e7705);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_value[(0u + 3u)] = bitcast<u32>(_e7703);
                                                } else {
                                                    let _e7730 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_solved[0u];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_value[0u] = _e7730;
                                                    let _e7737 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_solved[(0u + 1u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_value[(0u + 1u)] = _e7737;
                                                    let _e7746 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_solved[(0u + 2u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_value[(0u + 2u)] = _e7746;
                                                    let _e7755 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_solved[(0u + 3u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_value[(0u + 3u)] = _e7755;
                                                }
                                                let _e7762 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_value[0u];
                                                storage_0_4_[_e7343] = _e7762;
                                                let _e7769 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_value[(0u + 1u)];
                                                storage_0_4_[_e7349] = _e7769;
                                                let _e7776 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_value[(0u + 2u)];
                                                storage_0_4_[_e7355] = _e7776;
                                                let _e7783 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_291_u002e_1_u002e_value[(0u + 3u)];
                                                storage_0_4_[_e7361] = _e7783;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            case 8u: {
                let _e7790 = storage_0_3_[(_e252 + 1u)];
                let _e7795 = storage_0_3_[(_e252 + 2u)];
                let _e7800 = storage_0_3_[(_e252 + 12u)];
                let _e7801 = bitcast<f32>(_e7800);
                let _e7806 = storage_0_3_[(_e252 + 4u)];
                let _e7807 = bitcast<f32>(_e7806);
                let _e7814 = storage_0_3_[(_e252 + 11u)];
                let _e7817 = storage_0_3_[(_e252 + 8u)];
                let _e7818 = bitcast<f32>(_e7817);
                let _e7823 = storage_0_3_[(_e252 + 9u)];
                let _e7824 = bitcast<f32>(_e7823);
                let _e7829 = storage_0_3_[(_e252 + 10u)];
                let _e7830 = bitcast<f32>(_e7829);
                let _e7832 = length(vec3<f32>(_e7818, _e7824, _e7830));
                if (_e7832 > 0f) {
                    if !((abs(_e7832) <= 1e30f)) {
                        axis_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        axis_u002e_sroa_u002e_7_u002e_0_ = 0f;
                        axis_u002e_sroa_u002e_9_u002e_0_ = 0f;
                    } else {
                        let _e7846 = (1f / _e7832);
                        axis_u002e_sroa_u002e_0_u002e_0_ = (_e7846 * _e7818);
                        axis_u002e_sroa_u002e_7_u002e_0_ = (_e7846 * _e7824);
                        axis_u002e_sroa_u002e_9_u002e_0_ = (_e7846 * _e7830);
                    }
                } else {
                    axis_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    axis_u002e_sroa_u002e_7_u002e_0_ = 0f;
                    axis_u002e_sroa_u002e_9_u002e_0_ = 0f;
                }
                let _e7860 = axis_u002e_sroa_u002e_0_u002e_0_;
                let _e7862 = axis_u002e_sroa_u002e_7_u002e_0_;
                let _e7864 = axis_u002e_sroa_u002e_9_u002e_0_;
                if (((_e7860 == 0f) & (_e7862 == 0f)) & (_e7864 == 0f)) {
                } else {
                    if ((_e7790 == _e7795) | ((_e7795 >= joint_count_1) | ((_e7790 >= joint_count_1) | ((_e7801 <= 0f) | !((abs(_e7807) <= 1e30f)))))) {
                    } else {
                        chain[0u] = 0u;
                        chain[(0u + 1u)] = 0u;
                        chain[(0u + 2u)] = 0u;
                        chain[(0u + 3u)] = 0u;
                        chain[(0u + 4u)] = 0u;
                        chain[(0u + 5u)] = 0u;
                        chain[(0u + 6u)] = 0u;
                        chain[(0u + 7u)] = 0u;
                        chain[(0u + 8u)] = 0u;
                        chain[(0u + 9u)] = 0u;
                        chain[(0u + 10u)] = 0u;
                        chain[(0u + 11u)] = 0u;
                        chain[(0u + 12u)] = 0u;
                        chain[(0u + 13u)] = 0u;
                        chain[(0u + 14u)] = 0u;
                        chain[(0u + 15u)] = 0u;
                        chain[(0u + 16u)] = 0u;
                        chain[(0u + 17u)] = 0u;
                        chain[(0u + 18u)] = 0u;
                        chain[(0u + 19u)] = 0u;
                        chain[(0u + 20u)] = 0u;
                        chain[(0u + 21u)] = 0u;
                        chain[(0u + 22u)] = 0u;
                        chain[(0u + 23u)] = 0u;
                        chain[(0u + 24u)] = 0u;
                        chain[(0u + 25u)] = 0u;
                        chain[(0u + 26u)] = 0u;
                        chain[(0u + 27u)] = 0u;
                        chain[(0u + 28u)] = 0u;
                        chain[(0u + 29u)] = 0u;
                        chain[(0u + 30u)] = 0u;
                        chain[(0u + 31u)] = 0u;
                        chain[(0u + 32u)] = 0u;
                        chain[(0u + 33u)] = 0u;
                        chain[(0u + 34u)] = 0u;
                        chain[(0u + 35u)] = 0u;
                        chain[(0u + 36u)] = 0u;
                        chain[(0u + 37u)] = 0u;
                        chain[(0u + 38u)] = 0u;
                        chain[(0u + 39u)] = 0u;
                        chain[(0u + 40u)] = 0u;
                        chain[(0u + 41u)] = 0u;
                        chain[(0u + 42u)] = 0u;
                        chain[(0u + 43u)] = 0u;
                        chain[(0u + 44u)] = 0u;
                        chain[(0u + 45u)] = 0u;
                        chain[(0u + 46u)] = 0u;
                        chain[(0u + 47u)] = 0u;
                        chain[(0u + 48u)] = 0u;
                        chain[(0u + 49u)] = 0u;
                        chain[(0u + 50u)] = 0u;
                        chain[(0u + 51u)] = 0u;
                        chain[(0u + 52u)] = 0u;
                        chain[(0u + 53u)] = 0u;
                        chain[(0u + 54u)] = 0u;
                        chain[(0u + 55u)] = 0u;
                        chain[(0u + 56u)] = 0u;
                        chain[(0u + 57u)] = 0u;
                        chain[(0u + 58u)] = 0u;
                        chain[(0u + 59u)] = 0u;
                        chain[(0u + 60u)] = 0u;
                        chain[(0u + 61u)] = 0u;
                        chain[(0u + 62u)] = 0u;
                        chain[(0u + 63u)] = 0u;
                        chain[(0u + 64u)] = 0u;
                        chain[(0u + 65u)] = 0u;
                        chain[(0u + 66u)] = 0u;
                        chain[(0u + 67u)] = 0u;
                        chain[(0u + 68u)] = 0u;
                        chain[(0u + 69u)] = 0u;
                        chain[(0u + 70u)] = 0u;
                        chain[(0u + 71u)] = 0u;
                        chain[(0u + 72u)] = 0u;
                        chain[(0u + 73u)] = 0u;
                        chain[(0u + 74u)] = 0u;
                        chain[(0u + 75u)] = 0u;
                        chain[(0u + 76u)] = 0u;
                        chain[(0u + 77u)] = 0u;
                        chain[(0u + 78u)] = 0u;
                        chain[(0u + 79u)] = 0u;
                        chain[(0u + 80u)] = 0u;
                        chain[(0u + 81u)] = 0u;
                        chain[(0u + 82u)] = 0u;
                        chain[(0u + 83u)] = 0u;
                        chain[(0u + 84u)] = 0u;
                        chain[(0u + 85u)] = 0u;
                        chain[(0u + 86u)] = 0u;
                        chain[(0u + 87u)] = 0u;
                        chain[(0u + 88u)] = 0u;
                        chain[(0u + 89u)] = 0u;
                        chain[(0u + 90u)] = 0u;
                        chain[(0u + 91u)] = 0u;
                        chain[(0u + 92u)] = 0u;
                        chain[(0u + 93u)] = 0u;
                        chain[(0u + 94u)] = 0u;
                        chain[(0u + 95u)] = 0u;
                        chain[(0u + 96u)] = 0u;
                        chain[(0u + 97u)] = 0u;
                        chain[(0u + 98u)] = 0u;
                        chain[(0u + 99u)] = 0u;
                        chain[(0u + 100u)] = 0u;
                        chain[(0u + 101u)] = 0u;
                        chain[(0u + 102u)] = 0u;
                        chain[(0u + 103u)] = 0u;
                        chain[(0u + 104u)] = 0u;
                        chain[(0u + 105u)] = 0u;
                        chain[(0u + 106u)] = 0u;
                        chain[(0u + 107u)] = 0u;
                        chain[(0u + 108u)] = 0u;
                        chain[(0u + 109u)] = 0u;
                        chain[(0u + 110u)] = 0u;
                        chain[(0u + 111u)] = 0u;
                        chain[(0u + 112u)] = 0u;
                        chain[(0u + 113u)] = 0u;
                        chain[(0u + 114u)] = 0u;
                        chain[(0u + 115u)] = 0u;
                        chain[(0u + 116u)] = 0u;
                        chain[(0u + 117u)] = 0u;
                        chain[(0u + 118u)] = 0u;
                        chain[(0u + 119u)] = 0u;
                        chain[(0u + 120u)] = 0u;
                        chain[(0u + 121u)] = 0u;
                        chain[(0u + 122u)] = 0u;
                        chain[(0u + 123u)] = 0u;
                        chain[(0u + 124u)] = 0u;
                        chain[(0u + 125u)] = 0u;
                        chain[(0u + 126u)] = 0u;
                        chain[(0u + 127u)] = 0u;
                        indvars_u002e_iv = 1u;
                        end_u002e_sroa_u002e_0_ = _e7795;
                        count_u002e_sroa_u002e_0_ = 0u;
                        found_root_u002e_sroa_u002e_0_ = 0u;
                        loop {
                            let _e8405 = indvars_u002e_iv;
                            out_u002e_indvars_u002e_iv = _e8405;
                            let _e8408 = end_u002e_sroa_u002e_0_;
                            let _e8410 = count_u002e_sroa_u002e_0_;
                            out_u002e_count_u002e_sroa_u002e_0_ = _e8410;
                            let _e8413 = found_root_u002e_sroa_u002e_0_;
                            chain[(0u + _e8410)] = _e8408;
                            let _e8418 = (_e8410 + 1u);
                            out_u002e_101_ = _e8418;
                            if (_e8408 == _e7790) {
                                running_u002e_sroa_u002e_0_u002e_1_ = false;
                                found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                end_u002e_sroa_u002e_0_u002e_1_ = _e8408;
                            } else {
                                if (_e8408 < joint_count_1) {
                                    let _e8432 = storage_0_2_[((_e8408 * 20u) + skeleton_base_1)];
                                    let _e8433 = (_e8432 < joint_count_1);
                                    running_u002e_sroa_u002e_0_u002e_1_ = _e8433;
                                    found_root_u002e_sroa_u002e_0_u002e_1_ = _e8413;
                                    end_u002e_sroa_u002e_0_u002e_1_ = select(_e8408, _e8432, _e8433);
                                } else {
                                    running_u002e_sroa_u002e_0_u002e_1_ = false;
                                    found_root_u002e_sroa_u002e_0_u002e_1_ = _e8413;
                                    end_u002e_sroa_u002e_0_u002e_1_ = _e8408;
                                }
                            }
                            let _e8443 = running_u002e_sroa_u002e_0_u002e_1_;
                            let _e8445 = found_root_u002e_sroa_u002e_0_u002e_1_;
                            out_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e8445;
                            let _e8448 = end_u002e_sroa_u002e_0_u002e_1_;
                            if select(false, (_e8410 < 127u), _e8443) {
                                indvars_u002e_iv = (_e8405 + 1u);
                                end_u002e_sroa_u002e_0_ = _e8448;
                                count_u002e_sroa_u002e_0_ = _e8418;
                                found_root_u002e_sroa_u002e_0_ = _e8445;
                                continue;
                            } else {
                                break;
                            }
                        }
                        let _e8482 = out_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                        let _e8484 = out_u002e_count_u002e_sroa_u002e_0_;
                        let _e8486 = out_u002e_101_;
                        let _e8488 = out_u002e_indvars_u002e_iv;
                        if ((_e8484 == 0u) | (_e8482 == 0u)) {
                        } else {
                            shares[0u] = 0u;
                            shares[(0u + 1u)] = 0u;
                            shares[(0u + 2u)] = 0u;
                            shares[(0u + 3u)] = 0u;
                            shares[(0u + 4u)] = 0u;
                            shares[(0u + 5u)] = 0u;
                            shares[(0u + 6u)] = 0u;
                            shares[(0u + 7u)] = 0u;
                            shares[(0u + 8u)] = 0u;
                            shares[(0u + 9u)] = 0u;
                            shares[(0u + 10u)] = 0u;
                            shares[(0u + 11u)] = 0u;
                            shares[(0u + 12u)] = 0u;
                            shares[(0u + 13u)] = 0u;
                            shares[(0u + 14u)] = 0u;
                            shares[(0u + 15u)] = 0u;
                            shares[(0u + 16u)] = 0u;
                            shares[(0u + 17u)] = 0u;
                            shares[(0u + 18u)] = 0u;
                            shares[(0u + 19u)] = 0u;
                            shares[(0u + 20u)] = 0u;
                            shares[(0u + 21u)] = 0u;
                            shares[(0u + 22u)] = 0u;
                            shares[(0u + 23u)] = 0u;
                            shares[(0u + 24u)] = 0u;
                            shares[(0u + 25u)] = 0u;
                            shares[(0u + 26u)] = 0u;
                            shares[(0u + 27u)] = 0u;
                            shares[(0u + 28u)] = 0u;
                            shares[(0u + 29u)] = 0u;
                            shares[(0u + 30u)] = 0u;
                            shares[(0u + 31u)] = 0u;
                            shares[(0u + 32u)] = 0u;
                            shares[(0u + 33u)] = 0u;
                            shares[(0u + 34u)] = 0u;
                            shares[(0u + 35u)] = 0u;
                            shares[(0u + 36u)] = 0u;
                            shares[(0u + 37u)] = 0u;
                            shares[(0u + 38u)] = 0u;
                            shares[(0u + 39u)] = 0u;
                            shares[(0u + 40u)] = 0u;
                            shares[(0u + 41u)] = 0u;
                            shares[(0u + 42u)] = 0u;
                            shares[(0u + 43u)] = 0u;
                            shares[(0u + 44u)] = 0u;
                            shares[(0u + 45u)] = 0u;
                            shares[(0u + 46u)] = 0u;
                            shares[(0u + 47u)] = 0u;
                            shares[(0u + 48u)] = 0u;
                            shares[(0u + 49u)] = 0u;
                            shares[(0u + 50u)] = 0u;
                            shares[(0u + 51u)] = 0u;
                            shares[(0u + 52u)] = 0u;
                            shares[(0u + 53u)] = 0u;
                            shares[(0u + 54u)] = 0u;
                            shares[(0u + 55u)] = 0u;
                            shares[(0u + 56u)] = 0u;
                            shares[(0u + 57u)] = 0u;
                            shares[(0u + 58u)] = 0u;
                            shares[(0u + 59u)] = 0u;
                            shares[(0u + 60u)] = 0u;
                            shares[(0u + 61u)] = 0u;
                            shares[(0u + 62u)] = 0u;
                            shares[(0u + 63u)] = 0u;
                            shares[(0u + 64u)] = 0u;
                            shares[(0u + 65u)] = 0u;
                            shares[(0u + 66u)] = 0u;
                            shares[(0u + 67u)] = 0u;
                            shares[(0u + 68u)] = 0u;
                            shares[(0u + 69u)] = 0u;
                            shares[(0u + 70u)] = 0u;
                            shares[(0u + 71u)] = 0u;
                            shares[(0u + 72u)] = 0u;
                            shares[(0u + 73u)] = 0u;
                            shares[(0u + 74u)] = 0u;
                            shares[(0u + 75u)] = 0u;
                            shares[(0u + 76u)] = 0u;
                            shares[(0u + 77u)] = 0u;
                            shares[(0u + 78u)] = 0u;
                            shares[(0u + 79u)] = 0u;
                            shares[(0u + 80u)] = 0u;
                            shares[(0u + 81u)] = 0u;
                            shares[(0u + 82u)] = 0u;
                            shares[(0u + 83u)] = 0u;
                            shares[(0u + 84u)] = 0u;
                            shares[(0u + 85u)] = 0u;
                            shares[(0u + 86u)] = 0u;
                            shares[(0u + 87u)] = 0u;
                            shares[(0u + 88u)] = 0u;
                            shares[(0u + 89u)] = 0u;
                            shares[(0u + 90u)] = 0u;
                            shares[(0u + 91u)] = 0u;
                            shares[(0u + 92u)] = 0u;
                            shares[(0u + 93u)] = 0u;
                            shares[(0u + 94u)] = 0u;
                            shares[(0u + 95u)] = 0u;
                            shares[(0u + 96u)] = 0u;
                            shares[(0u + 97u)] = 0u;
                            shares[(0u + 98u)] = 0u;
                            shares[(0u + 99u)] = 0u;
                            shares[(0u + 100u)] = 0u;
                            shares[(0u + 101u)] = 0u;
                            shares[(0u + 102u)] = 0u;
                            shares[(0u + 103u)] = 0u;
                            shares[(0u + 104u)] = 0u;
                            shares[(0u + 105u)] = 0u;
                            shares[(0u + 106u)] = 0u;
                            shares[(0u + 107u)] = 0u;
                            shares[(0u + 108u)] = 0u;
                            shares[(0u + 109u)] = 0u;
                            shares[(0u + 110u)] = 0u;
                            shares[(0u + 111u)] = 0u;
                            shares[(0u + 112u)] = 0u;
                            shares[(0u + 113u)] = 0u;
                            shares[(0u + 114u)] = 0u;
                            shares[(0u + 115u)] = 0u;
                            shares[(0u + 116u)] = 0u;
                            shares[(0u + 117u)] = 0u;
                            shares[(0u + 118u)] = 0u;
                            shares[(0u + 119u)] = 0u;
                            shares[(0u + 120u)] = 0u;
                            shares[(0u + 121u)] = 0u;
                            shares[(0u + 122u)] = 0u;
                            shares[(0u + 123u)] = 0u;
                            shares[(0u + 124u)] = 0u;
                            shares[(0u + 125u)] = 0u;
                            shares[(0u + 126u)] = 0u;
                            shares[(0u + 127u)] = 0u;
                            total_u002e_sroa_u002e_0_ = 0f;
                            slot_u002e_sroa_u002e_0_ = 0u;
                            loop {
                                let _e9031 = total_u002e_sroa_u002e_0_;
                                let _e9033 = slot_u002e_sroa_u002e_0_;
                                let _e9036 = (f32((_e8486 - _e9033)) / f32(_e8486));
                                if ((_e7814 & 2147483647u) == 0u) {
                                    _0_u002e_sroa_u002e_0_u002e_0_1 = (_e9036 * _e9036);
                                } else {
                                    let _e9041 = storage_0_3_[(_e252 + 5u)];
                                    let _e9043 = u32(bitcast<f32>(_e9041));
                                    let _e9046 = storage_0_3_[(_e252 + 6u)];
                                    let _e9048 = u32(bitcast<f32>(_e9046));
                                    let _e9051 = storage_0_3_[(_e252 + 7u)];
                                    let _e9053 = u32(bitcast<f32>(_e9051));
                                    let _e9056 = storage_0_3_[(_e252 + 13u)];
                                    let _e9058 = u32(bitcast<f32>(_e9056));
                                    let _e9066 = (clamp(_e9036, 0f, 1f) * f32(_e9048));
                                    let _e9071 = (clamp(clamp((select(_e7807, -(_e7807), (_e7807 < 0f)) / 3.1415927f), 0f, 1f), 0f, 1f) * f32(_e9053));
                                    let _e9077 = (clamp(0.5f, 0f, 1f) * f32(_e9058));
                                    let _e9078 = floor(_e9066);
                                    let _e9079 = floor(_e9071);
                                    let _e9080 = floor(_e9077);
                                    let _e9082 = min(u32(_e9078), _e9048);
                                    let _e9084 = min(u32(_e9079), _e9053);
                                    let _e9086 = min(u32(_e9080), _e9058);
                                    let _e9092 = min((_e9084 + 1u), _e9053);
                                    let _e9096 = (_e9066 - _e9078);
                                    let _e9097 = (_e9071 - _e9079);
                                    let _e9100 = (_e9048 + 1u);
                                    let _e9102 = (_e9053 + 1u);
                                    let _e9103 = (_e9086 * _e9102);
                                    let _e9105 = ((_e9103 + _e9084) * _e9100);
                                    let _e9106 = (_e9082 + _e9043);
                                    let _e9110 = storage_0_3_[(_e9105 + _e9106)];
                                    let _e9111 = bitcast<f32>(_e9110);
                                    let _e9112 = (min((_e9082 + 1u), _e9048) + _e9043);
                                    let _e9116 = storage_0_3_[(_e9105 + _e9112)];
                                    let _e9120 = ((_e9096 * (bitcast<f32>(_e9116) - _e9111)) + _e9111);
                                    let _e9122 = ((_e9103 + _e9092) * _e9100);
                                    let _e9126 = storage_0_3_[(_e9122 + _e9106)];
                                    let _e9127 = bitcast<f32>(_e9126);
                                    let _e9131 = storage_0_3_[(_e9122 + _e9112)];
                                    let _e9138 = (_e9120 + (_e9097 * (((_e9096 * (bitcast<f32>(_e9131) - _e9127)) + _e9127) - _e9120)));
                                    let _e9139 = (min((_e9086 + 1u), _e9058) * _e9102);
                                    let _e9141 = ((_e9139 + _e9084) * _e9100);
                                    let _e9145 = storage_0_3_[(_e9141 + _e9106)];
                                    let _e9146 = bitcast<f32>(_e9145);
                                    let _e9150 = storage_0_3_[(_e9141 + _e9112)];
                                    let _e9154 = ((_e9096 * (bitcast<f32>(_e9150) - _e9146)) + _e9146);
                                    let _e9156 = ((_e9139 + _e9092) * _e9100);
                                    let _e9160 = storage_0_3_[(_e9156 + _e9106)];
                                    let _e9161 = bitcast<f32>(_e9160);
                                    let _e9165 = storage_0_3_[(_e9156 + _e9112)];
                                    let _e9175 = (_e9138 + ((_e9077 - _e9080) * ((_e9154 + (_e9097 * (((_e9096 * (bitcast<f32>(_e9165) - _e9161)) + _e9161) - _e9154))) - _e9138)));
                                    _0_u002e_sroa_u002e_0_u002e_0_1 = select(0f, _e9175, (_e9175 > 0f));
                                }
                                let _e9182 = _0_u002e_sroa_u002e_0_u002e_0_1;
                                shares[(0u + _e9033)] = bitcast<u32>(_e9182);
                                let _e9187 = (_e9031 + _e9182);
                                out_u002e_109_ = _e9187;
                                let _e9190 = (_e9033 + 1u);
                                if (_e9190 == _e8488) {
                                    break;
                                } else {
                                    total_u002e_sroa_u002e_0_ = _e9187;
                                    slot_u002e_sroa_u002e_0_ = _e9190;
                                    continue;
                                }
                            }
                            let _e9195 = out_u002e_109_;
                            if !((_e9195 <= 0f)) {
                                if !((abs(_e9195) <= 1e30f)) {
                                } else {
                                    position_u002e_sroa_u002e_0_ = 0u;
                                    loop {
                                        let _e9209 = position_u002e_sroa_u002e_0_;
                                        let _e9210 = (_e8484 - _e9209);
                                        let _e9214 = chain[(0u + _e9210)];
                                        let _e9218 = shares[(0u + _e9210)];
                                        let _e9220 = (bitcast<f32>(_e9218) / _e9195);
                                        if (_e9220 > 0f) {
                                            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                            let _e9228 = storage_0_2_[((_e9214 * 20u) + skeleton_base_1)];
                                            if (_e9228 < _e9214) {
                                                let _e9232 = ((_e9228 * 36u) + base_1);
                                                let _e9237 = storage_0_4_[(_e9232 + 16u)];
                                                let _e9243 = storage_0_4_[(_e9232 + 17u)];
                                                let _e9249 = storage_0_4_[(_e9232 + 18u)];
                                                let _e9255 = storage_0_4_[(_e9232 + 19u)];
                                                w_u002e_sroa_u002e_0_u002e_0_1 = bitcast<f32>(_e9255);
                                                z_u002e_sroa_u002e_0_u002e_0_1 = bitcast<f32>(_e9249);
                                                y_u002e_sroa_u002e_0_u002e_0_1 = bitcast<f32>(_e9243);
                                                x_u002e_sroa_u002e_0_u002e_0_1 = bitcast<f32>(_e9237);
                                            } else {
                                                w_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                                z_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                y_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                x_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                            }
                                            let _e9270 = w_u002e_sroa_u002e_0_u002e_0_1;
                                            let _e9272 = z_u002e_sroa_u002e_0_u002e_0_1;
                                            let _e9274 = y_u002e_sroa_u002e_0_u002e_0_1;
                                            let _e9276 = x_u002e_sroa_u002e_0_u002e_0_1;
                                            let _e9279 = ((_e9220 * _e7807) * 0.5f);
                                            let _e9280 = sin(_e9279);
                                            let _e9281 = cos(_e9279);
                                            let _e9282 = (_e7860 * _e9280);
                                            let _e9283 = (_e7862 * _e9280);
                                            let _e9284 = (_e7864 * _e9280);
                                            let _e9287 = ((_e9214 * 36u) + base_1);
                                            let _e9289 = (_e9287 + 4u);
                                            let _e9292 = storage_0_4_[_e9289];
                                            let _e9293 = bitcast<f32>(_e9292);
                                            let _e9295 = (_e9287 + 5u);
                                            let _e9298 = storage_0_4_[_e9295];
                                            let _e9299 = bitcast<f32>(_e9298);
                                            let _e9301 = (_e9287 + 6u);
                                            let _e9304 = storage_0_4_[_e9301];
                                            let _e9305 = bitcast<f32>(_e9304);
                                            let _e9307 = (_e9287 + 7u);
                                            let _e9310 = storage_0_4_[_e9307];
                                            let _e9311 = bitcast<f32>(_e9310);
                                            local_1[0u] = _e9292;
                                            local_1[(0u + 1u)] = _e9298;
                                            local_1[(0u + 2u)] = _e9304;
                                            local_1[(0u + 3u)] = _e9310;
                                            let _e9326 = ((_e9270 * _e9270) + ((_e9272 * _e9272) + ((_e9274 * _e9274) + (_e9276 * _e9276))));
                                            let _e9328 = (-(_e9276) / _e9326);
                                            let _e9330 = (-(_e9274) / _e9326);
                                            let _e9332 = (-(_e9272) / _e9326);
                                            let _e9333 = (_e9270 / _e9326);
                                            let _e9340 = (((_e9284 * _e9330) + ((_e9282 * _e9333) + (_e9281 * _e9328))) - (_e9283 * _e9332));
                                            let _e9347 = ((_e9282 * _e9332) + ((_e9281 * _e9330) + ((_e9283 * _e9333) - (_e9284 * _e9328))));
                                            let _e9354 = ((_e9281 * _e9332) + (((_e9283 * _e9328) + (_e9284 * _e9333)) - (_e9282 * _e9330)));
                                            let _e9361 = ((((_e9281 * _e9333) - (_e9282 * _e9328)) - (_e9283 * _e9330)) - (_e9284 * _e9332));
                                            let _e9368 = (((_e9272 * _e9347) + ((_e9276 * _e9361) + (_e9270 * _e9340))) - (_e9274 * _e9354));
                                            let _e9375 = ((_e9276 * _e9354) + ((_e9270 * _e9347) + ((_e9274 * _e9361) - (_e9272 * _e9340))));
                                            let _e9382 = ((_e9270 * _e9354) + (((_e9274 * _e9340) + (_e9272 * _e9361)) - (_e9276 * _e9347)));
                                            let _e9389 = ((((_e9270 * _e9361) - (_e9276 * _e9340)) - (_e9274 * _e9347)) - (_e9272 * _e9354));
                                            solved[0u] = bitcast<u32>((((_e9375 * _e9305) + ((_e9389 * _e9293) + (_e9368 * _e9311))) - (_e9382 * _e9299)));
                                            solved[(0u + 1u)] = bitcast<u32>(((_e9382 * _e9293) + ((_e9375 * _e9311) + ((_e9389 * _e9299) - (_e9368 * _e9305)))));
                                            solved[(0u + 2u)] = bitcast<u32>(((_e9382 * _e9311) + (((_e9368 * _e9299) + (_e9389 * _e9305)) - (_e9375 * _e9293))));
                                            solved[(0u + 3u)] = bitcast<u32>(((((_e9389 * _e9311) - (_e9368 * _e9293)) - (_e9375 * _e9299)) - (_e9382 * _e9305)));
                                            if !((_e7801 >= 1f)) {
                                                let _e9432 = local_1[0u];
                                                let _e9433 = bitcast<f32>(_e9432);
                                                let _e9436 = solved[0u];
                                                let _e9437 = bitcast<f32>(_e9436);
                                                let _e9443 = local_1[(0u + 1u)];
                                                let _e9444 = bitcast<f32>(_e9443);
                                                let _e9449 = solved[(0u + 1u)];
                                                let _e9450 = bitcast<f32>(_e9449);
                                                let _e9457 = local_1[(0u + 2u)];
                                                let _e9458 = bitcast<f32>(_e9457);
                                                let _e9463 = solved[(0u + 2u)];
                                                let _e9464 = bitcast<f32>(_e9463);
                                                let _e9471 = local_1[(0u + 3u)];
                                                let _e9472 = bitcast<f32>(_e9471);
                                                let _e9477 = solved[(0u + 3u)];
                                                let _e9478 = bitcast<f32>(_e9477);
                                                let _e9480 = ((((_e9433 * _e9437) + (_e9444 * _e9450)) + (_e9458 * _e9464)) + (_e9472 * _e9478));
                                                if (_e9480 < 0f) {
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e9478);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e9464);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e9450);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e9437);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e9480);
                                                } else {
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e9478;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e9464;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e9450;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e9437;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e9480;
                                                }
                                                let _e9499 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                let _e9501 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                let _e9503 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                let _e9505 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                let _e9507 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                if (_e9507 > 0.9999999f) {
                                                    let _e9511 = (1f - _e7801);
                                                    let _e9514 = ((_e9511 * _e9433) + (_e7801 * _e9505));
                                                    let _e9517 = ((_e9511 * _e9444) + (_e7801 * _e9503));
                                                    let _e9520 = ((_e9511 * _e9458) + (_e7801 * _e9501));
                                                    let _e9523 = ((_e9511 * _e9472) + (_e7801 * _e9499));
                                                    let _e9533 = (1f / sqrt(((_e9523 * _e9523) + ((_e9520 * _e9520) + ((_e9517 * _e9517) + (_e9514 * _e9514))))));
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e9523 * _e9533);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e9520 * _e9533);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e9517 * _e9533);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e9514 * _e9533);
                                                } else {
                                                    let _e9548 = select(_e9507, -(_e9507), (_e9507 < 0f));
                                                    let _e9550 = (1f - _e9548);
                                                    let _e9578 = (((_e9548 * ((_e9548 * ((_e9548 * ((_e9548 * ((_e9548 * ((_e9548 * (0.00667009f - (_e9548 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e9550, 0f, (_e9550 < 0f))));
                                                    let _e9581 = select(_e9578, (3.1415927f - _e9578), !((_e9507 >= 0f)));
                                                    let _e9585 = sin(((1f - _e7801) * _e9581));
                                                    let _e9587 = sin((_e7801 * _e9581));
                                                    let _e9590 = (1f / sin(_e9581));
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e9472 * _e9585) + (_e9499 * _e9587)) * _e9590);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e9458 * _e9585) + (_e9501 * _e9587)) * _e9590);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e9444 * _e9585) + (_e9503 * _e9587)) * _e9590);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e9433 * _e9585) + (_e9505 * _e9587)) * _e9590);
                                                }
                                                let _e9612 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e9614 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e9616 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e9618 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_113_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                value[0u] = bitcast<u32>(_e9618);
                                                value[(0u + 1u)] = bitcast<u32>(_e9616);
                                                value[(0u + 2u)] = bitcast<u32>(_e9614);
                                                value[(0u + 3u)] = bitcast<u32>(_e9612);
                                            } else {
                                                let _e9639 = solved[0u];
                                                value[0u] = _e9639;
                                                let _e9646 = solved[(0u + 1u)];
                                                value[(0u + 1u)] = _e9646;
                                                let _e9655 = solved[(0u + 2u)];
                                                value[(0u + 2u)] = _e9655;
                                                let _e9664 = solved[(0u + 3u)];
                                                value[(0u + 3u)] = _e9664;
                                            }
                                            let _e9671 = value[0u];
                                            storage_0_4_[_e9289] = _e9671;
                                            let _e9676 = value[(0u + 1u)];
                                            storage_0_4_[_e9295] = _e9676;
                                            let _e9681 = value[(0u + 2u)];
                                            storage_0_4_[_e9301] = _e9681;
                                            let _e9686 = value[(0u + 3u)];
                                            storage_0_4_[_e9307] = _e9686;
                                        }
                                        let _e9690 = (_e9209 + 1u);
                                        if (_e9690 == _e8488) {
                                            break;
                                        } else {
                                            position_u002e_sroa_u002e_0_ = _e9690;
                                            continue;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            default: {
                if (_e255 > 3u) {
                    let _e9697 = storage_0_3_[_e252];
                    let _e9702 = storage_0_3_[(_e252 + 1u)];
                    if (_e9702 < joint_count_1) {
                        let _e9708 = storage_0_3_[(_e252 + 8u)];
                        let _e9709 = bitcast<f32>(_e9708);
                        let _e9714 = storage_0_3_[(_e252 + 9u)];
                        let _e9715 = bitcast<f32>(_e9714);
                        let _e9720 = storage_0_3_[(_e252 + 10u)];
                        let _e9721 = bitcast<f32>(_e9720);
                        let _e9726 = storage_0_3_[(_e252 + 4u)];
                        let _e9727 = bitcast<f32>(_e9726);
                        let _e9732 = storage_0_3_[(_e252 + 5u)];
                        let _e9733 = bitcast<f32>(_e9732);
                        switch _e9697 {
                            case 4u: {
                                let _e9740 = length(vec3<f32>(_e9709, _e9715, _e9721));
                                if (_e9740 > 0f) {
                                    if !((abs(_e9740) <= 1e30f)) {
                                        axis1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                        axis1_u002e_sroa_u002e_8_u002e_0_ = 0f;
                                        axis1_u002e_sroa_u002e_10_u002e_0_ = 0f;
                                    } else {
                                        let _e9754 = (1f / _e9740);
                                        axis1_u002e_sroa_u002e_0_u002e_0_ = (_e9754 * _e9709);
                                        axis1_u002e_sroa_u002e_8_u002e_0_ = (_e9754 * _e9715);
                                        axis1_u002e_sroa_u002e_10_u002e_0_ = (_e9754 * _e9721);
                                    }
                                } else {
                                    axis1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                    axis1_u002e_sroa_u002e_8_u002e_0_ = 0f;
                                    axis1_u002e_sroa_u002e_10_u002e_0_ = 0f;
                                }
                                let _e9768 = axis1_u002e_sroa_u002e_0_u002e_0_;
                                let _e9770 = axis1_u002e_sroa_u002e_8_u002e_0_;
                                let _e9772 = axis1_u002e_sroa_u002e_10_u002e_0_;
                                if (((_e9768 == 0f) & (_e9770 == 0f)) & (_e9772 == 0f)) {
                                } else {
                                    if !((abs(_e9727) <= 1e30f)) {
                                    } else {
                                        if ((_e9727 > _e9733) | !((abs(_e9733) <= 1e30f))) {
                                        } else {
                                            let _e9793 = ((_e9702 * 36u) + base_1);
                                            let _e9795 = (_e9793 + 4u);
                                            let _e9798 = storage_0_4_[_e9795];
                                            let _e9801 = (_e9793 + 5u);
                                            let _e9804 = storage_0_4_[_e9801];
                                            let _e9807 = (_e9793 + 6u);
                                            let _e9810 = storage_0_4_[_e9807];
                                            let _e9813 = (_e9793 + 7u);
                                            let _e9816 = storage_0_4_[_e9813];
                                            let _e9826 = (clamp((atan2(dot(vec3<f32>(bitcast<f32>(_e9798), bitcast<f32>(_e9804), bitcast<f32>(_e9810)), vec3<f32>(_e9768, _e9770, _e9772)), bitcast<f32>(_e9816)) * 2f), _e9727, _e9733) * 0.5f);
                                            let _e9827 = sin(_e9826);
                                            storage_0_4_[_e9795] = bitcast<u32>((_e9768 * _e9827));
                                            storage_0_4_[_e9801] = bitcast<u32>((_e9770 * _e9827));
                                            storage_0_4_[_e9807] = bitcast<u32>((_e9772 * _e9827));
                                            storage_0_4_[_e9813] = bitcast<u32>(cos(_e9826));
                                        }
                                    }
                                }
                            }
                            case 5u: {
                                let _e9845 = length(vec3<f32>(_e9709, _e9715, _e9721));
                                if (_e9845 > 0f) {
                                    if !((abs(_e9845) <= 1e30f)) {
                                        axis1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        axis1_u002e_sroa_u002e_10_u002e_0_1 = 0f;
                                        axis1_u002e_sroa_u002e_12_u002e_0_ = 0f;
                                    } else {
                                        let _e9859 = (1f / _e9845);
                                        axis1_u002e_sroa_u002e_0_u002e_0_1 = (_e9859 * _e9709);
                                        axis1_u002e_sroa_u002e_10_u002e_0_1 = (_e9859 * _e9715);
                                        axis1_u002e_sroa_u002e_12_u002e_0_ = (_e9859 * _e9721);
                                    }
                                } else {
                                    axis1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    axis1_u002e_sroa_u002e_10_u002e_0_1 = 0f;
                                    axis1_u002e_sroa_u002e_12_u002e_0_ = 0f;
                                }
                                let _e9873 = axis1_u002e_sroa_u002e_0_u002e_0_1;
                                let _e9875 = axis1_u002e_sroa_u002e_10_u002e_0_1;
                                let _e9877 = axis1_u002e_sroa_u002e_12_u002e_0_;
                                if (((_e9873 == 0f) & (_e9875 == 0f)) & (_e9877 == 0f)) {
                                } else {
                                    if ((_e9727 > 3.1415927f) | ((_e9727 < 0f) | !((abs(_e9727) <= 1e30f)))) {
                                    } else {
                                        let _e9898 = ((_e9702 * 36u) + base_1);
                                        let _e9900 = (_e9898 + 4u);
                                        let _e9903 = storage_0_4_[_e9900];
                                        let _e9904 = bitcast<f32>(_e9903);
                                        let _e9906 = (_e9898 + 5u);
                                        let _e9909 = storage_0_4_[_e9906];
                                        let _e9910 = bitcast<f32>(_e9909);
                                        let _e9912 = (_e9898 + 6u);
                                        let _e9915 = storage_0_4_[_e9912];
                                        let _e9916 = bitcast<f32>(_e9915);
                                        let _e9918 = (_e9898 + 7u);
                                        let _e9921 = storage_0_4_[_e9918];
                                        let _e9922 = bitcast<f32>(_e9921);
                                        unnamed_9[0u] = _e9903;
                                        unnamed_9[(0u + 1u)] = _e9909;
                                        unnamed_9[(0u + 2u)] = _e9915;
                                        unnamed_9[(0u + 3u)] = _e9921;
                                        unnamed_8[0u] = bitcast<u32>(_e9873);
                                        unnamed_8[(0u + 1u)] = bitcast<u32>(_e9875);
                                        unnamed_8[(0u + 2u)] = bitcast<u32>(_e9877);
                                        let _e9944 = unnamed_9[(0u + 3u)];
                                        let _e9945 = bitcast<f32>(_e9944);
                                        let _e9948 = unnamed_9[0u];
                                        let _e9949 = bitcast<f32>(_e9948);
                                        let _e9954 = unnamed_9[(0u + 1u)];
                                        let _e9955 = bitcast<f32>(_e9954);
                                        let _e9960 = unnamed_9[(0u + 2u)];
                                        let _e9961 = bitcast<f32>(_e9960);
                                        let _e9966 = ((_e9945 * _e9945) - dot(vec3<f32>(_e9949, _e9955, _e9961), vec3<f32>(_e9949, _e9955, _e9961)));
                                        let _e9969 = unnamed_8[0u];
                                        let _e9970 = bitcast<f32>(_e9969);
                                        let _e9975 = unnamed_8[(0u + 1u)];
                                        let _e9976 = bitcast<f32>(_e9975);
                                        let _e9981 = unnamed_8[(0u + 2u)];
                                        let _e9982 = bitcast<f32>(_e9981);
                                        let _e9990 = (dot(vec3<f32>(_e9970, _e9976, _e9982), vec3<f32>(_e9949, _e9955, _e9961)) * 2f);
                                        let _e10010 = (_e9945 * 2f);
                                        _14_[0u] = bitcast<u32>(((_e10010 * cross(vec3<f32>(_e9949, _e9955, _e9961), vec3<f32>(_e9970, _e9976, _e9982)).x) + ((_e9966 * _e9970) + (_e9949 * _e9990))));
                                        _14_[(0u + 1u)] = bitcast<u32>((((_e9966 * _e9976) + (_e9955 * _e9990)) + (_e10010 * cross(vec3<f32>(_e9949, _e9955, _e9961), vec3<f32>(_e9970, _e9976, _e9982)).y)));
                                        _14_[(0u + 2u)] = bitcast<u32>((((_e9966 * _e9982) + (_e9961 * _e9990)) + (_e10010 * cross(vec3<f32>(_e9949, _e9955, _e9961), vec3<f32>(_e9970, _e9976, _e9982)).z)));
                                        let _e10032 = _14_[0u];
                                        let _e10033 = bitcast<f32>(_e10032);
                                        let _e10036 = _14_[(0u + 1u)];
                                        let _e10037 = bitcast<f32>(_e10036);
                                        let _e10040 = _14_[(0u + 2u)];
                                        let _e10041 = bitcast<f32>(_e10040);
                                        let _e10043 = length(vec3<f32>(_e10033, _e10037, _e10041));
                                        if (_e10043 > 0f) {
                                            if !((abs(_e10043) <= 1e30f)) {
                                                current_u002e_sroa_u002e_9_u002e_0_ = 0f;
                                                current_u002e_sroa_u002e_11_u002e_0_ = 0f;
                                                current_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                            } else {
                                                let _e10057 = (1f / _e10043);
                                                current_u002e_sroa_u002e_9_u002e_0_ = (_e10037 * _e10057);
                                                current_u002e_sroa_u002e_11_u002e_0_ = (_e10041 * _e10057);
                                                current_u002e_sroa_u002e_0_u002e_0_ = (_e10033 * _e10057);
                                            }
                                        } else {
                                            current_u002e_sroa_u002e_9_u002e_0_ = 0f;
                                            current_u002e_sroa_u002e_11_u002e_0_ = 0f;
                                            current_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                        }
                                        let _e10071 = current_u002e_sroa_u002e_9_u002e_0_;
                                        let _e10073 = current_u002e_sroa_u002e_11_u002e_0_;
                                        let _e10075 = current_u002e_sroa_u002e_0_u002e_0_;
                                        if ((_e10073 == 0f) & ((_e10071 == 0f) & (_e10075 == 0f))) {
                                        } else {
                                            let _e10089 = clamp(dot(vec3<f32>(_e10075, _e10071, _e10073), vec3<f32>(_e9873, _e9875, _e9877)), -1f, 1f);
                                            let _e10090 = sin(_e9727);
                                            let _e10091 = cos(_e9727);
                                            if !((_e10089 >= _e10091)) {
                                                let _e10097 = (_e10075 - (_e9873 * _e10089));
                                                let _e10098 = (_e10071 - (_e9875 * _e10089));
                                                let _e10099 = (_e10073 - (_e9877 * _e10089));
                                                let _e10101 = length(vec3<f32>(_e10097, _e10098, _e10099));
                                                if (_e10101 > 0f) {
                                                    if !((abs(_e10101) <= 1e30f)) {
                                                        perpendicular_u002e_sroa_u002e_9_u002e_0_ = 0f;
                                                        perpendicular_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                                        perpendicular_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    } else {
                                                        let _e10115 = (1f / _e10101);
                                                        perpendicular_u002e_sroa_u002e_9_u002e_0_ = (_e10099 * _e10115);
                                                        perpendicular_u002e_sroa_u002e_7_u002e_0_ = (_e10098 * _e10115);
                                                        perpendicular_u002e_sroa_u002e_0_u002e_0_ = (_e10097 * _e10115);
                                                    }
                                                } else {
                                                    perpendicular_u002e_sroa_u002e_9_u002e_0_ = 0f;
                                                    perpendicular_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                                    perpendicular_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                }
                                                let _e10129 = perpendicular_u002e_sroa_u002e_9_u002e_0_;
                                                let _e10131 = perpendicular_u002e_sroa_u002e_7_u002e_0_;
                                                let _e10133 = perpendicular_u002e_sroa_u002e_0_u002e_0_;
                                                if ((_e10129 == 0f) & ((_e10131 == 0f) & (_e10133 == 0f))) {
                                                } else {
                                                    boundary[0u] = bitcast<u32>(((_e9873 * _e10091) + (_e10090 * _e10133)));
                                                    boundary[(0u + 1u)] = bitcast<u32>(((_e9875 * _e10091) + (_e10090 * _e10131)));
                                                    boundary[(0u + 2u)] = bitcast<u32>(((_e9877 * _e10091) + (_e10090 * _e10129)));
                                                    unnamed_7[0u] = bitcast<u32>(_e10075);
                                                    unnamed_7[(0u + 1u)] = bitcast<u32>(_e10071);
                                                    unnamed_7[(0u + 2u)] = bitcast<u32>(_e10073);
                                                    let _e10171 = unnamed_7[0u];
                                                    let _e10172 = bitcast<f32>(_e10171);
                                                    let _e10177 = unnamed_7[(0u + 1u)];
                                                    let _e10178 = bitcast<f32>(_e10177);
                                                    let _e10183 = unnamed_7[(0u + 2u)];
                                                    let _e10184 = bitcast<f32>(_e10183);
                                                    let _e10187 = boundary[0u];
                                                    let _e10188 = bitcast<f32>(_e10187);
                                                    let _e10193 = boundary[(0u + 1u)];
                                                    let _e10194 = bitcast<f32>(_e10193);
                                                    let _e10199 = boundary[(0u + 2u)];
                                                    let _e10200 = bitcast<f32>(_e10199);
                                                    let _e10203 = dot(vec3<f32>(_e10172, _e10178, _e10184), vec3<f32>(_e10188, _e10194, _e10200));
                                                    if (_e10203 > 0.99999976f) {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    } else {
                                                        if (_e10203 < -0.99999976f) {
                                                            let _e10238 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e10184) & 2147483648u)));
                                                            let _e10241 = (-1f / (_e10184 + _e10238));
                                                            let _e10249 = sin(1.5707964f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e10249 * -(_e10178));
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e10238 + ((_e10178 * _e10178) * _e10241)) * _e10249);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e10172 * _e10178) * _e10241) * _e10249);
                                                        } else {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e10203 + 1f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e10172, _e10178, _e10184), vec3<f32>(_e10188, _e10194, _e10200)).z;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e10172, _e10178, _e10184), vec3<f32>(_e10188, _e10194, _e10200)).y;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e10172, _e10178, _e10184), vec3<f32>(_e10188, _e10194, _e10200)).x;
                                                        }
                                                    }
                                                    let _e10264 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e10266 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e10268 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e10270 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e10280 = (1f / sqrt(((_e10264 * _e10264) + ((_e10266 * _e10266) + ((_e10268 * _e10268) + (_e10270 * _e10270))))));
                                                    _32_1[0u] = bitcast<u32>((_e10270 * _e10280));
                                                    _32_1[(0u + 1u)] = bitcast<u32>((_e10268 * _e10280));
                                                    _32_1[(0u + 2u)] = bitcast<u32>((_e10266 * _e10280));
                                                    _32_1[(0u + 3u)] = bitcast<u32>((_e10264 * _e10280));
                                                    let _e10305 = _32_1[0u];
                                                    let _e10306 = bitcast<f32>(_e10305);
                                                    let _e10309 = _32_1[(0u + 1u)];
                                                    let _e10310 = bitcast<f32>(_e10309);
                                                    let _e10313 = _32_1[(0u + 2u)];
                                                    let _e10314 = bitcast<f32>(_e10313);
                                                    let _e10317 = _32_1[(0u + 3u)];
                                                    let _e10318 = bitcast<f32>(_e10317);
                                                    storage_0_4_[_e9900] = bitcast<u32>((((_e10310 * _e9916) + ((_e10306 * _e9922) + (_e10318 * _e9904))) - (_e10314 * _e9910)));
                                                    storage_0_4_[_e9906] = bitcast<u32>(((_e10314 * _e9904) + ((_e10310 * _e9922) + ((_e10318 * _e9910) - (_e10306 * _e9916)))));
                                                    storage_0_4_[_e9912] = bitcast<u32>(((_e10314 * _e9922) + (((_e10306 * _e9910) + (_e10318 * _e9916)) - (_e10310 * _e9904))));
                                                    storage_0_4_[_e9918] = bitcast<u32>(((((_e10318 * _e9922) - (_e10306 * _e9904)) - (_e10310 * _e9910)) - (_e10314 * _e9916)));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            case 6u: {
                                let _e10360 = length(vec3<f32>(_e9709, _e9715, _e9721));
                                if (_e10360 > 0f) {
                                    if !((abs(_e10360) <= 1e30f)) {
                                        axis_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        axis_u002e_sroa_u002e_9_u002e_0_1 = 0f;
                                        axis_u002e_sroa_u002e_12_u002e_0_ = 0f;
                                    } else {
                                        let _e10374 = (1f / _e10360);
                                        axis_u002e_sroa_u002e_0_u002e_0_1 = (_e10374 * _e9709);
                                        axis_u002e_sroa_u002e_9_u002e_0_1 = (_e10374 * _e9715);
                                        axis_u002e_sroa_u002e_12_u002e_0_ = (_e10374 * _e9721);
                                    }
                                } else {
                                    axis_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    axis_u002e_sroa_u002e_9_u002e_0_1 = 0f;
                                    axis_u002e_sroa_u002e_12_u002e_0_ = 0f;
                                }
                                let _e10388 = axis_u002e_sroa_u002e_0_u002e_0_1;
                                let _e10390 = axis_u002e_sroa_u002e_9_u002e_0_1;
                                let _e10392 = axis_u002e_sroa_u002e_12_u002e_0_;
                                if (((_e10388 == 0f) & (_e10390 == 0f)) & (_e10392 == 0f)) {
                                } else {
                                    if !((abs(_e9727) <= 1e30f)) {
                                    } else {
                                        if ((_e9733 < 0f) | ((_e9727 < 0f) | !((abs(_e9733) <= 1e30f)))) {
                                        } else {
                                            let _e10417 = ((_e9702 * 36u) + base_1);
                                            let _e10419 = (_e10417 + 4u);
                                            let _e10422 = storage_0_4_[_e10419];
                                            let _e10423 = bitcast<f32>(_e10422);
                                            let _e10425 = (_e10417 + 5u);
                                            let _e10428 = storage_0_4_[_e10425];
                                            let _e10429 = bitcast<f32>(_e10428);
                                            let _e10431 = (_e10417 + 6u);
                                            let _e10434 = storage_0_4_[_e10431];
                                            let _e10435 = bitcast<f32>(_e10434);
                                            let _e10437 = (_e10417 + 7u);
                                            let _e10440 = storage_0_4_[_e10437];
                                            let _e10441 = bitcast<f32>(_e10440);
                                            let _e10444 = dot(vec3<f32>(_e10423, _e10429, _e10435), vec3<f32>(_e10388, _e10390, _e10392));
                                            let _e10445 = (_e10388 * _e10444);
                                            let _e10446 = (_e10390 * _e10444);
                                            let _e10447 = (_e10392 * _e10444);
                                            let _e10454 = ((_e10441 * _e10441) + ((_e10447 * _e10447) + ((_e10445 * _e10445) + (_e10446 * _e10446))));
                                            if (_e10454 > 0.000000000001f) {
                                                let _e10459 = (1f / sqrt(_e10454));
                                                tw_u002e_sroa_u002e_0_u002e_0_ = (_e10459 * _e10441);
                                                tz_u002e_sroa_u002e_0_u002e_0_1 = (_e10447 * _e10459);
                                                ty_u002e_sroa_u002e_0_u002e_0_1 = (_e10446 * _e10459);
                                                tx_u002e_sroa_u002e_0_u002e_0_1 = (_e10445 * _e10459);
                                            } else {
                                                tw_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                tz_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                ty_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                tx_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                            }
                                            let _e10477 = tw_u002e_sroa_u002e_0_u002e_0_;
                                            let _e10479 = tz_u002e_sroa_u002e_0_u002e_0_1;
                                            let _e10481 = ty_u002e_sroa_u002e_0_u002e_0_1;
                                            let _e10483 = tx_u002e_sroa_u002e_0_u002e_0_1;
                                            let _e10491 = ((_e10481 * _e10435) + (((_e10477 * _e10423) - (_e10483 * _e10441)) - (_e10479 * _e10429)));
                                            let _e10498 = (((_e10477 * _e10429) + ((_e10479 * _e10423) - (_e10481 * _e10441))) - (_e10483 * _e10435));
                                            let _e10505 = ((_e10477 * _e10435) + (((_e10441 * -(_e10479)) - (_e10481 * _e10423)) + (_e10483 * _e10429)));
                                            let _e10512 = ((_e10479 * _e10435) + ((_e10481 * _e10429) + ((_e10477 * _e10441) + (_e10483 * _e10423))));
                                            if ((atan2(length(vec3<f32>(_e10491, _e10498, _e10505)), select(_e10512, -(_e10512), (_e10512 < 0f))) * 2f) > _e9727) {
                                                let _e10524 = length(vec3<f32>(_e10491, _e10498, _e10505));
                                                if (_e10524 > 0f) {
                                                    if !((abs(_e10524) <= 1e30f)) {
                                                        direction_u002e_sroa_u002e_10_u002e_0_ = 0f;
                                                        direction_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                                        direction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    } else {
                                                        let _e10538 = (1f / _e10524);
                                                        direction_u002e_sroa_u002e_10_u002e_0_ = (_e10505 * _e10538);
                                                        direction_u002e_sroa_u002e_7_u002e_0_ = (_e10498 * _e10538);
                                                        direction_u002e_sroa_u002e_0_u002e_0_ = (_e10491 * _e10538);
                                                    }
                                                } else {
                                                    direction_u002e_sroa_u002e_10_u002e_0_ = 0f;
                                                    direction_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                                    direction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                }
                                                let _e10552 = direction_u002e_sroa_u002e_10_u002e_0_;
                                                let _e10554 = direction_u002e_sroa_u002e_7_u002e_0_;
                                                let _e10556 = direction_u002e_sroa_u002e_0_u002e_0_;
                                                if ((_e10552 == 0f) & ((_e10554 == 0f) & (_e10556 == 0f))) {
                                                } else {
                                                    let _e10566 = (_e9727 * 0.5f);
                                                    let _e10567 = sin(_e10566);
                                                    sw_u002e_sroa_u002e_0_u002e_0_ = cos(_e10566);
                                                    sz_u002e_sroa_u002e_0_u002e_0_1 = (_e10552 * _e10567);
                                                    sy_u002e_sroa_u002e_0_u002e_0_1 = (_e10554 * _e10567);
                                                    sx_u002e_sroa_u002e_0_u002e_0_1 = (_e10556 * _e10567);
                                                    let _e10577 = sw_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e10579 = sz_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e10581 = sy_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e10583 = sx_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e10590 = (clamp((atan2(_e10444, _e10441) * 2f), -(_e9733), _e9733) * 0.5f);
                                                    let _e10591 = sin(_e10590);
                                                    let _e10592 = cos(_e10590);
                                                    let _e10593 = (_e10388 * _e10591);
                                                    let _e10594 = (_e10390 * _e10591);
                                                    let _e10595 = (_e10392 * _e10591);
                                                    storage_0_4_[_e10419] = bitcast<u32>((((_e10581 * _e10595) + ((_e10577 * _e10593) + (_e10583 * _e10592))) - (_e10579 * _e10594)));
                                                    storage_0_4_[_e10425] = bitcast<u32>(((_e10579 * _e10593) + ((_e10581 * _e10592) + ((_e10577 * _e10594) - (_e10583 * _e10595)))));
                                                    storage_0_4_[_e10431] = bitcast<u32>(((_e10579 * _e10592) + (((_e10583 * _e10594) + (_e10577 * _e10595)) - (_e10581 * _e10593))));
                                                    storage_0_4_[_e10437] = bitcast<u32>(((((_e10577 * _e10592) - (_e10583 * _e10593)) - (_e10581 * _e10594)) - (_e10579 * _e10595)));
                                                }
                                            } else {
                                                sw_u002e_sroa_u002e_0_u002e_0_ = _e10512;
                                                sz_u002e_sroa_u002e_0_u002e_0_1 = _e10505;
                                                sy_u002e_sroa_u002e_0_u002e_0_1 = _e10498;
                                                sx_u002e_sroa_u002e_0_u002e_0_1 = _e10491;
                                                let _e10641 = sw_u002e_sroa_u002e_0_u002e_0_;
                                                let _e10643 = sz_u002e_sroa_u002e_0_u002e_0_1;
                                                let _e10645 = sy_u002e_sroa_u002e_0_u002e_0_1;
                                                let _e10647 = sx_u002e_sroa_u002e_0_u002e_0_1;
                                                let _e10654 = (clamp((atan2(_e10444, _e10441) * 2f), -(_e9733), _e9733) * 0.5f);
                                                let _e10655 = sin(_e10654);
                                                let _e10656 = cos(_e10654);
                                                let _e10657 = (_e10388 * _e10655);
                                                let _e10658 = (_e10390 * _e10655);
                                                let _e10659 = (_e10392 * _e10655);
                                                storage_0_4_[_e10419] = bitcast<u32>((((_e10645 * _e10659) + ((_e10641 * _e10657) + (_e10647 * _e10656))) - (_e10643 * _e10658)));
                                                storage_0_4_[_e10425] = bitcast<u32>(((_e10643 * _e10657) + ((_e10645 * _e10656) + ((_e10641 * _e10658) - (_e10647 * _e10659)))));
                                                storage_0_4_[_e10431] = bitcast<u32>(((_e10643 * _e10656) + (((_e10647 * _e10658) + (_e10641 * _e10659)) - (_e10645 * _e10657))));
                                                storage_0_4_[_e10437] = bitcast<u32>(((((_e10641 * _e10656) - (_e10647 * _e10657)) - (_e10645 * _e10658)) - (_e10643 * _e10659)));
                                            }
                                        }
                                    }
                                }
                            }
                            default: {
                            }
                        }
                    }
                }
            }
        }
        let _e10701 = (_e249 + 1u);
        if (_e10701 == effector_count) {
            break;
        } else {
            index_u002e_sroa_u002e_0_2 = _e10701;
            continue;
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var _184_: array<u32, 16>;
    var _192_: array<u32, 16>;
    var _23_: array<u32, 3>;
    var _25_: array<u32, 3>;
    var _32_: array<u32, 16>;
    var _42_: array<u32, 3>;
    var _43_: array<u32, 4>;
    var _54_: array<u32, 16>;
    var _91_: array<u32, 4>;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_xx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_xy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_xz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_yx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_yy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_yz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_zx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_zy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_zz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_1: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_2: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_3: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_4: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_5: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_6: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_7: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_cursor_u002e_sroa_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_ret: array<u32, 1>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_step_u002e_sroa_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired: array<u32, 3>;
    var attach_u002e_sroa_u002e_0_: u32;
    var index_u002e_sroa_u002e_0_: u32;
    var index_u002e_sroa_u002e_0_u002e_089_: u32;
    var inverse_bind: array<u32, 16>;
    var joint_u002e_sroa_u002e_0_: u32;
    var joint_u002e_sroa_u002e_0_1: u32;
    var joint_u002e_sroa_u002e_0_2: u32;
    var joint_u002e_sroa_u002e_0_u002e_010_: u32;
    var local: array<u32, 16>;
    var local_r: array<u32, 4>;
    var model: array<u32, 16>;
    var model1_: array<u32, 16>;
    var object: array<u32, 16>;
    var out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_total_u002e_sroa_u002e_0_u002e_2_: f32;
    var out_u002e_total_u002e_sroa_u002e_4_u002e_2_: f32;
    var out_u002e_total_u002e_sroa_u002e_6_u002e_2_: f32;
    var out_u002e_weight_sum_u002e_sroa_u002e_0_u002e_2_: f32;
    var physical_r: array<u32, 4>;
    var prw_u002e_sroa_u002e_0_u002e_0_: f32;
    var prw_u002e_sroa_u002e_0_u002e_1_: f32;
    var prx_u002e_sroa_u002e_0_u002e_0_: f32;
    var prx_u002e_sroa_u002e_0_u002e_1_: f32;
    var pry_u002e_sroa_u002e_0_u002e_0_: f32;
    var pry_u002e_sroa_u002e_0_u002e_1_: f32;
    var prz_u002e_sroa_u002e_0_u002e_0_: f32;
    var prz_u002e_sroa_u002e_0_u002e_1_: f32;
    var psx_u002e_sroa_u002e_0_u002e_0_: f32;
    var psy_u002e_sroa_u002e_0_u002e_0_: f32;
    var psz_u002e_sroa_u002e_0_u002e_0_: f32;
    var ptx_u002e_sroa_u002e_0_u002e_0_: f32;
    var pty_u002e_sroa_u002e_0_u002e_0_: f32;
    var ptz_u002e_sroa_u002e_0_u002e_0_: f32;
    var rotated: array<u32, 3>;
    var rw_u002e_sroa_u002e_0_u002e_0_: f32;
    var rx_u002e_sroa_u002e_0_u002e_0_: f32;
    var ry_u002e_sroa_u002e_0_u002e_0_: f32;
    var rz_u002e_sroa_u002e_0_u002e_0_: f32;
    var scaled: array<u32, 3>;
    var shift: array<u32, 3>;
    var skin: array<u32, 16>;
    var slot_index_u002e_sroa_u002e_0_: u32;
    var sx_u002e_sroa_u002e_0_u002e_0_: f32;
    var sy_u002e_sroa_u002e_0_u002e_0_: f32;
    var sz_u002e_sroa_u002e_0_u002e_0_: f32;
    var total_u002e_sroa_u002e_0_u002e_088_: f32;
    var total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var total_u002e_sroa_u002e_0_u002e_2_: f32;
    var total_u002e_sroa_u002e_4_u002e_087_: f32;
    var total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa: f32;
    var total_u002e_sroa_u002e_4_u002e_2_: f32;
    var total_u002e_sroa_u002e_6_u002e_086_: f32;
    var total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa: f32;
    var total_u002e_sroa_u002e_6_u002e_2_: f32;
    var triple: array<u32, 3>;
    var tx_u002e_sroa_u002e_0_u002e_0_: f32;
    var ty_u002e_sroa_u002e_0_u002e_0_: f32;
    var tz_u002e_sroa_u002e_0_u002e_0_: f32;
    var unnamed: array<u32, 16>;
    var unnamed_1: array<u32, 4>;
    var unnamed_2: array<u32, 16>;
    var w_u002e_sroa_u002e_0_u002e_0_: f32;
    var weight_sum_u002e_sroa_u002e_0_u002e_090_: f32;
    var weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var weight_sum_u002e_sroa_u002e_0_u002e_2_: f32;
    var x_u002e_sroa_u002e_0_u002e_0_: f32;
    var y_u002e_sroa_u002e_0_u002e_0_: f32;
    var z_u002e_sroa_u002e_0_u002e_0_: f32;

    if (global_invocation_id.x < (arrayLength((&storage_0_0_)) >> 5u)) {
    } else {
        return;
    }
    let _e33 = (global_invocation_id.x << 5u);
    let _e38 = storage_0_0_[(_e33 | 16u)];
    let _e43 = storage_0_0_[(_e33 | 17u)];
    let _e48 = storage_0_0_[(_e33 | 18u)];
    let _e53 = storage_0_0_[(_e33 | 19u)];
    let _e58 = storage_0_0_[(_e33 | 20u)];
    let _e63 = storage_0_0_[(_e33 | 21u)];
    let _e65 = (_e63 == 0u);
    if _e65 {
    } else {
        joint_u002e_sroa_u002e_0_u002e_010_ = 0u;
        loop {
            let _e69 = joint_u002e_sroa_u002e_0_u002e_010_;
            let _e72 = ((_e69 * 36u) + _e48);
            let _e75 = ((_e69 * 12u) + _e38);
            let _e78 = storage_0_1_[_e75];
            storage_0_4_[_e72] = _e78;
            let _e87 = storage_0_1_[(_e75 + 1u)];
            storage_0_4_[(_e72 + 1u)] = _e87;
            let _e96 = storage_0_1_[(_e75 + 2u)];
            storage_0_4_[(_e72 + 2u)] = _e96;
            let _e105 = storage_0_1_[(_e75 + 3u)];
            storage_0_4_[(_e72 + 3u)] = _e105;
            let _e114 = storage_0_1_[(_e75 + 4u)];
            storage_0_4_[(_e72 + 4u)] = _e114;
            let _e123 = storage_0_1_[(_e75 + 5u)];
            storage_0_4_[(_e72 + 5u)] = _e123;
            let _e132 = storage_0_1_[(_e75 + 6u)];
            storage_0_4_[(_e72 + 6u)] = _e132;
            let _e141 = storage_0_1_[(_e75 + 7u)];
            storage_0_4_[(_e72 + 7u)] = _e141;
            let _e150 = storage_0_1_[(_e75 + 8u)];
            storage_0_4_[(_e72 + 8u)] = _e150;
            let _e159 = storage_0_1_[(_e75 + 9u)];
            storage_0_4_[(_e72 + 9u)] = _e159;
            let _e168 = storage_0_1_[(_e75 + 10u)];
            storage_0_4_[(_e72 + 10u)] = _e168;
            let _e177 = storage_0_1_[(_e75 + 11u)];
            storage_0_4_[(_e72 + 11u)] = _e177;
            let _e181 = (_e69 + 1u);
            if (_e181 == _e63) {
                break;
            } else {
                joint_u002e_sroa_u002e_0_u002e_010_ = _e181;
                continue;
            }
        }
    }
    let _e188 = storage_0_0_[(_e33 | 24u)];
    if (_e188 == 0u) {
    } else {
        let _e195 = storage_0_0_[(_e33 | 23u)];
        let _e200 = storage_0_0_[(_e33 | 25u)];
        let _e201 = bitcast<f32>(_e200);
        if ((_e195 >= _e63) | (_e201 <= 0f)) {
        } else {
            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e48, _e43, _e63);
            if (_e58 == 0u) {
                total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = 0f;
                total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa = 0f;
                total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
            } else {
                let _e222 = ((_e63 * 36u) + _e48);
                weight_sum_u002e_sroa_u002e_0_u002e_090_ = 0f;
                index_u002e_sroa_u002e_0_u002e_089_ = 0u;
                total_u002e_sroa_u002e_0_u002e_088_ = 0f;
                total_u002e_sroa_u002e_4_u002e_087_ = 0f;
                total_u002e_sroa_u002e_6_u002e_086_ = 0f;
                loop {
                    let _e242 = weight_sum_u002e_sroa_u002e_0_u002e_090_;
                    let _e244 = index_u002e_sroa_u002e_0_u002e_089_;
                    let _e246 = total_u002e_sroa_u002e_0_u002e_088_;
                    let _e248 = total_u002e_sroa_u002e_4_u002e_087_;
                    let _e250 = total_u002e_sroa_u002e_6_u002e_086_;
                    let _e253 = ((_e244 << 4u) + _e53);
                    let _e256 = storage_0_3_[_e253];
                    if (_e256 == 0u) {
                        let _e263 = storage_0_3_[(_e253 + 12u)];
                        let _e264 = bitcast<f32>(_e263);
                        if !((_e264 <= 0f)) {
                            let _e272 = storage_0_3_[(_e253 + 1u)];
                            let _e277 = storage_0_3_[(_e253 + 2u)];
                            let _e282 = storage_0_3_[(_e253 + 3u)];
                            triple[0u] = _e272;
                            triple[(0u + 1u)] = _e277;
                            triple[(0u + 2u)] = _e282;
                            let _e290 = (_e253 + 4u);
                            let _e293 = storage_0_3_[_e290];
                            let _e295 = (_e253 + 5u);
                            let _e298 = storage_0_3_[_e295];
                            let _e300 = (_e253 + 6u);
                            let _e303 = storage_0_3_[_e300];
                            _23_[0u] = _e293;
                            _23_[(0u + 1u)] = _e298;
                            _23_[(0u + 2u)] = _e303;
                            let _e314 = storage_0_3_[(_e253 + 8u)];
                            let _e319 = storage_0_3_[(_e253 + 9u)];
                            let _e324 = storage_0_3_[(_e253 + 10u)];
                            _25_[0u] = _e314;
                            _25_[(0u + 1u)] = _e319;
                            _25_[(0u + 2u)] = _e324;
                            let _e347 = triple[0u];
                            let _e352 = triple[(0u + 1u)];
                            let _e357 = triple[(0u + 2u)];
                            if (((_e347 >= _e63) | (_e352 >= _e63)) | (_e357 >= _e63)) {
                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                            } else {
                                let _e367 = _23_[0u];
                                let _e368 = bitcast<f32>(_e367);
                                if !((abs(_e368) <= 1e30f)) {
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                } else {
                                    let _e379 = _23_[(0u + 1u)];
                                    let _e380 = bitcast<f32>(_e379);
                                    if !((abs(_e380) <= 1e30f)) {
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                    } else {
                                        let _e391 = _23_[(0u + 2u)];
                                        let _e392 = bitcast<f32>(_e391);
                                        if ((_e264 <= 0f) | !((abs(_e392) <= 1e30f))) {
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                        } else {
                                            let _e407 = storage_0_2_[((_e357 * 20u) + _e43)];
                                            if (_e407 < _e63) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_ = 0u;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_ = 0u;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_cursor_u002e_sroa_u002e_0_ = _e407;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_step_u002e_sroa_u002e_0_ = 0u;
                                                loop {
                                                    let _e417 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_;
                                                    let _e419 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_;
                                                    let _e421 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_cursor_u002e_sroa_u002e_0_;
                                                    let _e423 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_step_u002e_sroa_u002e_0_;
                                                    let _e425 = (_e421 == _e347);
                                                    if (_e421 == _e352) {
                                                        if _e425 {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e419;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                        }
                                                    } else {
                                                        if _e425 {
                                                            if (_e417 == 1u) {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e419;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 0u;
                                                            }
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e419;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = _e417;
                                                        }
                                                    }
                                                    let _e445 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e445;
                                                    let _e448 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_;
                                                    let _e454 = storage_0_2_[((_e421 * 20u) + _e43)];
                                                    let _e456 = (_e423 + 1u);
                                                    if ((_e456 < _e63) & (_e454 < _e63)) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_ = _e448;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_ = _e445;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_cursor_u002e_sroa_u002e_0_ = _e454;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_step_u002e_sroa_u002e_0_ = _e456;
                                                        continue;
                                                    } else {
                                                        break;
                                                    }
                                                }
                                                let _e473 = out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                                if (_e473 == 0u) {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                } else {
                                                    let _e480 = ((_e347 * 36u) + _e48);
                                                    let _e485 = storage_0_4_[(_e480 + 12u)];
                                                    let _e486 = bitcast<f32>(_e485);
                                                    let _e491 = storage_0_4_[(_e480 + 13u)];
                                                    let _e492 = bitcast<f32>(_e491);
                                                    let _e497 = storage_0_4_[(_e480 + 14u)];
                                                    let _e498 = bitcast<f32>(_e497);
                                                    let _e501 = ((_e352 * 36u) + _e48);
                                                    let _e503 = (_e501 + 12u);
                                                    let _e506 = storage_0_4_[_e503];
                                                    let _e509 = (_e501 + 13u);
                                                    let _e512 = storage_0_4_[_e509];
                                                    let _e515 = (_e501 + 14u);
                                                    let _e518 = storage_0_4_[_e515];
                                                    let _e520 = (bitcast<f32>(_e506) - _e486);
                                                    let _e521 = (bitcast<f32>(_e512) - _e492);
                                                    let _e522 = (bitcast<f32>(_e518) - _e498);
                                                    let _e525 = ((_e357 * 36u) + _e48);
                                                    let _e530 = storage_0_4_[(_e525 + 12u)];
                                                    let _e536 = storage_0_4_[(_e525 + 13u)];
                                                    let _e542 = storage_0_4_[(_e525 + 14u)];
                                                    let _e546 = storage_0_4_[_e503];
                                                    let _e550 = storage_0_4_[_e509];
                                                    let _e554 = storage_0_4_[_e515];
                                                    let _e556 = (bitcast<f32>(_e530) - bitcast<f32>(_e546));
                                                    let _e557 = (bitcast<f32>(_e536) - bitcast<f32>(_e550));
                                                    let _e558 = (bitcast<f32>(_e542) - bitcast<f32>(_e554));
                                                    let _e560 = length(vec3<f32>(_e520, _e521, _e522));
                                                    let _e562 = length(vec3<f32>(_e556, _e557, _e558));
                                                    if ((_e560 <= 0.000001f) | (_e562 <= 0.000001f)) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                    } else {
                                                        let _e570 = (_e368 - _e486);
                                                        let _e571 = (_e380 - _e492);
                                                        let _e572 = (_e392 - _e498);
                                                        let _e574 = length(vec3<f32>(_e570, _e571, _e572));
                                                        if !((_e574 <= 0.000001f)) {
                                                            let _e579 = (1f / _e574);
                                                            let _e580 = (_e570 * _e579);
                                                            let _e581 = (_e571 * _e579);
                                                            let _e582 = (_e572 * _e579);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[0u] = bitcast<u32>(_e520);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[(0u + 1u)] = bitcast<u32>(_e521);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[(0u + 2u)] = bitcast<u32>(_e522);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[0u] = bitcast<u32>(_e556);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[(0u + 1u)] = bitcast<u32>(_e557);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[(0u + 2u)] = bitcast<u32>(_e558);
                                                            let _e611 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[0u];
                                                            let _e612 = bitcast<f32>(_e611);
                                                            let _e617 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[(0u + 1u)];
                                                            let _e618 = bitcast<f32>(_e617);
                                                            let _e623 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[(0u + 2u)];
                                                            let _e624 = bitcast<f32>(_e623);
                                                            let _e627 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[0u];
                                                            let _e628 = bitcast<f32>(_e627);
                                                            let _e633 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[(0u + 1u)];
                                                            let _e634 = bitcast<f32>(_e633);
                                                            let _e639 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[(0u + 2u)];
                                                            let _e640 = bitcast<f32>(_e639);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[0u] = bitcast<u32>(cross(vec3<f32>(_e612, _e618, _e624), vec3<f32>(_e628, _e634, _e640)).x);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e612, _e618, _e624), vec3<f32>(_e628, _e634, _e640)).y);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e612, _e618, _e624), vec3<f32>(_e628, _e634, _e640)).z);
                                                            let _e666 = (_e560 * _e562);
                                                            let _e669 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[0u];
                                                            let _e676 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[(0u + 1u)];
                                                            let _e683 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[(0u + 2u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[0u] = bitcast<u32>((bitcast<f32>(_e669) / _e666));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[(0u + 1u)] = bitcast<u32>((bitcast<f32>(_e676) / _e666));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[(0u + 2u)] = bitcast<u32>((bitcast<f32>(_e683) / _e666));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[0u] = bitcast<u32>(_e580);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[(0u + 1u)] = bitcast<u32>(_e581);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[(0u + 2u)] = bitcast<u32>(_e582);
                                                            let _e714 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[0u];
                                                            let _e715 = bitcast<f32>(_e714);
                                                            let _e720 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[(0u + 1u)];
                                                            let _e721 = bitcast<f32>(_e720);
                                                            let _e726 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[(0u + 2u)];
                                                            let _e727 = bitcast<f32>(_e726);
                                                            let _e730 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[0u];
                                                            let _e731 = bitcast<f32>(_e730);
                                                            let _e736 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[(0u + 1u)];
                                                            let _e737 = bitcast<f32>(_e736);
                                                            let _e742 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[(0u + 2u)];
                                                            let _e743 = bitcast<f32>(_e742);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>(cross(vec3<f32>(_e715, _e721, _e727), vec3<f32>(_e731, _e737, _e743)).x);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e715, _e721, _e727), vec3<f32>(_e731, _e737, _e743)).y);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e715, _e721, _e727), vec3<f32>(_e731, _e737, _e743)).z);
                                                            if (0u == 0u) {
                                                            } else {
                                                                let _e774 = _25_[0u];
                                                                let _e775 = bitcast<f32>(_e774);
                                                                let _e780 = _25_[(0u + 1u)];
                                                                let _e781 = bitcast<f32>(_e780);
                                                                let _e786 = _25_[(0u + 2u)];
                                                                let _e787 = bitcast<f32>(_e786);
                                                                let _e790 = dot(vec3<f32>(_e775, _e781, _e787), vec3<f32>(_e580, _e581, _e582));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>((_e775 - (_e580 * _e790)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[(0u + 1u)] = bitcast<u32>((_e781 - (_e581 * _e790)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[(0u + 2u)] = bitcast<u32>((_e787 - (_e582 * _e790)));
                                                            }
                                                            let _e810 = (_e520 / _e560);
                                                            let _e811 = (_e521 / _e560);
                                                            let _e812 = (_e522 / _e560);
                                                            let _e815 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u];
                                                            let _e816 = bitcast<f32>(_e815);
                                                            let _e818 = (0u + 1u);
                                                            let _e821 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e818];
                                                            let _e822 = bitcast<f32>(_e821);
                                                            let _e824 = (0u + 2u);
                                                            let _e827 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e824];
                                                            let _e828 = bitcast<f32>(_e827);
                                                            if !((dot(vec3<f32>(_e816, _e822, _e828), vec3<f32>(_e816, _e822, _e828)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e837 = dot(vec3<f32>(_e810, _e811, _e812), vec3<f32>(_e580, _e581, _e582));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>((_e810 - (_e580 * _e837)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e818] = bitcast<u32>((_e811 - (_e581 * _e837)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e824] = bitcast<u32>((_e812 - (_e582 * _e837)));
                                                            }
                                                            let _e853 = (_e556 / _e562);
                                                            let _e854 = (_e557 / _e562);
                                                            let _e855 = (_e558 / _e562);
                                                            let _e858 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u];
                                                            let _e859 = bitcast<f32>(_e858);
                                                            let _e862 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e818];
                                                            let _e863 = bitcast<f32>(_e862);
                                                            let _e866 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e824];
                                                            let _e867 = bitcast<f32>(_e866);
                                                            if !((dot(vec3<f32>(_e859, _e863, _e867), vec3<f32>(_e859, _e863, _e867)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e876 = dot(vec3<f32>(_e853, _e854, _e855), vec3<f32>(_e580, _e581, _e582));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>((_e853 - (_e580 * _e876)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e818] = bitcast<u32>((_e854 - (_e581 * _e876)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e824] = bitcast<u32>((_e855 - (_e582 * _e876)));
                                                            }
                                                            let _e894 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u];
                                                            let _e895 = bitcast<f32>(_e894);
                                                            let _e898 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e818];
                                                            let _e899 = bitcast<f32>(_e898);
                                                            let _e902 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e824];
                                                            let _e903 = bitcast<f32>(_e902);
                                                            if !((dot(vec3<f32>(_e895, _e899, _e903), vec3<f32>(_e895, _e899, _e903)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e918 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e582) & 2147483648u)));
                                                                let _e921 = (-1f / (_e582 + _e918));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>(((_e580 * _e581) * _e921));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e818] = bitcast<u32>((_e918 + ((_e581 * _e581) * _e921)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e824] = bitcast<u32>(-(_e581));
                                                            }
                                                            let _e939 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u];
                                                            let _e940 = bitcast<f32>(_e939);
                                                            let _e943 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e818];
                                                            let _e944 = bitcast<f32>(_e943);
                                                            let _e947 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e824];
                                                            let _e948 = bitcast<f32>(_e947);
                                                            let _e952 = (1f / length(vec3<f32>(_e940, _e944, _e948)));
                                                            let _e956 = (_e560 - _e562);
                                                            let _e962 = (select(_e956, -(_e956), (_e956 < 0f)) + 0.000001f);
                                                            let _e965 = ((_e560 + _e562) + -0.000001f);
                                                            let _e968 = clamp(_e574, _e962, select(_e962, _e965, (_e965 > _e962)));
                                                            let _e980 = clamp(((((_e560 * _e560) + (_e968 * _e968)) - (_e562 * _e562)) / ((_e560 * 2f) * _e968)), -1f, 1f);
                                                            let _e981 = _RNvNtCs_12ornis_gpu_ik6solver16ik_triangle_area(_e560, _e562, _e968);
                                                            let _e985 = ((_e981 * 2f) / (_e560 * _e968));
                                                            let _e992 = ((_e580 * _e980) + ((_e940 * _e952) * _e985));
                                                            let _e993 = ((_e581 * _e980) + ((_e944 * _e952) * _e985));
                                                            let _e994 = ((_e582 * _e980) + ((_e948 * _e952) * _e985));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[0u] = bitcast<u32>(_e992);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[(0u + 1u)] = bitcast<u32>(_e993);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[(0u + 2u)] = bitcast<u32>(_e994);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[0u] = bitcast<u32>(((_e580 * _e968) - (_e560 * _e992)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[(0u + 1u)] = bitcast<u32>(((_e581 * _e968) - (_e560 * _e993)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[(0u + 2u)] = bitcast<u32>(((_e582 * _e968) - (_e560 * _e994)));
                                                            let _e1032 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[0u];
                                                            let _e1033 = bitcast<f32>(_e1032);
                                                            let _e1038 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[(0u + 1u)];
                                                            let _e1039 = bitcast<f32>(_e1038);
                                                            let _e1044 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[(0u + 2u)];
                                                            let _e1045 = bitcast<f32>(_e1044);
                                                            let _e1047 = length(vec3<f32>(_e1033, _e1039, _e1045));
                                                            if (_e1047 > 0f) {
                                                                if !((abs(_e1047) <= 1e30f)) {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u] = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)] = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)] = 0u;
                                                                } else {
                                                                    let _e1066 = (1f / _e1047);
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u] = bitcast<u32>((_e1033 * _e1066));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)] = bitcast<u32>((_e1039 * _e1066));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)] = bitcast<u32>((_e1045 * _e1066));
                                                                }
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u] = 0u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)] = 0u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)] = 0u;
                                                            }
                                                            let _e1096 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u];
                                                            let _e1104 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)];
                                                            let _e1114 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)];
                                                            if select(false, (bitcast<f32>(_e1114) == 0f), select(false, (bitcast<f32>(_e1104) == 0f), (bitcast<f32>(_e1096) == 0f))) {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 0u;
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[0u] = bitcast<u32>(_e810);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[(0u + 1u)] = bitcast<u32>(_e811);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[(0u + 2u)] = bitcast<u32>(_e812);
                                                                let _e1137 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[0u];
                                                                let _e1138 = bitcast<f32>(_e1137);
                                                                let _e1143 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[(0u + 1u)];
                                                                let _e1144 = bitcast<f32>(_e1143);
                                                                let _e1149 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[(0u + 2u)];
                                                                let _e1150 = bitcast<f32>(_e1149);
                                                                let _e1153 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[0u];
                                                                let _e1154 = bitcast<f32>(_e1153);
                                                                let _e1159 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[(0u + 1u)];
                                                                let _e1160 = bitcast<f32>(_e1159);
                                                                let _e1165 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[(0u + 2u)];
                                                                let _e1166 = bitcast<f32>(_e1165);
                                                                let _e1169 = dot(vec3<f32>(_e1138, _e1144, _e1150), vec3<f32>(_e1154, _e1160, _e1166));
                                                                if (_e1169 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e1169 < -0.99999976f) {
                                                                        let _e1204 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1150) & 2147483648u)));
                                                                        let _e1207 = (-1f / (_e1150 + _e1204));
                                                                        let _e1215 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e1215 * -(_e1144));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e1204 + ((_e1144 * _e1144) * _e1207)) * _e1215);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e1138 * _e1144) * _e1207) * _e1215);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e1169 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1138, _e1144, _e1150), vec3<f32>(_e1154, _e1160, _e1166)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1138, _e1144, _e1150), vec3<f32>(_e1154, _e1160, _e1166)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1138, _e1144, _e1150), vec3<f32>(_e1154, _e1160, _e1166)).x;
                                                                    }
                                                                }
                                                                let _e1230 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1232 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1234 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1236 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1246 = (1f / sqrt(((_e1230 * _e1230) + ((_e1232 * _e1232) + ((_e1234 * _e1234) + (_e1236 * _e1236))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[0u] = bitcast<u32>((_e1236 * _e1246));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 1u)] = bitcast<u32>((_e1234 * _e1246));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 2u)] = bitcast<u32>((_e1232 * _e1246));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 3u)] = bitcast<u32>((_e1230 * _e1246));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[0u] = bitcast<u32>(_e853);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[(0u + 1u)] = bitcast<u32>(_e854);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[(0u + 2u)] = bitcast<u32>(_e855);
                                                                let _e1286 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 3u)];
                                                                let _e1287 = bitcast<f32>(_e1286);
                                                                let _e1290 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[0u];
                                                                let _e1291 = bitcast<f32>(_e1290);
                                                                let _e1296 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 1u)];
                                                                let _e1297 = bitcast<f32>(_e1296);
                                                                let _e1302 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 2u)];
                                                                let _e1303 = bitcast<f32>(_e1302);
                                                                let _e1308 = ((_e1287 * _e1287) - dot(vec3<f32>(_e1291, _e1297, _e1303), vec3<f32>(_e1291, _e1297, _e1303)));
                                                                let _e1311 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[0u];
                                                                let _e1312 = bitcast<f32>(_e1311);
                                                                let _e1317 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[(0u + 1u)];
                                                                let _e1318 = bitcast<f32>(_e1317);
                                                                let _e1323 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[(0u + 2u)];
                                                                let _e1324 = bitcast<f32>(_e1323);
                                                                let _e1332 = (dot(vec3<f32>(_e1312, _e1318, _e1324), vec3<f32>(_e1291, _e1297, _e1303)) * 2f);
                                                                let _e1352 = (_e1287 * 2f);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[0u] = bitcast<u32>(((_e1352 * cross(vec3<f32>(_e1291, _e1297, _e1303), vec3<f32>(_e1312, _e1318, _e1324)).x) + ((_e1308 * _e1312) + (_e1291 * _e1332))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[(0u + 1u)] = bitcast<u32>((((_e1308 * _e1318) + (_e1297 * _e1332)) + (_e1352 * cross(vec3<f32>(_e1291, _e1297, _e1303), vec3<f32>(_e1312, _e1318, _e1324)).y)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[(0u + 2u)] = bitcast<u32>((((_e1308 * _e1324) + (_e1303 * _e1332)) + (_e1352 * cross(vec3<f32>(_e1291, _e1297, _e1303), vec3<f32>(_e1312, _e1318, _e1324)).z)));
                                                                let _e1374 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[0u];
                                                                let _e1375 = bitcast<f32>(_e1374);
                                                                let _e1380 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[(0u + 1u)];
                                                                let _e1381 = bitcast<f32>(_e1380);
                                                                let _e1386 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[(0u + 2u)];
                                                                let _e1387 = bitcast<f32>(_e1386);
                                                                let _e1390 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u];
                                                                let _e1391 = bitcast<f32>(_e1390);
                                                                let _e1396 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)];
                                                                let _e1397 = bitcast<f32>(_e1396);
                                                                let _e1402 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)];
                                                                let _e1403 = bitcast<f32>(_e1402);
                                                                let _e1406 = dot(vec3<f32>(_e1375, _e1381, _e1387), vec3<f32>(_e1391, _e1397, _e1403));
                                                                if (_e1406 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e1406 < -0.99999976f) {
                                                                        let _e1441 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1387) & 2147483648u)));
                                                                        let _e1444 = (-1f / (_e1387 + _e1441));
                                                                        let _e1452 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e1452 * -(_e1381));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e1441 + ((_e1381 * _e1381) * _e1444)) * _e1452);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e1375 * _e1381) * _e1444) * _e1452);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e1406 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1375, _e1381, _e1387), vec3<f32>(_e1391, _e1397, _e1403)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1375, _e1381, _e1387), vec3<f32>(_e1391, _e1397, _e1403)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1375, _e1381, _e1387), vec3<f32>(_e1391, _e1397, _e1403)).x;
                                                                    }
                                                                }
                                                                let _e1467 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1469 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1471 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1473 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1483 = (1f / sqrt(((_e1467 * _e1467) + ((_e1469 * _e1469) + ((_e1471 * _e1471) + (_e1473 * _e1473))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[0u] = bitcast<u32>((_e1473 * _e1483));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 1u)] = bitcast<u32>((_e1471 * _e1483));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 2u)] = bitcast<u32>((_e1469 * _e1483));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 3u)] = bitcast<u32>((_e1467 * _e1483));
                                                                let _e1510 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[0u];
                                                                storage_0_4_[(_e222 + 8u)] = _e1510;
                                                                let _e1519 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 1u)];
                                                                storage_0_4_[(_e222 + 9u)] = _e1519;
                                                                let _e1528 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 2u)];
                                                                storage_0_4_[(_e222 + 10u)] = _e1528;
                                                                let _e1537 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 3u)];
                                                                storage_0_4_[(_e222 + 11u)] = _e1537;
                                                                let _e1544 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[0u];
                                                                storage_0_4_[(_e222 + 12u)] = _e1544;
                                                                let _e1553 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 1u)];
                                                                storage_0_4_[(_e222 + 13u)] = _e1553;
                                                                let _e1562 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 2u)];
                                                                storage_0_4_[(_e222 + 14u)] = _e1562;
                                                                let _e1571 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 3u)];
                                                                storage_0_4_[(_e222 + 15u)] = _e1571;
                                                                let _e1579 = storage_0_2_[((_e347 * 20u) + _e43)];
                                                                if (_e1579 < _e347) {
                                                                    let _e1583 = ((_e1579 * 36u) + _e48);
                                                                    let _e1588 = storage_0_4_[(_e1583 + 16u)];
                                                                    let _e1593 = storage_0_4_[(_e1583 + 17u)];
                                                                    let _e1598 = storage_0_4_[(_e1583 + 18u)];
                                                                    let _e1603 = storage_0_4_[(_e1583 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_4 = _e1603;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_5 = _e1598;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_6 = _e1593;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_7 = _e1588;
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_4 = 1065353216u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_5 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_6 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_7 = 0u;
                                                                }
                                                                let _e1617 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_4;
                                                                let _e1619 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_5;
                                                                let _e1621 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_6;
                                                                let _e1623 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_7;
                                                                storage_0_4_[_e222] = _e1623;
                                                                storage_0_4_[(_e222 + 1u)] = _e1621;
                                                                storage_0_4_[(_e222 + 2u)] = _e1619;
                                                                storage_0_4_[(_e222 + 3u)] = _e1617;
                                                                let _e1645 = storage_0_2_[((_e352 * 20u) + _e43)];
                                                                if (_e1645 < _e352) {
                                                                    let _e1649 = ((_e1645 * 36u) + _e48);
                                                                    let _e1654 = storage_0_4_[(_e1649 + 16u)];
                                                                    let _e1659 = storage_0_4_[(_e1649 + 17u)];
                                                                    let _e1664 = storage_0_4_[(_e1649 + 18u)];
                                                                    let _e1669 = storage_0_4_[(_e1649 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_ = _e1669;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_1 = _e1664;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_2 = _e1659;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_3 = _e1654;
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_ = 1065353216u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_1 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_2 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_3 = 0u;
                                                                }
                                                                let _e1683 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_;
                                                                let _e1685 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_1;
                                                                let _e1687 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_2;
                                                                let _e1689 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_3;
                                                                storage_0_4_[(_e222 + 4u)] = _e1689;
                                                                storage_0_4_[(_e222 + 5u)] = _e1687;
                                                                storage_0_4_[(_e222 + 6u)] = _e1685;
                                                                storage_0_4_[(_e222 + 7u)] = _e1683;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                            }
                                                            let _e1707 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e1707;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                        }
                                                    }
                                                }
                                            } else {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                            }
                                        }
                                    }
                                }
                            }
                            let _e1714 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_ret[0u] = _e1714;
                            let _e1719 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_ret[0u];
                            if (_e1719 == 0u) {
                                total_u002e_sroa_u002e_6_u002e_2_ = _e250;
                                total_u002e_sroa_u002e_4_u002e_2_ = _e248;
                                total_u002e_sroa_u002e_0_u002e_2_ = _e246;
                                weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e242;
                            } else {
                                let _e1728 = ((_e277 * 36u) + _e48);
                                let _e1730 = (_e1728 + 12u);
                                let _e1733 = storage_0_4_[_e1730];
                                let _e1736 = (_e1728 + 13u);
                                let _e1739 = storage_0_4_[_e1736];
                                let _e1742 = (_e1728 + 14u);
                                let _e1745 = storage_0_4_[_e1742];
                                let _e1749 = ((_e272 * 36u) + _e48);
                                let _e1751 = (_e1749 + 12u);
                                let _e1754 = storage_0_4_[_e1751];
                                let _e1757 = (_e1749 + 13u);
                                let _e1760 = storage_0_4_[_e1757];
                                let _e1763 = (_e1749 + 14u);
                                let _e1766 = storage_0_4_[_e1763];
                                let _e1775 = ((_e282 * 36u) + _e48);
                                let _e1780 = storage_0_4_[(_e1775 + 12u)];
                                let _e1786 = storage_0_4_[(_e1775 + 13u)];
                                let _e1792 = storage_0_4_[(_e1775 + 14u)];
                                let _e1796 = storage_0_4_[_e1730];
                                let _e1800 = storage_0_4_[_e1736];
                                let _e1804 = storage_0_4_[_e1742];
                                let _e1811 = (length(vec3<f32>((bitcast<f32>(_e1733) - bitcast<f32>(_e1754)), (bitcast<f32>(_e1739) - bitcast<f32>(_e1760)), (bitcast<f32>(_e1745) - bitcast<f32>(_e1766)))) + length(vec3<f32>((bitcast<f32>(_e1780) - bitcast<f32>(_e1796)), (bitcast<f32>(_e1786) - bitcast<f32>(_e1800)), (bitcast<f32>(_e1792) - bitcast<f32>(_e1804)))));
                                let _e1814 = storage_0_3_[_e290];
                                let _e1818 = storage_0_3_[_e295];
                                let _e1822 = storage_0_3_[_e300];
                                let _e1826 = storage_0_4_[_e1751];
                                let _e1830 = storage_0_4_[_e1757];
                                let _e1834 = storage_0_4_[_e1763];
                                let _e1836 = (bitcast<f32>(_e1814) - bitcast<f32>(_e1826));
                                let _e1837 = (bitcast<f32>(_e1818) - bitcast<f32>(_e1830));
                                let _e1838 = (bitcast<f32>(_e1822) - bitcast<f32>(_e1834));
                                let _e1840 = length(vec3<f32>(_e1836, _e1837, _e1838));
                                if ((_e1811 <= 0f) | (_e1840 <= 0f)) {
                                    total_u002e_sroa_u002e_6_u002e_2_ = _e250;
                                    total_u002e_sroa_u002e_4_u002e_2_ = _e248;
                                    total_u002e_sroa_u002e_0_u002e_2_ = _e246;
                                    weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e242;
                                } else {
                                    let _e1853 = (_e1840 - _e1811);
                                    let _e1858 = (select(0f, _e1853, (_e1853 > 0f)) * _e264);
                                    total_u002e_sroa_u002e_6_u002e_2_ = (_e250 + ((_e1838 / _e1840) * _e1858));
                                    total_u002e_sroa_u002e_4_u002e_2_ = (_e248 + ((_e1837 / _e1840) * _e1858));
                                    total_u002e_sroa_u002e_0_u002e_2_ = (_e246 + ((_e1836 / _e1840) * _e1858));
                                    weight_sum_u002e_sroa_u002e_0_u002e_2_ = (_e242 + _e264);
                                }
                            }
                        } else {
                            total_u002e_sroa_u002e_6_u002e_2_ = _e250;
                            total_u002e_sroa_u002e_4_u002e_2_ = _e248;
                            total_u002e_sroa_u002e_0_u002e_2_ = _e246;
                            weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e242;
                        }
                    } else {
                        total_u002e_sroa_u002e_6_u002e_2_ = _e250;
                        total_u002e_sroa_u002e_4_u002e_2_ = _e248;
                        total_u002e_sroa_u002e_0_u002e_2_ = _e246;
                        weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e242;
                    }
                    let _e1879 = total_u002e_sroa_u002e_6_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_6_u002e_2_ = _e1879;
                    let _e1882 = total_u002e_sroa_u002e_4_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_4_u002e_2_ = _e1882;
                    let _e1885 = total_u002e_sroa_u002e_0_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_0_u002e_2_ = _e1885;
                    let _e1888 = weight_sum_u002e_sroa_u002e_0_u002e_2_;
                    out_u002e_weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e1888;
                    let _e1891 = (_e244 + 1u);
                    if (_e1891 == _e58) {
                        total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e1879;
                        total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa = _e1882;
                        total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1885;
                        weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1888;
                        break;
                    } else {
                        weight_sum_u002e_sroa_u002e_0_u002e_090_ = _e1888;
                        index_u002e_sroa_u002e_0_u002e_089_ = _e1891;
                        total_u002e_sroa_u002e_0_u002e_088_ = _e1885;
                        total_u002e_sroa_u002e_4_u002e_087_ = _e1882;
                        total_u002e_sroa_u002e_6_u002e_086_ = _e1879;
                        continue;
                    }
                }
            }
            let _e1911 = total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
            let _e1913 = total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa;
            let _e1915 = total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e1917 = weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            if !((_e1917 <= 0f)) {
                let _e1924 = ((_e1915 / _e1917) * _e201);
                let _e1925 = ((_e1913 / _e1917) * _e201);
                let _e1926 = ((_e1911 / _e1917) * _e201);
                shift[0u] = bitcast<u32>(_e1924);
                shift[(0u + 1u)] = bitcast<u32>(_e1925);
                shift[(0u + 2u)] = bitcast<u32>(_e1926);
                if ((!((abs(_e1924) <= 1e30f)) | !((abs(_e1925) <= 1e30f))) | !((abs(_e1926) <= 1e30f))) {
                } else {
                    let _e1959 = storage_0_2_[((_e195 * 20u) + _e43)];
                    if (_e1959 < _e195) {
                        let _e1963 = ((_e1959 * 36u) + _e48);
                        let _e1968 = storage_0_4_[(_e1963 + 16u)];
                        let _e1974 = storage_0_4_[(_e1963 + 17u)];
                        let _e1980 = storage_0_4_[(_e1963 + 18u)];
                        let _e1986 = storage_0_4_[(_e1963 + 19u)];
                        w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1986);
                        z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1980);
                        y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1974);
                        x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1968);
                    } else {
                        w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    }
                    let _e2001 = w_u002e_sroa_u002e_0_u002e_0_;
                    let _e2003 = z_u002e_sroa_u002e_0_u002e_0_;
                    let _e2005 = y_u002e_sroa_u002e_0_u002e_0_;
                    let _e2007 = x_u002e_sroa_u002e_0_u002e_0_;
                    let _e2014 = ((_e2001 * _e2001) + ((_e2003 * _e2003) + ((_e2005 * _e2005) + (_e2007 * _e2007))));
                    _43_[0u] = bitcast<u32>((-(_e2007) / _e2014));
                    _43_[(0u + 1u)] = bitcast<u32>((-(_e2005) / _e2014));
                    _43_[(0u + 2u)] = bitcast<u32>((-(_e2003) / _e2014));
                    _43_[(0u + 3u)] = bitcast<u32>((_e2001 / _e2014));
                    let _e2044 = _43_[(0u + 3u)];
                    let _e2045 = bitcast<f32>(_e2044);
                    let _e2048 = _43_[0u];
                    let _e2049 = bitcast<f32>(_e2048);
                    let _e2054 = _43_[(0u + 1u)];
                    let _e2055 = bitcast<f32>(_e2054);
                    let _e2060 = _43_[(0u + 2u)];
                    let _e2061 = bitcast<f32>(_e2060);
                    let _e2066 = ((_e2045 * _e2045) - dot(vec3<f32>(_e2049, _e2055, _e2061), vec3<f32>(_e2049, _e2055, _e2061)));
                    let _e2069 = shift[0u];
                    let _e2070 = bitcast<f32>(_e2069);
                    let _e2075 = shift[(0u + 1u)];
                    let _e2076 = bitcast<f32>(_e2075);
                    let _e2081 = shift[(0u + 2u)];
                    let _e2082 = bitcast<f32>(_e2081);
                    let _e2090 = (dot(vec3<f32>(_e2070, _e2076, _e2082), vec3<f32>(_e2049, _e2055, _e2061)) * 2f);
                    let _e2110 = (_e2045 * 2f);
                    _42_[0u] = bitcast<u32>(((_e2110 * cross(vec3<f32>(_e2049, _e2055, _e2061), vec3<f32>(_e2070, _e2076, _e2082)).x) + ((_e2066 * _e2070) + (_e2049 * _e2090))));
                    _42_[(0u + 1u)] = bitcast<u32>((((_e2066 * _e2076) + (_e2055 * _e2090)) + (_e2110 * cross(vec3<f32>(_e2049, _e2055, _e2061), vec3<f32>(_e2070, _e2076, _e2082)).y)));
                    _42_[(0u + 2u)] = bitcast<u32>((((_e2066 * _e2082) + (_e2061 * _e2090)) + (_e2110 * cross(vec3<f32>(_e2049, _e2055, _e2061), vec3<f32>(_e2070, _e2076, _e2082)).z)));
                    let _e2132 = ((_e195 * 36u) + _e48);
                    let _e2135 = storage_0_4_[_e2132];
                    let _e2138 = (_e2132 + 1u);
                    let _e2141 = storage_0_4_[_e2138];
                    let _e2144 = (_e2132 + 2u);
                    let _e2147 = storage_0_4_[_e2144];
                    let _e2151 = _42_[0u];
                    let _e2158 = _42_[(0u + 1u)];
                    let _e2165 = _42_[(0u + 2u)];
                    storage_0_4_[_e2132] = bitcast<u32>((bitcast<f32>(_e2151) + bitcast<f32>(_e2135)));
                    storage_0_4_[_e2138] = bitcast<u32>((bitcast<f32>(_e2158) + bitcast<f32>(_e2141)));
                    storage_0_4_[_e2144] = bitcast<u32>((bitcast<f32>(_e2165) + bitcast<f32>(_e2147)));
                }
            }
        }
    }
    _RNvNtCs_12ornis_gpu_ik6solver15apply_effectors(_e48, _e43, _e63, _e53, _e58);
    let _e2181 = storage_0_0_[(_e33 | 28u)];
    if (_e2181 == 0u) {
    } else {
        let _e2188 = storage_0_0_[(_e33 | 26u)];
        let _e2193 = storage_0_0_[(_e33 | 27u)];
        if (_e63 == 0u) {
        } else {
            joint_u002e_sroa_u002e_0_1 = 0u;
            loop {
                let _e2218 = joint_u002e_sroa_u002e_0_1;
                let _e2221 = ((_e2193 + _e2188) + (_e2218 * 12u));
                let _e2226 = storage_0_6_[(_e2221 + 8u)];
                let _e2227 = bitcast<f32>(_e2226);
                if (_e2227 > 0f) {
                    let _e2231 = (1f - _e2227);
                    let _e2234 = ((_e2218 * 36u) + _e48);
                    let _e2237 = storage_0_4_[_e2234];
                    let _e2240 = (_e2234 + 1u);
                    let _e2243 = storage_0_4_[_e2240];
                    let _e2246 = (_e2234 + 2u);
                    let _e2249 = storage_0_4_[_e2246];
                    let _e2253 = storage_0_6_[_e2221];
                    let _e2259 = storage_0_6_[(_e2221 + 1u)];
                    let _e2265 = storage_0_6_[(_e2221 + 2u)];
                    storage_0_4_[_e2234] = bitcast<u32>(((_e2231 * bitcast<f32>(_e2237)) + (_e2227 * bitcast<f32>(_e2253))));
                    storage_0_4_[_e2240] = bitcast<u32>(((_e2231 * bitcast<f32>(_e2243)) + (_e2227 * bitcast<f32>(_e2259))));
                    storage_0_4_[_e2246] = bitcast<u32>(((_e2231 * bitcast<f32>(_e2249)) + (_e2227 * bitcast<f32>(_e2265))));
                    let _e2286 = (_e2234 + 4u);
                    let _e2289 = storage_0_4_[_e2286];
                    let _e2291 = (_e2234 + 5u);
                    let _e2294 = storage_0_4_[_e2291];
                    let _e2296 = (_e2234 + 6u);
                    let _e2299 = storage_0_4_[_e2296];
                    let _e2301 = (_e2234 + 7u);
                    let _e2304 = storage_0_4_[_e2301];
                    local_r[0u] = _e2289;
                    local_r[(0u + 1u)] = _e2294;
                    local_r[(0u + 2u)] = _e2299;
                    local_r[(0u + 3u)] = _e2304;
                    let _e2317 = storage_0_6_[(_e2221 + 4u)];
                    let _e2322 = storage_0_6_[(_e2221 + 5u)];
                    let _e2327 = storage_0_6_[(_e2221 + 6u)];
                    let _e2332 = storage_0_6_[(_e2221 + 7u)];
                    physical_r[0u] = _e2317;
                    physical_r[(0u + 1u)] = _e2322;
                    physical_r[(0u + 2u)] = _e2327;
                    physical_r[(0u + 3u)] = _e2332;
                    let _e2343 = local_r[0u];
                    let _e2344 = bitcast<f32>(_e2343);
                    let _e2347 = physical_r[0u];
                    let _e2348 = bitcast<f32>(_e2347);
                    let _e2354 = local_r[(0u + 1u)];
                    let _e2355 = bitcast<f32>(_e2354);
                    let _e2360 = physical_r[(0u + 1u)];
                    let _e2361 = bitcast<f32>(_e2360);
                    let _e2368 = local_r[(0u + 2u)];
                    let _e2369 = bitcast<f32>(_e2368);
                    let _e2374 = physical_r[(0u + 2u)];
                    let _e2375 = bitcast<f32>(_e2374);
                    let _e2382 = local_r[(0u + 3u)];
                    let _e2383 = bitcast<f32>(_e2382);
                    let _e2388 = physical_r[(0u + 3u)];
                    let _e2389 = bitcast<f32>(_e2388);
                    let _e2391 = ((((_e2344 * _e2348) + (_e2355 * _e2361)) + (_e2369 * _e2375)) + (_e2383 * _e2389));
                    if (_e2391 < 0f) {
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e2389);
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e2375);
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e2361);
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e2348);
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e2391);
                    } else {
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e2389;
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e2375;
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e2361;
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e2348;
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e2391;
                    }
                    let _e2410 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                    let _e2412 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                    let _e2414 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                    let _e2416 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                    let _e2418 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                    if (_e2418 > 0.9999999f) {
                        let _e2422 = (1f - _e2227);
                        let _e2425 = ((_e2422 * _e2344) + (_e2227 * _e2416));
                        let _e2428 = ((_e2422 * _e2355) + (_e2227 * _e2414));
                        let _e2431 = ((_e2422 * _e2369) + (_e2227 * _e2412));
                        let _e2434 = ((_e2422 * _e2383) + (_e2227 * _e2410));
                        let _e2444 = (1f / sqrt(((_e2434 * _e2434) + ((_e2431 * _e2431) + ((_e2428 * _e2428) + (_e2425 * _e2425))))));
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e2434 * _e2444);
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e2431 * _e2444);
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e2428 * _e2444);
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e2425 * _e2444);
                    } else {
                        let _e2459 = select(_e2418, -(_e2418), (_e2418 < 0f));
                        let _e2461 = (1f - _e2459);
                        let _e2489 = (((_e2459 * ((_e2459 * ((_e2459 * ((_e2459 * ((_e2459 * ((_e2459 * (0.00667009f - (_e2459 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e2461, 0f, (_e2461 < 0f))));
                        let _e2492 = select(_e2489, (3.1415927f - _e2489), !((_e2418 >= 0f)));
                        let _e2496 = sin(((1f - _e2227) * _e2492));
                        let _e2498 = sin((_e2227 * _e2492));
                        let _e2501 = (1f / sin(_e2492));
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e2383 * _e2496) + (_e2410 * _e2498)) * _e2501);
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e2369 * _e2496) + (_e2412 * _e2498)) * _e2501);
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e2355 * _e2496) + (_e2414 * _e2498)) * _e2501);
                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e2344 * _e2496) + (_e2416 * _e2498)) * _e2501);
                    }
                    let _e2523 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                    let _e2525 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                    let _e2527 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                    let _e2529 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_61_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                    _91_[0u] = bitcast<u32>(_e2529);
                    _91_[(0u + 1u)] = bitcast<u32>(_e2527);
                    _91_[(0u + 2u)] = bitcast<u32>(_e2525);
                    _91_[(0u + 3u)] = bitcast<u32>(_e2523);
                    let _e2550 = _91_[0u];
                    storage_0_4_[_e2286] = _e2550;
                    let _e2555 = _91_[(0u + 1u)];
                    storage_0_4_[_e2291] = _e2555;
                    let _e2560 = _91_[(0u + 2u)];
                    storage_0_4_[_e2296] = _e2560;
                    let _e2565 = _91_[(0u + 3u)];
                    storage_0_4_[_e2301] = _e2565;
                }
                let _e2569 = (_e2218 + 1u);
                if (_e2569 == _e63) {
                    break;
                } else {
                    joint_u002e_sroa_u002e_0_1 = _e2569;
                    continue;
                }
            }
        }
    }
    let _e2584 = storage_0_0_[_e33];
    let _e2589 = storage_0_0_[(_e33 | 1u)];
    let _e2594 = storage_0_0_[(_e33 | 2u)];
    let _e2599 = storage_0_0_[(_e33 | 3u)];
    let _e2604 = storage_0_0_[(_e33 | 4u)];
    let _e2609 = storage_0_0_[(_e33 | 5u)];
    let _e2614 = storage_0_0_[(_e33 | 6u)];
    let _e2619 = storage_0_0_[(_e33 | 7u)];
    let _e2624 = storage_0_0_[(_e33 | 8u)];
    let _e2629 = storage_0_0_[(_e33 | 9u)];
    let _e2634 = storage_0_0_[(_e33 | 10u)];
    let _e2639 = storage_0_0_[(_e33 | 11u)];
    let _e2644 = storage_0_0_[(_e33 | 12u)];
    let _e2649 = storage_0_0_[(_e33 | 13u)];
    let _e2654 = storage_0_0_[(_e33 | 14u)];
    let _e2659 = storage_0_0_[(_e33 | 15u)];
    let _e2664 = storage_0_0_[(_e33 | 26u)];
    let _e2669 = storage_0_0_[(_e33 | 27u)];
    if (_e2669 == 0u) {
    } else {
        slot_index_u002e_sroa_u002e_0_ = 0u;
        loop {
            let _e2915 = slot_index_u002e_sroa_u002e_0_;
            let _e2919 = storage_0_6_[(_e2915 + _e2664)];
            let _e2921 = (_e2919 << 12u);
            if _e65 {
            } else {
                joint_u002e_sroa_u002e_0_2 = 0u;
                loop {
                    let _e2925 = joint_u002e_sroa_u002e_0_2;
                    let _e2928 = ((_e2925 * 36u) + _e48);
                    let _e2933 = storage_0_4_[(_e2928 + 8u)];
                    let _e2934 = bitcast<f32>(_e2933);
                    let _e2939 = storage_0_4_[(_e2928 + 9u)];
                    let _e2940 = bitcast<f32>(_e2939);
                    let _e2945 = storage_0_4_[(_e2928 + 10u)];
                    let _e2946 = bitcast<f32>(_e2945);
                    let _e2951 = storage_0_4_[(_e2928 + 4u)];
                    let _e2952 = bitcast<f32>(_e2951);
                    let _e2957 = storage_0_4_[(_e2928 + 5u)];
                    let _e2958 = bitcast<f32>(_e2957);
                    let _e2963 = storage_0_4_[(_e2928 + 6u)];
                    let _e2964 = bitcast<f32>(_e2963);
                    let _e2969 = storage_0_4_[(_e2928 + 7u)];
                    let _e2970 = bitcast<f32>(_e2969);
                    let _e2973 = storage_0_4_[_e2928];
                    let _e2978 = storage_0_4_[(_e2928 + 1u)];
                    let _e2983 = storage_0_4_[(_e2928 + 2u)];
                    let _e2984 = (_e2952 + _e2952);
                    let _e2985 = (_e2958 + _e2958);
                    let _e2986 = (_e2964 + _e2964);
                    let _e2987 = (_e2984 * _e2952);
                    let _e2988 = (_e2985 * _e2952);
                    let _e2989 = (_e2986 * _e2952);
                    let _e2990 = (_e2985 * _e2958);
                    let _e2991 = (_e2986 * _e2958);
                    let _e2992 = (_e2986 * _e2964);
                    let _e2993 = (_e2984 * _e2970);
                    let _e2994 = (_e2985 * _e2970);
                    let _e2995 = (_e2986 * _e2970);
                    local[0u] = bitcast<u32>(((1f - (_e2990 + _e2992)) * _e2934));
                    local[(0u + 1u)] = bitcast<u32>(((_e2988 + _e2995) * _e2934));
                    local[(0u + 2u)] = bitcast<u32>(((_e2989 - _e2994) * _e2934));
                    local[(0u + 3u)] = bitcast<u32>((_e2934 * 0f));
                    local[(0u + 4u)] = bitcast<u32>(((_e2988 - _e2995) * _e2940));
                    local[(0u + 5u)] = bitcast<u32>(((1f - (_e2987 + _e2992)) * _e2940));
                    local[(0u + 6u)] = bitcast<u32>(((_e2991 + _e2993) * _e2940));
                    local[(0u + 7u)] = bitcast<u32>((_e2940 * 0f));
                    local[(0u + 8u)] = bitcast<u32>(((_e2989 + _e2994) * _e2946));
                    local[(0u + 9u)] = bitcast<u32>(((_e2991 - _e2993) * _e2946));
                    local[(0u + 10u)] = bitcast<u32>(((1f - (_e2987 + _e2990)) * _e2946));
                    local[(0u + 11u)] = bitcast<u32>((_e2946 * 0f));
                    local[(0u + 12u)] = _e2973;
                    local[(0u + 13u)] = _e2978;
                    local[(0u + 14u)] = _e2983;
                    local[(0u + 15u)] = bitcast<u32>(1f);
                    let _e3077 = storage_0_2_[((_e2925 * 20u) + _e43)];
                    if (_e3077 < _e2925) {
                        let _e3081 = ((_e3077 << 5u) + _e2921);
                        let _e3084 = storage_0_5_[_e3081];
                        let _e3089 = storage_0_5_[(_e3081 | 1u)];
                        let _e3094 = storage_0_5_[(_e3081 | 2u)];
                        let _e3099 = storage_0_5_[(_e3081 | 3u)];
                        let _e3104 = storage_0_5_[(_e3081 | 4u)];
                        let _e3109 = storage_0_5_[(_e3081 | 5u)];
                        let _e3114 = storage_0_5_[(_e3081 | 6u)];
                        let _e3119 = storage_0_5_[(_e3081 | 7u)];
                        let _e3124 = storage_0_5_[(_e3081 | 8u)];
                        let _e3129 = storage_0_5_[(_e3081 | 9u)];
                        let _e3134 = storage_0_5_[(_e3081 | 10u)];
                        let _e3139 = storage_0_5_[(_e3081 | 11u)];
                        let _e3144 = storage_0_5_[(_e3081 | 12u)];
                        let _e3149 = storage_0_5_[(_e3081 | 13u)];
                        let _e3154 = storage_0_5_[(_e3081 | 14u)];
                        let _e3159 = storage_0_5_[(_e3081 | 15u)];
                        _32_[0u] = _e3084;
                        _32_[(0u + 1u)] = _e3089;
                        _32_[(0u + 2u)] = _e3094;
                        _32_[(0u + 3u)] = _e3099;
                        _32_[(0u + 4u)] = _e3104;
                        _32_[(0u + 5u)] = _e3109;
                        _32_[(0u + 6u)] = _e3114;
                        _32_[(0u + 7u)] = _e3119;
                        _32_[(0u + 8u)] = _e3124;
                        _32_[(0u + 9u)] = _e3129;
                        _32_[(0u + 10u)] = _e3134;
                        _32_[(0u + 11u)] = _e3139;
                        _32_[(0u + 12u)] = _e3144;
                        _32_[(0u + 13u)] = _e3149;
                        _32_[(0u + 14u)] = _e3154;
                        _32_[(0u + 15u)] = _e3159;
                        let _e3194 = _32_[0u];
                        let _e3195 = bitcast<f32>(_e3194);
                        let _e3200 = _32_[(0u + 1u)];
                        let _e3201 = bitcast<f32>(_e3200);
                        let _e3206 = _32_[(0u + 2u)];
                        let _e3207 = bitcast<f32>(_e3206);
                        let _e3212 = _32_[(0u + 3u)];
                        let _e3213 = bitcast<f32>(_e3212);
                        let _e3218 = _32_[(0u + 4u)];
                        let _e3219 = bitcast<f32>(_e3218);
                        let _e3224 = _32_[(0u + 5u)];
                        let _e3225 = bitcast<f32>(_e3224);
                        let _e3230 = _32_[(0u + 6u)];
                        let _e3231 = bitcast<f32>(_e3230);
                        let _e3236 = _32_[(0u + 7u)];
                        let _e3237 = bitcast<f32>(_e3236);
                        let _e3242 = _32_[(0u + 8u)];
                        let _e3243 = bitcast<f32>(_e3242);
                        let _e3248 = _32_[(0u + 9u)];
                        let _e3249 = bitcast<f32>(_e3248);
                        let _e3254 = _32_[(0u + 10u)];
                        let _e3255 = bitcast<f32>(_e3254);
                        let _e3260 = _32_[(0u + 11u)];
                        let _e3261 = bitcast<f32>(_e3260);
                        let _e3266 = _32_[(0u + 12u)];
                        let _e3267 = bitcast<f32>(_e3266);
                        let _e3272 = _32_[(0u + 13u)];
                        let _e3273 = bitcast<f32>(_e3272);
                        let _e3278 = _32_[(0u + 14u)];
                        let _e3279 = bitcast<f32>(_e3278);
                        let _e3284 = _32_[(0u + 15u)];
                        let _e3285 = bitcast<f32>(_e3284);
                        let _e3288 = local[0u];
                        let _e3289 = bitcast<f32>(_e3288);
                        let _e3295 = local[(0u + 1u)];
                        let _e3296 = bitcast<f32>(_e3295);
                        let _e3303 = local[(0u + 2u)];
                        let _e3304 = bitcast<f32>(_e3303);
                        let _e3311 = local[(0u + 3u)];
                        let _e3312 = bitcast<f32>(_e3311);
                        let _e3340 = local[(0u + 4u)];
                        let _e3341 = bitcast<f32>(_e3340);
                        let _e3346 = local[(0u + 5u)];
                        let _e3347 = bitcast<f32>(_e3346);
                        let _e3352 = local[(0u + 6u)];
                        let _e3353 = bitcast<f32>(_e3352);
                        let _e3358 = local[(0u + 7u)];
                        let _e3359 = bitcast<f32>(_e3358);
                        let _e3392 = local[(0u + 8u)];
                        let _e3393 = bitcast<f32>(_e3392);
                        let _e3398 = local[(0u + 9u)];
                        let _e3399 = bitcast<f32>(_e3398);
                        let _e3404 = local[(0u + 10u)];
                        let _e3405 = bitcast<f32>(_e3404);
                        let _e3410 = local[(0u + 11u)];
                        let _e3411 = bitcast<f32>(_e3410);
                        let _e3444 = local[(0u + 12u)];
                        let _e3445 = bitcast<f32>(_e3444);
                        let _e3450 = local[(0u + 13u)];
                        let _e3451 = bitcast<f32>(_e3450);
                        let _e3456 = local[(0u + 14u)];
                        let _e3457 = bitcast<f32>(_e3456);
                        let _e3462 = local[(0u + 15u)];
                        let _e3463 = bitcast<f32>(_e3462);
                        model[0u] = bitcast<u32>(((((_e3195 * _e3289) + (_e3219 * _e3296)) + (_e3243 * _e3304)) + (_e3267 * _e3312)));
                        model[(0u + 1u)] = bitcast<u32>(((((_e3201 * _e3289) + (_e3225 * _e3296)) + (_e3249 * _e3304)) + (_e3273 * _e3312)));
                        model[(0u + 2u)] = bitcast<u32>(((((_e3207 * _e3289) + (_e3231 * _e3296)) + (_e3255 * _e3304)) + (_e3279 * _e3312)));
                        model[(0u + 3u)] = bitcast<u32>(((((_e3213 * _e3289) + (_e3237 * _e3296)) + (_e3261 * _e3304)) + (_e3285 * _e3312)));
                        model[(0u + 4u)] = bitcast<u32>(((((_e3195 * _e3341) + (_e3219 * _e3347)) + (_e3243 * _e3353)) + (_e3267 * _e3359)));
                        model[(0u + 5u)] = bitcast<u32>(((((_e3201 * _e3341) + (_e3225 * _e3347)) + (_e3249 * _e3353)) + (_e3273 * _e3359)));
                        model[(0u + 6u)] = bitcast<u32>(((((_e3207 * _e3341) + (_e3231 * _e3347)) + (_e3255 * _e3353)) + (_e3279 * _e3359)));
                        model[(0u + 7u)] = bitcast<u32>(((((_e3213 * _e3341) + (_e3237 * _e3347)) + (_e3261 * _e3353)) + (_e3285 * _e3359)));
                        model[(0u + 8u)] = bitcast<u32>(((((_e3195 * _e3393) + (_e3219 * _e3399)) + (_e3243 * _e3405)) + (_e3267 * _e3411)));
                        model[(0u + 9u)] = bitcast<u32>(((((_e3201 * _e3393) + (_e3225 * _e3399)) + (_e3249 * _e3405)) + (_e3273 * _e3411)));
                        model[(0u + 10u)] = bitcast<u32>(((((_e3207 * _e3393) + (_e3231 * _e3399)) + (_e3255 * _e3405)) + (_e3279 * _e3411)));
                        model[(0u + 11u)] = bitcast<u32>(((((_e3213 * _e3393) + (_e3237 * _e3399)) + (_e3261 * _e3405)) + (_e3285 * _e3411)));
                        model[(0u + 12u)] = bitcast<u32>(((((_e3195 * _e3445) + (_e3219 * _e3451)) + (_e3243 * _e3457)) + (_e3267 * _e3463)));
                        model[(0u + 13u)] = bitcast<u32>(((((_e3201 * _e3445) + (_e3225 * _e3451)) + (_e3249 * _e3457)) + (_e3273 * _e3463)));
                        model[(0u + 14u)] = bitcast<u32>(((((_e3207 * _e3445) + (_e3231 * _e3451)) + (_e3255 * _e3457)) + (_e3279 * _e3463)));
                        model[(0u + 15u)] = bitcast<u32>(((((_e3213 * _e3445) + (_e3237 * _e3451)) + (_e3261 * _e3457)) + (_e3285 * _e3463)));
                    } else {
                        unnamed_2[0u] = _e2584;
                        unnamed_2[(0u + 1u)] = _e2589;
                        unnamed_2[(0u + 2u)] = _e2594;
                        unnamed_2[(0u + 3u)] = _e2599;
                        unnamed_2[(0u + 4u)] = _e2604;
                        unnamed_2[(0u + 5u)] = _e2609;
                        unnamed_2[(0u + 6u)] = _e2614;
                        unnamed_2[(0u + 7u)] = _e2619;
                        unnamed_2[(0u + 8u)] = _e2624;
                        unnamed_2[(0u + 9u)] = _e2629;
                        unnamed_2[(0u + 10u)] = _e2634;
                        unnamed_2[(0u + 11u)] = _e2639;
                        unnamed_2[(0u + 12u)] = _e2644;
                        unnamed_2[(0u + 13u)] = _e2649;
                        unnamed_2[(0u + 14u)] = _e2654;
                        unnamed_2[(0u + 15u)] = _e2659;
                        let _e3604 = unnamed_2[0u];
                        let _e3605 = bitcast<f32>(_e3604);
                        let _e3610 = unnamed_2[(0u + 1u)];
                        let _e3611 = bitcast<f32>(_e3610);
                        let _e3616 = unnamed_2[(0u + 2u)];
                        let _e3617 = bitcast<f32>(_e3616);
                        let _e3622 = unnamed_2[(0u + 3u)];
                        let _e3623 = bitcast<f32>(_e3622);
                        let _e3628 = unnamed_2[(0u + 4u)];
                        let _e3629 = bitcast<f32>(_e3628);
                        let _e3634 = unnamed_2[(0u + 5u)];
                        let _e3635 = bitcast<f32>(_e3634);
                        let _e3640 = unnamed_2[(0u + 6u)];
                        let _e3641 = bitcast<f32>(_e3640);
                        let _e3646 = unnamed_2[(0u + 7u)];
                        let _e3647 = bitcast<f32>(_e3646);
                        let _e3652 = unnamed_2[(0u + 8u)];
                        let _e3653 = bitcast<f32>(_e3652);
                        let _e3658 = unnamed_2[(0u + 9u)];
                        let _e3659 = bitcast<f32>(_e3658);
                        let _e3664 = unnamed_2[(0u + 10u)];
                        let _e3665 = bitcast<f32>(_e3664);
                        let _e3670 = unnamed_2[(0u + 11u)];
                        let _e3671 = bitcast<f32>(_e3670);
                        let _e3676 = unnamed_2[(0u + 12u)];
                        let _e3677 = bitcast<f32>(_e3676);
                        let _e3682 = unnamed_2[(0u + 13u)];
                        let _e3683 = bitcast<f32>(_e3682);
                        let _e3688 = unnamed_2[(0u + 14u)];
                        let _e3689 = bitcast<f32>(_e3688);
                        let _e3694 = unnamed_2[(0u + 15u)];
                        let _e3695 = bitcast<f32>(_e3694);
                        let _e3698 = local[0u];
                        let _e3699 = bitcast<f32>(_e3698);
                        let _e3705 = local[(0u + 1u)];
                        let _e3706 = bitcast<f32>(_e3705);
                        let _e3713 = local[(0u + 2u)];
                        let _e3714 = bitcast<f32>(_e3713);
                        let _e3721 = local[(0u + 3u)];
                        let _e3722 = bitcast<f32>(_e3721);
                        let _e3750 = local[(0u + 4u)];
                        let _e3751 = bitcast<f32>(_e3750);
                        let _e3756 = local[(0u + 5u)];
                        let _e3757 = bitcast<f32>(_e3756);
                        let _e3762 = local[(0u + 6u)];
                        let _e3763 = bitcast<f32>(_e3762);
                        let _e3768 = local[(0u + 7u)];
                        let _e3769 = bitcast<f32>(_e3768);
                        let _e3802 = local[(0u + 8u)];
                        let _e3803 = bitcast<f32>(_e3802);
                        let _e3808 = local[(0u + 9u)];
                        let _e3809 = bitcast<f32>(_e3808);
                        let _e3814 = local[(0u + 10u)];
                        let _e3815 = bitcast<f32>(_e3814);
                        let _e3820 = local[(0u + 11u)];
                        let _e3821 = bitcast<f32>(_e3820);
                        let _e3854 = local[(0u + 12u)];
                        let _e3855 = bitcast<f32>(_e3854);
                        let _e3860 = local[(0u + 13u)];
                        let _e3861 = bitcast<f32>(_e3860);
                        let _e3866 = local[(0u + 14u)];
                        let _e3867 = bitcast<f32>(_e3866);
                        let _e3872 = local[(0u + 15u)];
                        let _e3873 = bitcast<f32>(_e3872);
                        model[0u] = bitcast<u32>(((((_e3605 * _e3699) + (_e3629 * _e3706)) + (_e3653 * _e3714)) + (_e3677 * _e3722)));
                        model[(0u + 1u)] = bitcast<u32>(((((_e3611 * _e3699) + (_e3635 * _e3706)) + (_e3659 * _e3714)) + (_e3683 * _e3722)));
                        model[(0u + 2u)] = bitcast<u32>(((((_e3617 * _e3699) + (_e3641 * _e3706)) + (_e3665 * _e3714)) + (_e3689 * _e3722)));
                        model[(0u + 3u)] = bitcast<u32>(((((_e3623 * _e3699) + (_e3647 * _e3706)) + (_e3671 * _e3714)) + (_e3695 * _e3722)));
                        model[(0u + 4u)] = bitcast<u32>(((((_e3605 * _e3751) + (_e3629 * _e3757)) + (_e3653 * _e3763)) + (_e3677 * _e3769)));
                        model[(0u + 5u)] = bitcast<u32>(((((_e3611 * _e3751) + (_e3635 * _e3757)) + (_e3659 * _e3763)) + (_e3683 * _e3769)));
                        model[(0u + 6u)] = bitcast<u32>(((((_e3617 * _e3751) + (_e3641 * _e3757)) + (_e3665 * _e3763)) + (_e3689 * _e3769)));
                        model[(0u + 7u)] = bitcast<u32>(((((_e3623 * _e3751) + (_e3647 * _e3757)) + (_e3671 * _e3763)) + (_e3695 * _e3769)));
                        model[(0u + 8u)] = bitcast<u32>(((((_e3605 * _e3803) + (_e3629 * _e3809)) + (_e3653 * _e3815)) + (_e3677 * _e3821)));
                        model[(0u + 9u)] = bitcast<u32>(((((_e3611 * _e3803) + (_e3635 * _e3809)) + (_e3659 * _e3815)) + (_e3683 * _e3821)));
                        model[(0u + 10u)] = bitcast<u32>(((((_e3617 * _e3803) + (_e3641 * _e3809)) + (_e3665 * _e3815)) + (_e3689 * _e3821)));
                        model[(0u + 11u)] = bitcast<u32>(((((_e3623 * _e3803) + (_e3647 * _e3809)) + (_e3671 * _e3815)) + (_e3695 * _e3821)));
                        model[(0u + 12u)] = bitcast<u32>(((((_e3605 * _e3855) + (_e3629 * _e3861)) + (_e3653 * _e3867)) + (_e3677 * _e3873)));
                        model[(0u + 13u)] = bitcast<u32>(((((_e3611 * _e3855) + (_e3635 * _e3861)) + (_e3659 * _e3867)) + (_e3683 * _e3873)));
                        model[(0u + 14u)] = bitcast<u32>(((((_e3617 * _e3855) + (_e3641 * _e3861)) + (_e3665 * _e3867)) + (_e3689 * _e3873)));
                        model[(0u + 15u)] = bitcast<u32>(((((_e3623 * _e3855) + (_e3647 * _e3861)) + (_e3671 * _e3867)) + (_e3695 * _e3873)));
                    }
                    let _e3982 = model[(0u + 3u)];
                    let _e3985 = model[(0u + 2u)];
                    let _e3988 = model[(0u + 1u)];
                    let _e3991 = model[0u];
                    let _e3994 = model[(0u + 15u)];
                    let _e3997 = model[(0u + 14u)];
                    let _e4000 = model[(0u + 13u)];
                    let _e4003 = model[(0u + 12u)];
                    let _e4006 = model[(0u + 11u)];
                    let _e4009 = model[(0u + 10u)];
                    let _e4012 = model[(0u + 9u)];
                    let _e4015 = model[(0u + 8u)];
                    let _e4018 = model[(0u + 7u)];
                    let _e4021 = model[(0u + 6u)];
                    let _e4024 = model[(0u + 5u)];
                    let _e4027 = model[(0u + 4u)];
                    let _e4030 = ((_e2925 << 5u) + _e2921);
                    storage_0_5_[_e4030] = _e3991;
                    storage_0_5_[(_e4030 | 1u)] = _e3988;
                    storage_0_5_[(_e4030 | 2u)] = _e3985;
                    storage_0_5_[(_e4030 | 3u)] = _e3982;
                    storage_0_5_[(_e4030 | 4u)] = _e4027;
                    storage_0_5_[(_e4030 | 5u)] = _e4024;
                    storage_0_5_[(_e4030 | 6u)] = _e4021;
                    storage_0_5_[(_e4030 | 7u)] = _e4018;
                    storage_0_5_[(_e4030 | 8u)] = _e4015;
                    storage_0_5_[(_e4030 | 9u)] = _e4012;
                    storage_0_5_[(_e4030 | 10u)] = _e4009;
                    storage_0_5_[(_e4030 | 11u)] = _e4006;
                    storage_0_5_[(_e4030 | 12u)] = _e4003;
                    storage_0_5_[(_e4030 | 13u)] = _e4000;
                    storage_0_5_[(_e4030 | 14u)] = _e3997;
                    storage_0_5_[(_e4030 | 15u)] = _e3994;
                    let _e4094 = (_e2925 + 1u);
                    if (_e4094 == _e63) {
                        joint_u002e_sroa_u002e_0_ = 0u;
                        break;
                    } else {
                        joint_u002e_sroa_u002e_0_2 = _e4094;
                        continue;
                    }
                }
                loop {
                    let _e4110 = joint_u002e_sroa_u002e_0_;
                    let _e4113 = ((_e4110 << 5u) + _e2921);
                    let _e4116 = storage_0_5_[_e4113];
                    let _e4118 = (_e4113 | 1u);
                    let _e4121 = storage_0_5_[_e4118];
                    let _e4123 = (_e4113 | 2u);
                    let _e4126 = storage_0_5_[_e4123];
                    let _e4128 = (_e4113 | 3u);
                    let _e4131 = storage_0_5_[_e4128];
                    let _e4133 = (_e4113 | 4u);
                    let _e4136 = storage_0_5_[_e4133];
                    let _e4138 = (_e4113 | 5u);
                    let _e4141 = storage_0_5_[_e4138];
                    let _e4143 = (_e4113 | 6u);
                    let _e4146 = storage_0_5_[_e4143];
                    let _e4148 = (_e4113 | 7u);
                    let _e4151 = storage_0_5_[_e4148];
                    let _e4153 = (_e4113 | 8u);
                    let _e4156 = storage_0_5_[_e4153];
                    let _e4158 = (_e4113 | 9u);
                    let _e4161 = storage_0_5_[_e4158];
                    let _e4163 = (_e4113 | 10u);
                    let _e4166 = storage_0_5_[_e4163];
                    let _e4168 = (_e4113 | 11u);
                    let _e4171 = storage_0_5_[_e4168];
                    let _e4173 = (_e4113 | 12u);
                    let _e4176 = storage_0_5_[_e4173];
                    let _e4178 = (_e4113 | 13u);
                    let _e4181 = storage_0_5_[_e4178];
                    let _e4183 = (_e4113 | 14u);
                    let _e4186 = storage_0_5_[_e4183];
                    let _e4188 = (_e4113 | 15u);
                    let _e4191 = storage_0_5_[_e4188];
                    model1_[0u] = _e4116;
                    model1_[(0u + 1u)] = _e4121;
                    model1_[(0u + 2u)] = _e4126;
                    model1_[(0u + 3u)] = _e4131;
                    model1_[(0u + 4u)] = _e4136;
                    model1_[(0u + 5u)] = _e4141;
                    model1_[(0u + 6u)] = _e4146;
                    model1_[(0u + 7u)] = _e4151;
                    model1_[(0u + 8u)] = _e4156;
                    model1_[(0u + 9u)] = _e4161;
                    model1_[(0u + 10u)] = _e4166;
                    model1_[(0u + 11u)] = _e4171;
                    model1_[(0u + 12u)] = _e4176;
                    model1_[(0u + 13u)] = _e4181;
                    model1_[(0u + 14u)] = _e4186;
                    model1_[(0u + 15u)] = _e4191;
                    let _e4226 = ((_e4110 * 20u) + _e43);
                    let _e4231 = storage_0_2_[(_e4226 + 4u)];
                    let _e4236 = storage_0_2_[(_e4226 + 5u)];
                    let _e4241 = storage_0_2_[(_e4226 + 6u)];
                    let _e4246 = storage_0_2_[(_e4226 + 7u)];
                    let _e4251 = storage_0_2_[(_e4226 + 8u)];
                    let _e4256 = storage_0_2_[(_e4226 + 9u)];
                    let _e4261 = storage_0_2_[(_e4226 + 10u)];
                    let _e4266 = storage_0_2_[(_e4226 + 11u)];
                    let _e4271 = storage_0_2_[(_e4226 + 12u)];
                    let _e4276 = storage_0_2_[(_e4226 + 13u)];
                    let _e4281 = storage_0_2_[(_e4226 + 14u)];
                    let _e4286 = storage_0_2_[(_e4226 + 15u)];
                    let _e4291 = storage_0_2_[(_e4226 + 16u)];
                    let _e4296 = storage_0_2_[(_e4226 + 17u)];
                    let _e4301 = storage_0_2_[(_e4226 + 18u)];
                    let _e4306 = storage_0_2_[(_e4226 + 19u)];
                    inverse_bind[0u] = _e4231;
                    inverse_bind[(0u + 1u)] = _e4236;
                    inverse_bind[(0u + 2u)] = _e4241;
                    inverse_bind[(0u + 3u)] = _e4246;
                    inverse_bind[(0u + 4u)] = _e4251;
                    inverse_bind[(0u + 5u)] = _e4256;
                    inverse_bind[(0u + 6u)] = _e4261;
                    inverse_bind[(0u + 7u)] = _e4266;
                    inverse_bind[(0u + 8u)] = _e4271;
                    inverse_bind[(0u + 9u)] = _e4276;
                    inverse_bind[(0u + 10u)] = _e4281;
                    inverse_bind[(0u + 11u)] = _e4286;
                    inverse_bind[(0u + 12u)] = _e4291;
                    inverse_bind[(0u + 13u)] = _e4296;
                    inverse_bind[(0u + 14u)] = _e4301;
                    inverse_bind[(0u + 15u)] = _e4306;
                    let _e4341 = model1_[0u];
                    let _e4342 = bitcast<f32>(_e4341);
                    let _e4347 = model1_[(0u + 1u)];
                    let _e4348 = bitcast<f32>(_e4347);
                    let _e4353 = model1_[(0u + 2u)];
                    let _e4354 = bitcast<f32>(_e4353);
                    let _e4359 = model1_[(0u + 3u)];
                    let _e4360 = bitcast<f32>(_e4359);
                    let _e4365 = model1_[(0u + 4u)];
                    let _e4366 = bitcast<f32>(_e4365);
                    let _e4371 = model1_[(0u + 5u)];
                    let _e4372 = bitcast<f32>(_e4371);
                    let _e4377 = model1_[(0u + 6u)];
                    let _e4378 = bitcast<f32>(_e4377);
                    let _e4383 = model1_[(0u + 7u)];
                    let _e4384 = bitcast<f32>(_e4383);
                    let _e4389 = model1_[(0u + 8u)];
                    let _e4390 = bitcast<f32>(_e4389);
                    let _e4395 = model1_[(0u + 9u)];
                    let _e4396 = bitcast<f32>(_e4395);
                    let _e4401 = model1_[(0u + 10u)];
                    let _e4402 = bitcast<f32>(_e4401);
                    let _e4407 = model1_[(0u + 11u)];
                    let _e4408 = bitcast<f32>(_e4407);
                    let _e4413 = model1_[(0u + 12u)];
                    let _e4414 = bitcast<f32>(_e4413);
                    let _e4419 = model1_[(0u + 13u)];
                    let _e4420 = bitcast<f32>(_e4419);
                    let _e4425 = model1_[(0u + 14u)];
                    let _e4426 = bitcast<f32>(_e4425);
                    let _e4431 = model1_[(0u + 15u)];
                    let _e4432 = bitcast<f32>(_e4431);
                    let _e4435 = inverse_bind[0u];
                    let _e4436 = bitcast<f32>(_e4435);
                    let _e4442 = inverse_bind[(0u + 1u)];
                    let _e4443 = bitcast<f32>(_e4442);
                    let _e4450 = inverse_bind[(0u + 2u)];
                    let _e4451 = bitcast<f32>(_e4450);
                    let _e4458 = inverse_bind[(0u + 3u)];
                    let _e4459 = bitcast<f32>(_e4458);
                    let _e4487 = inverse_bind[(0u + 4u)];
                    let _e4488 = bitcast<f32>(_e4487);
                    let _e4493 = inverse_bind[(0u + 5u)];
                    let _e4494 = bitcast<f32>(_e4493);
                    let _e4499 = inverse_bind[(0u + 6u)];
                    let _e4500 = bitcast<f32>(_e4499);
                    let _e4505 = inverse_bind[(0u + 7u)];
                    let _e4506 = bitcast<f32>(_e4505);
                    let _e4539 = inverse_bind[(0u + 8u)];
                    let _e4540 = bitcast<f32>(_e4539);
                    let _e4545 = inverse_bind[(0u + 9u)];
                    let _e4546 = bitcast<f32>(_e4545);
                    let _e4551 = inverse_bind[(0u + 10u)];
                    let _e4552 = bitcast<f32>(_e4551);
                    let _e4557 = inverse_bind[(0u + 11u)];
                    let _e4558 = bitcast<f32>(_e4557);
                    let _e4591 = inverse_bind[(0u + 12u)];
                    let _e4592 = bitcast<f32>(_e4591);
                    let _e4597 = inverse_bind[(0u + 13u)];
                    let _e4598 = bitcast<f32>(_e4597);
                    let _e4603 = inverse_bind[(0u + 14u)];
                    let _e4604 = bitcast<f32>(_e4603);
                    let _e4609 = inverse_bind[(0u + 15u)];
                    let _e4610 = bitcast<f32>(_e4609);
                    skin[0u] = bitcast<u32>(((((_e4342 * _e4436) + (_e4366 * _e4443)) + (_e4390 * _e4451)) + (_e4414 * _e4459)));
                    skin[(0u + 1u)] = bitcast<u32>(((((_e4348 * _e4436) + (_e4372 * _e4443)) + (_e4396 * _e4451)) + (_e4420 * _e4459)));
                    skin[(0u + 2u)] = bitcast<u32>(((((_e4354 * _e4436) + (_e4378 * _e4443)) + (_e4402 * _e4451)) + (_e4426 * _e4459)));
                    skin[(0u + 3u)] = bitcast<u32>(((((_e4360 * _e4436) + (_e4384 * _e4443)) + (_e4408 * _e4451)) + (_e4432 * _e4459)));
                    skin[(0u + 4u)] = bitcast<u32>(((((_e4342 * _e4488) + (_e4366 * _e4494)) + (_e4390 * _e4500)) + (_e4414 * _e4506)));
                    skin[(0u + 5u)] = bitcast<u32>(((((_e4348 * _e4488) + (_e4372 * _e4494)) + (_e4396 * _e4500)) + (_e4420 * _e4506)));
                    skin[(0u + 6u)] = bitcast<u32>(((((_e4354 * _e4488) + (_e4378 * _e4494)) + (_e4402 * _e4500)) + (_e4426 * _e4506)));
                    skin[(0u + 7u)] = bitcast<u32>(((((_e4360 * _e4488) + (_e4384 * _e4494)) + (_e4408 * _e4500)) + (_e4432 * _e4506)));
                    skin[(0u + 8u)] = bitcast<u32>(((((_e4342 * _e4540) + (_e4366 * _e4546)) + (_e4390 * _e4552)) + (_e4414 * _e4558)));
                    skin[(0u + 9u)] = bitcast<u32>(((((_e4348 * _e4540) + (_e4372 * _e4546)) + (_e4396 * _e4552)) + (_e4420 * _e4558)));
                    skin[(0u + 10u)] = bitcast<u32>(((((_e4354 * _e4540) + (_e4378 * _e4546)) + (_e4402 * _e4552)) + (_e4426 * _e4558)));
                    skin[(0u + 11u)] = bitcast<u32>(((((_e4360 * _e4540) + (_e4384 * _e4546)) + (_e4408 * _e4552)) + (_e4432 * _e4558)));
                    skin[(0u + 12u)] = bitcast<u32>(((((_e4342 * _e4592) + (_e4366 * _e4598)) + (_e4390 * _e4604)) + (_e4414 * _e4610)));
                    skin[(0u + 13u)] = bitcast<u32>(((((_e4348 * _e4592) + (_e4372 * _e4598)) + (_e4396 * _e4604)) + (_e4420 * _e4610)));
                    skin[(0u + 14u)] = bitcast<u32>(((((_e4354 * _e4592) + (_e4378 * _e4598)) + (_e4402 * _e4604)) + (_e4426 * _e4610)));
                    skin[(0u + 15u)] = bitcast<u32>(((((_e4360 * _e4592) + (_e4384 * _e4598)) + (_e4408 * _e4604)) + (_e4432 * _e4610)));
                    let _e4719 = skin[(0u + 15u)];
                    let _e4722 = skin[(0u + 14u)];
                    let _e4725 = skin[(0u + 13u)];
                    let _e4728 = skin[(0u + 12u)];
                    let _e4731 = skin[(0u + 11u)];
                    let _e4734 = skin[(0u + 10u)];
                    let _e4737 = skin[(0u + 9u)];
                    let _e4740 = skin[(0u + 8u)];
                    let _e4743 = skin[(0u + 7u)];
                    let _e4746 = skin[(0u + 6u)];
                    let _e4749 = skin[(0u + 5u)];
                    let _e4752 = skin[(0u + 4u)];
                    let _e4755 = skin[(0u + 3u)];
                    let _e4758 = skin[(0u + 2u)];
                    let _e4761 = skin[(0u + 1u)];
                    let _e4764 = skin[0u];
                    storage_0_5_[_e4113] = _e4764;
                    storage_0_5_[_e4118] = _e4761;
                    storage_0_5_[_e4123] = _e4758;
                    storage_0_5_[_e4128] = _e4755;
                    storage_0_5_[_e4133] = _e4752;
                    storage_0_5_[_e4138] = _e4749;
                    storage_0_5_[_e4143] = _e4746;
                    storage_0_5_[_e4148] = _e4743;
                    storage_0_5_[_e4153] = _e4740;
                    storage_0_5_[_e4158] = _e4737;
                    storage_0_5_[_e4163] = _e4734;
                    storage_0_5_[_e4168] = _e4731;
                    storage_0_5_[_e4173] = _e4728;
                    storage_0_5_[_e4178] = _e4725;
                    storage_0_5_[_e4183] = _e4722;
                    storage_0_5_[_e4188] = _e4719;
                    let _e4799 = skin[0u];
                    let _e4800 = bitcast<f32>(_e4799);
                    let _e4805 = skin[(0u + 1u)];
                    let _e4806 = bitcast<f32>(_e4805);
                    let _e4811 = skin[(0u + 2u)];
                    let _e4812 = bitcast<f32>(_e4811);
                    let _e4817 = skin[(0u + 4u)];
                    let _e4818 = bitcast<f32>(_e4817);
                    let _e4823 = skin[(0u + 5u)];
                    let _e4824 = bitcast<f32>(_e4823);
                    let _e4829 = skin[(0u + 6u)];
                    let _e4830 = bitcast<f32>(_e4829);
                    let _e4835 = skin[(0u + 8u)];
                    let _e4836 = bitcast<f32>(_e4835);
                    let _e4841 = skin[(0u + 9u)];
                    let _e4842 = bitcast<f32>(_e4841);
                    let _e4847 = skin[(0u + 10u)];
                    let _e4848 = bitcast<f32>(_e4847);
                    let _e4863 = dot(vec3<f32>(cross(vec3<f32>(_e4800, _e4806, _e4812), vec3<f32>(_e4818, _e4824, _e4830)).x, cross(vec3<f32>(_e4800, _e4806, _e4812), vec3<f32>(_e4818, _e4824, _e4830)).y, cross(vec3<f32>(_e4800, _e4806, _e4812), vec3<f32>(_e4818, _e4824, _e4830)).z), vec3<f32>(_e4836, _e4842, _e4848));
                    let _e4876 = select((1f / _e4863), 0f, (!((abs(_e4863) <= 1e30f)) | !((abs(_e4863) >= 0.000000000001f))));
                    if (_e4876 == 0f) {
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_ = 1f;
                    } else {
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e4800, _e4806, _e4812), vec3<f32>(_e4818, _e4824, _e4830)).z * _e4876);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e4800, _e4806, _e4812), vec3<f32>(_e4818, _e4824, _e4830)).y * _e4876);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e4800, _e4806, _e4812), vec3<f32>(_e4818, _e4824, _e4830)).x * _e4876);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_ = (_e4876 * cross(vec3<f32>(_e4836, _e4842, _e4848), vec3<f32>(_e4800, _e4806, _e4812)).z);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_ = (_e4876 * cross(vec3<f32>(_e4836, _e4842, _e4848), vec3<f32>(_e4800, _e4806, _e4812)).y);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_ = (_e4876 * cross(vec3<f32>(_e4836, _e4842, _e4848), vec3<f32>(_e4800, _e4806, _e4812)).x);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_ = (_e4876 * cross(vec3<f32>(_e4818, _e4824, _e4830), vec3<f32>(_e4836, _e4842, _e4848)).z);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e4818, _e4824, _e4830), vec3<f32>(_e4836, _e4842, _e4848)).y * _e4876);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e4818, _e4824, _e4830), vec3<f32>(_e4836, _e4842, _e4848)).x * _e4876);
                    }
                    let _e4940 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_;
                    let _e4942 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_;
                    let _e4944 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_;
                    let _e4946 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_;
                    let _e4948 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_;
                    let _e4950 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_;
                    let _e4952 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_;
                    let _e4954 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_;
                    let _e4956 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_;
                    _54_[0u] = bitcast<u32>(_e4956);
                    _54_[(0u + 1u)] = bitcast<u32>(_e4954);
                    _54_[(0u + 2u)] = bitcast<u32>(_e4952);
                    _54_[(0u + 3u)] = bitcast<u32>(0f);
                    _54_[(0u + 4u)] = bitcast<u32>(_e4950);
                    _54_[(0u + 5u)] = bitcast<u32>(_e4948);
                    _54_[(0u + 6u)] = bitcast<u32>(_e4946);
                    _54_[(0u + 7u)] = bitcast<u32>(0f);
                    _54_[(0u + 8u)] = bitcast<u32>(_e4944);
                    _54_[(0u + 9u)] = bitcast<u32>(_e4942);
                    _54_[(0u + 10u)] = bitcast<u32>(_e4940);
                    let _e5013 = (0u + 11u);
                    _54_[_e5013] = 0u;
                    _54_[(_e5013 + 1u)] = 0u;
                    _54_[(_e5013 + 2u)] = 0u;
                    _54_[(_e5013 + 3u)] = 0u;
                    _54_[(0u + 15u)] = bitcast<u32>(1f);
                    let _e5037 = _54_[(0u + 3u)];
                    let _e5040 = _54_[(0u + 2u)];
                    let _e5043 = _54_[(0u + 1u)];
                    let _e5046 = _54_[0u];
                    let _e5049 = _54_[(0u + 15u)];
                    let _e5052 = _54_[(0u + 14u)];
                    let _e5055 = _54_[(0u + 13u)];
                    let _e5058 = _54_[(0u + 12u)];
                    let _e5061 = _54_[(0u + 11u)];
                    let _e5064 = _54_[(0u + 10u)];
                    let _e5067 = _54_[(0u + 9u)];
                    let _e5070 = _54_[(0u + 8u)];
                    let _e5073 = _54_[(0u + 7u)];
                    let _e5076 = _54_[(0u + 6u)];
                    let _e5079 = _54_[(0u + 5u)];
                    let _e5082 = _54_[(0u + 4u)];
                    storage_0_5_[(_e4113 | 16u)] = _e5046;
                    storage_0_5_[(_e4113 | 17u)] = _e5043;
                    storage_0_5_[(_e4113 | 18u)] = _e5040;
                    storage_0_5_[(_e4113 | 19u)] = _e5037;
                    storage_0_5_[(_e4113 | 20u)] = _e5082;
                    storage_0_5_[(_e4113 | 21u)] = _e5079;
                    storage_0_5_[(_e4113 | 22u)] = _e5076;
                    storage_0_5_[(_e4113 | 23u)] = _e5073;
                    storage_0_5_[(_e4113 | 24u)] = _e5070;
                    storage_0_5_[(_e4113 | 25u)] = _e5067;
                    storage_0_5_[(_e4113 | 26u)] = _e5064;
                    storage_0_5_[(_e4113 | 27u)] = _e5061;
                    storage_0_5_[(_e4113 | 28u)] = _e5058;
                    storage_0_5_[(_e4113 | 29u)] = _e5055;
                    storage_0_5_[(_e4113 | 30u)] = _e5052;
                    storage_0_5_[(_e4113 | 31u)] = _e5049;
                    let _e5148 = (_e4110 + 1u);
                    if (_e5148 == _e63) {
                        break;
                    } else {
                        joint_u002e_sroa_u002e_0_ = _e5148;
                        continue;
                    }
                }
            }
            let _e5152 = (_e2915 + 1u);
            if (_e5152 == _e2669) {
                break;
            } else {
                slot_index_u002e_sroa_u002e_0_ = _e5152;
                continue;
            }
        }
    }
    let _e5169 = storage_0_0_[(_e33 | 29u)];
    let _e5174 = storage_0_0_[(_e33 | 30u)];
    if (_e5174 == 0u) {
        return;
    }
    let _e5177 = (_e5169 + _e48);
    let _e5253 = (0u + 4u);
    let _e5255 = (0u + 8u);
    let _e5257 = (0u + 12u);
    index_u002e_sroa_u002e_0_ = 0u;
    loop {
        let _e5339 = index_u002e_sroa_u002e_0_;
        let _e5342 = ((_e5339 * 36u) + _e5177);
        let _e5345 = storage_0_4_[_e5342];
        let _e5350 = storage_0_4_[(_e5342 + 8u)];
        let _e5351 = bitcast<f32>(_e5350);
        let _e5356 = storage_0_4_[(_e5342 + 9u)];
        let _e5357 = bitcast<f32>(_e5356);
        let _e5362 = storage_0_4_[(_e5342 + 10u)];
        let _e5363 = bitcast<f32>(_e5362);
        let _e5368 = storage_0_4_[(_e5342 + 12u)];
        let _e5369 = bitcast<f32>(_e5368);
        let _e5374 = storage_0_4_[(_e5342 + 13u)];
        let _e5375 = bitcast<f32>(_e5374);
        let _e5380 = storage_0_4_[(_e5342 + 14u)];
        let _e5381 = bitcast<f32>(_e5380);
        let _e5386 = storage_0_4_[(_e5342 + 15u)];
        let _e5387 = bitcast<f32>(_e5386);
        let _e5392 = storage_0_4_[(_e5342 + 16u)];
        let _e5393 = bitcast<f32>(_e5392);
        let _e5398 = storage_0_4_[(_e5342 + 17u)];
        let _e5399 = bitcast<f32>(_e5398);
        let _e5404 = storage_0_4_[(_e5342 + 18u)];
        let _e5405 = bitcast<f32>(_e5404);
        if (_e5345 == 4294967295u) {
            sz_u002e_sroa_u002e_0_u002e_0_ = _e5405;
            sy_u002e_sroa_u002e_0_u002e_0_ = _e5399;
            sx_u002e_sroa_u002e_0_u002e_0_ = _e5393;
            rw_u002e_sroa_u002e_0_u002e_0_ = _e5387;
            rz_u002e_sroa_u002e_0_u002e_0_ = _e5381;
            ry_u002e_sroa_u002e_0_u002e_0_ = _e5375;
            rx_u002e_sroa_u002e_0_u002e_0_ = _e5369;
            tz_u002e_sroa_u002e_0_u002e_0_ = _e5363;
            ty_u002e_sroa_u002e_0_u002e_0_ = _e5357;
            tx_u002e_sroa_u002e_0_u002e_0_ = _e5351;
        } else {
            let _e5420 = ((_e5345 * 36u) + _e48);
            let _e5423 = storage_0_4_[_e5420];
            let _e5429 = storage_0_4_[(_e5420 + 1u)];
            let _e5435 = storage_0_4_[(_e5420 + 2u)];
            let _e5438 = (_e5342 + 1u);
            let _e5441 = storage_0_4_[_e5438];
            let _e5444 = select(bitcast<f32>(_e5423), _e5351, (_e5441 == 0u));
            let _e5447 = storage_0_4_[_e5438];
            let _e5450 = select(bitcast<f32>(_e5429), _e5357, (_e5447 == 0u));
            let _e5453 = storage_0_4_[_e5438];
            let _e5456 = select(bitcast<f32>(_e5435), _e5363, (_e5453 == 0u));
            let _e5461 = storage_0_4_[(_e5420 + 8u)];
            let _e5467 = storage_0_4_[(_e5420 + 9u)];
            let _e5473 = storage_0_4_[(_e5420 + 10u)];
            let _e5476 = (_e5342 + 3u);
            let _e5479 = storage_0_4_[_e5476];
            let _e5482 = select(bitcast<f32>(_e5461), _e5393, (_e5479 == 0u));
            let _e5485 = storage_0_4_[_e5476];
            let _e5488 = select(bitcast<f32>(_e5467), _e5399, (_e5485 == 0u));
            let _e5491 = storage_0_4_[_e5476];
            let _e5494 = select(bitcast<f32>(_e5473), _e5405, (_e5491 == 0u));
            let _e5499 = storage_0_4_[(_e5342 + 2u)];
            if (_e5499 == 0u) {
                sz_u002e_sroa_u002e_0_u002e_0_ = _e5494;
                sy_u002e_sroa_u002e_0_u002e_0_ = _e5488;
                sx_u002e_sroa_u002e_0_u002e_0_ = _e5482;
                rw_u002e_sroa_u002e_0_u002e_0_ = _e5387;
                rz_u002e_sroa_u002e_0_u002e_0_ = _e5381;
                ry_u002e_sroa_u002e_0_u002e_0_ = _e5375;
                rx_u002e_sroa_u002e_0_u002e_0_ = _e5369;
                tz_u002e_sroa_u002e_0_u002e_0_ = _e5456;
                ty_u002e_sroa_u002e_0_u002e_0_ = _e5450;
                tx_u002e_sroa_u002e_0_u002e_0_ = _e5444;
            } else {
                let _e5516 = storage_0_4_[(_e5420 + 4u)];
                let _e5517 = bitcast<f32>(_e5516);
                let _e5522 = storage_0_4_[(_e5420 + 5u)];
                let _e5523 = bitcast<f32>(_e5522);
                let _e5528 = storage_0_4_[(_e5420 + 6u)];
                let _e5529 = bitcast<f32>(_e5528);
                let _e5534 = storage_0_4_[(_e5420 + 7u)];
                let _e5535 = bitcast<f32>(_e5534);
                let _e5542 = ((((_e5517 * _e5517) + (_e5523 * _e5523)) + (_e5529 * _e5529)) + (_e5535 * _e5535));
                if !((_e5542 >= 0.000000000001f)) {
                    sz_u002e_sroa_u002e_0_u002e_0_ = _e5494;
                    sy_u002e_sroa_u002e_0_u002e_0_ = _e5488;
                    sx_u002e_sroa_u002e_0_u002e_0_ = _e5482;
                    rw_u002e_sroa_u002e_0_u002e_0_ = _e5387;
                    rz_u002e_sroa_u002e_0_u002e_0_ = _e5381;
                    ry_u002e_sroa_u002e_0_u002e_0_ = _e5375;
                    rx_u002e_sroa_u002e_0_u002e_0_ = _e5369;
                    tz_u002e_sroa_u002e_0_u002e_0_ = _e5456;
                    ty_u002e_sroa_u002e_0_u002e_0_ = _e5450;
                    tx_u002e_sroa_u002e_0_u002e_0_ = _e5444;
                } else {
                    if !((abs(_e5542) <= 1e30f)) {
                        sz_u002e_sroa_u002e_0_u002e_0_ = _e5494;
                        sy_u002e_sroa_u002e_0_u002e_0_ = _e5488;
                        sx_u002e_sroa_u002e_0_u002e_0_ = _e5482;
                        rw_u002e_sroa_u002e_0_u002e_0_ = _e5387;
                        rz_u002e_sroa_u002e_0_u002e_0_ = _e5381;
                        ry_u002e_sroa_u002e_0_u002e_0_ = _e5375;
                        rx_u002e_sroa_u002e_0_u002e_0_ = _e5369;
                        tz_u002e_sroa_u002e_0_u002e_0_ = _e5456;
                        ty_u002e_sroa_u002e_0_u002e_0_ = _e5450;
                        tx_u002e_sroa_u002e_0_u002e_0_ = _e5444;
                    } else {
                        let _e5572 = (1f / sqrt(_e5542));
                        sz_u002e_sroa_u002e_0_u002e_0_ = _e5494;
                        sy_u002e_sroa_u002e_0_u002e_0_ = _e5488;
                        sx_u002e_sroa_u002e_0_u002e_0_ = _e5482;
                        rw_u002e_sroa_u002e_0_u002e_0_ = (_e5572 * _e5535);
                        rz_u002e_sroa_u002e_0_u002e_0_ = (_e5572 * _e5529);
                        ry_u002e_sroa_u002e_0_u002e_0_ = (_e5572 * _e5523);
                        rx_u002e_sroa_u002e_0_u002e_0_ = (_e5572 * _e5517);
                        tz_u002e_sroa_u002e_0_u002e_0_ = _e5456;
                        ty_u002e_sroa_u002e_0_u002e_0_ = _e5450;
                        tx_u002e_sroa_u002e_0_u002e_0_ = _e5444;
                    }
                }
            }
        }
        let _e5588 = sz_u002e_sroa_u002e_0_u002e_0_;
        let _e5590 = sy_u002e_sroa_u002e_0_u002e_0_;
        let _e5592 = sx_u002e_sroa_u002e_0_u002e_0_;
        let _e5594 = rw_u002e_sroa_u002e_0_u002e_0_;
        let _e5596 = rz_u002e_sroa_u002e_0_u002e_0_;
        let _e5598 = ry_u002e_sroa_u002e_0_u002e_0_;
        let _e5600 = rx_u002e_sroa_u002e_0_u002e_0_;
        let _e5602 = tz_u002e_sroa_u002e_0_u002e_0_;
        let _e5604 = ty_u002e_sroa_u002e_0_u002e_0_;
        let _e5606 = tx_u002e_sroa_u002e_0_u002e_0_;
        let _e5611 = storage_0_4_[(_e5342 + 6u)];
        if (_e5611 == 4294967295u) {
            psz_u002e_sroa_u002e_0_u002e_0_ = 1f;
            psy_u002e_sroa_u002e_0_u002e_0_ = 1f;
            psx_u002e_sroa_u002e_0_u002e_0_ = 1f;
            prw_u002e_sroa_u002e_0_u002e_0_ = 1f;
            prz_u002e_sroa_u002e_0_u002e_0_ = 0f;
            pry_u002e_sroa_u002e_0_u002e_0_ = 0f;
            prx_u002e_sroa_u002e_0_u002e_0_ = 0f;
            ptz_u002e_sroa_u002e_0_u002e_0_ = 0f;
            pty_u002e_sroa_u002e_0_u002e_0_ = 0f;
            ptx_u002e_sroa_u002e_0_u002e_0_ = 0f;
        } else {
            let _e5636 = ((_e5611 * 36u) + _e5177);
            let _e5641 = storage_0_4_[(_e5636 + 20u)];
            let _e5647 = storage_0_4_[(_e5636 + 21u)];
            let _e5653 = storage_0_4_[(_e5636 + 22u)];
            let _e5659 = storage_0_4_[(_e5636 + 24u)];
            let _e5665 = storage_0_4_[(_e5636 + 25u)];
            let _e5671 = storage_0_4_[(_e5636 + 26u)];
            let _e5677 = storage_0_4_[(_e5636 + 27u)];
            let _e5683 = storage_0_4_[(_e5636 + 28u)];
            let _e5689 = storage_0_4_[(_e5636 + 29u)];
            let _e5695 = storage_0_4_[(_e5636 + 30u)];
            psz_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5695);
            psy_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5689);
            psx_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5683);
            prw_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5677);
            prz_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5671);
            pry_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5665);
            prx_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5659);
            ptz_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5653);
            pty_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5647);
            ptx_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5641);
        }
        let _e5708 = psz_u002e_sroa_u002e_0_u002e_0_;
        let _e5710 = psy_u002e_sroa_u002e_0_u002e_0_;
        let _e5712 = psx_u002e_sroa_u002e_0_u002e_0_;
        let _e5714 = prw_u002e_sroa_u002e_0_u002e_0_;
        let _e5716 = prz_u002e_sroa_u002e_0_u002e_0_;
        let _e5718 = pry_u002e_sroa_u002e_0_u002e_0_;
        let _e5720 = prx_u002e_sroa_u002e_0_u002e_0_;
        let _e5722 = ptz_u002e_sroa_u002e_0_u002e_0_;
        let _e5724 = pty_u002e_sroa_u002e_0_u002e_0_;
        let _e5726 = ptx_u002e_sroa_u002e_0_u002e_0_;
        scaled[0u] = bitcast<u32>((_e5606 * _e5712));
        scaled[(0u + 1u)] = bitcast<u32>((_e5604 * _e5710));
        scaled[(0u + 2u)] = bitcast<u32>((_e5602 * _e5708));
        unnamed_1[0u] = bitcast<u32>(_e5720);
        unnamed_1[(0u + 1u)] = bitcast<u32>(_e5718);
        unnamed_1[(0u + 2u)] = bitcast<u32>(_e5716);
        unnamed_1[(0u + 3u)] = bitcast<u32>(_e5714);
        let _e5755 = unnamed_1[(0u + 3u)];
        let _e5756 = bitcast<f32>(_e5755);
        let _e5759 = unnamed_1[0u];
        let _e5760 = bitcast<f32>(_e5759);
        let _e5765 = unnamed_1[(0u + 1u)];
        let _e5766 = bitcast<f32>(_e5765);
        let _e5771 = unnamed_1[(0u + 2u)];
        let _e5772 = bitcast<f32>(_e5771);
        let _e5777 = ((_e5756 * _e5756) - dot(vec3<f32>(_e5760, _e5766, _e5772), vec3<f32>(_e5760, _e5766, _e5772)));
        let _e5780 = scaled[0u];
        let _e5781 = bitcast<f32>(_e5780);
        let _e5786 = scaled[(0u + 1u)];
        let _e5787 = bitcast<f32>(_e5786);
        let _e5792 = scaled[(0u + 2u)];
        let _e5793 = bitcast<f32>(_e5792);
        let _e5801 = (dot(vec3<f32>(_e5781, _e5787, _e5793), vec3<f32>(_e5760, _e5766, _e5772)) * 2f);
        let _e5821 = (_e5756 * 2f);
        rotated[0u] = bitcast<u32>(((_e5821 * cross(vec3<f32>(_e5760, _e5766, _e5772), vec3<f32>(_e5781, _e5787, _e5793)).x) + ((_e5777 * _e5781) + (_e5760 * _e5801))));
        rotated[(0u + 1u)] = bitcast<u32>((((_e5777 * _e5787) + (_e5766 * _e5801)) + (_e5821 * cross(vec3<f32>(_e5760, _e5766, _e5772), vec3<f32>(_e5781, _e5787, _e5793)).y)));
        rotated[(0u + 2u)] = bitcast<u32>((((_e5777 * _e5793) + (_e5772 * _e5801)) + (_e5821 * cross(vec3<f32>(_e5760, _e5766, _e5772), vec3<f32>(_e5781, _e5787, _e5793)).z)));
        let _e5843 = rotated[0u];
        let _e5845 = (_e5726 + bitcast<f32>(_e5843));
        let _e5848 = rotated[(0u + 1u)];
        let _e5850 = (_e5724 + bitcast<f32>(_e5848));
        let _e5853 = rotated[(0u + 2u)];
        let _e5855 = (_e5722 + bitcast<f32>(_e5853));
        let _e5856 = (_e5592 * _e5712);
        let _e5857 = (_e5590 * _e5710);
        let _e5858 = (_e5588 * _e5708);
        let _e5865 = (((_e5596 * _e5718) + ((_e5600 * _e5714) + (_e5594 * _e5720))) - (_e5598 * _e5716));
        let _e5872 = ((_e5600 * _e5716) + ((_e5594 * _e5718) + ((_e5598 * _e5714) - (_e5596 * _e5720))));
        let _e5879 = ((_e5594 * _e5716) + (((_e5596 * _e5714) + (_e5598 * _e5720)) - (_e5600 * _e5718)));
        let _e5886 = ((((_e5594 * _e5714) - (_e5600 * _e5720)) - (_e5598 * _e5718)) - (_e5596 * _e5716));
        let _e5893 = ((_e5886 * _e5886) + ((_e5879 * _e5879) + ((_e5865 * _e5865) + (_e5872 * _e5872))));
        if !((_e5893 >= 0.000000000001f)) {
            prw_u002e_sroa_u002e_0_u002e_1_ = _e5714;
            prz_u002e_sroa_u002e_0_u002e_1_ = _e5716;
            pry_u002e_sroa_u002e_0_u002e_1_ = _e5718;
            prx_u002e_sroa_u002e_0_u002e_1_ = _e5720;
        } else {
            if !((abs(_e5893) <= 1e30f)) {
                prw_u002e_sroa_u002e_0_u002e_1_ = _e5714;
                prz_u002e_sroa_u002e_0_u002e_1_ = _e5716;
                pry_u002e_sroa_u002e_0_u002e_1_ = _e5718;
                prx_u002e_sroa_u002e_0_u002e_1_ = _e5720;
            } else {
                let _e5911 = (1f / sqrt(_e5893));
                prw_u002e_sroa_u002e_0_u002e_1_ = (_e5886 * _e5911);
                prz_u002e_sroa_u002e_0_u002e_1_ = (_e5879 * _e5911);
                pry_u002e_sroa_u002e_0_u002e_1_ = (_e5872 * _e5911);
                prx_u002e_sroa_u002e_0_u002e_1_ = (_e5865 * _e5911);
            }
        }
        let _e5921 = prw_u002e_sroa_u002e_0_u002e_1_;
        let _e5923 = prz_u002e_sroa_u002e_0_u002e_1_;
        let _e5925 = pry_u002e_sroa_u002e_0_u002e_1_;
        let _e5927 = prx_u002e_sroa_u002e_0_u002e_1_;
        storage_0_4_[(_e5342 + 20u)] = bitcast<u32>(_e5845);
        storage_0_4_[(_e5342 + 21u)] = bitcast<u32>(_e5850);
        storage_0_4_[(_e5342 + 22u)] = bitcast<u32>(_e5855);
        storage_0_4_[(_e5342 + 24u)] = bitcast<u32>(_e5927);
        storage_0_4_[(_e5342 + 25u)] = bitcast<u32>(_e5925);
        storage_0_4_[(_e5342 + 26u)] = bitcast<u32>(_e5923);
        storage_0_4_[(_e5342 + 27u)] = bitcast<u32>(_e5921);
        storage_0_4_[(_e5342 + 28u)] = bitcast<u32>(_e5856);
        storage_0_4_[(_e5342 + 29u)] = bitcast<u32>(_e5857);
        storage_0_4_[(_e5342 + 30u)] = bitcast<u32>(_e5858);
        let _e5978 = (_e5927 + _e5927);
        let _e5979 = (_e5925 + _e5925);
        let _e5980 = (_e5923 + _e5923);
        let _e5981 = (_e5927 * _e5978);
        let _e5982 = (_e5927 * _e5979);
        let _e5983 = (_e5980 * _e5927);
        let _e5984 = (_e5925 * _e5979);
        let _e5985 = (_e5925 * _e5980);
        let _e5986 = (_e5923 * _e5980);
        let _e5987 = (_e5921 * _e5978);
        let _e5988 = (_e5921 * _e5979);
        let _e5989 = (_e5921 * _e5980);
        let _e6024 = storage_0_4_[(_e5342 + 4u)];
        let _e6029 = storage_0_4_[(_e5342 + 5u)];
        if (_e6029 == 0u) {
        } else {
            attach_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e6036 = attach_u002e_sroa_u002e_0_;
                let _e6039 = ((_e6024 + _e48) + (_e6036 * 20u));
                let _e6042 = storage_0_4_[_e6039];
                let _e6047 = storage_0_4_[(_e6039 + 2u)];
                let _e6049 = (_e6039 + 4u);
                let _e6052 = storage_0_4_[_e6049];
                let _e6054 = (_e6039 + 5u);
                let _e6057 = storage_0_4_[_e6054];
                let _e6059 = (_e6039 + 6u);
                let _e6062 = storage_0_4_[_e6059];
                let _e6064 = (_e6039 + 7u);
                let _e6067 = storage_0_4_[_e6064];
                let _e6069 = (_e6039 + 8u);
                let _e6072 = storage_0_4_[_e6069];
                let _e6074 = (_e6039 + 9u);
                let _e6077 = storage_0_4_[_e6074];
                let _e6079 = (_e6039 + 10u);
                let _e6082 = storage_0_4_[_e6079];
                let _e6084 = (_e6039 + 11u);
                let _e6087 = storage_0_4_[_e6084];
                let _e6089 = (_e6039 + 12u);
                let _e6092 = storage_0_4_[_e6089];
                let _e6094 = (_e6039 + 13u);
                let _e6097 = storage_0_4_[_e6094];
                let _e6099 = (_e6039 + 14u);
                let _e6102 = storage_0_4_[_e6099];
                let _e6104 = (_e6039 + 15u);
                let _e6107 = storage_0_4_[_e6104];
                let _e6109 = (_e6039 + 16u);
                let _e6112 = storage_0_4_[_e6109];
                let _e6114 = (_e6039 + 17u);
                let _e6117 = storage_0_4_[_e6114];
                let _e6119 = (_e6039 + 18u);
                let _e6122 = storage_0_4_[_e6119];
                let _e6124 = (_e6039 + 19u);
                let _e6127 = storage_0_4_[_e6124];
                _184_[0u] = _e6052;
                _184_[(0u + 1u)] = _e6057;
                _184_[(0u + 2u)] = _e6062;
                _184_[(0u + 3u)] = _e6067;
                _184_[(0u + 4u)] = _e6072;
                _184_[(0u + 5u)] = _e6077;
                _184_[(0u + 6u)] = _e6082;
                _184_[(0u + 7u)] = _e6087;
                _184_[(0u + 8u)] = _e6092;
                _184_[(0u + 9u)] = _e6097;
                _184_[(0u + 10u)] = _e6102;
                _184_[(0u + 11u)] = _e6107;
                _184_[(0u + 12u)] = _e6112;
                _184_[(0u + 13u)] = _e6117;
                _184_[(0u + 14u)] = _e6122;
                _184_[(0u + 15u)] = _e6127;
                unnamed[0u] = bitcast<u32>((_e5856 * (1f - (_e5986 + _e5984))));
                unnamed[(0u + 1u)] = bitcast<u32>((_e5856 * (_e5989 + _e5982)));
                unnamed[(0u + 2u)] = bitcast<u32>((_e5856 * (_e5983 - _e5988)));
                unnamed[(0u + 3u)] = bitcast<u32>((_e5856 * 0f));
                unnamed[(0u + 4u)] = bitcast<u32>((_e5857 * (_e5982 - _e5989)));
                unnamed[(0u + 5u)] = bitcast<u32>((_e5857 * (1f - (_e5986 + _e5981))));
                unnamed[(0u + 6u)] = bitcast<u32>((_e5857 * (_e5985 + _e5987)));
                unnamed[(0u + 7u)] = bitcast<u32>((_e5857 * 0f));
                unnamed[(0u + 8u)] = bitcast<u32>((_e5858 * (_e5983 + _e5988)));
                unnamed[(0u + 9u)] = bitcast<u32>((_e5858 * (_e5985 - _e5987)));
                unnamed[(0u + 10u)] = bitcast<u32>((_e5858 * (1f - (_e5984 + _e5981))));
                unnamed[(0u + 11u)] = bitcast<u32>((_e5858 * 0f));
                unnamed[(0u + 12u)] = bitcast<u32>(_e5845);
                unnamed[(0u + 13u)] = bitcast<u32>(_e5850);
                unnamed[(0u + 14u)] = bitcast<u32>(_e5855);
                unnamed[(0u + 15u)] = bitcast<u32>(1f);
                let _e6211 = unnamed[0u];
                let _e6212 = bitcast<f32>(_e6211);
                let _e6217 = unnamed[(0u + 1u)];
                let _e6218 = bitcast<f32>(_e6217);
                let _e6223 = unnamed[(0u + 2u)];
                let _e6224 = bitcast<f32>(_e6223);
                let _e6229 = unnamed[(0u + 3u)];
                let _e6230 = bitcast<f32>(_e6229);
                let _e6235 = unnamed[(0u + 4u)];
                let _e6236 = bitcast<f32>(_e6235);
                let _e6241 = unnamed[(0u + 5u)];
                let _e6242 = bitcast<f32>(_e6241);
                let _e6247 = unnamed[(0u + 6u)];
                let _e6248 = bitcast<f32>(_e6247);
                let _e6253 = unnamed[(0u + 7u)];
                let _e6254 = bitcast<f32>(_e6253);
                let _e6259 = unnamed[(0u + 8u)];
                let _e6260 = bitcast<f32>(_e6259);
                let _e6265 = unnamed[(0u + 9u)];
                let _e6266 = bitcast<f32>(_e6265);
                let _e6271 = unnamed[(0u + 10u)];
                let _e6272 = bitcast<f32>(_e6271);
                let _e6277 = unnamed[(0u + 11u)];
                let _e6278 = bitcast<f32>(_e6277);
                let _e6283 = unnamed[(0u + 12u)];
                let _e6284 = bitcast<f32>(_e6283);
                let _e6289 = unnamed[(0u + 13u)];
                let _e6290 = bitcast<f32>(_e6289);
                let _e6295 = unnamed[(0u + 14u)];
                let _e6296 = bitcast<f32>(_e6295);
                let _e6301 = unnamed[(0u + 15u)];
                let _e6302 = bitcast<f32>(_e6301);
                let _e6305 = _184_[0u];
                let _e6306 = bitcast<f32>(_e6305);
                let _e6312 = _184_[(0u + 1u)];
                let _e6313 = bitcast<f32>(_e6312);
                let _e6320 = _184_[(0u + 2u)];
                let _e6321 = bitcast<f32>(_e6320);
                let _e6328 = _184_[(0u + 3u)];
                let _e6329 = bitcast<f32>(_e6328);
                let _e6357 = _184_[(0u + 4u)];
                let _e6358 = bitcast<f32>(_e6357);
                let _e6363 = _184_[(0u + 5u)];
                let _e6364 = bitcast<f32>(_e6363);
                let _e6369 = _184_[(0u + 6u)];
                let _e6370 = bitcast<f32>(_e6369);
                let _e6375 = _184_[(0u + 7u)];
                let _e6376 = bitcast<f32>(_e6375);
                let _e6409 = _184_[(0u + 8u)];
                let _e6410 = bitcast<f32>(_e6409);
                let _e6415 = _184_[(0u + 9u)];
                let _e6416 = bitcast<f32>(_e6415);
                let _e6421 = _184_[(0u + 10u)];
                let _e6422 = bitcast<f32>(_e6421);
                let _e6427 = _184_[(0u + 11u)];
                let _e6428 = bitcast<f32>(_e6427);
                let _e6461 = _184_[(0u + 12u)];
                let _e6462 = bitcast<f32>(_e6461);
                let _e6467 = _184_[(0u + 13u)];
                let _e6468 = bitcast<f32>(_e6467);
                let _e6473 = _184_[(0u + 14u)];
                let _e6474 = bitcast<f32>(_e6473);
                let _e6479 = _184_[(0u + 15u)];
                let _e6480 = bitcast<f32>(_e6479);
                object[0u] = bitcast<u32>(((((_e6212 * _e6306) + (_e6236 * _e6313)) + (_e6260 * _e6321)) + (_e6284 * _e6329)));
                object[(0u + 1u)] = bitcast<u32>(((((_e6218 * _e6306) + (_e6242 * _e6313)) + (_e6266 * _e6321)) + (_e6290 * _e6329)));
                object[(0u + 2u)] = bitcast<u32>(((((_e6224 * _e6306) + (_e6248 * _e6313)) + (_e6272 * _e6321)) + (_e6296 * _e6329)));
                object[(0u + 3u)] = bitcast<u32>(((((_e6230 * _e6306) + (_e6254 * _e6313)) + (_e6278 * _e6321)) + (_e6302 * _e6329)));
                object[(0u + 4u)] = bitcast<u32>(((((_e6212 * _e6358) + (_e6236 * _e6364)) + (_e6260 * _e6370)) + (_e6284 * _e6376)));
                object[(0u + 5u)] = bitcast<u32>(((((_e6218 * _e6358) + (_e6242 * _e6364)) + (_e6266 * _e6370)) + (_e6290 * _e6376)));
                object[(0u + 6u)] = bitcast<u32>(((((_e6224 * _e6358) + (_e6248 * _e6364)) + (_e6272 * _e6370)) + (_e6296 * _e6376)));
                object[(0u + 7u)] = bitcast<u32>(((((_e6230 * _e6358) + (_e6254 * _e6364)) + (_e6278 * _e6370)) + (_e6302 * _e6376)));
                object[(0u + 8u)] = bitcast<u32>(((((_e6212 * _e6410) + (_e6236 * _e6416)) + (_e6260 * _e6422)) + (_e6284 * _e6428)));
                object[(0u + 9u)] = bitcast<u32>(((((_e6218 * _e6410) + (_e6242 * _e6416)) + (_e6266 * _e6422)) + (_e6290 * _e6428)));
                object[(0u + 10u)] = bitcast<u32>(((((_e6224 * _e6410) + (_e6248 * _e6416)) + (_e6272 * _e6422)) + (_e6296 * _e6428)));
                object[(0u + 11u)] = bitcast<u32>(((((_e6230 * _e6410) + (_e6254 * _e6416)) + (_e6278 * _e6422)) + (_e6302 * _e6428)));
                object[(0u + 12u)] = bitcast<u32>(((((_e6212 * _e6462) + (_e6236 * _e6468)) + (_e6260 * _e6474)) + (_e6284 * _e6480)));
                object[(0u + 13u)] = bitcast<u32>(((((_e6218 * _e6462) + (_e6242 * _e6468)) + (_e6266 * _e6474)) + (_e6290 * _e6480)));
                object[(0u + 14u)] = bitcast<u32>(((((_e6224 * _e6462) + (_e6248 * _e6468)) + (_e6272 * _e6474)) + (_e6296 * _e6480)));
                object[(0u + 15u)] = bitcast<u32>(((((_e6230 * _e6462) + (_e6254 * _e6468)) + (_e6278 * _e6474)) + (_e6302 * _e6480)));
                if (_e6047 == 0u) {
                    let _e6590 = (_e6042 * 52u);
                    let _e6593 = object[(0u + 15u)];
                    let _e6596 = object[(0u + 14u)];
                    let _e6599 = object[(0u + 13u)];
                    let _e6602 = object[_e5257];
                    let _e6605 = object[(0u + 11u)];
                    let _e6608 = object[(0u + 10u)];
                    let _e6611 = object[(0u + 9u)];
                    let _e6614 = object[_e5255];
                    let _e6617 = object[(0u + 7u)];
                    let _e6620 = object[(0u + 6u)];
                    let _e6623 = object[(0u + 5u)];
                    let _e6626 = object[_e5253];
                    let _e6629 = object[(0u + 3u)];
                    let _e6632 = object[(0u + 2u)];
                    let _e6635 = object[(0u + 1u)];
                    let _e6638 = object[0u];
                    storage_0_7_[_e6590] = _e6638;
                    storage_0_7_[(_e6590 | 1u)] = _e6635;
                    storage_0_7_[(_e6590 | 2u)] = _e6632;
                    storage_0_7_[(_e6590 | 3u)] = _e6629;
                    let _e6654 = (_e6590 + 4u);
                    storage_0_7_[_e6654] = _e6626;
                    storage_0_7_[(_e6654 | 1u)] = _e6623;
                    storage_0_7_[(_e6654 | 2u)] = _e6620;
                    storage_0_7_[(_e6654 | 3u)] = _e6617;
                    let _e6670 = (_e6590 + 8u);
                    storage_0_7_[_e6670] = _e6614;
                    storage_0_7_[(_e6670 | 1u)] = _e6611;
                    storage_0_7_[(_e6670 | 2u)] = _e6608;
                    storage_0_7_[(_e6670 | 3u)] = _e6605;
                    let _e6686 = (_e6590 + 12u);
                    storage_0_7_[_e6686] = _e6602;
                    storage_0_7_[(_e6686 | 1u)] = _e6599;
                    storage_0_7_[(_e6686 | 2u)] = _e6596;
                    storage_0_7_[(_e6686 | 3u)] = _e6593;
                    let _e6703 = object[0u];
                    let _e6704 = bitcast<f32>(_e6703);
                    let _e6709 = object[(0u + 1u)];
                    let _e6710 = bitcast<f32>(_e6709);
                    let _e6715 = object[(0u + 2u)];
                    let _e6716 = bitcast<f32>(_e6715);
                    let _e6721 = object[(0u + 4u)];
                    let _e6722 = bitcast<f32>(_e6721);
                    let _e6727 = object[(0u + 5u)];
                    let _e6728 = bitcast<f32>(_e6727);
                    let _e6733 = object[(0u + 6u)];
                    let _e6734 = bitcast<f32>(_e6733);
                    let _e6739 = object[(0u + 8u)];
                    let _e6740 = bitcast<f32>(_e6739);
                    let _e6745 = object[(0u + 9u)];
                    let _e6746 = bitcast<f32>(_e6745);
                    let _e6751 = object[(0u + 10u)];
                    let _e6752 = bitcast<f32>(_e6751);
                    let _e6767 = dot(vec3<f32>(cross(vec3<f32>(_e6704, _e6710, _e6716), vec3<f32>(_e6722, _e6728, _e6734)).x, cross(vec3<f32>(_e6704, _e6710, _e6716), vec3<f32>(_e6722, _e6728, _e6734)).y, cross(vec3<f32>(_e6704, _e6710, _e6716), vec3<f32>(_e6722, _e6728, _e6734)).z), vec3<f32>(_e6740, _e6746, _e6752));
                    let _e6780 = select((1f / _e6767), 0f, (!((abs(_e6767) <= 1e30f)) | !((abs(_e6767) >= 0.000000000001f))));
                    if (_e6780 == 0f) {
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_zz_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_zy_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_zx_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_yz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_yy_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_yx_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_xz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_xy_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_xx_u002e_sroa_u002e_0_u002e_0_ = 1f;
                    } else {
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_zz_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e6704, _e6710, _e6716), vec3<f32>(_e6722, _e6728, _e6734)).z * _e6780);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_zy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e6704, _e6710, _e6716), vec3<f32>(_e6722, _e6728, _e6734)).y * _e6780);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_zx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e6704, _e6710, _e6716), vec3<f32>(_e6722, _e6728, _e6734)).x * _e6780);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_yz_u002e_sroa_u002e_0_u002e_0_ = (_e6780 * cross(vec3<f32>(_e6740, _e6746, _e6752), vec3<f32>(_e6704, _e6710, _e6716)).z);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_yy_u002e_sroa_u002e_0_u002e_0_ = (_e6780 * cross(vec3<f32>(_e6740, _e6746, _e6752), vec3<f32>(_e6704, _e6710, _e6716)).y);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_yx_u002e_sroa_u002e_0_u002e_0_ = (_e6780 * cross(vec3<f32>(_e6740, _e6746, _e6752), vec3<f32>(_e6704, _e6710, _e6716)).x);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_xz_u002e_sroa_u002e_0_u002e_0_ = (_e6780 * cross(vec3<f32>(_e6722, _e6728, _e6734), vec3<f32>(_e6740, _e6746, _e6752)).z);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_xy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e6722, _e6728, _e6734), vec3<f32>(_e6740, _e6746, _e6752)).y * _e6780);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_xx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e6722, _e6728, _e6734), vec3<f32>(_e6740, _e6746, _e6752)).x * _e6780);
                    }
                    let _e6844 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_zz_u002e_sroa_u002e_0_u002e_0_;
                    let _e6846 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_zy_u002e_sroa_u002e_0_u002e_0_;
                    let _e6848 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_zx_u002e_sroa_u002e_0_u002e_0_;
                    let _e6850 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_yz_u002e_sroa_u002e_0_u002e_0_;
                    let _e6852 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_yy_u002e_sroa_u002e_0_u002e_0_;
                    let _e6854 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_yx_u002e_sroa_u002e_0_u002e_0_;
                    let _e6856 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_xz_u002e_sroa_u002e_0_u002e_0_;
                    let _e6858 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_xy_u002e_sroa_u002e_0_u002e_0_;
                    let _e6860 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_49_u002e_xx_u002e_sroa_u002e_0_u002e_0_;
                    _192_[0u] = bitcast<u32>(_e6860);
                    _192_[(0u + 1u)] = bitcast<u32>(_e6858);
                    _192_[(0u + 2u)] = bitcast<u32>(_e6856);
                    _192_[(0u + 3u)] = bitcast<u32>(0f);
                    _192_[(0u + 4u)] = bitcast<u32>(_e6854);
                    _192_[(0u + 5u)] = bitcast<u32>(_e6852);
                    _192_[(0u + 6u)] = bitcast<u32>(_e6850);
                    _192_[(0u + 7u)] = bitcast<u32>(0f);
                    _192_[(0u + 8u)] = bitcast<u32>(_e6848);
                    _192_[(0u + 9u)] = bitcast<u32>(_e6846);
                    _192_[(0u + 10u)] = bitcast<u32>(_e6844);
                    let _e6917 = (0u + 11u);
                    _192_[_e6917] = 0u;
                    _192_[(_e6917 + 1u)] = 0u;
                    _192_[(_e6917 + 2u)] = 0u;
                    _192_[(_e6917 + 3u)] = 0u;
                    _192_[(0u + 15u)] = bitcast<u32>(1f);
                    let _e6941 = _192_[(0u + 3u)];
                    let _e6944 = _192_[(0u + 2u)];
                    let _e6947 = _192_[(0u + 1u)];
                    let _e6950 = _192_[0u];
                    let _e6953 = _192_[(0u + 15u)];
                    let _e6956 = _192_[(0u + 14u)];
                    let _e6959 = _192_[(0u + 13u)];
                    let _e6962 = _192_[(0u + 12u)];
                    let _e6965 = _192_[(0u + 11u)];
                    let _e6968 = _192_[(0u + 10u)];
                    let _e6971 = _192_[(0u + 9u)];
                    let _e6974 = _192_[(0u + 8u)];
                    let _e6977 = _192_[(0u + 7u)];
                    let _e6980 = _192_[(0u + 6u)];
                    let _e6983 = _192_[(0u + 5u)];
                    let _e6986 = _192_[(0u + 4u)];
                    let _e6988 = (_e6590 + 16u);
                    storage_0_7_[_e6988] = _e6950;
                    storage_0_7_[(_e6988 | 1u)] = _e6947;
                    storage_0_7_[(_e6988 | 2u)] = _e6944;
                    storage_0_7_[(_e6988 | 3u)] = _e6941;
                    let _e7004 = (_e6590 + 20u);
                    storage_0_7_[_e7004] = _e6986;
                    storage_0_7_[(_e7004 | 1u)] = _e6983;
                    storage_0_7_[(_e7004 | 2u)] = _e6980;
                    storage_0_7_[(_e7004 | 3u)] = _e6977;
                    let _e7020 = (_e6590 + 24u);
                    storage_0_7_[_e7020] = _e6974;
                    storage_0_7_[(_e7020 | 1u)] = _e6971;
                    storage_0_7_[(_e7020 | 2u)] = _e6968;
                    storage_0_7_[(_e7020 | 3u)] = _e6965;
                    let _e7036 = (_e6590 + 28u);
                    storage_0_7_[_e7036] = _e6962;
                    storage_0_7_[(_e7036 | 1u)] = _e6959;
                    storage_0_7_[(_e7036 | 2u)] = _e6956;
                    storage_0_7_[(_e7036 | 3u)] = _e6953;
                } else {
                    let _e7053 = object[(0u + 3u)];
                    let _e7056 = object[(0u + 2u)];
                    let _e7059 = object[(0u + 1u)];
                    let _e7062 = object[0u];
                    let _e7065 = object[(0u + 15u)];
                    let _e7068 = object[(0u + 14u)];
                    let _e7071 = object[(0u + 13u)];
                    let _e7074 = object[_e5257];
                    let _e7077 = object[(0u + 11u)];
                    let _e7080 = object[(0u + 10u)];
                    let _e7083 = object[(0u + 9u)];
                    let _e7086 = object[_e5255];
                    let _e7089 = object[(0u + 7u)];
                    let _e7092 = object[(0u + 6u)];
                    let _e7095 = object[(0u + 5u)];
                    let _e7098 = object[_e5253];
                    storage_0_4_[_e6049] = _e7062;
                    storage_0_4_[_e6054] = _e7059;
                    storage_0_4_[_e6059] = _e7056;
                    storage_0_4_[_e6064] = _e7053;
                    storage_0_4_[_e6069] = _e7098;
                    storage_0_4_[_e6074] = _e7095;
                    storage_0_4_[_e6079] = _e7092;
                    storage_0_4_[_e6084] = _e7089;
                    storage_0_4_[_e6089] = _e7086;
                    storage_0_4_[_e6094] = _e7083;
                    storage_0_4_[_e6099] = _e7080;
                    storage_0_4_[_e6104] = _e7077;
                    storage_0_4_[_e6109] = _e7074;
                    storage_0_4_[_e6114] = _e7071;
                    storage_0_4_[_e6119] = _e7068;
                    storage_0_4_[_e6124] = _e7065;
                }
                let _e7132 = (_e6036 + 1u);
                if (_e7132 == _e6029) {
                    break;
                } else {
                    attach_u002e_sroa_u002e_0_ = _e7132;
                    continue;
                }
            }
        }
        let _e7146 = (_e5339 + 1u);
        if (_e7146 == _e5174) {
            break;
        } else {
            index_u002e_sroa_u002e_0_ = _e7146;
            continue;
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_attach(@builtin(global_invocation_id) global_invocation_id_1: vec3<u32>) {
    var _57_: array<u32, 16>;
    var _64_: array<u32, 16>;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_xx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_xy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_xz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_yx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_yy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_yz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_zx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_zy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_zz_u002e_sroa_u002e_0_u002e_0_: f32;
    var attach_u002e_sroa_u002e_0_1: u32;
    var index_u002e_sroa_u002e_0_1: u32;
    var joint_u002e_sroa_u002e_0_3: u32;
    var patched: array<u32, 16>;
    var unnamed_3: array<u32, 16>;

    if (global_invocation_id_1.x < (arrayLength((&storage_0_0_)) >> 5u)) {
    } else {
        return;
    }
    let _e12 = (global_invocation_id_1.x << 5u);
    let _e17 = storage_0_0_[(_e12 | 29u)];
    let _e22 = storage_0_0_[(_e12 | 30u)];
    let _e27 = storage_0_0_[(_e12 | 18u)];
    if (_e22 == 0u) {
        return;
    }
    index_u002e_sroa_u002e_0_1 = 0u;
    loop {
        let _e154 = index_u002e_sroa_u002e_0_1;
        let _e157 = ((_e27 + _e17) + (_e154 * 36u));
        let _e162 = storage_0_4_[(_e157 + 4u)];
        let _e167 = storage_0_4_[(_e157 + 5u)];
        if (_e167 == 0u) {
        } else {
            attach_u002e_sroa_u002e_0_1 = 0u;
            loop {
                let _e174 = attach_u002e_sroa_u002e_0_1;
                let _e177 = ((_e162 + _e27) + (_e174 * 20u));
                let _e182 = storage_0_4_[(_e177 + 2u)];
                if (_e182 == 0u) {
                } else {
                    let _e189 = storage_0_4_[(_e177 + 1u)];
                    let _e194 = storage_0_4_[(_e177 + 4u)];
                    let _e199 = storage_0_4_[(_e177 + 5u)];
                    let _e204 = storage_0_4_[(_e177 + 6u)];
                    let _e209 = storage_0_4_[(_e177 + 7u)];
                    let _e214 = storage_0_4_[(_e177 + 8u)];
                    let _e219 = storage_0_4_[(_e177 + 9u)];
                    let _e224 = storage_0_4_[(_e177 + 10u)];
                    let _e229 = storage_0_4_[(_e177 + 11u)];
                    let _e234 = storage_0_4_[(_e177 + 12u)];
                    let _e239 = storage_0_4_[(_e177 + 13u)];
                    let _e244 = storage_0_4_[(_e177 + 14u)];
                    let _e249 = storage_0_4_[(_e177 + 15u)];
                    let _e254 = storage_0_4_[(_e177 + 16u)];
                    let _e259 = storage_0_4_[(_e177 + 17u)];
                    let _e264 = storage_0_4_[(_e177 + 18u)];
                    let _e269 = storage_0_4_[(_e177 + 19u)];
                    joint_u002e_sroa_u002e_0_3 = 0u;
                    loop {
                        let _e275 = joint_u002e_sroa_u002e_0_3;
                        let _e278 = ((_e275 << 5u) + (_e189 << 12u));
                        let _e281 = storage_0_5_[_e278];
                        let _e286 = storage_0_5_[(_e278 | 1u)];
                        let _e291 = storage_0_5_[(_e278 | 2u)];
                        let _e296 = storage_0_5_[(_e278 | 3u)];
                        let _e301 = storage_0_5_[(_e278 | 4u)];
                        let _e306 = storage_0_5_[(_e278 | 5u)];
                        let _e311 = storage_0_5_[(_e278 | 6u)];
                        let _e316 = storage_0_5_[(_e278 | 7u)];
                        let _e321 = storage_0_5_[(_e278 | 8u)];
                        let _e326 = storage_0_5_[(_e278 | 9u)];
                        let _e331 = storage_0_5_[(_e278 | 10u)];
                        let _e336 = storage_0_5_[(_e278 | 11u)];
                        let _e341 = storage_0_5_[(_e278 | 12u)];
                        let _e346 = storage_0_5_[(_e278 | 13u)];
                        let _e351 = storage_0_5_[(_e278 | 14u)];
                        let _e356 = storage_0_5_[(_e278 | 15u)];
                        _57_[0u] = _e281;
                        _57_[(0u + 1u)] = _e286;
                        _57_[(0u + 2u)] = _e291;
                        _57_[(0u + 3u)] = _e296;
                        _57_[(0u + 4u)] = _e301;
                        _57_[(0u + 5u)] = _e306;
                        _57_[(0u + 6u)] = _e311;
                        _57_[(0u + 7u)] = _e316;
                        _57_[(0u + 8u)] = _e321;
                        _57_[(0u + 9u)] = _e326;
                        _57_[(0u + 10u)] = _e331;
                        _57_[(0u + 11u)] = _e336;
                        _57_[(0u + 12u)] = _e341;
                        _57_[(0u + 13u)] = _e346;
                        _57_[(0u + 14u)] = _e351;
                        _57_[(0u + 15u)] = _e356;
                        unnamed_3[0u] = _e194;
                        unnamed_3[(0u + 1u)] = _e199;
                        unnamed_3[(0u + 2u)] = _e204;
                        unnamed_3[(0u + 3u)] = _e209;
                        unnamed_3[(0u + 4u)] = _e214;
                        unnamed_3[(0u + 5u)] = _e219;
                        unnamed_3[(0u + 6u)] = _e224;
                        unnamed_3[(0u + 7u)] = _e229;
                        unnamed_3[(0u + 8u)] = _e234;
                        unnamed_3[(0u + 9u)] = _e239;
                        unnamed_3[(0u + 10u)] = _e244;
                        unnamed_3[(0u + 11u)] = _e249;
                        unnamed_3[(0u + 12u)] = _e254;
                        unnamed_3[(0u + 13u)] = _e259;
                        unnamed_3[(0u + 14u)] = _e264;
                        unnamed_3[(0u + 15u)] = _e269;
                        let _e423 = unnamed_3[0u];
                        let _e424 = bitcast<f32>(_e423);
                        let _e429 = unnamed_3[(0u + 1u)];
                        let _e430 = bitcast<f32>(_e429);
                        let _e435 = unnamed_3[(0u + 2u)];
                        let _e436 = bitcast<f32>(_e435);
                        let _e441 = unnamed_3[(0u + 3u)];
                        let _e442 = bitcast<f32>(_e441);
                        let _e447 = unnamed_3[(0u + 4u)];
                        let _e448 = bitcast<f32>(_e447);
                        let _e453 = unnamed_3[(0u + 5u)];
                        let _e454 = bitcast<f32>(_e453);
                        let _e459 = unnamed_3[(0u + 6u)];
                        let _e460 = bitcast<f32>(_e459);
                        let _e465 = unnamed_3[(0u + 7u)];
                        let _e466 = bitcast<f32>(_e465);
                        let _e471 = unnamed_3[(0u + 8u)];
                        let _e472 = bitcast<f32>(_e471);
                        let _e477 = unnamed_3[(0u + 9u)];
                        let _e478 = bitcast<f32>(_e477);
                        let _e483 = unnamed_3[(0u + 10u)];
                        let _e484 = bitcast<f32>(_e483);
                        let _e489 = unnamed_3[(0u + 11u)];
                        let _e490 = bitcast<f32>(_e489);
                        let _e495 = unnamed_3[(0u + 12u)];
                        let _e496 = bitcast<f32>(_e495);
                        let _e501 = unnamed_3[(0u + 13u)];
                        let _e502 = bitcast<f32>(_e501);
                        let _e507 = unnamed_3[(0u + 14u)];
                        let _e508 = bitcast<f32>(_e507);
                        let _e513 = unnamed_3[(0u + 15u)];
                        let _e514 = bitcast<f32>(_e513);
                        let _e517 = _57_[0u];
                        let _e518 = bitcast<f32>(_e517);
                        let _e524 = _57_[(0u + 1u)];
                        let _e525 = bitcast<f32>(_e524);
                        let _e532 = _57_[(0u + 2u)];
                        let _e533 = bitcast<f32>(_e532);
                        let _e540 = _57_[(0u + 3u)];
                        let _e541 = bitcast<f32>(_e540);
                        let _e569 = _57_[(0u + 4u)];
                        let _e570 = bitcast<f32>(_e569);
                        let _e575 = _57_[(0u + 5u)];
                        let _e576 = bitcast<f32>(_e575);
                        let _e581 = _57_[(0u + 6u)];
                        let _e582 = bitcast<f32>(_e581);
                        let _e587 = _57_[(0u + 7u)];
                        let _e588 = bitcast<f32>(_e587);
                        let _e621 = _57_[(0u + 8u)];
                        let _e622 = bitcast<f32>(_e621);
                        let _e627 = _57_[(0u + 9u)];
                        let _e628 = bitcast<f32>(_e627);
                        let _e633 = _57_[(0u + 10u)];
                        let _e634 = bitcast<f32>(_e633);
                        let _e639 = _57_[(0u + 11u)];
                        let _e640 = bitcast<f32>(_e639);
                        let _e673 = _57_[(0u + 12u)];
                        let _e674 = bitcast<f32>(_e673);
                        let _e679 = _57_[(0u + 13u)];
                        let _e680 = bitcast<f32>(_e679);
                        let _e685 = _57_[(0u + 14u)];
                        let _e686 = bitcast<f32>(_e685);
                        let _e691 = _57_[(0u + 15u)];
                        let _e692 = bitcast<f32>(_e691);
                        patched[0u] = bitcast<u32>(((((_e424 * _e518) + (_e448 * _e525)) + (_e472 * _e533)) + (_e496 * _e541)));
                        patched[(0u + 1u)] = bitcast<u32>(((((_e430 * _e518) + (_e454 * _e525)) + (_e478 * _e533)) + (_e502 * _e541)));
                        patched[(0u + 2u)] = bitcast<u32>(((((_e436 * _e518) + (_e460 * _e525)) + (_e484 * _e533)) + (_e508 * _e541)));
                        patched[(0u + 3u)] = bitcast<u32>(((((_e442 * _e518) + (_e466 * _e525)) + (_e490 * _e533)) + (_e514 * _e541)));
                        patched[(0u + 4u)] = bitcast<u32>(((((_e424 * _e570) + (_e448 * _e576)) + (_e472 * _e582)) + (_e496 * _e588)));
                        patched[(0u + 5u)] = bitcast<u32>(((((_e430 * _e570) + (_e454 * _e576)) + (_e478 * _e582)) + (_e502 * _e588)));
                        patched[(0u + 6u)] = bitcast<u32>(((((_e436 * _e570) + (_e460 * _e576)) + (_e484 * _e582)) + (_e508 * _e588)));
                        patched[(0u + 7u)] = bitcast<u32>(((((_e442 * _e570) + (_e466 * _e576)) + (_e490 * _e582)) + (_e514 * _e588)));
                        patched[(0u + 8u)] = bitcast<u32>(((((_e424 * _e622) + (_e448 * _e628)) + (_e472 * _e634)) + (_e496 * _e640)));
                        patched[(0u + 9u)] = bitcast<u32>(((((_e430 * _e622) + (_e454 * _e628)) + (_e478 * _e634)) + (_e502 * _e640)));
                        patched[(0u + 10u)] = bitcast<u32>(((((_e436 * _e622) + (_e460 * _e628)) + (_e484 * _e634)) + (_e508 * _e640)));
                        patched[(0u + 11u)] = bitcast<u32>(((((_e442 * _e622) + (_e466 * _e628)) + (_e490 * _e634)) + (_e514 * _e640)));
                        patched[(0u + 12u)] = bitcast<u32>(((((_e424 * _e674) + (_e448 * _e680)) + (_e472 * _e686)) + (_e496 * _e692)));
                        patched[(0u + 13u)] = bitcast<u32>(((((_e430 * _e674) + (_e454 * _e680)) + (_e478 * _e686)) + (_e502 * _e692)));
                        patched[(0u + 14u)] = bitcast<u32>(((((_e436 * _e674) + (_e460 * _e680)) + (_e484 * _e686)) + (_e508 * _e692)));
                        patched[(0u + 15u)] = bitcast<u32>(((((_e442 * _e674) + (_e466 * _e680)) + (_e490 * _e686)) + (_e514 * _e692)));
                        let _e801 = patched[(0u + 15u)];
                        let _e804 = patched[(0u + 14u)];
                        let _e807 = patched[(0u + 13u)];
                        let _e810 = patched[(0u + 12u)];
                        let _e813 = patched[(0u + 11u)];
                        let _e816 = patched[(0u + 10u)];
                        let _e819 = patched[(0u + 9u)];
                        let _e822 = patched[(0u + 8u)];
                        let _e825 = patched[(0u + 7u)];
                        let _e828 = patched[(0u + 6u)];
                        let _e831 = patched[(0u + 5u)];
                        let _e834 = patched[(0u + 4u)];
                        let _e837 = patched[(0u + 3u)];
                        let _e840 = patched[(0u + 2u)];
                        let _e843 = patched[(0u + 1u)];
                        let _e846 = patched[0u];
                        storage_0_5_[_e278] = _e846;
                        storage_0_5_[(_e278 | 1u)] = _e843;
                        storage_0_5_[(_e278 | 2u)] = _e840;
                        storage_0_5_[(_e278 | 3u)] = _e837;
                        storage_0_5_[(_e278 | 4u)] = _e834;
                        storage_0_5_[(_e278 | 5u)] = _e831;
                        storage_0_5_[(_e278 | 6u)] = _e828;
                        storage_0_5_[(_e278 | 7u)] = _e825;
                        storage_0_5_[(_e278 | 8u)] = _e822;
                        storage_0_5_[(_e278 | 9u)] = _e819;
                        storage_0_5_[(_e278 | 10u)] = _e816;
                        storage_0_5_[(_e278 | 11u)] = _e813;
                        storage_0_5_[(_e278 | 12u)] = _e810;
                        storage_0_5_[(_e278 | 13u)] = _e807;
                        storage_0_5_[(_e278 | 14u)] = _e804;
                        storage_0_5_[(_e278 | 15u)] = _e801;
                        let _e911 = patched[0u];
                        let _e912 = bitcast<f32>(_e911);
                        let _e917 = patched[(0u + 1u)];
                        let _e918 = bitcast<f32>(_e917);
                        let _e923 = patched[(0u + 2u)];
                        let _e924 = bitcast<f32>(_e923);
                        let _e929 = patched[(0u + 4u)];
                        let _e930 = bitcast<f32>(_e929);
                        let _e935 = patched[(0u + 5u)];
                        let _e936 = bitcast<f32>(_e935);
                        let _e941 = patched[(0u + 6u)];
                        let _e942 = bitcast<f32>(_e941);
                        let _e947 = patched[(0u + 8u)];
                        let _e948 = bitcast<f32>(_e947);
                        let _e953 = patched[(0u + 9u)];
                        let _e954 = bitcast<f32>(_e953);
                        let _e959 = patched[(0u + 10u)];
                        let _e960 = bitcast<f32>(_e959);
                        let _e975 = dot(vec3<f32>(cross(vec3<f32>(_e912, _e918, _e924), vec3<f32>(_e930, _e936, _e942)).x, cross(vec3<f32>(_e912, _e918, _e924), vec3<f32>(_e930, _e936, _e942)).y, cross(vec3<f32>(_e912, _e918, _e924), vec3<f32>(_e930, _e936, _e942)).z), vec3<f32>(_e948, _e954, _e960));
                        let _e988 = select((1f / _e975), 0f, (!((abs(_e975) <= 1e30f)) | !((abs(_e975) >= 0.000000000001f))));
                        if (_e988 == 0f) {
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_zz_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_zy_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_zx_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_yz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_yy_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_yx_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_xz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_xy_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_xx_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        } else {
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_zz_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e912, _e918, _e924), vec3<f32>(_e930, _e936, _e942)).z * _e988);
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_zy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e912, _e918, _e924), vec3<f32>(_e930, _e936, _e942)).y * _e988);
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_zx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e912, _e918, _e924), vec3<f32>(_e930, _e936, _e942)).x * _e988);
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_yz_u002e_sroa_u002e_0_u002e_0_ = (_e988 * cross(vec3<f32>(_e948, _e954, _e960), vec3<f32>(_e912, _e918, _e924)).z);
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_yy_u002e_sroa_u002e_0_u002e_0_ = (_e988 * cross(vec3<f32>(_e948, _e954, _e960), vec3<f32>(_e912, _e918, _e924)).y);
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_yx_u002e_sroa_u002e_0_u002e_0_ = (_e988 * cross(vec3<f32>(_e948, _e954, _e960), vec3<f32>(_e912, _e918, _e924)).x);
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_xz_u002e_sroa_u002e_0_u002e_0_ = (_e988 * cross(vec3<f32>(_e930, _e936, _e942), vec3<f32>(_e948, _e954, _e960)).z);
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_xy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e930, _e936, _e942), vec3<f32>(_e948, _e954, _e960)).y * _e988);
                            _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_xx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e930, _e936, _e942), vec3<f32>(_e948, _e954, _e960)).x * _e988);
                        }
                        let _e1052 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_zz_u002e_sroa_u002e_0_u002e_0_;
                        let _e1054 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_zy_u002e_sroa_u002e_0_u002e_0_;
                        let _e1056 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_zx_u002e_sroa_u002e_0_u002e_0_;
                        let _e1058 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_yz_u002e_sroa_u002e_0_u002e_0_;
                        let _e1060 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_yy_u002e_sroa_u002e_0_u002e_0_;
                        let _e1062 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_yx_u002e_sroa_u002e_0_u002e_0_;
                        let _e1064 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_xz_u002e_sroa_u002e_0_u002e_0_;
                        let _e1066 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_xy_u002e_sroa_u002e_0_u002e_0_;
                        let _e1068 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_50_u002e_xx_u002e_sroa_u002e_0_u002e_0_;
                        _64_[0u] = bitcast<u32>(_e1068);
                        _64_[(0u + 1u)] = bitcast<u32>(_e1066);
                        _64_[(0u + 2u)] = bitcast<u32>(_e1064);
                        _64_[(0u + 3u)] = bitcast<u32>(0f);
                        _64_[(0u + 4u)] = bitcast<u32>(_e1062);
                        _64_[(0u + 5u)] = bitcast<u32>(_e1060);
                        _64_[(0u + 6u)] = bitcast<u32>(_e1058);
                        _64_[(0u + 7u)] = bitcast<u32>(0f);
                        _64_[(0u + 8u)] = bitcast<u32>(_e1056);
                        _64_[(0u + 9u)] = bitcast<u32>(_e1054);
                        _64_[(0u + 10u)] = bitcast<u32>(_e1052);
                        let _e1125 = (0u + 11u);
                        _64_[_e1125] = 0u;
                        _64_[(_e1125 + 1u)] = 0u;
                        _64_[(_e1125 + 2u)] = 0u;
                        _64_[(_e1125 + 3u)] = 0u;
                        _64_[(0u + 15u)] = bitcast<u32>(1f);
                        let _e1149 = _64_[(0u + 3u)];
                        let _e1152 = _64_[(0u + 2u)];
                        let _e1155 = _64_[(0u + 1u)];
                        let _e1158 = _64_[0u];
                        let _e1161 = _64_[(0u + 15u)];
                        let _e1164 = _64_[(0u + 14u)];
                        let _e1167 = _64_[(0u + 13u)];
                        let _e1170 = _64_[(0u + 12u)];
                        let _e1173 = _64_[(0u + 11u)];
                        let _e1176 = _64_[(0u + 10u)];
                        let _e1179 = _64_[(0u + 9u)];
                        let _e1182 = _64_[(0u + 8u)];
                        let _e1185 = _64_[(0u + 7u)];
                        let _e1188 = _64_[(0u + 6u)];
                        let _e1191 = _64_[(0u + 5u)];
                        let _e1194 = _64_[(0u + 4u)];
                        storage_0_5_[(_e278 | 16u)] = _e1158;
                        storage_0_5_[(_e278 | 17u)] = _e1155;
                        storage_0_5_[(_e278 | 18u)] = _e1152;
                        storage_0_5_[(_e278 | 19u)] = _e1149;
                        storage_0_5_[(_e278 | 20u)] = _e1194;
                        storage_0_5_[(_e278 | 21u)] = _e1191;
                        storage_0_5_[(_e278 | 22u)] = _e1188;
                        storage_0_5_[(_e278 | 23u)] = _e1185;
                        storage_0_5_[(_e278 | 24u)] = _e1182;
                        storage_0_5_[(_e278 | 25u)] = _e1179;
                        storage_0_5_[(_e278 | 26u)] = _e1176;
                        storage_0_5_[(_e278 | 27u)] = _e1173;
                        storage_0_5_[(_e278 | 28u)] = _e1170;
                        storage_0_5_[(_e278 | 29u)] = _e1167;
                        storage_0_5_[(_e278 | 30u)] = _e1164;
                        storage_0_5_[(_e278 | 31u)] = _e1161;
                        let _e1260 = (_e275 + 1u);
                        if (_e1260 == _e182) {
                            break;
                        } else {
                            joint_u002e_sroa_u002e_0_3 = _e1260;
                            continue;
                        }
                    }
                }
                let _e1264 = (_e174 + 1u);
                if (_e1264 == _e167) {
                    break;
                } else {
                    attach_u002e_sroa_u002e_0_1 = _e1264;
                    continue;
                }
            }
        }
        let _e1268 = (_e154 + 1u);
        if (_e1268 == _e22) {
            break;
        } else {
            index_u002e_sroa_u002e_0_1 = _e1268;
            continue;
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_history_previous(@builtin(global_invocation_id) global_invocation_id_2: vec3<u32>) {
    _RINvNtCs_12ornis_gpu_ik7history6rotateKm0_Km4_Km7_EB4_(global_invocation_id_2.x, 0u);
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_history_publish(@builtin(global_invocation_id) global_invocation_id_3: vec3<u32>) {
    var word_u002e_sroa_u002e_0_u002e_05_: u32;

    let _e5 = storage_0_0_[0u];
    if (global_invocation_id_3.x < _e5) {
    } else {
        return;
    }
    word_u002e_sroa_u002e_0_u002e_05_ = 0u;
    loop {
        let _e14 = word_u002e_sroa_u002e_0_u002e_05_;
        let _e19 = storage_0_7_[(_e14 + (global_invocation_id_3.x * 52u))];
        storage_0_4_[(_e14 + (global_invocation_id_3.x << 4u))] = _e19;
        let _e23 = (_e14 + 1u);
        if (_e23 == 16u) {
            break;
        } else {
            word_u002e_sroa_u002e_0_u002e_05_ = _e23;
            continue;
        }
    }
    return;
}
