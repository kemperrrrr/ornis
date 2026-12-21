@group(0) @binding(2)
var<storage> storage_0_2_: array<u32>;
@group(0) @binding(4)
var<storage, read_write> storage_0_4_: array<u32>;
@group(0) @binding(3)
var<storage> storage_0_3_: array<u32>;
@group(0) @binding(0)
var<storage> storage_0_0_: array<u32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<u32>;
@group(0) @binding(6)
var<storage> storage_0_6_: array<u32>;
@group(0) @binding(5)
var<storage, read_write> storage_0_5_: array<u32>;
@group(0) @binding(7)
var<storage, read_write> storage_0_7_: array<u32>;

fn _RNvNtCs_12ornis_gpu_ik6solver16ik_triangle_area(unnamed_3: f32, unnamed_4: f32, unnamed_5: f32) -> f32 {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e3 = (unnamed_3 < unnamed_4);
    let _e4 = select(unnamed_4, unnamed_3, _e3);
    let _e5 = select(unnamed_3, unnamed_4, _e3);
    let _e6 = (_e5 < unnamed_5);
    let _e7 = select(unnamed_5, _e5, _e6);
    let _e8 = select(_e5, unnamed_5, _e6);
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
    var joint_u002e_sroa_u002e_0_2: u32;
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
    joint_u002e_sroa_u002e_0_2 = 0u;
    loop {
        let _e25 = joint_u002e_sroa_u002e_0_2;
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
            joint_u002e_sroa_u002e_0_2 = _e329;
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
    var index_u002e_sroa_u002e_0_1: u32;
    var index_u002e_sroa_u002e_0_2: u32;
    var index_u002e_sroa_u002e_0_3: u32;
    var indvars_u002e_iv: u32;
    var iteration_u002e_sroa_u002e_0_: u32;
    var iteration_u002e_sroa_u002e_0_u002e_1_: u32;
    var joint_u002e_sroa_u002e_0_3: u32;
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
    var unnamed_6: array<u32, 3>;
    var unnamed_7: array<u32, 3>;
    var unnamed_8: array<u32, 4>;
    var unnamed_9: array<u32, 3>;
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
    index_u002e_sroa_u002e_0_1 = 0u;
    loop {
        let _e249 = index_u002e_sroa_u002e_0_1;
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
                unnamed_9[0u] = _e260;
                unnamed_9[(0u + 1u)] = _e265;
                unnamed_9[(0u + 2u)] = _e270;
                let _e349 = unnamed_9[0u];
                let _e354 = unnamed_9[(0u + 1u)];
                let _e359 = unnamed_9[(0u + 2u)];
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
                                    joint_u002e_sroa_u002e_0_3 = 0u;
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
                                    let _e3711 = joint_u002e_sroa_u002e_0_3;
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
                                        joint_u002e_sroa_u002e_0_3 = _e3752;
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
                                                index_u002e_sroa_u002e_0_3 = 1u;
                                                loop {
                                                    let _e5322 = min_r_u002e_sroa_u002e_0_;
                                                    let _e5324 = max_r_u002e_sroa_u002e_0_;
                                                    let _e5326 = nearest_u002e_sroa_u002e_0_;
                                                    let _e5328 = nearest_err_u002e_sroa_u002e_0_;
                                                    let _e5330 = index_u002e_sroa_u002e_0_3;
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
                                                        index_u002e_sroa_u002e_0_3 = _e5368;
                                                        continue;
                                                    }
                                                }
                                                let _e5377 = out_u002e_min_r_u002e_sroa_u002e_0_u002e_1_;
                                                let _e5379 = out_u002e_max_r_u002e_sroa_u002e_0_u002e_1_;
                                                let _e5381 = out_u002e_nearest_u002e_sroa_u002e_0_u002e_1_;
                                                let _e5382 = clamp(_e5114, _e5377, _e5379);
                                                let _e5389 = ((_e5097 + (_e5099 * cos(0f))) + (_e5101 * cos(_e5291)));
                                                let _e5395 = ((_e5099 * sin(0f)) + (_e5101 * sin(_e5291)));
                                                index_u002e_sroa_u002e_0_2 = 1u;
                                                best_hi_u002e_sroa_u002e_0_ = 0f;
                                                best_err_u002e_sroa_u002e_0_ = 1e30f;
                                                found_u002e_sroa_u002e_0_ = 0u;
                                                lo_u002e_sroa_u002e_0_ = 0f;
                                                lo_sign_u002e_sroa_u002e_0_ = (sqrt(((_e5389 * _e5389) + (_e5395 * _e5395))) - _e5382);
                                                best_lo_u002e_sroa_u002e_0_ = 0f;
                                                loop {
                                                    let _e5415 = index_u002e_sroa_u002e_0_2;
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
                                                        index_u002e_sroa_u002e_0_2 = _e5495;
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
                                        unnamed_8[0u] = _e9903;
                                        unnamed_8[(0u + 1u)] = _e9909;
                                        unnamed_8[(0u + 2u)] = _e9915;
                                        unnamed_8[(0u + 3u)] = _e9921;
                                        unnamed_7[0u] = bitcast<u32>(_e9873);
                                        unnamed_7[(0u + 1u)] = bitcast<u32>(_e9875);
                                        unnamed_7[(0u + 2u)] = bitcast<u32>(_e9877);
                                        let _e9944 = unnamed_8[(0u + 3u)];
                                        let _e9945 = bitcast<f32>(_e9944);
                                        let _e9948 = unnamed_8[0u];
                                        let _e9949 = bitcast<f32>(_e9948);
                                        let _e9954 = unnamed_8[(0u + 1u)];
                                        let _e9955 = bitcast<f32>(_e9954);
                                        let _e9960 = unnamed_8[(0u + 2u)];
                                        let _e9961 = bitcast<f32>(_e9960);
                                        let _e9966 = ((_e9945 * _e9945) - dot(vec3<f32>(_e9949, _e9955, _e9961), vec3<f32>(_e9949, _e9955, _e9961)));
                                        let _e9969 = unnamed_7[0u];
                                        let _e9970 = bitcast<f32>(_e9969);
                                        let _e9975 = unnamed_7[(0u + 1u)];
                                        let _e9976 = bitcast<f32>(_e9975);
                                        let _e9981 = unnamed_7[(0u + 2u)];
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
                                                    unnamed_6[0u] = bitcast<u32>(_e10075);
                                                    unnamed_6[(0u + 1u)] = bitcast<u32>(_e10071);
                                                    unnamed_6[(0u + 2u)] = bitcast<u32>(_e10073);
                                                    let _e10171 = unnamed_6[0u];
                                                    let _e10172 = bitcast<f32>(_e10171);
                                                    let _e10177 = unnamed_6[(0u + 1u)];
                                                    let _e10178 = bitcast<f32>(_e10177);
                                                    let _e10183 = unnamed_6[(0u + 2u)];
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
            index_u002e_sroa_u002e_0_1 = _e10701;
            continue;
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var _182_: array<u32, 16>;
    var _188_: array<u32, 16>;
    var _23_: array<u32, 3>;
    var _25_: array<u32, 3>;
    var _32_: array<u32, 16>;
    var _42_: array<u32, 3>;
    var _43_: array<u32, 4>;
    var _54_: array<u32, 16>;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_xx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_xy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_xz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_yx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_yy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_yz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_zx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_zy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_zz_u002e_sroa_u002e_0_u002e_0_: f32;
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
    var joint_u002e_sroa_u002e_0_u002e_010_: u32;
    var local: array<u32, 16>;
    var model: array<u32, 16>;
    var model1_: array<u32, 16>;
    var object: array<u32, 16>;
    var out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_total_u002e_sroa_u002e_0_u002e_2_: f32;
    var out_u002e_total_u002e_sroa_u002e_4_u002e_2_: f32;
    var out_u002e_total_u002e_sroa_u002e_6_u002e_2_: f32;
    var out_u002e_weight_sum_u002e_sroa_u002e_0_u002e_2_: f32;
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
    let _e30 = (global_invocation_id.x << 5u);
    let _e35 = storage_0_0_[(_e30 | 16u)];
    let _e40 = storage_0_0_[(_e30 | 17u)];
    let _e45 = storage_0_0_[(_e30 | 18u)];
    let _e50 = storage_0_0_[(_e30 | 19u)];
    let _e55 = storage_0_0_[(_e30 | 20u)];
    let _e60 = storage_0_0_[(_e30 | 21u)];
    let _e62 = (_e60 == 0u);
    if _e62 {
    } else {
        joint_u002e_sroa_u002e_0_u002e_010_ = 0u;
        loop {
            let _e66 = joint_u002e_sroa_u002e_0_u002e_010_;
            let _e69 = ((_e66 * 36u) + _e45);
            let _e72 = ((_e66 * 12u) + _e35);
            let _e75 = storage_0_1_[_e72];
            storage_0_4_[_e69] = _e75;
            let _e84 = storage_0_1_[(_e72 + 1u)];
            storage_0_4_[(_e69 + 1u)] = _e84;
            let _e93 = storage_0_1_[(_e72 + 2u)];
            storage_0_4_[(_e69 + 2u)] = _e93;
            let _e102 = storage_0_1_[(_e72 + 3u)];
            storage_0_4_[(_e69 + 3u)] = _e102;
            let _e111 = storage_0_1_[(_e72 + 4u)];
            storage_0_4_[(_e69 + 4u)] = _e111;
            let _e120 = storage_0_1_[(_e72 + 5u)];
            storage_0_4_[(_e69 + 5u)] = _e120;
            let _e129 = storage_0_1_[(_e72 + 6u)];
            storage_0_4_[(_e69 + 6u)] = _e129;
            let _e138 = storage_0_1_[(_e72 + 7u)];
            storage_0_4_[(_e69 + 7u)] = _e138;
            let _e147 = storage_0_1_[(_e72 + 8u)];
            storage_0_4_[(_e69 + 8u)] = _e147;
            let _e156 = storage_0_1_[(_e72 + 9u)];
            storage_0_4_[(_e69 + 9u)] = _e156;
            let _e165 = storage_0_1_[(_e72 + 10u)];
            storage_0_4_[(_e69 + 10u)] = _e165;
            let _e174 = storage_0_1_[(_e72 + 11u)];
            storage_0_4_[(_e69 + 11u)] = _e174;
            let _e178 = (_e66 + 1u);
            if (_e178 == _e60) {
                break;
            } else {
                joint_u002e_sroa_u002e_0_u002e_010_ = _e178;
                continue;
            }
        }
    }
    let _e185 = storage_0_0_[(_e30 | 24u)];
    if (_e185 == 0u) {
    } else {
        let _e192 = storage_0_0_[(_e30 | 23u)];
        let _e197 = storage_0_0_[(_e30 | 25u)];
        let _e198 = bitcast<f32>(_e197);
        if ((_e192 >= _e60) | (_e198 <= 0f)) {
        } else {
            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e45, _e40, _e60);
            if (_e55 == 0u) {
                total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = 0f;
                total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa = 0f;
                total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
            } else {
                let _e219 = ((_e60 * 36u) + _e45);
                weight_sum_u002e_sroa_u002e_0_u002e_090_ = 0f;
                index_u002e_sroa_u002e_0_u002e_089_ = 0u;
                total_u002e_sroa_u002e_0_u002e_088_ = 0f;
                total_u002e_sroa_u002e_4_u002e_087_ = 0f;
                total_u002e_sroa_u002e_6_u002e_086_ = 0f;
                loop {
                    let _e239 = weight_sum_u002e_sroa_u002e_0_u002e_090_;
                    let _e241 = index_u002e_sroa_u002e_0_u002e_089_;
                    let _e243 = total_u002e_sroa_u002e_0_u002e_088_;
                    let _e245 = total_u002e_sroa_u002e_4_u002e_087_;
                    let _e247 = total_u002e_sroa_u002e_6_u002e_086_;
                    let _e250 = ((_e241 << 4u) + _e50);
                    let _e253 = storage_0_3_[_e250];
                    if (_e253 == 0u) {
                        let _e260 = storage_0_3_[(_e250 + 12u)];
                        let _e261 = bitcast<f32>(_e260);
                        if !((_e261 <= 0f)) {
                            let _e269 = storage_0_3_[(_e250 + 1u)];
                            let _e274 = storage_0_3_[(_e250 + 2u)];
                            let _e279 = storage_0_3_[(_e250 + 3u)];
                            triple[0u] = _e269;
                            triple[(0u + 1u)] = _e274;
                            triple[(0u + 2u)] = _e279;
                            let _e287 = (_e250 + 4u);
                            let _e290 = storage_0_3_[_e287];
                            let _e292 = (_e250 + 5u);
                            let _e295 = storage_0_3_[_e292];
                            let _e297 = (_e250 + 6u);
                            let _e300 = storage_0_3_[_e297];
                            _23_[0u] = _e290;
                            _23_[(0u + 1u)] = _e295;
                            _23_[(0u + 2u)] = _e300;
                            let _e311 = storage_0_3_[(_e250 + 8u)];
                            let _e316 = storage_0_3_[(_e250 + 9u)];
                            let _e321 = storage_0_3_[(_e250 + 10u)];
                            _25_[0u] = _e311;
                            _25_[(0u + 1u)] = _e316;
                            _25_[(0u + 2u)] = _e321;
                            let _e344 = triple[0u];
                            let _e349 = triple[(0u + 1u)];
                            let _e354 = triple[(0u + 2u)];
                            if (((_e344 >= _e60) | (_e349 >= _e60)) | (_e354 >= _e60)) {
                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                            } else {
                                let _e364 = _23_[0u];
                                let _e365 = bitcast<f32>(_e364);
                                if !((abs(_e365) <= 1e30f)) {
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                } else {
                                    let _e376 = _23_[(0u + 1u)];
                                    let _e377 = bitcast<f32>(_e376);
                                    if !((abs(_e377) <= 1e30f)) {
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                    } else {
                                        let _e388 = _23_[(0u + 2u)];
                                        let _e389 = bitcast<f32>(_e388);
                                        if ((_e261 <= 0f) | !((abs(_e389) <= 1e30f))) {
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                        } else {
                                            let _e404 = storage_0_2_[((_e354 * 20u) + _e40)];
                                            if (_e404 < _e60) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_ = 0u;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_ = 0u;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_cursor_u002e_sroa_u002e_0_ = _e404;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_step_u002e_sroa_u002e_0_ = 0u;
                                                loop {
                                                    let _e414 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_;
                                                    let _e416 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_;
                                                    let _e418 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_cursor_u002e_sroa_u002e_0_;
                                                    let _e420 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_step_u002e_sroa_u002e_0_;
                                                    let _e422 = (_e418 == _e344);
                                                    if (_e418 == _e349) {
                                                        if _e422 {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e416;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                        }
                                                    } else {
                                                        if _e422 {
                                                            if (_e414 == 1u) {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e416;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 0u;
                                                            }
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e416;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = _e414;
                                                        }
                                                    }
                                                    let _e442 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e442;
                                                    let _e445 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_;
                                                    let _e451 = storage_0_2_[((_e418 * 20u) + _e40)];
                                                    let _e453 = (_e420 + 1u);
                                                    if ((_e453 < _e60) & (_e451 < _e60)) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_ = _e445;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_ = _e442;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_cursor_u002e_sroa_u002e_0_ = _e451;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_step_u002e_sroa_u002e_0_ = _e453;
                                                        continue;
                                                    } else {
                                                        break;
                                                    }
                                                }
                                                let _e470 = out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                                if (_e470 == 0u) {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                } else {
                                                    let _e477 = ((_e344 * 36u) + _e45);
                                                    let _e482 = storage_0_4_[(_e477 + 12u)];
                                                    let _e483 = bitcast<f32>(_e482);
                                                    let _e488 = storage_0_4_[(_e477 + 13u)];
                                                    let _e489 = bitcast<f32>(_e488);
                                                    let _e494 = storage_0_4_[(_e477 + 14u)];
                                                    let _e495 = bitcast<f32>(_e494);
                                                    let _e498 = ((_e349 * 36u) + _e45);
                                                    let _e500 = (_e498 + 12u);
                                                    let _e503 = storage_0_4_[_e500];
                                                    let _e506 = (_e498 + 13u);
                                                    let _e509 = storage_0_4_[_e506];
                                                    let _e512 = (_e498 + 14u);
                                                    let _e515 = storage_0_4_[_e512];
                                                    let _e517 = (bitcast<f32>(_e503) - _e483);
                                                    let _e518 = (bitcast<f32>(_e509) - _e489);
                                                    let _e519 = (bitcast<f32>(_e515) - _e495);
                                                    let _e522 = ((_e354 * 36u) + _e45);
                                                    let _e527 = storage_0_4_[(_e522 + 12u)];
                                                    let _e533 = storage_0_4_[(_e522 + 13u)];
                                                    let _e539 = storage_0_4_[(_e522 + 14u)];
                                                    let _e543 = storage_0_4_[_e500];
                                                    let _e547 = storage_0_4_[_e506];
                                                    let _e551 = storage_0_4_[_e512];
                                                    let _e553 = (bitcast<f32>(_e527) - bitcast<f32>(_e543));
                                                    let _e554 = (bitcast<f32>(_e533) - bitcast<f32>(_e547));
                                                    let _e555 = (bitcast<f32>(_e539) - bitcast<f32>(_e551));
                                                    let _e557 = length(vec3<f32>(_e517, _e518, _e519));
                                                    let _e559 = length(vec3<f32>(_e553, _e554, _e555));
                                                    if ((_e557 <= 0.000001f) | (_e559 <= 0.000001f)) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                    } else {
                                                        let _e567 = (_e365 - _e483);
                                                        let _e568 = (_e377 - _e489);
                                                        let _e569 = (_e389 - _e495);
                                                        let _e571 = length(vec3<f32>(_e567, _e568, _e569));
                                                        if !((_e571 <= 0.000001f)) {
                                                            let _e576 = (1f / _e571);
                                                            let _e577 = (_e567 * _e576);
                                                            let _e578 = (_e568 * _e576);
                                                            let _e579 = (_e569 * _e576);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[0u] = bitcast<u32>(_e517);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[(0u + 1u)] = bitcast<u32>(_e518);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[(0u + 2u)] = bitcast<u32>(_e519);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[0u] = bitcast<u32>(_e553);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[(0u + 1u)] = bitcast<u32>(_e554);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[(0u + 2u)] = bitcast<u32>(_e555);
                                                            let _e608 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[0u];
                                                            let _e609 = bitcast<f32>(_e608);
                                                            let _e614 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[(0u + 1u)];
                                                            let _e615 = bitcast<f32>(_e614);
                                                            let _e620 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[(0u + 2u)];
                                                            let _e621 = bitcast<f32>(_e620);
                                                            let _e624 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[0u];
                                                            let _e625 = bitcast<f32>(_e624);
                                                            let _e630 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[(0u + 1u)];
                                                            let _e631 = bitcast<f32>(_e630);
                                                            let _e636 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[(0u + 2u)];
                                                            let _e637 = bitcast<f32>(_e636);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[0u] = bitcast<u32>(cross(vec3<f32>(_e609, _e615, _e621), vec3<f32>(_e625, _e631, _e637)).x);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e609, _e615, _e621), vec3<f32>(_e625, _e631, _e637)).y);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e609, _e615, _e621), vec3<f32>(_e625, _e631, _e637)).z);
                                                            let _e663 = (_e557 * _e559);
                                                            let _e666 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[0u];
                                                            let _e673 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[(0u + 1u)];
                                                            let _e680 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[(0u + 2u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[0u] = bitcast<u32>((bitcast<f32>(_e666) / _e663));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[(0u + 1u)] = bitcast<u32>((bitcast<f32>(_e673) / _e663));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[(0u + 2u)] = bitcast<u32>((bitcast<f32>(_e680) / _e663));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[0u] = bitcast<u32>(_e577);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[(0u + 1u)] = bitcast<u32>(_e578);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[(0u + 2u)] = bitcast<u32>(_e579);
                                                            let _e711 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[0u];
                                                            let _e712 = bitcast<f32>(_e711);
                                                            let _e717 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[(0u + 1u)];
                                                            let _e718 = bitcast<f32>(_e717);
                                                            let _e723 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[(0u + 2u)];
                                                            let _e724 = bitcast<f32>(_e723);
                                                            let _e727 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[0u];
                                                            let _e728 = bitcast<f32>(_e727);
                                                            let _e733 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[(0u + 1u)];
                                                            let _e734 = bitcast<f32>(_e733);
                                                            let _e739 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[(0u + 2u)];
                                                            let _e740 = bitcast<f32>(_e739);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>(cross(vec3<f32>(_e712, _e718, _e724), vec3<f32>(_e728, _e734, _e740)).x);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e712, _e718, _e724), vec3<f32>(_e728, _e734, _e740)).y);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e712, _e718, _e724), vec3<f32>(_e728, _e734, _e740)).z);
                                                            if (0u == 0u) {
                                                            } else {
                                                                let _e771 = _25_[0u];
                                                                let _e772 = bitcast<f32>(_e771);
                                                                let _e777 = _25_[(0u + 1u)];
                                                                let _e778 = bitcast<f32>(_e777);
                                                                let _e783 = _25_[(0u + 2u)];
                                                                let _e784 = bitcast<f32>(_e783);
                                                                let _e787 = dot(vec3<f32>(_e772, _e778, _e784), vec3<f32>(_e577, _e578, _e579));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>((_e772 - (_e577 * _e787)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[(0u + 1u)] = bitcast<u32>((_e778 - (_e578 * _e787)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[(0u + 2u)] = bitcast<u32>((_e784 - (_e579 * _e787)));
                                                            }
                                                            let _e807 = (_e517 / _e557);
                                                            let _e808 = (_e518 / _e557);
                                                            let _e809 = (_e519 / _e557);
                                                            let _e812 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u];
                                                            let _e813 = bitcast<f32>(_e812);
                                                            let _e815 = (0u + 1u);
                                                            let _e818 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e815];
                                                            let _e819 = bitcast<f32>(_e818);
                                                            let _e821 = (0u + 2u);
                                                            let _e824 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e821];
                                                            let _e825 = bitcast<f32>(_e824);
                                                            if !((dot(vec3<f32>(_e813, _e819, _e825), vec3<f32>(_e813, _e819, _e825)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e834 = dot(vec3<f32>(_e807, _e808, _e809), vec3<f32>(_e577, _e578, _e579));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>((_e807 - (_e577 * _e834)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e815] = bitcast<u32>((_e808 - (_e578 * _e834)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e821] = bitcast<u32>((_e809 - (_e579 * _e834)));
                                                            }
                                                            let _e850 = (_e553 / _e559);
                                                            let _e851 = (_e554 / _e559);
                                                            let _e852 = (_e555 / _e559);
                                                            let _e855 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u];
                                                            let _e856 = bitcast<f32>(_e855);
                                                            let _e859 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e815];
                                                            let _e860 = bitcast<f32>(_e859);
                                                            let _e863 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e821];
                                                            let _e864 = bitcast<f32>(_e863);
                                                            if !((dot(vec3<f32>(_e856, _e860, _e864), vec3<f32>(_e856, _e860, _e864)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e873 = dot(vec3<f32>(_e850, _e851, _e852), vec3<f32>(_e577, _e578, _e579));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>((_e850 - (_e577 * _e873)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e815] = bitcast<u32>((_e851 - (_e578 * _e873)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e821] = bitcast<u32>((_e852 - (_e579 * _e873)));
                                                            }
                                                            let _e891 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u];
                                                            let _e892 = bitcast<f32>(_e891);
                                                            let _e895 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e815];
                                                            let _e896 = bitcast<f32>(_e895);
                                                            let _e899 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e821];
                                                            let _e900 = bitcast<f32>(_e899);
                                                            if !((dot(vec3<f32>(_e892, _e896, _e900), vec3<f32>(_e892, _e896, _e900)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e915 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e579) & 2147483648u)));
                                                                let _e918 = (-1f / (_e579 + _e915));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>(((_e577 * _e578) * _e918));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e815] = bitcast<u32>((_e915 + ((_e578 * _e578) * _e918)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e821] = bitcast<u32>(-(_e578));
                                                            }
                                                            let _e936 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u];
                                                            let _e937 = bitcast<f32>(_e936);
                                                            let _e940 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e815];
                                                            let _e941 = bitcast<f32>(_e940);
                                                            let _e944 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e821];
                                                            let _e945 = bitcast<f32>(_e944);
                                                            let _e949 = (1f / length(vec3<f32>(_e937, _e941, _e945)));
                                                            let _e953 = (_e557 - _e559);
                                                            let _e959 = (select(_e953, -(_e953), (_e953 < 0f)) + 0.000001f);
                                                            let _e962 = ((_e557 + _e559) + -0.000001f);
                                                            let _e965 = clamp(_e571, _e959, select(_e959, _e962, (_e962 > _e959)));
                                                            let _e977 = clamp(((((_e557 * _e557) + (_e965 * _e965)) - (_e559 * _e559)) / ((_e557 * 2f) * _e965)), -1f, 1f);
                                                            let _e978 = _RNvNtCs_12ornis_gpu_ik6solver16ik_triangle_area(_e557, _e559, _e965);
                                                            let _e982 = ((_e978 * 2f) / (_e557 * _e965));
                                                            let _e989 = ((_e577 * _e977) + ((_e937 * _e949) * _e982));
                                                            let _e990 = ((_e578 * _e977) + ((_e941 * _e949) * _e982));
                                                            let _e991 = ((_e579 * _e977) + ((_e945 * _e949) * _e982));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[0u] = bitcast<u32>(_e989);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[(0u + 1u)] = bitcast<u32>(_e990);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[(0u + 2u)] = bitcast<u32>(_e991);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[0u] = bitcast<u32>(((_e577 * _e965) - (_e557 * _e989)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[(0u + 1u)] = bitcast<u32>(((_e578 * _e965) - (_e557 * _e990)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[(0u + 2u)] = bitcast<u32>(((_e579 * _e965) - (_e557 * _e991)));
                                                            let _e1029 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[0u];
                                                            let _e1030 = bitcast<f32>(_e1029);
                                                            let _e1035 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[(0u + 1u)];
                                                            let _e1036 = bitcast<f32>(_e1035);
                                                            let _e1041 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[(0u + 2u)];
                                                            let _e1042 = bitcast<f32>(_e1041);
                                                            let _e1044 = length(vec3<f32>(_e1030, _e1036, _e1042));
                                                            if (_e1044 > 0f) {
                                                                if !((abs(_e1044) <= 1e30f)) {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u] = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)] = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)] = 0u;
                                                                } else {
                                                                    let _e1063 = (1f / _e1044);
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u] = bitcast<u32>((_e1030 * _e1063));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)] = bitcast<u32>((_e1036 * _e1063));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)] = bitcast<u32>((_e1042 * _e1063));
                                                                }
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u] = 0u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)] = 0u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)] = 0u;
                                                            }
                                                            let _e1093 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u];
                                                            let _e1101 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)];
                                                            let _e1111 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)];
                                                            if select(false, (bitcast<f32>(_e1111) == 0f), select(false, (bitcast<f32>(_e1101) == 0f), (bitcast<f32>(_e1093) == 0f))) {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 0u;
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[0u] = bitcast<u32>(_e807);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[(0u + 1u)] = bitcast<u32>(_e808);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[(0u + 2u)] = bitcast<u32>(_e809);
                                                                let _e1134 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[0u];
                                                                let _e1135 = bitcast<f32>(_e1134);
                                                                let _e1140 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[(0u + 1u)];
                                                                let _e1141 = bitcast<f32>(_e1140);
                                                                let _e1146 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[(0u + 2u)];
                                                                let _e1147 = bitcast<f32>(_e1146);
                                                                let _e1150 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[0u];
                                                                let _e1151 = bitcast<f32>(_e1150);
                                                                let _e1156 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[(0u + 1u)];
                                                                let _e1157 = bitcast<f32>(_e1156);
                                                                let _e1162 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[(0u + 2u)];
                                                                let _e1163 = bitcast<f32>(_e1162);
                                                                let _e1166 = dot(vec3<f32>(_e1135, _e1141, _e1147), vec3<f32>(_e1151, _e1157, _e1163));
                                                                if (_e1166 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e1166 < -0.99999976f) {
                                                                        let _e1201 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1147) & 2147483648u)));
                                                                        let _e1204 = (-1f / (_e1147 + _e1201));
                                                                        let _e1212 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e1212 * -(_e1141));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e1201 + ((_e1141 * _e1141) * _e1204)) * _e1212);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e1135 * _e1141) * _e1204) * _e1212);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e1166 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1135, _e1141, _e1147), vec3<f32>(_e1151, _e1157, _e1163)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1135, _e1141, _e1147), vec3<f32>(_e1151, _e1157, _e1163)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1135, _e1141, _e1147), vec3<f32>(_e1151, _e1157, _e1163)).x;
                                                                    }
                                                                }
                                                                let _e1227 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1229 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1231 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1233 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1243 = (1f / sqrt(((_e1227 * _e1227) + ((_e1229 * _e1229) + ((_e1231 * _e1231) + (_e1233 * _e1233))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[0u] = bitcast<u32>((_e1233 * _e1243));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 1u)] = bitcast<u32>((_e1231 * _e1243));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 2u)] = bitcast<u32>((_e1229 * _e1243));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 3u)] = bitcast<u32>((_e1227 * _e1243));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[0u] = bitcast<u32>(_e850);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[(0u + 1u)] = bitcast<u32>(_e851);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[(0u + 2u)] = bitcast<u32>(_e852);
                                                                let _e1283 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 3u)];
                                                                let _e1284 = bitcast<f32>(_e1283);
                                                                let _e1287 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[0u];
                                                                let _e1288 = bitcast<f32>(_e1287);
                                                                let _e1293 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 1u)];
                                                                let _e1294 = bitcast<f32>(_e1293);
                                                                let _e1299 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 2u)];
                                                                let _e1300 = bitcast<f32>(_e1299);
                                                                let _e1305 = ((_e1284 * _e1284) - dot(vec3<f32>(_e1288, _e1294, _e1300), vec3<f32>(_e1288, _e1294, _e1300)));
                                                                let _e1308 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[0u];
                                                                let _e1309 = bitcast<f32>(_e1308);
                                                                let _e1314 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[(0u + 1u)];
                                                                let _e1315 = bitcast<f32>(_e1314);
                                                                let _e1320 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[(0u + 2u)];
                                                                let _e1321 = bitcast<f32>(_e1320);
                                                                let _e1329 = (dot(vec3<f32>(_e1309, _e1315, _e1321), vec3<f32>(_e1288, _e1294, _e1300)) * 2f);
                                                                let _e1349 = (_e1284 * 2f);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[0u] = bitcast<u32>(((_e1349 * cross(vec3<f32>(_e1288, _e1294, _e1300), vec3<f32>(_e1309, _e1315, _e1321)).x) + ((_e1305 * _e1309) + (_e1288 * _e1329))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[(0u + 1u)] = bitcast<u32>((((_e1305 * _e1315) + (_e1294 * _e1329)) + (_e1349 * cross(vec3<f32>(_e1288, _e1294, _e1300), vec3<f32>(_e1309, _e1315, _e1321)).y)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[(0u + 2u)] = bitcast<u32>((((_e1305 * _e1321) + (_e1300 * _e1329)) + (_e1349 * cross(vec3<f32>(_e1288, _e1294, _e1300), vec3<f32>(_e1309, _e1315, _e1321)).z)));
                                                                let _e1371 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[0u];
                                                                let _e1372 = bitcast<f32>(_e1371);
                                                                let _e1377 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[(0u + 1u)];
                                                                let _e1378 = bitcast<f32>(_e1377);
                                                                let _e1383 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[(0u + 2u)];
                                                                let _e1384 = bitcast<f32>(_e1383);
                                                                let _e1387 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u];
                                                                let _e1388 = bitcast<f32>(_e1387);
                                                                let _e1393 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)];
                                                                let _e1394 = bitcast<f32>(_e1393);
                                                                let _e1399 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)];
                                                                let _e1400 = bitcast<f32>(_e1399);
                                                                let _e1403 = dot(vec3<f32>(_e1372, _e1378, _e1384), vec3<f32>(_e1388, _e1394, _e1400));
                                                                if (_e1403 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e1403 < -0.99999976f) {
                                                                        let _e1438 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1384) & 2147483648u)));
                                                                        let _e1441 = (-1f / (_e1384 + _e1438));
                                                                        let _e1449 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e1449 * -(_e1378));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e1438 + ((_e1378 * _e1378) * _e1441)) * _e1449);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e1372 * _e1378) * _e1441) * _e1449);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e1403 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1372, _e1378, _e1384), vec3<f32>(_e1388, _e1394, _e1400)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1372, _e1378, _e1384), vec3<f32>(_e1388, _e1394, _e1400)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1372, _e1378, _e1384), vec3<f32>(_e1388, _e1394, _e1400)).x;
                                                                    }
                                                                }
                                                                let _e1464 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1466 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1468 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1470 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1480 = (1f / sqrt(((_e1464 * _e1464) + ((_e1466 * _e1466) + ((_e1468 * _e1468) + (_e1470 * _e1470))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[0u] = bitcast<u32>((_e1470 * _e1480));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 1u)] = bitcast<u32>((_e1468 * _e1480));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 2u)] = bitcast<u32>((_e1466 * _e1480));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 3u)] = bitcast<u32>((_e1464 * _e1480));
                                                                let _e1507 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[0u];
                                                                storage_0_4_[(_e219 + 8u)] = _e1507;
                                                                let _e1516 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 1u)];
                                                                storage_0_4_[(_e219 + 9u)] = _e1516;
                                                                let _e1525 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 2u)];
                                                                storage_0_4_[(_e219 + 10u)] = _e1525;
                                                                let _e1534 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 3u)];
                                                                storage_0_4_[(_e219 + 11u)] = _e1534;
                                                                let _e1541 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[0u];
                                                                storage_0_4_[(_e219 + 12u)] = _e1541;
                                                                let _e1550 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 1u)];
                                                                storage_0_4_[(_e219 + 13u)] = _e1550;
                                                                let _e1559 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 2u)];
                                                                storage_0_4_[(_e219 + 14u)] = _e1559;
                                                                let _e1568 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 3u)];
                                                                storage_0_4_[(_e219 + 15u)] = _e1568;
                                                                let _e1576 = storage_0_2_[((_e344 * 20u) + _e40)];
                                                                if (_e1576 < _e344) {
                                                                    let _e1580 = ((_e1576 * 36u) + _e45);
                                                                    let _e1585 = storage_0_4_[(_e1580 + 16u)];
                                                                    let _e1590 = storage_0_4_[(_e1580 + 17u)];
                                                                    let _e1595 = storage_0_4_[(_e1580 + 18u)];
                                                                    let _e1600 = storage_0_4_[(_e1580 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_4 = _e1600;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_5 = _e1595;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_6 = _e1590;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_7 = _e1585;
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_4 = 1065353216u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_5 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_6 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_7 = 0u;
                                                                }
                                                                let _e1614 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_4;
                                                                let _e1616 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_5;
                                                                let _e1618 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_6;
                                                                let _e1620 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_7;
                                                                storage_0_4_[_e219] = _e1620;
                                                                storage_0_4_[(_e219 + 1u)] = _e1618;
                                                                storage_0_4_[(_e219 + 2u)] = _e1616;
                                                                storage_0_4_[(_e219 + 3u)] = _e1614;
                                                                let _e1642 = storage_0_2_[((_e349 * 20u) + _e40)];
                                                                if (_e1642 < _e349) {
                                                                    let _e1646 = ((_e1642 * 36u) + _e45);
                                                                    let _e1651 = storage_0_4_[(_e1646 + 16u)];
                                                                    let _e1656 = storage_0_4_[(_e1646 + 17u)];
                                                                    let _e1661 = storage_0_4_[(_e1646 + 18u)];
                                                                    let _e1666 = storage_0_4_[(_e1646 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_ = _e1666;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_1 = _e1661;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_2 = _e1656;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_3 = _e1651;
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_ = 1065353216u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_1 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_2 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_3 = 0u;
                                                                }
                                                                let _e1680 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_;
                                                                let _e1682 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_1;
                                                                let _e1684 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_2;
                                                                let _e1686 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_3;
                                                                storage_0_4_[(_e219 + 4u)] = _e1686;
                                                                storage_0_4_[(_e219 + 5u)] = _e1684;
                                                                storage_0_4_[(_e219 + 6u)] = _e1682;
                                                                storage_0_4_[(_e219 + 7u)] = _e1680;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                            }
                                                            let _e1704 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e1704;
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
                            let _e1711 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_ret[0u] = _e1711;
                            let _e1716 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_ret[0u];
                            if (_e1716 == 0u) {
                                total_u002e_sroa_u002e_6_u002e_2_ = _e247;
                                total_u002e_sroa_u002e_4_u002e_2_ = _e245;
                                total_u002e_sroa_u002e_0_u002e_2_ = _e243;
                                weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e239;
                            } else {
                                let _e1725 = ((_e274 * 36u) + _e45);
                                let _e1727 = (_e1725 + 12u);
                                let _e1730 = storage_0_4_[_e1727];
                                let _e1733 = (_e1725 + 13u);
                                let _e1736 = storage_0_4_[_e1733];
                                let _e1739 = (_e1725 + 14u);
                                let _e1742 = storage_0_4_[_e1739];
                                let _e1746 = ((_e269 * 36u) + _e45);
                                let _e1748 = (_e1746 + 12u);
                                let _e1751 = storage_0_4_[_e1748];
                                let _e1754 = (_e1746 + 13u);
                                let _e1757 = storage_0_4_[_e1754];
                                let _e1760 = (_e1746 + 14u);
                                let _e1763 = storage_0_4_[_e1760];
                                let _e1772 = ((_e279 * 36u) + _e45);
                                let _e1777 = storage_0_4_[(_e1772 + 12u)];
                                let _e1783 = storage_0_4_[(_e1772 + 13u)];
                                let _e1789 = storage_0_4_[(_e1772 + 14u)];
                                let _e1793 = storage_0_4_[_e1727];
                                let _e1797 = storage_0_4_[_e1733];
                                let _e1801 = storage_0_4_[_e1739];
                                let _e1808 = (length(vec3<f32>((bitcast<f32>(_e1730) - bitcast<f32>(_e1751)), (bitcast<f32>(_e1736) - bitcast<f32>(_e1757)), (bitcast<f32>(_e1742) - bitcast<f32>(_e1763)))) + length(vec3<f32>((bitcast<f32>(_e1777) - bitcast<f32>(_e1793)), (bitcast<f32>(_e1783) - bitcast<f32>(_e1797)), (bitcast<f32>(_e1789) - bitcast<f32>(_e1801)))));
                                let _e1811 = storage_0_3_[_e287];
                                let _e1815 = storage_0_3_[_e292];
                                let _e1819 = storage_0_3_[_e297];
                                let _e1823 = storage_0_4_[_e1748];
                                let _e1827 = storage_0_4_[_e1754];
                                let _e1831 = storage_0_4_[_e1760];
                                let _e1833 = (bitcast<f32>(_e1811) - bitcast<f32>(_e1823));
                                let _e1834 = (bitcast<f32>(_e1815) - bitcast<f32>(_e1827));
                                let _e1835 = (bitcast<f32>(_e1819) - bitcast<f32>(_e1831));
                                let _e1837 = length(vec3<f32>(_e1833, _e1834, _e1835));
                                if ((_e1808 <= 0f) | (_e1837 <= 0f)) {
                                    total_u002e_sroa_u002e_6_u002e_2_ = _e247;
                                    total_u002e_sroa_u002e_4_u002e_2_ = _e245;
                                    total_u002e_sroa_u002e_0_u002e_2_ = _e243;
                                    weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e239;
                                } else {
                                    let _e1850 = (_e1837 - _e1808);
                                    let _e1855 = (select(0f, _e1850, (_e1850 > 0f)) * _e261);
                                    total_u002e_sroa_u002e_6_u002e_2_ = (_e247 + ((_e1835 / _e1837) * _e1855));
                                    total_u002e_sroa_u002e_4_u002e_2_ = (_e245 + ((_e1834 / _e1837) * _e1855));
                                    total_u002e_sroa_u002e_0_u002e_2_ = (_e243 + ((_e1833 / _e1837) * _e1855));
                                    weight_sum_u002e_sroa_u002e_0_u002e_2_ = (_e239 + _e261);
                                }
                            }
                        } else {
                            total_u002e_sroa_u002e_6_u002e_2_ = _e247;
                            total_u002e_sroa_u002e_4_u002e_2_ = _e245;
                            total_u002e_sroa_u002e_0_u002e_2_ = _e243;
                            weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e239;
                        }
                    } else {
                        total_u002e_sroa_u002e_6_u002e_2_ = _e247;
                        total_u002e_sroa_u002e_4_u002e_2_ = _e245;
                        total_u002e_sroa_u002e_0_u002e_2_ = _e243;
                        weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e239;
                    }
                    let _e1876 = total_u002e_sroa_u002e_6_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_6_u002e_2_ = _e1876;
                    let _e1879 = total_u002e_sroa_u002e_4_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_4_u002e_2_ = _e1879;
                    let _e1882 = total_u002e_sroa_u002e_0_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_0_u002e_2_ = _e1882;
                    let _e1885 = weight_sum_u002e_sroa_u002e_0_u002e_2_;
                    out_u002e_weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e1885;
                    let _e1888 = (_e241 + 1u);
                    if (_e1888 == _e55) {
                        total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e1876;
                        total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa = _e1879;
                        total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1882;
                        weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1885;
                        break;
                    } else {
                        weight_sum_u002e_sroa_u002e_0_u002e_090_ = _e1885;
                        index_u002e_sroa_u002e_0_u002e_089_ = _e1888;
                        total_u002e_sroa_u002e_0_u002e_088_ = _e1882;
                        total_u002e_sroa_u002e_4_u002e_087_ = _e1879;
                        total_u002e_sroa_u002e_6_u002e_086_ = _e1876;
                        continue;
                    }
                }
            }
            let _e1908 = total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
            let _e1910 = total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa;
            let _e1912 = total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e1914 = weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            if !((_e1914 <= 0f)) {
                let _e1921 = ((_e1912 / _e1914) * _e198);
                let _e1922 = ((_e1910 / _e1914) * _e198);
                let _e1923 = ((_e1908 / _e1914) * _e198);
                shift[0u] = bitcast<u32>(_e1921);
                shift[(0u + 1u)] = bitcast<u32>(_e1922);
                shift[(0u + 2u)] = bitcast<u32>(_e1923);
                if ((!((abs(_e1921) <= 1e30f)) | !((abs(_e1922) <= 1e30f))) | !((abs(_e1923) <= 1e30f))) {
                } else {
                    let _e1956 = storage_0_2_[((_e192 * 20u) + _e40)];
                    if (_e1956 < _e192) {
                        let _e1960 = ((_e1956 * 36u) + _e45);
                        let _e1965 = storage_0_4_[(_e1960 + 16u)];
                        let _e1971 = storage_0_4_[(_e1960 + 17u)];
                        let _e1977 = storage_0_4_[(_e1960 + 18u)];
                        let _e1983 = storage_0_4_[(_e1960 + 19u)];
                        w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1983);
                        z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1977);
                        y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1971);
                        x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1965);
                    } else {
                        w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    }
                    let _e1998 = w_u002e_sroa_u002e_0_u002e_0_;
                    let _e2000 = z_u002e_sroa_u002e_0_u002e_0_;
                    let _e2002 = y_u002e_sroa_u002e_0_u002e_0_;
                    let _e2004 = x_u002e_sroa_u002e_0_u002e_0_;
                    let _e2011 = ((_e1998 * _e1998) + ((_e2000 * _e2000) + ((_e2002 * _e2002) + (_e2004 * _e2004))));
                    _43_[0u] = bitcast<u32>((-(_e2004) / _e2011));
                    _43_[(0u + 1u)] = bitcast<u32>((-(_e2002) / _e2011));
                    _43_[(0u + 2u)] = bitcast<u32>((-(_e2000) / _e2011));
                    _43_[(0u + 3u)] = bitcast<u32>((_e1998 / _e2011));
                    let _e2041 = _43_[(0u + 3u)];
                    let _e2042 = bitcast<f32>(_e2041);
                    let _e2045 = _43_[0u];
                    let _e2046 = bitcast<f32>(_e2045);
                    let _e2051 = _43_[(0u + 1u)];
                    let _e2052 = bitcast<f32>(_e2051);
                    let _e2057 = _43_[(0u + 2u)];
                    let _e2058 = bitcast<f32>(_e2057);
                    let _e2063 = ((_e2042 * _e2042) - dot(vec3<f32>(_e2046, _e2052, _e2058), vec3<f32>(_e2046, _e2052, _e2058)));
                    let _e2066 = shift[0u];
                    let _e2067 = bitcast<f32>(_e2066);
                    let _e2072 = shift[(0u + 1u)];
                    let _e2073 = bitcast<f32>(_e2072);
                    let _e2078 = shift[(0u + 2u)];
                    let _e2079 = bitcast<f32>(_e2078);
                    let _e2087 = (dot(vec3<f32>(_e2067, _e2073, _e2079), vec3<f32>(_e2046, _e2052, _e2058)) * 2f);
                    let _e2107 = (_e2042 * 2f);
                    _42_[0u] = bitcast<u32>(((_e2107 * cross(vec3<f32>(_e2046, _e2052, _e2058), vec3<f32>(_e2067, _e2073, _e2079)).x) + ((_e2063 * _e2067) + (_e2046 * _e2087))));
                    _42_[(0u + 1u)] = bitcast<u32>((((_e2063 * _e2073) + (_e2052 * _e2087)) + (_e2107 * cross(vec3<f32>(_e2046, _e2052, _e2058), vec3<f32>(_e2067, _e2073, _e2079)).y)));
                    _42_[(0u + 2u)] = bitcast<u32>((((_e2063 * _e2079) + (_e2058 * _e2087)) + (_e2107 * cross(vec3<f32>(_e2046, _e2052, _e2058), vec3<f32>(_e2067, _e2073, _e2079)).z)));
                    let _e2129 = ((_e192 * 36u) + _e45);
                    let _e2132 = storage_0_4_[_e2129];
                    let _e2135 = (_e2129 + 1u);
                    let _e2138 = storage_0_4_[_e2135];
                    let _e2141 = (_e2129 + 2u);
                    let _e2144 = storage_0_4_[_e2141];
                    let _e2148 = _42_[0u];
                    let _e2155 = _42_[(0u + 1u)];
                    let _e2162 = _42_[(0u + 2u)];
                    storage_0_4_[_e2129] = bitcast<u32>((bitcast<f32>(_e2148) + bitcast<f32>(_e2132)));
                    storage_0_4_[_e2135] = bitcast<u32>((bitcast<f32>(_e2155) + bitcast<f32>(_e2138)));
                    storage_0_4_[_e2141] = bitcast<u32>((bitcast<f32>(_e2162) + bitcast<f32>(_e2144)));
                }
            }
        }
    }
    _RNvNtCs_12ornis_gpu_ik6solver15apply_effectors(_e45, _e40, _e60, _e50, _e55);
    let _e2176 = storage_0_0_[_e30];
    let _e2181 = storage_0_0_[(_e30 | 1u)];
    let _e2186 = storage_0_0_[(_e30 | 2u)];
    let _e2191 = storage_0_0_[(_e30 | 3u)];
    let _e2196 = storage_0_0_[(_e30 | 4u)];
    let _e2201 = storage_0_0_[(_e30 | 5u)];
    let _e2206 = storage_0_0_[(_e30 | 6u)];
    let _e2211 = storage_0_0_[(_e30 | 7u)];
    let _e2216 = storage_0_0_[(_e30 | 8u)];
    let _e2221 = storage_0_0_[(_e30 | 9u)];
    let _e2226 = storage_0_0_[(_e30 | 10u)];
    let _e2231 = storage_0_0_[(_e30 | 11u)];
    let _e2236 = storage_0_0_[(_e30 | 12u)];
    let _e2241 = storage_0_0_[(_e30 | 13u)];
    let _e2246 = storage_0_0_[(_e30 | 14u)];
    let _e2251 = storage_0_0_[(_e30 | 15u)];
    let _e2256 = storage_0_0_[(_e30 | 26u)];
    let _e2261 = storage_0_0_[(_e30 | 27u)];
    if (_e2261 == 0u) {
    } else {
        slot_index_u002e_sroa_u002e_0_ = 0u;
        loop {
            let _e2507 = slot_index_u002e_sroa_u002e_0_;
            let _e2511 = storage_0_6_[(_e2507 + _e2256)];
            let _e2513 = (_e2511 << 12u);
            if _e62 {
            } else {
                joint_u002e_sroa_u002e_0_1 = 0u;
                loop {
                    let _e2517 = joint_u002e_sroa_u002e_0_1;
                    let _e2520 = ((_e2517 * 36u) + _e45);
                    let _e2525 = storage_0_4_[(_e2520 + 8u)];
                    let _e2526 = bitcast<f32>(_e2525);
                    let _e2531 = storage_0_4_[(_e2520 + 9u)];
                    let _e2532 = bitcast<f32>(_e2531);
                    let _e2537 = storage_0_4_[(_e2520 + 10u)];
                    let _e2538 = bitcast<f32>(_e2537);
                    let _e2543 = storage_0_4_[(_e2520 + 4u)];
                    let _e2544 = bitcast<f32>(_e2543);
                    let _e2549 = storage_0_4_[(_e2520 + 5u)];
                    let _e2550 = bitcast<f32>(_e2549);
                    let _e2555 = storage_0_4_[(_e2520 + 6u)];
                    let _e2556 = bitcast<f32>(_e2555);
                    let _e2561 = storage_0_4_[(_e2520 + 7u)];
                    let _e2562 = bitcast<f32>(_e2561);
                    let _e2565 = storage_0_4_[_e2520];
                    let _e2570 = storage_0_4_[(_e2520 + 1u)];
                    let _e2575 = storage_0_4_[(_e2520 + 2u)];
                    let _e2576 = (_e2544 + _e2544);
                    let _e2577 = (_e2550 + _e2550);
                    let _e2578 = (_e2556 + _e2556);
                    let _e2579 = (_e2576 * _e2544);
                    let _e2580 = (_e2577 * _e2544);
                    let _e2581 = (_e2578 * _e2544);
                    let _e2582 = (_e2577 * _e2550);
                    let _e2583 = (_e2578 * _e2550);
                    let _e2584 = (_e2578 * _e2556);
                    let _e2585 = (_e2576 * _e2562);
                    let _e2586 = (_e2577 * _e2562);
                    let _e2587 = (_e2578 * _e2562);
                    local[0u] = bitcast<u32>(((1f - (_e2582 + _e2584)) * _e2526));
                    local[(0u + 1u)] = bitcast<u32>(((_e2580 + _e2587) * _e2526));
                    local[(0u + 2u)] = bitcast<u32>(((_e2581 - _e2586) * _e2526));
                    local[(0u + 3u)] = bitcast<u32>((_e2526 * 0f));
                    local[(0u + 4u)] = bitcast<u32>(((_e2580 - _e2587) * _e2532));
                    local[(0u + 5u)] = bitcast<u32>(((1f - (_e2579 + _e2584)) * _e2532));
                    local[(0u + 6u)] = bitcast<u32>(((_e2583 + _e2585) * _e2532));
                    local[(0u + 7u)] = bitcast<u32>((_e2532 * 0f));
                    local[(0u + 8u)] = bitcast<u32>(((_e2581 + _e2586) * _e2538));
                    local[(0u + 9u)] = bitcast<u32>(((_e2583 - _e2585) * _e2538));
                    local[(0u + 10u)] = bitcast<u32>(((1f - (_e2579 + _e2582)) * _e2538));
                    local[(0u + 11u)] = bitcast<u32>((_e2538 * 0f));
                    local[(0u + 12u)] = _e2565;
                    local[(0u + 13u)] = _e2570;
                    local[(0u + 14u)] = _e2575;
                    local[(0u + 15u)] = bitcast<u32>(1f);
                    let _e2669 = storage_0_2_[((_e2517 * 20u) + _e40)];
                    if (_e2669 < _e2517) {
                        let _e2673 = ((_e2669 << 5u) + _e2513);
                        let _e2676 = storage_0_5_[_e2673];
                        let _e2681 = storage_0_5_[(_e2673 | 1u)];
                        let _e2686 = storage_0_5_[(_e2673 | 2u)];
                        let _e2691 = storage_0_5_[(_e2673 | 3u)];
                        let _e2696 = storage_0_5_[(_e2673 | 4u)];
                        let _e2701 = storage_0_5_[(_e2673 | 5u)];
                        let _e2706 = storage_0_5_[(_e2673 | 6u)];
                        let _e2711 = storage_0_5_[(_e2673 | 7u)];
                        let _e2716 = storage_0_5_[(_e2673 | 8u)];
                        let _e2721 = storage_0_5_[(_e2673 | 9u)];
                        let _e2726 = storage_0_5_[(_e2673 | 10u)];
                        let _e2731 = storage_0_5_[(_e2673 | 11u)];
                        let _e2736 = storage_0_5_[(_e2673 | 12u)];
                        let _e2741 = storage_0_5_[(_e2673 | 13u)];
                        let _e2746 = storage_0_5_[(_e2673 | 14u)];
                        let _e2751 = storage_0_5_[(_e2673 | 15u)];
                        _32_[0u] = _e2676;
                        _32_[(0u + 1u)] = _e2681;
                        _32_[(0u + 2u)] = _e2686;
                        _32_[(0u + 3u)] = _e2691;
                        _32_[(0u + 4u)] = _e2696;
                        _32_[(0u + 5u)] = _e2701;
                        _32_[(0u + 6u)] = _e2706;
                        _32_[(0u + 7u)] = _e2711;
                        _32_[(0u + 8u)] = _e2716;
                        _32_[(0u + 9u)] = _e2721;
                        _32_[(0u + 10u)] = _e2726;
                        _32_[(0u + 11u)] = _e2731;
                        _32_[(0u + 12u)] = _e2736;
                        _32_[(0u + 13u)] = _e2741;
                        _32_[(0u + 14u)] = _e2746;
                        _32_[(0u + 15u)] = _e2751;
                        let _e2786 = _32_[0u];
                        let _e2787 = bitcast<f32>(_e2786);
                        let _e2792 = _32_[(0u + 1u)];
                        let _e2793 = bitcast<f32>(_e2792);
                        let _e2798 = _32_[(0u + 2u)];
                        let _e2799 = bitcast<f32>(_e2798);
                        let _e2804 = _32_[(0u + 3u)];
                        let _e2805 = bitcast<f32>(_e2804);
                        let _e2810 = _32_[(0u + 4u)];
                        let _e2811 = bitcast<f32>(_e2810);
                        let _e2816 = _32_[(0u + 5u)];
                        let _e2817 = bitcast<f32>(_e2816);
                        let _e2822 = _32_[(0u + 6u)];
                        let _e2823 = bitcast<f32>(_e2822);
                        let _e2828 = _32_[(0u + 7u)];
                        let _e2829 = bitcast<f32>(_e2828);
                        let _e2834 = _32_[(0u + 8u)];
                        let _e2835 = bitcast<f32>(_e2834);
                        let _e2840 = _32_[(0u + 9u)];
                        let _e2841 = bitcast<f32>(_e2840);
                        let _e2846 = _32_[(0u + 10u)];
                        let _e2847 = bitcast<f32>(_e2846);
                        let _e2852 = _32_[(0u + 11u)];
                        let _e2853 = bitcast<f32>(_e2852);
                        let _e2858 = _32_[(0u + 12u)];
                        let _e2859 = bitcast<f32>(_e2858);
                        let _e2864 = _32_[(0u + 13u)];
                        let _e2865 = bitcast<f32>(_e2864);
                        let _e2870 = _32_[(0u + 14u)];
                        let _e2871 = bitcast<f32>(_e2870);
                        let _e2876 = _32_[(0u + 15u)];
                        let _e2877 = bitcast<f32>(_e2876);
                        let _e2880 = local[0u];
                        let _e2881 = bitcast<f32>(_e2880);
                        let _e2887 = local[(0u + 1u)];
                        let _e2888 = bitcast<f32>(_e2887);
                        let _e2895 = local[(0u + 2u)];
                        let _e2896 = bitcast<f32>(_e2895);
                        let _e2903 = local[(0u + 3u)];
                        let _e2904 = bitcast<f32>(_e2903);
                        let _e2932 = local[(0u + 4u)];
                        let _e2933 = bitcast<f32>(_e2932);
                        let _e2938 = local[(0u + 5u)];
                        let _e2939 = bitcast<f32>(_e2938);
                        let _e2944 = local[(0u + 6u)];
                        let _e2945 = bitcast<f32>(_e2944);
                        let _e2950 = local[(0u + 7u)];
                        let _e2951 = bitcast<f32>(_e2950);
                        let _e2984 = local[(0u + 8u)];
                        let _e2985 = bitcast<f32>(_e2984);
                        let _e2990 = local[(0u + 9u)];
                        let _e2991 = bitcast<f32>(_e2990);
                        let _e2996 = local[(0u + 10u)];
                        let _e2997 = bitcast<f32>(_e2996);
                        let _e3002 = local[(0u + 11u)];
                        let _e3003 = bitcast<f32>(_e3002);
                        let _e3036 = local[(0u + 12u)];
                        let _e3037 = bitcast<f32>(_e3036);
                        let _e3042 = local[(0u + 13u)];
                        let _e3043 = bitcast<f32>(_e3042);
                        let _e3048 = local[(0u + 14u)];
                        let _e3049 = bitcast<f32>(_e3048);
                        let _e3054 = local[(0u + 15u)];
                        let _e3055 = bitcast<f32>(_e3054);
                        model[0u] = bitcast<u32>(((((_e2787 * _e2881) + (_e2811 * _e2888)) + (_e2835 * _e2896)) + (_e2859 * _e2904)));
                        model[(0u + 1u)] = bitcast<u32>(((((_e2793 * _e2881) + (_e2817 * _e2888)) + (_e2841 * _e2896)) + (_e2865 * _e2904)));
                        model[(0u + 2u)] = bitcast<u32>(((((_e2799 * _e2881) + (_e2823 * _e2888)) + (_e2847 * _e2896)) + (_e2871 * _e2904)));
                        model[(0u + 3u)] = bitcast<u32>(((((_e2805 * _e2881) + (_e2829 * _e2888)) + (_e2853 * _e2896)) + (_e2877 * _e2904)));
                        model[(0u + 4u)] = bitcast<u32>(((((_e2787 * _e2933) + (_e2811 * _e2939)) + (_e2835 * _e2945)) + (_e2859 * _e2951)));
                        model[(0u + 5u)] = bitcast<u32>(((((_e2793 * _e2933) + (_e2817 * _e2939)) + (_e2841 * _e2945)) + (_e2865 * _e2951)));
                        model[(0u + 6u)] = bitcast<u32>(((((_e2799 * _e2933) + (_e2823 * _e2939)) + (_e2847 * _e2945)) + (_e2871 * _e2951)));
                        model[(0u + 7u)] = bitcast<u32>(((((_e2805 * _e2933) + (_e2829 * _e2939)) + (_e2853 * _e2945)) + (_e2877 * _e2951)));
                        model[(0u + 8u)] = bitcast<u32>(((((_e2787 * _e2985) + (_e2811 * _e2991)) + (_e2835 * _e2997)) + (_e2859 * _e3003)));
                        model[(0u + 9u)] = bitcast<u32>(((((_e2793 * _e2985) + (_e2817 * _e2991)) + (_e2841 * _e2997)) + (_e2865 * _e3003)));
                        model[(0u + 10u)] = bitcast<u32>(((((_e2799 * _e2985) + (_e2823 * _e2991)) + (_e2847 * _e2997)) + (_e2871 * _e3003)));
                        model[(0u + 11u)] = bitcast<u32>(((((_e2805 * _e2985) + (_e2829 * _e2991)) + (_e2853 * _e2997)) + (_e2877 * _e3003)));
                        model[(0u + 12u)] = bitcast<u32>(((((_e2787 * _e3037) + (_e2811 * _e3043)) + (_e2835 * _e3049)) + (_e2859 * _e3055)));
                        model[(0u + 13u)] = bitcast<u32>(((((_e2793 * _e3037) + (_e2817 * _e3043)) + (_e2841 * _e3049)) + (_e2865 * _e3055)));
                        model[(0u + 14u)] = bitcast<u32>(((((_e2799 * _e3037) + (_e2823 * _e3043)) + (_e2847 * _e3049)) + (_e2871 * _e3055)));
                        model[(0u + 15u)] = bitcast<u32>(((((_e2805 * _e3037) + (_e2829 * _e3043)) + (_e2853 * _e3049)) + (_e2877 * _e3055)));
                    } else {
                        unnamed_2[0u] = _e2176;
                        unnamed_2[(0u + 1u)] = _e2181;
                        unnamed_2[(0u + 2u)] = _e2186;
                        unnamed_2[(0u + 3u)] = _e2191;
                        unnamed_2[(0u + 4u)] = _e2196;
                        unnamed_2[(0u + 5u)] = _e2201;
                        unnamed_2[(0u + 6u)] = _e2206;
                        unnamed_2[(0u + 7u)] = _e2211;
                        unnamed_2[(0u + 8u)] = _e2216;
                        unnamed_2[(0u + 9u)] = _e2221;
                        unnamed_2[(0u + 10u)] = _e2226;
                        unnamed_2[(0u + 11u)] = _e2231;
                        unnamed_2[(0u + 12u)] = _e2236;
                        unnamed_2[(0u + 13u)] = _e2241;
                        unnamed_2[(0u + 14u)] = _e2246;
                        unnamed_2[(0u + 15u)] = _e2251;
                        let _e3196 = unnamed_2[0u];
                        let _e3197 = bitcast<f32>(_e3196);
                        let _e3202 = unnamed_2[(0u + 1u)];
                        let _e3203 = bitcast<f32>(_e3202);
                        let _e3208 = unnamed_2[(0u + 2u)];
                        let _e3209 = bitcast<f32>(_e3208);
                        let _e3214 = unnamed_2[(0u + 3u)];
                        let _e3215 = bitcast<f32>(_e3214);
                        let _e3220 = unnamed_2[(0u + 4u)];
                        let _e3221 = bitcast<f32>(_e3220);
                        let _e3226 = unnamed_2[(0u + 5u)];
                        let _e3227 = bitcast<f32>(_e3226);
                        let _e3232 = unnamed_2[(0u + 6u)];
                        let _e3233 = bitcast<f32>(_e3232);
                        let _e3238 = unnamed_2[(0u + 7u)];
                        let _e3239 = bitcast<f32>(_e3238);
                        let _e3244 = unnamed_2[(0u + 8u)];
                        let _e3245 = bitcast<f32>(_e3244);
                        let _e3250 = unnamed_2[(0u + 9u)];
                        let _e3251 = bitcast<f32>(_e3250);
                        let _e3256 = unnamed_2[(0u + 10u)];
                        let _e3257 = bitcast<f32>(_e3256);
                        let _e3262 = unnamed_2[(0u + 11u)];
                        let _e3263 = bitcast<f32>(_e3262);
                        let _e3268 = unnamed_2[(0u + 12u)];
                        let _e3269 = bitcast<f32>(_e3268);
                        let _e3274 = unnamed_2[(0u + 13u)];
                        let _e3275 = bitcast<f32>(_e3274);
                        let _e3280 = unnamed_2[(0u + 14u)];
                        let _e3281 = bitcast<f32>(_e3280);
                        let _e3286 = unnamed_2[(0u + 15u)];
                        let _e3287 = bitcast<f32>(_e3286);
                        let _e3290 = local[0u];
                        let _e3291 = bitcast<f32>(_e3290);
                        let _e3297 = local[(0u + 1u)];
                        let _e3298 = bitcast<f32>(_e3297);
                        let _e3305 = local[(0u + 2u)];
                        let _e3306 = bitcast<f32>(_e3305);
                        let _e3313 = local[(0u + 3u)];
                        let _e3314 = bitcast<f32>(_e3313);
                        let _e3342 = local[(0u + 4u)];
                        let _e3343 = bitcast<f32>(_e3342);
                        let _e3348 = local[(0u + 5u)];
                        let _e3349 = bitcast<f32>(_e3348);
                        let _e3354 = local[(0u + 6u)];
                        let _e3355 = bitcast<f32>(_e3354);
                        let _e3360 = local[(0u + 7u)];
                        let _e3361 = bitcast<f32>(_e3360);
                        let _e3394 = local[(0u + 8u)];
                        let _e3395 = bitcast<f32>(_e3394);
                        let _e3400 = local[(0u + 9u)];
                        let _e3401 = bitcast<f32>(_e3400);
                        let _e3406 = local[(0u + 10u)];
                        let _e3407 = bitcast<f32>(_e3406);
                        let _e3412 = local[(0u + 11u)];
                        let _e3413 = bitcast<f32>(_e3412);
                        let _e3446 = local[(0u + 12u)];
                        let _e3447 = bitcast<f32>(_e3446);
                        let _e3452 = local[(0u + 13u)];
                        let _e3453 = bitcast<f32>(_e3452);
                        let _e3458 = local[(0u + 14u)];
                        let _e3459 = bitcast<f32>(_e3458);
                        let _e3464 = local[(0u + 15u)];
                        let _e3465 = bitcast<f32>(_e3464);
                        model[0u] = bitcast<u32>(((((_e3197 * _e3291) + (_e3221 * _e3298)) + (_e3245 * _e3306)) + (_e3269 * _e3314)));
                        model[(0u + 1u)] = bitcast<u32>(((((_e3203 * _e3291) + (_e3227 * _e3298)) + (_e3251 * _e3306)) + (_e3275 * _e3314)));
                        model[(0u + 2u)] = bitcast<u32>(((((_e3209 * _e3291) + (_e3233 * _e3298)) + (_e3257 * _e3306)) + (_e3281 * _e3314)));
                        model[(0u + 3u)] = bitcast<u32>(((((_e3215 * _e3291) + (_e3239 * _e3298)) + (_e3263 * _e3306)) + (_e3287 * _e3314)));
                        model[(0u + 4u)] = bitcast<u32>(((((_e3197 * _e3343) + (_e3221 * _e3349)) + (_e3245 * _e3355)) + (_e3269 * _e3361)));
                        model[(0u + 5u)] = bitcast<u32>(((((_e3203 * _e3343) + (_e3227 * _e3349)) + (_e3251 * _e3355)) + (_e3275 * _e3361)));
                        model[(0u + 6u)] = bitcast<u32>(((((_e3209 * _e3343) + (_e3233 * _e3349)) + (_e3257 * _e3355)) + (_e3281 * _e3361)));
                        model[(0u + 7u)] = bitcast<u32>(((((_e3215 * _e3343) + (_e3239 * _e3349)) + (_e3263 * _e3355)) + (_e3287 * _e3361)));
                        model[(0u + 8u)] = bitcast<u32>(((((_e3197 * _e3395) + (_e3221 * _e3401)) + (_e3245 * _e3407)) + (_e3269 * _e3413)));
                        model[(0u + 9u)] = bitcast<u32>(((((_e3203 * _e3395) + (_e3227 * _e3401)) + (_e3251 * _e3407)) + (_e3275 * _e3413)));
                        model[(0u + 10u)] = bitcast<u32>(((((_e3209 * _e3395) + (_e3233 * _e3401)) + (_e3257 * _e3407)) + (_e3281 * _e3413)));
                        model[(0u + 11u)] = bitcast<u32>(((((_e3215 * _e3395) + (_e3239 * _e3401)) + (_e3263 * _e3407)) + (_e3287 * _e3413)));
                        model[(0u + 12u)] = bitcast<u32>(((((_e3197 * _e3447) + (_e3221 * _e3453)) + (_e3245 * _e3459)) + (_e3269 * _e3465)));
                        model[(0u + 13u)] = bitcast<u32>(((((_e3203 * _e3447) + (_e3227 * _e3453)) + (_e3251 * _e3459)) + (_e3275 * _e3465)));
                        model[(0u + 14u)] = bitcast<u32>(((((_e3209 * _e3447) + (_e3233 * _e3453)) + (_e3257 * _e3459)) + (_e3281 * _e3465)));
                        model[(0u + 15u)] = bitcast<u32>(((((_e3215 * _e3447) + (_e3239 * _e3453)) + (_e3263 * _e3459)) + (_e3287 * _e3465)));
                    }
                    let _e3574 = model[(0u + 3u)];
                    let _e3577 = model[(0u + 2u)];
                    let _e3580 = model[(0u + 1u)];
                    let _e3583 = model[0u];
                    let _e3586 = model[(0u + 15u)];
                    let _e3589 = model[(0u + 14u)];
                    let _e3592 = model[(0u + 13u)];
                    let _e3595 = model[(0u + 12u)];
                    let _e3598 = model[(0u + 11u)];
                    let _e3601 = model[(0u + 10u)];
                    let _e3604 = model[(0u + 9u)];
                    let _e3607 = model[(0u + 8u)];
                    let _e3610 = model[(0u + 7u)];
                    let _e3613 = model[(0u + 6u)];
                    let _e3616 = model[(0u + 5u)];
                    let _e3619 = model[(0u + 4u)];
                    let _e3622 = ((_e2517 << 5u) + _e2513);
                    storage_0_5_[_e3622] = _e3583;
                    storage_0_5_[(_e3622 | 1u)] = _e3580;
                    storage_0_5_[(_e3622 | 2u)] = _e3577;
                    storage_0_5_[(_e3622 | 3u)] = _e3574;
                    storage_0_5_[(_e3622 | 4u)] = _e3619;
                    storage_0_5_[(_e3622 | 5u)] = _e3616;
                    storage_0_5_[(_e3622 | 6u)] = _e3613;
                    storage_0_5_[(_e3622 | 7u)] = _e3610;
                    storage_0_5_[(_e3622 | 8u)] = _e3607;
                    storage_0_5_[(_e3622 | 9u)] = _e3604;
                    storage_0_5_[(_e3622 | 10u)] = _e3601;
                    storage_0_5_[(_e3622 | 11u)] = _e3598;
                    storage_0_5_[(_e3622 | 12u)] = _e3595;
                    storage_0_5_[(_e3622 | 13u)] = _e3592;
                    storage_0_5_[(_e3622 | 14u)] = _e3589;
                    storage_0_5_[(_e3622 | 15u)] = _e3586;
                    let _e3686 = (_e2517 + 1u);
                    if (_e3686 == _e60) {
                        joint_u002e_sroa_u002e_0_ = 0u;
                        break;
                    } else {
                        joint_u002e_sroa_u002e_0_1 = _e3686;
                        continue;
                    }
                }
                loop {
                    let _e3702 = joint_u002e_sroa_u002e_0_;
                    let _e3705 = ((_e3702 << 5u) + _e2513);
                    let _e3708 = storage_0_5_[_e3705];
                    let _e3710 = (_e3705 | 1u);
                    let _e3713 = storage_0_5_[_e3710];
                    let _e3715 = (_e3705 | 2u);
                    let _e3718 = storage_0_5_[_e3715];
                    let _e3720 = (_e3705 | 3u);
                    let _e3723 = storage_0_5_[_e3720];
                    let _e3725 = (_e3705 | 4u);
                    let _e3728 = storage_0_5_[_e3725];
                    let _e3730 = (_e3705 | 5u);
                    let _e3733 = storage_0_5_[_e3730];
                    let _e3735 = (_e3705 | 6u);
                    let _e3738 = storage_0_5_[_e3735];
                    let _e3740 = (_e3705 | 7u);
                    let _e3743 = storage_0_5_[_e3740];
                    let _e3745 = (_e3705 | 8u);
                    let _e3748 = storage_0_5_[_e3745];
                    let _e3750 = (_e3705 | 9u);
                    let _e3753 = storage_0_5_[_e3750];
                    let _e3755 = (_e3705 | 10u);
                    let _e3758 = storage_0_5_[_e3755];
                    let _e3760 = (_e3705 | 11u);
                    let _e3763 = storage_0_5_[_e3760];
                    let _e3765 = (_e3705 | 12u);
                    let _e3768 = storage_0_5_[_e3765];
                    let _e3770 = (_e3705 | 13u);
                    let _e3773 = storage_0_5_[_e3770];
                    let _e3775 = (_e3705 | 14u);
                    let _e3778 = storage_0_5_[_e3775];
                    let _e3780 = (_e3705 | 15u);
                    let _e3783 = storage_0_5_[_e3780];
                    model1_[0u] = _e3708;
                    model1_[(0u + 1u)] = _e3713;
                    model1_[(0u + 2u)] = _e3718;
                    model1_[(0u + 3u)] = _e3723;
                    model1_[(0u + 4u)] = _e3728;
                    model1_[(0u + 5u)] = _e3733;
                    model1_[(0u + 6u)] = _e3738;
                    model1_[(0u + 7u)] = _e3743;
                    model1_[(0u + 8u)] = _e3748;
                    model1_[(0u + 9u)] = _e3753;
                    model1_[(0u + 10u)] = _e3758;
                    model1_[(0u + 11u)] = _e3763;
                    model1_[(0u + 12u)] = _e3768;
                    model1_[(0u + 13u)] = _e3773;
                    model1_[(0u + 14u)] = _e3778;
                    model1_[(0u + 15u)] = _e3783;
                    let _e3818 = ((_e3702 * 20u) + _e40);
                    let _e3823 = storage_0_2_[(_e3818 + 4u)];
                    let _e3828 = storage_0_2_[(_e3818 + 5u)];
                    let _e3833 = storage_0_2_[(_e3818 + 6u)];
                    let _e3838 = storage_0_2_[(_e3818 + 7u)];
                    let _e3843 = storage_0_2_[(_e3818 + 8u)];
                    let _e3848 = storage_0_2_[(_e3818 + 9u)];
                    let _e3853 = storage_0_2_[(_e3818 + 10u)];
                    let _e3858 = storage_0_2_[(_e3818 + 11u)];
                    let _e3863 = storage_0_2_[(_e3818 + 12u)];
                    let _e3868 = storage_0_2_[(_e3818 + 13u)];
                    let _e3873 = storage_0_2_[(_e3818 + 14u)];
                    let _e3878 = storage_0_2_[(_e3818 + 15u)];
                    let _e3883 = storage_0_2_[(_e3818 + 16u)];
                    let _e3888 = storage_0_2_[(_e3818 + 17u)];
                    let _e3893 = storage_0_2_[(_e3818 + 18u)];
                    let _e3898 = storage_0_2_[(_e3818 + 19u)];
                    inverse_bind[0u] = _e3823;
                    inverse_bind[(0u + 1u)] = _e3828;
                    inverse_bind[(0u + 2u)] = _e3833;
                    inverse_bind[(0u + 3u)] = _e3838;
                    inverse_bind[(0u + 4u)] = _e3843;
                    inverse_bind[(0u + 5u)] = _e3848;
                    inverse_bind[(0u + 6u)] = _e3853;
                    inverse_bind[(0u + 7u)] = _e3858;
                    inverse_bind[(0u + 8u)] = _e3863;
                    inverse_bind[(0u + 9u)] = _e3868;
                    inverse_bind[(0u + 10u)] = _e3873;
                    inverse_bind[(0u + 11u)] = _e3878;
                    inverse_bind[(0u + 12u)] = _e3883;
                    inverse_bind[(0u + 13u)] = _e3888;
                    inverse_bind[(0u + 14u)] = _e3893;
                    inverse_bind[(0u + 15u)] = _e3898;
                    let _e3933 = model1_[0u];
                    let _e3934 = bitcast<f32>(_e3933);
                    let _e3939 = model1_[(0u + 1u)];
                    let _e3940 = bitcast<f32>(_e3939);
                    let _e3945 = model1_[(0u + 2u)];
                    let _e3946 = bitcast<f32>(_e3945);
                    let _e3951 = model1_[(0u + 3u)];
                    let _e3952 = bitcast<f32>(_e3951);
                    let _e3957 = model1_[(0u + 4u)];
                    let _e3958 = bitcast<f32>(_e3957);
                    let _e3963 = model1_[(0u + 5u)];
                    let _e3964 = bitcast<f32>(_e3963);
                    let _e3969 = model1_[(0u + 6u)];
                    let _e3970 = bitcast<f32>(_e3969);
                    let _e3975 = model1_[(0u + 7u)];
                    let _e3976 = bitcast<f32>(_e3975);
                    let _e3981 = model1_[(0u + 8u)];
                    let _e3982 = bitcast<f32>(_e3981);
                    let _e3987 = model1_[(0u + 9u)];
                    let _e3988 = bitcast<f32>(_e3987);
                    let _e3993 = model1_[(0u + 10u)];
                    let _e3994 = bitcast<f32>(_e3993);
                    let _e3999 = model1_[(0u + 11u)];
                    let _e4000 = bitcast<f32>(_e3999);
                    let _e4005 = model1_[(0u + 12u)];
                    let _e4006 = bitcast<f32>(_e4005);
                    let _e4011 = model1_[(0u + 13u)];
                    let _e4012 = bitcast<f32>(_e4011);
                    let _e4017 = model1_[(0u + 14u)];
                    let _e4018 = bitcast<f32>(_e4017);
                    let _e4023 = model1_[(0u + 15u)];
                    let _e4024 = bitcast<f32>(_e4023);
                    let _e4027 = inverse_bind[0u];
                    let _e4028 = bitcast<f32>(_e4027);
                    let _e4034 = inverse_bind[(0u + 1u)];
                    let _e4035 = bitcast<f32>(_e4034);
                    let _e4042 = inverse_bind[(0u + 2u)];
                    let _e4043 = bitcast<f32>(_e4042);
                    let _e4050 = inverse_bind[(0u + 3u)];
                    let _e4051 = bitcast<f32>(_e4050);
                    let _e4079 = inverse_bind[(0u + 4u)];
                    let _e4080 = bitcast<f32>(_e4079);
                    let _e4085 = inverse_bind[(0u + 5u)];
                    let _e4086 = bitcast<f32>(_e4085);
                    let _e4091 = inverse_bind[(0u + 6u)];
                    let _e4092 = bitcast<f32>(_e4091);
                    let _e4097 = inverse_bind[(0u + 7u)];
                    let _e4098 = bitcast<f32>(_e4097);
                    let _e4131 = inverse_bind[(0u + 8u)];
                    let _e4132 = bitcast<f32>(_e4131);
                    let _e4137 = inverse_bind[(0u + 9u)];
                    let _e4138 = bitcast<f32>(_e4137);
                    let _e4143 = inverse_bind[(0u + 10u)];
                    let _e4144 = bitcast<f32>(_e4143);
                    let _e4149 = inverse_bind[(0u + 11u)];
                    let _e4150 = bitcast<f32>(_e4149);
                    let _e4183 = inverse_bind[(0u + 12u)];
                    let _e4184 = bitcast<f32>(_e4183);
                    let _e4189 = inverse_bind[(0u + 13u)];
                    let _e4190 = bitcast<f32>(_e4189);
                    let _e4195 = inverse_bind[(0u + 14u)];
                    let _e4196 = bitcast<f32>(_e4195);
                    let _e4201 = inverse_bind[(0u + 15u)];
                    let _e4202 = bitcast<f32>(_e4201);
                    skin[0u] = bitcast<u32>(((((_e3934 * _e4028) + (_e3958 * _e4035)) + (_e3982 * _e4043)) + (_e4006 * _e4051)));
                    skin[(0u + 1u)] = bitcast<u32>(((((_e3940 * _e4028) + (_e3964 * _e4035)) + (_e3988 * _e4043)) + (_e4012 * _e4051)));
                    skin[(0u + 2u)] = bitcast<u32>(((((_e3946 * _e4028) + (_e3970 * _e4035)) + (_e3994 * _e4043)) + (_e4018 * _e4051)));
                    skin[(0u + 3u)] = bitcast<u32>(((((_e3952 * _e4028) + (_e3976 * _e4035)) + (_e4000 * _e4043)) + (_e4024 * _e4051)));
                    skin[(0u + 4u)] = bitcast<u32>(((((_e3934 * _e4080) + (_e3958 * _e4086)) + (_e3982 * _e4092)) + (_e4006 * _e4098)));
                    skin[(0u + 5u)] = bitcast<u32>(((((_e3940 * _e4080) + (_e3964 * _e4086)) + (_e3988 * _e4092)) + (_e4012 * _e4098)));
                    skin[(0u + 6u)] = bitcast<u32>(((((_e3946 * _e4080) + (_e3970 * _e4086)) + (_e3994 * _e4092)) + (_e4018 * _e4098)));
                    skin[(0u + 7u)] = bitcast<u32>(((((_e3952 * _e4080) + (_e3976 * _e4086)) + (_e4000 * _e4092)) + (_e4024 * _e4098)));
                    skin[(0u + 8u)] = bitcast<u32>(((((_e3934 * _e4132) + (_e3958 * _e4138)) + (_e3982 * _e4144)) + (_e4006 * _e4150)));
                    skin[(0u + 9u)] = bitcast<u32>(((((_e3940 * _e4132) + (_e3964 * _e4138)) + (_e3988 * _e4144)) + (_e4012 * _e4150)));
                    skin[(0u + 10u)] = bitcast<u32>(((((_e3946 * _e4132) + (_e3970 * _e4138)) + (_e3994 * _e4144)) + (_e4018 * _e4150)));
                    skin[(0u + 11u)] = bitcast<u32>(((((_e3952 * _e4132) + (_e3976 * _e4138)) + (_e4000 * _e4144)) + (_e4024 * _e4150)));
                    skin[(0u + 12u)] = bitcast<u32>(((((_e3934 * _e4184) + (_e3958 * _e4190)) + (_e3982 * _e4196)) + (_e4006 * _e4202)));
                    skin[(0u + 13u)] = bitcast<u32>(((((_e3940 * _e4184) + (_e3964 * _e4190)) + (_e3988 * _e4196)) + (_e4012 * _e4202)));
                    skin[(0u + 14u)] = bitcast<u32>(((((_e3946 * _e4184) + (_e3970 * _e4190)) + (_e3994 * _e4196)) + (_e4018 * _e4202)));
                    skin[(0u + 15u)] = bitcast<u32>(((((_e3952 * _e4184) + (_e3976 * _e4190)) + (_e4000 * _e4196)) + (_e4024 * _e4202)));
                    let _e4311 = skin[(0u + 15u)];
                    let _e4314 = skin[(0u + 14u)];
                    let _e4317 = skin[(0u + 13u)];
                    let _e4320 = skin[(0u + 12u)];
                    let _e4323 = skin[(0u + 11u)];
                    let _e4326 = skin[(0u + 10u)];
                    let _e4329 = skin[(0u + 9u)];
                    let _e4332 = skin[(0u + 8u)];
                    let _e4335 = skin[(0u + 7u)];
                    let _e4338 = skin[(0u + 6u)];
                    let _e4341 = skin[(0u + 5u)];
                    let _e4344 = skin[(0u + 4u)];
                    let _e4347 = skin[(0u + 3u)];
                    let _e4350 = skin[(0u + 2u)];
                    let _e4353 = skin[(0u + 1u)];
                    let _e4356 = skin[0u];
                    storage_0_5_[_e3705] = _e4356;
                    storage_0_5_[_e3710] = _e4353;
                    storage_0_5_[_e3715] = _e4350;
                    storage_0_5_[_e3720] = _e4347;
                    storage_0_5_[_e3725] = _e4344;
                    storage_0_5_[_e3730] = _e4341;
                    storage_0_5_[_e3735] = _e4338;
                    storage_0_5_[_e3740] = _e4335;
                    storage_0_5_[_e3745] = _e4332;
                    storage_0_5_[_e3750] = _e4329;
                    storage_0_5_[_e3755] = _e4326;
                    storage_0_5_[_e3760] = _e4323;
                    storage_0_5_[_e3765] = _e4320;
                    storage_0_5_[_e3770] = _e4317;
                    storage_0_5_[_e3775] = _e4314;
                    storage_0_5_[_e3780] = _e4311;
                    let _e4391 = skin[0u];
                    let _e4392 = bitcast<f32>(_e4391);
                    let _e4397 = skin[(0u + 1u)];
                    let _e4398 = bitcast<f32>(_e4397);
                    let _e4403 = skin[(0u + 2u)];
                    let _e4404 = bitcast<f32>(_e4403);
                    let _e4409 = skin[(0u + 4u)];
                    let _e4410 = bitcast<f32>(_e4409);
                    let _e4415 = skin[(0u + 5u)];
                    let _e4416 = bitcast<f32>(_e4415);
                    let _e4421 = skin[(0u + 6u)];
                    let _e4422 = bitcast<f32>(_e4421);
                    let _e4427 = skin[(0u + 8u)];
                    let _e4428 = bitcast<f32>(_e4427);
                    let _e4433 = skin[(0u + 9u)];
                    let _e4434 = bitcast<f32>(_e4433);
                    let _e4439 = skin[(0u + 10u)];
                    let _e4440 = bitcast<f32>(_e4439);
                    let _e4455 = dot(vec3<f32>(cross(vec3<f32>(_e4392, _e4398, _e4404), vec3<f32>(_e4410, _e4416, _e4422)).x, cross(vec3<f32>(_e4392, _e4398, _e4404), vec3<f32>(_e4410, _e4416, _e4422)).y, cross(vec3<f32>(_e4392, _e4398, _e4404), vec3<f32>(_e4410, _e4416, _e4422)).z), vec3<f32>(_e4428, _e4434, _e4440));
                    let _e4468 = select((1f / _e4455), 0f, (!((abs(_e4455) <= 1e30f)) | !((abs(_e4455) >= 0.000000000001f))));
                    if (_e4468 == 0f) {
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
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e4392, _e4398, _e4404), vec3<f32>(_e4410, _e4416, _e4422)).z * _e4468);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e4392, _e4398, _e4404), vec3<f32>(_e4410, _e4416, _e4422)).y * _e4468);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e4392, _e4398, _e4404), vec3<f32>(_e4410, _e4416, _e4422)).x * _e4468);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_ = (_e4468 * cross(vec3<f32>(_e4428, _e4434, _e4440), vec3<f32>(_e4392, _e4398, _e4404)).z);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_ = (_e4468 * cross(vec3<f32>(_e4428, _e4434, _e4440), vec3<f32>(_e4392, _e4398, _e4404)).y);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_ = (_e4468 * cross(vec3<f32>(_e4428, _e4434, _e4440), vec3<f32>(_e4392, _e4398, _e4404)).x);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_ = (_e4468 * cross(vec3<f32>(_e4410, _e4416, _e4422), vec3<f32>(_e4428, _e4434, _e4440)).z);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e4410, _e4416, _e4422), vec3<f32>(_e4428, _e4434, _e4440)).y * _e4468);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e4410, _e4416, _e4422), vec3<f32>(_e4428, _e4434, _e4440)).x * _e4468);
                    }
                    let _e4532 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_;
                    let _e4534 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_;
                    let _e4536 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_;
                    let _e4538 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_;
                    let _e4540 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_;
                    let _e4542 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_;
                    let _e4544 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_;
                    let _e4546 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_;
                    let _e4548 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_;
                    _54_[0u] = bitcast<u32>(_e4548);
                    _54_[(0u + 1u)] = bitcast<u32>(_e4546);
                    _54_[(0u + 2u)] = bitcast<u32>(_e4544);
                    _54_[(0u + 3u)] = bitcast<u32>(0f);
                    _54_[(0u + 4u)] = bitcast<u32>(_e4542);
                    _54_[(0u + 5u)] = bitcast<u32>(_e4540);
                    _54_[(0u + 6u)] = bitcast<u32>(_e4538);
                    _54_[(0u + 7u)] = bitcast<u32>(0f);
                    _54_[(0u + 8u)] = bitcast<u32>(_e4536);
                    _54_[(0u + 9u)] = bitcast<u32>(_e4534);
                    _54_[(0u + 10u)] = bitcast<u32>(_e4532);
                    let _e4605 = (0u + 11u);
                    _54_[_e4605] = 0u;
                    _54_[(_e4605 + 1u)] = 0u;
                    _54_[(_e4605 + 2u)] = 0u;
                    _54_[(_e4605 + 3u)] = 0u;
                    _54_[(0u + 15u)] = bitcast<u32>(1f);
                    let _e4629 = _54_[(0u + 3u)];
                    let _e4632 = _54_[(0u + 2u)];
                    let _e4635 = _54_[(0u + 1u)];
                    let _e4638 = _54_[0u];
                    let _e4641 = _54_[(0u + 15u)];
                    let _e4644 = _54_[(0u + 14u)];
                    let _e4647 = _54_[(0u + 13u)];
                    let _e4650 = _54_[(0u + 12u)];
                    let _e4653 = _54_[(0u + 11u)];
                    let _e4656 = _54_[(0u + 10u)];
                    let _e4659 = _54_[(0u + 9u)];
                    let _e4662 = _54_[(0u + 8u)];
                    let _e4665 = _54_[(0u + 7u)];
                    let _e4668 = _54_[(0u + 6u)];
                    let _e4671 = _54_[(0u + 5u)];
                    let _e4674 = _54_[(0u + 4u)];
                    storage_0_5_[(_e3705 | 16u)] = _e4638;
                    storage_0_5_[(_e3705 | 17u)] = _e4635;
                    storage_0_5_[(_e3705 | 18u)] = _e4632;
                    storage_0_5_[(_e3705 | 19u)] = _e4629;
                    storage_0_5_[(_e3705 | 20u)] = _e4674;
                    storage_0_5_[(_e3705 | 21u)] = _e4671;
                    storage_0_5_[(_e3705 | 22u)] = _e4668;
                    storage_0_5_[(_e3705 | 23u)] = _e4665;
                    storage_0_5_[(_e3705 | 24u)] = _e4662;
                    storage_0_5_[(_e3705 | 25u)] = _e4659;
                    storage_0_5_[(_e3705 | 26u)] = _e4656;
                    storage_0_5_[(_e3705 | 27u)] = _e4653;
                    storage_0_5_[(_e3705 | 28u)] = _e4650;
                    storage_0_5_[(_e3705 | 29u)] = _e4647;
                    storage_0_5_[(_e3705 | 30u)] = _e4644;
                    storage_0_5_[(_e3705 | 31u)] = _e4641;
                    let _e4740 = (_e3702 + 1u);
                    if (_e4740 == _e60) {
                        break;
                    } else {
                        joint_u002e_sroa_u002e_0_ = _e4740;
                        continue;
                    }
                }
            }
            let _e4744 = (_e2507 + 1u);
            if (_e4744 == _e2261) {
                break;
            } else {
                slot_index_u002e_sroa_u002e_0_ = _e4744;
                continue;
            }
        }
    }
    let _e4761 = storage_0_0_[(_e30 | 28u)];
    let _e4766 = storage_0_0_[(_e30 | 29u)];
    if (_e4766 == 0u) {
        return;
    }
    let _e4769 = (_e4761 + _e45);
    index_u002e_sroa_u002e_0_ = 0u;
    loop {
        let _e4907 = index_u002e_sroa_u002e_0_;
        let _e4910 = ((_e4907 * 36u) + _e4769);
        let _e4913 = storage_0_4_[_e4910];
        let _e4918 = storage_0_4_[(_e4910 + 8u)];
        let _e4919 = bitcast<f32>(_e4918);
        let _e4924 = storage_0_4_[(_e4910 + 9u)];
        let _e4925 = bitcast<f32>(_e4924);
        let _e4930 = storage_0_4_[(_e4910 + 10u)];
        let _e4931 = bitcast<f32>(_e4930);
        let _e4936 = storage_0_4_[(_e4910 + 12u)];
        let _e4937 = bitcast<f32>(_e4936);
        let _e4942 = storage_0_4_[(_e4910 + 13u)];
        let _e4943 = bitcast<f32>(_e4942);
        let _e4948 = storage_0_4_[(_e4910 + 14u)];
        let _e4949 = bitcast<f32>(_e4948);
        let _e4954 = storage_0_4_[(_e4910 + 15u)];
        let _e4955 = bitcast<f32>(_e4954);
        let _e4960 = storage_0_4_[(_e4910 + 16u)];
        let _e4961 = bitcast<f32>(_e4960);
        let _e4966 = storage_0_4_[(_e4910 + 17u)];
        let _e4967 = bitcast<f32>(_e4966);
        let _e4972 = storage_0_4_[(_e4910 + 18u)];
        let _e4973 = bitcast<f32>(_e4972);
        if (_e4913 == 4294967295u) {
            sz_u002e_sroa_u002e_0_u002e_0_ = _e4973;
            sy_u002e_sroa_u002e_0_u002e_0_ = _e4967;
            sx_u002e_sroa_u002e_0_u002e_0_ = _e4961;
            rw_u002e_sroa_u002e_0_u002e_0_ = _e4955;
            rz_u002e_sroa_u002e_0_u002e_0_ = _e4949;
            ry_u002e_sroa_u002e_0_u002e_0_ = _e4943;
            rx_u002e_sroa_u002e_0_u002e_0_ = _e4937;
            tz_u002e_sroa_u002e_0_u002e_0_ = _e4931;
            ty_u002e_sroa_u002e_0_u002e_0_ = _e4925;
            tx_u002e_sroa_u002e_0_u002e_0_ = _e4919;
        } else {
            let _e4988 = ((_e4913 * 36u) + _e45);
            let _e4991 = storage_0_4_[_e4988];
            let _e4997 = storage_0_4_[(_e4988 + 1u)];
            let _e5003 = storage_0_4_[(_e4988 + 2u)];
            let _e5006 = (_e4910 + 1u);
            let _e5009 = storage_0_4_[_e5006];
            let _e5012 = select(bitcast<f32>(_e4991), _e4919, (_e5009 == 0u));
            let _e5015 = storage_0_4_[_e5006];
            let _e5018 = select(bitcast<f32>(_e4997), _e4925, (_e5015 == 0u));
            let _e5021 = storage_0_4_[_e5006];
            let _e5024 = select(bitcast<f32>(_e5003), _e4931, (_e5021 == 0u));
            let _e5029 = storage_0_4_[(_e4988 + 8u)];
            let _e5035 = storage_0_4_[(_e4988 + 9u)];
            let _e5041 = storage_0_4_[(_e4988 + 10u)];
            let _e5044 = (_e4910 + 3u);
            let _e5047 = storage_0_4_[_e5044];
            let _e5050 = select(bitcast<f32>(_e5029), _e4961, (_e5047 == 0u));
            let _e5053 = storage_0_4_[_e5044];
            let _e5056 = select(bitcast<f32>(_e5035), _e4967, (_e5053 == 0u));
            let _e5059 = storage_0_4_[_e5044];
            let _e5062 = select(bitcast<f32>(_e5041), _e4973, (_e5059 == 0u));
            let _e5067 = storage_0_4_[(_e4910 + 2u)];
            if (_e5067 == 0u) {
                sz_u002e_sroa_u002e_0_u002e_0_ = _e5062;
                sy_u002e_sroa_u002e_0_u002e_0_ = _e5056;
                sx_u002e_sroa_u002e_0_u002e_0_ = _e5050;
                rw_u002e_sroa_u002e_0_u002e_0_ = _e4955;
                rz_u002e_sroa_u002e_0_u002e_0_ = _e4949;
                ry_u002e_sroa_u002e_0_u002e_0_ = _e4943;
                rx_u002e_sroa_u002e_0_u002e_0_ = _e4937;
                tz_u002e_sroa_u002e_0_u002e_0_ = _e5024;
                ty_u002e_sroa_u002e_0_u002e_0_ = _e5018;
                tx_u002e_sroa_u002e_0_u002e_0_ = _e5012;
            } else {
                let _e5084 = storage_0_4_[(_e4988 + 4u)];
                let _e5085 = bitcast<f32>(_e5084);
                let _e5090 = storage_0_4_[(_e4988 + 5u)];
                let _e5091 = bitcast<f32>(_e5090);
                let _e5096 = storage_0_4_[(_e4988 + 6u)];
                let _e5097 = bitcast<f32>(_e5096);
                let _e5102 = storage_0_4_[(_e4988 + 7u)];
                let _e5103 = bitcast<f32>(_e5102);
                let _e5110 = ((((_e5085 * _e5085) + (_e5091 * _e5091)) + (_e5097 * _e5097)) + (_e5103 * _e5103));
                if !((_e5110 >= 0.000000000001f)) {
                    sz_u002e_sroa_u002e_0_u002e_0_ = _e5062;
                    sy_u002e_sroa_u002e_0_u002e_0_ = _e5056;
                    sx_u002e_sroa_u002e_0_u002e_0_ = _e5050;
                    rw_u002e_sroa_u002e_0_u002e_0_ = _e4955;
                    rz_u002e_sroa_u002e_0_u002e_0_ = _e4949;
                    ry_u002e_sroa_u002e_0_u002e_0_ = _e4943;
                    rx_u002e_sroa_u002e_0_u002e_0_ = _e4937;
                    tz_u002e_sroa_u002e_0_u002e_0_ = _e5024;
                    ty_u002e_sroa_u002e_0_u002e_0_ = _e5018;
                    tx_u002e_sroa_u002e_0_u002e_0_ = _e5012;
                } else {
                    if !((abs(_e5110) <= 1e30f)) {
                        sz_u002e_sroa_u002e_0_u002e_0_ = _e5062;
                        sy_u002e_sroa_u002e_0_u002e_0_ = _e5056;
                        sx_u002e_sroa_u002e_0_u002e_0_ = _e5050;
                        rw_u002e_sroa_u002e_0_u002e_0_ = _e4955;
                        rz_u002e_sroa_u002e_0_u002e_0_ = _e4949;
                        ry_u002e_sroa_u002e_0_u002e_0_ = _e4943;
                        rx_u002e_sroa_u002e_0_u002e_0_ = _e4937;
                        tz_u002e_sroa_u002e_0_u002e_0_ = _e5024;
                        ty_u002e_sroa_u002e_0_u002e_0_ = _e5018;
                        tx_u002e_sroa_u002e_0_u002e_0_ = _e5012;
                    } else {
                        let _e5140 = (1f / sqrt(_e5110));
                        sz_u002e_sroa_u002e_0_u002e_0_ = _e5062;
                        sy_u002e_sroa_u002e_0_u002e_0_ = _e5056;
                        sx_u002e_sroa_u002e_0_u002e_0_ = _e5050;
                        rw_u002e_sroa_u002e_0_u002e_0_ = (_e5140 * _e5103);
                        rz_u002e_sroa_u002e_0_u002e_0_ = (_e5140 * _e5097);
                        ry_u002e_sroa_u002e_0_u002e_0_ = (_e5140 * _e5091);
                        rx_u002e_sroa_u002e_0_u002e_0_ = (_e5140 * _e5085);
                        tz_u002e_sroa_u002e_0_u002e_0_ = _e5024;
                        ty_u002e_sroa_u002e_0_u002e_0_ = _e5018;
                        tx_u002e_sroa_u002e_0_u002e_0_ = _e5012;
                    }
                }
            }
        }
        let _e5156 = sz_u002e_sroa_u002e_0_u002e_0_;
        let _e5158 = sy_u002e_sroa_u002e_0_u002e_0_;
        let _e5160 = sx_u002e_sroa_u002e_0_u002e_0_;
        let _e5162 = rw_u002e_sroa_u002e_0_u002e_0_;
        let _e5164 = rz_u002e_sroa_u002e_0_u002e_0_;
        let _e5166 = ry_u002e_sroa_u002e_0_u002e_0_;
        let _e5168 = rx_u002e_sroa_u002e_0_u002e_0_;
        let _e5170 = tz_u002e_sroa_u002e_0_u002e_0_;
        let _e5172 = ty_u002e_sroa_u002e_0_u002e_0_;
        let _e5174 = tx_u002e_sroa_u002e_0_u002e_0_;
        let _e5179 = storage_0_4_[(_e4910 + 6u)];
        if (_e5179 == 4294967295u) {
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
            let _e5204 = ((_e5179 * 36u) + _e4769);
            let _e5209 = storage_0_4_[(_e5204 + 20u)];
            let _e5215 = storage_0_4_[(_e5204 + 21u)];
            let _e5221 = storage_0_4_[(_e5204 + 22u)];
            let _e5227 = storage_0_4_[(_e5204 + 24u)];
            let _e5233 = storage_0_4_[(_e5204 + 25u)];
            let _e5239 = storage_0_4_[(_e5204 + 26u)];
            let _e5245 = storage_0_4_[(_e5204 + 27u)];
            let _e5251 = storage_0_4_[(_e5204 + 28u)];
            let _e5257 = storage_0_4_[(_e5204 + 29u)];
            let _e5263 = storage_0_4_[(_e5204 + 30u)];
            psz_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5263);
            psy_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5257);
            psx_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5251);
            prw_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5245);
            prz_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5239);
            pry_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5233);
            prx_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5227);
            ptz_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5221);
            pty_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5215);
            ptx_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5209);
        }
        let _e5276 = psz_u002e_sroa_u002e_0_u002e_0_;
        let _e5278 = psy_u002e_sroa_u002e_0_u002e_0_;
        let _e5280 = psx_u002e_sroa_u002e_0_u002e_0_;
        let _e5282 = prw_u002e_sroa_u002e_0_u002e_0_;
        let _e5284 = prz_u002e_sroa_u002e_0_u002e_0_;
        let _e5286 = pry_u002e_sroa_u002e_0_u002e_0_;
        let _e5288 = prx_u002e_sroa_u002e_0_u002e_0_;
        let _e5290 = ptz_u002e_sroa_u002e_0_u002e_0_;
        let _e5292 = pty_u002e_sroa_u002e_0_u002e_0_;
        let _e5294 = ptx_u002e_sroa_u002e_0_u002e_0_;
        scaled[0u] = bitcast<u32>((_e5174 * _e5280));
        scaled[(0u + 1u)] = bitcast<u32>((_e5172 * _e5278));
        scaled[(0u + 2u)] = bitcast<u32>((_e5170 * _e5276));
        unnamed_1[0u] = bitcast<u32>(_e5288);
        unnamed_1[(0u + 1u)] = bitcast<u32>(_e5286);
        unnamed_1[(0u + 2u)] = bitcast<u32>(_e5284);
        unnamed_1[(0u + 3u)] = bitcast<u32>(_e5282);
        let _e5323 = unnamed_1[(0u + 3u)];
        let _e5324 = bitcast<f32>(_e5323);
        let _e5327 = unnamed_1[0u];
        let _e5328 = bitcast<f32>(_e5327);
        let _e5333 = unnamed_1[(0u + 1u)];
        let _e5334 = bitcast<f32>(_e5333);
        let _e5339 = unnamed_1[(0u + 2u)];
        let _e5340 = bitcast<f32>(_e5339);
        let _e5345 = ((_e5324 * _e5324) - dot(vec3<f32>(_e5328, _e5334, _e5340), vec3<f32>(_e5328, _e5334, _e5340)));
        let _e5348 = scaled[0u];
        let _e5349 = bitcast<f32>(_e5348);
        let _e5354 = scaled[(0u + 1u)];
        let _e5355 = bitcast<f32>(_e5354);
        let _e5360 = scaled[(0u + 2u)];
        let _e5361 = bitcast<f32>(_e5360);
        let _e5369 = (dot(vec3<f32>(_e5349, _e5355, _e5361), vec3<f32>(_e5328, _e5334, _e5340)) * 2f);
        let _e5389 = (_e5324 * 2f);
        rotated[0u] = bitcast<u32>(((_e5389 * cross(vec3<f32>(_e5328, _e5334, _e5340), vec3<f32>(_e5349, _e5355, _e5361)).x) + ((_e5345 * _e5349) + (_e5328 * _e5369))));
        rotated[(0u + 1u)] = bitcast<u32>((((_e5345 * _e5355) + (_e5334 * _e5369)) + (_e5389 * cross(vec3<f32>(_e5328, _e5334, _e5340), vec3<f32>(_e5349, _e5355, _e5361)).y)));
        rotated[(0u + 2u)] = bitcast<u32>((((_e5345 * _e5361) + (_e5340 * _e5369)) + (_e5389 * cross(vec3<f32>(_e5328, _e5334, _e5340), vec3<f32>(_e5349, _e5355, _e5361)).z)));
        let _e5411 = rotated[0u];
        let _e5413 = (_e5294 + bitcast<f32>(_e5411));
        let _e5416 = rotated[(0u + 1u)];
        let _e5418 = (_e5292 + bitcast<f32>(_e5416));
        let _e5421 = rotated[(0u + 2u)];
        let _e5423 = (_e5290 + bitcast<f32>(_e5421));
        let _e5424 = (_e5160 * _e5280);
        let _e5425 = (_e5158 * _e5278);
        let _e5426 = (_e5156 * _e5276);
        let _e5433 = (((_e5164 * _e5286) + ((_e5168 * _e5282) + (_e5162 * _e5288))) - (_e5166 * _e5284));
        let _e5440 = ((_e5168 * _e5284) + ((_e5162 * _e5286) + ((_e5166 * _e5282) - (_e5164 * _e5288))));
        let _e5447 = ((_e5162 * _e5284) + (((_e5164 * _e5282) + (_e5166 * _e5288)) - (_e5168 * _e5286)));
        let _e5454 = ((((_e5162 * _e5282) - (_e5168 * _e5288)) - (_e5166 * _e5286)) - (_e5164 * _e5284));
        let _e5461 = ((_e5454 * _e5454) + ((_e5447 * _e5447) + ((_e5433 * _e5433) + (_e5440 * _e5440))));
        if !((_e5461 >= 0.000000000001f)) {
            prw_u002e_sroa_u002e_0_u002e_1_ = _e5282;
            prz_u002e_sroa_u002e_0_u002e_1_ = _e5284;
            pry_u002e_sroa_u002e_0_u002e_1_ = _e5286;
            prx_u002e_sroa_u002e_0_u002e_1_ = _e5288;
        } else {
            if !((abs(_e5461) <= 1e30f)) {
                prw_u002e_sroa_u002e_0_u002e_1_ = _e5282;
                prz_u002e_sroa_u002e_0_u002e_1_ = _e5284;
                pry_u002e_sroa_u002e_0_u002e_1_ = _e5286;
                prx_u002e_sroa_u002e_0_u002e_1_ = _e5288;
            } else {
                let _e5479 = (1f / sqrt(_e5461));
                prw_u002e_sroa_u002e_0_u002e_1_ = (_e5454 * _e5479);
                prz_u002e_sroa_u002e_0_u002e_1_ = (_e5447 * _e5479);
                pry_u002e_sroa_u002e_0_u002e_1_ = (_e5440 * _e5479);
                prx_u002e_sroa_u002e_0_u002e_1_ = (_e5433 * _e5479);
            }
        }
        let _e5489 = prw_u002e_sroa_u002e_0_u002e_1_;
        let _e5491 = prz_u002e_sroa_u002e_0_u002e_1_;
        let _e5493 = pry_u002e_sroa_u002e_0_u002e_1_;
        let _e5495 = prx_u002e_sroa_u002e_0_u002e_1_;
        storage_0_4_[(_e4910 + 20u)] = bitcast<u32>(_e5413);
        storage_0_4_[(_e4910 + 21u)] = bitcast<u32>(_e5418);
        storage_0_4_[(_e4910 + 22u)] = bitcast<u32>(_e5423);
        storage_0_4_[(_e4910 + 24u)] = bitcast<u32>(_e5495);
        storage_0_4_[(_e4910 + 25u)] = bitcast<u32>(_e5493);
        storage_0_4_[(_e4910 + 26u)] = bitcast<u32>(_e5491);
        storage_0_4_[(_e4910 + 27u)] = bitcast<u32>(_e5489);
        storage_0_4_[(_e4910 + 28u)] = bitcast<u32>(_e5424);
        storage_0_4_[(_e4910 + 29u)] = bitcast<u32>(_e5425);
        storage_0_4_[(_e4910 + 30u)] = bitcast<u32>(_e5426);
        let _e5546 = (_e5495 + _e5495);
        let _e5547 = (_e5493 + _e5493);
        let _e5548 = (_e5491 + _e5491);
        let _e5549 = (_e5495 * _e5546);
        let _e5550 = (_e5495 * _e5547);
        let _e5551 = (_e5548 * _e5495);
        let _e5552 = (_e5493 * _e5547);
        let _e5553 = (_e5493 * _e5548);
        let _e5554 = (_e5491 * _e5548);
        let _e5555 = (_e5489 * _e5546);
        let _e5556 = (_e5489 * _e5547);
        let _e5557 = (_e5489 * _e5548);
        let _e5592 = storage_0_4_[(_e4910 + 4u)];
        let _e5597 = storage_0_4_[(_e4910 + 5u)];
        if (_e5597 == 0u) {
        } else {
            attach_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e5604 = attach_u002e_sroa_u002e_0_;
                let _e5607 = ((_e5592 + _e45) + (_e5604 * 20u));
                let _e5610 = storage_0_4_[_e5607];
                let _e5615 = storage_0_4_[(_e5607 + 4u)];
                let _e5620 = storage_0_4_[(_e5607 + 5u)];
                let _e5625 = storage_0_4_[(_e5607 + 6u)];
                let _e5630 = storage_0_4_[(_e5607 + 7u)];
                let _e5635 = storage_0_4_[(_e5607 + 8u)];
                let _e5640 = storage_0_4_[(_e5607 + 9u)];
                let _e5645 = storage_0_4_[(_e5607 + 10u)];
                let _e5650 = storage_0_4_[(_e5607 + 11u)];
                let _e5655 = storage_0_4_[(_e5607 + 12u)];
                let _e5660 = storage_0_4_[(_e5607 + 13u)];
                let _e5665 = storage_0_4_[(_e5607 + 14u)];
                let _e5670 = storage_0_4_[(_e5607 + 15u)];
                let _e5675 = storage_0_4_[(_e5607 + 16u)];
                let _e5680 = storage_0_4_[(_e5607 + 17u)];
                let _e5685 = storage_0_4_[(_e5607 + 18u)];
                let _e5690 = storage_0_4_[(_e5607 + 19u)];
                _182_[0u] = _e5615;
                _182_[(0u + 1u)] = _e5620;
                _182_[(0u + 2u)] = _e5625;
                _182_[(0u + 3u)] = _e5630;
                _182_[(0u + 4u)] = _e5635;
                _182_[(0u + 5u)] = _e5640;
                _182_[(0u + 6u)] = _e5645;
                _182_[(0u + 7u)] = _e5650;
                _182_[(0u + 8u)] = _e5655;
                _182_[(0u + 9u)] = _e5660;
                _182_[(0u + 10u)] = _e5665;
                _182_[(0u + 11u)] = _e5670;
                _182_[(0u + 12u)] = _e5675;
                _182_[(0u + 13u)] = _e5680;
                _182_[(0u + 14u)] = _e5685;
                _182_[(0u + 15u)] = _e5690;
                unnamed[0u] = bitcast<u32>((_e5424 * (1f - (_e5554 + _e5552))));
                unnamed[(0u + 1u)] = bitcast<u32>((_e5424 * (_e5557 + _e5550)));
                unnamed[(0u + 2u)] = bitcast<u32>((_e5424 * (_e5551 - _e5556)));
                unnamed[(0u + 3u)] = bitcast<u32>((_e5424 * 0f));
                unnamed[(0u + 4u)] = bitcast<u32>((_e5425 * (_e5550 - _e5557)));
                unnamed[(0u + 5u)] = bitcast<u32>((_e5425 * (1f - (_e5554 + _e5549))));
                unnamed[(0u + 6u)] = bitcast<u32>((_e5425 * (_e5553 + _e5555)));
                unnamed[(0u + 7u)] = bitcast<u32>((_e5425 * 0f));
                unnamed[(0u + 8u)] = bitcast<u32>((_e5426 * (_e5551 + _e5556)));
                unnamed[(0u + 9u)] = bitcast<u32>((_e5426 * (_e5553 - _e5555)));
                unnamed[(0u + 10u)] = bitcast<u32>((_e5426 * (1f - (_e5552 + _e5549))));
                unnamed[(0u + 11u)] = bitcast<u32>((_e5426 * 0f));
                unnamed[(0u + 12u)] = bitcast<u32>(_e5413);
                unnamed[(0u + 13u)] = bitcast<u32>(_e5418);
                unnamed[(0u + 14u)] = bitcast<u32>(_e5423);
                unnamed[(0u + 15u)] = bitcast<u32>(1f);
                let _e5774 = unnamed[0u];
                let _e5775 = bitcast<f32>(_e5774);
                let _e5780 = unnamed[(0u + 1u)];
                let _e5781 = bitcast<f32>(_e5780);
                let _e5786 = unnamed[(0u + 2u)];
                let _e5787 = bitcast<f32>(_e5786);
                let _e5792 = unnamed[(0u + 3u)];
                let _e5793 = bitcast<f32>(_e5792);
                let _e5798 = unnamed[(0u + 4u)];
                let _e5799 = bitcast<f32>(_e5798);
                let _e5804 = unnamed[(0u + 5u)];
                let _e5805 = bitcast<f32>(_e5804);
                let _e5810 = unnamed[(0u + 6u)];
                let _e5811 = bitcast<f32>(_e5810);
                let _e5816 = unnamed[(0u + 7u)];
                let _e5817 = bitcast<f32>(_e5816);
                let _e5822 = unnamed[(0u + 8u)];
                let _e5823 = bitcast<f32>(_e5822);
                let _e5828 = unnamed[(0u + 9u)];
                let _e5829 = bitcast<f32>(_e5828);
                let _e5834 = unnamed[(0u + 10u)];
                let _e5835 = bitcast<f32>(_e5834);
                let _e5840 = unnamed[(0u + 11u)];
                let _e5841 = bitcast<f32>(_e5840);
                let _e5846 = unnamed[(0u + 12u)];
                let _e5847 = bitcast<f32>(_e5846);
                let _e5852 = unnamed[(0u + 13u)];
                let _e5853 = bitcast<f32>(_e5852);
                let _e5858 = unnamed[(0u + 14u)];
                let _e5859 = bitcast<f32>(_e5858);
                let _e5864 = unnamed[(0u + 15u)];
                let _e5865 = bitcast<f32>(_e5864);
                let _e5868 = _182_[0u];
                let _e5869 = bitcast<f32>(_e5868);
                let _e5875 = _182_[(0u + 1u)];
                let _e5876 = bitcast<f32>(_e5875);
                let _e5883 = _182_[(0u + 2u)];
                let _e5884 = bitcast<f32>(_e5883);
                let _e5891 = _182_[(0u + 3u)];
                let _e5892 = bitcast<f32>(_e5891);
                let _e5920 = _182_[(0u + 4u)];
                let _e5921 = bitcast<f32>(_e5920);
                let _e5926 = _182_[(0u + 5u)];
                let _e5927 = bitcast<f32>(_e5926);
                let _e5932 = _182_[(0u + 6u)];
                let _e5933 = bitcast<f32>(_e5932);
                let _e5938 = _182_[(0u + 7u)];
                let _e5939 = bitcast<f32>(_e5938);
                let _e5972 = _182_[(0u + 8u)];
                let _e5973 = bitcast<f32>(_e5972);
                let _e5978 = _182_[(0u + 9u)];
                let _e5979 = bitcast<f32>(_e5978);
                let _e5984 = _182_[(0u + 10u)];
                let _e5985 = bitcast<f32>(_e5984);
                let _e5990 = _182_[(0u + 11u)];
                let _e5991 = bitcast<f32>(_e5990);
                let _e6024 = _182_[(0u + 12u)];
                let _e6025 = bitcast<f32>(_e6024);
                let _e6030 = _182_[(0u + 13u)];
                let _e6031 = bitcast<f32>(_e6030);
                let _e6036 = _182_[(0u + 14u)];
                let _e6037 = bitcast<f32>(_e6036);
                let _e6042 = _182_[(0u + 15u)];
                let _e6043 = bitcast<f32>(_e6042);
                object[0u] = bitcast<u32>(((((_e5775 * _e5869) + (_e5799 * _e5876)) + (_e5823 * _e5884)) + (_e5847 * _e5892)));
                object[(0u + 1u)] = bitcast<u32>(((((_e5781 * _e5869) + (_e5805 * _e5876)) + (_e5829 * _e5884)) + (_e5853 * _e5892)));
                object[(0u + 2u)] = bitcast<u32>(((((_e5787 * _e5869) + (_e5811 * _e5876)) + (_e5835 * _e5884)) + (_e5859 * _e5892)));
                object[(0u + 3u)] = bitcast<u32>(((((_e5793 * _e5869) + (_e5817 * _e5876)) + (_e5841 * _e5884)) + (_e5865 * _e5892)));
                object[(0u + 4u)] = bitcast<u32>(((((_e5775 * _e5921) + (_e5799 * _e5927)) + (_e5823 * _e5933)) + (_e5847 * _e5939)));
                object[(0u + 5u)] = bitcast<u32>(((((_e5781 * _e5921) + (_e5805 * _e5927)) + (_e5829 * _e5933)) + (_e5853 * _e5939)));
                object[(0u + 6u)] = bitcast<u32>(((((_e5787 * _e5921) + (_e5811 * _e5927)) + (_e5835 * _e5933)) + (_e5859 * _e5939)));
                object[(0u + 7u)] = bitcast<u32>(((((_e5793 * _e5921) + (_e5817 * _e5927)) + (_e5841 * _e5933)) + (_e5865 * _e5939)));
                object[(0u + 8u)] = bitcast<u32>(((((_e5775 * _e5973) + (_e5799 * _e5979)) + (_e5823 * _e5985)) + (_e5847 * _e5991)));
                object[(0u + 9u)] = bitcast<u32>(((((_e5781 * _e5973) + (_e5805 * _e5979)) + (_e5829 * _e5985)) + (_e5853 * _e5991)));
                object[(0u + 10u)] = bitcast<u32>(((((_e5787 * _e5973) + (_e5811 * _e5979)) + (_e5835 * _e5985)) + (_e5859 * _e5991)));
                object[(0u + 11u)] = bitcast<u32>(((((_e5793 * _e5973) + (_e5817 * _e5979)) + (_e5841 * _e5985)) + (_e5865 * _e5991)));
                object[(0u + 12u)] = bitcast<u32>(((((_e5775 * _e6025) + (_e5799 * _e6031)) + (_e5823 * _e6037)) + (_e5847 * _e6043)));
                object[(0u + 13u)] = bitcast<u32>(((((_e5781 * _e6025) + (_e5805 * _e6031)) + (_e5829 * _e6037)) + (_e5853 * _e6043)));
                object[(0u + 14u)] = bitcast<u32>(((((_e5787 * _e6025) + (_e5811 * _e6031)) + (_e5835 * _e6037)) + (_e5859 * _e6043)));
                object[(0u + 15u)] = bitcast<u32>(((((_e5793 * _e6025) + (_e5817 * _e6031)) + (_e5841 * _e6037)) + (_e5865 * _e6043)));
                let _e6151 = (_e5610 * 52u);
                let _e6154 = object[(0u + 15u)];
                let _e6157 = object[(0u + 14u)];
                let _e6160 = object[(0u + 13u)];
                let _e6163 = object[(0u + 12u)];
                let _e6166 = object[(0u + 11u)];
                let _e6169 = object[(0u + 10u)];
                let _e6172 = object[(0u + 9u)];
                let _e6175 = object[(0u + 8u)];
                let _e6178 = object[(0u + 7u)];
                let _e6181 = object[(0u + 6u)];
                let _e6184 = object[(0u + 5u)];
                let _e6187 = object[(0u + 4u)];
                let _e6190 = object[(0u + 3u)];
                let _e6193 = object[(0u + 2u)];
                let _e6196 = object[(0u + 1u)];
                let _e6199 = object[0u];
                storage_0_7_[_e6151] = _e6199;
                storage_0_7_[(_e6151 | 1u)] = _e6196;
                storage_0_7_[(_e6151 | 2u)] = _e6193;
                storage_0_7_[(_e6151 | 3u)] = _e6190;
                let _e6215 = (_e6151 + 4u);
                storage_0_7_[_e6215] = _e6187;
                storage_0_7_[(_e6215 | 1u)] = _e6184;
                storage_0_7_[(_e6215 | 2u)] = _e6181;
                storage_0_7_[(_e6215 | 3u)] = _e6178;
                let _e6231 = (_e6151 + 8u);
                storage_0_7_[_e6231] = _e6175;
                storage_0_7_[(_e6231 | 1u)] = _e6172;
                storage_0_7_[(_e6231 | 2u)] = _e6169;
                storage_0_7_[(_e6231 | 3u)] = _e6166;
                let _e6247 = (_e6151 + 12u);
                storage_0_7_[_e6247] = _e6163;
                storage_0_7_[(_e6247 | 1u)] = _e6160;
                storage_0_7_[(_e6247 | 2u)] = _e6157;
                storage_0_7_[(_e6247 | 3u)] = _e6154;
                let _e6264 = object[0u];
                let _e6265 = bitcast<f32>(_e6264);
                let _e6270 = object[(0u + 1u)];
                let _e6271 = bitcast<f32>(_e6270);
                let _e6276 = object[(0u + 2u)];
                let _e6277 = bitcast<f32>(_e6276);
                let _e6282 = object[(0u + 4u)];
                let _e6283 = bitcast<f32>(_e6282);
                let _e6288 = object[(0u + 5u)];
                let _e6289 = bitcast<f32>(_e6288);
                let _e6294 = object[(0u + 6u)];
                let _e6295 = bitcast<f32>(_e6294);
                let _e6300 = object[(0u + 8u)];
                let _e6301 = bitcast<f32>(_e6300);
                let _e6306 = object[(0u + 9u)];
                let _e6307 = bitcast<f32>(_e6306);
                let _e6312 = object[(0u + 10u)];
                let _e6313 = bitcast<f32>(_e6312);
                let _e6328 = dot(vec3<f32>(cross(vec3<f32>(_e6265, _e6271, _e6277), vec3<f32>(_e6283, _e6289, _e6295)).x, cross(vec3<f32>(_e6265, _e6271, _e6277), vec3<f32>(_e6283, _e6289, _e6295)).y, cross(vec3<f32>(_e6265, _e6271, _e6277), vec3<f32>(_e6283, _e6289, _e6295)).z), vec3<f32>(_e6301, _e6307, _e6313));
                let _e6341 = select((1f / _e6328), 0f, (!((abs(_e6328) <= 1e30f)) | !((abs(_e6328) >= 0.000000000001f))));
                if (_e6341 == 0f) {
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_zz_u002e_sroa_u002e_0_u002e_0_ = 1f;
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_zy_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_zx_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_yz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_yy_u002e_sroa_u002e_0_u002e_0_ = 1f;
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_yx_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_xz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_xy_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_xx_u002e_sroa_u002e_0_u002e_0_ = 1f;
                } else {
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_zz_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e6265, _e6271, _e6277), vec3<f32>(_e6283, _e6289, _e6295)).z * _e6341);
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_zy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e6265, _e6271, _e6277), vec3<f32>(_e6283, _e6289, _e6295)).y * _e6341);
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_zx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e6265, _e6271, _e6277), vec3<f32>(_e6283, _e6289, _e6295)).x * _e6341);
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_yz_u002e_sroa_u002e_0_u002e_0_ = (_e6341 * cross(vec3<f32>(_e6301, _e6307, _e6313), vec3<f32>(_e6265, _e6271, _e6277)).z);
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_yy_u002e_sroa_u002e_0_u002e_0_ = (_e6341 * cross(vec3<f32>(_e6301, _e6307, _e6313), vec3<f32>(_e6265, _e6271, _e6277)).y);
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_yx_u002e_sroa_u002e_0_u002e_0_ = (_e6341 * cross(vec3<f32>(_e6301, _e6307, _e6313), vec3<f32>(_e6265, _e6271, _e6277)).x);
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_xz_u002e_sroa_u002e_0_u002e_0_ = (_e6341 * cross(vec3<f32>(_e6283, _e6289, _e6295), vec3<f32>(_e6301, _e6307, _e6313)).z);
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_xy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e6283, _e6289, _e6295), vec3<f32>(_e6301, _e6307, _e6313)).y * _e6341);
                    _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_xx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e6283, _e6289, _e6295), vec3<f32>(_e6301, _e6307, _e6313)).x * _e6341);
                }
                let _e6405 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_zz_u002e_sroa_u002e_0_u002e_0_;
                let _e6407 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_zy_u002e_sroa_u002e_0_u002e_0_;
                let _e6409 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_zx_u002e_sroa_u002e_0_u002e_0_;
                let _e6411 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_yz_u002e_sroa_u002e_0_u002e_0_;
                let _e6413 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_yy_u002e_sroa_u002e_0_u002e_0_;
                let _e6415 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_yx_u002e_sroa_u002e_0_u002e_0_;
                let _e6417 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_xz_u002e_sroa_u002e_0_u002e_0_;
                let _e6419 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_xy_u002e_sroa_u002e_0_u002e_0_;
                let _e6421 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_51_u002e_xx_u002e_sroa_u002e_0_u002e_0_;
                _188_[0u] = bitcast<u32>(_e6421);
                _188_[(0u + 1u)] = bitcast<u32>(_e6419);
                _188_[(0u + 2u)] = bitcast<u32>(_e6417);
                _188_[(0u + 3u)] = bitcast<u32>(0f);
                _188_[(0u + 4u)] = bitcast<u32>(_e6415);
                _188_[(0u + 5u)] = bitcast<u32>(_e6413);
                _188_[(0u + 6u)] = bitcast<u32>(_e6411);
                _188_[(0u + 7u)] = bitcast<u32>(0f);
                _188_[(0u + 8u)] = bitcast<u32>(_e6409);
                _188_[(0u + 9u)] = bitcast<u32>(_e6407);
                _188_[(0u + 10u)] = bitcast<u32>(_e6405);
                let _e6478 = (0u + 11u);
                _188_[_e6478] = 0u;
                _188_[(_e6478 + 1u)] = 0u;
                _188_[(_e6478 + 2u)] = 0u;
                _188_[(_e6478 + 3u)] = 0u;
                _188_[(0u + 15u)] = bitcast<u32>(1f);
                let _e6502 = _188_[(0u + 3u)];
                let _e6505 = _188_[(0u + 2u)];
                let _e6508 = _188_[(0u + 1u)];
                let _e6511 = _188_[0u];
                let _e6514 = _188_[(0u + 15u)];
                let _e6517 = _188_[(0u + 14u)];
                let _e6520 = _188_[(0u + 13u)];
                let _e6523 = _188_[(0u + 12u)];
                let _e6526 = _188_[(0u + 11u)];
                let _e6529 = _188_[(0u + 10u)];
                let _e6532 = _188_[(0u + 9u)];
                let _e6535 = _188_[(0u + 8u)];
                let _e6538 = _188_[(0u + 7u)];
                let _e6541 = _188_[(0u + 6u)];
                let _e6544 = _188_[(0u + 5u)];
                let _e6547 = _188_[(0u + 4u)];
                let _e6549 = (_e6151 + 16u);
                storage_0_7_[_e6549] = _e6511;
                storage_0_7_[(_e6549 | 1u)] = _e6508;
                storage_0_7_[(_e6549 | 2u)] = _e6505;
                storage_0_7_[(_e6549 | 3u)] = _e6502;
                let _e6565 = (_e6151 + 20u);
                storage_0_7_[_e6565] = _e6547;
                storage_0_7_[(_e6565 | 1u)] = _e6544;
                storage_0_7_[(_e6565 | 2u)] = _e6541;
                storage_0_7_[(_e6565 | 3u)] = _e6538;
                let _e6581 = (_e6151 + 24u);
                storage_0_7_[_e6581] = _e6535;
                storage_0_7_[(_e6581 | 1u)] = _e6532;
                storage_0_7_[(_e6581 | 2u)] = _e6529;
                storage_0_7_[(_e6581 | 3u)] = _e6526;
                let _e6597 = (_e6151 + 28u);
                storage_0_7_[_e6597] = _e6523;
                storage_0_7_[(_e6597 | 1u)] = _e6520;
                storage_0_7_[(_e6597 | 2u)] = _e6517;
                storage_0_7_[(_e6597 | 3u)] = _e6514;
                let _e6613 = (_e5604 + 1u);
                if (_e6613 == _e5597) {
                    break;
                } else {
                    attach_u002e_sroa_u002e_0_ = _e6613;
                    continue;
                }
            }
        }
        let _e6627 = (_e4907 + 1u);
        if (_e6627 == _e4766) {
            break;
        } else {
            index_u002e_sroa_u002e_0_ = _e6627;
            continue;
        }
    }
    return;
}
