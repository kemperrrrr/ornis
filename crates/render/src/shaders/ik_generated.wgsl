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

fn _RNvNtCs_12ornis_gpu_ik6solver16ik_triangle_area(unnamed_1: f32, unnamed_2: f32, unnamed_3: f32) -> f32 {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e3 = (unnamed_1 < unnamed_2);
    let _e4 = select(unnamed_2, unnamed_1, _e3);
    let _e5 = select(unnamed_1, unnamed_2, _e3);
    let _e6 = (_e5 < unnamed_3);
    let _e7 = select(unnamed_3, _e5, _e6);
    let _e8 = select(_e5, unnamed_3, _e6);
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
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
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
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_current: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_delta: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_local: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_solved: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_value: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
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
    var axis_u002e_sroa_u002e_12_u002e_0_: f32;
    var axis_u002e_sroa_u002e_9_u002e_0_: f32;
    var best_err_u002e_sroa_u002e_0_: f32;
    var best_err_u002e_sroa_u002e_0_u002e_1_: f32;
    var best_hi_u002e_sroa_u002e_0_: f32;
    var best_hi_u002e_sroa_u002e_0_1: f32;
    var best_hi_u002e_sroa_u002e_0_u002e_4_: f32;
    var best_lo_u002e_sroa_u002e_0_: f32;
    var best_lo_u002e_sroa_u002e_0_1: f32;
    var best_lo_u002e_sroa_u002e_0_u002e_4_: f32;
    var boundary: array<u32, 3>;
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
    var exit_id: u32;
    var found_u002e_sroa_u002e_0_: u32;
    var found_u002e_sroa_u002e_0_u002e_1_: u32;
    var index_u002e_sroa_u002e_0_: u32;
    var index_u002e_sroa_u002e_0_1: u32;
    var index_u002e_sroa_u002e_0_2: u32;
    var iteration_u002e_sroa_u002e_0_: u32;
    var iteration_u002e_sroa_u002e_0_u002e_1_: u32;
    var joint_u002e_sroa_u002e_0_3: u32;
    var lo_sign1_u002e_sroa_u002e_0_: f32;
    var lo_sign_u002e_sroa_u002e_0_: f32;
    var lo_u002e_sroa_u002e_0_: f32;
    var local_1: array<u32, 4>;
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
    var out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_best_hi_u002e_sroa_u002e_0_u002e_2_u002e_mid: f32;
    var out_u002e_best_hi_u002e_sroa_u002e_0_u002e_4_: f32;
    var out_u002e_best_lo_u002e_sroa_u002e_0_u002e_4_: f32;
    var out_u002e_found_u002e_sroa_u002e_0_u002e_1_: u32;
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
    var root_local: array<u32, 4>;
    var root_value: array<u32, 4>;
    var side_u002e_sroa_u002e_0_u002e_0_: f32;
    var side_u002e_sroa_u002e_0_u002e_1_: f32;
    var side_u002e_sroa_u002e_0_u002e_2_: f32;
    var side_u002e_sroa_u002e_10_u002e_0_: f32;
    var side_u002e_sroa_u002e_10_u002e_1_: f32;
    var side_u002e_sroa_u002e_10_u002e_2_: f32;
    var side_u002e_sroa_u002e_18_u002e_0_: f32;
    var side_u002e_sroa_u002e_18_u002e_1_: f32;
    var side_u002e_sroa_u002e_18_u002e_2_: f32;
    var solved: array<u32, 4>;
    var solved_1: array<u32, 4>;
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
    var sx_u002e_sroa_u002e_0_u002e_0_: f32;
    var sy_u002e_sroa_u002e_0_u002e_0_: f32;
    var sz_u002e_sroa_u002e_0_u002e_0_: f32;
    var to_target: array<u32, 3>;
    var to_tip: array<u32, 3>;
    var tw_u002e_sroa_u002e_0_u002e_0_: f32;
    var tx_u002e_sroa_u002e_0_u002e_0_: f32;
    var ty_u002e_sroa_u002e_0_u002e_0_: f32;
    var tz_u002e_sroa_u002e_0_u002e_0_: f32;
    var u1_: array<u32, 3>;
    var u2_: array<u32, 3>;
    var u3_: array<u32, 3>;
    var unnamed_4: array<u32, 3>;
    var unnamed_5: array<u32, 3>;
    var unnamed_6: array<u32, 4>;
    var unnamed_7: array<u32, 3>;
    var valid_u002e_sroa_u002e_0_: u32;
    var valid_u002e_sroa_u002e_0_u002e_1_: u32;
    var value: array<u32, 4>;

    if (effector_count == 0u) {
        return;
    }
    let _e120 = ((joint_count_1 * 36u) + base_1);
    let _e136 = (_e120 + 8u);
    let _e138 = (_e120 + 9u);
    let _e140 = (_e120 + 10u);
    let _e142 = (_e120 + 11u);
    index_u002e_sroa_u002e_0_ = 0u;
    loop {
        let _e226 = index_u002e_sroa_u002e_0_;
        let _e229 = ((_e226 << 4u) + effector_offset);
        let _e232 = storage_0_3_[_e229];
        switch _e232 {
            case 0u, 3u: {
                let _e237 = storage_0_3_[(_e229 + 1u)];
                let _e242 = storage_0_3_[(_e229 + 2u)];
                let _e247 = storage_0_3_[(_e229 + 3u)];
                _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                let _e252 = storage_0_3_[(_e229 + 12u)];
                let _e253 = bitcast<f32>(_e252);
                let _e256 = storage_0_3_[_e229];
                let _e266 = storage_0_3_[(_e229 + 8u)];
                let _e271 = storage_0_3_[(_e229 + 9u)];
                let _e276 = storage_0_3_[(_e229 + 10u)];
                pole[0u] = _e266;
                pole[(0u + 1u)] = _e271;
                pole[(0u + 2u)] = _e276;
                let _e287 = storage_0_3_[(_e229 + 4u)];
                let _e292 = storage_0_3_[(_e229 + 5u)];
                let _e297 = storage_0_3_[(_e229 + 6u)];
                _25_1[0u] = _e287;
                _25_1[(0u + 1u)] = _e292;
                _25_1[(0u + 2u)] = _e297;
                unnamed_7[0u] = _e237;
                unnamed_7[(0u + 1u)] = _e242;
                unnamed_7[(0u + 2u)] = _e247;
                let _e326 = unnamed_7[0u];
                let _e331 = unnamed_7[(0u + 1u)];
                let _e336 = unnamed_7[(0u + 2u)];
                if (((_e326 >= joint_count_1) | (_e331 >= joint_count_1)) | (_e336 >= joint_count_1)) {
                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                } else {
                    let _e346 = _25_1[0u];
                    let _e347 = bitcast<f32>(_e346);
                    if !((abs(_e347) <= 3.4028235e38f)) {
                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                    } else {
                        let _e358 = _25_1[(0u + 1u)];
                        let _e359 = bitcast<f32>(_e358);
                        if !((abs(_e359) <= 3.4028235e38f)) {
                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        } else {
                            let _e370 = _25_1[(0u + 2u)];
                            let _e371 = bitcast<f32>(_e370);
                            if ((_e253 <= 0f) | !((abs(_e371) <= 3.4028235e38f))) {
                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                            } else {
                                let _e386 = storage_0_2_[((_e336 * 20u) + skeleton_base_1)];
                                if (_e386 < joint_count_1) {
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_ = 0u;
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_ = 0u;
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_cursor_u002e_sroa_u002e_0_ = _e386;
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_step_u002e_sroa_u002e_0_ = 0u;
                                    loop {
                                        let _e396 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_;
                                        let _e398 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_;
                                        let _e400 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_cursor_u002e_sroa_u002e_0_;
                                        let _e402 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_step_u002e_sroa_u002e_0_;
                                        let _e404 = (_e400 == _e326);
                                        if (_e400 == _e331) {
                                            if _e404 {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                            } else {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e398;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                            }
                                        } else {
                                            if _e404 {
                                                if (_e396 == 1u) {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e398;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 0u;
                                                }
                                            } else {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e398;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = _e396;
                                            }
                                        }
                                        let _e424 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                        out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e424;
                                        let _e427 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_;
                                        let _e433 = storage_0_2_[((_e400 * 20u) + skeleton_base_1)];
                                        let _e435 = (_e402 + 1u);
                                        if ((_e435 < joint_count_1) & (_e433 < joint_count_1)) {
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_ = _e427;
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_ = _e424;
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_cursor_u002e_sroa_u002e_0_ = _e433;
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_step_u002e_sroa_u002e_0_ = _e435;
                                            continue;
                                        } else {
                                            break;
                                        }
                                    }
                                    let _e444 = out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                    if (_e444 == 0u) {
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                    } else {
                                        let _e451 = ((_e326 * 36u) + base_1);
                                        let _e456 = storage_0_4_[(_e451 + 12u)];
                                        let _e457 = bitcast<f32>(_e456);
                                        let _e462 = storage_0_4_[(_e451 + 13u)];
                                        let _e463 = bitcast<f32>(_e462);
                                        let _e468 = storage_0_4_[(_e451 + 14u)];
                                        let _e469 = bitcast<f32>(_e468);
                                        let _e472 = ((_e331 * 36u) + base_1);
                                        let _e474 = (_e472 + 12u);
                                        let _e477 = storage_0_4_[_e474];
                                        let _e480 = (_e472 + 13u);
                                        let _e483 = storage_0_4_[_e480];
                                        let _e486 = (_e472 + 14u);
                                        let _e489 = storage_0_4_[_e486];
                                        let _e491 = (bitcast<f32>(_e477) - _e457);
                                        let _e492 = (bitcast<f32>(_e483) - _e463);
                                        let _e493 = (bitcast<f32>(_e489) - _e469);
                                        let _e496 = ((_e336 * 36u) + base_1);
                                        let _e501 = storage_0_4_[(_e496 + 12u)];
                                        let _e507 = storage_0_4_[(_e496 + 13u)];
                                        let _e513 = storage_0_4_[(_e496 + 14u)];
                                        let _e517 = storage_0_4_[_e474];
                                        let _e521 = storage_0_4_[_e480];
                                        let _e525 = storage_0_4_[_e486];
                                        let _e527 = (bitcast<f32>(_e501) - bitcast<f32>(_e517));
                                        let _e528 = (bitcast<f32>(_e507) - bitcast<f32>(_e521));
                                        let _e529 = (bitcast<f32>(_e513) - bitcast<f32>(_e525));
                                        let _e531 = length(vec3<f32>(_e491, _e492, _e493));
                                        let _e533 = length(vec3<f32>(_e527, _e528, _e529));
                                        if ((_e531 <= 0.000001f) | (_e533 <= 0.000001f)) {
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                        } else {
                                            let _e541 = (_e347 - _e457);
                                            let _e542 = (_e359 - _e463);
                                            let _e543 = (_e371 - _e469);
                                            let _e545 = length(vec3<f32>(_e541, _e542, _e543));
                                            if !((_e545 <= 0.000001f)) {
                                                let _e550 = (1f / _e545);
                                                let _e551 = (_e541 * _e550);
                                                let _e552 = (_e542 * _e550);
                                                let _e553 = (_e543 * _e550);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[0u] = bitcast<u32>(_e491);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[(0u + 1u)] = bitcast<u32>(_e492);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[(0u + 2u)] = bitcast<u32>(_e493);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[0u] = bitcast<u32>(_e527);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[(0u + 1u)] = bitcast<u32>(_e528);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[(0u + 2u)] = bitcast<u32>(_e529);
                                                let _e582 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[0u];
                                                let _e583 = bitcast<f32>(_e582);
                                                let _e588 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[(0u + 1u)];
                                                let _e589 = bitcast<f32>(_e588);
                                                let _e594 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[(0u + 2u)];
                                                let _e595 = bitcast<f32>(_e594);
                                                let _e598 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[0u];
                                                let _e599 = bitcast<f32>(_e598);
                                                let _e604 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[(0u + 1u)];
                                                let _e605 = bitcast<f32>(_e604);
                                                let _e610 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[(0u + 2u)];
                                                let _e611 = bitcast<f32>(_e610);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[0u] = bitcast<u32>(cross(vec3<f32>(_e583, _e589, _e595), vec3<f32>(_e599, _e605, _e611)).x);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e583, _e589, _e595), vec3<f32>(_e599, _e605, _e611)).y);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e583, _e589, _e595), vec3<f32>(_e599, _e605, _e611)).z);
                                                let _e637 = (_e531 * _e533);
                                                let _e640 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[0u];
                                                let _e647 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[(0u + 1u)];
                                                let _e654 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[(0u + 2u)];
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[0u] = bitcast<u32>((bitcast<f32>(_e640) / _e637));
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[(0u + 1u)] = bitcast<u32>((bitcast<f32>(_e647) / _e637));
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[(0u + 2u)] = bitcast<u32>((bitcast<f32>(_e654) / _e637));
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[0u] = bitcast<u32>(_e551);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[(0u + 1u)] = bitcast<u32>(_e552);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[(0u + 2u)] = bitcast<u32>(_e553);
                                                let _e685 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[0u];
                                                let _e686 = bitcast<f32>(_e685);
                                                let _e691 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[(0u + 1u)];
                                                let _e692 = bitcast<f32>(_e691);
                                                let _e697 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[(0u + 2u)];
                                                let _e698 = bitcast<f32>(_e697);
                                                let _e701 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[0u];
                                                let _e702 = bitcast<f32>(_e701);
                                                let _e707 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[(0u + 1u)];
                                                let _e708 = bitcast<f32>(_e707);
                                                let _e713 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[(0u + 2u)];
                                                let _e714 = bitcast<f32>(_e713);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u] = bitcast<u32>(cross(vec3<f32>(_e686, _e692, _e698), vec3<f32>(_e702, _e708, _e714)).x);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e686, _e692, _e698), vec3<f32>(_e702, _e708, _e714)).y);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e686, _e692, _e698), vec3<f32>(_e702, _e708, _e714)).z);
                                                if (select(0u, 1u, (_e256 == 3u)) == 0u) {
                                                } else {
                                                    let _e744 = pole[0u];
                                                    let _e745 = bitcast<f32>(_e744);
                                                    let _e750 = pole[(0u + 1u)];
                                                    let _e751 = bitcast<f32>(_e750);
                                                    let _e756 = pole[(0u + 2u)];
                                                    let _e757 = bitcast<f32>(_e756);
                                                    let _e760 = dot(vec3<f32>(_e745, _e751, _e757), vec3<f32>(_e551, _e552, _e553));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u] = bitcast<u32>((_e745 - (_e551 * _e760)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[(0u + 1u)] = bitcast<u32>((_e751 - (_e552 * _e760)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[(0u + 2u)] = bitcast<u32>((_e757 - (_e553 * _e760)));
                                                }
                                                let _e780 = (_e491 / _e531);
                                                let _e781 = (_e492 / _e531);
                                                let _e782 = (_e493 / _e531);
                                                let _e785 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u];
                                                let _e786 = bitcast<f32>(_e785);
                                                let _e788 = (0u + 1u);
                                                let _e791 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e788];
                                                let _e792 = bitcast<f32>(_e791);
                                                let _e794 = (0u + 2u);
                                                let _e797 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e794];
                                                let _e798 = bitcast<f32>(_e797);
                                                if !((dot(vec3<f32>(_e786, _e792, _e798), vec3<f32>(_e786, _e792, _e798)) <= 0.000000000001f)) {
                                                } else {
                                                    let _e807 = dot(vec3<f32>(_e780, _e781, _e782), vec3<f32>(_e551, _e552, _e553));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u] = bitcast<u32>((_e780 - (_e551 * _e807)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e788] = bitcast<u32>((_e781 - (_e552 * _e807)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e794] = bitcast<u32>((_e782 - (_e553 * _e807)));
                                                }
                                                let _e823 = (_e527 / _e533);
                                                let _e824 = (_e528 / _e533);
                                                let _e825 = (_e529 / _e533);
                                                let _e828 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u];
                                                let _e829 = bitcast<f32>(_e828);
                                                let _e832 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e788];
                                                let _e833 = bitcast<f32>(_e832);
                                                let _e836 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e794];
                                                let _e837 = bitcast<f32>(_e836);
                                                if !((dot(vec3<f32>(_e829, _e833, _e837), vec3<f32>(_e829, _e833, _e837)) <= 0.000000000001f)) {
                                                } else {
                                                    let _e846 = dot(vec3<f32>(_e823, _e824, _e825), vec3<f32>(_e551, _e552, _e553));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u] = bitcast<u32>((_e823 - (_e551 * _e846)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e788] = bitcast<u32>((_e824 - (_e552 * _e846)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e794] = bitcast<u32>((_e825 - (_e553 * _e846)));
                                                }
                                                let _e864 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u];
                                                let _e865 = bitcast<f32>(_e864);
                                                let _e868 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e788];
                                                let _e869 = bitcast<f32>(_e868);
                                                let _e872 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e794];
                                                let _e873 = bitcast<f32>(_e872);
                                                if !((dot(vec3<f32>(_e865, _e869, _e873), vec3<f32>(_e865, _e869, _e873)) <= 0.000000000001f)) {
                                                } else {
                                                    let _e888 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e553) & 2147483648u)));
                                                    let _e891 = (-1f / (_e553 + _e888));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u] = bitcast<u32>(((_e551 * _e552) * _e891));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e788] = bitcast<u32>((_e888 + ((_e552 * _e552) * _e891)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e794] = bitcast<u32>(-(_e552));
                                                }
                                                let _e909 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u];
                                                let _e910 = bitcast<f32>(_e909);
                                                let _e913 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e788];
                                                let _e914 = bitcast<f32>(_e913);
                                                let _e917 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e794];
                                                let _e918 = bitcast<f32>(_e917);
                                                let _e922 = (1f / length(vec3<f32>(_e910, _e914, _e918)));
                                                let _e926 = (_e531 - _e533);
                                                let _e932 = (select(_e926, -(_e926), (_e926 < 0f)) + 0.000001f);
                                                let _e935 = ((_e531 + _e533) + -0.000001f);
                                                let _e938 = clamp(_e545, _e932, select(_e932, _e935, (_e935 > _e932)));
                                                let _e950 = clamp(((((_e531 * _e531) + (_e938 * _e938)) - (_e533 * _e533)) / ((_e531 * 2f) * _e938)), -1f, 1f);
                                                let _e951 = _RNvNtCs_12ornis_gpu_ik6solver16ik_triangle_area(_e531, _e533, _e938);
                                                let _e955 = ((_e951 * 2f) / (_e531 * _e938));
                                                let _e962 = ((_e551 * _e950) + ((_e910 * _e922) * _e955));
                                                let _e963 = ((_e552 * _e950) + ((_e914 * _e922) * _e955));
                                                let _e964 = ((_e553 * _e950) + ((_e918 * _e922) * _e955));
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[0u] = bitcast<u32>(_e962);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[(0u + 1u)] = bitcast<u32>(_e963);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[(0u + 2u)] = bitcast<u32>(_e964);
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[0u] = bitcast<u32>(((_e551 * _e938) - (_e531 * _e962)));
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[(0u + 1u)] = bitcast<u32>(((_e552 * _e938) - (_e531 * _e963)));
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[(0u + 2u)] = bitcast<u32>(((_e553 * _e938) - (_e531 * _e964)));
                                                let _e1002 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[0u];
                                                let _e1003 = bitcast<f32>(_e1002);
                                                let _e1008 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[(0u + 1u)];
                                                let _e1009 = bitcast<f32>(_e1008);
                                                let _e1014 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[(0u + 2u)];
                                                let _e1015 = bitcast<f32>(_e1014);
                                                let _e1017 = length(vec3<f32>(_e1003, _e1009, _e1015));
                                                if (_e1017 > 0f) {
                                                    if !((abs(_e1017) <= 3.4028235e38f)) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[0u] = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 1u)] = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 2u)] = 0u;
                                                    } else {
                                                        let _e1036 = (1f / _e1017);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[0u] = bitcast<u32>((_e1003 * _e1036));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 1u)] = bitcast<u32>((_e1009 * _e1036));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 2u)] = bitcast<u32>((_e1015 * _e1036));
                                                    }
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[0u] = 0u;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 1u)] = 0u;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 2u)] = 0u;
                                                }
                                                let _e1066 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[0u];
                                                let _e1074 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 1u)];
                                                let _e1084 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 2u)];
                                                if select(false, (bitcast<f32>(_e1084) == 0f), select(false, (bitcast<f32>(_e1074) == 0f), (bitcast<f32>(_e1066) == 0f))) {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 0u;
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[0u] = bitcast<u32>(_e780);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[(0u + 1u)] = bitcast<u32>(_e781);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[(0u + 2u)] = bitcast<u32>(_e782);
                                                    let _e1107 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[0u];
                                                    let _e1108 = bitcast<f32>(_e1107);
                                                    let _e1113 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[(0u + 1u)];
                                                    let _e1114 = bitcast<f32>(_e1113);
                                                    let _e1119 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[(0u + 2u)];
                                                    let _e1120 = bitcast<f32>(_e1119);
                                                    let _e1123 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[0u];
                                                    let _e1124 = bitcast<f32>(_e1123);
                                                    let _e1129 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[(0u + 1u)];
                                                    let _e1130 = bitcast<f32>(_e1129);
                                                    let _e1135 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[(0u + 2u)];
                                                    let _e1136 = bitcast<f32>(_e1135);
                                                    let _e1139 = dot(vec3<f32>(_e1108, _e1114, _e1120), vec3<f32>(_e1124, _e1130, _e1136));
                                                    if (_e1139 > 0.99999976f) {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                    } else {
                                                        if (_e1139 < -0.99999976f) {
                                                            let _e1174 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1120) & 2147483648u)));
                                                            let _e1177 = (-1f / (_e1120 + _e1174));
                                                            let _e1185 = sin(1.5707964f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_1 = cos(1.5707964f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_1 = (_e1185 * -(_e1114));
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_1 = ((_e1174 + ((_e1114 * _e1114) * _e1177)) * _e1185);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_1 = (((_e1108 * _e1114) * _e1177) * _e1185);
                                                        } else {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_1 = (_e1139 + 1f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_1 = cross(vec3<f32>(_e1108, _e1114, _e1120), vec3<f32>(_e1124, _e1130, _e1136)).z;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_1 = cross(vec3<f32>(_e1108, _e1114, _e1120), vec3<f32>(_e1124, _e1130, _e1136)).y;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_1 = cross(vec3<f32>(_e1108, _e1114, _e1120), vec3<f32>(_e1124, _e1130, _e1136)).x;
                                                        }
                                                    }
                                                    let _e1200 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1202 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1204 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1206 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1216 = (1f / sqrt(((_e1200 * _e1200) + ((_e1202 * _e1202) + ((_e1204 * _e1204) + (_e1206 * _e1206))))));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[0u] = bitcast<u32>((_e1206 * _e1216));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 1u)] = bitcast<u32>((_e1204 * _e1216));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 2u)] = bitcast<u32>((_e1202 * _e1216));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 3u)] = bitcast<u32>((_e1200 * _e1216));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[0u] = bitcast<u32>(_e823);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[(0u + 1u)] = bitcast<u32>(_e824);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[(0u + 2u)] = bitcast<u32>(_e825);
                                                    let _e1256 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 3u)];
                                                    let _e1257 = bitcast<f32>(_e1256);
                                                    let _e1260 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[0u];
                                                    let _e1261 = bitcast<f32>(_e1260);
                                                    let _e1266 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 1u)];
                                                    let _e1267 = bitcast<f32>(_e1266);
                                                    let _e1272 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 2u)];
                                                    let _e1273 = bitcast<f32>(_e1272);
                                                    let _e1278 = ((_e1257 * _e1257) - dot(vec3<f32>(_e1261, _e1267, _e1273), vec3<f32>(_e1261, _e1267, _e1273)));
                                                    let _e1281 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[0u];
                                                    let _e1282 = bitcast<f32>(_e1281);
                                                    let _e1287 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[(0u + 1u)];
                                                    let _e1288 = bitcast<f32>(_e1287);
                                                    let _e1293 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[(0u + 2u)];
                                                    let _e1294 = bitcast<f32>(_e1293);
                                                    let _e1302 = (dot(vec3<f32>(_e1282, _e1288, _e1294), vec3<f32>(_e1261, _e1267, _e1273)) * 2f);
                                                    let _e1322 = (_e1257 * 2f);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[0u] = bitcast<u32>(((_e1322 * cross(vec3<f32>(_e1261, _e1267, _e1273), vec3<f32>(_e1282, _e1288, _e1294)).x) + ((_e1278 * _e1282) + (_e1261 * _e1302))));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[(0u + 1u)] = bitcast<u32>((((_e1278 * _e1288) + (_e1267 * _e1302)) + (_e1322 * cross(vec3<f32>(_e1261, _e1267, _e1273), vec3<f32>(_e1282, _e1288, _e1294)).y)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[(0u + 2u)] = bitcast<u32>((((_e1278 * _e1294) + (_e1273 * _e1302)) + (_e1322 * cross(vec3<f32>(_e1261, _e1267, _e1273), vec3<f32>(_e1282, _e1288, _e1294)).z)));
                                                    let _e1344 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[0u];
                                                    let _e1345 = bitcast<f32>(_e1344);
                                                    let _e1350 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[(0u + 1u)];
                                                    let _e1351 = bitcast<f32>(_e1350);
                                                    let _e1356 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[(0u + 2u)];
                                                    let _e1357 = bitcast<f32>(_e1356);
                                                    let _e1360 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[0u];
                                                    let _e1361 = bitcast<f32>(_e1360);
                                                    let _e1366 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 1u)];
                                                    let _e1367 = bitcast<f32>(_e1366);
                                                    let _e1372 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 2u)];
                                                    let _e1373 = bitcast<f32>(_e1372);
                                                    let _e1376 = dot(vec3<f32>(_e1345, _e1351, _e1357), vec3<f32>(_e1361, _e1367, _e1373));
                                                    if (_e1376 > 0.99999976f) {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                    } else {
                                                        if (_e1376 < -0.99999976f) {
                                                            let _e1411 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1357) & 2147483648u)));
                                                            let _e1414 = (-1f / (_e1357 + _e1411));
                                                            let _e1422 = sin(1.5707964f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_1 = cos(1.5707964f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_1 = (_e1422 * -(_e1351));
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_1 = ((_e1411 + ((_e1351 * _e1351) * _e1414)) * _e1422);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_1 = (((_e1345 * _e1351) * _e1414) * _e1422);
                                                        } else {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_1 = (_e1376 + 1f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_1 = cross(vec3<f32>(_e1345, _e1351, _e1357), vec3<f32>(_e1361, _e1367, _e1373)).z;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_1 = cross(vec3<f32>(_e1345, _e1351, _e1357), vec3<f32>(_e1361, _e1367, _e1373)).y;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_1 = cross(vec3<f32>(_e1345, _e1351, _e1357), vec3<f32>(_e1361, _e1367, _e1373)).x;
                                                        }
                                                    }
                                                    let _e1437 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1439 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1441 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1443 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1453 = (1f / sqrt(((_e1437 * _e1437) + ((_e1439 * _e1439) + ((_e1441 * _e1441) + (_e1443 * _e1443))))));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[0u] = bitcast<u32>((_e1443 * _e1453));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 1u)] = bitcast<u32>((_e1441 * _e1453));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 2u)] = bitcast<u32>((_e1439 * _e1453));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 3u)] = bitcast<u32>((_e1437 * _e1453));
                                                    let _e1480 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[0u];
                                                    storage_0_4_[(_e120 + 8u)] = _e1480;
                                                    let _e1489 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 1u)];
                                                    storage_0_4_[(_e120 + 9u)] = _e1489;
                                                    let _e1498 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 2u)];
                                                    storage_0_4_[(_e120 + 10u)] = _e1498;
                                                    let _e1507 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 3u)];
                                                    storage_0_4_[(_e120 + 11u)] = _e1507;
                                                    let _e1514 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[0u];
                                                    storage_0_4_[(_e120 + 12u)] = _e1514;
                                                    let _e1523 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 1u)];
                                                    storage_0_4_[(_e120 + 13u)] = _e1523;
                                                    let _e1532 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 2u)];
                                                    storage_0_4_[(_e120 + 14u)] = _e1532;
                                                    let _e1541 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 3u)];
                                                    storage_0_4_[(_e120 + 15u)] = _e1541;
                                                    let _e1549 = storage_0_2_[((_e326 * 20u) + skeleton_base_1)];
                                                    if (_e1549 < _e326) {
                                                        let _e1553 = ((_e1549 * 36u) + base_1);
                                                        let _e1558 = storage_0_4_[(_e1553 + 16u)];
                                                        let _e1563 = storage_0_4_[(_e1553 + 17u)];
                                                        let _e1568 = storage_0_4_[(_e1553 + 18u)];
                                                        let _e1573 = storage_0_4_[(_e1553 + 19u)];
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_4 = _e1573;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_5 = _e1568;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_6 = _e1563;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_7 = _e1558;
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_4 = 1065353216u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_5 = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_6 = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_7 = 0u;
                                                    }
                                                    let _e1587 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_4;
                                                    let _e1589 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_5;
                                                    let _e1591 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_6;
                                                    let _e1593 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_7;
                                                    storage_0_4_[_e120] = _e1593;
                                                    storage_0_4_[(_e120 + 1u)] = _e1591;
                                                    storage_0_4_[(_e120 + 2u)] = _e1589;
                                                    storage_0_4_[(_e120 + 3u)] = _e1587;
                                                    let _e1615 = storage_0_2_[((_e331 * 20u) + skeleton_base_1)];
                                                    if (_e1615 < _e331) {
                                                        let _e1619 = ((_e1615 * 36u) + base_1);
                                                        let _e1624 = storage_0_4_[(_e1619 + 16u)];
                                                        let _e1629 = storage_0_4_[(_e1619 + 17u)];
                                                        let _e1634 = storage_0_4_[(_e1619 + 18u)];
                                                        let _e1639 = storage_0_4_[(_e1619 + 19u)];
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_ = _e1639;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_1 = _e1634;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_2 = _e1629;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_3 = _e1624;
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_ = 1065353216u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_1 = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_2 = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_3 = 0u;
                                                    }
                                                    let _e1653 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_;
                                                    let _e1655 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_1;
                                                    let _e1657 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_2;
                                                    let _e1659 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_3;
                                                    storage_0_4_[(_e120 + 4u)] = _e1659;
                                                    storage_0_4_[(_e120 + 5u)] = _e1657;
                                                    storage_0_4_[(_e120 + 6u)] = _e1655;
                                                    storage_0_4_[(_e120 + 7u)] = _e1653;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                }
                                                let _e1677 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e1677;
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
                let _e1684 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_ret[0u] = _e1684;
                let _e1689 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_ret[0u];
                if (_e1689 == 0u) {
                } else {
                    let _e1694 = storage_0_4_[_e120];
                    let _e1695 = bitcast<f32>(_e1694);
                    let _e1698 = storage_0_4_[(_e120 + 1u)];
                    let _e1699 = bitcast<f32>(_e1698);
                    let _e1702 = storage_0_4_[(_e120 + 2u)];
                    let _e1703 = bitcast<f32>(_e1702);
                    let _e1706 = storage_0_4_[(_e120 + 3u)];
                    let _e1707 = bitcast<f32>(_e1706);
                    let _e1710 = storage_0_4_[_e136];
                    let _e1711 = bitcast<f32>(_e1710);
                    let _e1714 = storage_0_4_[_e138];
                    let _e1715 = bitcast<f32>(_e1714);
                    let _e1718 = storage_0_4_[_e140];
                    let _e1719 = bitcast<f32>(_e1718);
                    let _e1722 = storage_0_4_[_e142];
                    let _e1723 = bitcast<f32>(_e1722);
                    let _e1726 = storage_0_4_[(_e120 + 4u)];
                    let _e1727 = bitcast<f32>(_e1726);
                    let _e1730 = storage_0_4_[(_e120 + 5u)];
                    let _e1731 = bitcast<f32>(_e1730);
                    let _e1734 = storage_0_4_[(_e120 + 6u)];
                    let _e1735 = bitcast<f32>(_e1734);
                    let _e1738 = storage_0_4_[(_e120 + 7u)];
                    let _e1739 = bitcast<f32>(_e1738);
                    let _e1746 = (((_e1715 * _e1735) + ((_e1723 * _e1727) + (_e1711 * _e1739))) - (_e1719 * _e1731));
                    let _e1753 = ((_e1719 * _e1727) + (((_e1723 * _e1731) - (_e1711 * _e1735)) + (_e1715 * _e1739)));
                    let _e1760 = ((_e1719 * _e1739) + (((_e1711 * _e1731) + (_e1723 * _e1735)) - (_e1715 * _e1727)));
                    let _e1767 = ((((_e1723 * _e1739) - (_e1711 * _e1727)) - (_e1715 * _e1731)) - (_e1719 * _e1735));
                    let _e1770 = storage_0_4_[_e136];
                    let _e1771 = bitcast<f32>(_e1770);
                    let _e1774 = storage_0_4_[_e138];
                    let _e1775 = bitcast<f32>(_e1774);
                    let _e1778 = storage_0_4_[_e140];
                    let _e1779 = bitcast<f32>(_e1778);
                    let _e1782 = storage_0_4_[_e142];
                    let _e1783 = bitcast<f32>(_e1782);
                    let _e1786 = storage_0_4_[(_e120 + 12u)];
                    let _e1787 = bitcast<f32>(_e1786);
                    let _e1790 = storage_0_4_[(_e120 + 13u)];
                    let _e1791 = bitcast<f32>(_e1790);
                    let _e1794 = storage_0_4_[(_e120 + 14u)];
                    let _e1795 = bitcast<f32>(_e1794);
                    let _e1798 = storage_0_4_[(_e120 + 15u)];
                    let _e1799 = bitcast<f32>(_e1798);
                    let _e1802 = ((_e237 * 36u) + base_1);
                    let _e1804 = (_e1802 + 4u);
                    let _e1807 = storage_0_4_[_e1804];
                    let _e1808 = bitcast<f32>(_e1807);
                    let _e1810 = (_e1802 + 5u);
                    let _e1813 = storage_0_4_[_e1810];
                    let _e1814 = bitcast<f32>(_e1813);
                    let _e1816 = (_e1802 + 6u);
                    let _e1819 = storage_0_4_[_e1816];
                    let _e1820 = bitcast<f32>(_e1819);
                    let _e1822 = (_e1802 + 7u);
                    let _e1825 = storage_0_4_[_e1822];
                    let _e1826 = bitcast<f32>(_e1825);
                    root_local[0u] = _e1807;
                    root_local[(0u + 1u)] = _e1813;
                    root_local[(0u + 2u)] = _e1819;
                    root_local[(0u + 3u)] = _e1825;
                    let _e1837 = ((_e242 * 36u) + base_1);
                    let _e1839 = (_e1837 + 4u);
                    let _e1842 = storage_0_4_[_e1839];
                    let _e1843 = bitcast<f32>(_e1842);
                    let _e1845 = (_e1837 + 5u);
                    let _e1848 = storage_0_4_[_e1845];
                    let _e1849 = bitcast<f32>(_e1848);
                    let _e1851 = (_e1837 + 6u);
                    let _e1854 = storage_0_4_[_e1851];
                    let _e1855 = bitcast<f32>(_e1854);
                    let _e1857 = (_e1837 + 7u);
                    let _e1860 = storage_0_4_[_e1857];
                    let _e1861 = bitcast<f32>(_e1860);
                    mid_local[0u] = _e1842;
                    mid_local[(0u + 1u)] = _e1848;
                    mid_local[(0u + 2u)] = _e1854;
                    mid_local[(0u + 3u)] = _e1860;
                    let _e1876 = ((((_e1695 * _e1695) + (_e1699 * _e1699)) + (_e1703 * _e1703)) + (_e1707 * _e1707));
                    let _e1878 = (-(_e1695) / _e1876);
                    let _e1880 = (-(_e1699) / _e1876);
                    let _e1882 = (-(_e1703) / _e1876);
                    let _e1883 = (_e1707 / _e1876);
                    let _e1890 = (((_e1880 * _e1779) + ((_e1883 * _e1771) + (_e1878 * _e1783))) - (_e1882 * _e1775));
                    let _e1897 = ((_e1882 * _e1771) + (((_e1883 * _e1775) - (_e1878 * _e1779)) + (_e1880 * _e1783)));
                    let _e1904 = ((_e1882 * _e1783) + (((_e1878 * _e1775) + (_e1883 * _e1779)) - (_e1880 * _e1771)));
                    let _e1911 = ((((_e1883 * _e1783) - (_e1878 * _e1771)) - (_e1880 * _e1775)) - (_e1882 * _e1779));
                    let _e1918 = (((_e1897 * _e1703) + ((_e1911 * _e1695) + (_e1890 * _e1707))) - (_e1904 * _e1699));
                    let _e1925 = ((_e1904 * _e1695) + ((_e1897 * _e1707) + ((_e1911 * _e1699) - (_e1890 * _e1703))));
                    let _e1932 = ((_e1904 * _e1707) + (((_e1890 * _e1699) + (_e1911 * _e1703)) - (_e1897 * _e1695)));
                    let _e1939 = ((((_e1911 * _e1707) - (_e1890 * _e1695)) - (_e1897 * _e1699)) - (_e1904 * _e1703));
                    solved_root[0u] = bitcast<u32>((((_e1925 * _e1820) + ((_e1939 * _e1808) + (_e1918 * _e1826))) - (_e1932 * _e1814)));
                    solved_root[(0u + 1u)] = bitcast<u32>(((_e1932 * _e1808) + (((_e1939 * _e1814) - (_e1918 * _e1820)) + (_e1925 * _e1826))));
                    solved_root[(0u + 2u)] = bitcast<u32>(((_e1932 * _e1826) + (((_e1918 * _e1814) + (_e1939 * _e1820)) - (_e1925 * _e1808))));
                    solved_root[(0u + 3u)] = bitcast<u32>(((((_e1939 * _e1826) - (_e1918 * _e1808)) - (_e1925 * _e1814)) - (_e1932 * _e1820)));
                    let _e1986 = ((_e1767 * _e1767) + ((_e1760 * _e1760) + ((_e1753 * _e1753) + (_e1746 * _e1746))));
                    let _e1988 = (-(_e1746) / _e1986);
                    let _e1990 = (-(_e1753) / _e1986);
                    let _e1992 = (-(_e1760) / _e1986);
                    let _e1993 = (_e1767 / _e1986);
                    let _e2000 = (((_e1990 * _e1795) + ((_e1993 * _e1787) + (_e1988 * _e1799))) - (_e1992 * _e1791));
                    let _e2007 = ((_e1992 * _e1787) + ((_e1990 * _e1799) + ((_e1993 * _e1791) - (_e1988 * _e1795))));
                    let _e2014 = ((_e1992 * _e1799) + (((_e1988 * _e1791) + (_e1993 * _e1795)) - (_e1990 * _e1787)));
                    let _e2021 = ((((_e1993 * _e1799) - (_e1988 * _e1787)) - (_e1990 * _e1791)) - (_e1992 * _e1795));
                    let _e2028 = (((_e1760 * _e2007) + ((_e1746 * _e2021) + (_e1767 * _e2000))) - (_e1753 * _e2014));
                    let _e2035 = ((_e1746 * _e2014) + ((_e1767 * _e2007) + ((_e1753 * _e2021) - (_e1760 * _e2000))));
                    let _e2042 = ((_e1767 * _e2014) + (((_e1753 * _e2000) + (_e1760 * _e2021)) - (_e1746 * _e2007)));
                    let _e2049 = ((((_e1767 * _e2021) - (_e1746 * _e2000)) - (_e1753 * _e2007)) - (_e1760 * _e2014));
                    solved_mid[0u] = bitcast<u32>((((_e2035 * _e1855) + ((_e2049 * _e1843) + (_e2028 * _e1861))) - (_e2042 * _e1849)));
                    solved_mid[(0u + 1u)] = bitcast<u32>(((_e2042 * _e1843) + (((_e2049 * _e1849) - (_e2028 * _e1855)) + (_e2035 * _e1861))));
                    solved_mid[(0u + 2u)] = bitcast<u32>(((_e2042 * _e1861) + (((_e2028 * _e1849) + (_e2049 * _e1855)) - (_e2035 * _e1843))));
                    solved_mid[(0u + 3u)] = bitcast<u32>(((((_e2049 * _e1861) - (_e2028 * _e1843)) - (_e2035 * _e1849)) - (_e2042 * _e1855)));
                    if !((_e253 >= 1f)) {
                        let _e2095 = root_local[0u];
                        let _e2096 = bitcast<f32>(_e2095);
                        let _e2099 = solved_root[0u];
                        let _e2100 = bitcast<f32>(_e2099);
                        let _e2106 = root_local[(0u + 1u)];
                        let _e2107 = bitcast<f32>(_e2106);
                        let _e2112 = solved_root[(0u + 1u)];
                        let _e2113 = bitcast<f32>(_e2112);
                        let _e2120 = root_local[(0u + 2u)];
                        let _e2121 = bitcast<f32>(_e2120);
                        let _e2126 = solved_root[(0u + 2u)];
                        let _e2127 = bitcast<f32>(_e2126);
                        let _e2134 = root_local[(0u + 3u)];
                        let _e2135 = bitcast<f32>(_e2134);
                        let _e2140 = solved_root[(0u + 3u)];
                        let _e2141 = bitcast<f32>(_e2140);
                        let _e2143 = ((((_e2096 * _e2100) + (_e2107 * _e2113)) + (_e2121 * _e2127)) + (_e2135 * _e2141));
                        if (_e2143 < 0f) {
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e2141);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e2127);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e2113);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e2100);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e2143);
                        } else {
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e2141;
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e2127;
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e2113;
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e2100;
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e2143;
                        }
                        let _e2162 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                        let _e2164 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                        let _e2166 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                        let _e2168 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                        let _e2170 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                        if (_e2170 > 0.9999999f) {
                            let _e2174 = (1f - _e253);
                            let _e2177 = ((_e2174 * _e2096) + (_e253 * _e2168));
                            let _e2180 = ((_e2174 * _e2107) + (_e253 * _e2166));
                            let _e2183 = ((_e2174 * _e2121) + (_e253 * _e2164));
                            let _e2186 = ((_e2174 * _e2135) + (_e253 * _e2162));
                            let _e2196 = (1f / sqrt(((_e2186 * _e2186) + ((_e2183 * _e2183) + ((_e2180 * _e2180) + (_e2177 * _e2177))))));
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e2186 * _e2196);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e2183 * _e2196);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e2180 * _e2196);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e2177 * _e2196);
                        } else {
                            let _e2211 = select(_e2170, -(_e2170), (_e2170 < 0f));
                            let _e2213 = (1f - _e2211);
                            let _e2241 = (((_e2211 * ((_e2211 * ((_e2211 * ((_e2211 * ((_e2211 * ((_e2211 * (0.00667009f - (_e2211 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e2213, 0f, (_e2213 < 0f))));
                            let _e2244 = select(_e2241, (3.1415927f - _e2241), !((_e2170 >= 0f)));
                            let _e2248 = sin(((1f - _e253) * _e2244));
                            let _e2250 = sin((_e253 * _e2244));
                            let _e2253 = (1f / sin(_e2244));
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e2135 * _e2248) + (_e2162 * _e2250)) * _e2253);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e2121 * _e2248) + (_e2164 * _e2250)) * _e2253);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e2107 * _e2248) + (_e2166 * _e2250)) * _e2253);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e2096 * _e2248) + (_e2168 * _e2250)) * _e2253);
                        }
                        let _e2275 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                        let _e2277 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                        let _e2279 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                        let _e2281 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                        root_value[0u] = bitcast<u32>(_e2281);
                        root_value[(0u + 1u)] = bitcast<u32>(_e2279);
                        root_value[(0u + 2u)] = bitcast<u32>(_e2277);
                        root_value[(0u + 3u)] = bitcast<u32>(_e2275);
                        let _e2302 = mid_local[0u];
                        let _e2303 = bitcast<f32>(_e2302);
                        let _e2306 = solved_mid[0u];
                        let _e2307 = bitcast<f32>(_e2306);
                        let _e2313 = mid_local[(0u + 1u)];
                        let _e2314 = bitcast<f32>(_e2313);
                        let _e2319 = solved_mid[(0u + 1u)];
                        let _e2320 = bitcast<f32>(_e2319);
                        let _e2327 = mid_local[(0u + 2u)];
                        let _e2328 = bitcast<f32>(_e2327);
                        let _e2333 = solved_mid[(0u + 2u)];
                        let _e2334 = bitcast<f32>(_e2333);
                        let _e2341 = mid_local[(0u + 3u)];
                        let _e2342 = bitcast<f32>(_e2341);
                        let _e2347 = solved_mid[(0u + 3u)];
                        let _e2348 = bitcast<f32>(_e2347);
                        let _e2350 = ((((_e2303 * _e2307) + (_e2314 * _e2320)) + (_e2328 * _e2334)) + (_e2342 * _e2348));
                        if (_e2350 < 0f) {
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e2348);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e2334);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e2320);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e2307);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e2350);
                        } else {
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e2348;
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e2334;
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e2320;
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e2307;
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e2350;
                        }
                        let _e2369 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                        let _e2371 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                        let _e2373 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                        let _e2375 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                        let _e2377 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                        if (_e2377 > 0.9999999f) {
                            let _e2381 = (1f - _e253);
                            let _e2384 = ((_e2381 * _e2303) + (_e253 * _e2375));
                            let _e2387 = ((_e2381 * _e2314) + (_e253 * _e2373));
                            let _e2390 = ((_e2381 * _e2328) + (_e253 * _e2371));
                            let _e2393 = ((_e2381 * _e2342) + (_e253 * _e2369));
                            let _e2403 = (1f / sqrt(((_e2393 * _e2393) + ((_e2390 * _e2390) + ((_e2387 * _e2387) + (_e2384 * _e2384))))));
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e2393 * _e2403);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e2390 * _e2403);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e2387 * _e2403);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e2384 * _e2403);
                        } else {
                            let _e2418 = select(_e2377, -(_e2377), (_e2377 < 0f));
                            let _e2420 = (1f - _e2418);
                            let _e2448 = (((_e2418 * ((_e2418 * ((_e2418 * ((_e2418 * ((_e2418 * ((_e2418 * (0.00667009f - (_e2418 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e2420, 0f, (_e2420 < 0f))));
                            let _e2451 = select(_e2448, (3.1415927f - _e2448), !((_e2377 >= 0f)));
                            let _e2455 = sin(((1f - _e253) * _e2451));
                            let _e2457 = sin((_e253 * _e2451));
                            let _e2460 = (1f / sin(_e2451));
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e2342 * _e2455) + (_e2369 * _e2457)) * _e2460);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e2328 * _e2455) + (_e2371 * _e2457)) * _e2460);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e2314 * _e2455) + (_e2373 * _e2457)) * _e2460);
                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e2303 * _e2455) + (_e2375 * _e2457)) * _e2460);
                        }
                        let _e2482 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                        let _e2484 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                        let _e2486 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                        let _e2488 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_167_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                        mid_value[0u] = bitcast<u32>(_e2488);
                        mid_value[(0u + 1u)] = bitcast<u32>(_e2486);
                        mid_value[(0u + 2u)] = bitcast<u32>(_e2484);
                        mid_value[(0u + 3u)] = bitcast<u32>(_e2482);
                    } else {
                        let _e2509 = solved_root[0u];
                        root_value[0u] = _e2509;
                        let _e2516 = solved_root[(0u + 1u)];
                        root_value[(0u + 1u)] = _e2516;
                        let _e2525 = solved_root[(0u + 2u)];
                        root_value[(0u + 2u)] = _e2525;
                        let _e2534 = solved_root[(0u + 3u)];
                        root_value[(0u + 3u)] = _e2534;
                        let _e2541 = solved_mid[0u];
                        mid_value[0u] = _e2541;
                        let _e2548 = solved_mid[(0u + 1u)];
                        mid_value[(0u + 1u)] = _e2548;
                        let _e2557 = solved_mid[(0u + 2u)];
                        mid_value[(0u + 2u)] = _e2557;
                        let _e2566 = solved_mid[(0u + 3u)];
                        mid_value[(0u + 3u)] = _e2566;
                    }
                    let _e2573 = root_value[0u];
                    storage_0_4_[_e1804] = _e2573;
                    let _e2578 = root_value[(0u + 1u)];
                    storage_0_4_[_e1810] = _e2578;
                    let _e2583 = root_value[(0u + 2u)];
                    storage_0_4_[_e1816] = _e2583;
                    let _e2588 = root_value[(0u + 3u)];
                    storage_0_4_[_e1822] = _e2588;
                    let _e2593 = mid_value[0u];
                    storage_0_4_[_e1839] = _e2593;
                    let _e2598 = mid_value[(0u + 1u)];
                    storage_0_4_[_e1845] = _e2598;
                    let _e2603 = mid_value[(0u + 2u)];
                    storage_0_4_[_e1851] = _e2603;
                    let _e2608 = mid_value[(0u + 3u)];
                    storage_0_4_[_e1857] = _e2608;
                }
            }
            case 1u: {
                let _e2615 = storage_0_3_[(_e229 + 1u)];
                let _e2620 = storage_0_3_[(_e229 + 12u)];
                let _e2621 = bitcast<f32>(_e2620);
                let _e2626 = storage_0_3_[(_e229 + 4u)];
                let _e2627 = bitcast<f32>(_e2626);
                let _e2632 = storage_0_3_[(_e229 + 5u)];
                let _e2633 = bitcast<f32>(_e2632);
                let _e2638 = storage_0_3_[(_e229 + 6u)];
                let _e2639 = bitcast<f32>(_e2638);
                let _e2644 = storage_0_3_[(_e229 + 8u)];
                let _e2645 = bitcast<f32>(_e2644);
                let _e2650 = storage_0_3_[(_e229 + 9u)];
                let _e2651 = bitcast<f32>(_e2650);
                let _e2656 = storage_0_3_[(_e229 + 10u)];
                let _e2657 = bitcast<f32>(_e2656);
                aim[0u] = _e2644;
                aim[(0u + 1u)] = _e2650;
                aim[(0u + 2u)] = _e2656;
                if ((_e2615 >= joint_count_1) | (_e2621 <= 0f)) {
                } else {
                    if !((abs(_e2627) <= 3.4028235e38f)) {
                    } else {
                        if !((abs(_e2633) <= 3.4028235e38f)) {
                        } else {
                            if !((abs(_e2639) <= 3.4028235e38f)) {
                            } else {
                                if ((!((abs(_e2645) <= 3.4028235e38f)) | !((abs(_e2651) <= 3.4028235e38f))) | !((abs(_e2657) <= 3.4028235e38f))) {
                                } else {
                                    if (dot(vec3<f32>(_e2645, _e2651, _e2657), vec3<f32>(_e2645, _e2651, _e2657)) > 0.000000000001f) {
                                        _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                        let _e2701 = ((_e2615 * 36u) + base_1);
                                        let _e2706 = storage_0_4_[(_e2701 + 12u)];
                                        let _e2712 = storage_0_4_[(_e2701 + 13u)];
                                        let _e2718 = storage_0_4_[(_e2701 + 14u)];
                                        let _e2720 = (_e2627 - bitcast<f32>(_e2706));
                                        let _e2721 = (_e2633 - bitcast<f32>(_e2712));
                                        let _e2722 = (_e2639 - bitcast<f32>(_e2718));
                                        offset[0u] = bitcast<u32>(_e2720);
                                        offset[(0u + 1u)] = bitcast<u32>(_e2721);
                                        offset[(0u + 2u)] = bitcast<u32>(_e2722);
                                        let _e2736 = storage_0_4_[(_e2701 + 16u)];
                                        let _e2741 = storage_0_4_[(_e2701 + 17u)];
                                        let _e2746 = storage_0_4_[(_e2701 + 18u)];
                                        let _e2751 = storage_0_4_[(_e2701 + 19u)];
                                        _29_[0u] = _e2736;
                                        _29_[(0u + 1u)] = _e2741;
                                        _29_[(0u + 2u)] = _e2746;
                                        _29_[(0u + 3u)] = _e2751;
                                        let _e2764 = _29_[(0u + 3u)];
                                        let _e2765 = bitcast<f32>(_e2764);
                                        let _e2768 = _29_[0u];
                                        let _e2769 = bitcast<f32>(_e2768);
                                        let _e2774 = _29_[(0u + 1u)];
                                        let _e2775 = bitcast<f32>(_e2774);
                                        let _e2780 = _29_[(0u + 2u)];
                                        let _e2781 = bitcast<f32>(_e2780);
                                        let _e2786 = ((_e2765 * _e2765) - dot(vec3<f32>(_e2769, _e2775, _e2781), vec3<f32>(_e2769, _e2775, _e2781)));
                                        let _e2789 = aim[0u];
                                        let _e2790 = bitcast<f32>(_e2789);
                                        let _e2795 = aim[(0u + 1u)];
                                        let _e2796 = bitcast<f32>(_e2795);
                                        let _e2801 = aim[(0u + 2u)];
                                        let _e2802 = bitcast<f32>(_e2801);
                                        let _e2810 = (dot(vec3<f32>(_e2790, _e2796, _e2802), vec3<f32>(_e2769, _e2775, _e2781)) * 2f);
                                        let _e2830 = (_e2765 * 2f);
                                        current_1[0u] = bitcast<u32>(((_e2830 * cross(vec3<f32>(_e2769, _e2775, _e2781), vec3<f32>(_e2790, _e2796, _e2802)).x) + ((_e2786 * _e2790) + (_e2769 * _e2810))));
                                        current_1[(0u + 1u)] = bitcast<u32>((((_e2786 * _e2796) + (_e2775 * _e2810)) + (_e2830 * cross(vec3<f32>(_e2769, _e2775, _e2781), vec3<f32>(_e2790, _e2796, _e2802)).y)));
                                        current_1[(0u + 2u)] = bitcast<u32>((((_e2786 * _e2802) + (_e2781 * _e2810)) + (_e2830 * cross(vec3<f32>(_e2769, _e2775, _e2781), vec3<f32>(_e2790, _e2796, _e2802)).z)));
                                        if ((!((abs(_e2720) <= 3.4028235e38f)) | !((abs(_e2721) <= 3.4028235e38f))) | !((abs(_e2722) <= 3.4028235e38f))) {
                                        } else {
                                            if (dot(vec3<f32>(_e2720, _e2721, _e2722), vec3<f32>(_e2720, _e2721, _e2722)) > 0.000000000001f) {
                                                let _e2871 = current_1[0u];
                                                let _e2872 = bitcast<f32>(_e2871);
                                                let _e2875 = current_1[(0u + 1u)];
                                                let _e2876 = bitcast<f32>(_e2875);
                                                let _e2879 = current_1[(0u + 2u)];
                                                let _e2880 = bitcast<f32>(_e2879);
                                                if ((!((abs(_e2872) <= 3.4028235e38f)) | !((abs(_e2876) <= 3.4028235e38f))) | !((abs(_e2880) <= 3.4028235e38f))) {
                                                } else {
                                                    if (dot(vec3<f32>(_e2872, _e2876, _e2880), vec3<f32>(_e2872, _e2876, _e2880)) > 0.000000000001f) {
                                                        let _e2905 = current_1[0u];
                                                        let _e2906 = bitcast<f32>(_e2905);
                                                        let _e2911 = current_1[(0u + 1u)];
                                                        let _e2912 = bitcast<f32>(_e2911);
                                                        let _e2917 = current_1[(0u + 2u)];
                                                        let _e2918 = bitcast<f32>(_e2917);
                                                        let _e2922 = (1f / length(vec3<f32>(_e2906, _e2912, _e2918)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[0u] = bitcast<u32>((_e2906 * _e2922));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 1u)] = bitcast<u32>((_e2912 * _e2922));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 2u)] = bitcast<u32>((_e2918 * _e2922));
                                                        let _e2941 = offset[0u];
                                                        let _e2942 = bitcast<f32>(_e2941);
                                                        let _e2947 = offset[(0u + 1u)];
                                                        let _e2948 = bitcast<f32>(_e2947);
                                                        let _e2953 = offset[(0u + 2u)];
                                                        let _e2954 = bitcast<f32>(_e2953);
                                                        let _e2958 = (1f / length(vec3<f32>(_e2942, _e2948, _e2954)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[0u] = bitcast<u32>((_e2942 * _e2958));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 1u)] = bitcast<u32>((_e2948 * _e2958));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 2u)] = bitcast<u32>((_e2954 * _e2958));
                                                        let _e2977 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[0u];
                                                        let _e2978 = bitcast<f32>(_e2977);
                                                        let _e2983 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 1u)];
                                                        let _e2984 = bitcast<f32>(_e2983);
                                                        let _e2989 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 2u)];
                                                        let _e2990 = bitcast<f32>(_e2989);
                                                        let _e2993 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[0u];
                                                        let _e2994 = bitcast<f32>(_e2993);
                                                        let _e2999 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 1u)];
                                                        let _e3000 = bitcast<f32>(_e2999);
                                                        let _e3005 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 2u)];
                                                        let _e3006 = bitcast<f32>(_e3005);
                                                        let _e3009 = dot(vec3<f32>(_e2978, _e2984, _e2990), vec3<f32>(_e2994, _e3000, _e3006));
                                                        if (_e3009 > 0.99999976f) {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        } else {
                                                            if (_e3009 < -0.99999976f) {
                                                                let _e3044 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e2990) & 2147483648u)));
                                                                let _e3047 = (-1f / (_e2990 + _e3044));
                                                                let _e3055 = sin(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e3055 * -(_e2984));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e3044 + ((_e2984 * _e2984) * _e3047)) * _e3055);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e2978 * _e2984) * _e3047) * _e3055);
                                                            } else {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e3009 + 1f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e2978, _e2984, _e2990), vec3<f32>(_e2994, _e3000, _e3006)).z;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e2978, _e2984, _e2990), vec3<f32>(_e2994, _e3000, _e3006)).y;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e2978, _e2984, _e2990), vec3<f32>(_e2994, _e3000, _e3006)).x;
                                                            }
                                                        }
                                                        let _e3070 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3072 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3074 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3076 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3086 = (1f / sqrt(((_e3070 * _e3070) + ((_e3072 * _e3072) + ((_e3074 * _e3074) + (_e3076 * _e3076))))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[0u] = bitcast<u32>((_e3076 * _e3086));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 1u)] = bitcast<u32>((_e3074 * _e3086));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 2u)] = bitcast<u32>((_e3072 * _e3086));
                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 3u)] = bitcast<u32>((_e3070 * _e3086));
                                                        let _e3114 = storage_0_2_[((_e2615 * 20u) + skeleton_base_1)];
                                                        if (_e3114 < _e2615) {
                                                            let _e3118 = ((_e3114 * 36u) + base_1);
                                                            let _e3123 = storage_0_4_[(_e3118 + 16u)];
                                                            let _e3129 = storage_0_4_[(_e3118 + 17u)];
                                                            let _e3135 = storage_0_4_[(_e3118 + 18u)];
                                                            let _e3141 = storage_0_4_[(_e3118 + 19u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3141);
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3135);
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3129);
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e3123);
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        }
                                                        let _e3156 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3158 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3160 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3162 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3169 = ((_e3156 * _e3156) + ((_e3158 * _e3158) + ((_e3160 * _e3160) + (_e3162 * _e3162))));
                                                        let _e3171 = (-(_e3162) / _e3169);
                                                        let _e3173 = (-(_e3160) / _e3169);
                                                        let _e3175 = (-(_e3158) / _e3169);
                                                        let _e3176 = (_e3156 / _e3169);
                                                        let _e3179 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[0u];
                                                        let _e3180 = bitcast<f32>(_e3179);
                                                        let _e3185 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 1u)];
                                                        let _e3186 = bitcast<f32>(_e3185);
                                                        let _e3191 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 2u)];
                                                        let _e3192 = bitcast<f32>(_e3191);
                                                        let _e3197 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 3u)];
                                                        let _e3198 = bitcast<f32>(_e3197);
                                                        let _e3205 = (((_e3192 * _e3173) + ((_e3180 * _e3176) + (_e3198 * _e3171))) - (_e3186 * _e3175));
                                                        let _e3212 = ((_e3180 * _e3175) + ((_e3198 * _e3173) + ((_e3186 * _e3176) - (_e3192 * _e3171))));
                                                        let _e3219 = ((_e3198 * _e3175) + (((_e3186 * _e3171) + (_e3192 * _e3176)) - (_e3180 * _e3173)));
                                                        let _e3226 = ((((_e3198 * _e3176) - (_e3180 * _e3171)) - (_e3186 * _e3173)) - (_e3192 * _e3175));
                                                        let _e3229 = ((_e2615 * 36u) + base_1);
                                                        let _e3234 = storage_0_4_[(_e3229 + 16u)];
                                                        let _e3235 = bitcast<f32>(_e3234);
                                                        let _e3240 = storage_0_4_[(_e3229 + 17u)];
                                                        let _e3241 = bitcast<f32>(_e3240);
                                                        let _e3246 = storage_0_4_[(_e3229 + 18u)];
                                                        let _e3247 = bitcast<f32>(_e3246);
                                                        let _e3252 = storage_0_4_[(_e3229 + 19u)];
                                                        let _e3253 = bitcast<f32>(_e3252);
                                                        solved_1[0u] = bitcast<u32>((((_e3212 * _e3247) + ((_e3226 * _e3235) + (_e3205 * _e3253))) - (_e3219 * _e3241)));
                                                        solved_1[(0u + 1u)] = bitcast<u32>(((_e3219 * _e3235) + ((_e3212 * _e3253) + ((_e3226 * _e3241) - (_e3205 * _e3247)))));
                                                        solved_1[(0u + 2u)] = bitcast<u32>(((_e3219 * _e3253) + (((_e3205 * _e3241) + (_e3226 * _e3247)) - (_e3212 * _e3235))));
                                                        solved_1[(0u + 3u)] = bitcast<u32>(((((_e3226 * _e3253) - (_e3205 * _e3235)) - (_e3212 * _e3241)) - (_e3219 * _e3247)));
                                                        let _e3301 = (_e2701 + 4u);
                                                        let _e3304 = storage_0_4_[_e3301];
                                                        let _e3306 = (_e2701 + 5u);
                                                        let _e3309 = storage_0_4_[_e3306];
                                                        let _e3311 = (_e2701 + 6u);
                                                        let _e3314 = storage_0_4_[_e3311];
                                                        let _e3316 = (_e2701 + 7u);
                                                        let _e3319 = storage_0_4_[_e3316];
                                                        local_1[0u] = _e3304;
                                                        local_1[(0u + 1u)] = _e3309;
                                                        local_1[(0u + 2u)] = _e3314;
                                                        local_1[(0u + 3u)] = _e3319;
                                                        if !((_e2621 >= 1f)) {
                                                            let _e3333 = local_1[0u];
                                                            let _e3334 = bitcast<f32>(_e3333);
                                                            let _e3337 = solved_1[0u];
                                                            let _e3338 = bitcast<f32>(_e3337);
                                                            let _e3344 = local_1[(0u + 1u)];
                                                            let _e3345 = bitcast<f32>(_e3344);
                                                            let _e3350 = solved_1[(0u + 1u)];
                                                            let _e3351 = bitcast<f32>(_e3350);
                                                            let _e3358 = local_1[(0u + 2u)];
                                                            let _e3359 = bitcast<f32>(_e3358);
                                                            let _e3364 = solved_1[(0u + 2u)];
                                                            let _e3365 = bitcast<f32>(_e3364);
                                                            let _e3372 = local_1[(0u + 3u)];
                                                            let _e3373 = bitcast<f32>(_e3372);
                                                            let _e3378 = solved_1[(0u + 3u)];
                                                            let _e3379 = bitcast<f32>(_e3378);
                                                            let _e3381 = ((((_e3334 * _e3338) + (_e3345 * _e3351)) + (_e3359 * _e3365)) + (_e3373 * _e3379));
                                                            if (_e3381 < 0f) {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e3379);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e3365);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e3351);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e3338);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e3381);
                                                            } else {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e3379;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e3365;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e3351;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e3338;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e3381;
                                                            }
                                                            let _e3400 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e3402 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e3404 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e3406 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e3408 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                            if (_e3408 > 0.9999999f) {
                                                                let _e3412 = (1f - _e2621);
                                                                let _e3415 = ((_e3412 * _e3334) + (_e2621 * _e3406));
                                                                let _e3418 = ((_e3412 * _e3345) + (_e2621 * _e3404));
                                                                let _e3421 = ((_e3412 * _e3359) + (_e2621 * _e3402));
                                                                let _e3424 = ((_e3412 * _e3373) + (_e2621 * _e3400));
                                                                let _e3434 = (1f / sqrt(((_e3424 * _e3424) + ((_e3421 * _e3421) + ((_e3418 * _e3418) + (_e3415 * _e3415))))));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e3424 * _e3434);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e3421 * _e3434);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e3418 * _e3434);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e3415 * _e3434);
                                                            } else {
                                                                let _e3449 = select(_e3408, -(_e3408), (_e3408 < 0f));
                                                                let _e3451 = (1f - _e3449);
                                                                let _e3479 = (((_e3449 * ((_e3449 * ((_e3449 * ((_e3449 * ((_e3449 * ((_e3449 * (0.00667009f - (_e3449 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e3451, 0f, (_e3451 < 0f))));
                                                                let _e3482 = select(_e3479, (3.1415927f - _e3479), !((_e3408 >= 0f)));
                                                                let _e3486 = sin(((1f - _e2621) * _e3482));
                                                                let _e3488 = sin((_e2621 * _e3482));
                                                                let _e3491 = (1f / sin(_e3482));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e3373 * _e3486) + (_e3400 * _e3488)) * _e3491);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e3359 * _e3486) + (_e3402 * _e3488)) * _e3491);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e3345 * _e3486) + (_e3404 * _e3488)) * _e3491);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e3334 * _e3486) + (_e3406 * _e3488)) * _e3491);
                                                            }
                                                            let _e3513 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e3515 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e3517 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e3519 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_22_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                            value[0u] = bitcast<u32>(_e3519);
                                                            value[(0u + 1u)] = bitcast<u32>(_e3517);
                                                            value[(0u + 2u)] = bitcast<u32>(_e3515);
                                                            value[(0u + 3u)] = bitcast<u32>(_e3513);
                                                        } else {
                                                            let _e3540 = solved_1[0u];
                                                            value[0u] = _e3540;
                                                            let _e3547 = solved_1[(0u + 1u)];
                                                            value[(0u + 1u)] = _e3547;
                                                            let _e3556 = solved_1[(0u + 2u)];
                                                            value[(0u + 2u)] = _e3556;
                                                            let _e3565 = solved_1[(0u + 3u)];
                                                            value[(0u + 3u)] = _e3565;
                                                        }
                                                        let _e3572 = value[0u];
                                                        storage_0_4_[_e3301] = _e3572;
                                                        let _e3577 = value[(0u + 1u)];
                                                        storage_0_4_[_e3306] = _e3577;
                                                        let _e3582 = value[(0u + 2u)];
                                                        storage_0_4_[_e3311] = _e3582;
                                                        let _e3587 = value[(0u + 3u)];
                                                        storage_0_4_[_e3316] = _e3587;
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
                let _e3591 = (_e229 + 1u);
                let _e3594 = storage_0_3_[_e3591];
                let _e3596 = (_e229 + 2u);
                let _e3599 = storage_0_3_[_e3596];
                let _e3604 = storage_0_3_[(_e229 + 12u)];
                let _e3605 = bitcast<f32>(_e3604);
                let _e3607 = (_e229 + 4u);
                let _e3610 = storage_0_3_[_e3607];
                let _e3611 = bitcast<f32>(_e3610);
                let _e3613 = (_e229 + 5u);
                let _e3616 = storage_0_3_[_e3613];
                let _e3617 = bitcast<f32>(_e3616);
                let _e3619 = (_e229 + 6u);
                let _e3622 = storage_0_3_[_e3619];
                let _e3623 = bitcast<f32>(_e3622);
                if !((_e3605 <= 0f)) {
                    if ((_e3594 == _e3599) | ((_e3599 >= joint_count_1) | ((_e3594 >= joint_count_1) | ((!((abs(_e3611) <= 3.4028235e38f)) | !((abs(_e3617) <= 3.4028235e38f))) | !((abs(_e3623) <= 3.4028235e38f)))))) {
                    } else {
                        let _e3649 = ((_e3599 * 20u) + skeleton_base_1);
                        let _e3652 = storage_0_2_[_e3649];
                        if (_e3652 < joint_count_1) {
                            cursor_u002e_sroa_u002e_0_u002e_014_ = _e3652;
                            step_u002e_sroa_u002e_0_u002e_013_ = 0u;
                            loop {
                                let _e3658 = cursor_u002e_sroa_u002e_0_u002e_014_;
                                let _e3660 = step_u002e_sroa_u002e_0_u002e_013_;
                                if (_e3658 == _e3594) {
                                    joint_u002e_sroa_u002e_0_3 = 0u;
                                    exit_id = 1u;
                                    break;
                                } else {
                                    let _e3667 = storage_0_2_[((_e3658 * 20u) + skeleton_base_1)];
                                    let _e3669 = (_e3660 + 1u);
                                    if ((_e3669 < joint_count_1) & (_e3667 < joint_count_1)) {
                                        cursor_u002e_sroa_u002e_0_u002e_014_ = _e3667;
                                        step_u002e_sroa_u002e_0_u002e_013_ = _e3669;
                                        continue;
                                    } else {
                                        exit_id = 2u;
                                        break;
                                    }
                                }
                            }
                            let _e3684 = exit_id;
                            if (_e3684 == 1u) {
                                loop {
                                    let _e3688 = joint_u002e_sroa_u002e_0_3;
                                    let _e3691 = ((_e3688 * 36u) + base_1);
                                    let _e3696 = storage_0_4_[(_e3691 + 4u)];
                                    let _e3701 = storage_0_4_[(_e3691 + 5u)];
                                    let _e3706 = storage_0_4_[(_e3691 + 6u)];
                                    let _e3711 = storage_0_4_[(_e3691 + 7u)];
                                    storage_0_4_[(_e3691 + 20u)] = _e3696;
                                    storage_0_4_[(_e3691 + 21u)] = _e3701;
                                    storage_0_4_[(_e3691 + 22u)] = _e3706;
                                    storage_0_4_[(_e3691 + 23u)] = _e3711;
                                    let _e3729 = (_e3688 + 1u);
                                    if (_e3729 == joint_count_1) {
                                        break;
                                    } else {
                                        joint_u002e_sroa_u002e_0_3 = _e3729;
                                        continue;
                                    }
                                }
                                let _e3734 = ((_e3599 * 36u) + base_1);
                                moved_u002e_sroa_u002e_0_ = 0u;
                                iteration_u002e_sroa_u002e_0_ = 0u;
                                loop {
                                    let _e3746 = moved_u002e_sroa_u002e_0_;
                                    let _e3748 = iteration_u002e_sroa_u002e_0_;
                                    _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                    let _e3751 = storage_0_4_[(_e3734 + 12u)];
                                    let _e3755 = storage_0_4_[(_e3734 + 13u)];
                                    let _e3759 = storage_0_4_[(_e3734 + 14u)];
                                    if !((length(vec3<f32>((bitcast<f32>(_e3751) - _e3611), (bitcast<f32>(_e3755) - _e3617), (bitcast<f32>(_e3759) - _e3623))) <= 0.0001f)) {
                                        let _e3771 = storage_0_3_[_e3591];
                                        let _e3774 = storage_0_3_[_e3596];
                                        let _e3780 = storage_0_2_[((_e3774 * 20u) + skeleton_base_1)];
                                        if (_e3780 < joint_count_1) {
                                            moved_u002e_sroa_u002e_0_u002e_026_ = 0u;
                                            cursor_u002e_sroa_u002e_0_u002e_024_ = _e3780;
                                            step_u002e_sroa_u002e_0_u002e_022_ = 0u;
                                            loop {
                                                let _e3788 = moved_u002e_sroa_u002e_0_u002e_026_;
                                                let _e3790 = cursor_u002e_sroa_u002e_0_u002e_024_;
                                                let _e3792 = step_u002e_sroa_u002e_0_u002e_022_;
                                                let _e3795 = storage_0_3_[_e3596];
                                                let _e3798 = storage_0_3_[_e3607];
                                                let _e3802 = storage_0_3_[_e3613];
                                                let _e3806 = storage_0_3_[_e3619];
                                                let _e3810 = ((_e3795 * 36u) + base_1);
                                                let _e3815 = storage_0_4_[(_e3810 + 12u)];
                                                let _e3821 = storage_0_4_[(_e3810 + 13u)];
                                                let _e3827 = storage_0_4_[(_e3810 + 14u)];
                                                let _e3831 = ((_e3790 * 36u) + base_1);
                                                let _e3836 = storage_0_4_[(_e3831 + 12u)];
                                                let _e3837 = bitcast<f32>(_e3836);
                                                let _e3842 = storage_0_4_[(_e3831 + 13u)];
                                                let _e3843 = bitcast<f32>(_e3842);
                                                let _e3848 = storage_0_4_[(_e3831 + 14u)];
                                                let _e3849 = bitcast<f32>(_e3848);
                                                let _e3850 = (bitcast<f32>(_e3815) - _e3837);
                                                let _e3851 = (bitcast<f32>(_e3821) - _e3843);
                                                let _e3852 = (bitcast<f32>(_e3827) - _e3849);
                                                to_tip[0u] = bitcast<u32>(_e3850);
                                                to_tip[(0u + 1u)] = bitcast<u32>(_e3851);
                                                to_tip[(0u + 2u)] = bitcast<u32>(_e3852);
                                                let _e3862 = (bitcast<f32>(_e3798) - _e3837);
                                                let _e3863 = (bitcast<f32>(_e3802) - _e3843);
                                                let _e3864 = (bitcast<f32>(_e3806) - _e3849);
                                                to_target[0u] = bitcast<u32>(_e3862);
                                                to_target[(0u + 1u)] = bitcast<u32>(_e3863);
                                                to_target[(0u + 2u)] = bitcast<u32>(_e3864);
                                                if ((!((abs(_e3850) <= 3.4028235e38f)) | !((abs(_e3851) <= 3.4028235e38f))) | !((abs(_e3852) <= 3.4028235e38f))) {
                                                    _0_u002e_sroa_u002e_0_u002e_1_ = _e3788;
                                                } else {
                                                    if (dot(vec3<f32>(_e3850, _e3851, _e3852), vec3<f32>(_e3850, _e3851, _e3852)) > 0.000000000001f) {
                                                        if ((!((abs(_e3862) <= 3.4028235e38f)) | !((abs(_e3863) <= 3.4028235e38f))) | !((abs(_e3864) <= 3.4028235e38f))) {
                                                            _0_u002e_sroa_u002e_0_u002e_1_ = _e3788;
                                                        } else {
                                                            if (dot(vec3<f32>(_e3862, _e3863, _e3864), vec3<f32>(_e3862, _e3863, _e3864)) > 0.000000000001f) {
                                                                let _e3919 = to_tip[0u];
                                                                let _e3920 = bitcast<f32>(_e3919);
                                                                let _e3925 = to_tip[(0u + 1u)];
                                                                let _e3926 = bitcast<f32>(_e3925);
                                                                let _e3931 = to_tip[(0u + 2u)];
                                                                let _e3932 = bitcast<f32>(_e3931);
                                                                let _e3936 = (1f / length(vec3<f32>(_e3920, _e3926, _e3932)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_9_[0u] = bitcast<u32>((_e3920 * _e3936));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_9_[(0u + 1u)] = bitcast<u32>((_e3926 * _e3936));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_9_[(0u + 2u)] = bitcast<u32>((_e3932 * _e3936));
                                                                let _e3955 = to_target[0u];
                                                                let _e3956 = bitcast<f32>(_e3955);
                                                                let _e3961 = to_target[(0u + 1u)];
                                                                let _e3962 = bitcast<f32>(_e3961);
                                                                let _e3967 = to_target[(0u + 2u)];
                                                                let _e3968 = bitcast<f32>(_e3967);
                                                                let _e3972 = (1f / length(vec3<f32>(_e3956, _e3962, _e3968)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_10_[0u] = bitcast<u32>((_e3956 * _e3972));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_10_[(0u + 1u)] = bitcast<u32>((_e3962 * _e3972));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_10_[(0u + 2u)] = bitcast<u32>((_e3968 * _e3972));
                                                                let _e3991 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_9_[0u];
                                                                let _e3992 = bitcast<f32>(_e3991);
                                                                let _e3997 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_9_[(0u + 1u)];
                                                                let _e3998 = bitcast<f32>(_e3997);
                                                                let _e4003 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_9_[(0u + 2u)];
                                                                let _e4004 = bitcast<f32>(_e4003);
                                                                let _e4007 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_10_[0u];
                                                                let _e4008 = bitcast<f32>(_e4007);
                                                                let _e4013 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_10_[(0u + 1u)];
                                                                let _e4014 = bitcast<f32>(_e4013);
                                                                let _e4019 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_10_[(0u + 2u)];
                                                                let _e4020 = bitcast<f32>(_e4019);
                                                                let _e4023 = dot(vec3<f32>(_e3992, _e3998, _e4004), vec3<f32>(_e4008, _e4014, _e4020));
                                                                if (_e4023 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e4023 < -0.99999976f) {
                                                                        let _e4058 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e4004) & 2147483648u)));
                                                                        let _e4061 = (-1f / (_e4004 + _e4058));
                                                                        let _e4069 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e4069 * -(_e3998));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e4058 + ((_e3998 * _e3998) * _e4061)) * _e4069);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e3992 * _e3998) * _e4061) * _e4069);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4023 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3992, _e3998, _e4004), vec3<f32>(_e4008, _e4014, _e4020)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3992, _e3998, _e4004), vec3<f32>(_e4008, _e4014, _e4020)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3992, _e3998, _e4004), vec3<f32>(_e4008, _e4014, _e4020)).x;
                                                                    }
                                                                }
                                                                let _e4084 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e4086 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e4088 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e4090 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e4100 = (1f / sqrt(((_e4084 * _e4084) + ((_e4086 * _e4086) + ((_e4088 * _e4088) + (_e4090 * _e4090))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta[0u] = bitcast<u32>((_e4090 * _e4100));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta[(0u + 1u)] = bitcast<u32>((_e4088 * _e4100));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta[(0u + 2u)] = bitcast<u32>((_e4086 * _e4100));
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta[(0u + 3u)] = bitcast<u32>((_e4084 * _e4100));
                                                                let _e4128 = storage_0_2_[((_e3790 * 20u) + skeleton_base_1)];
                                                                if (_e4128 < _e3790) {
                                                                    let _e4132 = ((_e4128 * 36u) + base_1);
                                                                    let _e4137 = storage_0_4_[(_e4132 + 16u)];
                                                                    let _e4143 = storage_0_4_[(_e4132 + 17u)];
                                                                    let _e4149 = storage_0_4_[(_e4132 + 18u)];
                                                                    let _e4155 = storage_0_4_[(_e4132 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4155);
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4149);
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4143);
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e4137);
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                }
                                                                let _e4170 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e4172 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e4174 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e4176 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e4183 = ((_e4170 * _e4170) + ((_e4172 * _e4172) + ((_e4174 * _e4174) + (_e4176 * _e4176))));
                                                                let _e4185 = (-(_e4176) / _e4183);
                                                                let _e4187 = (-(_e4174) / _e4183);
                                                                let _e4189 = (-(_e4172) / _e4183);
                                                                let _e4190 = (_e4170 / _e4183);
                                                                let _e4193 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta[0u];
                                                                let _e4194 = bitcast<f32>(_e4193);
                                                                let _e4199 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta[(0u + 1u)];
                                                                let _e4200 = bitcast<f32>(_e4199);
                                                                let _e4205 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta[(0u + 2u)];
                                                                let _e4206 = bitcast<f32>(_e4205);
                                                                let _e4211 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_45_u002e_1_u002e_delta[(0u + 3u)];
                                                                let _e4212 = bitcast<f32>(_e4211);
                                                                let _e4219 = (((_e4206 * _e4187) + ((_e4194 * _e4190) + (_e4212 * _e4185))) - (_e4200 * _e4189));
                                                                let _e4226 = ((_e4194 * _e4189) + ((_e4212 * _e4187) + ((_e4200 * _e4190) - (_e4206 * _e4185))));
                                                                let _e4233 = ((_e4212 * _e4189) + (((_e4200 * _e4185) + (_e4206 * _e4190)) - (_e4194 * _e4187)));
                                                                let _e4240 = ((((_e4212 * _e4190) - (_e4194 * _e4185)) - (_e4200 * _e4187)) - (_e4206 * _e4189));
                                                                let _e4243 = ((_e3790 * 36u) + base_1);
                                                                let _e4248 = storage_0_4_[(_e4243 + 16u)];
                                                                let _e4249 = bitcast<f32>(_e4248);
                                                                let _e4254 = storage_0_4_[(_e4243 + 17u)];
                                                                let _e4255 = bitcast<f32>(_e4254);
                                                                let _e4260 = storage_0_4_[(_e4243 + 18u)];
                                                                let _e4261 = bitcast<f32>(_e4260);
                                                                let _e4266 = storage_0_4_[(_e4243 + 19u)];
                                                                let _e4267 = bitcast<f32>(_e4266);
                                                                solved[0u] = bitcast<u32>((((_e4226 * _e4261) + ((_e4240 * _e4249) + (_e4219 * _e4267))) - (_e4233 * _e4255)));
                                                                solved[(0u + 1u)] = bitcast<u32>(((_e4233 * _e4249) + ((_e4226 * _e4267) + ((_e4240 * _e4255) - (_e4219 * _e4261)))));
                                                                solved[(0u + 2u)] = bitcast<u32>(((_e4233 * _e4267) + (((_e4219 * _e4255) + (_e4240 * _e4261)) - (_e4226 * _e4249))));
                                                                solved[(0u + 3u)] = bitcast<u32>(((((_e4240 * _e4267) - (_e4219 * _e4249)) - (_e4226 * _e4255)) - (_e4233 * _e4261)));
                                                                let _e4315 = (_e3831 + 4u);
                                                                let _e4318 = storage_0_4_[_e4315];
                                                                let _e4321 = (_e3831 + 5u);
                                                                let _e4324 = storage_0_4_[_e4321];
                                                                let _e4326 = (_e3831 + 6u);
                                                                let _e4329 = storage_0_4_[_e4326];
                                                                let _e4332 = (_e3831 + 7u);
                                                                let _e4335 = storage_0_4_[_e4332];
                                                                let _e4339 = solved[0u];
                                                                let _e4340 = bitcast<f32>(_e4339);
                                                                let _e4343 = solved[(0u + 1u)];
                                                                let _e4344 = bitcast<f32>(_e4343);
                                                                let _e4347 = solved[(0u + 2u)];
                                                                let _e4348 = bitcast<f32>(_e4347);
                                                                let _e4351 = solved[(0u + 3u)];
                                                                let _e4352 = bitcast<f32>(_e4351);
                                                                if !((abs((_e4340 - bitcast<f32>(_e4318))) <= 0.000001f)) {
                                                                    storage_0_4_[_e4315] = bitcast<u32>(_e4340);
                                                                    storage_0_4_[_e4321] = bitcast<u32>(_e4344);
                                                                    storage_0_4_[_e4326] = bitcast<u32>(_e4348);
                                                                    storage_0_4_[_e4332] = bitcast<u32>(_e4352);
                                                                    _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                                                    _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                } else {
                                                                    if !((abs((_e4344 - bitcast<f32>(_e4324))) <= 0.000001f)) {
                                                                        storage_0_4_[_e4315] = bitcast<u32>(_e4340);
                                                                        storage_0_4_[_e4321] = bitcast<u32>(_e4344);
                                                                        storage_0_4_[_e4326] = bitcast<u32>(_e4348);
                                                                        storage_0_4_[_e4332] = bitcast<u32>(_e4352);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                                                        _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                    } else {
                                                                        if !((abs((_e4348 - bitcast<f32>(_e4329))) <= 0.000001f)) {
                                                                            storage_0_4_[_e4315] = bitcast<u32>(_e4340);
                                                                            storage_0_4_[_e4321] = bitcast<u32>(_e4344);
                                                                            storage_0_4_[_e4326] = bitcast<u32>(_e4348);
                                                                            storage_0_4_[_e4332] = bitcast<u32>(_e4352);
                                                                            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                                                            _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                        } else {
                                                                            if !((abs((_e4352 - bitcast<f32>(_e4335))) <= 0.000001f)) {
                                                                                storage_0_4_[_e4315] = bitcast<u32>(_e4340);
                                                                                storage_0_4_[_e4321] = bitcast<u32>(_e4344);
                                                                                storage_0_4_[_e4326] = bitcast<u32>(_e4348);
                                                                                storage_0_4_[_e4332] = bitcast<u32>(_e4352);
                                                                                _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                                                                _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                            } else {
                                                                                _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = _e3788;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                let _e4432 = _0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                                _0_u002e_sroa_u002e_0_u002e_1_ = _e4432;
                                                            } else {
                                                                _0_u002e_sroa_u002e_0_u002e_1_ = _e3788;
                                                            }
                                                        }
                                                    } else {
                                                        _0_u002e_sroa_u002e_0_u002e_1_ = _e3788;
                                                    }
                                                }
                                                let _e4437 = _0_u002e_sroa_u002e_0_u002e_1_;
                                                out_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e4437;
                                                let _e4439 = (_e3790 != _e3771);
                                                if _e4439 {
                                                    let _e4445 = storage_0_2_[((_e3790 * 20u) + skeleton_base_1)];
                                                    cursor_u002e_sroa_u002e_0_u002e_1_ = _e4445;
                                                } else {
                                                    cursor_u002e_sroa_u002e_0_u002e_1_ = _e3790;
                                                }
                                                let _e4449 = cursor_u002e_sroa_u002e_0_u002e_1_;
                                                let _e4451 = (_e3792 + 1u);
                                                if select(false, (_e4451 < joint_count_1), (_e4439 & (_e4449 < joint_count_1))) {
                                                    moved_u002e_sroa_u002e_0_u002e_026_ = _e4437;
                                                    cursor_u002e_sroa_u002e_0_u002e_024_ = _e4449;
                                                    step_u002e_sroa_u002e_0_u002e_022_ = _e4451;
                                                    continue;
                                                } else {
                                                    break;
                                                }
                                            }
                                            let _e4463 = out_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                                            moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = (_e4463 | _e3746);
                                        } else {
                                            moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e3746;
                                        }
                                        let _e4468 = moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                                        iteration_u002e_sroa_u002e_0_u002e_1_ = (_e3748 + 1u);
                                        moved_u002e_sroa_u002e_0_u002e_1_ = _e4468;
                                    } else {
                                        iteration_u002e_sroa_u002e_0_u002e_1_ = 8u;
                                        moved_u002e_sroa_u002e_0_u002e_1_ = _e3746;
                                    }
                                    let _e4477 = iteration_u002e_sroa_u002e_0_u002e_1_;
                                    let _e4479 = moved_u002e_sroa_u002e_0_u002e_1_;
                                    out_u002e_moved_u002e_sroa_u002e_0_u002e_1_ = _e4479;
                                    if (_e4477 < 8u) {
                                        moved_u002e_sroa_u002e_0_ = _e4479;
                                        iteration_u002e_sroa_u002e_0_ = _e4477;
                                        continue;
                                    } else {
                                        break;
                                    }
                                }
                                let _e4486 = out_u002e_moved_u002e_sroa_u002e_0_u002e_1_;
                                if ((_e3605 < 1f) & (_e4486 != 0u)) {
                                    let _e4494 = storage_0_2_[_e3649];
                                    if (_e4494 < joint_count_1) {
                                        cursor_u002e_sroa_u002e_0_1 = _e4494;
                                        step_u002e_sroa_u002e_0_1 = 0u;
                                        loop {
                                            let _e4500 = cursor_u002e_sroa_u002e_0_1;
                                            let _e4502 = step_u002e_sroa_u002e_0_1;
                                            let _e4505 = ((_e4500 * 36u) + base_1);
                                            let _e4510 = storage_0_4_[(_e4505 + 20u)];
                                            let _e4515 = storage_0_4_[(_e4505 + 21u)];
                                            let _e4520 = storage_0_4_[(_e4505 + 22u)];
                                            let _e4525 = storage_0_4_[(_e4505 + 23u)];
                                            original[0u] = _e4510;
                                            original[(0u + 1u)] = _e4515;
                                            original[(0u + 2u)] = _e4520;
                                            original[(0u + 3u)] = _e4525;
                                            let _e4535 = (_e4505 + 4u);
                                            let _e4538 = storage_0_4_[_e4535];
                                            let _e4540 = (_e4505 + 5u);
                                            let _e4543 = storage_0_4_[_e4540];
                                            let _e4545 = (_e4505 + 6u);
                                            let _e4548 = storage_0_4_[_e4545];
                                            let _e4550 = (_e4505 + 7u);
                                            let _e4553 = storage_0_4_[_e4550];
                                            current[0u] = _e4538;
                                            current[(0u + 1u)] = _e4543;
                                            current[(0u + 2u)] = _e4548;
                                            current[(0u + 3u)] = _e4553;
                                            let _e4564 = original[0u];
                                            let _e4565 = bitcast<f32>(_e4564);
                                            let _e4568 = current[0u];
                                            let _e4569 = bitcast<f32>(_e4568);
                                            let _e4575 = original[(0u + 1u)];
                                            let _e4576 = bitcast<f32>(_e4575);
                                            let _e4581 = current[(0u + 1u)];
                                            let _e4582 = bitcast<f32>(_e4581);
                                            let _e4589 = original[(0u + 2u)];
                                            let _e4590 = bitcast<f32>(_e4589);
                                            let _e4595 = current[(0u + 2u)];
                                            let _e4596 = bitcast<f32>(_e4595);
                                            let _e4603 = original[(0u + 3u)];
                                            let _e4604 = bitcast<f32>(_e4603);
                                            let _e4609 = current[(0u + 3u)];
                                            let _e4610 = bitcast<f32>(_e4609);
                                            let _e4612 = ((((_e4565 * _e4569) + (_e4576 * _e4582)) + (_e4590 * _e4596)) + (_e4604 * _e4610));
                                            if (_e4612 < 0f) {
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e4610);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e4596);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e4582);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e4569);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e4612);
                                            } else {
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e4610;
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e4596;
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e4582;
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e4569;
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e4612;
                                            }
                                            let _e4631 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                            let _e4633 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                            let _e4635 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                            let _e4637 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                            let _e4639 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                            if (_e4639 > 0.9999999f) {
                                                let _e4643 = (1f - _e3605);
                                                let _e4646 = ((_e4643 * _e4565) + (_e3605 * _e4637));
                                                let _e4649 = ((_e4643 * _e4576) + (_e3605 * _e4635));
                                                let _e4652 = ((_e4643 * _e4590) + (_e3605 * _e4633));
                                                let _e4655 = ((_e4643 * _e4604) + (_e3605 * _e4631));
                                                let _e4665 = (1f / sqrt(((_e4655 * _e4655) + ((_e4652 * _e4652) + ((_e4649 * _e4649) + (_e4646 * _e4646))))));
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4655 * _e4665);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e4652 * _e4665);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e4649 * _e4665);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e4646 * _e4665);
                                            } else {
                                                let _e4680 = select(_e4639, -(_e4639), (_e4639 < 0f));
                                                let _e4682 = (1f - _e4680);
                                                let _e4710 = (((_e4680 * ((_e4680 * ((_e4680 * ((_e4680 * ((_e4680 * ((_e4680 * (0.00667009f - (_e4680 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e4682, 0f, (_e4682 < 0f))));
                                                let _e4713 = select(_e4710, (3.1415927f - _e4710), !((_e4639 >= 0f)));
                                                let _e4717 = sin(((1f - _e3605) * _e4713));
                                                let _e4719 = sin((_e3605 * _e4713));
                                                let _e4722 = (1f / sin(_e4713));
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e4604 * _e4717) + (_e4631 * _e4719)) * _e4722);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e4590 * _e4717) + (_e4633 * _e4719)) * _e4722);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e4576 * _e4717) + (_e4635 * _e4719)) * _e4722);
                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4565 * _e4717) + (_e4637 * _e4719)) * _e4722);
                                            }
                                            let _e4744 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                            let _e4746 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                            let _e4748 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                            let _e4750 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                            _68_[0u] = bitcast<u32>(_e4750);
                                            _68_[(0u + 1u)] = bitcast<u32>(_e4748);
                                            _68_[(0u + 2u)] = bitcast<u32>(_e4746);
                                            _68_[(0u + 3u)] = bitcast<u32>(_e4744);
                                            let _e4771 = _68_[0u];
                                            storage_0_4_[_e4535] = _e4771;
                                            let _e4776 = _68_[(0u + 1u)];
                                            storage_0_4_[_e4540] = _e4776;
                                            let _e4781 = _68_[(0u + 2u)];
                                            storage_0_4_[_e4545] = _e4781;
                                            let _e4786 = _68_[(0u + 3u)];
                                            storage_0_4_[_e4550] = _e4786;
                                            let _e4789 = (_e4500 != _e3594);
                                            if _e4789 {
                                                let _e4795 = storage_0_2_[((_e4500 * 20u) + skeleton_base_1)];
                                                cursor_u002e_sroa_u002e_0_u002e_1_1 = _e4795;
                                            } else {
                                                cursor_u002e_sroa_u002e_0_u002e_1_1 = _e4500;
                                            }
                                            let _e4799 = cursor_u002e_sroa_u002e_0_u002e_1_1;
                                            let _e4801 = (_e4502 + 1u);
                                            if select(false, (_e4801 < joint_count_1), (_e4789 & (_e4799 < joint_count_1))) {
                                                cursor_u002e_sroa_u002e_0_1 = _e4799;
                                                step_u002e_sroa_u002e_0_1 = _e4801;
                                                continue;
                                            } else {
                                                exit_id = 2u;
                                                break;
                                            }
                                        }
                                    }
                                }
                            }
                            let _e4814 = exit_id;
                            if (_e4814 == 2u) {
                            }
                        }
                    }
                }
            }
            case 7u: {
                let _e4821 = storage_0_3_[(_e229 + 1u)];
                let _e4826 = storage_0_3_[(_e229 + 2u)];
                let _e4831 = storage_0_3_[(_e229 + 3u)];
                let _e4838 = storage_0_3_[(_e229 + 7u)];
                let _e4839 = bitcast<f32>(_e4838);
                let _e4844 = storage_0_3_[(_e229 + 12u)];
                let _e4845 = bitcast<f32>(_e4844);
                let _e4850 = storage_0_3_[(_e229 + 8u)];
                let _e4851 = bitcast<f32>(_e4850);
                let _e4854 = storage_0_3_[(_e229 + 4u)];
                let _e4855 = bitcast<f32>(_e4854);
                let _e4860 = storage_0_3_[(_e229 + 5u)];
                let _e4861 = bitcast<f32>(_e4860);
                let _e4866 = storage_0_3_[(_e229 + 6u)];
                let _e4867 = bitcast<f32>(_e4866);
                if (((_e4821 >= joint_count_1) | (_e4826 >= joint_count_1)) | (_e4831 >= joint_count_1)) {
                } else {
                    if ((_e4839 >= f32(joint_count_1)) | ((_e4839 < 0f) | !((abs(_e4839) <= 3.4028235e38f)))) {
                    } else {
                        if ((!((abs(_e4855) <= 3.4028235e38f)) | !((abs(_e4861) <= 3.4028235e38f))) | !((abs(_e4867) <= 3.4028235e38f))) {
                        } else {
                            if ((_e4845 <= 0f) | !((abs(_e4851) <= 3.4028235e38f))) {
                            } else {
                                let _e4903 = u32(_e4839);
                                let _e4909 = storage_0_2_[((_e4903 * 20u) + skeleton_base_1)];
                                if (_e4909 < joint_count_1) {
                                    stage_u002e_sroa_u002e_0_ = 0u;
                                    cursor_u002e_sroa_u002e_0_ = _e4909;
                                    step_u002e_sroa_u002e_0_ = 0u;
                                    valid_u002e_sroa_u002e_0_ = 0u;
                                    loop {
                                        let _e4919 = stage_u002e_sroa_u002e_0_;
                                        let _e4921 = cursor_u002e_sroa_u002e_0_;
                                        let _e4923 = step_u002e_sroa_u002e_0_;
                                        let _e4925 = valid_u002e_sroa_u002e_0_;
                                        if ((_e4919 == 0u) & (_e4921 == _e4831)) {
                                            valid_u002e_sroa_u002e_0_u002e_1_ = _e4925;
                                            stage_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                        } else {
                                            if ((_e4919 == 1u) & (_e4921 == _e4826)) {
                                                valid_u002e_sroa_u002e_0_u002e_1_ = _e4925;
                                                stage_u002e_sroa_u002e_0_u002e_1_ = 2u;
                                            } else {
                                                let _e4943 = ((_e4919 == 2u) & (_e4921 == _e4821));
                                                valid_u002e_sroa_u002e_0_u002e_1_ = select(_e4925, 1u, _e4943);
                                                stage_u002e_sroa_u002e_0_u002e_1_ = select(_e4919, 3u, _e4943);
                                            }
                                        }
                                        let _e4951 = valid_u002e_sroa_u002e_0_u002e_1_;
                                        out_u002e_valid_u002e_sroa_u002e_0_u002e_1_ = _e4951;
                                        let _e4954 = stage_u002e_sroa_u002e_0_u002e_1_;
                                        let _e4960 = storage_0_2_[((_e4921 * 20u) + skeleton_base_1)];
                                        let _e4962 = (_e4923 + 1u);
                                        if ((_e4962 < joint_count_1) & (_e4960 < joint_count_1)) {
                                            stage_u002e_sroa_u002e_0_ = _e4954;
                                            cursor_u002e_sroa_u002e_0_ = _e4960;
                                            step_u002e_sroa_u002e_0_ = _e4962;
                                            valid_u002e_sroa_u002e_0_ = _e4951;
                                            continue;
                                        } else {
                                            break;
                                        }
                                    }
                                    let _e4975 = out_u002e_valid_u002e_sroa_u002e_0_u002e_1_;
                                    if (_e4975 == 0u) {
                                    } else {
                                        _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                        let _e4982 = ((_e4821 * 36u) + base_1);
                                        let _e4987 = storage_0_4_[(_e4982 + 12u)];
                                        let _e4988 = bitcast<f32>(_e4987);
                                        let _e4993 = storage_0_4_[(_e4982 + 13u)];
                                        let _e4994 = bitcast<f32>(_e4993);
                                        let _e4999 = storage_0_4_[(_e4982 + 14u)];
                                        let _e5000 = bitcast<f32>(_e4999);
                                        let _e5003 = ((_e4826 * 36u) + base_1);
                                        let _e5008 = storage_0_4_[(_e5003 + 12u)];
                                        let _e5009 = bitcast<f32>(_e5008);
                                        let _e5014 = storage_0_4_[(_e5003 + 13u)];
                                        let _e5015 = bitcast<f32>(_e5014);
                                        let _e5020 = storage_0_4_[(_e5003 + 14u)];
                                        let _e5021 = bitcast<f32>(_e5020);
                                        let _e5024 = ((_e4831 * 36u) + base_1);
                                        let _e5029 = storage_0_4_[(_e5024 + 12u)];
                                        let _e5030 = bitcast<f32>(_e5029);
                                        let _e5035 = storage_0_4_[(_e5024 + 13u)];
                                        let _e5036 = bitcast<f32>(_e5035);
                                        let _e5041 = storage_0_4_[(_e5024 + 14u)];
                                        let _e5042 = bitcast<f32>(_e5041);
                                        let _e5045 = ((_e4903 * 36u) + base_1);
                                        let _e5050 = storage_0_4_[(_e5045 + 12u)];
                                        let _e5051 = bitcast<f32>(_e5050);
                                        let _e5056 = storage_0_4_[(_e5045 + 13u)];
                                        let _e5057 = bitcast<f32>(_e5056);
                                        let _e5062 = storage_0_4_[(_e5045 + 14u)];
                                        let _e5063 = bitcast<f32>(_e5062);
                                        let _e5064 = (_e5009 - _e4988);
                                        let _e5065 = (_e5015 - _e4994);
                                        let _e5066 = (_e5021 - _e5000);
                                        let _e5067 = (_e5030 - _e5009);
                                        let _e5068 = (_e5036 - _e5015);
                                        let _e5069 = (_e5042 - _e5021);
                                        let _e5074 = length(vec3<f32>(_e5064, _e5065, _e5066));
                                        let _e5076 = length(vec3<f32>(_e5067, _e5068, _e5069));
                                        let _e5078 = length(vec3<f32>((_e5051 - _e5030), (_e5057 - _e5036), (_e5063 - _e5042)));
                                        if (((_e5074 <= 0.000001f) | (_e5076 <= 0.000001f)) | (_e5078 <= 0.000001f)) {
                                        } else {
                                            let _e5087 = (_e4855 - _e4988);
                                            let _e5088 = (_e4861 - _e4994);
                                            let _e5089 = (_e4867 - _e5000);
                                            let _e5091 = length(vec3<f32>(_e5087, _e5088, _e5089));
                                            if !((_e5091 <= 0.000001f)) {
                                                let _e5095 = (_e5087 / _e5091);
                                                let _e5096 = (_e5088 / _e5091);
                                                let _e5097 = (_e5089 / _e5091);
                                                let _e5098 = (_e5051 - _e5009);
                                                let _e5099 = (_e5057 - _e5015);
                                                let _e5100 = (_e5063 - _e5021);
                                                let _e5104 = (1f / length(vec3<f32>(_e5064, _e5065, _e5066)));
                                                let _e5105 = (_e5064 * _e5104);
                                                let _e5106 = (_e5065 * _e5104);
                                                let _e5107 = (_e5066 * _e5104);
                                                let _e5111 = (1f / length(vec3<f32>(_e5067, _e5068, _e5069)));
                                                let _e5112 = (_e5067 * _e5111);
                                                let _e5113 = (_e5068 * _e5111);
                                                let _e5114 = (_e5069 * _e5111);
                                                let _e5116 = length(vec3<f32>(_e5098, _e5099, _e5100));
                                                if (_e5116 > 0f) {
                                                    if !((abs(_e5116) <= 3.4028235e38f)) {
                                                        _81_u002e_sroa_u002e_7_u002e_3_ = 0f;
                                                        _81_u002e_sroa_u002e_5_u002e_3_ = 0f;
                                                        _81_u002e_sroa_u002e_0_u002e_3_ = 0f;
                                                    } else {
                                                        let _e5130 = (1f / _e5116);
                                                        _81_u002e_sroa_u002e_7_u002e_3_ = (_e5100 * _e5130);
                                                        _81_u002e_sroa_u002e_5_u002e_3_ = (_e5099 * _e5130);
                                                        _81_u002e_sroa_u002e_0_u002e_3_ = (_e5098 * _e5130);
                                                    }
                                                } else {
                                                    _81_u002e_sroa_u002e_7_u002e_3_ = 0f;
                                                    _81_u002e_sroa_u002e_5_u002e_3_ = 0f;
                                                    _81_u002e_sroa_u002e_0_u002e_3_ = 0f;
                                                }
                                                let _e5144 = _81_u002e_sroa_u002e_7_u002e_3_;
                                                let _e5146 = _81_u002e_sroa_u002e_5_u002e_3_;
                                                let _e5148 = _81_u002e_sroa_u002e_0_u002e_3_;
                                                if !((dot(vec3<f32>(cross(vec3<f32>(_e5095, _e5096, _e5097), vec3<f32>(cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).x, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).y, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).z)).x, cross(vec3<f32>(_e5095, _e5096, _e5097), vec3<f32>(cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).x, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).y, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).z)).y, cross(vec3<f32>(_e5095, _e5096, _e5097), vec3<f32>(cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).x, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).y, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).z)).z), vec3<f32>(cross(vec3<f32>(_e5095, _e5096, _e5097), vec3<f32>(cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).x, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).y, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).z)).x, cross(vec3<f32>(_e5095, _e5096, _e5097), vec3<f32>(cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).x, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).y, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).z)).y, cross(vec3<f32>(_e5095, _e5096, _e5097), vec3<f32>(cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).x, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).y, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).z)).z)) <= 0.000000000001f)) {
                                                    side_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5095, _e5096, _e5097), vec3<f32>(cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).x, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).y, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).z)).x;
                                                    side_u002e_sroa_u002e_10_u002e_0_ = cross(vec3<f32>(_e5095, _e5096, _e5097), vec3<f32>(cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).x, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).y, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).z)).y;
                                                    side_u002e_sroa_u002e_18_u002e_0_ = cross(vec3<f32>(_e5095, _e5096, _e5097), vec3<f32>(cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).x, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).y, cross(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5148, _e5146, _e5144)).z)).z;
                                                } else {
                                                    let _e5184 = dot(vec3<f32>(_e5105, _e5106, _e5107), vec3<f32>(_e5095, _e5096, _e5097));
                                                    side_u002e_sroa_u002e_0_u002e_0_ = (_e5105 - (_e5095 * _e5184));
                                                    side_u002e_sroa_u002e_10_u002e_0_ = (_e5106 - (_e5096 * _e5184));
                                                    side_u002e_sroa_u002e_18_u002e_0_ = (_e5107 - (_e5097 * _e5184));
                                                }
                                                let _e5195 = side_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5197 = side_u002e_sroa_u002e_10_u002e_0_;
                                                let _e5199 = side_u002e_sroa_u002e_18_u002e_0_;
                                                if !((dot(vec3<f32>(_e5195, _e5197, _e5199), vec3<f32>(_e5195, _e5197, _e5199)) <= 0.000000000001f)) {
                                                    side_u002e_sroa_u002e_0_u002e_1_ = _e5195;
                                                    side_u002e_sroa_u002e_10_u002e_1_ = _e5197;
                                                    side_u002e_sroa_u002e_18_u002e_1_ = _e5199;
                                                } else {
                                                    let _e5211 = dot(vec3<f32>(_e5112, _e5113, _e5114), vec3<f32>(_e5095, _e5096, _e5097));
                                                    side_u002e_sroa_u002e_0_u002e_1_ = (_e5112 - (_e5095 * _e5211));
                                                    side_u002e_sroa_u002e_10_u002e_1_ = (_e5113 - (_e5096 * _e5211));
                                                    side_u002e_sroa_u002e_18_u002e_1_ = (_e5114 - (_e5097 * _e5211));
                                                }
                                                let _e5222 = side_u002e_sroa_u002e_0_u002e_1_;
                                                let _e5224 = side_u002e_sroa_u002e_10_u002e_1_;
                                                let _e5226 = side_u002e_sroa_u002e_18_u002e_1_;
                                                if !((dot(vec3<f32>(_e5222, _e5224, _e5226), vec3<f32>(_e5222, _e5224, _e5226)) <= 0.000000000001f)) {
                                                    side_u002e_sroa_u002e_0_u002e_2_ = _e5222;
                                                    side_u002e_sroa_u002e_10_u002e_2_ = _e5224;
                                                    side_u002e_sroa_u002e_18_u002e_2_ = _e5226;
                                                } else {
                                                    let _e5244 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e5097) & 2147483648u)));
                                                    let _e5247 = (-1f / (_e5097 + _e5244));
                                                    side_u002e_sroa_u002e_0_u002e_2_ = ((_e5095 * _e5096) * _e5247);
                                                    side_u002e_sroa_u002e_10_u002e_2_ = (_e5244 + ((_e5096 * _e5096) * _e5247));
                                                    side_u002e_sroa_u002e_18_u002e_2_ = -(_e5096);
                                                }
                                                let _e5258 = side_u002e_sroa_u002e_0_u002e_2_;
                                                let _e5260 = side_u002e_sroa_u002e_10_u002e_2_;
                                                let _e5262 = side_u002e_sroa_u002e_18_u002e_2_;
                                                let _e5266 = (_e4851 + 1f);
                                                let _e5268 = (_e5266 * 0f);
                                                let _e5275 = ((_e5074 + (_e5076 * cos(0f))) + (_e5078 * cos(_e5268)));
                                                let _e5281 = ((_e5076 * sin(0f)) + (_e5078 * sin(_e5268)));
                                                let _e5285 = sqrt(((_e5275 * _e5275) + (_e5281 * _e5281)));
                                                let _e5286 = (_e5285 - _e5091);
                                                min_r_u002e_sroa_u002e_0_ = _e5285;
                                                max_r_u002e_sroa_u002e_0_ = _e5285;
                                                nearest_u002e_sroa_u002e_0_ = 0f;
                                                nearest_err_u002e_sroa_u002e_0_ = select(_e5286, -(_e5286), (_e5286 < 0f));
                                                index_u002e_sroa_u002e_0_2 = 1u;
                                                loop {
                                                    let _e5299 = min_r_u002e_sroa_u002e_0_;
                                                    let _e5301 = max_r_u002e_sroa_u002e_0_;
                                                    let _e5303 = nearest_u002e_sroa_u002e_0_;
                                                    let _e5305 = nearest_err_u002e_sroa_u002e_0_;
                                                    let _e5307 = index_u002e_sroa_u002e_0_2;
                                                    let _e5312 = ((f32(_e5307) * 3.1415927f) / 15f);
                                                    let _e5313 = (_e5266 * _e5312);
                                                    let _e5319 = ((_e5074 + (_e5076 * cos(_e5312))) + (_e5078 * cos(_e5313)));
                                                    let _e5324 = ((_e5076 * sin(_e5312)) + (_e5078 * sin(_e5313)));
                                                    let _e5328 = sqrt(((_e5319 * _e5319) + (_e5324 * _e5324)));
                                                    let _e5330 = select(_e5299, _e5328, (_e5328 < _e5299));
                                                    out_u002e_min_r_u002e_sroa_u002e_0_u002e_1_ = _e5330;
                                                    let _e5333 = select(_e5301, _e5328, (_e5328 > _e5301));
                                                    out_u002e_max_r_u002e_sroa_u002e_0_u002e_1_ = _e5333;
                                                    let _e5335 = (_e5328 - _e5091);
                                                    let _e5339 = select(_e5335, -(_e5335), (_e5335 < 0f));
                                                    let _e5340 = (_e5339 < _e5305);
                                                    let _e5342 = select(_e5303, _e5312, _e5340);
                                                    out_u002e_nearest_u002e_sroa_u002e_0_u002e_1_ = _e5342;
                                                    let _e5345 = (_e5307 + 1u);
                                                    if (_e5345 == 16u) {
                                                        break;
                                                    } else {
                                                        min_r_u002e_sroa_u002e_0_ = _e5330;
                                                        max_r_u002e_sroa_u002e_0_ = _e5333;
                                                        nearest_u002e_sroa_u002e_0_ = _e5342;
                                                        nearest_err_u002e_sroa_u002e_0_ = select(_e5305, _e5339, _e5340);
                                                        index_u002e_sroa_u002e_0_2 = _e5345;
                                                        continue;
                                                    }
                                                }
                                                let _e5354 = out_u002e_min_r_u002e_sroa_u002e_0_u002e_1_;
                                                let _e5356 = out_u002e_max_r_u002e_sroa_u002e_0_u002e_1_;
                                                let _e5358 = out_u002e_nearest_u002e_sroa_u002e_0_u002e_1_;
                                                let _e5359 = clamp(_e5091, _e5354, _e5356);
                                                let _e5366 = ((_e5074 + (_e5076 * cos(0f))) + (_e5078 * cos(_e5268)));
                                                let _e5372 = ((_e5076 * sin(0f)) + (_e5078 * sin(_e5268)));
                                                index_u002e_sroa_u002e_0_1 = 1u;
                                                best_hi_u002e_sroa_u002e_0_ = 0f;
                                                best_err_u002e_sroa_u002e_0_ = 3.4028235e38f;
                                                found_u002e_sroa_u002e_0_ = 0u;
                                                lo_u002e_sroa_u002e_0_ = 0f;
                                                lo_sign_u002e_sroa_u002e_0_ = (sqrt(((_e5366 * _e5366) + (_e5372 * _e5372))) - _e5359);
                                                best_lo_u002e_sroa_u002e_0_ = 0f;
                                                loop {
                                                    let _e5392 = index_u002e_sroa_u002e_0_1;
                                                    let _e5394 = best_hi_u002e_sroa_u002e_0_;
                                                    let _e5396 = best_err_u002e_sroa_u002e_0_;
                                                    let _e5398 = found_u002e_sroa_u002e_0_;
                                                    let _e5400 = lo_u002e_sroa_u002e_0_;
                                                    let _e5402 = lo_sign_u002e_sroa_u002e_0_;
                                                    let _e5404 = best_lo_u002e_sroa_u002e_0_;
                                                    let _e5409 = ((f32(_e5392) * 3.1415927f) / 15f);
                                                    let _e5410 = (_e5266 * _e5409);
                                                    let _e5416 = ((_e5074 + (_e5076 * cos(_e5409))) + (_e5078 * cos(_e5410)));
                                                    let _e5421 = ((_e5076 * sin(_e5409)) + (_e5078 * sin(_e5410)));
                                                    let _e5426 = (sqrt(((_e5416 * _e5416) + (_e5421 * _e5421))) - _e5359);
                                                    if !(((_e5402 * _e5426) <= 0f)) {
                                                        best_lo_u002e_sroa_u002e_0_u002e_4_ = _e5404;
                                                        found_u002e_sroa_u002e_0_u002e_1_ = _e5398;
                                                        best_err_u002e_sroa_u002e_0_u002e_1_ = _e5396;
                                                        best_hi_u002e_sroa_u002e_0_u002e_4_ = _e5394;
                                                    } else {
                                                        let _e5438 = select(_e5402, -(_e5402), (_e5402 < 0f));
                                                        let _e5442 = select(_e5426, -(_e5426), (_e5426 < 0f));
                                                        let _e5444 = select(_e5442, _e5438, (_e5438 < _e5442));
                                                        if select((_e5444 < _e5396), true, (_e5398 == 0u)) {
                                                            best_lo_u002e_sroa_u002e_0_u002e_4_ = _e5400;
                                                            found_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                            best_err_u002e_sroa_u002e_0_u002e_1_ = _e5444;
                                                            best_hi_u002e_sroa_u002e_0_u002e_4_ = _e5409;
                                                        } else {
                                                            best_lo_u002e_sroa_u002e_0_u002e_4_ = _e5404;
                                                            found_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                            best_err_u002e_sroa_u002e_0_u002e_1_ = _e5396;
                                                            best_hi_u002e_sroa_u002e_0_u002e_4_ = _e5394;
                                                        }
                                                    }
                                                    let _e5461 = best_lo_u002e_sroa_u002e_0_u002e_4_;
                                                    out_u002e_best_lo_u002e_sroa_u002e_0_u002e_4_ = _e5461;
                                                    let _e5464 = found_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_found_u002e_sroa_u002e_0_u002e_1_ = _e5464;
                                                    let _e5467 = best_err_u002e_sroa_u002e_0_u002e_1_;
                                                    let _e5469 = best_hi_u002e_sroa_u002e_0_u002e_4_;
                                                    out_u002e_best_hi_u002e_sroa_u002e_0_u002e_4_ = _e5469;
                                                    let _e5472 = (_e5392 + 1u);
                                                    if (_e5472 == 16u) {
                                                        break;
                                                    } else {
                                                        index_u002e_sroa_u002e_0_1 = _e5472;
                                                        best_hi_u002e_sroa_u002e_0_ = _e5469;
                                                        best_err_u002e_sroa_u002e_0_ = _e5467;
                                                        found_u002e_sroa_u002e_0_ = _e5464;
                                                        lo_u002e_sroa_u002e_0_ = _e5409;
                                                        lo_sign_u002e_sroa_u002e_0_ = _e5426;
                                                        best_lo_u002e_sroa_u002e_0_ = _e5461;
                                                        continue;
                                                    }
                                                }
                                                let _e5483 = out_u002e_found_u002e_sroa_u002e_0_u002e_1_;
                                                let _e5485 = out_u002e_best_lo_u002e_sroa_u002e_0_u002e_4_;
                                                let _e5487 = out_u002e_best_hi_u002e_sroa_u002e_0_u002e_4_;
                                                let _e5489 = (_e5483 == 0u);
                                                let _e5490 = select(_e5485, _e5358, _e5489);
                                                let _e5492 = (_e5266 * _e5490);
                                                let _e5498 = ((_e5074 + (_e5076 * cos(_e5490))) + (_e5078 * cos(_e5492)));
                                                let _e5503 = ((_e5076 * sin(_e5490)) + (_e5078 * sin(_e5492)));
                                                best_hi_u002e_sroa_u002e_0_1 = select(_e5487, _e5358, _e5489);
                                                best_lo_u002e_sroa_u002e_0_1 = _e5490;
                                                lo_sign1_u002e_sroa_u002e_0_ = (sqrt(((_e5498 * _e5498) + (_e5503 * _e5503))) - _e5359);
                                                step_u002e_sroa_u002e_0_2 = 0u;
                                                loop {
                                                    let _e5515 = best_hi_u002e_sroa_u002e_0_1;
                                                    let _e5517 = best_lo_u002e_sroa_u002e_0_1;
                                                    let _e5519 = lo_sign1_u002e_sroa_u002e_0_;
                                                    let _e5521 = step_u002e_sroa_u002e_0_2;
                                                    let _e5524 = ((_e5515 + _e5517) * 0.5f);
                                                    let _e5525 = (_e5266 * _e5524);
                                                    let _e5531 = ((_e5074 + (_e5076 * cos(_e5524))) + (_e5078 * cos(_e5525)));
                                                    let _e5536 = ((_e5076 * sin(_e5524)) + (_e5078 * sin(_e5525)));
                                                    let _e5541 = (sqrt(((_e5531 * _e5531) + (_e5536 * _e5536))) - _e5359);
                                                    let _e5545 = !(((_e5519 * _e5541) <= 0f));
                                                    let _e5547 = select(_e5517, _e5524, _e5545);
                                                    out_u002e_mid_u002e_best_lo_u002e_sroa_u002e_0_u002e_2_ = _e5547;
                                                    let _e5549 = select(_e5524, _e5515, _e5545);
                                                    out_u002e_best_hi_u002e_sroa_u002e_0_u002e_2_u002e_mid = _e5549;
                                                    let _e5552 = (_e5521 + 1u);
                                                    if (_e5552 == 12u) {
                                                        break;
                                                    } else {
                                                        best_hi_u002e_sroa_u002e_0_1 = _e5549;
                                                        best_lo_u002e_sroa_u002e_0_1 = _e5547;
                                                        lo_sign1_u002e_sroa_u002e_0_ = select(_e5519, _e5541, _e5545);
                                                        step_u002e_sroa_u002e_0_2 = _e5552;
                                                        continue;
                                                    }
                                                }
                                                let _e5560 = out_u002e_mid_u002e_best_lo_u002e_sroa_u002e_0_u002e_2_;
                                                let _e5562 = out_u002e_best_hi_u002e_sroa_u002e_0_u002e_2_u002e_mid;
                                                let _e5564 = (1f / length(vec3<f32>(_e5258, _e5260, _e5262)));
                                                let _e5565 = (_e5258 * _e5564);
                                                let _e5566 = (_e5260 * _e5564);
                                                let _e5567 = (_e5262 * _e5564);
                                                let _e5570 = ((_e5560 + _e5562) * 0.5f);
                                                let _e5571 = (_e5266 * _e5570);
                                                let _e5577 = ((_e5074 + (_e5076 * cos(_e5570))) + (_e5078 * cos(_e5571)));
                                                let _e5582 = ((_e5076 * sin(_e5570)) + (_e5078 * sin(_e5571)));
                                                if (((_e5577 * _e5577) + (_e5582 * _e5582)) > 0.000000000001f) {
                                                    angle_u002e_sroa_u002e_0_u002e_0_ = atan2(_e5582, _e5577);
                                                } else {
                                                    angle_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                }
                                                let _e5593 = angle_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5594 = -(_e5593);
                                                let _e5595 = (_e5570 - _e5593);
                                                let _e5596 = (_e5571 - _e5593);
                                                let _e5597 = cos(_e5594);
                                                let _e5601 = sin(_e5594);
                                                u1_[0u] = bitcast<u32>(((_e5095 * _e5597) + (_e5565 * _e5601)));
                                                u1_[(0u + 1u)] = bitcast<u32>(((_e5096 * _e5597) + (_e5566 * _e5601)));
                                                u1_[(0u + 2u)] = bitcast<u32>(((_e5097 * _e5597) + (_e5567 * _e5601)));
                                                let _e5617 = cos(_e5595);
                                                let _e5621 = sin(_e5595);
                                                u2_[0u] = bitcast<u32>(((_e5095 * _e5617) + (_e5565 * _e5621)));
                                                u2_[(0u + 1u)] = bitcast<u32>(((_e5096 * _e5617) + (_e5566 * _e5621)));
                                                u2_[(0u + 2u)] = bitcast<u32>(((_e5097 * _e5617) + (_e5567 * _e5621)));
                                                let _e5637 = cos(_e5596);
                                                let _e5641 = sin(_e5596);
                                                u3_[0u] = bitcast<u32>(((_e5095 * _e5637) + (_e5565 * _e5641)));
                                                u3_[(0u + 1u)] = bitcast<u32>(((_e5096 * _e5637) + (_e5566 * _e5641)));
                                                u3_[(0u + 2u)] = bitcast<u32>(((_e5097 * _e5637) + (_e5567 * _e5641)));
                                                _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                                let _e5664 = ((_e4826 * 36u) + base_1);
                                                let _e5669 = storage_0_4_[(_e5664 + 12u)];
                                                let _e5675 = storage_0_4_[(_e5664 + 13u)];
                                                let _e5681 = storage_0_4_[(_e5664 + 14u)];
                                                let _e5685 = ((_e4821 * 36u) + base_1);
                                                let _e5690 = storage_0_4_[(_e5685 + 12u)];
                                                let _e5696 = storage_0_4_[(_e5685 + 13u)];
                                                let _e5702 = storage_0_4_[(_e5685 + 14u)];
                                                let _e5704 = (bitcast<f32>(_e5669) - bitcast<f32>(_e5690));
                                                let _e5705 = (bitcast<f32>(_e5675) - bitcast<f32>(_e5696));
                                                let _e5706 = (bitcast<f32>(_e5681) - bitcast<f32>(_e5702));
                                                let _e5710 = (1f / length(vec3<f32>(_e5704, _e5705, _e5706)));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_current[0u] = bitcast<u32>((_e5704 * _e5710));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_current[(0u + 1u)] = bitcast<u32>((_e5705 * _e5710));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_current[(0u + 2u)] = bitcast<u32>((_e5706 * _e5710));
                                                let _e5729 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_current[0u];
                                                let _e5730 = bitcast<f32>(_e5729);
                                                let _e5735 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_current[(0u + 1u)];
                                                let _e5736 = bitcast<f32>(_e5735);
                                                let _e5741 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_current[(0u + 2u)];
                                                let _e5742 = bitcast<f32>(_e5741);
                                                let _e5745 = u1_[0u];
                                                let _e5746 = bitcast<f32>(_e5745);
                                                let _e5751 = u1_[(0u + 1u)];
                                                let _e5752 = bitcast<f32>(_e5751);
                                                let _e5757 = u1_[(0u + 2u)];
                                                let _e5758 = bitcast<f32>(_e5757);
                                                let _e5761 = dot(vec3<f32>(_e5730, _e5736, _e5742), vec3<f32>(_e5746, _e5752, _e5758));
                                                if (_e5761 > 0.99999976f) {
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                } else {
                                                    if (_e5761 < -0.99999976f) {
                                                        let _e5796 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e5742) & 2147483648u)));
                                                        let _e5799 = (-1f / (_e5742 + _e5796));
                                                        let _e5807 = sin(1.5707964f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e5807 * -(_e5736));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e5796 + ((_e5736 * _e5736) * _e5799)) * _e5807);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e5730 * _e5736) * _e5799) * _e5807);
                                                    } else {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e5761 + 1f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5730, _e5736, _e5742), vec3<f32>(_e5746, _e5752, _e5758)).z;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5730, _e5736, _e5742), vec3<f32>(_e5746, _e5752, _e5758)).y;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5730, _e5736, _e5742), vec3<f32>(_e5746, _e5752, _e5758)).x;
                                                    }
                                                }
                                                let _e5822 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5824 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5826 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5828 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_43_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5838 = (1f / sqrt(((_e5822 * _e5822) + ((_e5824 * _e5824) + ((_e5826 * _e5826) + (_e5828 * _e5828))))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta[0u] = bitcast<u32>((_e5828 * _e5838));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta[(0u + 1u)] = bitcast<u32>((_e5826 * _e5838));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta[(0u + 2u)] = bitcast<u32>((_e5824 * _e5838));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta[(0u + 3u)] = bitcast<u32>((_e5822 * _e5838));
                                                let _e5866 = storage_0_2_[((_e4821 * 20u) + skeleton_base_1)];
                                                if (_e5866 < _e4821) {
                                                    let _e5870 = ((_e5866 * 36u) + base_1);
                                                    let _e5875 = storage_0_4_[(_e5870 + 16u)];
                                                    let _e5881 = storage_0_4_[(_e5870 + 17u)];
                                                    let _e5887 = storage_0_4_[(_e5870 + 18u)];
                                                    let _e5893 = storage_0_4_[(_e5870 + 19u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5893);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5887);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5881);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5875);
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                }
                                                let _e5908 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5910 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5912 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5914 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                let _e5916 = (_e5685 + 4u);
                                                let _e5919 = storage_0_4_[_e5916];
                                                let _e5920 = bitcast<f32>(_e5919);
                                                let _e5922 = (_e5685 + 5u);
                                                let _e5925 = storage_0_4_[_e5922];
                                                let _e5926 = bitcast<f32>(_e5925);
                                                let _e5928 = (_e5685 + 6u);
                                                let _e5931 = storage_0_4_[_e5928];
                                                let _e5932 = bitcast<f32>(_e5931);
                                                let _e5934 = (_e5685 + 7u);
                                                let _e5937 = storage_0_4_[_e5934];
                                                let _e5938 = bitcast<f32>(_e5937);
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local[0u] = _e5919;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local[(0u + 1u)] = _e5925;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local[(0u + 2u)] = _e5931;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local[(0u + 3u)] = _e5937;
                                                let _e5959 = ((_e5908 * _e5908) + ((_e5910 * _e5910) + ((_e5912 * _e5912) + (_e5914 * _e5914))));
                                                let _e5961 = (-(_e5914) / _e5959);
                                                let _e5963 = (-(_e5912) / _e5959);
                                                let _e5965 = (-(_e5910) / _e5959);
                                                let _e5966 = (_e5908 / _e5959);
                                                let _e5969 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta[0u];
                                                let _e5970 = bitcast<f32>(_e5969);
                                                let _e5975 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta[(0u + 1u)];
                                                let _e5976 = bitcast<f32>(_e5975);
                                                let _e5981 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta[(0u + 2u)];
                                                let _e5982 = bitcast<f32>(_e5981);
                                                let _e5987 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_delta[(0u + 3u)];
                                                let _e5988 = bitcast<f32>(_e5987);
                                                let _e5995 = (((_e5963 * _e5982) + ((_e5966 * _e5970) + (_e5961 * _e5988))) - (_e5965 * _e5976));
                                                let _e6002 = ((_e5965 * _e5970) + (((_e5966 * _e5976) - (_e5961 * _e5982)) + (_e5963 * _e5988)));
                                                let _e6009 = ((_e5965 * _e5988) + (((_e5961 * _e5976) + (_e5966 * _e5982)) - (_e5963 * _e5970)));
                                                let _e6016 = ((((_e5966 * _e5988) - (_e5961 * _e5970)) - (_e5963 * _e5976)) - (_e5965 * _e5982));
                                                let _e6023 = (((_e5910 * _e6002) + ((_e5914 * _e6016) + (_e5908 * _e5995))) - (_e5912 * _e6009));
                                                let _e6030 = ((_e5914 * _e6009) + ((_e5908 * _e6002) + ((_e5912 * _e6016) - (_e5910 * _e5995))));
                                                let _e6037 = ((_e5908 * _e6009) + (((_e5912 * _e5995) + (_e5910 * _e6016)) - (_e5914 * _e6002)));
                                                let _e6044 = ((((_e5908 * _e6016) - (_e5914 * _e5995)) - (_e5912 * _e6002)) - (_e5910 * _e6009));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[0u] = bitcast<u32>((((_e6030 * _e5932) + ((_e6044 * _e5920) + (_e6023 * _e5938))) - (_e6037 * _e5926)));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 1u)] = bitcast<u32>(((_e6037 * _e5920) + ((_e6030 * _e5938) + ((_e6044 * _e5926) - (_e6023 * _e5932)))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 2u)] = bitcast<u32>(((_e6037 * _e5938) + (((_e6023 * _e5926) + (_e6044 * _e5932)) - (_e6030 * _e5920))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 3u)] = bitcast<u32>(((((_e6044 * _e5938) - (_e6023 * _e5920)) - (_e6030 * _e5926)) - (_e6037 * _e5932)));
                                                if !((_e4845 >= 1f)) {
                                                    let _e6096 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local[0u];
                                                    let _e6097 = bitcast<f32>(_e6096);
                                                    let _e6100 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[0u];
                                                    let _e6101 = bitcast<f32>(_e6100);
                                                    let _e6107 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local[(0u + 1u)];
                                                    let _e6108 = bitcast<f32>(_e6107);
                                                    let _e6113 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 1u)];
                                                    let _e6114 = bitcast<f32>(_e6113);
                                                    let _e6121 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local[(0u + 2u)];
                                                    let _e6122 = bitcast<f32>(_e6121);
                                                    let _e6127 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 2u)];
                                                    let _e6128 = bitcast<f32>(_e6127);
                                                    let _e6135 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_local[(0u + 3u)];
                                                    let _e6136 = bitcast<f32>(_e6135);
                                                    let _e6141 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 3u)];
                                                    let _e6142 = bitcast<f32>(_e6141);
                                                    let _e6144 = ((((_e6097 * _e6101) + (_e6108 * _e6114)) + (_e6122 * _e6128)) + (_e6136 * _e6142));
                                                    if (_e6144 < 0f) {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e6142);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e6128);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e6114);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e6101);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e6144);
                                                    } else {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e6142;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e6128;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e6114;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e6101;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e6144;
                                                    }
                                                    let _e6163 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6165 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6167 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6169 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6171 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                    if (_e6171 > 0.9999999f) {
                                                        let _e6175 = (1f - _e4845);
                                                        let _e6178 = ((_e6175 * _e6097) + (_e4845 * _e6169));
                                                        let _e6181 = ((_e6175 * _e6108) + (_e4845 * _e6167));
                                                        let _e6184 = ((_e6175 * _e6122) + (_e4845 * _e6165));
                                                        let _e6187 = ((_e6175 * _e6136) + (_e4845 * _e6163));
                                                        let _e6197 = (1f / sqrt(((_e6187 * _e6187) + ((_e6184 * _e6184) + ((_e6181 * _e6181) + (_e6178 * _e6178))))));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e6187 * _e6197);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e6184 * _e6197);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e6181 * _e6197);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e6178 * _e6197);
                                                    } else {
                                                        let _e6212 = select(_e6171, -(_e6171), (_e6171 < 0f));
                                                        let _e6214 = (1f - _e6212);
                                                        let _e6242 = (((_e6212 * ((_e6212 * ((_e6212 * ((_e6212 * ((_e6212 * ((_e6212 * (0.00667009f - (_e6212 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e6214, 0f, (_e6214 < 0f))));
                                                        let _e6245 = select(_e6242, (3.1415927f - _e6242), !((_e6171 >= 0f)));
                                                        let _e6249 = sin(((1f - _e4845) * _e6245));
                                                        let _e6251 = sin((_e4845 * _e6245));
                                                        let _e6254 = (1f / sin(_e6245));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e6136 * _e6249) + (_e6163 * _e6251)) * _e6254);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e6122 * _e6249) + (_e6165 * _e6251)) * _e6254);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e6108 * _e6249) + (_e6167 * _e6251)) * _e6254);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e6097 * _e6249) + (_e6169 * _e6251)) * _e6254);
                                                    }
                                                    let _e6276 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6278 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6280 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6282 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_195_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[0u] = bitcast<u32>(_e6282);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 1u)] = bitcast<u32>(_e6280);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 2u)] = bitcast<u32>(_e6278);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 3u)] = bitcast<u32>(_e6276);
                                                } else {
                                                    let _e6303 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[0u];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[0u] = _e6303;
                                                    let _e6310 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 1u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 1u)] = _e6310;
                                                    let _e6319 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 2u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 2u)] = _e6319;
                                                    let _e6328 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_solved[(0u + 3u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 3u)] = _e6328;
                                                }
                                                let _e6335 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[0u];
                                                storage_0_4_[_e5916] = _e6335;
                                                let _e6342 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 1u)];
                                                storage_0_4_[_e5922] = _e6342;
                                                let _e6349 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 2u)];
                                                storage_0_4_[_e5928] = _e6349;
                                                let _e6356 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_50_u002e_value[(0u + 3u)];
                                                storage_0_4_[_e5934] = _e6356;
                                                _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                                let _e6366 = ((_e4831 * 36u) + base_1);
                                                let _e6371 = storage_0_4_[(_e6366 + 12u)];
                                                let _e6377 = storage_0_4_[(_e6366 + 13u)];
                                                let _e6383 = storage_0_4_[(_e6366 + 14u)];
                                                let _e6387 = ((_e4826 * 36u) + base_1);
                                                let _e6392 = storage_0_4_[(_e6387 + 12u)];
                                                let _e6398 = storage_0_4_[(_e6387 + 13u)];
                                                let _e6404 = storage_0_4_[(_e6387 + 14u)];
                                                let _e6406 = (bitcast<f32>(_e6371) - bitcast<f32>(_e6392));
                                                let _e6407 = (bitcast<f32>(_e6377) - bitcast<f32>(_e6398));
                                                let _e6408 = (bitcast<f32>(_e6383) - bitcast<f32>(_e6404));
                                                let _e6412 = (1f / length(vec3<f32>(_e6406, _e6407, _e6408)));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_current[0u] = bitcast<u32>((_e6406 * _e6412));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_current[(0u + 1u)] = bitcast<u32>((_e6407 * _e6412));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_current[(0u + 2u)] = bitcast<u32>((_e6408 * _e6412));
                                                let _e6431 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_current[0u];
                                                let _e6432 = bitcast<f32>(_e6431);
                                                let _e6437 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_current[(0u + 1u)];
                                                let _e6438 = bitcast<f32>(_e6437);
                                                let _e6443 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_current[(0u + 2u)];
                                                let _e6444 = bitcast<f32>(_e6443);
                                                let _e6447 = u2_[0u];
                                                let _e6448 = bitcast<f32>(_e6447);
                                                let _e6453 = u2_[(0u + 1u)];
                                                let _e6454 = bitcast<f32>(_e6453);
                                                let _e6459 = u2_[(0u + 2u)];
                                                let _e6460 = bitcast<f32>(_e6459);
                                                let _e6463 = dot(vec3<f32>(_e6432, _e6438, _e6444), vec3<f32>(_e6448, _e6454, _e6460));
                                                if (_e6463 > 0.99999976f) {
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                } else {
                                                    if (_e6463 < -0.99999976f) {
                                                        let _e6498 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e6444) & 2147483648u)));
                                                        let _e6501 = (-1f / (_e6444 + _e6498));
                                                        let _e6509 = sin(1.5707964f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e6509 * -(_e6438));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e6498 + ((_e6438 * _e6438) * _e6501)) * _e6509);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e6432 * _e6438) * _e6501) * _e6509);
                                                    } else {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e6463 + 1f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e6432, _e6438, _e6444), vec3<f32>(_e6448, _e6454, _e6460)).z;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e6432, _e6438, _e6444), vec3<f32>(_e6448, _e6454, _e6460)).y;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e6432, _e6438, _e6444), vec3<f32>(_e6448, _e6454, _e6460)).x;
                                                    }
                                                }
                                                let _e6524 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6526 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6528 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6530 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_248_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6540 = (1f / sqrt(((_e6524 * _e6524) + ((_e6526 * _e6526) + ((_e6528 * _e6528) + (_e6530 * _e6530))))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta[0u] = bitcast<u32>((_e6530 * _e6540));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta[(0u + 1u)] = bitcast<u32>((_e6528 * _e6540));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta[(0u + 2u)] = bitcast<u32>((_e6526 * _e6540));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta[(0u + 3u)] = bitcast<u32>((_e6524 * _e6540));
                                                let _e6568 = storage_0_2_[((_e4826 * 20u) + skeleton_base_1)];
                                                if (_e6568 < _e4826) {
                                                    let _e6572 = ((_e6568 * 36u) + base_1);
                                                    let _e6577 = storage_0_4_[(_e6572 + 16u)];
                                                    let _e6583 = storage_0_4_[(_e6572 + 17u)];
                                                    let _e6589 = storage_0_4_[(_e6572 + 18u)];
                                                    let _e6595 = storage_0_4_[(_e6572 + 19u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6595);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6589);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6583);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6577);
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                }
                                                let _e6610 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6612 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6614 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6616 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6618 = (_e6387 + 4u);
                                                let _e6621 = storage_0_4_[_e6618];
                                                let _e6622 = bitcast<f32>(_e6621);
                                                let _e6624 = (_e6387 + 5u);
                                                let _e6627 = storage_0_4_[_e6624];
                                                let _e6628 = bitcast<f32>(_e6627);
                                                let _e6630 = (_e6387 + 6u);
                                                let _e6633 = storage_0_4_[_e6630];
                                                let _e6634 = bitcast<f32>(_e6633);
                                                let _e6636 = (_e6387 + 7u);
                                                let _e6639 = storage_0_4_[_e6636];
                                                let _e6640 = bitcast<f32>(_e6639);
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local[0u] = _e6621;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local[(0u + 1u)] = _e6627;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local[(0u + 2u)] = _e6633;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local[(0u + 3u)] = _e6639;
                                                let _e6661 = ((_e6610 * _e6610) + ((_e6612 * _e6612) + ((_e6614 * _e6614) + (_e6616 * _e6616))));
                                                let _e6663 = (-(_e6616) / _e6661);
                                                let _e6665 = (-(_e6614) / _e6661);
                                                let _e6667 = (-(_e6612) / _e6661);
                                                let _e6668 = (_e6610 / _e6661);
                                                let _e6671 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta[0u];
                                                let _e6672 = bitcast<f32>(_e6671);
                                                let _e6677 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta[(0u + 1u)];
                                                let _e6678 = bitcast<f32>(_e6677);
                                                let _e6683 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta[(0u + 2u)];
                                                let _e6684 = bitcast<f32>(_e6683);
                                                let _e6689 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_delta[(0u + 3u)];
                                                let _e6690 = bitcast<f32>(_e6689);
                                                let _e6697 = (((_e6665 * _e6684) + ((_e6668 * _e6672) + (_e6663 * _e6690))) - (_e6667 * _e6678));
                                                let _e6704 = ((_e6667 * _e6672) + (((_e6668 * _e6678) - (_e6663 * _e6684)) + (_e6665 * _e6690)));
                                                let _e6711 = ((_e6667 * _e6690) + (((_e6663 * _e6678) + (_e6668 * _e6684)) - (_e6665 * _e6672)));
                                                let _e6718 = ((((_e6668 * _e6690) - (_e6663 * _e6672)) - (_e6665 * _e6678)) - (_e6667 * _e6684));
                                                let _e6725 = (((_e6612 * _e6704) + ((_e6616 * _e6718) + (_e6610 * _e6697))) - (_e6614 * _e6711));
                                                let _e6732 = ((_e6616 * _e6711) + ((_e6610 * _e6704) + ((_e6614 * _e6718) - (_e6612 * _e6697))));
                                                let _e6739 = ((_e6610 * _e6711) + (((_e6614 * _e6697) + (_e6612 * _e6718)) - (_e6616 * _e6704)));
                                                let _e6746 = ((((_e6610 * _e6718) - (_e6616 * _e6697)) - (_e6614 * _e6704)) - (_e6612 * _e6711));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[0u] = bitcast<u32>((((_e6732 * _e6634) + ((_e6746 * _e6622) + (_e6725 * _e6640))) - (_e6739 * _e6628)));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 1u)] = bitcast<u32>(((_e6739 * _e6622) + ((_e6732 * _e6640) + ((_e6746 * _e6628) - (_e6725 * _e6634)))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 2u)] = bitcast<u32>(((_e6739 * _e6640) + (((_e6725 * _e6628) + (_e6746 * _e6634)) - (_e6732 * _e6622))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 3u)] = bitcast<u32>(((((_e6746 * _e6640) - (_e6725 * _e6622)) - (_e6732 * _e6628)) - (_e6739 * _e6634)));
                                                if !((_e4845 >= 1f)) {
                                                    let _e6798 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local[0u];
                                                    let _e6799 = bitcast<f32>(_e6798);
                                                    let _e6802 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[0u];
                                                    let _e6803 = bitcast<f32>(_e6802);
                                                    let _e6809 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local[(0u + 1u)];
                                                    let _e6810 = bitcast<f32>(_e6809);
                                                    let _e6815 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 1u)];
                                                    let _e6816 = bitcast<f32>(_e6815);
                                                    let _e6823 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local[(0u + 2u)];
                                                    let _e6824 = bitcast<f32>(_e6823);
                                                    let _e6829 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 2u)];
                                                    let _e6830 = bitcast<f32>(_e6829);
                                                    let _e6837 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_local[(0u + 3u)];
                                                    let _e6838 = bitcast<f32>(_e6837);
                                                    let _e6843 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 3u)];
                                                    let _e6844 = bitcast<f32>(_e6843);
                                                    let _e6846 = ((((_e6799 * _e6803) + (_e6810 * _e6816)) + (_e6824 * _e6830)) + (_e6838 * _e6844));
                                                    if (_e6846 < 0f) {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e6844);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e6830);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e6816);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e6803);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e6846);
                                                    } else {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e6844;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e6830;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e6816;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e6803;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e6846;
                                                    }
                                                    let _e6865 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6867 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6869 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6871 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6873 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                    if (_e6873 > 0.9999999f) {
                                                        let _e6877 = (1f - _e4845);
                                                        let _e6880 = ((_e6877 * _e6799) + (_e4845 * _e6871));
                                                        let _e6883 = ((_e6877 * _e6810) + (_e4845 * _e6869));
                                                        let _e6886 = ((_e6877 * _e6824) + (_e4845 * _e6867));
                                                        let _e6889 = ((_e6877 * _e6838) + (_e4845 * _e6865));
                                                        let _e6899 = (1f / sqrt(((_e6889 * _e6889) + ((_e6886 * _e6886) + ((_e6883 * _e6883) + (_e6880 * _e6880))))));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e6889 * _e6899);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e6886 * _e6899);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e6883 * _e6899);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e6880 * _e6899);
                                                    } else {
                                                        let _e6914 = select(_e6873, -(_e6873), (_e6873 < 0f));
                                                        let _e6916 = (1f - _e6914);
                                                        let _e6944 = (((_e6914 * ((_e6914 * ((_e6914 * ((_e6914 * ((_e6914 * ((_e6914 * (0.00667009f - (_e6914 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e6916, 0f, (_e6916 < 0f))));
                                                        let _e6947 = select(_e6944, (3.1415927f - _e6944), !((_e6873 >= 0f)));
                                                        let _e6951 = sin(((1f - _e4845) * _e6947));
                                                        let _e6953 = sin((_e4845 * _e6947));
                                                        let _e6956 = (1f / sin(_e6947));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e6838 * _e6951) + (_e6865 * _e6953)) * _e6956);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e6824 * _e6951) + (_e6867 * _e6953)) * _e6956);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e6810 * _e6951) + (_e6869 * _e6953)) * _e6956);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e6799 * _e6951) + (_e6871 * _e6953)) * _e6956);
                                                    }
                                                    let _e6978 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6980 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6982 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e6984 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_251_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[0u] = bitcast<u32>(_e6984);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 1u)] = bitcast<u32>(_e6982);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 2u)] = bitcast<u32>(_e6980);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 3u)] = bitcast<u32>(_e6978);
                                                } else {
                                                    let _e7005 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[0u];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[0u] = _e7005;
                                                    let _e7012 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 1u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 1u)] = _e7012;
                                                    let _e7021 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 2u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 2u)] = _e7021;
                                                    let _e7030 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_solved[(0u + 3u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 3u)] = _e7030;
                                                }
                                                let _e7037 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[0u];
                                                storage_0_4_[_e6618] = _e7037;
                                                let _e7044 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 1u)];
                                                storage_0_4_[_e6624] = _e7044;
                                                let _e7051 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 2u)];
                                                storage_0_4_[_e6630] = _e7051;
                                                let _e7058 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_1_u002e_value[(0u + 3u)];
                                                storage_0_4_[_e6636] = _e7058;
                                                _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base_1, skeleton_base_1, joint_count_1);
                                                let _e7068 = ((_e4903 * 36u) + base_1);
                                                let _e7073 = storage_0_4_[(_e7068 + 12u)];
                                                let _e7079 = storage_0_4_[(_e7068 + 13u)];
                                                let _e7085 = storage_0_4_[(_e7068 + 14u)];
                                                let _e7089 = ((_e4831 * 36u) + base_1);
                                                let _e7094 = storage_0_4_[(_e7089 + 12u)];
                                                let _e7100 = storage_0_4_[(_e7089 + 13u)];
                                                let _e7106 = storage_0_4_[(_e7089 + 14u)];
                                                let _e7108 = (bitcast<f32>(_e7073) - bitcast<f32>(_e7094));
                                                let _e7109 = (bitcast<f32>(_e7079) - bitcast<f32>(_e7100));
                                                let _e7110 = (bitcast<f32>(_e7085) - bitcast<f32>(_e7106));
                                                let _e7114 = (1f / length(vec3<f32>(_e7108, _e7109, _e7110)));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_current[0u] = bitcast<u32>((_e7108 * _e7114));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_current[(0u + 1u)] = bitcast<u32>((_e7109 * _e7114));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_current[(0u + 2u)] = bitcast<u32>((_e7110 * _e7114));
                                                let _e7133 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_current[0u];
                                                let _e7134 = bitcast<f32>(_e7133);
                                                let _e7139 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_current[(0u + 1u)];
                                                let _e7140 = bitcast<f32>(_e7139);
                                                let _e7145 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_current[(0u + 2u)];
                                                let _e7146 = bitcast<f32>(_e7145);
                                                let _e7149 = u3_[0u];
                                                let _e7150 = bitcast<f32>(_e7149);
                                                let _e7155 = u3_[(0u + 1u)];
                                                let _e7156 = bitcast<f32>(_e7155);
                                                let _e7161 = u3_[(0u + 2u)];
                                                let _e7162 = bitcast<f32>(_e7161);
                                                let _e7165 = dot(vec3<f32>(_e7134, _e7140, _e7146), vec3<f32>(_e7150, _e7156, _e7162));
                                                if (_e7165 > 0.99999976f) {
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                } else {
                                                    if (_e7165 < -0.99999976f) {
                                                        let _e7200 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e7146) & 2147483648u)));
                                                        let _e7203 = (-1f / (_e7146 + _e7200));
                                                        let _e7211 = sin(1.5707964f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e7211 * -(_e7140));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e7200 + ((_e7140 * _e7140) * _e7203)) * _e7211);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e7134 * _e7140) * _e7203) * _e7211);
                                                    } else {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e7165 + 1f);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e7134, _e7140, _e7146), vec3<f32>(_e7150, _e7156, _e7162)).z;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e7134, _e7140, _e7146), vec3<f32>(_e7150, _e7156, _e7162)).y;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e7134, _e7140, _e7146), vec3<f32>(_e7150, _e7156, _e7162)).x;
                                                    }
                                                }
                                                let _e7226 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7228 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7230 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7232 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_271_u002e_43_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7242 = (1f / sqrt(((_e7226 * _e7226) + ((_e7228 * _e7228) + ((_e7230 * _e7230) + (_e7232 * _e7232))))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_delta[0u] = bitcast<u32>((_e7232 * _e7242));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_delta[(0u + 1u)] = bitcast<u32>((_e7230 * _e7242));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_delta[(0u + 2u)] = bitcast<u32>((_e7228 * _e7242));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_delta[(0u + 3u)] = bitcast<u32>((_e7226 * _e7242));
                                                let _e7270 = storage_0_2_[((_e4831 * 20u) + skeleton_base_1)];
                                                if (_e7270 < _e4831) {
                                                    let _e7274 = ((_e7270 * 36u) + base_1);
                                                    let _e7279 = storage_0_4_[(_e7274 + 16u)];
                                                    let _e7285 = storage_0_4_[(_e7274 + 17u)];
                                                    let _e7291 = storage_0_4_[(_e7274 + 18u)];
                                                    let _e7297 = storage_0_4_[(_e7274 + 19u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e7297);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e7291);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e7285);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e7279);
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                }
                                                let _e7312 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7314 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7316 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7318 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7320 = (_e7089 + 4u);
                                                let _e7323 = storage_0_4_[_e7320];
                                                let _e7324 = bitcast<f32>(_e7323);
                                                let _e7326 = (_e7089 + 5u);
                                                let _e7329 = storage_0_4_[_e7326];
                                                let _e7330 = bitcast<f32>(_e7329);
                                                let _e7332 = (_e7089 + 6u);
                                                let _e7335 = storage_0_4_[_e7332];
                                                let _e7336 = bitcast<f32>(_e7335);
                                                let _e7338 = (_e7089 + 7u);
                                                let _e7341 = storage_0_4_[_e7338];
                                                let _e7342 = bitcast<f32>(_e7341);
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_local[0u] = _e7323;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_local[(0u + 1u)] = _e7329;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_local[(0u + 2u)] = _e7335;
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_local[(0u + 3u)] = _e7341;
                                                let _e7363 = ((_e7312 * _e7312) + ((_e7314 * _e7314) + ((_e7316 * _e7316) + (_e7318 * _e7318))));
                                                let _e7365 = (-(_e7318) / _e7363);
                                                let _e7367 = (-(_e7316) / _e7363);
                                                let _e7369 = (-(_e7314) / _e7363);
                                                let _e7370 = (_e7312 / _e7363);
                                                let _e7373 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_delta[0u];
                                                let _e7374 = bitcast<f32>(_e7373);
                                                let _e7379 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_delta[(0u + 1u)];
                                                let _e7380 = bitcast<f32>(_e7379);
                                                let _e7385 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_delta[(0u + 2u)];
                                                let _e7386 = bitcast<f32>(_e7385);
                                                let _e7391 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_delta[(0u + 3u)];
                                                let _e7392 = bitcast<f32>(_e7391);
                                                let _e7399 = (((_e7367 * _e7386) + ((_e7370 * _e7374) + (_e7365 * _e7392))) - (_e7369 * _e7380));
                                                let _e7406 = ((_e7369 * _e7374) + (((_e7370 * _e7380) - (_e7365 * _e7386)) + (_e7367 * _e7392)));
                                                let _e7413 = ((_e7369 * _e7392) + (((_e7365 * _e7380) + (_e7370 * _e7386)) - (_e7367 * _e7374)));
                                                let _e7420 = ((((_e7370 * _e7392) - (_e7365 * _e7374)) - (_e7367 * _e7380)) - (_e7369 * _e7386));
                                                let _e7427 = (((_e7314 * _e7406) + ((_e7318 * _e7420) + (_e7312 * _e7399))) - (_e7316 * _e7413));
                                                let _e7434 = ((_e7318 * _e7413) + ((_e7312 * _e7406) + ((_e7316 * _e7420) - (_e7314 * _e7399))));
                                                let _e7441 = ((_e7312 * _e7413) + (((_e7316 * _e7399) + (_e7314 * _e7420)) - (_e7318 * _e7406)));
                                                let _e7448 = ((((_e7312 * _e7420) - (_e7318 * _e7399)) - (_e7316 * _e7406)) - (_e7314 * _e7413));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_solved[0u] = bitcast<u32>((((_e7434 * _e7336) + ((_e7448 * _e7324) + (_e7427 * _e7342))) - (_e7441 * _e7330)));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_solved[(0u + 1u)] = bitcast<u32>(((_e7441 * _e7324) + ((_e7434 * _e7342) + ((_e7448 * _e7330) - (_e7427 * _e7336)))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_solved[(0u + 2u)] = bitcast<u32>(((_e7441 * _e7342) + (((_e7427 * _e7330) + (_e7448 * _e7336)) - (_e7434 * _e7324))));
                                                _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_solved[(0u + 3u)] = bitcast<u32>(((((_e7448 * _e7342) - (_e7427 * _e7324)) - (_e7434 * _e7330)) - (_e7441 * _e7336)));
                                                if !((_e4845 >= 1f)) {
                                                    let _e7500 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_local[0u];
                                                    let _e7501 = bitcast<f32>(_e7500);
                                                    let _e7504 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_solved[0u];
                                                    let _e7505 = bitcast<f32>(_e7504);
                                                    let _e7511 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_local[(0u + 1u)];
                                                    let _e7512 = bitcast<f32>(_e7511);
                                                    let _e7517 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_solved[(0u + 1u)];
                                                    let _e7518 = bitcast<f32>(_e7517);
                                                    let _e7525 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_local[(0u + 2u)];
                                                    let _e7526 = bitcast<f32>(_e7525);
                                                    let _e7531 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_solved[(0u + 2u)];
                                                    let _e7532 = bitcast<f32>(_e7531);
                                                    let _e7539 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_local[(0u + 3u)];
                                                    let _e7540 = bitcast<f32>(_e7539);
                                                    let _e7545 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_solved[(0u + 3u)];
                                                    let _e7546 = bitcast<f32>(_e7545);
                                                    let _e7548 = ((((_e7501 * _e7505) + (_e7512 * _e7518)) + (_e7526 * _e7532)) + (_e7540 * _e7546));
                                                    if (_e7548 < 0f) {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e7546);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e7532);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e7518);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e7505);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e7548);
                                                    } else {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e7546;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e7532;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e7518;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e7505;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e7548;
                                                    }
                                                    let _e7567 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7569 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7571 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7573 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7575 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                    if (_e7575 > 0.9999999f) {
                                                        let _e7579 = (1f - _e4845);
                                                        let _e7582 = ((_e7579 * _e7501) + (_e4845 * _e7573));
                                                        let _e7585 = ((_e7579 * _e7512) + (_e4845 * _e7571));
                                                        let _e7588 = ((_e7579 * _e7526) + (_e4845 * _e7569));
                                                        let _e7591 = ((_e7579 * _e7540) + (_e4845 * _e7567));
                                                        let _e7601 = (1f / sqrt(((_e7591 * _e7591) + ((_e7588 * _e7588) + ((_e7585 * _e7585) + (_e7582 * _e7582))))));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e7591 * _e7601);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e7588 * _e7601);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e7585 * _e7601);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e7582 * _e7601);
                                                    } else {
                                                        let _e7616 = select(_e7575, -(_e7575), (_e7575 < 0f));
                                                        let _e7618 = (1f - _e7616);
                                                        let _e7646 = (((_e7616 * ((_e7616 * ((_e7616 * ((_e7616 * ((_e7616 * ((_e7616 * (0.00667009f - (_e7616 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e7618, 0f, (_e7618 < 0f))));
                                                        let _e7649 = select(_e7646, (3.1415927f - _e7646), !((_e7575 >= 0f)));
                                                        let _e7653 = sin(((1f - _e4845) * _e7649));
                                                        let _e7655 = sin((_e4845 * _e7649));
                                                        let _e7658 = (1f / sin(_e7649));
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e7540 * _e7653) + (_e7567 * _e7655)) * _e7658);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e7526 * _e7653) + (_e7569 * _e7655)) * _e7658);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e7512 * _e7653) + (_e7571 * _e7655)) * _e7658);
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e7501 * _e7653) + (_e7573 * _e7655)) * _e7658);
                                                    }
                                                    let _e7680 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7682 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7684 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7686 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat10quat_slerp_u0023_274_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_value[0u] = bitcast<u32>(_e7686);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_value[(0u + 1u)] = bitcast<u32>(_e7684);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_value[(0u + 2u)] = bitcast<u32>(_e7682);
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_value[(0u + 3u)] = bitcast<u32>(_e7680);
                                                } else {
                                                    let _e7707 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_solved[0u];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_value[0u] = _e7707;
                                                    let _e7714 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_solved[(0u + 1u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_value[(0u + 1u)] = _e7714;
                                                    let _e7723 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_solved[(0u + 2u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_value[(0u + 2u)] = _e7723;
                                                    let _e7732 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_solved[(0u + 3u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_value[(0u + 3u)] = _e7732;
                                                }
                                                let _e7739 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_value[0u];
                                                storage_0_4_[_e7320] = _e7739;
                                                let _e7746 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_value[(0u + 1u)];
                                                storage_0_4_[_e7326] = _e7746;
                                                let _e7753 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_value[(0u + 2u)];
                                                storage_0_4_[_e7332] = _e7753;
                                                let _e7760 = _RNvNtCs_12ornis_gpu_ik6solver8aim_bone_u0023_254_u002e_1_u002e_value[(0u + 3u)];
                                                storage_0_4_[_e7338] = _e7760;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            default: {
                if (_e232 > 3u) {
                    let _e7767 = storage_0_3_[_e229];
                    let _e7772 = storage_0_3_[(_e229 + 1u)];
                    if (_e7772 < joint_count_1) {
                        let _e7778 = storage_0_3_[(_e229 + 8u)];
                        let _e7779 = bitcast<f32>(_e7778);
                        let _e7784 = storage_0_3_[(_e229 + 9u)];
                        let _e7785 = bitcast<f32>(_e7784);
                        let _e7790 = storage_0_3_[(_e229 + 10u)];
                        let _e7791 = bitcast<f32>(_e7790);
                        let _e7796 = storage_0_3_[(_e229 + 4u)];
                        let _e7797 = bitcast<f32>(_e7796);
                        let _e7802 = storage_0_3_[(_e229 + 5u)];
                        let _e7803 = bitcast<f32>(_e7802);
                        let _e7810 = length(vec3<f32>(_e7779, _e7785, _e7791));
                        let _e7812 = (_e7810 > 0f);
                        switch _e7767 {
                            case 4u: {
                                if _e7812 {
                                    if !((abs(_e7810) <= 3.4028235e38f)) {
                                        axis1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                        axis1_u002e_sroa_u002e_8_u002e_0_ = 0f;
                                        axis1_u002e_sroa_u002e_10_u002e_0_ = 0f;
                                    } else {
                                        let _e7824 = (1f / _e7810);
                                        axis1_u002e_sroa_u002e_0_u002e_0_ = (_e7824 * _e7779);
                                        axis1_u002e_sroa_u002e_8_u002e_0_ = (_e7824 * _e7785);
                                        axis1_u002e_sroa_u002e_10_u002e_0_ = (_e7824 * _e7791);
                                    }
                                } else {
                                    axis1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                    axis1_u002e_sroa_u002e_8_u002e_0_ = 0f;
                                    axis1_u002e_sroa_u002e_10_u002e_0_ = 0f;
                                }
                                let _e7838 = axis1_u002e_sroa_u002e_0_u002e_0_;
                                let _e7840 = axis1_u002e_sroa_u002e_8_u002e_0_;
                                let _e7842 = axis1_u002e_sroa_u002e_10_u002e_0_;
                                if (((_e7838 == 0f) & (_e7840 == 0f)) & (_e7842 == 0f)) {
                                } else {
                                    if !((abs(_e7797) <= 3.4028235e38f)) {
                                    } else {
                                        if ((_e7797 > _e7803) | !((abs(_e7803) <= 3.4028235e38f))) {
                                        } else {
                                            let _e7863 = ((_e7772 * 36u) + base_1);
                                            let _e7865 = (_e7863 + 4u);
                                            let _e7868 = storage_0_4_[_e7865];
                                            let _e7871 = (_e7863 + 5u);
                                            let _e7874 = storage_0_4_[_e7871];
                                            let _e7877 = (_e7863 + 6u);
                                            let _e7880 = storage_0_4_[_e7877];
                                            let _e7883 = (_e7863 + 7u);
                                            let _e7886 = storage_0_4_[_e7883];
                                            let _e7896 = (clamp((atan2(dot(vec3<f32>(bitcast<f32>(_e7868), bitcast<f32>(_e7874), bitcast<f32>(_e7880)), vec3<f32>(_e7838, _e7840, _e7842)), bitcast<f32>(_e7886)) * 2f), _e7797, _e7803) * 0.5f);
                                            let _e7897 = sin(_e7896);
                                            storage_0_4_[_e7865] = bitcast<u32>((_e7838 * _e7897));
                                            storage_0_4_[_e7871] = bitcast<u32>((_e7840 * _e7897));
                                            storage_0_4_[_e7877] = bitcast<u32>((_e7842 * _e7897));
                                            storage_0_4_[_e7883] = bitcast<u32>(cos(_e7896));
                                        }
                                    }
                                }
                            }
                            case 5u: {
                                if _e7812 {
                                    if !((abs(_e7810) <= 3.4028235e38f)) {
                                        axis1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        axis1_u002e_sroa_u002e_10_u002e_0_1 = 0f;
                                        axis1_u002e_sroa_u002e_12_u002e_0_ = 0f;
                                    } else {
                                        let _e7925 = (1f / _e7810);
                                        axis1_u002e_sroa_u002e_0_u002e_0_1 = (_e7925 * _e7779);
                                        axis1_u002e_sroa_u002e_10_u002e_0_1 = (_e7925 * _e7785);
                                        axis1_u002e_sroa_u002e_12_u002e_0_ = (_e7925 * _e7791);
                                    }
                                } else {
                                    axis1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    axis1_u002e_sroa_u002e_10_u002e_0_1 = 0f;
                                    axis1_u002e_sroa_u002e_12_u002e_0_ = 0f;
                                }
                                let _e7939 = axis1_u002e_sroa_u002e_0_u002e_0_1;
                                let _e7941 = axis1_u002e_sroa_u002e_10_u002e_0_1;
                                let _e7943 = axis1_u002e_sroa_u002e_12_u002e_0_;
                                if (((_e7939 == 0f) & (_e7941 == 0f)) & (_e7943 == 0f)) {
                                } else {
                                    if ((_e7797 > 3.1415927f) | ((_e7797 < 0f) | !((abs(_e7797) <= 3.4028235e38f)))) {
                                    } else {
                                        let _e7964 = ((_e7772 * 36u) + base_1);
                                        let _e7966 = (_e7964 + 4u);
                                        let _e7969 = storage_0_4_[_e7966];
                                        let _e7970 = bitcast<f32>(_e7969);
                                        let _e7972 = (_e7964 + 5u);
                                        let _e7975 = storage_0_4_[_e7972];
                                        let _e7976 = bitcast<f32>(_e7975);
                                        let _e7978 = (_e7964 + 6u);
                                        let _e7981 = storage_0_4_[_e7978];
                                        let _e7982 = bitcast<f32>(_e7981);
                                        let _e7984 = (_e7964 + 7u);
                                        let _e7987 = storage_0_4_[_e7984];
                                        let _e7988 = bitcast<f32>(_e7987);
                                        unnamed_6[0u] = _e7969;
                                        unnamed_6[(0u + 1u)] = _e7975;
                                        unnamed_6[(0u + 2u)] = _e7981;
                                        unnamed_6[(0u + 3u)] = _e7987;
                                        unnamed_5[0u] = bitcast<u32>(_e7939);
                                        unnamed_5[(0u + 1u)] = bitcast<u32>(_e7941);
                                        unnamed_5[(0u + 2u)] = bitcast<u32>(_e7943);
                                        let _e8010 = unnamed_6[(0u + 3u)];
                                        let _e8011 = bitcast<f32>(_e8010);
                                        let _e8014 = unnamed_6[0u];
                                        let _e8015 = bitcast<f32>(_e8014);
                                        let _e8020 = unnamed_6[(0u + 1u)];
                                        let _e8021 = bitcast<f32>(_e8020);
                                        let _e8026 = unnamed_6[(0u + 2u)];
                                        let _e8027 = bitcast<f32>(_e8026);
                                        let _e8032 = ((_e8011 * _e8011) - dot(vec3<f32>(_e8015, _e8021, _e8027), vec3<f32>(_e8015, _e8021, _e8027)));
                                        let _e8035 = unnamed_5[0u];
                                        let _e8036 = bitcast<f32>(_e8035);
                                        let _e8041 = unnamed_5[(0u + 1u)];
                                        let _e8042 = bitcast<f32>(_e8041);
                                        let _e8047 = unnamed_5[(0u + 2u)];
                                        let _e8048 = bitcast<f32>(_e8047);
                                        let _e8056 = (dot(vec3<f32>(_e8036, _e8042, _e8048), vec3<f32>(_e8015, _e8021, _e8027)) * 2f);
                                        let _e8076 = (_e8011 * 2f);
                                        _14_[0u] = bitcast<u32>(((_e8076 * cross(vec3<f32>(_e8015, _e8021, _e8027), vec3<f32>(_e8036, _e8042, _e8048)).x) + ((_e8032 * _e8036) + (_e8015 * _e8056))));
                                        _14_[(0u + 1u)] = bitcast<u32>((((_e8032 * _e8042) + (_e8021 * _e8056)) + (_e8076 * cross(vec3<f32>(_e8015, _e8021, _e8027), vec3<f32>(_e8036, _e8042, _e8048)).y)));
                                        _14_[(0u + 2u)] = bitcast<u32>((((_e8032 * _e8048) + (_e8027 * _e8056)) + (_e8076 * cross(vec3<f32>(_e8015, _e8021, _e8027), vec3<f32>(_e8036, _e8042, _e8048)).z)));
                                        let _e8098 = _14_[0u];
                                        let _e8099 = bitcast<f32>(_e8098);
                                        let _e8102 = _14_[(0u + 1u)];
                                        let _e8103 = bitcast<f32>(_e8102);
                                        let _e8106 = _14_[(0u + 2u)];
                                        let _e8107 = bitcast<f32>(_e8106);
                                        let _e8109 = length(vec3<f32>(_e8099, _e8103, _e8107));
                                        if (_e8109 > 0f) {
                                            if !((abs(_e8109) <= 3.4028235e38f)) {
                                                current_u002e_sroa_u002e_9_u002e_0_ = 0f;
                                                current_u002e_sroa_u002e_11_u002e_0_ = 0f;
                                                current_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                            } else {
                                                let _e8123 = (1f / _e8109);
                                                current_u002e_sroa_u002e_9_u002e_0_ = (_e8103 * _e8123);
                                                current_u002e_sroa_u002e_11_u002e_0_ = (_e8107 * _e8123);
                                                current_u002e_sroa_u002e_0_u002e_0_ = (_e8099 * _e8123);
                                            }
                                        } else {
                                            current_u002e_sroa_u002e_9_u002e_0_ = 0f;
                                            current_u002e_sroa_u002e_11_u002e_0_ = 0f;
                                            current_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                        }
                                        let _e8137 = current_u002e_sroa_u002e_9_u002e_0_;
                                        let _e8139 = current_u002e_sroa_u002e_11_u002e_0_;
                                        let _e8141 = current_u002e_sroa_u002e_0_u002e_0_;
                                        if ((_e8139 == 0f) & ((_e8137 == 0f) & (_e8141 == 0f))) {
                                        } else {
                                            let _e8155 = clamp(dot(vec3<f32>(_e8141, _e8137, _e8139), vec3<f32>(_e7939, _e7941, _e7943)), -1f, 1f);
                                            let _e8156 = sin(_e7797);
                                            let _e8157 = cos(_e7797);
                                            if !((_e8155 >= _e8157)) {
                                                let _e8163 = (_e8141 - (_e7939 * _e8155));
                                                let _e8164 = (_e8137 - (_e7941 * _e8155));
                                                let _e8165 = (_e8139 - (_e7943 * _e8155));
                                                let _e8167 = length(vec3<f32>(_e8163, _e8164, _e8165));
                                                if (_e8167 > 0f) {
                                                    if !((abs(_e8167) <= 3.4028235e38f)) {
                                                        perpendicular_u002e_sroa_u002e_9_u002e_0_ = 0f;
                                                        perpendicular_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                                        perpendicular_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    } else {
                                                        let _e8181 = (1f / _e8167);
                                                        perpendicular_u002e_sroa_u002e_9_u002e_0_ = (_e8165 * _e8181);
                                                        perpendicular_u002e_sroa_u002e_7_u002e_0_ = (_e8164 * _e8181);
                                                        perpendicular_u002e_sroa_u002e_0_u002e_0_ = (_e8163 * _e8181);
                                                    }
                                                } else {
                                                    perpendicular_u002e_sroa_u002e_9_u002e_0_ = 0f;
                                                    perpendicular_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                                    perpendicular_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                }
                                                let _e8195 = perpendicular_u002e_sroa_u002e_9_u002e_0_;
                                                let _e8197 = perpendicular_u002e_sroa_u002e_7_u002e_0_;
                                                let _e8199 = perpendicular_u002e_sroa_u002e_0_u002e_0_;
                                                if ((_e8195 == 0f) & ((_e8197 == 0f) & (_e8199 == 0f))) {
                                                } else {
                                                    boundary[0u] = bitcast<u32>(((_e7939 * _e8157) + (_e8156 * _e8199)));
                                                    boundary[(0u + 1u)] = bitcast<u32>(((_e7941 * _e8157) + (_e8156 * _e8197)));
                                                    boundary[(0u + 2u)] = bitcast<u32>(((_e7943 * _e8157) + (_e8156 * _e8195)));
                                                    unnamed_4[0u] = bitcast<u32>(_e8141);
                                                    unnamed_4[(0u + 1u)] = bitcast<u32>(_e8137);
                                                    unnamed_4[(0u + 2u)] = bitcast<u32>(_e8139);
                                                    let _e8237 = unnamed_4[0u];
                                                    let _e8238 = bitcast<f32>(_e8237);
                                                    let _e8243 = unnamed_4[(0u + 1u)];
                                                    let _e8244 = bitcast<f32>(_e8243);
                                                    let _e8249 = unnamed_4[(0u + 2u)];
                                                    let _e8250 = bitcast<f32>(_e8249);
                                                    let _e8253 = boundary[0u];
                                                    let _e8254 = bitcast<f32>(_e8253);
                                                    let _e8259 = boundary[(0u + 1u)];
                                                    let _e8260 = bitcast<f32>(_e8259);
                                                    let _e8265 = boundary[(0u + 2u)];
                                                    let _e8266 = bitcast<f32>(_e8265);
                                                    let _e8269 = dot(vec3<f32>(_e8238, _e8244, _e8250), vec3<f32>(_e8254, _e8260, _e8266));
                                                    if (_e8269 > 0.99999976f) {
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    } else {
                                                        if (_e8269 < -0.99999976f) {
                                                            let _e8304 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e8250) & 2147483648u)));
                                                            let _e8307 = (-1f / (_e8250 + _e8304));
                                                            let _e8315 = sin(1.5707964f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e8315 * -(_e8244));
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e8304 + ((_e8244 * _e8244) * _e8307)) * _e8315);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e8238 * _e8244) * _e8307) * _e8315);
                                                        } else {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e8269 + 1f);
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e8238, _e8244, _e8250), vec3<f32>(_e8254, _e8260, _e8266)).z;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e8238, _e8244, _e8250), vec3<f32>(_e8254, _e8260, _e8266)).y;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e8238, _e8244, _e8250), vec3<f32>(_e8254, _e8260, _e8266)).x;
                                                        }
                                                    }
                                                    let _e8330 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e8332 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e8334 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e8336 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e8346 = (1f / sqrt(((_e8330 * _e8330) + ((_e8332 * _e8332) + ((_e8334 * _e8334) + (_e8336 * _e8336))))));
                                                    _32_1[0u] = bitcast<u32>((_e8336 * _e8346));
                                                    _32_1[(0u + 1u)] = bitcast<u32>((_e8334 * _e8346));
                                                    _32_1[(0u + 2u)] = bitcast<u32>((_e8332 * _e8346));
                                                    _32_1[(0u + 3u)] = bitcast<u32>((_e8330 * _e8346));
                                                    let _e8371 = _32_1[0u];
                                                    let _e8372 = bitcast<f32>(_e8371);
                                                    let _e8375 = _32_1[(0u + 1u)];
                                                    let _e8376 = bitcast<f32>(_e8375);
                                                    let _e8379 = _32_1[(0u + 2u)];
                                                    let _e8380 = bitcast<f32>(_e8379);
                                                    let _e8383 = _32_1[(0u + 3u)];
                                                    let _e8384 = bitcast<f32>(_e8383);
                                                    storage_0_4_[_e7966] = bitcast<u32>((((_e8376 * _e7982) + ((_e8372 * _e7988) + (_e8384 * _e7970))) - (_e8380 * _e7976)));
                                                    storage_0_4_[_e7972] = bitcast<u32>(((_e8380 * _e7970) + ((_e8376 * _e7988) + ((_e8384 * _e7976) - (_e8372 * _e7982)))));
                                                    storage_0_4_[_e7978] = bitcast<u32>(((_e8380 * _e7988) + (((_e8372 * _e7976) + (_e8384 * _e7982)) - (_e8376 * _e7970))));
                                                    storage_0_4_[_e7984] = bitcast<u32>(((((_e8384 * _e7988) - (_e8372 * _e7970)) - (_e8376 * _e7976)) - (_e8380 * _e7982)));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            default: {
                                if _e7812 {
                                    if !((abs(_e7810) <= 3.4028235e38f)) {
                                        axis_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                        axis_u002e_sroa_u002e_9_u002e_0_ = 0f;
                                        axis_u002e_sroa_u002e_12_u002e_0_ = 0f;
                                    } else {
                                        let _e8436 = (1f / _e7810);
                                        axis_u002e_sroa_u002e_0_u002e_0_ = (_e8436 * _e7779);
                                        axis_u002e_sroa_u002e_9_u002e_0_ = (_e8436 * _e7785);
                                        axis_u002e_sroa_u002e_12_u002e_0_ = (_e8436 * _e7791);
                                    }
                                } else {
                                    axis_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                    axis_u002e_sroa_u002e_9_u002e_0_ = 0f;
                                    axis_u002e_sroa_u002e_12_u002e_0_ = 0f;
                                }
                                let _e8450 = axis_u002e_sroa_u002e_0_u002e_0_;
                                let _e8452 = axis_u002e_sroa_u002e_9_u002e_0_;
                                let _e8454 = axis_u002e_sroa_u002e_12_u002e_0_;
                                if (((_e8450 == 0f) & (_e8452 == 0f)) & (_e8454 == 0f)) {
                                } else {
                                    if !((abs(_e7797) <= 3.4028235e38f)) {
                                    } else {
                                        if ((_e7803 < 0f) | ((_e7797 < 0f) | !((abs(_e7803) <= 3.4028235e38f)))) {
                                        } else {
                                            let _e8479 = ((_e7772 * 36u) + base_1);
                                            let _e8481 = (_e8479 + 4u);
                                            let _e8484 = storage_0_4_[_e8481];
                                            let _e8485 = bitcast<f32>(_e8484);
                                            let _e8487 = (_e8479 + 5u);
                                            let _e8490 = storage_0_4_[_e8487];
                                            let _e8491 = bitcast<f32>(_e8490);
                                            let _e8493 = (_e8479 + 6u);
                                            let _e8496 = storage_0_4_[_e8493];
                                            let _e8497 = bitcast<f32>(_e8496);
                                            let _e8499 = (_e8479 + 7u);
                                            let _e8502 = storage_0_4_[_e8499];
                                            let _e8503 = bitcast<f32>(_e8502);
                                            let _e8506 = dot(vec3<f32>(_e8485, _e8491, _e8497), vec3<f32>(_e8450, _e8452, _e8454));
                                            let _e8507 = (_e8450 * _e8506);
                                            let _e8508 = (_e8452 * _e8506);
                                            let _e8509 = (_e8454 * _e8506);
                                            let _e8516 = ((_e8503 * _e8503) + ((_e8509 * _e8509) + ((_e8507 * _e8507) + (_e8508 * _e8508))));
                                            if (_e8516 > 0.000000000001f) {
                                                let _e8521 = (1f / sqrt(_e8516));
                                                tw_u002e_sroa_u002e_0_u002e_0_ = (_e8521 * _e8503);
                                                tz_u002e_sroa_u002e_0_u002e_0_ = (_e8509 * _e8521);
                                                ty_u002e_sroa_u002e_0_u002e_0_ = (_e8508 * _e8521);
                                                tx_u002e_sroa_u002e_0_u002e_0_ = (_e8507 * _e8521);
                                            } else {
                                                tw_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                tz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                ty_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                tx_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                            }
                                            let _e8539 = tw_u002e_sroa_u002e_0_u002e_0_;
                                            let _e8541 = tz_u002e_sroa_u002e_0_u002e_0_;
                                            let _e8543 = ty_u002e_sroa_u002e_0_u002e_0_;
                                            let _e8545 = tx_u002e_sroa_u002e_0_u002e_0_;
                                            let _e8553 = ((_e8543 * _e8497) + (((_e8539 * _e8485) - (_e8545 * _e8503)) - (_e8541 * _e8491)));
                                            let _e8560 = (((_e8539 * _e8491) + ((_e8541 * _e8485) - (_e8543 * _e8503))) - (_e8545 * _e8497));
                                            let _e8567 = ((_e8539 * _e8497) + (((_e8503 * -(_e8541)) - (_e8543 * _e8485)) + (_e8545 * _e8491)));
                                            let _e8574 = ((_e8541 * _e8497) + ((_e8543 * _e8491) + ((_e8539 * _e8503) + (_e8545 * _e8485))));
                                            if ((atan2(length(vec3<f32>(_e8553, _e8560, _e8567)), select(_e8574, -(_e8574), (_e8574 < 0f))) * 2f) > _e7797) {
                                                let _e8586 = length(vec3<f32>(_e8553, _e8560, _e8567));
                                                if (_e8586 > 0f) {
                                                    if !((abs(_e8586) <= 3.4028235e38f)) {
                                                        direction_u002e_sroa_u002e_10_u002e_0_ = 0f;
                                                        direction_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                                        direction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    } else {
                                                        let _e8600 = (1f / _e8586);
                                                        direction_u002e_sroa_u002e_10_u002e_0_ = (_e8567 * _e8600);
                                                        direction_u002e_sroa_u002e_7_u002e_0_ = (_e8560 * _e8600);
                                                        direction_u002e_sroa_u002e_0_u002e_0_ = (_e8553 * _e8600);
                                                    }
                                                } else {
                                                    direction_u002e_sroa_u002e_10_u002e_0_ = 0f;
                                                    direction_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                                    direction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                }
                                                let _e8614 = direction_u002e_sroa_u002e_10_u002e_0_;
                                                let _e8616 = direction_u002e_sroa_u002e_7_u002e_0_;
                                                let _e8618 = direction_u002e_sroa_u002e_0_u002e_0_;
                                                if ((_e8614 == 0f) & ((_e8616 == 0f) & (_e8618 == 0f))) {
                                                } else {
                                                    let _e8628 = (_e7797 * 0.5f);
                                                    let _e8629 = sin(_e8628);
                                                    sw_u002e_sroa_u002e_0_u002e_0_ = cos(_e8628);
                                                    sz_u002e_sroa_u002e_0_u002e_0_ = (_e8614 * _e8629);
                                                    sy_u002e_sroa_u002e_0_u002e_0_ = (_e8616 * _e8629);
                                                    sx_u002e_sroa_u002e_0_u002e_0_ = (_e8618 * _e8629);
                                                    let _e8639 = sw_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e8641 = sz_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e8643 = sy_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e8645 = sx_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e8652 = (clamp((atan2(_e8506, _e8503) * 2f), -(_e7803), _e7803) * 0.5f);
                                                    let _e8653 = sin(_e8652);
                                                    let _e8654 = cos(_e8652);
                                                    let _e8655 = (_e8450 * _e8653);
                                                    let _e8656 = (_e8452 * _e8653);
                                                    let _e8657 = (_e8454 * _e8653);
                                                    storage_0_4_[_e8481] = bitcast<u32>((((_e8643 * _e8657) + ((_e8639 * _e8655) + (_e8645 * _e8654))) - (_e8641 * _e8656)));
                                                    storage_0_4_[_e8487] = bitcast<u32>(((_e8641 * _e8655) + ((_e8643 * _e8654) + ((_e8639 * _e8656) - (_e8645 * _e8657)))));
                                                    storage_0_4_[_e8493] = bitcast<u32>(((_e8641 * _e8654) + (((_e8645 * _e8656) + (_e8639 * _e8657)) - (_e8643 * _e8655))));
                                                    storage_0_4_[_e8499] = bitcast<u32>(((((_e8639 * _e8654) - (_e8645 * _e8655)) - (_e8643 * _e8656)) - (_e8641 * _e8657)));
                                                }
                                            } else {
                                                sw_u002e_sroa_u002e_0_u002e_0_ = _e8574;
                                                sz_u002e_sroa_u002e_0_u002e_0_ = _e8567;
                                                sy_u002e_sroa_u002e_0_u002e_0_ = _e8560;
                                                sx_u002e_sroa_u002e_0_u002e_0_ = _e8553;
                                                let _e8703 = sw_u002e_sroa_u002e_0_u002e_0_;
                                                let _e8705 = sz_u002e_sroa_u002e_0_u002e_0_;
                                                let _e8707 = sy_u002e_sroa_u002e_0_u002e_0_;
                                                let _e8709 = sx_u002e_sroa_u002e_0_u002e_0_;
                                                let _e8716 = (clamp((atan2(_e8506, _e8503) * 2f), -(_e7803), _e7803) * 0.5f);
                                                let _e8717 = sin(_e8716);
                                                let _e8718 = cos(_e8716);
                                                let _e8719 = (_e8450 * _e8717);
                                                let _e8720 = (_e8452 * _e8717);
                                                let _e8721 = (_e8454 * _e8717);
                                                storage_0_4_[_e8481] = bitcast<u32>((((_e8707 * _e8721) + ((_e8703 * _e8719) + (_e8709 * _e8718))) - (_e8705 * _e8720)));
                                                storage_0_4_[_e8487] = bitcast<u32>(((_e8705 * _e8719) + ((_e8707 * _e8718) + ((_e8703 * _e8720) - (_e8709 * _e8721)))));
                                                storage_0_4_[_e8493] = bitcast<u32>(((_e8705 * _e8718) + (((_e8709 * _e8720) + (_e8703 * _e8721)) - (_e8707 * _e8719))));
                                                storage_0_4_[_e8499] = bitcast<u32>(((((_e8703 * _e8718) - (_e8709 * _e8719)) - (_e8707 * _e8720)) - (_e8705 * _e8721)));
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
        let _e8763 = (_e226 + 1u);
        if (_e8763 == effector_count) {
            break;
        } else {
            index_u002e_sroa_u002e_0_ = _e8763;
            continue;
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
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
    var index_u002e_sroa_u002e_0_u002e_089_: u32;
    var inverse_bind: array<u32, 16>;
    var joint_u002e_sroa_u002e_0_: u32;
    var joint_u002e_sroa_u002e_0_1: u32;
    var joint_u002e_sroa_u002e_0_u002e_010_: u32;
    var local: array<u32, 16>;
    var model: array<u32, 16>;
    var model1_: array<u32, 16>;
    var out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_total_u002e_sroa_u002e_0_u002e_2_: f32;
    var out_u002e_total_u002e_sroa_u002e_4_u002e_2_: f32;
    var out_u002e_total_u002e_sroa_u002e_6_u002e_2_: f32;
    var out_u002e_weight_sum_u002e_sroa_u002e_0_u002e_2_: f32;
    var shift: array<u32, 3>;
    var skin: array<u32, 16>;
    var slot_index_u002e_sroa_u002e_0_: u32;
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
    var unnamed: array<u32, 16>;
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
    let _e23 = (global_invocation_id.x << 5u);
    let _e28 = storage_0_0_[(_e23 | 16u)];
    let _e33 = storage_0_0_[(_e23 | 17u)];
    let _e38 = storage_0_0_[(_e23 | 18u)];
    let _e43 = storage_0_0_[(_e23 | 19u)];
    let _e48 = storage_0_0_[(_e23 | 20u)];
    let _e53 = storage_0_0_[(_e23 | 21u)];
    let _e55 = (_e53 == 0u);
    if _e55 {
    } else {
        joint_u002e_sroa_u002e_0_u002e_010_ = 0u;
        loop {
            let _e59 = joint_u002e_sroa_u002e_0_u002e_010_;
            let _e62 = ((_e59 * 36u) + _e38);
            let _e65 = ((_e59 * 12u) + _e28);
            let _e68 = storage_0_1_[_e65];
            storage_0_4_[_e62] = _e68;
            let _e77 = storage_0_1_[(_e65 + 1u)];
            storage_0_4_[(_e62 + 1u)] = _e77;
            let _e86 = storage_0_1_[(_e65 + 2u)];
            storage_0_4_[(_e62 + 2u)] = _e86;
            let _e95 = storage_0_1_[(_e65 + 3u)];
            storage_0_4_[(_e62 + 3u)] = _e95;
            let _e104 = storage_0_1_[(_e65 + 4u)];
            storage_0_4_[(_e62 + 4u)] = _e104;
            let _e113 = storage_0_1_[(_e65 + 5u)];
            storage_0_4_[(_e62 + 5u)] = _e113;
            let _e122 = storage_0_1_[(_e65 + 6u)];
            storage_0_4_[(_e62 + 6u)] = _e122;
            let _e131 = storage_0_1_[(_e65 + 7u)];
            storage_0_4_[(_e62 + 7u)] = _e131;
            let _e140 = storage_0_1_[(_e65 + 8u)];
            storage_0_4_[(_e62 + 8u)] = _e140;
            let _e149 = storage_0_1_[(_e65 + 9u)];
            storage_0_4_[(_e62 + 9u)] = _e149;
            let _e158 = storage_0_1_[(_e65 + 10u)];
            storage_0_4_[(_e62 + 10u)] = _e158;
            let _e167 = storage_0_1_[(_e65 + 11u)];
            storage_0_4_[(_e62 + 11u)] = _e167;
            let _e171 = (_e59 + 1u);
            if (_e171 == _e53) {
                break;
            } else {
                joint_u002e_sroa_u002e_0_u002e_010_ = _e171;
                continue;
            }
        }
    }
    let _e178 = storage_0_0_[(_e23 | 24u)];
    if (_e178 == 0u) {
    } else {
        let _e185 = storage_0_0_[(_e23 | 23u)];
        let _e190 = storage_0_0_[(_e23 | 25u)];
        let _e191 = bitcast<f32>(_e190);
        if ((_e185 >= _e53) | (_e191 <= 0f)) {
        } else {
            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e38, _e33, _e53);
            if (_e48 == 0u) {
                total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = 0f;
                total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa = 0f;
                total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
            } else {
                let _e212 = ((_e53 * 36u) + _e38);
                weight_sum_u002e_sroa_u002e_0_u002e_090_ = 0f;
                index_u002e_sroa_u002e_0_u002e_089_ = 0u;
                total_u002e_sroa_u002e_0_u002e_088_ = 0f;
                total_u002e_sroa_u002e_4_u002e_087_ = 0f;
                total_u002e_sroa_u002e_6_u002e_086_ = 0f;
                loop {
                    let _e232 = weight_sum_u002e_sroa_u002e_0_u002e_090_;
                    let _e234 = index_u002e_sroa_u002e_0_u002e_089_;
                    let _e236 = total_u002e_sroa_u002e_0_u002e_088_;
                    let _e238 = total_u002e_sroa_u002e_4_u002e_087_;
                    let _e240 = total_u002e_sroa_u002e_6_u002e_086_;
                    let _e243 = ((_e234 << 4u) + _e43);
                    let _e246 = storage_0_3_[_e243];
                    if (_e246 == 0u) {
                        let _e253 = storage_0_3_[(_e243 + 12u)];
                        let _e254 = bitcast<f32>(_e253);
                        if !((_e254 <= 0f)) {
                            let _e262 = storage_0_3_[(_e243 + 1u)];
                            let _e267 = storage_0_3_[(_e243 + 2u)];
                            let _e272 = storage_0_3_[(_e243 + 3u)];
                            triple[0u] = _e262;
                            triple[(0u + 1u)] = _e267;
                            triple[(0u + 2u)] = _e272;
                            let _e280 = (_e243 + 4u);
                            let _e283 = storage_0_3_[_e280];
                            let _e285 = (_e243 + 5u);
                            let _e288 = storage_0_3_[_e285];
                            let _e290 = (_e243 + 6u);
                            let _e293 = storage_0_3_[_e290];
                            _23_[0u] = _e283;
                            _23_[(0u + 1u)] = _e288;
                            _23_[(0u + 2u)] = _e293;
                            let _e304 = storage_0_3_[(_e243 + 8u)];
                            let _e309 = storage_0_3_[(_e243 + 9u)];
                            let _e314 = storage_0_3_[(_e243 + 10u)];
                            _25_[0u] = _e304;
                            _25_[(0u + 1u)] = _e309;
                            _25_[(0u + 2u)] = _e314;
                            let _e337 = triple[0u];
                            let _e342 = triple[(0u + 1u)];
                            let _e347 = triple[(0u + 2u)];
                            if (((_e337 >= _e53) | (_e342 >= _e53)) | (_e347 >= _e53)) {
                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                            } else {
                                let _e357 = _23_[0u];
                                let _e358 = bitcast<f32>(_e357);
                                if !((abs(_e358) <= 3.4028235e38f)) {
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                } else {
                                    let _e369 = _23_[(0u + 1u)];
                                    let _e370 = bitcast<f32>(_e369);
                                    if !((abs(_e370) <= 3.4028235e38f)) {
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                    } else {
                                        let _e381 = _23_[(0u + 2u)];
                                        let _e382 = bitcast<f32>(_e381);
                                        if ((_e254 <= 0f) | !((abs(_e382) <= 3.4028235e38f))) {
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                        } else {
                                            let _e397 = storage_0_2_[((_e347 * 20u) + _e33)];
                                            if (_e397 < _e53) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_ = 0u;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_ = 0u;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_cursor_u002e_sroa_u002e_0_ = _e397;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_step_u002e_sroa_u002e_0_ = 0u;
                                                loop {
                                                    let _e407 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_;
                                                    let _e409 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_;
                                                    let _e411 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_cursor_u002e_sroa_u002e_0_;
                                                    let _e413 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_step_u002e_sroa_u002e_0_;
                                                    let _e415 = (_e411 == _e337);
                                                    if (_e411 == _e342) {
                                                        if _e415 {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e409;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                        }
                                                    } else {
                                                        if _e415 {
                                                            if (_e407 == 1u) {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e409;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 0u;
                                                            }
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e409;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = _e407;
                                                        }
                                                    }
                                                    let _e435 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e435;
                                                    let _e438 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_;
                                                    let _e444 = storage_0_2_[((_e411 * 20u) + _e33)];
                                                    let _e446 = (_e413 + 1u);
                                                    if ((_e446 < _e53) & (_e444 < _e53)) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_ = _e438;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_ = _e435;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_cursor_u002e_sroa_u002e_0_ = _e444;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_step_u002e_sroa_u002e_0_ = _e446;
                                                        continue;
                                                    } else {
                                                        break;
                                                    }
                                                }
                                                let _e463 = out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                                if (_e463 == 0u) {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                } else {
                                                    let _e470 = ((_e337 * 36u) + _e38);
                                                    let _e475 = storage_0_4_[(_e470 + 12u)];
                                                    let _e476 = bitcast<f32>(_e475);
                                                    let _e481 = storage_0_4_[(_e470 + 13u)];
                                                    let _e482 = bitcast<f32>(_e481);
                                                    let _e487 = storage_0_4_[(_e470 + 14u)];
                                                    let _e488 = bitcast<f32>(_e487);
                                                    let _e491 = ((_e342 * 36u) + _e38);
                                                    let _e493 = (_e491 + 12u);
                                                    let _e496 = storage_0_4_[_e493];
                                                    let _e499 = (_e491 + 13u);
                                                    let _e502 = storage_0_4_[_e499];
                                                    let _e505 = (_e491 + 14u);
                                                    let _e508 = storage_0_4_[_e505];
                                                    let _e510 = (bitcast<f32>(_e496) - _e476);
                                                    let _e511 = (bitcast<f32>(_e502) - _e482);
                                                    let _e512 = (bitcast<f32>(_e508) - _e488);
                                                    let _e515 = ((_e347 * 36u) + _e38);
                                                    let _e520 = storage_0_4_[(_e515 + 12u)];
                                                    let _e526 = storage_0_4_[(_e515 + 13u)];
                                                    let _e532 = storage_0_4_[(_e515 + 14u)];
                                                    let _e536 = storage_0_4_[_e493];
                                                    let _e540 = storage_0_4_[_e499];
                                                    let _e544 = storage_0_4_[_e505];
                                                    let _e546 = (bitcast<f32>(_e520) - bitcast<f32>(_e536));
                                                    let _e547 = (bitcast<f32>(_e526) - bitcast<f32>(_e540));
                                                    let _e548 = (bitcast<f32>(_e532) - bitcast<f32>(_e544));
                                                    let _e550 = length(vec3<f32>(_e510, _e511, _e512));
                                                    let _e552 = length(vec3<f32>(_e546, _e547, _e548));
                                                    if ((_e550 <= 0.000001f) | (_e552 <= 0.000001f)) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                    } else {
                                                        let _e560 = (_e358 - _e476);
                                                        let _e561 = (_e370 - _e482);
                                                        let _e562 = (_e382 - _e488);
                                                        let _e564 = length(vec3<f32>(_e560, _e561, _e562));
                                                        if !((_e564 <= 0.000001f)) {
                                                            let _e569 = (1f / _e564);
                                                            let _e570 = (_e560 * _e569);
                                                            let _e571 = (_e561 * _e569);
                                                            let _e572 = (_e562 * _e569);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[0u] = bitcast<u32>(_e510);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[(0u + 1u)] = bitcast<u32>(_e511);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[(0u + 2u)] = bitcast<u32>(_e512);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[0u] = bitcast<u32>(_e546);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[(0u + 1u)] = bitcast<u32>(_e547);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[(0u + 2u)] = bitcast<u32>(_e548);
                                                            let _e601 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[0u];
                                                            let _e602 = bitcast<f32>(_e601);
                                                            let _e607 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[(0u + 1u)];
                                                            let _e608 = bitcast<f32>(_e607);
                                                            let _e613 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[(0u + 2u)];
                                                            let _e614 = bitcast<f32>(_e613);
                                                            let _e617 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[0u];
                                                            let _e618 = bitcast<f32>(_e617);
                                                            let _e623 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[(0u + 1u)];
                                                            let _e624 = bitcast<f32>(_e623);
                                                            let _e629 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[(0u + 2u)];
                                                            let _e630 = bitcast<f32>(_e629);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[0u] = bitcast<u32>(cross(vec3<f32>(_e602, _e608, _e614), vec3<f32>(_e618, _e624, _e630)).x);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e602, _e608, _e614), vec3<f32>(_e618, _e624, _e630)).y);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e602, _e608, _e614), vec3<f32>(_e618, _e624, _e630)).z);
                                                            let _e656 = (_e550 * _e552);
                                                            let _e659 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[0u];
                                                            let _e666 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[(0u + 1u)];
                                                            let _e673 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[(0u + 2u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[0u] = bitcast<u32>((bitcast<f32>(_e659) / _e656));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[(0u + 1u)] = bitcast<u32>((bitcast<f32>(_e666) / _e656));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[(0u + 2u)] = bitcast<u32>((bitcast<f32>(_e673) / _e656));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[0u] = bitcast<u32>(_e570);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[(0u + 1u)] = bitcast<u32>(_e571);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[(0u + 2u)] = bitcast<u32>(_e572);
                                                            let _e704 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[0u];
                                                            let _e705 = bitcast<f32>(_e704);
                                                            let _e710 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[(0u + 1u)];
                                                            let _e711 = bitcast<f32>(_e710);
                                                            let _e716 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[(0u + 2u)];
                                                            let _e717 = bitcast<f32>(_e716);
                                                            let _e720 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[0u];
                                                            let _e721 = bitcast<f32>(_e720);
                                                            let _e726 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[(0u + 1u)];
                                                            let _e727 = bitcast<f32>(_e726);
                                                            let _e732 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[(0u + 2u)];
                                                            let _e733 = bitcast<f32>(_e732);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>(cross(vec3<f32>(_e705, _e711, _e717), vec3<f32>(_e721, _e727, _e733)).x);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e705, _e711, _e717), vec3<f32>(_e721, _e727, _e733)).y);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e705, _e711, _e717), vec3<f32>(_e721, _e727, _e733)).z);
                                                            if (0u == 0u) {
                                                            } else {
                                                                let _e764 = _25_[0u];
                                                                let _e765 = bitcast<f32>(_e764);
                                                                let _e770 = _25_[(0u + 1u)];
                                                                let _e771 = bitcast<f32>(_e770);
                                                                let _e776 = _25_[(0u + 2u)];
                                                                let _e777 = bitcast<f32>(_e776);
                                                                let _e780 = dot(vec3<f32>(_e765, _e771, _e777), vec3<f32>(_e570, _e571, _e572));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>((_e765 - (_e570 * _e780)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[(0u + 1u)] = bitcast<u32>((_e771 - (_e571 * _e780)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[(0u + 2u)] = bitcast<u32>((_e777 - (_e572 * _e780)));
                                                            }
                                                            let _e800 = (_e510 / _e550);
                                                            let _e801 = (_e511 / _e550);
                                                            let _e802 = (_e512 / _e550);
                                                            let _e805 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u];
                                                            let _e806 = bitcast<f32>(_e805);
                                                            let _e808 = (0u + 1u);
                                                            let _e811 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e808];
                                                            let _e812 = bitcast<f32>(_e811);
                                                            let _e814 = (0u + 2u);
                                                            let _e817 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e814];
                                                            let _e818 = bitcast<f32>(_e817);
                                                            if !((dot(vec3<f32>(_e806, _e812, _e818), vec3<f32>(_e806, _e812, _e818)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e827 = dot(vec3<f32>(_e800, _e801, _e802), vec3<f32>(_e570, _e571, _e572));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>((_e800 - (_e570 * _e827)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e808] = bitcast<u32>((_e801 - (_e571 * _e827)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e814] = bitcast<u32>((_e802 - (_e572 * _e827)));
                                                            }
                                                            let _e843 = (_e546 / _e552);
                                                            let _e844 = (_e547 / _e552);
                                                            let _e845 = (_e548 / _e552);
                                                            let _e848 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u];
                                                            let _e849 = bitcast<f32>(_e848);
                                                            let _e852 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e808];
                                                            let _e853 = bitcast<f32>(_e852);
                                                            let _e856 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e814];
                                                            let _e857 = bitcast<f32>(_e856);
                                                            if !((dot(vec3<f32>(_e849, _e853, _e857), vec3<f32>(_e849, _e853, _e857)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e866 = dot(vec3<f32>(_e843, _e844, _e845), vec3<f32>(_e570, _e571, _e572));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>((_e843 - (_e570 * _e866)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e808] = bitcast<u32>((_e844 - (_e571 * _e866)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e814] = bitcast<u32>((_e845 - (_e572 * _e866)));
                                                            }
                                                            let _e884 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u];
                                                            let _e885 = bitcast<f32>(_e884);
                                                            let _e888 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e808];
                                                            let _e889 = bitcast<f32>(_e888);
                                                            let _e892 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e814];
                                                            let _e893 = bitcast<f32>(_e892);
                                                            if !((dot(vec3<f32>(_e885, _e889, _e893), vec3<f32>(_e885, _e889, _e893)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e908 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e572) & 2147483648u)));
                                                                let _e911 = (-1f / (_e572 + _e908));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>(((_e570 * _e571) * _e911));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e808] = bitcast<u32>((_e908 + ((_e571 * _e571) * _e911)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e814] = bitcast<u32>(-(_e571));
                                                            }
                                                            let _e929 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u];
                                                            let _e930 = bitcast<f32>(_e929);
                                                            let _e933 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e808];
                                                            let _e934 = bitcast<f32>(_e933);
                                                            let _e937 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e814];
                                                            let _e938 = bitcast<f32>(_e937);
                                                            let _e942 = (1f / length(vec3<f32>(_e930, _e934, _e938)));
                                                            let _e946 = (_e550 - _e552);
                                                            let _e952 = (select(_e946, -(_e946), (_e946 < 0f)) + 0.000001f);
                                                            let _e955 = ((_e550 + _e552) + -0.000001f);
                                                            let _e958 = clamp(_e564, _e952, select(_e952, _e955, (_e955 > _e952)));
                                                            let _e970 = clamp(((((_e550 * _e550) + (_e958 * _e958)) - (_e552 * _e552)) / ((_e550 * 2f) * _e958)), -1f, 1f);
                                                            let _e971 = _RNvNtCs_12ornis_gpu_ik6solver16ik_triangle_area(_e550, _e552, _e958);
                                                            let _e975 = ((_e971 * 2f) / (_e550 * _e958));
                                                            let _e982 = ((_e570 * _e970) + ((_e930 * _e942) * _e975));
                                                            let _e983 = ((_e571 * _e970) + ((_e934 * _e942) * _e975));
                                                            let _e984 = ((_e572 * _e970) + ((_e938 * _e942) * _e975));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[0u] = bitcast<u32>(_e982);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[(0u + 1u)] = bitcast<u32>(_e983);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[(0u + 2u)] = bitcast<u32>(_e984);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[0u] = bitcast<u32>(((_e570 * _e958) - (_e550 * _e982)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[(0u + 1u)] = bitcast<u32>(((_e571 * _e958) - (_e550 * _e983)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[(0u + 2u)] = bitcast<u32>(((_e572 * _e958) - (_e550 * _e984)));
                                                            let _e1022 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[0u];
                                                            let _e1023 = bitcast<f32>(_e1022);
                                                            let _e1028 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[(0u + 1u)];
                                                            let _e1029 = bitcast<f32>(_e1028);
                                                            let _e1034 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[(0u + 2u)];
                                                            let _e1035 = bitcast<f32>(_e1034);
                                                            let _e1037 = length(vec3<f32>(_e1023, _e1029, _e1035));
                                                            if (_e1037 > 0f) {
                                                                if !((abs(_e1037) <= 3.4028235e38f)) {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u] = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)] = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)] = 0u;
                                                                } else {
                                                                    let _e1056 = (1f / _e1037);
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u] = bitcast<u32>((_e1023 * _e1056));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)] = bitcast<u32>((_e1029 * _e1056));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)] = bitcast<u32>((_e1035 * _e1056));
                                                                }
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u] = 0u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)] = 0u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)] = 0u;
                                                            }
                                                            let _e1086 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u];
                                                            let _e1094 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)];
                                                            let _e1104 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)];
                                                            if select(false, (bitcast<f32>(_e1104) == 0f), select(false, (bitcast<f32>(_e1094) == 0f), (bitcast<f32>(_e1086) == 0f))) {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 0u;
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[0u] = bitcast<u32>(_e800);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[(0u + 1u)] = bitcast<u32>(_e801);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[(0u + 2u)] = bitcast<u32>(_e802);
                                                                let _e1127 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[0u];
                                                                let _e1128 = bitcast<f32>(_e1127);
                                                                let _e1133 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[(0u + 1u)];
                                                                let _e1134 = bitcast<f32>(_e1133);
                                                                let _e1139 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[(0u + 2u)];
                                                                let _e1140 = bitcast<f32>(_e1139);
                                                                let _e1143 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[0u];
                                                                let _e1144 = bitcast<f32>(_e1143);
                                                                let _e1149 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[(0u + 1u)];
                                                                let _e1150 = bitcast<f32>(_e1149);
                                                                let _e1155 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[(0u + 2u)];
                                                                let _e1156 = bitcast<f32>(_e1155);
                                                                let _e1159 = dot(vec3<f32>(_e1128, _e1134, _e1140), vec3<f32>(_e1144, _e1150, _e1156));
                                                                if (_e1159 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e1159 < -0.99999976f) {
                                                                        let _e1194 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1140) & 2147483648u)));
                                                                        let _e1197 = (-1f / (_e1140 + _e1194));
                                                                        let _e1205 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e1205 * -(_e1134));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e1194 + ((_e1134 * _e1134) * _e1197)) * _e1205);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e1128 * _e1134) * _e1197) * _e1205);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e1159 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1128, _e1134, _e1140), vec3<f32>(_e1144, _e1150, _e1156)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1128, _e1134, _e1140), vec3<f32>(_e1144, _e1150, _e1156)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1128, _e1134, _e1140), vec3<f32>(_e1144, _e1150, _e1156)).x;
                                                                    }
                                                                }
                                                                let _e1220 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1222 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1224 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1226 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1236 = (1f / sqrt(((_e1220 * _e1220) + ((_e1222 * _e1222) + ((_e1224 * _e1224) + (_e1226 * _e1226))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[0u] = bitcast<u32>((_e1226 * _e1236));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 1u)] = bitcast<u32>((_e1224 * _e1236));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 2u)] = bitcast<u32>((_e1222 * _e1236));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 3u)] = bitcast<u32>((_e1220 * _e1236));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[0u] = bitcast<u32>(_e843);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[(0u + 1u)] = bitcast<u32>(_e844);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[(0u + 2u)] = bitcast<u32>(_e845);
                                                                let _e1276 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 3u)];
                                                                let _e1277 = bitcast<f32>(_e1276);
                                                                let _e1280 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[0u];
                                                                let _e1281 = bitcast<f32>(_e1280);
                                                                let _e1286 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 1u)];
                                                                let _e1287 = bitcast<f32>(_e1286);
                                                                let _e1292 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 2u)];
                                                                let _e1293 = bitcast<f32>(_e1292);
                                                                let _e1298 = ((_e1277 * _e1277) - dot(vec3<f32>(_e1281, _e1287, _e1293), vec3<f32>(_e1281, _e1287, _e1293)));
                                                                let _e1301 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[0u];
                                                                let _e1302 = bitcast<f32>(_e1301);
                                                                let _e1307 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[(0u + 1u)];
                                                                let _e1308 = bitcast<f32>(_e1307);
                                                                let _e1313 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[(0u + 2u)];
                                                                let _e1314 = bitcast<f32>(_e1313);
                                                                let _e1322 = (dot(vec3<f32>(_e1302, _e1308, _e1314), vec3<f32>(_e1281, _e1287, _e1293)) * 2f);
                                                                let _e1342 = (_e1277 * 2f);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[0u] = bitcast<u32>(((_e1342 * cross(vec3<f32>(_e1281, _e1287, _e1293), vec3<f32>(_e1302, _e1308, _e1314)).x) + ((_e1298 * _e1302) + (_e1281 * _e1322))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[(0u + 1u)] = bitcast<u32>((((_e1298 * _e1308) + (_e1287 * _e1322)) + (_e1342 * cross(vec3<f32>(_e1281, _e1287, _e1293), vec3<f32>(_e1302, _e1308, _e1314)).y)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[(0u + 2u)] = bitcast<u32>((((_e1298 * _e1314) + (_e1293 * _e1322)) + (_e1342 * cross(vec3<f32>(_e1281, _e1287, _e1293), vec3<f32>(_e1302, _e1308, _e1314)).z)));
                                                                let _e1364 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[0u];
                                                                let _e1365 = bitcast<f32>(_e1364);
                                                                let _e1370 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[(0u + 1u)];
                                                                let _e1371 = bitcast<f32>(_e1370);
                                                                let _e1376 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[(0u + 2u)];
                                                                let _e1377 = bitcast<f32>(_e1376);
                                                                let _e1380 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u];
                                                                let _e1381 = bitcast<f32>(_e1380);
                                                                let _e1386 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)];
                                                                let _e1387 = bitcast<f32>(_e1386);
                                                                let _e1392 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)];
                                                                let _e1393 = bitcast<f32>(_e1392);
                                                                let _e1396 = dot(vec3<f32>(_e1365, _e1371, _e1377), vec3<f32>(_e1381, _e1387, _e1393));
                                                                if (_e1396 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e1396 < -0.99999976f) {
                                                                        let _e1431 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1377) & 2147483648u)));
                                                                        let _e1434 = (-1f / (_e1377 + _e1431));
                                                                        let _e1442 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e1442 * -(_e1371));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e1431 + ((_e1371 * _e1371) * _e1434)) * _e1442);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e1365 * _e1371) * _e1434) * _e1442);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e1396 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1365, _e1371, _e1377), vec3<f32>(_e1381, _e1387, _e1393)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1365, _e1371, _e1377), vec3<f32>(_e1381, _e1387, _e1393)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1365, _e1371, _e1377), vec3<f32>(_e1381, _e1387, _e1393)).x;
                                                                    }
                                                                }
                                                                let _e1457 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1459 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1461 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1463 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1473 = (1f / sqrt(((_e1457 * _e1457) + ((_e1459 * _e1459) + ((_e1461 * _e1461) + (_e1463 * _e1463))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[0u] = bitcast<u32>((_e1463 * _e1473));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 1u)] = bitcast<u32>((_e1461 * _e1473));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 2u)] = bitcast<u32>((_e1459 * _e1473));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 3u)] = bitcast<u32>((_e1457 * _e1473));
                                                                let _e1500 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[0u];
                                                                storage_0_4_[(_e212 + 8u)] = _e1500;
                                                                let _e1509 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 1u)];
                                                                storage_0_4_[(_e212 + 9u)] = _e1509;
                                                                let _e1518 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 2u)];
                                                                storage_0_4_[(_e212 + 10u)] = _e1518;
                                                                let _e1527 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 3u)];
                                                                storage_0_4_[(_e212 + 11u)] = _e1527;
                                                                let _e1534 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[0u];
                                                                storage_0_4_[(_e212 + 12u)] = _e1534;
                                                                let _e1543 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 1u)];
                                                                storage_0_4_[(_e212 + 13u)] = _e1543;
                                                                let _e1552 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 2u)];
                                                                storage_0_4_[(_e212 + 14u)] = _e1552;
                                                                let _e1561 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 3u)];
                                                                storage_0_4_[(_e212 + 15u)] = _e1561;
                                                                let _e1569 = storage_0_2_[((_e337 * 20u) + _e33)];
                                                                if (_e1569 < _e337) {
                                                                    let _e1573 = ((_e1569 * 36u) + _e38);
                                                                    let _e1578 = storage_0_4_[(_e1573 + 16u)];
                                                                    let _e1583 = storage_0_4_[(_e1573 + 17u)];
                                                                    let _e1588 = storage_0_4_[(_e1573 + 18u)];
                                                                    let _e1593 = storage_0_4_[(_e1573 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_4 = _e1593;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_5 = _e1588;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_6 = _e1583;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_7 = _e1578;
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_4 = 1065353216u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_5 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_6 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_7 = 0u;
                                                                }
                                                                let _e1607 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_4;
                                                                let _e1609 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_5;
                                                                let _e1611 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_6;
                                                                let _e1613 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_7;
                                                                storage_0_4_[_e212] = _e1613;
                                                                storage_0_4_[(_e212 + 1u)] = _e1611;
                                                                storage_0_4_[(_e212 + 2u)] = _e1609;
                                                                storage_0_4_[(_e212 + 3u)] = _e1607;
                                                                let _e1635 = storage_0_2_[((_e342 * 20u) + _e33)];
                                                                if (_e1635 < _e342) {
                                                                    let _e1639 = ((_e1635 * 36u) + _e38);
                                                                    let _e1644 = storage_0_4_[(_e1639 + 16u)];
                                                                    let _e1649 = storage_0_4_[(_e1639 + 17u)];
                                                                    let _e1654 = storage_0_4_[(_e1639 + 18u)];
                                                                    let _e1659 = storage_0_4_[(_e1639 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_ = _e1659;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_1 = _e1654;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_2 = _e1649;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_3 = _e1644;
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_ = 1065353216u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_1 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_2 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_3 = 0u;
                                                                }
                                                                let _e1673 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_;
                                                                let _e1675 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_1;
                                                                let _e1677 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_2;
                                                                let _e1679 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_3;
                                                                storage_0_4_[(_e212 + 4u)] = _e1679;
                                                                storage_0_4_[(_e212 + 5u)] = _e1677;
                                                                storage_0_4_[(_e212 + 6u)] = _e1675;
                                                                storage_0_4_[(_e212 + 7u)] = _e1673;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                            }
                                                            let _e1697 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e1697;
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
                            let _e1704 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_ret[0u] = _e1704;
                            let _e1709 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_ret[0u];
                            if (_e1709 == 0u) {
                                total_u002e_sroa_u002e_6_u002e_2_ = _e240;
                                total_u002e_sroa_u002e_4_u002e_2_ = _e238;
                                total_u002e_sroa_u002e_0_u002e_2_ = _e236;
                                weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e232;
                            } else {
                                let _e1718 = ((_e267 * 36u) + _e38);
                                let _e1720 = (_e1718 + 12u);
                                let _e1723 = storage_0_4_[_e1720];
                                let _e1726 = (_e1718 + 13u);
                                let _e1729 = storage_0_4_[_e1726];
                                let _e1732 = (_e1718 + 14u);
                                let _e1735 = storage_0_4_[_e1732];
                                let _e1739 = ((_e262 * 36u) + _e38);
                                let _e1741 = (_e1739 + 12u);
                                let _e1744 = storage_0_4_[_e1741];
                                let _e1747 = (_e1739 + 13u);
                                let _e1750 = storage_0_4_[_e1747];
                                let _e1753 = (_e1739 + 14u);
                                let _e1756 = storage_0_4_[_e1753];
                                let _e1765 = ((_e272 * 36u) + _e38);
                                let _e1770 = storage_0_4_[(_e1765 + 12u)];
                                let _e1776 = storage_0_4_[(_e1765 + 13u)];
                                let _e1782 = storage_0_4_[(_e1765 + 14u)];
                                let _e1786 = storage_0_4_[_e1720];
                                let _e1790 = storage_0_4_[_e1726];
                                let _e1794 = storage_0_4_[_e1732];
                                let _e1801 = (length(vec3<f32>((bitcast<f32>(_e1723) - bitcast<f32>(_e1744)), (bitcast<f32>(_e1729) - bitcast<f32>(_e1750)), (bitcast<f32>(_e1735) - bitcast<f32>(_e1756)))) + length(vec3<f32>((bitcast<f32>(_e1770) - bitcast<f32>(_e1786)), (bitcast<f32>(_e1776) - bitcast<f32>(_e1790)), (bitcast<f32>(_e1782) - bitcast<f32>(_e1794)))));
                                let _e1804 = storage_0_3_[_e280];
                                let _e1808 = storage_0_3_[_e285];
                                let _e1812 = storage_0_3_[_e290];
                                let _e1816 = storage_0_4_[_e1741];
                                let _e1820 = storage_0_4_[_e1747];
                                let _e1824 = storage_0_4_[_e1753];
                                let _e1826 = (bitcast<f32>(_e1804) - bitcast<f32>(_e1816));
                                let _e1827 = (bitcast<f32>(_e1808) - bitcast<f32>(_e1820));
                                let _e1828 = (bitcast<f32>(_e1812) - bitcast<f32>(_e1824));
                                let _e1830 = length(vec3<f32>(_e1826, _e1827, _e1828));
                                if ((_e1801 <= 0f) | (_e1830 <= 0f)) {
                                    total_u002e_sroa_u002e_6_u002e_2_ = _e240;
                                    total_u002e_sroa_u002e_4_u002e_2_ = _e238;
                                    total_u002e_sroa_u002e_0_u002e_2_ = _e236;
                                    weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e232;
                                } else {
                                    let _e1843 = (_e1830 - _e1801);
                                    let _e1848 = (select(0f, _e1843, (_e1843 > 0f)) * _e254);
                                    total_u002e_sroa_u002e_6_u002e_2_ = (_e240 + ((_e1828 / _e1830) * _e1848));
                                    total_u002e_sroa_u002e_4_u002e_2_ = (_e238 + ((_e1827 / _e1830) * _e1848));
                                    total_u002e_sroa_u002e_0_u002e_2_ = (_e236 + ((_e1826 / _e1830) * _e1848));
                                    weight_sum_u002e_sroa_u002e_0_u002e_2_ = (_e232 + _e254);
                                }
                            }
                        } else {
                            total_u002e_sroa_u002e_6_u002e_2_ = _e240;
                            total_u002e_sroa_u002e_4_u002e_2_ = _e238;
                            total_u002e_sroa_u002e_0_u002e_2_ = _e236;
                            weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e232;
                        }
                    } else {
                        total_u002e_sroa_u002e_6_u002e_2_ = _e240;
                        total_u002e_sroa_u002e_4_u002e_2_ = _e238;
                        total_u002e_sroa_u002e_0_u002e_2_ = _e236;
                        weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e232;
                    }
                    let _e1869 = total_u002e_sroa_u002e_6_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_6_u002e_2_ = _e1869;
                    let _e1872 = total_u002e_sroa_u002e_4_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_4_u002e_2_ = _e1872;
                    let _e1875 = total_u002e_sroa_u002e_0_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_0_u002e_2_ = _e1875;
                    let _e1878 = weight_sum_u002e_sroa_u002e_0_u002e_2_;
                    out_u002e_weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e1878;
                    let _e1881 = (_e234 + 1u);
                    if (_e1881 == _e48) {
                        total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e1869;
                        total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa = _e1872;
                        total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1875;
                        weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1878;
                        break;
                    } else {
                        weight_sum_u002e_sroa_u002e_0_u002e_090_ = _e1878;
                        index_u002e_sroa_u002e_0_u002e_089_ = _e1881;
                        total_u002e_sroa_u002e_0_u002e_088_ = _e1875;
                        total_u002e_sroa_u002e_4_u002e_087_ = _e1872;
                        total_u002e_sroa_u002e_6_u002e_086_ = _e1869;
                        continue;
                    }
                }
            }
            let _e1901 = total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
            let _e1903 = total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa;
            let _e1905 = total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e1907 = weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            if !((_e1907 <= 0f)) {
                let _e1914 = ((_e1905 / _e1907) * _e191);
                let _e1915 = ((_e1903 / _e1907) * _e191);
                let _e1916 = ((_e1901 / _e1907) * _e191);
                shift[0u] = bitcast<u32>(_e1914);
                shift[(0u + 1u)] = bitcast<u32>(_e1915);
                shift[(0u + 2u)] = bitcast<u32>(_e1916);
                if ((!((abs(_e1914) <= 3.4028235e38f)) | !((abs(_e1915) <= 3.4028235e38f))) | !((abs(_e1916) <= 3.4028235e38f))) {
                } else {
                    let _e1949 = storage_0_2_[((_e185 * 20u) + _e33)];
                    if (_e1949 < _e185) {
                        let _e1953 = ((_e1949 * 36u) + _e38);
                        let _e1958 = storage_0_4_[(_e1953 + 16u)];
                        let _e1964 = storage_0_4_[(_e1953 + 17u)];
                        let _e1970 = storage_0_4_[(_e1953 + 18u)];
                        let _e1976 = storage_0_4_[(_e1953 + 19u)];
                        w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1976);
                        z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1970);
                        y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1964);
                        x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1958);
                    } else {
                        w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    }
                    let _e1991 = w_u002e_sroa_u002e_0_u002e_0_;
                    let _e1993 = z_u002e_sroa_u002e_0_u002e_0_;
                    let _e1995 = y_u002e_sroa_u002e_0_u002e_0_;
                    let _e1997 = x_u002e_sroa_u002e_0_u002e_0_;
                    let _e2004 = ((_e1991 * _e1991) + ((_e1993 * _e1993) + ((_e1995 * _e1995) + (_e1997 * _e1997))));
                    _43_[0u] = bitcast<u32>((-(_e1997) / _e2004));
                    _43_[(0u + 1u)] = bitcast<u32>((-(_e1995) / _e2004));
                    _43_[(0u + 2u)] = bitcast<u32>((-(_e1993) / _e2004));
                    _43_[(0u + 3u)] = bitcast<u32>((_e1991 / _e2004));
                    let _e2034 = _43_[(0u + 3u)];
                    let _e2035 = bitcast<f32>(_e2034);
                    let _e2038 = _43_[0u];
                    let _e2039 = bitcast<f32>(_e2038);
                    let _e2044 = _43_[(0u + 1u)];
                    let _e2045 = bitcast<f32>(_e2044);
                    let _e2050 = _43_[(0u + 2u)];
                    let _e2051 = bitcast<f32>(_e2050);
                    let _e2056 = ((_e2035 * _e2035) - dot(vec3<f32>(_e2039, _e2045, _e2051), vec3<f32>(_e2039, _e2045, _e2051)));
                    let _e2059 = shift[0u];
                    let _e2060 = bitcast<f32>(_e2059);
                    let _e2065 = shift[(0u + 1u)];
                    let _e2066 = bitcast<f32>(_e2065);
                    let _e2071 = shift[(0u + 2u)];
                    let _e2072 = bitcast<f32>(_e2071);
                    let _e2080 = (dot(vec3<f32>(_e2060, _e2066, _e2072), vec3<f32>(_e2039, _e2045, _e2051)) * 2f);
                    let _e2100 = (_e2035 * 2f);
                    _42_[0u] = bitcast<u32>(((_e2100 * cross(vec3<f32>(_e2039, _e2045, _e2051), vec3<f32>(_e2060, _e2066, _e2072)).x) + ((_e2056 * _e2060) + (_e2039 * _e2080))));
                    _42_[(0u + 1u)] = bitcast<u32>((((_e2056 * _e2066) + (_e2045 * _e2080)) + (_e2100 * cross(vec3<f32>(_e2039, _e2045, _e2051), vec3<f32>(_e2060, _e2066, _e2072)).y)));
                    _42_[(0u + 2u)] = bitcast<u32>((((_e2056 * _e2072) + (_e2051 * _e2080)) + (_e2100 * cross(vec3<f32>(_e2039, _e2045, _e2051), vec3<f32>(_e2060, _e2066, _e2072)).z)));
                    let _e2122 = ((_e185 * 36u) + _e38);
                    let _e2125 = storage_0_4_[_e2122];
                    let _e2128 = (_e2122 + 1u);
                    let _e2131 = storage_0_4_[_e2128];
                    let _e2134 = (_e2122 + 2u);
                    let _e2137 = storage_0_4_[_e2134];
                    let _e2141 = _42_[0u];
                    let _e2148 = _42_[(0u + 1u)];
                    let _e2155 = _42_[(0u + 2u)];
                    storage_0_4_[_e2122] = bitcast<u32>((bitcast<f32>(_e2141) + bitcast<f32>(_e2125)));
                    storage_0_4_[_e2128] = bitcast<u32>((bitcast<f32>(_e2148) + bitcast<f32>(_e2131)));
                    storage_0_4_[_e2134] = bitcast<u32>((bitcast<f32>(_e2155) + bitcast<f32>(_e2137)));
                }
            }
        }
    }
    _RNvNtCs_12ornis_gpu_ik6solver15apply_effectors(_e38, _e33, _e53, _e43, _e48);
    let _e2169 = storage_0_0_[_e23];
    let _e2174 = storage_0_0_[(_e23 | 1u)];
    let _e2179 = storage_0_0_[(_e23 | 2u)];
    let _e2184 = storage_0_0_[(_e23 | 3u)];
    let _e2189 = storage_0_0_[(_e23 | 4u)];
    let _e2194 = storage_0_0_[(_e23 | 5u)];
    let _e2199 = storage_0_0_[(_e23 | 6u)];
    let _e2204 = storage_0_0_[(_e23 | 7u)];
    let _e2209 = storage_0_0_[(_e23 | 8u)];
    let _e2214 = storage_0_0_[(_e23 | 9u)];
    let _e2219 = storage_0_0_[(_e23 | 10u)];
    let _e2224 = storage_0_0_[(_e23 | 11u)];
    let _e2229 = storage_0_0_[(_e23 | 12u)];
    let _e2234 = storage_0_0_[(_e23 | 13u)];
    let _e2239 = storage_0_0_[(_e23 | 14u)];
    let _e2244 = storage_0_0_[(_e23 | 15u)];
    let _e2249 = storage_0_0_[(_e23 | 26u)];
    let _e2254 = storage_0_0_[(_e23 | 27u)];
    if (_e2254 == 0u) {
    } else {
        slot_index_u002e_sroa_u002e_0_ = 0u;
        loop {
            let _e2500 = slot_index_u002e_sroa_u002e_0_;
            let _e2504 = storage_0_6_[(_e2500 + _e2249)];
            let _e2506 = (_e2504 << 12u);
            if _e55 {
            } else {
                joint_u002e_sroa_u002e_0_1 = 0u;
                loop {
                    let _e2510 = joint_u002e_sroa_u002e_0_1;
                    let _e2513 = ((_e2510 * 36u) + _e38);
                    let _e2518 = storage_0_4_[(_e2513 + 8u)];
                    let _e2519 = bitcast<f32>(_e2518);
                    let _e2524 = storage_0_4_[(_e2513 + 9u)];
                    let _e2525 = bitcast<f32>(_e2524);
                    let _e2530 = storage_0_4_[(_e2513 + 10u)];
                    let _e2531 = bitcast<f32>(_e2530);
                    let _e2536 = storage_0_4_[(_e2513 + 4u)];
                    let _e2537 = bitcast<f32>(_e2536);
                    let _e2542 = storage_0_4_[(_e2513 + 5u)];
                    let _e2543 = bitcast<f32>(_e2542);
                    let _e2548 = storage_0_4_[(_e2513 + 6u)];
                    let _e2549 = bitcast<f32>(_e2548);
                    let _e2554 = storage_0_4_[(_e2513 + 7u)];
                    let _e2555 = bitcast<f32>(_e2554);
                    let _e2558 = storage_0_4_[_e2513];
                    let _e2563 = storage_0_4_[(_e2513 + 1u)];
                    let _e2568 = storage_0_4_[(_e2513 + 2u)];
                    let _e2569 = (_e2537 + _e2537);
                    let _e2570 = (_e2543 + _e2543);
                    let _e2571 = (_e2549 + _e2549);
                    let _e2572 = (_e2569 * _e2537);
                    let _e2573 = (_e2570 * _e2537);
                    let _e2574 = (_e2571 * _e2537);
                    let _e2575 = (_e2570 * _e2543);
                    let _e2576 = (_e2571 * _e2543);
                    let _e2577 = (_e2571 * _e2549);
                    let _e2578 = (_e2569 * _e2555);
                    let _e2579 = (_e2570 * _e2555);
                    let _e2580 = (_e2571 * _e2555);
                    local[0u] = bitcast<u32>(((1f - (_e2575 + _e2577)) * _e2519));
                    local[(0u + 1u)] = bitcast<u32>(((_e2573 + _e2580) * _e2519));
                    local[(0u + 2u)] = bitcast<u32>(((_e2574 - _e2579) * _e2519));
                    local[(0u + 3u)] = bitcast<u32>((_e2519 * 0f));
                    local[(0u + 4u)] = bitcast<u32>(((_e2573 - _e2580) * _e2525));
                    local[(0u + 5u)] = bitcast<u32>(((1f - (_e2572 + _e2577)) * _e2525));
                    local[(0u + 6u)] = bitcast<u32>(((_e2576 + _e2578) * _e2525));
                    local[(0u + 7u)] = bitcast<u32>((_e2525 * 0f));
                    local[(0u + 8u)] = bitcast<u32>(((_e2574 + _e2579) * _e2531));
                    local[(0u + 9u)] = bitcast<u32>(((_e2576 - _e2578) * _e2531));
                    local[(0u + 10u)] = bitcast<u32>(((1f - (_e2572 + _e2575)) * _e2531));
                    local[(0u + 11u)] = bitcast<u32>((_e2531 * 0f));
                    local[(0u + 12u)] = _e2558;
                    local[(0u + 13u)] = _e2563;
                    local[(0u + 14u)] = _e2568;
                    local[(0u + 15u)] = bitcast<u32>(1f);
                    let _e2662 = storage_0_2_[((_e2510 * 20u) + _e33)];
                    if (_e2662 < _e2510) {
                        let _e2666 = ((_e2662 << 5u) + _e2506);
                        let _e2669 = storage_0_5_[_e2666];
                        let _e2674 = storage_0_5_[(_e2666 | 1u)];
                        let _e2679 = storage_0_5_[(_e2666 | 2u)];
                        let _e2684 = storage_0_5_[(_e2666 | 3u)];
                        let _e2689 = storage_0_5_[(_e2666 | 4u)];
                        let _e2694 = storage_0_5_[(_e2666 | 5u)];
                        let _e2699 = storage_0_5_[(_e2666 | 6u)];
                        let _e2704 = storage_0_5_[(_e2666 | 7u)];
                        let _e2709 = storage_0_5_[(_e2666 | 8u)];
                        let _e2714 = storage_0_5_[(_e2666 | 9u)];
                        let _e2719 = storage_0_5_[(_e2666 | 10u)];
                        let _e2724 = storage_0_5_[(_e2666 | 11u)];
                        let _e2729 = storage_0_5_[(_e2666 | 12u)];
                        let _e2734 = storage_0_5_[(_e2666 | 13u)];
                        let _e2739 = storage_0_5_[(_e2666 | 14u)];
                        let _e2744 = storage_0_5_[(_e2666 | 15u)];
                        _32_[0u] = _e2669;
                        _32_[(0u + 1u)] = _e2674;
                        _32_[(0u + 2u)] = _e2679;
                        _32_[(0u + 3u)] = _e2684;
                        _32_[(0u + 4u)] = _e2689;
                        _32_[(0u + 5u)] = _e2694;
                        _32_[(0u + 6u)] = _e2699;
                        _32_[(0u + 7u)] = _e2704;
                        _32_[(0u + 8u)] = _e2709;
                        _32_[(0u + 9u)] = _e2714;
                        _32_[(0u + 10u)] = _e2719;
                        _32_[(0u + 11u)] = _e2724;
                        _32_[(0u + 12u)] = _e2729;
                        _32_[(0u + 13u)] = _e2734;
                        _32_[(0u + 14u)] = _e2739;
                        _32_[(0u + 15u)] = _e2744;
                        let _e2779 = _32_[0u];
                        let _e2780 = bitcast<f32>(_e2779);
                        let _e2785 = _32_[(0u + 1u)];
                        let _e2786 = bitcast<f32>(_e2785);
                        let _e2791 = _32_[(0u + 2u)];
                        let _e2792 = bitcast<f32>(_e2791);
                        let _e2797 = _32_[(0u + 3u)];
                        let _e2798 = bitcast<f32>(_e2797);
                        let _e2803 = _32_[(0u + 4u)];
                        let _e2804 = bitcast<f32>(_e2803);
                        let _e2809 = _32_[(0u + 5u)];
                        let _e2810 = bitcast<f32>(_e2809);
                        let _e2815 = _32_[(0u + 6u)];
                        let _e2816 = bitcast<f32>(_e2815);
                        let _e2821 = _32_[(0u + 7u)];
                        let _e2822 = bitcast<f32>(_e2821);
                        let _e2827 = _32_[(0u + 8u)];
                        let _e2828 = bitcast<f32>(_e2827);
                        let _e2833 = _32_[(0u + 9u)];
                        let _e2834 = bitcast<f32>(_e2833);
                        let _e2839 = _32_[(0u + 10u)];
                        let _e2840 = bitcast<f32>(_e2839);
                        let _e2845 = _32_[(0u + 11u)];
                        let _e2846 = bitcast<f32>(_e2845);
                        let _e2851 = _32_[(0u + 12u)];
                        let _e2852 = bitcast<f32>(_e2851);
                        let _e2857 = _32_[(0u + 13u)];
                        let _e2858 = bitcast<f32>(_e2857);
                        let _e2863 = _32_[(0u + 14u)];
                        let _e2864 = bitcast<f32>(_e2863);
                        let _e2869 = _32_[(0u + 15u)];
                        let _e2870 = bitcast<f32>(_e2869);
                        let _e2873 = local[0u];
                        let _e2874 = bitcast<f32>(_e2873);
                        let _e2880 = local[(0u + 1u)];
                        let _e2881 = bitcast<f32>(_e2880);
                        let _e2888 = local[(0u + 2u)];
                        let _e2889 = bitcast<f32>(_e2888);
                        let _e2896 = local[(0u + 3u)];
                        let _e2897 = bitcast<f32>(_e2896);
                        let _e2925 = local[(0u + 4u)];
                        let _e2926 = bitcast<f32>(_e2925);
                        let _e2931 = local[(0u + 5u)];
                        let _e2932 = bitcast<f32>(_e2931);
                        let _e2937 = local[(0u + 6u)];
                        let _e2938 = bitcast<f32>(_e2937);
                        let _e2943 = local[(0u + 7u)];
                        let _e2944 = bitcast<f32>(_e2943);
                        let _e2977 = local[(0u + 8u)];
                        let _e2978 = bitcast<f32>(_e2977);
                        let _e2983 = local[(0u + 9u)];
                        let _e2984 = bitcast<f32>(_e2983);
                        let _e2989 = local[(0u + 10u)];
                        let _e2990 = bitcast<f32>(_e2989);
                        let _e2995 = local[(0u + 11u)];
                        let _e2996 = bitcast<f32>(_e2995);
                        let _e3029 = local[(0u + 12u)];
                        let _e3030 = bitcast<f32>(_e3029);
                        let _e3035 = local[(0u + 13u)];
                        let _e3036 = bitcast<f32>(_e3035);
                        let _e3041 = local[(0u + 14u)];
                        let _e3042 = bitcast<f32>(_e3041);
                        let _e3047 = local[(0u + 15u)];
                        let _e3048 = bitcast<f32>(_e3047);
                        model[0u] = bitcast<u32>(((((_e2780 * _e2874) + (_e2804 * _e2881)) + (_e2828 * _e2889)) + (_e2852 * _e2897)));
                        model[(0u + 1u)] = bitcast<u32>(((((_e2786 * _e2874) + (_e2810 * _e2881)) + (_e2834 * _e2889)) + (_e2858 * _e2897)));
                        model[(0u + 2u)] = bitcast<u32>(((((_e2792 * _e2874) + (_e2816 * _e2881)) + (_e2840 * _e2889)) + (_e2864 * _e2897)));
                        model[(0u + 3u)] = bitcast<u32>(((((_e2798 * _e2874) + (_e2822 * _e2881)) + (_e2846 * _e2889)) + (_e2870 * _e2897)));
                        model[(0u + 4u)] = bitcast<u32>(((((_e2780 * _e2926) + (_e2804 * _e2932)) + (_e2828 * _e2938)) + (_e2852 * _e2944)));
                        model[(0u + 5u)] = bitcast<u32>(((((_e2786 * _e2926) + (_e2810 * _e2932)) + (_e2834 * _e2938)) + (_e2858 * _e2944)));
                        model[(0u + 6u)] = bitcast<u32>(((((_e2792 * _e2926) + (_e2816 * _e2932)) + (_e2840 * _e2938)) + (_e2864 * _e2944)));
                        model[(0u + 7u)] = bitcast<u32>(((((_e2798 * _e2926) + (_e2822 * _e2932)) + (_e2846 * _e2938)) + (_e2870 * _e2944)));
                        model[(0u + 8u)] = bitcast<u32>(((((_e2780 * _e2978) + (_e2804 * _e2984)) + (_e2828 * _e2990)) + (_e2852 * _e2996)));
                        model[(0u + 9u)] = bitcast<u32>(((((_e2786 * _e2978) + (_e2810 * _e2984)) + (_e2834 * _e2990)) + (_e2858 * _e2996)));
                        model[(0u + 10u)] = bitcast<u32>(((((_e2792 * _e2978) + (_e2816 * _e2984)) + (_e2840 * _e2990)) + (_e2864 * _e2996)));
                        model[(0u + 11u)] = bitcast<u32>(((((_e2798 * _e2978) + (_e2822 * _e2984)) + (_e2846 * _e2990)) + (_e2870 * _e2996)));
                        model[(0u + 12u)] = bitcast<u32>(((((_e2780 * _e3030) + (_e2804 * _e3036)) + (_e2828 * _e3042)) + (_e2852 * _e3048)));
                        model[(0u + 13u)] = bitcast<u32>(((((_e2786 * _e3030) + (_e2810 * _e3036)) + (_e2834 * _e3042)) + (_e2858 * _e3048)));
                        model[(0u + 14u)] = bitcast<u32>(((((_e2792 * _e3030) + (_e2816 * _e3036)) + (_e2840 * _e3042)) + (_e2864 * _e3048)));
                        model[(0u + 15u)] = bitcast<u32>(((((_e2798 * _e3030) + (_e2822 * _e3036)) + (_e2846 * _e3042)) + (_e2870 * _e3048)));
                    } else {
                        unnamed[0u] = _e2169;
                        unnamed[(0u + 1u)] = _e2174;
                        unnamed[(0u + 2u)] = _e2179;
                        unnamed[(0u + 3u)] = _e2184;
                        unnamed[(0u + 4u)] = _e2189;
                        unnamed[(0u + 5u)] = _e2194;
                        unnamed[(0u + 6u)] = _e2199;
                        unnamed[(0u + 7u)] = _e2204;
                        unnamed[(0u + 8u)] = _e2209;
                        unnamed[(0u + 9u)] = _e2214;
                        unnamed[(0u + 10u)] = _e2219;
                        unnamed[(0u + 11u)] = _e2224;
                        unnamed[(0u + 12u)] = _e2229;
                        unnamed[(0u + 13u)] = _e2234;
                        unnamed[(0u + 14u)] = _e2239;
                        unnamed[(0u + 15u)] = _e2244;
                        let _e3189 = unnamed[0u];
                        let _e3190 = bitcast<f32>(_e3189);
                        let _e3195 = unnamed[(0u + 1u)];
                        let _e3196 = bitcast<f32>(_e3195);
                        let _e3201 = unnamed[(0u + 2u)];
                        let _e3202 = bitcast<f32>(_e3201);
                        let _e3207 = unnamed[(0u + 3u)];
                        let _e3208 = bitcast<f32>(_e3207);
                        let _e3213 = unnamed[(0u + 4u)];
                        let _e3214 = bitcast<f32>(_e3213);
                        let _e3219 = unnamed[(0u + 5u)];
                        let _e3220 = bitcast<f32>(_e3219);
                        let _e3225 = unnamed[(0u + 6u)];
                        let _e3226 = bitcast<f32>(_e3225);
                        let _e3231 = unnamed[(0u + 7u)];
                        let _e3232 = bitcast<f32>(_e3231);
                        let _e3237 = unnamed[(0u + 8u)];
                        let _e3238 = bitcast<f32>(_e3237);
                        let _e3243 = unnamed[(0u + 9u)];
                        let _e3244 = bitcast<f32>(_e3243);
                        let _e3249 = unnamed[(0u + 10u)];
                        let _e3250 = bitcast<f32>(_e3249);
                        let _e3255 = unnamed[(0u + 11u)];
                        let _e3256 = bitcast<f32>(_e3255);
                        let _e3261 = unnamed[(0u + 12u)];
                        let _e3262 = bitcast<f32>(_e3261);
                        let _e3267 = unnamed[(0u + 13u)];
                        let _e3268 = bitcast<f32>(_e3267);
                        let _e3273 = unnamed[(0u + 14u)];
                        let _e3274 = bitcast<f32>(_e3273);
                        let _e3279 = unnamed[(0u + 15u)];
                        let _e3280 = bitcast<f32>(_e3279);
                        let _e3283 = local[0u];
                        let _e3284 = bitcast<f32>(_e3283);
                        let _e3290 = local[(0u + 1u)];
                        let _e3291 = bitcast<f32>(_e3290);
                        let _e3298 = local[(0u + 2u)];
                        let _e3299 = bitcast<f32>(_e3298);
                        let _e3306 = local[(0u + 3u)];
                        let _e3307 = bitcast<f32>(_e3306);
                        let _e3335 = local[(0u + 4u)];
                        let _e3336 = bitcast<f32>(_e3335);
                        let _e3341 = local[(0u + 5u)];
                        let _e3342 = bitcast<f32>(_e3341);
                        let _e3347 = local[(0u + 6u)];
                        let _e3348 = bitcast<f32>(_e3347);
                        let _e3353 = local[(0u + 7u)];
                        let _e3354 = bitcast<f32>(_e3353);
                        let _e3387 = local[(0u + 8u)];
                        let _e3388 = bitcast<f32>(_e3387);
                        let _e3393 = local[(0u + 9u)];
                        let _e3394 = bitcast<f32>(_e3393);
                        let _e3399 = local[(0u + 10u)];
                        let _e3400 = bitcast<f32>(_e3399);
                        let _e3405 = local[(0u + 11u)];
                        let _e3406 = bitcast<f32>(_e3405);
                        let _e3439 = local[(0u + 12u)];
                        let _e3440 = bitcast<f32>(_e3439);
                        let _e3445 = local[(0u + 13u)];
                        let _e3446 = bitcast<f32>(_e3445);
                        let _e3451 = local[(0u + 14u)];
                        let _e3452 = bitcast<f32>(_e3451);
                        let _e3457 = local[(0u + 15u)];
                        let _e3458 = bitcast<f32>(_e3457);
                        model[0u] = bitcast<u32>(((((_e3190 * _e3284) + (_e3214 * _e3291)) + (_e3238 * _e3299)) + (_e3262 * _e3307)));
                        model[(0u + 1u)] = bitcast<u32>(((((_e3196 * _e3284) + (_e3220 * _e3291)) + (_e3244 * _e3299)) + (_e3268 * _e3307)));
                        model[(0u + 2u)] = bitcast<u32>(((((_e3202 * _e3284) + (_e3226 * _e3291)) + (_e3250 * _e3299)) + (_e3274 * _e3307)));
                        model[(0u + 3u)] = bitcast<u32>(((((_e3208 * _e3284) + (_e3232 * _e3291)) + (_e3256 * _e3299)) + (_e3280 * _e3307)));
                        model[(0u + 4u)] = bitcast<u32>(((((_e3190 * _e3336) + (_e3214 * _e3342)) + (_e3238 * _e3348)) + (_e3262 * _e3354)));
                        model[(0u + 5u)] = bitcast<u32>(((((_e3196 * _e3336) + (_e3220 * _e3342)) + (_e3244 * _e3348)) + (_e3268 * _e3354)));
                        model[(0u + 6u)] = bitcast<u32>(((((_e3202 * _e3336) + (_e3226 * _e3342)) + (_e3250 * _e3348)) + (_e3274 * _e3354)));
                        model[(0u + 7u)] = bitcast<u32>(((((_e3208 * _e3336) + (_e3232 * _e3342)) + (_e3256 * _e3348)) + (_e3280 * _e3354)));
                        model[(0u + 8u)] = bitcast<u32>(((((_e3190 * _e3388) + (_e3214 * _e3394)) + (_e3238 * _e3400)) + (_e3262 * _e3406)));
                        model[(0u + 9u)] = bitcast<u32>(((((_e3196 * _e3388) + (_e3220 * _e3394)) + (_e3244 * _e3400)) + (_e3268 * _e3406)));
                        model[(0u + 10u)] = bitcast<u32>(((((_e3202 * _e3388) + (_e3226 * _e3394)) + (_e3250 * _e3400)) + (_e3274 * _e3406)));
                        model[(0u + 11u)] = bitcast<u32>(((((_e3208 * _e3388) + (_e3232 * _e3394)) + (_e3256 * _e3400)) + (_e3280 * _e3406)));
                        model[(0u + 12u)] = bitcast<u32>(((((_e3190 * _e3440) + (_e3214 * _e3446)) + (_e3238 * _e3452)) + (_e3262 * _e3458)));
                        model[(0u + 13u)] = bitcast<u32>(((((_e3196 * _e3440) + (_e3220 * _e3446)) + (_e3244 * _e3452)) + (_e3268 * _e3458)));
                        model[(0u + 14u)] = bitcast<u32>(((((_e3202 * _e3440) + (_e3226 * _e3446)) + (_e3250 * _e3452)) + (_e3274 * _e3458)));
                        model[(0u + 15u)] = bitcast<u32>(((((_e3208 * _e3440) + (_e3232 * _e3446)) + (_e3256 * _e3452)) + (_e3280 * _e3458)));
                    }
                    let _e3567 = model[(0u + 3u)];
                    let _e3570 = model[(0u + 2u)];
                    let _e3573 = model[(0u + 1u)];
                    let _e3576 = model[0u];
                    let _e3579 = model[(0u + 15u)];
                    let _e3582 = model[(0u + 14u)];
                    let _e3585 = model[(0u + 13u)];
                    let _e3588 = model[(0u + 12u)];
                    let _e3591 = model[(0u + 11u)];
                    let _e3594 = model[(0u + 10u)];
                    let _e3597 = model[(0u + 9u)];
                    let _e3600 = model[(0u + 8u)];
                    let _e3603 = model[(0u + 7u)];
                    let _e3606 = model[(0u + 6u)];
                    let _e3609 = model[(0u + 5u)];
                    let _e3612 = model[(0u + 4u)];
                    let _e3615 = ((_e2510 << 5u) + _e2506);
                    storage_0_5_[_e3615] = _e3576;
                    storage_0_5_[(_e3615 | 1u)] = _e3573;
                    storage_0_5_[(_e3615 | 2u)] = _e3570;
                    storage_0_5_[(_e3615 | 3u)] = _e3567;
                    storage_0_5_[(_e3615 | 4u)] = _e3612;
                    storage_0_5_[(_e3615 | 5u)] = _e3609;
                    storage_0_5_[(_e3615 | 6u)] = _e3606;
                    storage_0_5_[(_e3615 | 7u)] = _e3603;
                    storage_0_5_[(_e3615 | 8u)] = _e3600;
                    storage_0_5_[(_e3615 | 9u)] = _e3597;
                    storage_0_5_[(_e3615 | 10u)] = _e3594;
                    storage_0_5_[(_e3615 | 11u)] = _e3591;
                    storage_0_5_[(_e3615 | 12u)] = _e3588;
                    storage_0_5_[(_e3615 | 13u)] = _e3585;
                    storage_0_5_[(_e3615 | 14u)] = _e3582;
                    storage_0_5_[(_e3615 | 15u)] = _e3579;
                    let _e3679 = (_e2510 + 1u);
                    if (_e3679 == _e53) {
                        joint_u002e_sroa_u002e_0_ = 0u;
                        break;
                    } else {
                        joint_u002e_sroa_u002e_0_1 = _e3679;
                        continue;
                    }
                }
                loop {
                    let _e3695 = joint_u002e_sroa_u002e_0_;
                    let _e3698 = ((_e3695 << 5u) + _e2506);
                    let _e3701 = storage_0_5_[_e3698];
                    let _e3703 = (_e3698 | 1u);
                    let _e3706 = storage_0_5_[_e3703];
                    let _e3708 = (_e3698 | 2u);
                    let _e3711 = storage_0_5_[_e3708];
                    let _e3713 = (_e3698 | 3u);
                    let _e3716 = storage_0_5_[_e3713];
                    let _e3718 = (_e3698 | 4u);
                    let _e3721 = storage_0_5_[_e3718];
                    let _e3723 = (_e3698 | 5u);
                    let _e3726 = storage_0_5_[_e3723];
                    let _e3728 = (_e3698 | 6u);
                    let _e3731 = storage_0_5_[_e3728];
                    let _e3733 = (_e3698 | 7u);
                    let _e3736 = storage_0_5_[_e3733];
                    let _e3738 = (_e3698 | 8u);
                    let _e3741 = storage_0_5_[_e3738];
                    let _e3743 = (_e3698 | 9u);
                    let _e3746 = storage_0_5_[_e3743];
                    let _e3748 = (_e3698 | 10u);
                    let _e3751 = storage_0_5_[_e3748];
                    let _e3753 = (_e3698 | 11u);
                    let _e3756 = storage_0_5_[_e3753];
                    let _e3758 = (_e3698 | 12u);
                    let _e3761 = storage_0_5_[_e3758];
                    let _e3763 = (_e3698 | 13u);
                    let _e3766 = storage_0_5_[_e3763];
                    let _e3768 = (_e3698 | 14u);
                    let _e3771 = storage_0_5_[_e3768];
                    let _e3773 = (_e3698 | 15u);
                    let _e3776 = storage_0_5_[_e3773];
                    model1_[0u] = _e3701;
                    model1_[(0u + 1u)] = _e3706;
                    model1_[(0u + 2u)] = _e3711;
                    model1_[(0u + 3u)] = _e3716;
                    model1_[(0u + 4u)] = _e3721;
                    model1_[(0u + 5u)] = _e3726;
                    model1_[(0u + 6u)] = _e3731;
                    model1_[(0u + 7u)] = _e3736;
                    model1_[(0u + 8u)] = _e3741;
                    model1_[(0u + 9u)] = _e3746;
                    model1_[(0u + 10u)] = _e3751;
                    model1_[(0u + 11u)] = _e3756;
                    model1_[(0u + 12u)] = _e3761;
                    model1_[(0u + 13u)] = _e3766;
                    model1_[(0u + 14u)] = _e3771;
                    model1_[(0u + 15u)] = _e3776;
                    let _e3811 = ((_e3695 * 20u) + _e33);
                    let _e3816 = storage_0_2_[(_e3811 + 4u)];
                    let _e3821 = storage_0_2_[(_e3811 + 5u)];
                    let _e3826 = storage_0_2_[(_e3811 + 6u)];
                    let _e3831 = storage_0_2_[(_e3811 + 7u)];
                    let _e3836 = storage_0_2_[(_e3811 + 8u)];
                    let _e3841 = storage_0_2_[(_e3811 + 9u)];
                    let _e3846 = storage_0_2_[(_e3811 + 10u)];
                    let _e3851 = storage_0_2_[(_e3811 + 11u)];
                    let _e3856 = storage_0_2_[(_e3811 + 12u)];
                    let _e3861 = storage_0_2_[(_e3811 + 13u)];
                    let _e3866 = storage_0_2_[(_e3811 + 14u)];
                    let _e3871 = storage_0_2_[(_e3811 + 15u)];
                    let _e3876 = storage_0_2_[(_e3811 + 16u)];
                    let _e3881 = storage_0_2_[(_e3811 + 17u)];
                    let _e3886 = storage_0_2_[(_e3811 + 18u)];
                    let _e3891 = storage_0_2_[(_e3811 + 19u)];
                    inverse_bind[0u] = _e3816;
                    inverse_bind[(0u + 1u)] = _e3821;
                    inverse_bind[(0u + 2u)] = _e3826;
                    inverse_bind[(0u + 3u)] = _e3831;
                    inverse_bind[(0u + 4u)] = _e3836;
                    inverse_bind[(0u + 5u)] = _e3841;
                    inverse_bind[(0u + 6u)] = _e3846;
                    inverse_bind[(0u + 7u)] = _e3851;
                    inverse_bind[(0u + 8u)] = _e3856;
                    inverse_bind[(0u + 9u)] = _e3861;
                    inverse_bind[(0u + 10u)] = _e3866;
                    inverse_bind[(0u + 11u)] = _e3871;
                    inverse_bind[(0u + 12u)] = _e3876;
                    inverse_bind[(0u + 13u)] = _e3881;
                    inverse_bind[(0u + 14u)] = _e3886;
                    inverse_bind[(0u + 15u)] = _e3891;
                    let _e3926 = model1_[0u];
                    let _e3927 = bitcast<f32>(_e3926);
                    let _e3932 = model1_[(0u + 1u)];
                    let _e3933 = bitcast<f32>(_e3932);
                    let _e3938 = model1_[(0u + 2u)];
                    let _e3939 = bitcast<f32>(_e3938);
                    let _e3944 = model1_[(0u + 3u)];
                    let _e3945 = bitcast<f32>(_e3944);
                    let _e3950 = model1_[(0u + 4u)];
                    let _e3951 = bitcast<f32>(_e3950);
                    let _e3956 = model1_[(0u + 5u)];
                    let _e3957 = bitcast<f32>(_e3956);
                    let _e3962 = model1_[(0u + 6u)];
                    let _e3963 = bitcast<f32>(_e3962);
                    let _e3968 = model1_[(0u + 7u)];
                    let _e3969 = bitcast<f32>(_e3968);
                    let _e3974 = model1_[(0u + 8u)];
                    let _e3975 = bitcast<f32>(_e3974);
                    let _e3980 = model1_[(0u + 9u)];
                    let _e3981 = bitcast<f32>(_e3980);
                    let _e3986 = model1_[(0u + 10u)];
                    let _e3987 = bitcast<f32>(_e3986);
                    let _e3992 = model1_[(0u + 11u)];
                    let _e3993 = bitcast<f32>(_e3992);
                    let _e3998 = model1_[(0u + 12u)];
                    let _e3999 = bitcast<f32>(_e3998);
                    let _e4004 = model1_[(0u + 13u)];
                    let _e4005 = bitcast<f32>(_e4004);
                    let _e4010 = model1_[(0u + 14u)];
                    let _e4011 = bitcast<f32>(_e4010);
                    let _e4016 = model1_[(0u + 15u)];
                    let _e4017 = bitcast<f32>(_e4016);
                    let _e4020 = inverse_bind[0u];
                    let _e4021 = bitcast<f32>(_e4020);
                    let _e4027 = inverse_bind[(0u + 1u)];
                    let _e4028 = bitcast<f32>(_e4027);
                    let _e4035 = inverse_bind[(0u + 2u)];
                    let _e4036 = bitcast<f32>(_e4035);
                    let _e4043 = inverse_bind[(0u + 3u)];
                    let _e4044 = bitcast<f32>(_e4043);
                    let _e4072 = inverse_bind[(0u + 4u)];
                    let _e4073 = bitcast<f32>(_e4072);
                    let _e4078 = inverse_bind[(0u + 5u)];
                    let _e4079 = bitcast<f32>(_e4078);
                    let _e4084 = inverse_bind[(0u + 6u)];
                    let _e4085 = bitcast<f32>(_e4084);
                    let _e4090 = inverse_bind[(0u + 7u)];
                    let _e4091 = bitcast<f32>(_e4090);
                    let _e4124 = inverse_bind[(0u + 8u)];
                    let _e4125 = bitcast<f32>(_e4124);
                    let _e4130 = inverse_bind[(0u + 9u)];
                    let _e4131 = bitcast<f32>(_e4130);
                    let _e4136 = inverse_bind[(0u + 10u)];
                    let _e4137 = bitcast<f32>(_e4136);
                    let _e4142 = inverse_bind[(0u + 11u)];
                    let _e4143 = bitcast<f32>(_e4142);
                    let _e4176 = inverse_bind[(0u + 12u)];
                    let _e4177 = bitcast<f32>(_e4176);
                    let _e4182 = inverse_bind[(0u + 13u)];
                    let _e4183 = bitcast<f32>(_e4182);
                    let _e4188 = inverse_bind[(0u + 14u)];
                    let _e4189 = bitcast<f32>(_e4188);
                    let _e4194 = inverse_bind[(0u + 15u)];
                    let _e4195 = bitcast<f32>(_e4194);
                    skin[0u] = bitcast<u32>(((((_e3927 * _e4021) + (_e3951 * _e4028)) + (_e3975 * _e4036)) + (_e3999 * _e4044)));
                    skin[(0u + 1u)] = bitcast<u32>(((((_e3933 * _e4021) + (_e3957 * _e4028)) + (_e3981 * _e4036)) + (_e4005 * _e4044)));
                    skin[(0u + 2u)] = bitcast<u32>(((((_e3939 * _e4021) + (_e3963 * _e4028)) + (_e3987 * _e4036)) + (_e4011 * _e4044)));
                    skin[(0u + 3u)] = bitcast<u32>(((((_e3945 * _e4021) + (_e3969 * _e4028)) + (_e3993 * _e4036)) + (_e4017 * _e4044)));
                    skin[(0u + 4u)] = bitcast<u32>(((((_e3927 * _e4073) + (_e3951 * _e4079)) + (_e3975 * _e4085)) + (_e3999 * _e4091)));
                    skin[(0u + 5u)] = bitcast<u32>(((((_e3933 * _e4073) + (_e3957 * _e4079)) + (_e3981 * _e4085)) + (_e4005 * _e4091)));
                    skin[(0u + 6u)] = bitcast<u32>(((((_e3939 * _e4073) + (_e3963 * _e4079)) + (_e3987 * _e4085)) + (_e4011 * _e4091)));
                    skin[(0u + 7u)] = bitcast<u32>(((((_e3945 * _e4073) + (_e3969 * _e4079)) + (_e3993 * _e4085)) + (_e4017 * _e4091)));
                    skin[(0u + 8u)] = bitcast<u32>(((((_e3927 * _e4125) + (_e3951 * _e4131)) + (_e3975 * _e4137)) + (_e3999 * _e4143)));
                    skin[(0u + 9u)] = bitcast<u32>(((((_e3933 * _e4125) + (_e3957 * _e4131)) + (_e3981 * _e4137)) + (_e4005 * _e4143)));
                    skin[(0u + 10u)] = bitcast<u32>(((((_e3939 * _e4125) + (_e3963 * _e4131)) + (_e3987 * _e4137)) + (_e4011 * _e4143)));
                    skin[(0u + 11u)] = bitcast<u32>(((((_e3945 * _e4125) + (_e3969 * _e4131)) + (_e3993 * _e4137)) + (_e4017 * _e4143)));
                    skin[(0u + 12u)] = bitcast<u32>(((((_e3927 * _e4177) + (_e3951 * _e4183)) + (_e3975 * _e4189)) + (_e3999 * _e4195)));
                    skin[(0u + 13u)] = bitcast<u32>(((((_e3933 * _e4177) + (_e3957 * _e4183)) + (_e3981 * _e4189)) + (_e4005 * _e4195)));
                    skin[(0u + 14u)] = bitcast<u32>(((((_e3939 * _e4177) + (_e3963 * _e4183)) + (_e3987 * _e4189)) + (_e4011 * _e4195)));
                    skin[(0u + 15u)] = bitcast<u32>(((((_e3945 * _e4177) + (_e3969 * _e4183)) + (_e3993 * _e4189)) + (_e4017 * _e4195)));
                    let _e4304 = skin[(0u + 15u)];
                    let _e4307 = skin[(0u + 14u)];
                    let _e4310 = skin[(0u + 13u)];
                    let _e4313 = skin[(0u + 12u)];
                    let _e4316 = skin[(0u + 11u)];
                    let _e4319 = skin[(0u + 10u)];
                    let _e4322 = skin[(0u + 9u)];
                    let _e4325 = skin[(0u + 8u)];
                    let _e4328 = skin[(0u + 7u)];
                    let _e4331 = skin[(0u + 6u)];
                    let _e4334 = skin[(0u + 5u)];
                    let _e4337 = skin[(0u + 4u)];
                    let _e4340 = skin[(0u + 3u)];
                    let _e4343 = skin[(0u + 2u)];
                    let _e4346 = skin[(0u + 1u)];
                    let _e4349 = skin[0u];
                    storage_0_5_[_e3698] = _e4349;
                    storage_0_5_[_e3703] = _e4346;
                    storage_0_5_[_e3708] = _e4343;
                    storage_0_5_[_e3713] = _e4340;
                    storage_0_5_[_e3718] = _e4337;
                    storage_0_5_[_e3723] = _e4334;
                    storage_0_5_[_e3728] = _e4331;
                    storage_0_5_[_e3733] = _e4328;
                    storage_0_5_[_e3738] = _e4325;
                    storage_0_5_[_e3743] = _e4322;
                    storage_0_5_[_e3748] = _e4319;
                    storage_0_5_[_e3753] = _e4316;
                    storage_0_5_[_e3758] = _e4313;
                    storage_0_5_[_e3763] = _e4310;
                    storage_0_5_[_e3768] = _e4307;
                    storage_0_5_[_e3773] = _e4304;
                    let _e4384 = skin[0u];
                    let _e4385 = bitcast<f32>(_e4384);
                    let _e4390 = skin[(0u + 1u)];
                    let _e4391 = bitcast<f32>(_e4390);
                    let _e4396 = skin[(0u + 2u)];
                    let _e4397 = bitcast<f32>(_e4396);
                    let _e4402 = skin[(0u + 4u)];
                    let _e4403 = bitcast<f32>(_e4402);
                    let _e4408 = skin[(0u + 5u)];
                    let _e4409 = bitcast<f32>(_e4408);
                    let _e4414 = skin[(0u + 6u)];
                    let _e4415 = bitcast<f32>(_e4414);
                    let _e4420 = skin[(0u + 8u)];
                    let _e4421 = bitcast<f32>(_e4420);
                    let _e4426 = skin[(0u + 9u)];
                    let _e4427 = bitcast<f32>(_e4426);
                    let _e4432 = skin[(0u + 10u)];
                    let _e4433 = bitcast<f32>(_e4432);
                    let _e4448 = dot(vec3<f32>(cross(vec3<f32>(_e4385, _e4391, _e4397), vec3<f32>(_e4403, _e4409, _e4415)).x, cross(vec3<f32>(_e4385, _e4391, _e4397), vec3<f32>(_e4403, _e4409, _e4415)).y, cross(vec3<f32>(_e4385, _e4391, _e4397), vec3<f32>(_e4403, _e4409, _e4415)).z), vec3<f32>(_e4421, _e4427, _e4433));
                    let _e4461 = select((1f / _e4448), 0f, (!((abs(_e4448) <= 3.4028235e38f)) | !((abs(_e4448) >= 0.000000000001f))));
                    if (_e4461 == 0f) {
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
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e4385, _e4391, _e4397), vec3<f32>(_e4403, _e4409, _e4415)).z * _e4461);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e4385, _e4391, _e4397), vec3<f32>(_e4403, _e4409, _e4415)).y * _e4461);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e4385, _e4391, _e4397), vec3<f32>(_e4403, _e4409, _e4415)).x * _e4461);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_ = (_e4461 * cross(vec3<f32>(_e4421, _e4427, _e4433), vec3<f32>(_e4385, _e4391, _e4397)).z);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_ = (_e4461 * cross(vec3<f32>(_e4421, _e4427, _e4433), vec3<f32>(_e4385, _e4391, _e4397)).y);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_ = (_e4461 * cross(vec3<f32>(_e4421, _e4427, _e4433), vec3<f32>(_e4385, _e4391, _e4397)).x);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_ = (_e4461 * cross(vec3<f32>(_e4403, _e4409, _e4415), vec3<f32>(_e4421, _e4427, _e4433)).z);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e4403, _e4409, _e4415), vec3<f32>(_e4421, _e4427, _e4433)).y * _e4461);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e4403, _e4409, _e4415), vec3<f32>(_e4421, _e4427, _e4433)).x * _e4461);
                    }
                    let _e4525 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_;
                    let _e4527 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_;
                    let _e4529 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_;
                    let _e4531 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_;
                    let _e4533 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_;
                    let _e4535 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_;
                    let _e4537 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_;
                    let _e4539 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_;
                    let _e4541 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_;
                    _54_[0u] = bitcast<u32>(_e4541);
                    _54_[(0u + 1u)] = bitcast<u32>(_e4539);
                    _54_[(0u + 2u)] = bitcast<u32>(_e4537);
                    _54_[(0u + 3u)] = bitcast<u32>(0f);
                    _54_[(0u + 4u)] = bitcast<u32>(_e4535);
                    _54_[(0u + 5u)] = bitcast<u32>(_e4533);
                    _54_[(0u + 6u)] = bitcast<u32>(_e4531);
                    _54_[(0u + 7u)] = bitcast<u32>(0f);
                    _54_[(0u + 8u)] = bitcast<u32>(_e4529);
                    _54_[(0u + 9u)] = bitcast<u32>(_e4527);
                    _54_[(0u + 10u)] = bitcast<u32>(_e4525);
                    let _e4598 = (0u + 11u);
                    _54_[_e4598] = 0u;
                    _54_[(_e4598 + 1u)] = 0u;
                    _54_[(_e4598 + 2u)] = 0u;
                    _54_[(_e4598 + 3u)] = 0u;
                    _54_[(0u + 15u)] = bitcast<u32>(1f);
                    let _e4622 = _54_[(0u + 3u)];
                    let _e4625 = _54_[(0u + 2u)];
                    let _e4628 = _54_[(0u + 1u)];
                    let _e4631 = _54_[0u];
                    let _e4634 = _54_[(0u + 15u)];
                    let _e4637 = _54_[(0u + 14u)];
                    let _e4640 = _54_[(0u + 13u)];
                    let _e4643 = _54_[(0u + 12u)];
                    let _e4646 = _54_[(0u + 11u)];
                    let _e4649 = _54_[(0u + 10u)];
                    let _e4652 = _54_[(0u + 9u)];
                    let _e4655 = _54_[(0u + 8u)];
                    let _e4658 = _54_[(0u + 7u)];
                    let _e4661 = _54_[(0u + 6u)];
                    let _e4664 = _54_[(0u + 5u)];
                    let _e4667 = _54_[(0u + 4u)];
                    storage_0_5_[(_e3698 | 16u)] = _e4631;
                    storage_0_5_[(_e3698 | 17u)] = _e4628;
                    storage_0_5_[(_e3698 | 18u)] = _e4625;
                    storage_0_5_[(_e3698 | 19u)] = _e4622;
                    storage_0_5_[(_e3698 | 20u)] = _e4667;
                    storage_0_5_[(_e3698 | 21u)] = _e4664;
                    storage_0_5_[(_e3698 | 22u)] = _e4661;
                    storage_0_5_[(_e3698 | 23u)] = _e4658;
                    storage_0_5_[(_e3698 | 24u)] = _e4655;
                    storage_0_5_[(_e3698 | 25u)] = _e4652;
                    storage_0_5_[(_e3698 | 26u)] = _e4649;
                    storage_0_5_[(_e3698 | 27u)] = _e4646;
                    storage_0_5_[(_e3698 | 28u)] = _e4643;
                    storage_0_5_[(_e3698 | 29u)] = _e4640;
                    storage_0_5_[(_e3698 | 30u)] = _e4637;
                    storage_0_5_[(_e3698 | 31u)] = _e4634;
                    let _e4733 = (_e3695 + 1u);
                    if (_e4733 == _e53) {
                        break;
                    } else {
                        joint_u002e_sroa_u002e_0_ = _e4733;
                        continue;
                    }
                }
            }
            let _e4737 = (_e2500 + 1u);
            if (_e4737 == _e2254) {
                break;
            } else {
                slot_index_u002e_sroa_u002e_0_ = _e4737;
                continue;
            }
        }
    }
    return;
}
