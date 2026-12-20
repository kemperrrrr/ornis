@group(0) @binding(2)
var<storage> storage_0_2_: array<u32>;
@group(0) @binding(4)
var<storage, read_write> storage_0_4_: array<u32>;
@group(0) @binding(0)
var<storage> storage_0_0_: array<u32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<u32>;
@group(0) @binding(3)
var<storage> storage_0_3_: array<u32>;
@group(0) @binding(6)
var<storage> storage_0_6_: array<u32>;
@group(0) @binding(5)
var<storage, read_write> storage_0_5_: array<u32>;

fn _RNvNtCs_12ornis_gpu_ik6solver13triangle_area(unnamed_5: f32, unnamed_6: f32, unnamed_7: f32) -> f32 {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e3 = (unnamed_5 < unnamed_6);
    let _e4 = select(unnamed_6, unnamed_5, _e3);
    let _e5 = select(unnamed_5, unnamed_6, _e3);
    let _e6 = (_e5 < unnamed_7);
    let _e7 = select(unnamed_7, _e5, _e6);
    let _e8 = select(_e5, unnamed_7, _e6);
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
    var joint_u002e_sroa_u002e_0_3: u32;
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
    joint_u002e_sroa_u002e_0_3 = 0u;
    loop {
        let _e25 = joint_u002e_sroa_u002e_0_3;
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
            joint_u002e_sroa_u002e_0_3 = _e329;
            continue;
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var _0_u002e_sroa_u002e_0_u002e_1_: u32;
    var _0_u002e_sroa_u002e_0_u002e_1_u002e_ph: u32;
    var _14_: array<u32, 3>;
    var _23_: array<u32, 3>;
    var _25_: array<u32, 3>;
    var _25_1: array<u32, 3>;
    var _29_: array<u32, 4>;
    var _32_: array<u32, 16>;
    var _32_1: array<u32, 4>;
    var _42_: array<u32, 3>;
    var _43_: array<u32, 4>;
    var _54_: array<u32, 16>;
    var _68_: array<u32, 4>;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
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
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_10_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_9_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_delta: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var aim: array<u32, 3>;
    var axis1_u002e_sroa_u002e_0_u002e_0_: f32;
    var axis1_u002e_sroa_u002e_0_u002e_0_1: f32;
    var axis1_u002e_sroa_u002e_10_u002e_0_: f32;
    var axis1_u002e_sroa_u002e_10_u002e_0_1: f32;
    var axis1_u002e_sroa_u002e_12_u002e_0_: f32;
    var axis1_u002e_sroa_u002e_8_u002e_0_: f32;
    var axis_u002e_sroa_u002e_0_u002e_0_: f32;
    var axis_u002e_sroa_u002e_12_u002e_0_: f32;
    var axis_u002e_sroa_u002e_9_u002e_0_: f32;
    var boundary: array<u32, 3>;
    var current: array<u32, 4>;
    var current_1: array<u32, 3>;
    var current_u002e_sroa_u002e_0_u002e_0_: f32;
    var current_u002e_sroa_u002e_11_u002e_0_: f32;
    var current_u002e_sroa_u002e_9_u002e_0_: f32;
    var cursor_u002e_sroa_u002e_0_: u32;
    var cursor_u002e_sroa_u002e_0_u002e_014_: u32;
    var cursor_u002e_sroa_u002e_0_u002e_024_: u32;
    var cursor_u002e_sroa_u002e_0_u002e_1_: u32;
    var cursor_u002e_sroa_u002e_0_u002e_1_1: u32;
    var direction_u002e_sroa_u002e_0_u002e_0_: f32;
    var direction_u002e_sroa_u002e_10_u002e_0_: f32;
    var direction_u002e_sroa_u002e_7_u002e_0_: f32;
    var exit_id: u32;
    var index_u002e_sroa_u002e_0_: u32;
    var index_u002e_sroa_u002e_0_u002e_089_: u32;
    var inverse_bind: array<u32, 16>;
    var iteration_u002e_sroa_u002e_0_: u32;
    var iteration_u002e_sroa_u002e_0_u002e_1_: u32;
    var joint_u002e_sroa_u002e_0_: u32;
    var joint_u002e_sroa_u002e_0_1: u32;
    var joint_u002e_sroa_u002e_0_2: u32;
    var joint_u002e_sroa_u002e_0_u002e_010_: u32;
    var local: array<u32, 16>;
    var local_1: array<u32, 4>;
    var mid_local: array<u32, 4>;
    var mid_value: array<u32, 4>;
    var model: array<u32, 16>;
    var model1_: array<u32, 16>;
    var moved_u002e_sroa_u002e_0_: u32;
    var moved_u002e_sroa_u002e_0_u002e_026_: u32;
    var moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: u32;
    var moved_u002e_sroa_u002e_0_u002e_1_: u32;
    var offset: array<u32, 3>;
    var original: array<u32, 4>;
    var out_u002e_0_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_moved_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_total_u002e_sroa_u002e_0_u002e_2_: f32;
    var out_u002e_total_u002e_sroa_u002e_4_u002e_2_: f32;
    var out_u002e_total_u002e_sroa_u002e_6_u002e_2_: f32;
    var out_u002e_weight_sum_u002e_sroa_u002e_0_u002e_2_: f32;
    var perpendicular_u002e_sroa_u002e_0_u002e_0_: f32;
    var perpendicular_u002e_sroa_u002e_7_u002e_0_: f32;
    var perpendicular_u002e_sroa_u002e_9_u002e_0_: f32;
    var pole: array<u32, 3>;
    var root_local: array<u32, 4>;
    var root_value: array<u32, 4>;
    var shift: array<u32, 3>;
    var skin: array<u32, 16>;
    var slot_index_u002e_sroa_u002e_0_: u32;
    var solved: array<u32, 4>;
    var solved_1: array<u32, 4>;
    var solved_mid: array<u32, 4>;
    var solved_root: array<u32, 4>;
    var step_u002e_sroa_u002e_0_: u32;
    var step_u002e_sroa_u002e_0_u002e_013_: u32;
    var step_u002e_sroa_u002e_0_u002e_022_: u32;
    var sw_u002e_sroa_u002e_0_u002e_0_: f32;
    var sx_u002e_sroa_u002e_0_u002e_0_: f32;
    var sy_u002e_sroa_u002e_0_u002e_0_: f32;
    var sz_u002e_sroa_u002e_0_u002e_0_: f32;
    var to_target: array<u32, 3>;
    var to_tip: array<u32, 3>;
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
    var tw_u002e_sroa_u002e_0_u002e_0_: f32;
    var tx_u002e_sroa_u002e_0_u002e_0_: f32;
    var ty_u002e_sroa_u002e_0_u002e_0_: f32;
    var tz_u002e_sroa_u002e_0_u002e_0_: f32;
    var unnamed: array<u32, 16>;
    var unnamed_1: array<u32, 3>;
    var unnamed_2: array<u32, 3>;
    var unnamed_3: array<u32, 4>;
    var unnamed_4: array<u32, 3>;
    var value: array<u32, 4>;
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
    let _e52 = (global_invocation_id.x << 5u);
    let _e57 = storage_0_0_[(_e52 | 16u)];
    let _e62 = storage_0_0_[(_e52 | 17u)];
    let _e67 = storage_0_0_[(_e52 | 18u)];
    let _e72 = storage_0_0_[(_e52 | 19u)];
    let _e77 = storage_0_0_[(_e52 | 20u)];
    let _e82 = storage_0_0_[(_e52 | 21u)];
    let _e84 = (_e82 == 0u);
    if _e84 {
    } else {
        joint_u002e_sroa_u002e_0_u002e_010_ = 0u;
        loop {
            let _e88 = joint_u002e_sroa_u002e_0_u002e_010_;
            let _e91 = ((_e88 * 36u) + _e67);
            let _e94 = ((_e88 * 12u) + _e57);
            let _e97 = storage_0_1_[_e94];
            storage_0_4_[_e91] = _e97;
            let _e106 = storage_0_1_[(_e94 + 1u)];
            storage_0_4_[(_e91 + 1u)] = _e106;
            let _e115 = storage_0_1_[(_e94 + 2u)];
            storage_0_4_[(_e91 + 2u)] = _e115;
            let _e124 = storage_0_1_[(_e94 + 3u)];
            storage_0_4_[(_e91 + 3u)] = _e124;
            let _e133 = storage_0_1_[(_e94 + 4u)];
            storage_0_4_[(_e91 + 4u)] = _e133;
            let _e142 = storage_0_1_[(_e94 + 5u)];
            storage_0_4_[(_e91 + 5u)] = _e142;
            let _e151 = storage_0_1_[(_e94 + 6u)];
            storage_0_4_[(_e91 + 6u)] = _e151;
            let _e160 = storage_0_1_[(_e94 + 7u)];
            storage_0_4_[(_e91 + 7u)] = _e160;
            let _e169 = storage_0_1_[(_e94 + 8u)];
            storage_0_4_[(_e91 + 8u)] = _e169;
            let _e178 = storage_0_1_[(_e94 + 9u)];
            storage_0_4_[(_e91 + 9u)] = _e178;
            let _e187 = storage_0_1_[(_e94 + 10u)];
            storage_0_4_[(_e91 + 10u)] = _e187;
            let _e196 = storage_0_1_[(_e94 + 11u)];
            storage_0_4_[(_e91 + 11u)] = _e196;
            let _e200 = (_e88 + 1u);
            if (_e200 == _e82) {
                break;
            } else {
                joint_u002e_sroa_u002e_0_u002e_010_ = _e200;
                continue;
            }
        }
    }
    let _e207 = storage_0_0_[(_e52 | 24u)];
    if (_e207 == 0u) {
    } else {
        let _e214 = storage_0_0_[(_e52 | 23u)];
        let _e219 = storage_0_0_[(_e52 | 25u)];
        let _e220 = bitcast<f32>(_e219);
        if ((_e214 >= _e82) | (_e220 <= 0f)) {
        } else {
            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e67, _e62, _e82);
            if (_e77 == 0u) {
                total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = 0f;
                total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa = 0f;
                total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
            } else {
                let _e241 = ((_e82 * 36u) + _e67);
                weight_sum_u002e_sroa_u002e_0_u002e_090_ = 0f;
                index_u002e_sroa_u002e_0_u002e_089_ = 0u;
                total_u002e_sroa_u002e_0_u002e_088_ = 0f;
                total_u002e_sroa_u002e_4_u002e_087_ = 0f;
                total_u002e_sroa_u002e_6_u002e_086_ = 0f;
                loop {
                    let _e261 = weight_sum_u002e_sroa_u002e_0_u002e_090_;
                    let _e263 = index_u002e_sroa_u002e_0_u002e_089_;
                    let _e265 = total_u002e_sroa_u002e_0_u002e_088_;
                    let _e267 = total_u002e_sroa_u002e_4_u002e_087_;
                    let _e269 = total_u002e_sroa_u002e_6_u002e_086_;
                    let _e272 = ((_e263 << 4u) + _e72);
                    let _e275 = storage_0_3_[_e272];
                    if (_e275 == 0u) {
                        let _e282 = storage_0_3_[(_e272 + 12u)];
                        let _e283 = bitcast<f32>(_e282);
                        if !((_e283 <= 0f)) {
                            let _e291 = storage_0_3_[(_e272 + 1u)];
                            let _e296 = storage_0_3_[(_e272 + 2u)];
                            let _e301 = storage_0_3_[(_e272 + 3u)];
                            triple[0u] = _e291;
                            triple[(0u + 1u)] = _e296;
                            triple[(0u + 2u)] = _e301;
                            let _e309 = (_e272 + 4u);
                            let _e312 = storage_0_3_[_e309];
                            let _e314 = (_e272 + 5u);
                            let _e317 = storage_0_3_[_e314];
                            let _e319 = (_e272 + 6u);
                            let _e322 = storage_0_3_[_e319];
                            _23_[0u] = _e312;
                            _23_[(0u + 1u)] = _e317;
                            _23_[(0u + 2u)] = _e322;
                            let _e333 = storage_0_3_[(_e272 + 8u)];
                            let _e338 = storage_0_3_[(_e272 + 9u)];
                            let _e343 = storage_0_3_[(_e272 + 10u)];
                            _25_1[0u] = _e333;
                            _25_1[(0u + 1u)] = _e338;
                            _25_1[(0u + 2u)] = _e343;
                            let _e366 = triple[0u];
                            let _e371 = triple[(0u + 1u)];
                            let _e376 = triple[(0u + 2u)];
                            if (((_e366 >= _e82) | (_e371 >= _e82)) | (_e376 >= _e82)) {
                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                            } else {
                                let _e386 = _23_[0u];
                                let _e387 = bitcast<f32>(_e386);
                                if !((abs(_e387) <= 3.4028235e38f)) {
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                } else {
                                    let _e398 = _23_[(0u + 1u)];
                                    let _e399 = bitcast<f32>(_e398);
                                    if !((abs(_e399) <= 3.4028235e38f)) {
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                    } else {
                                        let _e410 = _23_[(0u + 2u)];
                                        let _e411 = bitcast<f32>(_e410);
                                        if ((_e283 <= 0f) | !((abs(_e411) <= 3.4028235e38f))) {
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                        } else {
                                            let _e426 = storage_0_2_[((_e376 * 20u) + _e62)];
                                            if (_e426 < _e82) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_ = 0u;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_ = 0u;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_cursor_u002e_sroa_u002e_0_ = _e426;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_step_u002e_sroa_u002e_0_ = 0u;
                                                loop {
                                                    let _e436 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_;
                                                    let _e438 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_;
                                                    let _e440 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_cursor_u002e_sroa_u002e_0_;
                                                    let _e442 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_step_u002e_sroa_u002e_0_;
                                                    let _e444 = (_e440 == _e366);
                                                    if (_e440 == _e371) {
                                                        if _e444 {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e438;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                        }
                                                    } else {
                                                        if _e444 {
                                                            if (_e436 == 1u) {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e438;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 0u;
                                                            }
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e438;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = _e436;
                                                        }
                                                    }
                                                    let _e464 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e464;
                                                    let _e467 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_;
                                                    let _e473 = storage_0_2_[((_e440 * 20u) + _e62)];
                                                    let _e475 = (_e442 + 1u);
                                                    if ((_e475 < _e82) & (_e473 < _e82)) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_mid_u002e_sroa_u002e_0_ = _e467;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_ = _e464;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_cursor_u002e_sroa_u002e_0_ = _e473;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_step_u002e_sroa_u002e_0_ = _e475;
                                                        continue;
                                                    } else {
                                                        break;
                                                    }
                                                }
                                                let _e492 = out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                                if (_e492 == 0u) {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                } else {
                                                    let _e499 = ((_e366 * 36u) + _e67);
                                                    let _e504 = storage_0_4_[(_e499 + 12u)];
                                                    let _e505 = bitcast<f32>(_e504);
                                                    let _e510 = storage_0_4_[(_e499 + 13u)];
                                                    let _e511 = bitcast<f32>(_e510);
                                                    let _e516 = storage_0_4_[(_e499 + 14u)];
                                                    let _e517 = bitcast<f32>(_e516);
                                                    let _e520 = ((_e371 * 36u) + _e67);
                                                    let _e522 = (_e520 + 12u);
                                                    let _e525 = storage_0_4_[_e522];
                                                    let _e528 = (_e520 + 13u);
                                                    let _e531 = storage_0_4_[_e528];
                                                    let _e534 = (_e520 + 14u);
                                                    let _e537 = storage_0_4_[_e534];
                                                    let _e539 = (bitcast<f32>(_e525) - _e505);
                                                    let _e540 = (bitcast<f32>(_e531) - _e511);
                                                    let _e541 = (bitcast<f32>(_e537) - _e517);
                                                    let _e544 = ((_e376 * 36u) + _e67);
                                                    let _e549 = storage_0_4_[(_e544 + 12u)];
                                                    let _e555 = storage_0_4_[(_e544 + 13u)];
                                                    let _e561 = storage_0_4_[(_e544 + 14u)];
                                                    let _e565 = storage_0_4_[_e522];
                                                    let _e569 = storage_0_4_[_e528];
                                                    let _e573 = storage_0_4_[_e534];
                                                    let _e575 = (bitcast<f32>(_e549) - bitcast<f32>(_e565));
                                                    let _e576 = (bitcast<f32>(_e555) - bitcast<f32>(_e569));
                                                    let _e577 = (bitcast<f32>(_e561) - bitcast<f32>(_e573));
                                                    let _e579 = length(vec3<f32>(_e539, _e540, _e541));
                                                    let _e581 = length(vec3<f32>(_e575, _e576, _e577));
                                                    if ((_e579 <= 0.000001f) | (_e581 <= 0.000001f)) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                    } else {
                                                        let _e589 = (_e387 - _e505);
                                                        let _e590 = (_e399 - _e511);
                                                        let _e591 = (_e411 - _e517);
                                                        let _e593 = length(vec3<f32>(_e589, _e590, _e591));
                                                        if !((_e593 <= 0.000001f)) {
                                                            let _e598 = (1f / _e593);
                                                            let _e599 = (_e589 * _e598);
                                                            let _e600 = (_e590 * _e598);
                                                            let _e601 = (_e591 * _e598);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[0u] = bitcast<u32>(_e539);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[(0u + 1u)] = bitcast<u32>(_e540);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[(0u + 2u)] = bitcast<u32>(_e541);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[0u] = bitcast<u32>(_e575);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[(0u + 1u)] = bitcast<u32>(_e576);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[(0u + 2u)] = bitcast<u32>(_e577);
                                                            let _e630 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[0u];
                                                            let _e631 = bitcast<f32>(_e630);
                                                            let _e636 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[(0u + 1u)];
                                                            let _e637 = bitcast<f32>(_e636);
                                                            let _e642 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_2_[(0u + 2u)];
                                                            let _e643 = bitcast<f32>(_e642);
                                                            let _e646 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[0u];
                                                            let _e647 = bitcast<f32>(_e646);
                                                            let _e652 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[(0u + 1u)];
                                                            let _e653 = bitcast<f32>(_e652);
                                                            let _e658 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_1_[(0u + 2u)];
                                                            let _e659 = bitcast<f32>(_e658);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[0u] = bitcast<u32>(cross(vec3<f32>(_e631, _e637, _e643), vec3<f32>(_e647, _e653, _e659)).x);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e631, _e637, _e643), vec3<f32>(_e647, _e653, _e659)).y);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e631, _e637, _e643), vec3<f32>(_e647, _e653, _e659)).z);
                                                            let _e685 = (_e579 * _e581);
                                                            let _e688 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[0u];
                                                            let _e695 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[(0u + 1u)];
                                                            let _e702 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_57_[(0u + 2u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[0u] = bitcast<u32>((bitcast<f32>(_e688) / _e685));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[(0u + 1u)] = bitcast<u32>((bitcast<f32>(_e695) / _e685));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[(0u + 2u)] = bitcast<u32>((bitcast<f32>(_e702) / _e685));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[0u] = bitcast<u32>(_e599);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[(0u + 1u)] = bitcast<u32>(_e600);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[(0u + 2u)] = bitcast<u32>(_e601);
                                                            let _e733 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[0u];
                                                            let _e734 = bitcast<f32>(_e733);
                                                            let _e739 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[(0u + 1u)];
                                                            let _e740 = bitcast<f32>(_e739);
                                                            let _e745 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_8[(0u + 2u)];
                                                            let _e746 = bitcast<f32>(_e745);
                                                            let _e749 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[0u];
                                                            let _e750 = bitcast<f32>(_e749);
                                                            let _e755 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[(0u + 1u)];
                                                            let _e756 = bitcast<f32>(_e755);
                                                            let _e761 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_56_[(0u + 2u)];
                                                            let _e762 = bitcast<f32>(_e761);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>(cross(vec3<f32>(_e734, _e740, _e746), vec3<f32>(_e750, _e756, _e762)).x);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e734, _e740, _e746), vec3<f32>(_e750, _e756, _e762)).y);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e734, _e740, _e746), vec3<f32>(_e750, _e756, _e762)).z);
                                                            if (0u == 0u) {
                                                            } else {
                                                                let _e793 = _25_1[0u];
                                                                let _e794 = bitcast<f32>(_e793);
                                                                let _e799 = _25_1[(0u + 1u)];
                                                                let _e800 = bitcast<f32>(_e799);
                                                                let _e805 = _25_1[(0u + 2u)];
                                                                let _e806 = bitcast<f32>(_e805);
                                                                let _e809 = dot(vec3<f32>(_e794, _e800, _e806), vec3<f32>(_e599, _e600, _e601));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>((_e794 - (_e599 * _e809)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[(0u + 1u)] = bitcast<u32>((_e800 - (_e600 * _e809)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[(0u + 2u)] = bitcast<u32>((_e806 - (_e601 * _e809)));
                                                            }
                                                            let _e829 = (_e539 / _e579);
                                                            let _e830 = (_e540 / _e579);
                                                            let _e831 = (_e541 / _e579);
                                                            let _e834 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u];
                                                            let _e835 = bitcast<f32>(_e834);
                                                            let _e837 = (0u + 1u);
                                                            let _e840 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e837];
                                                            let _e841 = bitcast<f32>(_e840);
                                                            let _e843 = (0u + 2u);
                                                            let _e846 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e843];
                                                            let _e847 = bitcast<f32>(_e846);
                                                            if !((dot(vec3<f32>(_e835, _e841, _e847), vec3<f32>(_e835, _e841, _e847)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e856 = dot(vec3<f32>(_e829, _e830, _e831), vec3<f32>(_e599, _e600, _e601));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>((_e829 - (_e599 * _e856)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e837] = bitcast<u32>((_e830 - (_e600 * _e856)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e843] = bitcast<u32>((_e831 - (_e601 * _e856)));
                                                            }
                                                            let _e872 = (_e575 / _e581);
                                                            let _e873 = (_e576 / _e581);
                                                            let _e874 = (_e577 / _e581);
                                                            let _e877 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u];
                                                            let _e878 = bitcast<f32>(_e877);
                                                            let _e881 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e837];
                                                            let _e882 = bitcast<f32>(_e881);
                                                            let _e885 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e843];
                                                            let _e886 = bitcast<f32>(_e885);
                                                            if !((dot(vec3<f32>(_e878, _e882, _e886), vec3<f32>(_e878, _e882, _e886)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e895 = dot(vec3<f32>(_e872, _e873, _e874), vec3<f32>(_e599, _e600, _e601));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>((_e872 - (_e599 * _e895)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e837] = bitcast<u32>((_e873 - (_e600 * _e895)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e843] = bitcast<u32>((_e874 - (_e601 * _e895)));
                                                            }
                                                            let _e913 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u];
                                                            let _e914 = bitcast<f32>(_e913);
                                                            let _e917 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e837];
                                                            let _e918 = bitcast<f32>(_e917);
                                                            let _e921 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e843];
                                                            let _e922 = bitcast<f32>(_e921);
                                                            if !((dot(vec3<f32>(_e914, _e918, _e922), vec3<f32>(_e914, _e918, _e922)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e937 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e601) & 2147483648u)));
                                                                let _e940 = (-1f / (_e601 + _e937));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u] = bitcast<u32>(((_e599 * _e600) * _e940));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e837] = bitcast<u32>((_e937 + ((_e600 * _e600) * _e940)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e843] = bitcast<u32>(-(_e600));
                                                            }
                                                            let _e958 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[0u];
                                                            let _e959 = bitcast<f32>(_e958);
                                                            let _e962 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e837];
                                                            let _e963 = bitcast<f32>(_e962);
                                                            let _e966 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_side[_e843];
                                                            let _e967 = bitcast<f32>(_e966);
                                                            let _e971 = (1f / length(vec3<f32>(_e959, _e963, _e967)));
                                                            let _e975 = (_e579 - _e581);
                                                            let _e981 = (select(_e975, -(_e975), (_e975 < 0f)) + 0.000001f);
                                                            let _e984 = ((_e579 + _e581) + -0.000001f);
                                                            let _e987 = clamp(_e593, _e981, select(_e981, _e984, (_e984 > _e981)));
                                                            let _e999 = clamp(((((_e579 * _e579) + (_e987 * _e987)) - (_e581 * _e581)) / ((_e579 * 2f) * _e987)), -1f, 1f);
                                                            let _e1000 = _RNvNtCs_12ornis_gpu_ik6solver13triangle_area(_e579, _e581, _e987);
                                                            let _e1004 = ((_e1000 * 2f) / (_e579 * _e987));
                                                            let _e1011 = ((_e599 * _e999) + ((_e959 * _e971) * _e1004));
                                                            let _e1012 = ((_e600 * _e999) + ((_e963 * _e971) * _e1004));
                                                            let _e1013 = ((_e601 * _e999) + ((_e967 * _e971) * _e1004));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[0u] = bitcast<u32>(_e1011);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[(0u + 1u)] = bitcast<u32>(_e1012);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[(0u + 2u)] = bitcast<u32>(_e1013);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[0u] = bitcast<u32>(((_e599 * _e987) - (_e579 * _e1011)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[(0u + 1u)] = bitcast<u32>(((_e600 * _e987) - (_e579 * _e1012)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[(0u + 2u)] = bitcast<u32>(((_e601 * _e987) - (_e579 * _e1013)));
                                                            let _e1051 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[0u];
                                                            let _e1052 = bitcast<f32>(_e1051);
                                                            let _e1057 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[(0u + 1u)];
                                                            let _e1058 = bitcast<f32>(_e1057);
                                                            let _e1063 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_105_[(0u + 2u)];
                                                            let _e1064 = bitcast<f32>(_e1063);
                                                            let _e1066 = length(vec3<f32>(_e1052, _e1058, _e1064));
                                                            if (_e1066 > 0f) {
                                                                if !((abs(_e1066) <= 3.4028235e38f)) {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u] = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)] = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)] = 0u;
                                                                } else {
                                                                    let _e1085 = (1f / _e1066);
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u] = bitcast<u32>((_e1052 * _e1085));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)] = bitcast<u32>((_e1058 * _e1085));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)] = bitcast<u32>((_e1064 * _e1085));
                                                                }
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u] = 0u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)] = 0u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)] = 0u;
                                                            }
                                                            let _e1115 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u];
                                                            let _e1123 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)];
                                                            let _e1133 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)];
                                                            if select(false, (bitcast<f32>(_e1133) == 0f), select(false, (bitcast<f32>(_e1123) == 0f), (bitcast<f32>(_e1115) == 0f))) {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 0u;
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[0u] = bitcast<u32>(_e829);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[(0u + 1u)] = bitcast<u32>(_e830);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[(0u + 2u)] = bitcast<u32>(_e831);
                                                                let _e1156 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[0u];
                                                                let _e1157 = bitcast<f32>(_e1156);
                                                                let _e1162 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[(0u + 1u)];
                                                                let _e1163 = bitcast<f32>(_e1162);
                                                                let _e1168 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_111_[(0u + 2u)];
                                                                let _e1169 = bitcast<f32>(_e1168);
                                                                let _e1172 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[0u];
                                                                let _e1173 = bitcast<f32>(_e1172);
                                                                let _e1178 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[(0u + 1u)];
                                                                let _e1179 = bitcast<f32>(_e1178);
                                                                let _e1184 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_u_desired[(0u + 2u)];
                                                                let _e1185 = bitcast<f32>(_e1184);
                                                                let _e1188 = dot(vec3<f32>(_e1157, _e1163, _e1169), vec3<f32>(_e1173, _e1179, _e1185));
                                                                if (_e1188 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e1188 < -0.99999976f) {
                                                                        let _e1223 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1169) & 2147483648u)));
                                                                        let _e1226 = (-1f / (_e1169 + _e1223));
                                                                        let _e1234 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e1234 * -(_e1163));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e1223 + ((_e1163 * _e1163) * _e1226)) * _e1234);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e1157 * _e1163) * _e1226) * _e1234);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e1188 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1157, _e1163, _e1169), vec3<f32>(_e1173, _e1179, _e1185)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1157, _e1163, _e1169), vec3<f32>(_e1173, _e1179, _e1185)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1157, _e1163, _e1169), vec3<f32>(_e1173, _e1179, _e1185)).x;
                                                                    }
                                                                }
                                                                let _e1249 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1251 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1253 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1255 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1265 = (1f / sqrt(((_e1249 * _e1249) + ((_e1251 * _e1251) + ((_e1253 * _e1253) + (_e1255 * _e1255))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[0u] = bitcast<u32>((_e1255 * _e1265));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 1u)] = bitcast<u32>((_e1253 * _e1265));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 2u)] = bitcast<u32>((_e1251 * _e1265));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 3u)] = bitcast<u32>((_e1249 * _e1265));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[0u] = bitcast<u32>(_e872);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[(0u + 1u)] = bitcast<u32>(_e873);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[(0u + 2u)] = bitcast<u32>(_e874);
                                                                let _e1305 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 3u)];
                                                                let _e1306 = bitcast<f32>(_e1305);
                                                                let _e1309 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[0u];
                                                                let _e1310 = bitcast<f32>(_e1309);
                                                                let _e1315 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 1u)];
                                                                let _e1316 = bitcast<f32>(_e1315);
                                                                let _e1321 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 2u)];
                                                                let _e1322 = bitcast<f32>(_e1321);
                                                                let _e1327 = ((_e1306 * _e1306) - dot(vec3<f32>(_e1310, _e1316, _e1322), vec3<f32>(_e1310, _e1316, _e1322)));
                                                                let _e1330 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[0u];
                                                                let _e1331 = bitcast<f32>(_e1330);
                                                                let _e1336 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[(0u + 1u)];
                                                                let _e1337 = bitcast<f32>(_e1336);
                                                                let _e1342 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_114_[(0u + 2u)];
                                                                let _e1343 = bitcast<f32>(_e1342);
                                                                let _e1351 = (dot(vec3<f32>(_e1331, _e1337, _e1343), vec3<f32>(_e1310, _e1316, _e1322)) * 2f);
                                                                let _e1371 = (_e1306 * 2f);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[0u] = bitcast<u32>(((_e1371 * cross(vec3<f32>(_e1310, _e1316, _e1322), vec3<f32>(_e1331, _e1337, _e1343)).x) + ((_e1327 * _e1331) + (_e1310 * _e1351))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[(0u + 1u)] = bitcast<u32>((((_e1327 * _e1337) + (_e1316 * _e1351)) + (_e1371 * cross(vec3<f32>(_e1310, _e1316, _e1322), vec3<f32>(_e1331, _e1337, _e1343)).y)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[(0u + 2u)] = bitcast<u32>((((_e1327 * _e1343) + (_e1322 * _e1351)) + (_e1371 * cross(vec3<f32>(_e1310, _e1316, _e1322), vec3<f32>(_e1331, _e1337, _e1343)).z)));
                                                                let _e1393 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[0u];
                                                                let _e1394 = bitcast<f32>(_e1393);
                                                                let _e1399 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[(0u + 1u)];
                                                                let _e1400 = bitcast<f32>(_e1399);
                                                                let _e1405 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_113_[(0u + 2u)];
                                                                let _e1406 = bitcast<f32>(_e1405);
                                                                let _e1409 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[0u];
                                                                let _e1410 = bitcast<f32>(_e1409);
                                                                let _e1415 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 1u)];
                                                                let _e1416 = bitcast<f32>(_e1415);
                                                                let _e1421 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_v_desired[(0u + 2u)];
                                                                let _e1422 = bitcast<f32>(_e1421);
                                                                let _e1425 = dot(vec3<f32>(_e1394, _e1400, _e1406), vec3<f32>(_e1410, _e1416, _e1422));
                                                                if (_e1425 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e1425 < -0.99999976f) {
                                                                        let _e1460 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1406) & 2147483648u)));
                                                                        let _e1463 = (-1f / (_e1406 + _e1460));
                                                                        let _e1471 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e1471 * -(_e1400));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e1460 + ((_e1400 * _e1400) * _e1463)) * _e1471);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e1394 * _e1400) * _e1463) * _e1471);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e1425 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1394, _e1400, _e1406), vec3<f32>(_e1410, _e1416, _e1422)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1394, _e1400, _e1406), vec3<f32>(_e1410, _e1416, _e1422)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1394, _e1400, _e1406), vec3<f32>(_e1410, _e1416, _e1422)).x;
                                                                    }
                                                                }
                                                                let _e1486 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1488 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1490 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1492 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1502 = (1f / sqrt(((_e1486 * _e1486) + ((_e1488 * _e1488) + ((_e1490 * _e1490) + (_e1492 * _e1492))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[0u] = bitcast<u32>((_e1492 * _e1502));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 1u)] = bitcast<u32>((_e1490 * _e1502));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 2u)] = bitcast<u32>((_e1488 * _e1502));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 3u)] = bitcast<u32>((_e1486 * _e1502));
                                                                let _e1529 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[0u];
                                                                storage_0_4_[(_e241 + 8u)] = _e1529;
                                                                let _e1538 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 1u)];
                                                                storage_0_4_[(_e241 + 9u)] = _e1538;
                                                                let _e1547 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 2u)];
                                                                storage_0_4_[(_e241 + 10u)] = _e1547;
                                                                let _e1556 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_root[(0u + 3u)];
                                                                storage_0_4_[(_e241 + 11u)] = _e1556;
                                                                let _e1563 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[0u];
                                                                storage_0_4_[(_e241 + 12u)] = _e1563;
                                                                let _e1572 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 1u)];
                                                                storage_0_4_[(_e241 + 13u)] = _e1572;
                                                                let _e1581 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 2u)];
                                                                storage_0_4_[(_e241 + 14u)] = _e1581;
                                                                let _e1590 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_delta_mid[(0u + 3u)];
                                                                storage_0_4_[(_e241 + 15u)] = _e1590;
                                                                let _e1598 = storage_0_2_[((_e366 * 20u) + _e62)];
                                                                if (_e1598 < _e366) {
                                                                    let _e1602 = ((_e1598 * 36u) + _e67);
                                                                    let _e1607 = storage_0_4_[(_e1602 + 16u)];
                                                                    let _e1612 = storage_0_4_[(_e1602 + 17u)];
                                                                    let _e1617 = storage_0_4_[(_e1602 + 18u)];
                                                                    let _e1622 = storage_0_4_[(_e1602 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_4 = _e1622;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_5 = _e1617;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_6 = _e1612;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_7 = _e1607;
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_4 = 1065353216u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_5 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_6 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_7 = 0u;
                                                                }
                                                                let _e1636 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_4;
                                                                let _e1638 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_5;
                                                                let _e1640 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_6;
                                                                let _e1642 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_7;
                                                                storage_0_4_[_e241] = _e1642;
                                                                storage_0_4_[(_e241 + 1u)] = _e1640;
                                                                storage_0_4_[(_e241 + 2u)] = _e1638;
                                                                storage_0_4_[(_e241 + 3u)] = _e1636;
                                                                let _e1664 = storage_0_2_[((_e371 * 20u) + _e62)];
                                                                if (_e1664 < _e371) {
                                                                    let _e1668 = ((_e1664 * 36u) + _e67);
                                                                    let _e1673 = storage_0_4_[(_e1668 + 16u)];
                                                                    let _e1678 = storage_0_4_[(_e1668 + 17u)];
                                                                    let _e1683 = storage_0_4_[(_e1668 + 18u)];
                                                                    let _e1688 = storage_0_4_[(_e1668 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_ = _e1688;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_1 = _e1683;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_2 = _e1678;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_3 = _e1673;
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_ = 1065353216u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_1 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_2 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_3 = 0u;
                                                                }
                                                                let _e1702 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_;
                                                                let _e1704 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_1;
                                                                let _e1706 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_2;
                                                                let _e1708 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_3;
                                                                storage_0_4_[(_e241 + 4u)] = _e1708;
                                                                storage_0_4_[(_e241 + 5u)] = _e1706;
                                                                storage_0_4_[(_e241 + 6u)] = _e1704;
                                                                storage_0_4_[(_e241 + 7u)] = _e1702;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                            }
                                                            let _e1726 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e1726;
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
                            let _e1733 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_ret[0u] = _e1733;
                            let _e1738 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_30_u002e_ret[0u];
                            if (_e1738 == 0u) {
                                total_u002e_sroa_u002e_6_u002e_2_ = _e269;
                                total_u002e_sroa_u002e_4_u002e_2_ = _e267;
                                total_u002e_sroa_u002e_0_u002e_2_ = _e265;
                                weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e261;
                            } else {
                                let _e1747 = ((_e296 * 36u) + _e67);
                                let _e1749 = (_e1747 + 12u);
                                let _e1752 = storage_0_4_[_e1749];
                                let _e1755 = (_e1747 + 13u);
                                let _e1758 = storage_0_4_[_e1755];
                                let _e1761 = (_e1747 + 14u);
                                let _e1764 = storage_0_4_[_e1761];
                                let _e1768 = ((_e291 * 36u) + _e67);
                                let _e1770 = (_e1768 + 12u);
                                let _e1773 = storage_0_4_[_e1770];
                                let _e1776 = (_e1768 + 13u);
                                let _e1779 = storage_0_4_[_e1776];
                                let _e1782 = (_e1768 + 14u);
                                let _e1785 = storage_0_4_[_e1782];
                                let _e1794 = ((_e301 * 36u) + _e67);
                                let _e1799 = storage_0_4_[(_e1794 + 12u)];
                                let _e1805 = storage_0_4_[(_e1794 + 13u)];
                                let _e1811 = storage_0_4_[(_e1794 + 14u)];
                                let _e1815 = storage_0_4_[_e1749];
                                let _e1819 = storage_0_4_[_e1755];
                                let _e1823 = storage_0_4_[_e1761];
                                let _e1830 = (length(vec3<f32>((bitcast<f32>(_e1752) - bitcast<f32>(_e1773)), (bitcast<f32>(_e1758) - bitcast<f32>(_e1779)), (bitcast<f32>(_e1764) - bitcast<f32>(_e1785)))) + length(vec3<f32>((bitcast<f32>(_e1799) - bitcast<f32>(_e1815)), (bitcast<f32>(_e1805) - bitcast<f32>(_e1819)), (bitcast<f32>(_e1811) - bitcast<f32>(_e1823)))));
                                let _e1833 = storage_0_3_[_e309];
                                let _e1837 = storage_0_3_[_e314];
                                let _e1841 = storage_0_3_[_e319];
                                let _e1845 = storage_0_4_[_e1770];
                                let _e1849 = storage_0_4_[_e1776];
                                let _e1853 = storage_0_4_[_e1782];
                                let _e1855 = (bitcast<f32>(_e1833) - bitcast<f32>(_e1845));
                                let _e1856 = (bitcast<f32>(_e1837) - bitcast<f32>(_e1849));
                                let _e1857 = (bitcast<f32>(_e1841) - bitcast<f32>(_e1853));
                                let _e1859 = length(vec3<f32>(_e1855, _e1856, _e1857));
                                if ((_e1830 <= 0f) | (_e1859 <= 0f)) {
                                    total_u002e_sroa_u002e_6_u002e_2_ = _e269;
                                    total_u002e_sroa_u002e_4_u002e_2_ = _e267;
                                    total_u002e_sroa_u002e_0_u002e_2_ = _e265;
                                    weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e261;
                                } else {
                                    let _e1872 = (_e1859 - _e1830);
                                    let _e1877 = (select(0f, _e1872, (_e1872 > 0f)) * _e283);
                                    total_u002e_sroa_u002e_6_u002e_2_ = (_e269 + ((_e1857 / _e1859) * _e1877));
                                    total_u002e_sroa_u002e_4_u002e_2_ = (_e267 + ((_e1856 / _e1859) * _e1877));
                                    total_u002e_sroa_u002e_0_u002e_2_ = (_e265 + ((_e1855 / _e1859) * _e1877));
                                    weight_sum_u002e_sroa_u002e_0_u002e_2_ = (_e261 + _e283);
                                }
                            }
                        } else {
                            total_u002e_sroa_u002e_6_u002e_2_ = _e269;
                            total_u002e_sroa_u002e_4_u002e_2_ = _e267;
                            total_u002e_sroa_u002e_0_u002e_2_ = _e265;
                            weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e261;
                        }
                    } else {
                        total_u002e_sroa_u002e_6_u002e_2_ = _e269;
                        total_u002e_sroa_u002e_4_u002e_2_ = _e267;
                        total_u002e_sroa_u002e_0_u002e_2_ = _e265;
                        weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e261;
                    }
                    let _e1898 = total_u002e_sroa_u002e_6_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_6_u002e_2_ = _e1898;
                    let _e1901 = total_u002e_sroa_u002e_4_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_4_u002e_2_ = _e1901;
                    let _e1904 = total_u002e_sroa_u002e_0_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_0_u002e_2_ = _e1904;
                    let _e1907 = weight_sum_u002e_sroa_u002e_0_u002e_2_;
                    out_u002e_weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e1907;
                    let _e1910 = (_e263 + 1u);
                    if (_e1910 == _e77) {
                        total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e1898;
                        total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa = _e1901;
                        total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1904;
                        weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1907;
                        break;
                    } else {
                        weight_sum_u002e_sroa_u002e_0_u002e_090_ = _e1907;
                        index_u002e_sroa_u002e_0_u002e_089_ = _e1910;
                        total_u002e_sroa_u002e_0_u002e_088_ = _e1904;
                        total_u002e_sroa_u002e_4_u002e_087_ = _e1901;
                        total_u002e_sroa_u002e_6_u002e_086_ = _e1898;
                        continue;
                    }
                }
            }
            let _e1930 = total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
            let _e1932 = total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa;
            let _e1934 = total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e1936 = weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            if !((_e1936 <= 0f)) {
                let _e1943 = ((_e1934 / _e1936) * _e220);
                let _e1944 = ((_e1932 / _e1936) * _e220);
                let _e1945 = ((_e1930 / _e1936) * _e220);
                shift[0u] = bitcast<u32>(_e1943);
                shift[(0u + 1u)] = bitcast<u32>(_e1944);
                shift[(0u + 2u)] = bitcast<u32>(_e1945);
                if ((!((abs(_e1943) <= 3.4028235e38f)) | !((abs(_e1944) <= 3.4028235e38f))) | !((abs(_e1945) <= 3.4028235e38f))) {
                } else {
                    let _e1978 = storage_0_2_[((_e214 * 20u) + _e62)];
                    if (_e1978 < _e214) {
                        let _e1982 = ((_e1978 * 36u) + _e67);
                        let _e1987 = storage_0_4_[(_e1982 + 16u)];
                        let _e1993 = storage_0_4_[(_e1982 + 17u)];
                        let _e1999 = storage_0_4_[(_e1982 + 18u)];
                        let _e2005 = storage_0_4_[(_e1982 + 19u)];
                        w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e2005);
                        z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1999);
                        y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1993);
                        x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1987);
                    } else {
                        w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    }
                    let _e2020 = w_u002e_sroa_u002e_0_u002e_0_;
                    let _e2022 = z_u002e_sroa_u002e_0_u002e_0_;
                    let _e2024 = y_u002e_sroa_u002e_0_u002e_0_;
                    let _e2026 = x_u002e_sroa_u002e_0_u002e_0_;
                    let _e2033 = ((_e2020 * _e2020) + ((_e2022 * _e2022) + ((_e2024 * _e2024) + (_e2026 * _e2026))));
                    _43_[0u] = bitcast<u32>((-(_e2026) / _e2033));
                    _43_[(0u + 1u)] = bitcast<u32>((-(_e2024) / _e2033));
                    _43_[(0u + 2u)] = bitcast<u32>((-(_e2022) / _e2033));
                    _43_[(0u + 3u)] = bitcast<u32>((_e2020 / _e2033));
                    let _e2063 = _43_[(0u + 3u)];
                    let _e2064 = bitcast<f32>(_e2063);
                    let _e2067 = _43_[0u];
                    let _e2068 = bitcast<f32>(_e2067);
                    let _e2073 = _43_[(0u + 1u)];
                    let _e2074 = bitcast<f32>(_e2073);
                    let _e2079 = _43_[(0u + 2u)];
                    let _e2080 = bitcast<f32>(_e2079);
                    let _e2085 = ((_e2064 * _e2064) - dot(vec3<f32>(_e2068, _e2074, _e2080), vec3<f32>(_e2068, _e2074, _e2080)));
                    let _e2088 = shift[0u];
                    let _e2089 = bitcast<f32>(_e2088);
                    let _e2094 = shift[(0u + 1u)];
                    let _e2095 = bitcast<f32>(_e2094);
                    let _e2100 = shift[(0u + 2u)];
                    let _e2101 = bitcast<f32>(_e2100);
                    let _e2109 = (dot(vec3<f32>(_e2089, _e2095, _e2101), vec3<f32>(_e2068, _e2074, _e2080)) * 2f);
                    let _e2129 = (_e2064 * 2f);
                    _42_[0u] = bitcast<u32>(((_e2129 * cross(vec3<f32>(_e2068, _e2074, _e2080), vec3<f32>(_e2089, _e2095, _e2101)).x) + ((_e2085 * _e2089) + (_e2068 * _e2109))));
                    _42_[(0u + 1u)] = bitcast<u32>((((_e2085 * _e2095) + (_e2074 * _e2109)) + (_e2129 * cross(vec3<f32>(_e2068, _e2074, _e2080), vec3<f32>(_e2089, _e2095, _e2101)).y)));
                    _42_[(0u + 2u)] = bitcast<u32>((((_e2085 * _e2101) + (_e2080 * _e2109)) + (_e2129 * cross(vec3<f32>(_e2068, _e2074, _e2080), vec3<f32>(_e2089, _e2095, _e2101)).z)));
                    let _e2151 = ((_e214 * 36u) + _e67);
                    let _e2154 = storage_0_4_[_e2151];
                    let _e2157 = (_e2151 + 1u);
                    let _e2160 = storage_0_4_[_e2157];
                    let _e2163 = (_e2151 + 2u);
                    let _e2166 = storage_0_4_[_e2163];
                    let _e2170 = _42_[0u];
                    let _e2177 = _42_[(0u + 1u)];
                    let _e2184 = _42_[(0u + 2u)];
                    storage_0_4_[_e2151] = bitcast<u32>((bitcast<f32>(_e2170) + bitcast<f32>(_e2154)));
                    storage_0_4_[_e2157] = bitcast<u32>((bitcast<f32>(_e2177) + bitcast<f32>(_e2160)));
                    storage_0_4_[_e2163] = bitcast<u32>((bitcast<f32>(_e2184) + bitcast<f32>(_e2166)));
                }
            }
        }
    }
    if (_e77 == 0u) {
    } else {
        let _e2266 = ((_e82 * 36u) + _e67);
        let _e2282 = (_e2266 + 8u);
        let _e2284 = (_e2266 + 9u);
        let _e2286 = (_e2266 + 10u);
        let _e2288 = (_e2266 + 11u);
        index_u002e_sroa_u002e_0_ = 0u;
        loop {
            let _e2372 = index_u002e_sroa_u002e_0_;
            let _e2375 = ((_e2372 << 4u) + _e72);
            let _e2378 = storage_0_3_[_e2375];
            switch _e2378 {
                case 0u, 3u: {
                    let _e2383 = storage_0_3_[(_e2375 + 1u)];
                    let _e2388 = storage_0_3_[(_e2375 + 2u)];
                    let _e2393 = storage_0_3_[(_e2375 + 3u)];
                    _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e67, _e62, _e82);
                    let _e2398 = storage_0_3_[(_e2375 + 12u)];
                    let _e2399 = bitcast<f32>(_e2398);
                    let _e2402 = storage_0_3_[_e2375];
                    let _e2412 = storage_0_3_[(_e2375 + 8u)];
                    let _e2417 = storage_0_3_[(_e2375 + 9u)];
                    let _e2422 = storage_0_3_[(_e2375 + 10u)];
                    pole[0u] = _e2412;
                    pole[(0u + 1u)] = _e2417;
                    pole[(0u + 2u)] = _e2422;
                    let _e2433 = storage_0_3_[(_e2375 + 4u)];
                    let _e2438 = storage_0_3_[(_e2375 + 5u)];
                    let _e2443 = storage_0_3_[(_e2375 + 6u)];
                    _25_[0u] = _e2433;
                    _25_[(0u + 1u)] = _e2438;
                    _25_[(0u + 2u)] = _e2443;
                    unnamed_4[0u] = _e2383;
                    unnamed_4[(0u + 1u)] = _e2388;
                    unnamed_4[(0u + 2u)] = _e2393;
                    let _e2472 = unnamed_4[0u];
                    let _e2477 = unnamed_4[(0u + 1u)];
                    let _e2482 = unnamed_4[(0u + 2u)];
                    if (((_e2472 >= _e82) | (_e2477 >= _e82)) | (_e2482 >= _e82)) {
                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                    } else {
                        let _e2492 = _25_[0u];
                        let _e2493 = bitcast<f32>(_e2492);
                        if !((abs(_e2493) <= 3.4028235e38f)) {
                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        } else {
                            let _e2504 = _25_[(0u + 1u)];
                            let _e2505 = bitcast<f32>(_e2504);
                            if !((abs(_e2505) <= 3.4028235e38f)) {
                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                            } else {
                                let _e2516 = _25_[(0u + 2u)];
                                let _e2517 = bitcast<f32>(_e2516);
                                if ((_e2399 <= 0f) | !((abs(_e2517) <= 3.4028235e38f))) {
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                } else {
                                    let _e2532 = storage_0_2_[((_e2482 * 20u) + _e62)];
                                    if (_e2532 < _e82) {
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_ = 0u;
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_ = 0u;
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_cursor_u002e_sroa_u002e_0_ = _e2532;
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_step_u002e_sroa_u002e_0_ = 0u;
                                        loop {
                                            let _e2542 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_;
                                            let _e2544 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_;
                                            let _e2546 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_cursor_u002e_sroa_u002e_0_;
                                            let _e2548 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_step_u002e_sroa_u002e_0_;
                                            let _e2550 = (_e2546 == _e2472);
                                            if (_e2546 == _e2477) {
                                                if _e2550 {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2544;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                }
                                            } else {
                                                if _e2550 {
                                                    if (_e2542 == 1u) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2544;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 0u;
                                                    }
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2544;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = _e2542;
                                                }
                                            }
                                            let _e2570 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                            out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2570;
                                            let _e2573 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_;
                                            let _e2579 = storage_0_2_[((_e2546 * 20u) + _e62)];
                                            let _e2581 = (_e2548 + 1u);
                                            if ((_e2581 < _e82) & (_e2579 < _e82)) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_mid_u002e_sroa_u002e_0_ = _e2573;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_ = _e2570;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_cursor_u002e_sroa_u002e_0_ = _e2579;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_step_u002e_sroa_u002e_0_ = _e2581;
                                                continue;
                                            } else {
                                                break;
                                            }
                                        }
                                        let _e2600 = out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                        if (_e2600 == 0u) {
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                        } else {
                                            let _e2607 = ((_e2472 * 36u) + _e67);
                                            let _e2612 = storage_0_4_[(_e2607 + 12u)];
                                            let _e2613 = bitcast<f32>(_e2612);
                                            let _e2618 = storage_0_4_[(_e2607 + 13u)];
                                            let _e2619 = bitcast<f32>(_e2618);
                                            let _e2624 = storage_0_4_[(_e2607 + 14u)];
                                            let _e2625 = bitcast<f32>(_e2624);
                                            let _e2628 = ((_e2477 * 36u) + _e67);
                                            let _e2630 = (_e2628 + 12u);
                                            let _e2633 = storage_0_4_[_e2630];
                                            let _e2636 = (_e2628 + 13u);
                                            let _e2639 = storage_0_4_[_e2636];
                                            let _e2642 = (_e2628 + 14u);
                                            let _e2645 = storage_0_4_[_e2642];
                                            let _e2647 = (bitcast<f32>(_e2633) - _e2613);
                                            let _e2648 = (bitcast<f32>(_e2639) - _e2619);
                                            let _e2649 = (bitcast<f32>(_e2645) - _e2625);
                                            let _e2652 = ((_e2482 * 36u) + _e67);
                                            let _e2657 = storage_0_4_[(_e2652 + 12u)];
                                            let _e2663 = storage_0_4_[(_e2652 + 13u)];
                                            let _e2669 = storage_0_4_[(_e2652 + 14u)];
                                            let _e2673 = storage_0_4_[_e2630];
                                            let _e2677 = storage_0_4_[_e2636];
                                            let _e2681 = storage_0_4_[_e2642];
                                            let _e2683 = (bitcast<f32>(_e2657) - bitcast<f32>(_e2673));
                                            let _e2684 = (bitcast<f32>(_e2663) - bitcast<f32>(_e2677));
                                            let _e2685 = (bitcast<f32>(_e2669) - bitcast<f32>(_e2681));
                                            let _e2687 = length(vec3<f32>(_e2647, _e2648, _e2649));
                                            let _e2689 = length(vec3<f32>(_e2683, _e2684, _e2685));
                                            if ((_e2687 <= 0.000001f) | (_e2689 <= 0.000001f)) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                            } else {
                                                let _e2697 = (_e2493 - _e2613);
                                                let _e2698 = (_e2505 - _e2619);
                                                let _e2699 = (_e2517 - _e2625);
                                                let _e2701 = length(vec3<f32>(_e2697, _e2698, _e2699));
                                                if !((_e2701 <= 0.000001f)) {
                                                    let _e2706 = (1f / _e2701);
                                                    let _e2707 = (_e2697 * _e2706);
                                                    let _e2708 = (_e2698 * _e2706);
                                                    let _e2709 = (_e2699 * _e2706);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[0u] = bitcast<u32>(_e2647);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[(0u + 1u)] = bitcast<u32>(_e2648);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[(0u + 2u)] = bitcast<u32>(_e2649);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[0u] = bitcast<u32>(_e2683);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[(0u + 1u)] = bitcast<u32>(_e2684);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[(0u + 2u)] = bitcast<u32>(_e2685);
                                                    let _e2738 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[0u];
                                                    let _e2739 = bitcast<f32>(_e2738);
                                                    let _e2744 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[(0u + 1u)];
                                                    let _e2745 = bitcast<f32>(_e2744);
                                                    let _e2750 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_2_[(0u + 2u)];
                                                    let _e2751 = bitcast<f32>(_e2750);
                                                    let _e2754 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[0u];
                                                    let _e2755 = bitcast<f32>(_e2754);
                                                    let _e2760 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[(0u + 1u)];
                                                    let _e2761 = bitcast<f32>(_e2760);
                                                    let _e2766 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_1_[(0u + 2u)];
                                                    let _e2767 = bitcast<f32>(_e2766);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[0u] = bitcast<u32>(cross(vec3<f32>(_e2739, _e2745, _e2751), vec3<f32>(_e2755, _e2761, _e2767)).x);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e2739, _e2745, _e2751), vec3<f32>(_e2755, _e2761, _e2767)).y);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e2739, _e2745, _e2751), vec3<f32>(_e2755, _e2761, _e2767)).z);
                                                    let _e2793 = (_e2687 * _e2689);
                                                    let _e2796 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[0u];
                                                    let _e2803 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[(0u + 1u)];
                                                    let _e2810 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_57_[(0u + 2u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[0u] = bitcast<u32>((bitcast<f32>(_e2796) / _e2793));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[(0u + 1u)] = bitcast<u32>((bitcast<f32>(_e2803) / _e2793));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[(0u + 2u)] = bitcast<u32>((bitcast<f32>(_e2810) / _e2793));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[0u] = bitcast<u32>(_e2707);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[(0u + 1u)] = bitcast<u32>(_e2708);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[(0u + 2u)] = bitcast<u32>(_e2709);
                                                    let _e2841 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[0u];
                                                    let _e2842 = bitcast<f32>(_e2841);
                                                    let _e2847 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[(0u + 1u)];
                                                    let _e2848 = bitcast<f32>(_e2847);
                                                    let _e2853 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_8[(0u + 2u)];
                                                    let _e2854 = bitcast<f32>(_e2853);
                                                    let _e2857 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[0u];
                                                    let _e2858 = bitcast<f32>(_e2857);
                                                    let _e2863 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[(0u + 1u)];
                                                    let _e2864 = bitcast<f32>(_e2863);
                                                    let _e2869 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_56_[(0u + 2u)];
                                                    let _e2870 = bitcast<f32>(_e2869);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u] = bitcast<u32>(cross(vec3<f32>(_e2842, _e2848, _e2854), vec3<f32>(_e2858, _e2864, _e2870)).x);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e2842, _e2848, _e2854), vec3<f32>(_e2858, _e2864, _e2870)).y);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e2842, _e2848, _e2854), vec3<f32>(_e2858, _e2864, _e2870)).z);
                                                    if (select(0u, 1u, (_e2402 == 3u)) == 0u) {
                                                    } else {
                                                        let _e2900 = pole[0u];
                                                        let _e2901 = bitcast<f32>(_e2900);
                                                        let _e2906 = pole[(0u + 1u)];
                                                        let _e2907 = bitcast<f32>(_e2906);
                                                        let _e2912 = pole[(0u + 2u)];
                                                        let _e2913 = bitcast<f32>(_e2912);
                                                        let _e2916 = dot(vec3<f32>(_e2901, _e2907, _e2913), vec3<f32>(_e2707, _e2708, _e2709));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u] = bitcast<u32>((_e2901 - (_e2707 * _e2916)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[(0u + 1u)] = bitcast<u32>((_e2907 - (_e2708 * _e2916)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[(0u + 2u)] = bitcast<u32>((_e2913 - (_e2709 * _e2916)));
                                                    }
                                                    let _e2936 = (_e2647 / _e2687);
                                                    let _e2937 = (_e2648 / _e2687);
                                                    let _e2938 = (_e2649 / _e2687);
                                                    let _e2941 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u];
                                                    let _e2942 = bitcast<f32>(_e2941);
                                                    let _e2944 = (0u + 1u);
                                                    let _e2947 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e2944];
                                                    let _e2948 = bitcast<f32>(_e2947);
                                                    let _e2950 = (0u + 2u);
                                                    let _e2953 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e2950];
                                                    let _e2954 = bitcast<f32>(_e2953);
                                                    if !((dot(vec3<f32>(_e2942, _e2948, _e2954), vec3<f32>(_e2942, _e2948, _e2954)) <= 0.000000000001f)) {
                                                    } else {
                                                        let _e2963 = dot(vec3<f32>(_e2936, _e2937, _e2938), vec3<f32>(_e2707, _e2708, _e2709));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u] = bitcast<u32>((_e2936 - (_e2707 * _e2963)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e2944] = bitcast<u32>((_e2937 - (_e2708 * _e2963)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e2950] = bitcast<u32>((_e2938 - (_e2709 * _e2963)));
                                                    }
                                                    let _e2979 = (_e2683 / _e2689);
                                                    let _e2980 = (_e2684 / _e2689);
                                                    let _e2981 = (_e2685 / _e2689);
                                                    let _e2984 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u];
                                                    let _e2985 = bitcast<f32>(_e2984);
                                                    let _e2988 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e2944];
                                                    let _e2989 = bitcast<f32>(_e2988);
                                                    let _e2992 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e2950];
                                                    let _e2993 = bitcast<f32>(_e2992);
                                                    if !((dot(vec3<f32>(_e2985, _e2989, _e2993), vec3<f32>(_e2985, _e2989, _e2993)) <= 0.000000000001f)) {
                                                    } else {
                                                        let _e3002 = dot(vec3<f32>(_e2979, _e2980, _e2981), vec3<f32>(_e2707, _e2708, _e2709));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u] = bitcast<u32>((_e2979 - (_e2707 * _e3002)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e2944] = bitcast<u32>((_e2980 - (_e2708 * _e3002)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e2950] = bitcast<u32>((_e2981 - (_e2709 * _e3002)));
                                                    }
                                                    let _e3020 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u];
                                                    let _e3021 = bitcast<f32>(_e3020);
                                                    let _e3024 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e2944];
                                                    let _e3025 = bitcast<f32>(_e3024);
                                                    let _e3028 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e2950];
                                                    let _e3029 = bitcast<f32>(_e3028);
                                                    if !((dot(vec3<f32>(_e3021, _e3025, _e3029), vec3<f32>(_e3021, _e3025, _e3029)) <= 0.000000000001f)) {
                                                    } else {
                                                        let _e3044 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e2709) & 2147483648u)));
                                                        let _e3047 = (-1f / (_e2709 + _e3044));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u] = bitcast<u32>(((_e2707 * _e2708) * _e3047));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e2944] = bitcast<u32>((_e3044 + ((_e2708 * _e2708) * _e3047)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e2950] = bitcast<u32>(-(_e2708));
                                                    }
                                                    let _e3065 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[0u];
                                                    let _e3066 = bitcast<f32>(_e3065);
                                                    let _e3069 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e2944];
                                                    let _e3070 = bitcast<f32>(_e3069);
                                                    let _e3073 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_side[_e2950];
                                                    let _e3074 = bitcast<f32>(_e3073);
                                                    let _e3078 = (1f / length(vec3<f32>(_e3066, _e3070, _e3074)));
                                                    let _e3082 = (_e2687 - _e2689);
                                                    let _e3088 = (select(_e3082, -(_e3082), (_e3082 < 0f)) + 0.000001f);
                                                    let _e3091 = ((_e2687 + _e2689) + -0.000001f);
                                                    let _e3094 = clamp(_e2701, _e3088, select(_e3088, _e3091, (_e3091 > _e3088)));
                                                    let _e3106 = clamp(((((_e2687 * _e2687) + (_e3094 * _e3094)) - (_e2689 * _e2689)) / ((_e2687 * 2f) * _e3094)), -1f, 1f);
                                                    let _e3107 = _RNvNtCs_12ornis_gpu_ik6solver13triangle_area(_e2687, _e2689, _e3094);
                                                    let _e3111 = ((_e3107 * 2f) / (_e2687 * _e3094));
                                                    let _e3118 = ((_e2707 * _e3106) + ((_e3066 * _e3078) * _e3111));
                                                    let _e3119 = ((_e2708 * _e3106) + ((_e3070 * _e3078) * _e3111));
                                                    let _e3120 = ((_e2709 * _e3106) + ((_e3074 * _e3078) * _e3111));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[0u] = bitcast<u32>(_e3118);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[(0u + 1u)] = bitcast<u32>(_e3119);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[(0u + 2u)] = bitcast<u32>(_e3120);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[0u] = bitcast<u32>(((_e2707 * _e3094) - (_e2687 * _e3118)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[(0u + 1u)] = bitcast<u32>(((_e2708 * _e3094) - (_e2687 * _e3119)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[(0u + 2u)] = bitcast<u32>(((_e2709 * _e3094) - (_e2687 * _e3120)));
                                                    let _e3158 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[0u];
                                                    let _e3159 = bitcast<f32>(_e3158);
                                                    let _e3164 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[(0u + 1u)];
                                                    let _e3165 = bitcast<f32>(_e3164);
                                                    let _e3170 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_105_[(0u + 2u)];
                                                    let _e3171 = bitcast<f32>(_e3170);
                                                    let _e3173 = length(vec3<f32>(_e3159, _e3165, _e3171));
                                                    if (_e3173 > 0f) {
                                                        if !((abs(_e3173) <= 3.4028235e38f)) {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[0u] = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 1u)] = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 2u)] = 0u;
                                                        } else {
                                                            let _e3192 = (1f / _e3173);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[0u] = bitcast<u32>((_e3159 * _e3192));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 1u)] = bitcast<u32>((_e3165 * _e3192));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 2u)] = bitcast<u32>((_e3171 * _e3192));
                                                        }
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[0u] = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 1u)] = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 2u)] = 0u;
                                                    }
                                                    let _e3222 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[0u];
                                                    let _e3230 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 1u)];
                                                    let _e3240 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 2u)];
                                                    if select(false, (bitcast<f32>(_e3240) == 0f), select(false, (bitcast<f32>(_e3230) == 0f), (bitcast<f32>(_e3222) == 0f))) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 0u;
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[0u] = bitcast<u32>(_e2936);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[(0u + 1u)] = bitcast<u32>(_e2937);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[(0u + 2u)] = bitcast<u32>(_e2938);
                                                        let _e3263 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[0u];
                                                        let _e3264 = bitcast<f32>(_e3263);
                                                        let _e3269 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[(0u + 1u)];
                                                        let _e3270 = bitcast<f32>(_e3269);
                                                        let _e3275 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_111_[(0u + 2u)];
                                                        let _e3276 = bitcast<f32>(_e3275);
                                                        let _e3279 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[0u];
                                                        let _e3280 = bitcast<f32>(_e3279);
                                                        let _e3285 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[(0u + 1u)];
                                                        let _e3286 = bitcast<f32>(_e3285);
                                                        let _e3291 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_u_desired[(0u + 2u)];
                                                        let _e3292 = bitcast<f32>(_e3291);
                                                        let _e3295 = dot(vec3<f32>(_e3264, _e3270, _e3276), vec3<f32>(_e3280, _e3286, _e3292));
                                                        if (_e3295 > 0.99999976f) {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        } else {
                                                            if (_e3295 < -0.99999976f) {
                                                                let _e3330 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e3276) & 2147483648u)));
                                                                let _e3333 = (-1f / (_e3276 + _e3330));
                                                                let _e3341 = sin(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e3341 * -(_e3270));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e3330 + ((_e3270 * _e3270) * _e3333)) * _e3341);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e3264 * _e3270) * _e3333) * _e3341);
                                                            } else {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e3295 + 1f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3264, _e3270, _e3276), vec3<f32>(_e3280, _e3286, _e3292)).z;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3264, _e3270, _e3276), vec3<f32>(_e3280, _e3286, _e3292)).y;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3264, _e3270, _e3276), vec3<f32>(_e3280, _e3286, _e3292)).x;
                                                            }
                                                        }
                                                        let _e3356 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3358 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3360 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3362 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_178_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3372 = (1f / sqrt(((_e3356 * _e3356) + ((_e3358 * _e3358) + ((_e3360 * _e3360) + (_e3362 * _e3362))))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[0u] = bitcast<u32>((_e3362 * _e3372));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 1u)] = bitcast<u32>((_e3360 * _e3372));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 2u)] = bitcast<u32>((_e3358 * _e3372));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 3u)] = bitcast<u32>((_e3356 * _e3372));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[0u] = bitcast<u32>(_e2979);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[(0u + 1u)] = bitcast<u32>(_e2980);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[(0u + 2u)] = bitcast<u32>(_e2981);
                                                        let _e3412 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 3u)];
                                                        let _e3413 = bitcast<f32>(_e3412);
                                                        let _e3416 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[0u];
                                                        let _e3417 = bitcast<f32>(_e3416);
                                                        let _e3422 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 1u)];
                                                        let _e3423 = bitcast<f32>(_e3422);
                                                        let _e3428 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 2u)];
                                                        let _e3429 = bitcast<f32>(_e3428);
                                                        let _e3434 = ((_e3413 * _e3413) - dot(vec3<f32>(_e3417, _e3423, _e3429), vec3<f32>(_e3417, _e3423, _e3429)));
                                                        let _e3437 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[0u];
                                                        let _e3438 = bitcast<f32>(_e3437);
                                                        let _e3443 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[(0u + 1u)];
                                                        let _e3444 = bitcast<f32>(_e3443);
                                                        let _e3449 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_114_[(0u + 2u)];
                                                        let _e3450 = bitcast<f32>(_e3449);
                                                        let _e3458 = (dot(vec3<f32>(_e3438, _e3444, _e3450), vec3<f32>(_e3417, _e3423, _e3429)) * 2f);
                                                        let _e3478 = (_e3413 * 2f);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[0u] = bitcast<u32>(((_e3478 * cross(vec3<f32>(_e3417, _e3423, _e3429), vec3<f32>(_e3438, _e3444, _e3450)).x) + ((_e3434 * _e3438) + (_e3417 * _e3458))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[(0u + 1u)] = bitcast<u32>((((_e3434 * _e3444) + (_e3423 * _e3458)) + (_e3478 * cross(vec3<f32>(_e3417, _e3423, _e3429), vec3<f32>(_e3438, _e3444, _e3450)).y)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[(0u + 2u)] = bitcast<u32>((((_e3434 * _e3450) + (_e3429 * _e3458)) + (_e3478 * cross(vec3<f32>(_e3417, _e3423, _e3429), vec3<f32>(_e3438, _e3444, _e3450)).z)));
                                                        let _e3500 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[0u];
                                                        let _e3501 = bitcast<f32>(_e3500);
                                                        let _e3506 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[(0u + 1u)];
                                                        let _e3507 = bitcast<f32>(_e3506);
                                                        let _e3512 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_113_[(0u + 2u)];
                                                        let _e3513 = bitcast<f32>(_e3512);
                                                        let _e3516 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[0u];
                                                        let _e3517 = bitcast<f32>(_e3516);
                                                        let _e3522 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 1u)];
                                                        let _e3523 = bitcast<f32>(_e3522);
                                                        let _e3528 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_v_desired[(0u + 2u)];
                                                        let _e3529 = bitcast<f32>(_e3528);
                                                        let _e3532 = dot(vec3<f32>(_e3501, _e3507, _e3513), vec3<f32>(_e3517, _e3523, _e3529));
                                                        if (_e3532 > 0.99999976f) {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        } else {
                                                            if (_e3532 < -0.99999976f) {
                                                                let _e3567 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e3513) & 2147483648u)));
                                                                let _e3570 = (-1f / (_e3513 + _e3567));
                                                                let _e3578 = sin(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e3578 * -(_e3507));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e3567 + ((_e3507 * _e3507) * _e3570)) * _e3578);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e3501 * _e3507) * _e3570) * _e3578);
                                                            } else {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e3532 + 1f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3501, _e3507, _e3513), vec3<f32>(_e3517, _e3523, _e3529)).z;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3501, _e3507, _e3513), vec3<f32>(_e3517, _e3523, _e3529)).y;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3501, _e3507, _e3513), vec3<f32>(_e3517, _e3523, _e3529)).x;
                                                            }
                                                        }
                                                        let _e3593 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3595 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3597 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3599 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_289_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3609 = (1f / sqrt(((_e3593 * _e3593) + ((_e3595 * _e3595) + ((_e3597 * _e3597) + (_e3599 * _e3599))))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[0u] = bitcast<u32>((_e3599 * _e3609));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 1u)] = bitcast<u32>((_e3597 * _e3609));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 2u)] = bitcast<u32>((_e3595 * _e3609));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 3u)] = bitcast<u32>((_e3593 * _e3609));
                                                        let _e3636 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[0u];
                                                        storage_0_4_[(_e2266 + 8u)] = _e3636;
                                                        let _e3645 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 1u)];
                                                        storage_0_4_[(_e2266 + 9u)] = _e3645;
                                                        let _e3654 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 2u)];
                                                        storage_0_4_[(_e2266 + 10u)] = _e3654;
                                                        let _e3663 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_root[(0u + 3u)];
                                                        storage_0_4_[(_e2266 + 11u)] = _e3663;
                                                        let _e3670 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[0u];
                                                        storage_0_4_[(_e2266 + 12u)] = _e3670;
                                                        let _e3679 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 1u)];
                                                        storage_0_4_[(_e2266 + 13u)] = _e3679;
                                                        let _e3688 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 2u)];
                                                        storage_0_4_[(_e2266 + 14u)] = _e3688;
                                                        let _e3697 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_delta_mid[(0u + 3u)];
                                                        storage_0_4_[(_e2266 + 15u)] = _e3697;
                                                        let _e3705 = storage_0_2_[((_e2472 * 20u) + _e62)];
                                                        if (_e3705 < _e2472) {
                                                            let _e3709 = ((_e3705 * 36u) + _e67);
                                                            let _e3714 = storage_0_4_[(_e3709 + 16u)];
                                                            let _e3719 = storage_0_4_[(_e3709 + 17u)];
                                                            let _e3724 = storage_0_4_[(_e3709 + 18u)];
                                                            let _e3729 = storage_0_4_[(_e3709 + 19u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_4 = _e3729;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_5 = _e3724;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_6 = _e3719;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_7 = _e3714;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_4 = 1065353216u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_5 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_6 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_7 = 0u;
                                                        }
                                                        let _e3743 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_4;
                                                        let _e3745 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_5;
                                                        let _e3747 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_6;
                                                        let _e3749 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_7;
                                                        storage_0_4_[_e2266] = _e3749;
                                                        storage_0_4_[(_e2266 + 1u)] = _e3747;
                                                        storage_0_4_[(_e2266 + 2u)] = _e3745;
                                                        storage_0_4_[(_e2266 + 3u)] = _e3743;
                                                        let _e3771 = storage_0_2_[((_e2477 * 20u) + _e62)];
                                                        if (_e3771 < _e2477) {
                                                            let _e3775 = ((_e3771 * 36u) + _e67);
                                                            let _e3780 = storage_0_4_[(_e3775 + 16u)];
                                                            let _e3785 = storage_0_4_[(_e3775 + 17u)];
                                                            let _e3790 = storage_0_4_[(_e3775 + 18u)];
                                                            let _e3795 = storage_0_4_[(_e3775 + 19u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_ = _e3795;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_1 = _e3790;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_2 = _e3785;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_3 = _e3780;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_ = 1065353216u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_1 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_2 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_3 = 0u;
                                                        }
                                                        let _e3809 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_;
                                                        let _e3811 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_1;
                                                        let _e3813 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_2;
                                                        let _e3815 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_3;
                                                        storage_0_4_[(_e2266 + 4u)] = _e3815;
                                                        storage_0_4_[(_e2266 + 5u)] = _e3813;
                                                        storage_0_4_[(_e2266 + 6u)] = _e3811;
                                                        storage_0_4_[(_e2266 + 7u)] = _e3809;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                    }
                                                    let _e3833 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e3833;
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
                    let _e3840 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_ret[0u] = _e3840;
                    let _e3845 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_37_u002e_ret[0u];
                    if (_e3845 == 0u) {
                    } else {
                        let _e3850 = storage_0_4_[_e2266];
                        let _e3851 = bitcast<f32>(_e3850);
                        let _e3854 = storage_0_4_[(_e2266 + 1u)];
                        let _e3855 = bitcast<f32>(_e3854);
                        let _e3858 = storage_0_4_[(_e2266 + 2u)];
                        let _e3859 = bitcast<f32>(_e3858);
                        let _e3862 = storage_0_4_[(_e2266 + 3u)];
                        let _e3863 = bitcast<f32>(_e3862);
                        let _e3866 = storage_0_4_[_e2282];
                        let _e3867 = bitcast<f32>(_e3866);
                        let _e3870 = storage_0_4_[_e2284];
                        let _e3871 = bitcast<f32>(_e3870);
                        let _e3874 = storage_0_4_[_e2286];
                        let _e3875 = bitcast<f32>(_e3874);
                        let _e3878 = storage_0_4_[_e2288];
                        let _e3879 = bitcast<f32>(_e3878);
                        let _e3882 = storage_0_4_[(_e2266 + 4u)];
                        let _e3883 = bitcast<f32>(_e3882);
                        let _e3886 = storage_0_4_[(_e2266 + 5u)];
                        let _e3887 = bitcast<f32>(_e3886);
                        let _e3890 = storage_0_4_[(_e2266 + 6u)];
                        let _e3891 = bitcast<f32>(_e3890);
                        let _e3894 = storage_0_4_[(_e2266 + 7u)];
                        let _e3895 = bitcast<f32>(_e3894);
                        let _e3902 = (((_e3871 * _e3891) + ((_e3879 * _e3883) + (_e3867 * _e3895))) - (_e3875 * _e3887));
                        let _e3909 = ((_e3875 * _e3883) + (((_e3879 * _e3887) - (_e3867 * _e3891)) + (_e3871 * _e3895)));
                        let _e3916 = ((_e3875 * _e3895) + (((_e3867 * _e3887) + (_e3879 * _e3891)) - (_e3871 * _e3883)));
                        let _e3923 = ((((_e3879 * _e3895) - (_e3867 * _e3883)) - (_e3871 * _e3887)) - (_e3875 * _e3891));
                        let _e3926 = storage_0_4_[_e2282];
                        let _e3927 = bitcast<f32>(_e3926);
                        let _e3930 = storage_0_4_[_e2284];
                        let _e3931 = bitcast<f32>(_e3930);
                        let _e3934 = storage_0_4_[_e2286];
                        let _e3935 = bitcast<f32>(_e3934);
                        let _e3938 = storage_0_4_[_e2288];
                        let _e3939 = bitcast<f32>(_e3938);
                        let _e3942 = storage_0_4_[(_e2266 + 12u)];
                        let _e3943 = bitcast<f32>(_e3942);
                        let _e3946 = storage_0_4_[(_e2266 + 13u)];
                        let _e3947 = bitcast<f32>(_e3946);
                        let _e3950 = storage_0_4_[(_e2266 + 14u)];
                        let _e3951 = bitcast<f32>(_e3950);
                        let _e3954 = storage_0_4_[(_e2266 + 15u)];
                        let _e3955 = bitcast<f32>(_e3954);
                        let _e3958 = ((_e2383 * 36u) + _e67);
                        let _e3960 = (_e3958 + 4u);
                        let _e3963 = storage_0_4_[_e3960];
                        let _e3964 = bitcast<f32>(_e3963);
                        let _e3966 = (_e3958 + 5u);
                        let _e3969 = storage_0_4_[_e3966];
                        let _e3970 = bitcast<f32>(_e3969);
                        let _e3972 = (_e3958 + 6u);
                        let _e3975 = storage_0_4_[_e3972];
                        let _e3976 = bitcast<f32>(_e3975);
                        let _e3978 = (_e3958 + 7u);
                        let _e3981 = storage_0_4_[_e3978];
                        let _e3982 = bitcast<f32>(_e3981);
                        root_local[0u] = _e3963;
                        root_local[(0u + 1u)] = _e3969;
                        root_local[(0u + 2u)] = _e3975;
                        root_local[(0u + 3u)] = _e3981;
                        let _e3993 = ((_e2388 * 36u) + _e67);
                        let _e3995 = (_e3993 + 4u);
                        let _e3998 = storage_0_4_[_e3995];
                        let _e3999 = bitcast<f32>(_e3998);
                        let _e4001 = (_e3993 + 5u);
                        let _e4004 = storage_0_4_[_e4001];
                        let _e4005 = bitcast<f32>(_e4004);
                        let _e4007 = (_e3993 + 6u);
                        let _e4010 = storage_0_4_[_e4007];
                        let _e4011 = bitcast<f32>(_e4010);
                        let _e4013 = (_e3993 + 7u);
                        let _e4016 = storage_0_4_[_e4013];
                        let _e4017 = bitcast<f32>(_e4016);
                        mid_local[0u] = _e3998;
                        mid_local[(0u + 1u)] = _e4004;
                        mid_local[(0u + 2u)] = _e4010;
                        mid_local[(0u + 3u)] = _e4016;
                        let _e4032 = ((((_e3851 * _e3851) + (_e3855 * _e3855)) + (_e3859 * _e3859)) + (_e3863 * _e3863));
                        let _e4034 = (-(_e3851) / _e4032);
                        let _e4036 = (-(_e3855) / _e4032);
                        let _e4038 = (-(_e3859) / _e4032);
                        let _e4039 = (_e3863 / _e4032);
                        let _e4046 = (((_e4036 * _e3935) + ((_e4039 * _e3927) + (_e4034 * _e3939))) - (_e4038 * _e3931));
                        let _e4053 = ((_e4038 * _e3927) + (((_e4039 * _e3931) - (_e4034 * _e3935)) + (_e4036 * _e3939)));
                        let _e4060 = ((_e4038 * _e3939) + (((_e4034 * _e3931) + (_e4039 * _e3935)) - (_e4036 * _e3927)));
                        let _e4067 = ((((_e4039 * _e3939) - (_e4034 * _e3927)) - (_e4036 * _e3931)) - (_e4038 * _e3935));
                        let _e4074 = (((_e4053 * _e3859) + ((_e4067 * _e3851) + (_e4046 * _e3863))) - (_e4060 * _e3855));
                        let _e4081 = ((_e4060 * _e3851) + ((_e4053 * _e3863) + ((_e4067 * _e3855) - (_e4046 * _e3859))));
                        let _e4088 = ((_e4060 * _e3863) + (((_e4046 * _e3855) + (_e4067 * _e3859)) - (_e4053 * _e3851)));
                        let _e4095 = ((((_e4067 * _e3863) - (_e4046 * _e3851)) - (_e4053 * _e3855)) - (_e4060 * _e3859));
                        solved_root[0u] = bitcast<u32>((((_e4081 * _e3976) + ((_e4095 * _e3964) + (_e4074 * _e3982))) - (_e4088 * _e3970)));
                        solved_root[(0u + 1u)] = bitcast<u32>(((_e4088 * _e3964) + (((_e4095 * _e3970) - (_e4074 * _e3976)) + (_e4081 * _e3982))));
                        solved_root[(0u + 2u)] = bitcast<u32>(((_e4088 * _e3982) + (((_e4074 * _e3970) + (_e4095 * _e3976)) - (_e4081 * _e3964))));
                        solved_root[(0u + 3u)] = bitcast<u32>(((((_e4095 * _e3982) - (_e4074 * _e3964)) - (_e4081 * _e3970)) - (_e4088 * _e3976)));
                        let _e4142 = ((_e3923 * _e3923) + ((_e3916 * _e3916) + ((_e3909 * _e3909) + (_e3902 * _e3902))));
                        let _e4144 = (-(_e3902) / _e4142);
                        let _e4146 = (-(_e3909) / _e4142);
                        let _e4148 = (-(_e3916) / _e4142);
                        let _e4149 = (_e3923 / _e4142);
                        let _e4156 = (((_e4146 * _e3951) + ((_e4149 * _e3943) + (_e4144 * _e3955))) - (_e4148 * _e3947));
                        let _e4163 = ((_e4148 * _e3943) + ((_e4146 * _e3955) + ((_e4149 * _e3947) - (_e4144 * _e3951))));
                        let _e4170 = ((_e4148 * _e3955) + (((_e4144 * _e3947) + (_e4149 * _e3951)) - (_e4146 * _e3943)));
                        let _e4177 = ((((_e4149 * _e3955) - (_e4144 * _e3943)) - (_e4146 * _e3947)) - (_e4148 * _e3951));
                        let _e4184 = (((_e3916 * _e4163) + ((_e3902 * _e4177) + (_e3923 * _e4156))) - (_e3909 * _e4170));
                        let _e4191 = ((_e3902 * _e4170) + ((_e3923 * _e4163) + ((_e3909 * _e4177) - (_e3916 * _e4156))));
                        let _e4198 = ((_e3923 * _e4170) + (((_e3909 * _e4156) + (_e3916 * _e4177)) - (_e3902 * _e4163)));
                        let _e4205 = ((((_e3923 * _e4177) - (_e3902 * _e4156)) - (_e3909 * _e4163)) - (_e3916 * _e4170));
                        solved_mid[0u] = bitcast<u32>((((_e4191 * _e4011) + ((_e4205 * _e3999) + (_e4184 * _e4017))) - (_e4198 * _e4005)));
                        solved_mid[(0u + 1u)] = bitcast<u32>(((_e4198 * _e3999) + (((_e4205 * _e4005) - (_e4184 * _e4011)) + (_e4191 * _e4017))));
                        solved_mid[(0u + 2u)] = bitcast<u32>(((_e4198 * _e4017) + (((_e4184 * _e4005) + (_e4205 * _e4011)) - (_e4191 * _e3999))));
                        solved_mid[(0u + 3u)] = bitcast<u32>(((((_e4205 * _e4017) - (_e4184 * _e3999)) - (_e4191 * _e4005)) - (_e4198 * _e4011)));
                        if !((_e2399 >= 1f)) {
                            let _e4251 = root_local[0u];
                            let _e4252 = bitcast<f32>(_e4251);
                            let _e4255 = solved_root[0u];
                            let _e4256 = bitcast<f32>(_e4255);
                            let _e4262 = root_local[(0u + 1u)];
                            let _e4263 = bitcast<f32>(_e4262);
                            let _e4268 = solved_root[(0u + 1u)];
                            let _e4269 = bitcast<f32>(_e4268);
                            let _e4276 = root_local[(0u + 2u)];
                            let _e4277 = bitcast<f32>(_e4276);
                            let _e4282 = solved_root[(0u + 2u)];
                            let _e4283 = bitcast<f32>(_e4282);
                            let _e4290 = root_local[(0u + 3u)];
                            let _e4291 = bitcast<f32>(_e4290);
                            let _e4296 = solved_root[(0u + 3u)];
                            let _e4297 = bitcast<f32>(_e4296);
                            let _e4299 = ((((_e4252 * _e4256) + (_e4263 * _e4269)) + (_e4277 * _e4283)) + (_e4291 * _e4297));
                            if (_e4299 < 0f) {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e4297);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e4283);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e4269);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e4256);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e4299);
                            } else {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e4297;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e4283;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e4269;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e4256;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e4299;
                            }
                            let _e4318 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                            let _e4320 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                            let _e4322 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                            let _e4324 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                            let _e4326 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                            if (_e4326 > 0.9999999f) {
                                let _e4330 = (1f - _e2399);
                                let _e4333 = ((_e4330 * _e4252) + (_e2399 * _e4324));
                                let _e4336 = ((_e4330 * _e4263) + (_e2399 * _e4322));
                                let _e4339 = ((_e4330 * _e4277) + (_e2399 * _e4320));
                                let _e4342 = ((_e4330 * _e4291) + (_e2399 * _e4318));
                                let _e4352 = (1f / sqrt(((_e4342 * _e4342) + ((_e4339 * _e4339) + ((_e4336 * _e4336) + (_e4333 * _e4333))))));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4342 * _e4352);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e4339 * _e4352);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e4336 * _e4352);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e4333 * _e4352);
                            } else {
                                let _e4367 = select(_e4326, -(_e4326), (_e4326 < 0f));
                                let _e4369 = (1f - _e4367);
                                let _e4397 = (((_e4367 * ((_e4367 * ((_e4367 * ((_e4367 * ((_e4367 * ((_e4367 * (0.00667009f - (_e4367 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e4369, 0f, (_e4369 < 0f))));
                                let _e4400 = select(_e4397, (3.1415927f - _e4397), !((_e4326 >= 0f)));
                                let _e4404 = sin(((1f - _e2399) * _e4400));
                                let _e4406 = sin((_e2399 * _e4400));
                                let _e4409 = (1f / sin(_e4400));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e4291 * _e4404) + (_e4318 * _e4406)) * _e4409);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e4277 * _e4404) + (_e4320 * _e4406)) * _e4409);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e4263 * _e4404) + (_e4322 * _e4406)) * _e4409);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4252 * _e4404) + (_e4324 * _e4406)) * _e4409);
                            }
                            let _e4431 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                            let _e4433 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                            let _e4435 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                            let _e4437 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                            root_value[0u] = bitcast<u32>(_e4437);
                            root_value[(0u + 1u)] = bitcast<u32>(_e4435);
                            root_value[(0u + 2u)] = bitcast<u32>(_e4433);
                            root_value[(0u + 3u)] = bitcast<u32>(_e4431);
                            let _e4458 = mid_local[0u];
                            let _e4459 = bitcast<f32>(_e4458);
                            let _e4462 = solved_mid[0u];
                            let _e4463 = bitcast<f32>(_e4462);
                            let _e4469 = mid_local[(0u + 1u)];
                            let _e4470 = bitcast<f32>(_e4469);
                            let _e4475 = solved_mid[(0u + 1u)];
                            let _e4476 = bitcast<f32>(_e4475);
                            let _e4483 = mid_local[(0u + 2u)];
                            let _e4484 = bitcast<f32>(_e4483);
                            let _e4489 = solved_mid[(0u + 2u)];
                            let _e4490 = bitcast<f32>(_e4489);
                            let _e4497 = mid_local[(0u + 3u)];
                            let _e4498 = bitcast<f32>(_e4497);
                            let _e4503 = solved_mid[(0u + 3u)];
                            let _e4504 = bitcast<f32>(_e4503);
                            let _e4506 = ((((_e4459 * _e4463) + (_e4470 * _e4476)) + (_e4484 * _e4490)) + (_e4498 * _e4504));
                            if (_e4506 < 0f) {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e4504);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e4490);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e4476);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e4463);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e4506);
                            } else {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e4504;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e4490;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e4476;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e4463;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e4506;
                            }
                            let _e4525 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                            let _e4527 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                            let _e4529 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                            let _e4531 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                            let _e4533 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                            if (_e4533 > 0.9999999f) {
                                let _e4537 = (1f - _e2399);
                                let _e4540 = ((_e4537 * _e4459) + (_e2399 * _e4531));
                                let _e4543 = ((_e4537 * _e4470) + (_e2399 * _e4529));
                                let _e4546 = ((_e4537 * _e4484) + (_e2399 * _e4527));
                                let _e4549 = ((_e4537 * _e4498) + (_e2399 * _e4525));
                                let _e4559 = (1f / sqrt(((_e4549 * _e4549) + ((_e4546 * _e4546) + ((_e4543 * _e4543) + (_e4540 * _e4540))))));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4549 * _e4559);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e4546 * _e4559);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e4543 * _e4559);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e4540 * _e4559);
                            } else {
                                let _e4574 = select(_e4533, -(_e4533), (_e4533 < 0f));
                                let _e4576 = (1f - _e4574);
                                let _e4604 = (((_e4574 * ((_e4574 * ((_e4574 * ((_e4574 * ((_e4574 * ((_e4574 * (0.00667009f - (_e4574 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e4576, 0f, (_e4576 < 0f))));
                                let _e4607 = select(_e4604, (3.1415927f - _e4604), !((_e4533 >= 0f)));
                                let _e4611 = sin(((1f - _e2399) * _e4607));
                                let _e4613 = sin((_e2399 * _e4607));
                                let _e4616 = (1f / sin(_e4607));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e4498 * _e4611) + (_e4525 * _e4613)) * _e4616);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e4484 * _e4611) + (_e4527 * _e4613)) * _e4616);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e4470 * _e4611) + (_e4529 * _e4613)) * _e4616);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4459 * _e4611) + (_e4531 * _e4613)) * _e4616);
                            }
                            let _e4638 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                            let _e4640 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                            let _e4642 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                            let _e4644 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_197_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                            mid_value[0u] = bitcast<u32>(_e4644);
                            mid_value[(0u + 1u)] = bitcast<u32>(_e4642);
                            mid_value[(0u + 2u)] = bitcast<u32>(_e4640);
                            mid_value[(0u + 3u)] = bitcast<u32>(_e4638);
                        } else {
                            let _e4665 = solved_root[0u];
                            root_value[0u] = _e4665;
                            let _e4672 = solved_root[(0u + 1u)];
                            root_value[(0u + 1u)] = _e4672;
                            let _e4681 = solved_root[(0u + 2u)];
                            root_value[(0u + 2u)] = _e4681;
                            let _e4690 = solved_root[(0u + 3u)];
                            root_value[(0u + 3u)] = _e4690;
                            let _e4697 = solved_mid[0u];
                            mid_value[0u] = _e4697;
                            let _e4704 = solved_mid[(0u + 1u)];
                            mid_value[(0u + 1u)] = _e4704;
                            let _e4713 = solved_mid[(0u + 2u)];
                            mid_value[(0u + 2u)] = _e4713;
                            let _e4722 = solved_mid[(0u + 3u)];
                            mid_value[(0u + 3u)] = _e4722;
                        }
                        let _e4729 = root_value[0u];
                        storage_0_4_[_e3960] = _e4729;
                        let _e4734 = root_value[(0u + 1u)];
                        storage_0_4_[_e3966] = _e4734;
                        let _e4739 = root_value[(0u + 2u)];
                        storage_0_4_[_e3972] = _e4739;
                        let _e4744 = root_value[(0u + 3u)];
                        storage_0_4_[_e3978] = _e4744;
                        let _e4749 = mid_value[0u];
                        storage_0_4_[_e3995] = _e4749;
                        let _e4754 = mid_value[(0u + 1u)];
                        storage_0_4_[_e4001] = _e4754;
                        let _e4759 = mid_value[(0u + 2u)];
                        storage_0_4_[_e4007] = _e4759;
                        let _e4764 = mid_value[(0u + 3u)];
                        storage_0_4_[_e4013] = _e4764;
                    }
                }
                case 1u: {
                    let _e4771 = storage_0_3_[(_e2375 + 1u)];
                    let _e4776 = storage_0_3_[(_e2375 + 12u)];
                    let _e4777 = bitcast<f32>(_e4776);
                    let _e4782 = storage_0_3_[(_e2375 + 4u)];
                    let _e4783 = bitcast<f32>(_e4782);
                    let _e4788 = storage_0_3_[(_e2375 + 5u)];
                    let _e4789 = bitcast<f32>(_e4788);
                    let _e4794 = storage_0_3_[(_e2375 + 6u)];
                    let _e4795 = bitcast<f32>(_e4794);
                    let _e4800 = storage_0_3_[(_e2375 + 8u)];
                    let _e4801 = bitcast<f32>(_e4800);
                    let _e4806 = storage_0_3_[(_e2375 + 9u)];
                    let _e4807 = bitcast<f32>(_e4806);
                    let _e4812 = storage_0_3_[(_e2375 + 10u)];
                    let _e4813 = bitcast<f32>(_e4812);
                    aim[0u] = _e4800;
                    aim[(0u + 1u)] = _e4806;
                    aim[(0u + 2u)] = _e4812;
                    if ((_e4771 >= _e82) | (_e4777 <= 0f)) {
                    } else {
                        if !((abs(_e4783) <= 3.4028235e38f)) {
                        } else {
                            if !((abs(_e4789) <= 3.4028235e38f)) {
                            } else {
                                if !((abs(_e4795) <= 3.4028235e38f)) {
                                } else {
                                    if ((!((abs(_e4801) <= 3.4028235e38f)) | !((abs(_e4807) <= 3.4028235e38f))) | !((abs(_e4813) <= 3.4028235e38f))) {
                                    } else {
                                        if (dot(vec3<f32>(_e4801, _e4807, _e4813), vec3<f32>(_e4801, _e4807, _e4813)) > 0.000000000001f) {
                                            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e67, _e62, _e82);
                                            let _e4857 = ((_e4771 * 36u) + _e67);
                                            let _e4862 = storage_0_4_[(_e4857 + 12u)];
                                            let _e4868 = storage_0_4_[(_e4857 + 13u)];
                                            let _e4874 = storage_0_4_[(_e4857 + 14u)];
                                            let _e4876 = (_e4783 - bitcast<f32>(_e4862));
                                            let _e4877 = (_e4789 - bitcast<f32>(_e4868));
                                            let _e4878 = (_e4795 - bitcast<f32>(_e4874));
                                            offset[0u] = bitcast<u32>(_e4876);
                                            offset[(0u + 1u)] = bitcast<u32>(_e4877);
                                            offset[(0u + 2u)] = bitcast<u32>(_e4878);
                                            let _e4892 = storage_0_4_[(_e4857 + 16u)];
                                            let _e4897 = storage_0_4_[(_e4857 + 17u)];
                                            let _e4902 = storage_0_4_[(_e4857 + 18u)];
                                            let _e4907 = storage_0_4_[(_e4857 + 19u)];
                                            _29_[0u] = _e4892;
                                            _29_[(0u + 1u)] = _e4897;
                                            _29_[(0u + 2u)] = _e4902;
                                            _29_[(0u + 3u)] = _e4907;
                                            let _e4920 = _29_[(0u + 3u)];
                                            let _e4921 = bitcast<f32>(_e4920);
                                            let _e4924 = _29_[0u];
                                            let _e4925 = bitcast<f32>(_e4924);
                                            let _e4930 = _29_[(0u + 1u)];
                                            let _e4931 = bitcast<f32>(_e4930);
                                            let _e4936 = _29_[(0u + 2u)];
                                            let _e4937 = bitcast<f32>(_e4936);
                                            let _e4942 = ((_e4921 * _e4921) - dot(vec3<f32>(_e4925, _e4931, _e4937), vec3<f32>(_e4925, _e4931, _e4937)));
                                            let _e4945 = aim[0u];
                                            let _e4946 = bitcast<f32>(_e4945);
                                            let _e4951 = aim[(0u + 1u)];
                                            let _e4952 = bitcast<f32>(_e4951);
                                            let _e4957 = aim[(0u + 2u)];
                                            let _e4958 = bitcast<f32>(_e4957);
                                            let _e4966 = (dot(vec3<f32>(_e4946, _e4952, _e4958), vec3<f32>(_e4925, _e4931, _e4937)) * 2f);
                                            let _e4986 = (_e4921 * 2f);
                                            current_1[0u] = bitcast<u32>(((_e4986 * cross(vec3<f32>(_e4925, _e4931, _e4937), vec3<f32>(_e4946, _e4952, _e4958)).x) + ((_e4942 * _e4946) + (_e4925 * _e4966))));
                                            current_1[(0u + 1u)] = bitcast<u32>((((_e4942 * _e4952) + (_e4931 * _e4966)) + (_e4986 * cross(vec3<f32>(_e4925, _e4931, _e4937), vec3<f32>(_e4946, _e4952, _e4958)).y)));
                                            current_1[(0u + 2u)] = bitcast<u32>((((_e4942 * _e4958) + (_e4937 * _e4966)) + (_e4986 * cross(vec3<f32>(_e4925, _e4931, _e4937), vec3<f32>(_e4946, _e4952, _e4958)).z)));
                                            if ((!((abs(_e4876) <= 3.4028235e38f)) | !((abs(_e4877) <= 3.4028235e38f))) | !((abs(_e4878) <= 3.4028235e38f))) {
                                            } else {
                                                if (dot(vec3<f32>(_e4876, _e4877, _e4878), vec3<f32>(_e4876, _e4877, _e4878)) > 0.000000000001f) {
                                                    let _e5027 = current_1[0u];
                                                    let _e5028 = bitcast<f32>(_e5027);
                                                    let _e5031 = current_1[(0u + 1u)];
                                                    let _e5032 = bitcast<f32>(_e5031);
                                                    let _e5035 = current_1[(0u + 2u)];
                                                    let _e5036 = bitcast<f32>(_e5035);
                                                    if ((!((abs(_e5028) <= 3.4028235e38f)) | !((abs(_e5032) <= 3.4028235e38f))) | !((abs(_e5036) <= 3.4028235e38f))) {
                                                    } else {
                                                        if (dot(vec3<f32>(_e5028, _e5032, _e5036), vec3<f32>(_e5028, _e5032, _e5036)) > 0.000000000001f) {
                                                            let _e5061 = current_1[0u];
                                                            let _e5062 = bitcast<f32>(_e5061);
                                                            let _e5067 = current_1[(0u + 1u)];
                                                            let _e5068 = bitcast<f32>(_e5067);
                                                            let _e5073 = current_1[(0u + 2u)];
                                                            let _e5074 = bitcast<f32>(_e5073);
                                                            let _e5078 = (1f / length(vec3<f32>(_e5062, _e5068, _e5074)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[0u] = bitcast<u32>((_e5062 * _e5078));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 1u)] = bitcast<u32>((_e5068 * _e5078));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 2u)] = bitcast<u32>((_e5074 * _e5078));
                                                            let _e5097 = offset[0u];
                                                            let _e5098 = bitcast<f32>(_e5097);
                                                            let _e5103 = offset[(0u + 1u)];
                                                            let _e5104 = bitcast<f32>(_e5103);
                                                            let _e5109 = offset[(0u + 2u)];
                                                            let _e5110 = bitcast<f32>(_e5109);
                                                            let _e5114 = (1f / length(vec3<f32>(_e5098, _e5104, _e5110)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[0u] = bitcast<u32>((_e5098 * _e5114));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 1u)] = bitcast<u32>((_e5104 * _e5114));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 2u)] = bitcast<u32>((_e5110 * _e5114));
                                                            let _e5133 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[0u];
                                                            let _e5134 = bitcast<f32>(_e5133);
                                                            let _e5139 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 1u)];
                                                            let _e5140 = bitcast<f32>(_e5139);
                                                            let _e5145 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 2u)];
                                                            let _e5146 = bitcast<f32>(_e5145);
                                                            let _e5149 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[0u];
                                                            let _e5150 = bitcast<f32>(_e5149);
                                                            let _e5155 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 1u)];
                                                            let _e5156 = bitcast<f32>(_e5155);
                                                            let _e5161 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 2u)];
                                                            let _e5162 = bitcast<f32>(_e5161);
                                                            let _e5165 = dot(vec3<f32>(_e5134, _e5140, _e5146), vec3<f32>(_e5150, _e5156, _e5162));
                                                            if (_e5165 > 0.99999976f) {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            } else {
                                                                if (_e5165 < -0.99999976f) {
                                                                    let _e5200 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e5146) & 2147483648u)));
                                                                    let _e5203 = (-1f / (_e5146 + _e5200));
                                                                    let _e5211 = sin(1.5707964f);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e5211 * -(_e5140));
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e5200 + ((_e5140 * _e5140) * _e5203)) * _e5211);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e5134 * _e5140) * _e5203) * _e5211);
                                                                } else {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e5165 + 1f);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5134, _e5140, _e5146), vec3<f32>(_e5150, _e5156, _e5162)).z;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5134, _e5140, _e5146), vec3<f32>(_e5150, _e5156, _e5162)).y;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5134, _e5140, _e5146), vec3<f32>(_e5150, _e5156, _e5162)).x;
                                                                }
                                                            }
                                                            let _e5226 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5228 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5230 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5232 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5242 = (1f / sqrt(((_e5226 * _e5226) + ((_e5228 * _e5228) + ((_e5230 * _e5230) + (_e5232 * _e5232))))));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[0u] = bitcast<u32>((_e5232 * _e5242));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 1u)] = bitcast<u32>((_e5230 * _e5242));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 2u)] = bitcast<u32>((_e5228 * _e5242));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 3u)] = bitcast<u32>((_e5226 * _e5242));
                                                            let _e5270 = storage_0_2_[((_e4771 * 20u) + _e62)];
                                                            if (_e5270 < _e4771) {
                                                                let _e5274 = ((_e5270 * 36u) + _e67);
                                                                let _e5279 = storage_0_4_[(_e5274 + 16u)];
                                                                let _e5285 = storage_0_4_[(_e5274 + 17u)];
                                                                let _e5291 = storage_0_4_[(_e5274 + 18u)];
                                                                let _e5297 = storage_0_4_[(_e5274 + 19u)];
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5297);
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5291);
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5285);
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5279);
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            }
                                                            let _e5312 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5314 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5316 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5318 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5325 = ((_e5312 * _e5312) + ((_e5314 * _e5314) + ((_e5316 * _e5316) + (_e5318 * _e5318))));
                                                            let _e5327 = (-(_e5318) / _e5325);
                                                            let _e5329 = (-(_e5316) / _e5325);
                                                            let _e5331 = (-(_e5314) / _e5325);
                                                            let _e5332 = (_e5312 / _e5325);
                                                            let _e5335 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[0u];
                                                            let _e5336 = bitcast<f32>(_e5335);
                                                            let _e5341 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 1u)];
                                                            let _e5342 = bitcast<f32>(_e5341);
                                                            let _e5347 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 2u)];
                                                            let _e5348 = bitcast<f32>(_e5347);
                                                            let _e5353 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 3u)];
                                                            let _e5354 = bitcast<f32>(_e5353);
                                                            let _e5361 = (((_e5348 * _e5329) + ((_e5336 * _e5332) + (_e5354 * _e5327))) - (_e5342 * _e5331));
                                                            let _e5368 = ((_e5336 * _e5331) + ((_e5354 * _e5329) + ((_e5342 * _e5332) - (_e5348 * _e5327))));
                                                            let _e5375 = ((_e5354 * _e5331) + (((_e5342 * _e5327) + (_e5348 * _e5332)) - (_e5336 * _e5329)));
                                                            let _e5382 = ((((_e5354 * _e5332) - (_e5336 * _e5327)) - (_e5342 * _e5329)) - (_e5348 * _e5331));
                                                            let _e5385 = ((_e4771 * 36u) + _e67);
                                                            let _e5390 = storage_0_4_[(_e5385 + 16u)];
                                                            let _e5391 = bitcast<f32>(_e5390);
                                                            let _e5396 = storage_0_4_[(_e5385 + 17u)];
                                                            let _e5397 = bitcast<f32>(_e5396);
                                                            let _e5402 = storage_0_4_[(_e5385 + 18u)];
                                                            let _e5403 = bitcast<f32>(_e5402);
                                                            let _e5408 = storage_0_4_[(_e5385 + 19u)];
                                                            let _e5409 = bitcast<f32>(_e5408);
                                                            solved_1[0u] = bitcast<u32>((((_e5368 * _e5403) + ((_e5382 * _e5391) + (_e5361 * _e5409))) - (_e5375 * _e5397)));
                                                            solved_1[(0u + 1u)] = bitcast<u32>(((_e5375 * _e5391) + ((_e5368 * _e5409) + ((_e5382 * _e5397) - (_e5361 * _e5403)))));
                                                            solved_1[(0u + 2u)] = bitcast<u32>(((_e5375 * _e5409) + (((_e5361 * _e5397) + (_e5382 * _e5403)) - (_e5368 * _e5391))));
                                                            solved_1[(0u + 3u)] = bitcast<u32>(((((_e5382 * _e5409) - (_e5361 * _e5391)) - (_e5368 * _e5397)) - (_e5375 * _e5403)));
                                                            let _e5457 = (_e4857 + 4u);
                                                            let _e5460 = storage_0_4_[_e5457];
                                                            let _e5462 = (_e4857 + 5u);
                                                            let _e5465 = storage_0_4_[_e5462];
                                                            let _e5467 = (_e4857 + 6u);
                                                            let _e5470 = storage_0_4_[_e5467];
                                                            let _e5472 = (_e4857 + 7u);
                                                            let _e5475 = storage_0_4_[_e5472];
                                                            local_1[0u] = _e5460;
                                                            local_1[(0u + 1u)] = _e5465;
                                                            local_1[(0u + 2u)] = _e5470;
                                                            local_1[(0u + 3u)] = _e5475;
                                                            if !((_e4777 >= 1f)) {
                                                                let _e5489 = local_1[0u];
                                                                let _e5490 = bitcast<f32>(_e5489);
                                                                let _e5493 = solved_1[0u];
                                                                let _e5494 = bitcast<f32>(_e5493);
                                                                let _e5500 = local_1[(0u + 1u)];
                                                                let _e5501 = bitcast<f32>(_e5500);
                                                                let _e5506 = solved_1[(0u + 1u)];
                                                                let _e5507 = bitcast<f32>(_e5506);
                                                                let _e5514 = local_1[(0u + 2u)];
                                                                let _e5515 = bitcast<f32>(_e5514);
                                                                let _e5520 = solved_1[(0u + 2u)];
                                                                let _e5521 = bitcast<f32>(_e5520);
                                                                let _e5528 = local_1[(0u + 3u)];
                                                                let _e5529 = bitcast<f32>(_e5528);
                                                                let _e5534 = solved_1[(0u + 3u)];
                                                                let _e5535 = bitcast<f32>(_e5534);
                                                                let _e5537 = ((((_e5490 * _e5494) + (_e5501 * _e5507)) + (_e5515 * _e5521)) + (_e5529 * _e5535));
                                                                if (_e5537 < 0f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e5535);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e5521);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e5507);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e5494);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e5537);
                                                                } else {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e5535;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e5521;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e5507;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e5494;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e5537;
                                                                }
                                                                let _e5556 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5558 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5560 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5562 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5564 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                                if (_e5564 > 0.9999999f) {
                                                                    let _e5568 = (1f - _e4777);
                                                                    let _e5571 = ((_e5568 * _e5490) + (_e4777 * _e5562));
                                                                    let _e5574 = ((_e5568 * _e5501) + (_e4777 * _e5560));
                                                                    let _e5577 = ((_e5568 * _e5515) + (_e4777 * _e5558));
                                                                    let _e5580 = ((_e5568 * _e5529) + (_e4777 * _e5556));
                                                                    let _e5590 = (1f / sqrt(((_e5580 * _e5580) + ((_e5577 * _e5577) + ((_e5574 * _e5574) + (_e5571 * _e5571))))));
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e5580 * _e5590);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e5577 * _e5590);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e5574 * _e5590);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e5571 * _e5590);
                                                                } else {
                                                                    let _e5605 = select(_e5564, -(_e5564), (_e5564 < 0f));
                                                                    let _e5607 = (1f - _e5605);
                                                                    let _e5635 = (((_e5605 * ((_e5605 * ((_e5605 * ((_e5605 * ((_e5605 * ((_e5605 * (0.00667009f - (_e5605 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e5607, 0f, (_e5607 < 0f))));
                                                                    let _e5638 = select(_e5635, (3.1415927f - _e5635), !((_e5564 >= 0f)));
                                                                    let _e5642 = sin(((1f - _e4777) * _e5638));
                                                                    let _e5644 = sin((_e4777 * _e5638));
                                                                    let _e5647 = (1f / sin(_e5638));
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e5529 * _e5642) + (_e5556 * _e5644)) * _e5647);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e5515 * _e5642) + (_e5558 * _e5644)) * _e5647);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e5501 * _e5642) + (_e5560 * _e5644)) * _e5647);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e5490 * _e5642) + (_e5562 * _e5644)) * _e5647);
                                                                }
                                                                let _e5669 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5671 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5673 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5675 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_41_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                value[0u] = bitcast<u32>(_e5675);
                                                                value[(0u + 1u)] = bitcast<u32>(_e5673);
                                                                value[(0u + 2u)] = bitcast<u32>(_e5671);
                                                                value[(0u + 3u)] = bitcast<u32>(_e5669);
                                                            } else {
                                                                let _e5696 = solved_1[0u];
                                                                value[0u] = _e5696;
                                                                let _e5703 = solved_1[(0u + 1u)];
                                                                value[(0u + 1u)] = _e5703;
                                                                let _e5712 = solved_1[(0u + 2u)];
                                                                value[(0u + 2u)] = _e5712;
                                                                let _e5721 = solved_1[(0u + 3u)];
                                                                value[(0u + 3u)] = _e5721;
                                                            }
                                                            let _e5728 = value[0u];
                                                            storage_0_4_[_e5457] = _e5728;
                                                            let _e5733 = value[(0u + 1u)];
                                                            storage_0_4_[_e5462] = _e5733;
                                                            let _e5738 = value[(0u + 2u)];
                                                            storage_0_4_[_e5467] = _e5738;
                                                            let _e5743 = value[(0u + 3u)];
                                                            storage_0_4_[_e5472] = _e5743;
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
                    let _e5747 = (_e2375 + 1u);
                    let _e5750 = storage_0_3_[_e5747];
                    let _e5752 = (_e2375 + 2u);
                    let _e5755 = storage_0_3_[_e5752];
                    let _e5760 = storage_0_3_[(_e2375 + 12u)];
                    let _e5761 = bitcast<f32>(_e5760);
                    let _e5763 = (_e2375 + 4u);
                    let _e5766 = storage_0_3_[_e5763];
                    let _e5767 = bitcast<f32>(_e5766);
                    let _e5769 = (_e2375 + 5u);
                    let _e5772 = storage_0_3_[_e5769];
                    let _e5773 = bitcast<f32>(_e5772);
                    let _e5775 = (_e2375 + 6u);
                    let _e5778 = storage_0_3_[_e5775];
                    let _e5779 = bitcast<f32>(_e5778);
                    if !((_e5761 <= 0f)) {
                        if ((_e5750 == _e5755) | ((_e5755 >= _e82) | ((_e5750 >= _e82) | ((!((abs(_e5767) <= 3.4028235e38f)) | !((abs(_e5773) <= 3.4028235e38f))) | !((abs(_e5779) <= 3.4028235e38f)))))) {
                        } else {
                            let _e5805 = ((_e5755 * 20u) + _e62);
                            let _e5808 = storage_0_2_[_e5805];
                            if (_e5808 < _e82) {
                                cursor_u002e_sroa_u002e_0_u002e_014_ = _e5808;
                                step_u002e_sroa_u002e_0_u002e_013_ = 0u;
                                loop {
                                    let _e5814 = cursor_u002e_sroa_u002e_0_u002e_014_;
                                    let _e5816 = step_u002e_sroa_u002e_0_u002e_013_;
                                    if (_e5814 == _e5750) {
                                        joint_u002e_sroa_u002e_0_ = 0u;
                                        exit_id = 1u;
                                        break;
                                    } else {
                                        let _e5823 = storage_0_2_[((_e5814 * 20u) + _e62)];
                                        let _e5825 = (_e5816 + 1u);
                                        if ((_e5825 < _e82) & (_e5823 < _e82)) {
                                            cursor_u002e_sroa_u002e_0_u002e_014_ = _e5823;
                                            step_u002e_sroa_u002e_0_u002e_013_ = _e5825;
                                            continue;
                                        } else {
                                            exit_id = 2u;
                                            break;
                                        }
                                    }
                                }
                                let _e5850 = exit_id;
                                if (_e5850 == 1u) {
                                    loop {
                                        let _e5854 = joint_u002e_sroa_u002e_0_;
                                        let _e5857 = ((_e5854 * 36u) + _e67);
                                        let _e5862 = storage_0_4_[(_e5857 + 4u)];
                                        let _e5867 = storage_0_4_[(_e5857 + 5u)];
                                        let _e5872 = storage_0_4_[(_e5857 + 6u)];
                                        let _e5877 = storage_0_4_[(_e5857 + 7u)];
                                        storage_0_4_[(_e5857 + 20u)] = _e5862;
                                        storage_0_4_[(_e5857 + 21u)] = _e5867;
                                        storage_0_4_[(_e5857 + 22u)] = _e5872;
                                        storage_0_4_[(_e5857 + 23u)] = _e5877;
                                        let _e5895 = (_e5854 + 1u);
                                        if (_e5895 == _e82) {
                                            break;
                                        } else {
                                            joint_u002e_sroa_u002e_0_ = _e5895;
                                            continue;
                                        }
                                    }
                                    let _e5900 = ((_e5755 * 36u) + _e67);
                                    moved_u002e_sroa_u002e_0_ = 0u;
                                    iteration_u002e_sroa_u002e_0_ = 0u;
                                    loop {
                                        let _e5912 = moved_u002e_sroa_u002e_0_;
                                        let _e5914 = iteration_u002e_sroa_u002e_0_;
                                        _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e67, _e62, _e82);
                                        let _e5917 = storage_0_4_[(_e5900 + 12u)];
                                        let _e5921 = storage_0_4_[(_e5900 + 13u)];
                                        let _e5925 = storage_0_4_[(_e5900 + 14u)];
                                        if !((length(vec3<f32>((bitcast<f32>(_e5917) - _e5767), (bitcast<f32>(_e5921) - _e5773), (bitcast<f32>(_e5925) - _e5779))) <= 0.0001f)) {
                                            let _e5937 = storage_0_3_[_e5747];
                                            let _e5940 = storage_0_3_[_e5752];
                                            let _e5946 = storage_0_2_[((_e5940 * 20u) + _e62)];
                                            if (_e5946 < _e82) {
                                                moved_u002e_sroa_u002e_0_u002e_026_ = 0u;
                                                cursor_u002e_sroa_u002e_0_u002e_024_ = _e5946;
                                                step_u002e_sroa_u002e_0_u002e_022_ = 0u;
                                                loop {
                                                    let _e5954 = moved_u002e_sroa_u002e_0_u002e_026_;
                                                    let _e5956 = cursor_u002e_sroa_u002e_0_u002e_024_;
                                                    let _e5958 = step_u002e_sroa_u002e_0_u002e_022_;
                                                    let _e5961 = storage_0_3_[_e5752];
                                                    let _e5964 = storage_0_3_[_e5763];
                                                    let _e5968 = storage_0_3_[_e5769];
                                                    let _e5972 = storage_0_3_[_e5775];
                                                    let _e5976 = ((_e5961 * 36u) + _e67);
                                                    let _e5981 = storage_0_4_[(_e5976 + 12u)];
                                                    let _e5987 = storage_0_4_[(_e5976 + 13u)];
                                                    let _e5993 = storage_0_4_[(_e5976 + 14u)];
                                                    let _e5997 = ((_e5956 * 36u) + _e67);
                                                    let _e6002 = storage_0_4_[(_e5997 + 12u)];
                                                    let _e6003 = bitcast<f32>(_e6002);
                                                    let _e6008 = storage_0_4_[(_e5997 + 13u)];
                                                    let _e6009 = bitcast<f32>(_e6008);
                                                    let _e6014 = storage_0_4_[(_e5997 + 14u)];
                                                    let _e6015 = bitcast<f32>(_e6014);
                                                    let _e6016 = (bitcast<f32>(_e5981) - _e6003);
                                                    let _e6017 = (bitcast<f32>(_e5987) - _e6009);
                                                    let _e6018 = (bitcast<f32>(_e5993) - _e6015);
                                                    to_tip[0u] = bitcast<u32>(_e6016);
                                                    to_tip[(0u + 1u)] = bitcast<u32>(_e6017);
                                                    to_tip[(0u + 2u)] = bitcast<u32>(_e6018);
                                                    let _e6028 = (bitcast<f32>(_e5964) - _e6003);
                                                    let _e6029 = (bitcast<f32>(_e5968) - _e6009);
                                                    let _e6030 = (bitcast<f32>(_e5972) - _e6015);
                                                    to_target[0u] = bitcast<u32>(_e6028);
                                                    to_target[(0u + 1u)] = bitcast<u32>(_e6029);
                                                    to_target[(0u + 2u)] = bitcast<u32>(_e6030);
                                                    if ((!((abs(_e6016) <= 3.4028235e38f)) | !((abs(_e6017) <= 3.4028235e38f))) | !((abs(_e6018) <= 3.4028235e38f))) {
                                                        _0_u002e_sroa_u002e_0_u002e_1_ = _e5954;
                                                    } else {
                                                        if (dot(vec3<f32>(_e6016, _e6017, _e6018), vec3<f32>(_e6016, _e6017, _e6018)) > 0.000000000001f) {
                                                            if ((!((abs(_e6028) <= 3.4028235e38f)) | !((abs(_e6029) <= 3.4028235e38f))) | !((abs(_e6030) <= 3.4028235e38f))) {
                                                                _0_u002e_sroa_u002e_0_u002e_1_ = _e5954;
                                                            } else {
                                                                if (dot(vec3<f32>(_e6028, _e6029, _e6030), vec3<f32>(_e6028, _e6029, _e6030)) > 0.000000000001f) {
                                                                    let _e6085 = to_tip[0u];
                                                                    let _e6086 = bitcast<f32>(_e6085);
                                                                    let _e6091 = to_tip[(0u + 1u)];
                                                                    let _e6092 = bitcast<f32>(_e6091);
                                                                    let _e6097 = to_tip[(0u + 2u)];
                                                                    let _e6098 = bitcast<f32>(_e6097);
                                                                    let _e6102 = (1f / length(vec3<f32>(_e6086, _e6092, _e6098)));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_9_[0u] = bitcast<u32>((_e6086 * _e6102));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_9_[(0u + 1u)] = bitcast<u32>((_e6092 * _e6102));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_9_[(0u + 2u)] = bitcast<u32>((_e6098 * _e6102));
                                                                    let _e6121 = to_target[0u];
                                                                    let _e6122 = bitcast<f32>(_e6121);
                                                                    let _e6127 = to_target[(0u + 1u)];
                                                                    let _e6128 = bitcast<f32>(_e6127);
                                                                    let _e6133 = to_target[(0u + 2u)];
                                                                    let _e6134 = bitcast<f32>(_e6133);
                                                                    let _e6138 = (1f / length(vec3<f32>(_e6122, _e6128, _e6134)));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_10_[0u] = bitcast<u32>((_e6122 * _e6138));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_10_[(0u + 1u)] = bitcast<u32>((_e6128 * _e6138));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_10_[(0u + 2u)] = bitcast<u32>((_e6134 * _e6138));
                                                                    let _e6157 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_9_[0u];
                                                                    let _e6158 = bitcast<f32>(_e6157);
                                                                    let _e6163 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_9_[(0u + 1u)];
                                                                    let _e6164 = bitcast<f32>(_e6163);
                                                                    let _e6169 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_9_[(0u + 2u)];
                                                                    let _e6170 = bitcast<f32>(_e6169);
                                                                    let _e6173 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_10_[0u];
                                                                    let _e6174 = bitcast<f32>(_e6173);
                                                                    let _e6179 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_10_[(0u + 1u)];
                                                                    let _e6180 = bitcast<f32>(_e6179);
                                                                    let _e6185 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_10_[(0u + 2u)];
                                                                    let _e6186 = bitcast<f32>(_e6185);
                                                                    let _e6189 = dot(vec3<f32>(_e6158, _e6164, _e6170), vec3<f32>(_e6174, _e6180, _e6186));
                                                                    if (_e6189 > 0.99999976f) {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    } else {
                                                                        if (_e6189 < -0.99999976f) {
                                                                            let _e6224 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e6170) & 2147483648u)));
                                                                            let _e6227 = (-1f / (_e6170 + _e6224));
                                                                            let _e6235 = sin(1.5707964f);
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e6235 * -(_e6164));
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e6224 + ((_e6164 * _e6164) * _e6227)) * _e6235);
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e6158 * _e6164) * _e6227) * _e6235);
                                                                        } else {
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e6189 + 1f);
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e6158, _e6164, _e6170), vec3<f32>(_e6174, _e6180, _e6186)).z;
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e6158, _e6164, _e6170), vec3<f32>(_e6174, _e6180, _e6186)).y;
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e6158, _e6164, _e6170), vec3<f32>(_e6174, _e6180, _e6186)).x;
                                                                        }
                                                                    }
                                                                    let _e6250 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6252 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6254 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6256 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_218_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6266 = (1f / sqrt(((_e6250 * _e6250) + ((_e6252 * _e6252) + ((_e6254 * _e6254) + (_e6256 * _e6256))))));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_delta[0u] = bitcast<u32>((_e6256 * _e6266));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_delta[(0u + 1u)] = bitcast<u32>((_e6254 * _e6266));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_delta[(0u + 2u)] = bitcast<u32>((_e6252 * _e6266));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_delta[(0u + 3u)] = bitcast<u32>((_e6250 * _e6266));
                                                                    let _e6294 = storage_0_2_[((_e5956 * 20u) + _e62)];
                                                                    if (_e6294 < _e5956) {
                                                                        let _e6298 = ((_e6294 * 36u) + _e67);
                                                                        let _e6303 = storage_0_4_[(_e6298 + 16u)];
                                                                        let _e6309 = storage_0_4_[(_e6298 + 17u)];
                                                                        let _e6315 = storage_0_4_[(_e6298 + 18u)];
                                                                        let _e6321 = storage_0_4_[(_e6298 + 19u)];
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6321);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6315);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6309);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6303);
                                                                    } else {
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    }
                                                                    let _e6336 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6338 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6340 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6342 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6349 = ((_e6336 * _e6336) + ((_e6338 * _e6338) + ((_e6340 * _e6340) + (_e6342 * _e6342))));
                                                                    let _e6351 = (-(_e6342) / _e6349);
                                                                    let _e6353 = (-(_e6340) / _e6349);
                                                                    let _e6355 = (-(_e6338) / _e6349);
                                                                    let _e6356 = (_e6336 / _e6349);
                                                                    let _e6359 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_delta[0u];
                                                                    let _e6360 = bitcast<f32>(_e6359);
                                                                    let _e6365 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_delta[(0u + 1u)];
                                                                    let _e6366 = bitcast<f32>(_e6365);
                                                                    let _e6371 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_delta[(0u + 2u)];
                                                                    let _e6372 = bitcast<f32>(_e6371);
                                                                    let _e6377 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_64_u002e_1_u002e_delta[(0u + 3u)];
                                                                    let _e6378 = bitcast<f32>(_e6377);
                                                                    let _e6385 = (((_e6372 * _e6353) + ((_e6360 * _e6356) + (_e6378 * _e6351))) - (_e6366 * _e6355));
                                                                    let _e6392 = ((_e6360 * _e6355) + ((_e6378 * _e6353) + ((_e6366 * _e6356) - (_e6372 * _e6351))));
                                                                    let _e6399 = ((_e6378 * _e6355) + (((_e6366 * _e6351) + (_e6372 * _e6356)) - (_e6360 * _e6353)));
                                                                    let _e6406 = ((((_e6378 * _e6356) - (_e6360 * _e6351)) - (_e6366 * _e6353)) - (_e6372 * _e6355));
                                                                    let _e6409 = ((_e5956 * 36u) + _e67);
                                                                    let _e6414 = storage_0_4_[(_e6409 + 16u)];
                                                                    let _e6415 = bitcast<f32>(_e6414);
                                                                    let _e6420 = storage_0_4_[(_e6409 + 17u)];
                                                                    let _e6421 = bitcast<f32>(_e6420);
                                                                    let _e6426 = storage_0_4_[(_e6409 + 18u)];
                                                                    let _e6427 = bitcast<f32>(_e6426);
                                                                    let _e6432 = storage_0_4_[(_e6409 + 19u)];
                                                                    let _e6433 = bitcast<f32>(_e6432);
                                                                    solved[0u] = bitcast<u32>((((_e6392 * _e6427) + ((_e6406 * _e6415) + (_e6385 * _e6433))) - (_e6399 * _e6421)));
                                                                    solved[(0u + 1u)] = bitcast<u32>(((_e6399 * _e6415) + ((_e6392 * _e6433) + ((_e6406 * _e6421) - (_e6385 * _e6427)))));
                                                                    solved[(0u + 2u)] = bitcast<u32>(((_e6399 * _e6433) + (((_e6385 * _e6421) + (_e6406 * _e6427)) - (_e6392 * _e6415))));
                                                                    solved[(0u + 3u)] = bitcast<u32>(((((_e6406 * _e6433) - (_e6385 * _e6415)) - (_e6392 * _e6421)) - (_e6399 * _e6427)));
                                                                    let _e6481 = (_e5997 + 4u);
                                                                    let _e6484 = storage_0_4_[_e6481];
                                                                    let _e6487 = (_e5997 + 5u);
                                                                    let _e6490 = storage_0_4_[_e6487];
                                                                    let _e6492 = (_e5997 + 6u);
                                                                    let _e6495 = storage_0_4_[_e6492];
                                                                    let _e6498 = (_e5997 + 7u);
                                                                    let _e6501 = storage_0_4_[_e6498];
                                                                    let _e6505 = solved[0u];
                                                                    let _e6506 = bitcast<f32>(_e6505);
                                                                    let _e6509 = solved[(0u + 1u)];
                                                                    let _e6510 = bitcast<f32>(_e6509);
                                                                    let _e6513 = solved[(0u + 2u)];
                                                                    let _e6514 = bitcast<f32>(_e6513);
                                                                    let _e6517 = solved[(0u + 3u)];
                                                                    let _e6518 = bitcast<f32>(_e6517);
                                                                    if !((abs((_e6506 - bitcast<f32>(_e6484))) <= 0.000001f)) {
                                                                        storage_0_4_[_e6481] = bitcast<u32>(_e6506);
                                                                        storage_0_4_[_e6487] = bitcast<u32>(_e6510);
                                                                        storage_0_4_[_e6492] = bitcast<u32>(_e6514);
                                                                        storage_0_4_[_e6498] = bitcast<u32>(_e6518);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e67, _e62, _e82);
                                                                        _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                    } else {
                                                                        if !((abs((_e6510 - bitcast<f32>(_e6490))) <= 0.000001f)) {
                                                                            storage_0_4_[_e6481] = bitcast<u32>(_e6506);
                                                                            storage_0_4_[_e6487] = bitcast<u32>(_e6510);
                                                                            storage_0_4_[_e6492] = bitcast<u32>(_e6514);
                                                                            storage_0_4_[_e6498] = bitcast<u32>(_e6518);
                                                                            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e67, _e62, _e82);
                                                                            _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                        } else {
                                                                            if !((abs((_e6514 - bitcast<f32>(_e6495))) <= 0.000001f)) {
                                                                                storage_0_4_[_e6481] = bitcast<u32>(_e6506);
                                                                                storage_0_4_[_e6487] = bitcast<u32>(_e6510);
                                                                                storage_0_4_[_e6492] = bitcast<u32>(_e6514);
                                                                                storage_0_4_[_e6498] = bitcast<u32>(_e6518);
                                                                                _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e67, _e62, _e82);
                                                                                _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                            } else {
                                                                                if !((abs((_e6518 - bitcast<f32>(_e6501))) <= 0.000001f)) {
                                                                                    storage_0_4_[_e6481] = bitcast<u32>(_e6506);
                                                                                    storage_0_4_[_e6487] = bitcast<u32>(_e6510);
                                                                                    storage_0_4_[_e6492] = bitcast<u32>(_e6514);
                                                                                    storage_0_4_[_e6498] = bitcast<u32>(_e6518);
                                                                                    _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e67, _e62, _e82);
                                                                                    _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                                } else {
                                                                                    _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = _e5954;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    let _e6598 = _0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                                    _0_u002e_sroa_u002e_0_u002e_1_ = _e6598;
                                                                } else {
                                                                    _0_u002e_sroa_u002e_0_u002e_1_ = _e5954;
                                                                }
                                                            }
                                                        } else {
                                                            _0_u002e_sroa_u002e_0_u002e_1_ = _e5954;
                                                        }
                                                    }
                                                    let _e6603 = _0_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e6603;
                                                    let _e6605 = (_e5956 != _e5937);
                                                    if _e6605 {
                                                        let _e6611 = storage_0_2_[((_e5956 * 20u) + _e62)];
                                                        cursor_u002e_sroa_u002e_0_u002e_1_ = _e6611;
                                                    } else {
                                                        cursor_u002e_sroa_u002e_0_u002e_1_ = _e5956;
                                                    }
                                                    let _e6615 = cursor_u002e_sroa_u002e_0_u002e_1_;
                                                    let _e6617 = (_e5958 + 1u);
                                                    if select(false, (_e6617 < _e82), (_e6605 & (_e6615 < _e82))) {
                                                        moved_u002e_sroa_u002e_0_u002e_026_ = _e6603;
                                                        cursor_u002e_sroa_u002e_0_u002e_024_ = _e6615;
                                                        step_u002e_sroa_u002e_0_u002e_022_ = _e6617;
                                                        continue;
                                                    } else {
                                                        break;
                                                    }
                                                }
                                                let _e6629 = out_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                                                moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = (_e6629 | _e5912);
                                            } else {
                                                moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e5912;
                                            }
                                            let _e6634 = moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                                            iteration_u002e_sroa_u002e_0_u002e_1_ = (_e5914 + 1u);
                                            moved_u002e_sroa_u002e_0_u002e_1_ = _e6634;
                                        } else {
                                            iteration_u002e_sroa_u002e_0_u002e_1_ = 8u;
                                            moved_u002e_sroa_u002e_0_u002e_1_ = _e5912;
                                        }
                                        let _e6643 = iteration_u002e_sroa_u002e_0_u002e_1_;
                                        let _e6645 = moved_u002e_sroa_u002e_0_u002e_1_;
                                        out_u002e_moved_u002e_sroa_u002e_0_u002e_1_ = _e6645;
                                        if (_e6643 < 8u) {
                                            moved_u002e_sroa_u002e_0_ = _e6645;
                                            iteration_u002e_sroa_u002e_0_ = _e6643;
                                            continue;
                                        } else {
                                            break;
                                        }
                                    }
                                    let _e6652 = out_u002e_moved_u002e_sroa_u002e_0_u002e_1_;
                                    if ((_e5761 < 1f) & (_e6652 != 0u)) {
                                        let _e6660 = storage_0_2_[_e5805];
                                        if (_e6660 < _e82) {
                                            cursor_u002e_sroa_u002e_0_ = _e6660;
                                            step_u002e_sroa_u002e_0_ = 0u;
                                            loop {
                                                let _e6666 = cursor_u002e_sroa_u002e_0_;
                                                let _e6668 = step_u002e_sroa_u002e_0_;
                                                let _e6671 = ((_e6666 * 36u) + _e67);
                                                let _e6676 = storage_0_4_[(_e6671 + 20u)];
                                                let _e6681 = storage_0_4_[(_e6671 + 21u)];
                                                let _e6686 = storage_0_4_[(_e6671 + 22u)];
                                                let _e6691 = storage_0_4_[(_e6671 + 23u)];
                                                original[0u] = _e6676;
                                                original[(0u + 1u)] = _e6681;
                                                original[(0u + 2u)] = _e6686;
                                                original[(0u + 3u)] = _e6691;
                                                let _e6701 = (_e6671 + 4u);
                                                let _e6704 = storage_0_4_[_e6701];
                                                let _e6706 = (_e6671 + 5u);
                                                let _e6709 = storage_0_4_[_e6706];
                                                let _e6711 = (_e6671 + 6u);
                                                let _e6714 = storage_0_4_[_e6711];
                                                let _e6716 = (_e6671 + 7u);
                                                let _e6719 = storage_0_4_[_e6716];
                                                current[0u] = _e6704;
                                                current[(0u + 1u)] = _e6709;
                                                current[(0u + 2u)] = _e6714;
                                                current[(0u + 3u)] = _e6719;
                                                let _e6730 = original[0u];
                                                let _e6731 = bitcast<f32>(_e6730);
                                                let _e6734 = current[0u];
                                                let _e6735 = bitcast<f32>(_e6734);
                                                let _e6741 = original[(0u + 1u)];
                                                let _e6742 = bitcast<f32>(_e6741);
                                                let _e6747 = current[(0u + 1u)];
                                                let _e6748 = bitcast<f32>(_e6747);
                                                let _e6755 = original[(0u + 2u)];
                                                let _e6756 = bitcast<f32>(_e6755);
                                                let _e6761 = current[(0u + 2u)];
                                                let _e6762 = bitcast<f32>(_e6761);
                                                let _e6769 = original[(0u + 3u)];
                                                let _e6770 = bitcast<f32>(_e6769);
                                                let _e6775 = current[(0u + 3u)];
                                                let _e6776 = bitcast<f32>(_e6775);
                                                let _e6778 = ((((_e6731 * _e6735) + (_e6742 * _e6748)) + (_e6756 * _e6762)) + (_e6770 * _e6776));
                                                if (_e6778 < 0f) {
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e6776);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e6762);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e6748);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e6735);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e6778);
                                                } else {
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e6776;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e6762;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e6748;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e6735;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e6778;
                                                }
                                                let _e6797 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6799 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6801 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6803 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6805 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                if (_e6805 > 0.9999999f) {
                                                    let _e6809 = (1f - _e5761);
                                                    let _e6812 = ((_e6809 * _e6731) + (_e5761 * _e6803));
                                                    let _e6815 = ((_e6809 * _e6742) + (_e5761 * _e6801));
                                                    let _e6818 = ((_e6809 * _e6756) + (_e5761 * _e6799));
                                                    let _e6821 = ((_e6809 * _e6770) + (_e5761 * _e6797));
                                                    let _e6831 = (1f / sqrt(((_e6821 * _e6821) + ((_e6818 * _e6818) + ((_e6815 * _e6815) + (_e6812 * _e6812))))));
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e6821 * _e6831);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e6818 * _e6831);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e6815 * _e6831);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e6812 * _e6831);
                                                } else {
                                                    let _e6846 = select(_e6805, -(_e6805), (_e6805 < 0f));
                                                    let _e6848 = (1f - _e6846);
                                                    let _e6876 = (((_e6846 * ((_e6846 * ((_e6846 * ((_e6846 * ((_e6846 * ((_e6846 * (0.00667009f - (_e6846 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e6848, 0f, (_e6848 < 0f))));
                                                    let _e6879 = select(_e6876, (3.1415927f - _e6876), !((_e6805 >= 0f)));
                                                    let _e6883 = sin(((1f - _e5761) * _e6879));
                                                    let _e6885 = sin((_e5761 * _e6879));
                                                    let _e6888 = (1f / sin(_e6879));
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e6770 * _e6883) + (_e6797 * _e6885)) * _e6888);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e6756 * _e6883) + (_e6799 * _e6885)) * _e6888);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e6742 * _e6883) + (_e6801 * _e6885)) * _e6888);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e6731 * _e6883) + (_e6803 * _e6885)) * _e6888);
                                                }
                                                let _e6910 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6912 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6914 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6916 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                _68_[0u] = bitcast<u32>(_e6916);
                                                _68_[(0u + 1u)] = bitcast<u32>(_e6914);
                                                _68_[(0u + 2u)] = bitcast<u32>(_e6912);
                                                _68_[(0u + 3u)] = bitcast<u32>(_e6910);
                                                let _e6937 = _68_[0u];
                                                storage_0_4_[_e6701] = _e6937;
                                                let _e6942 = _68_[(0u + 1u)];
                                                storage_0_4_[_e6706] = _e6942;
                                                let _e6947 = _68_[(0u + 2u)];
                                                storage_0_4_[_e6711] = _e6947;
                                                let _e6952 = _68_[(0u + 3u)];
                                                storage_0_4_[_e6716] = _e6952;
                                                let _e6955 = (_e6666 != _e5750);
                                                if _e6955 {
                                                    let _e6961 = storage_0_2_[((_e6666 * 20u) + _e62)];
                                                    cursor_u002e_sroa_u002e_0_u002e_1_1 = _e6961;
                                                } else {
                                                    cursor_u002e_sroa_u002e_0_u002e_1_1 = _e6666;
                                                }
                                                let _e6965 = cursor_u002e_sroa_u002e_0_u002e_1_1;
                                                let _e6967 = (_e6668 + 1u);
                                                if select(false, (_e6967 < _e82), (_e6955 & (_e6965 < _e82))) {
                                                    cursor_u002e_sroa_u002e_0_ = _e6965;
                                                    step_u002e_sroa_u002e_0_ = _e6967;
                                                    continue;
                                                } else {
                                                    exit_id = 2u;
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                }
                                let _e6980 = exit_id;
                                if (_e6980 == 2u) {
                                }
                            }
                        }
                    }
                }
                default: {
                    if (_e2378 > 3u) {
                        let _e6987 = storage_0_3_[_e2375];
                        let _e6992 = storage_0_3_[(_e2375 + 1u)];
                        if (_e6992 < _e82) {
                            let _e6998 = storage_0_3_[(_e2375 + 8u)];
                            let _e6999 = bitcast<f32>(_e6998);
                            let _e7004 = storage_0_3_[(_e2375 + 9u)];
                            let _e7005 = bitcast<f32>(_e7004);
                            let _e7010 = storage_0_3_[(_e2375 + 10u)];
                            let _e7011 = bitcast<f32>(_e7010);
                            let _e7016 = storage_0_3_[(_e2375 + 4u)];
                            let _e7017 = bitcast<f32>(_e7016);
                            let _e7022 = storage_0_3_[(_e2375 + 5u)];
                            let _e7023 = bitcast<f32>(_e7022);
                            let _e7030 = length(vec3<f32>(_e6999, _e7005, _e7011));
                            let _e7032 = (_e7030 > 0f);
                            switch _e6987 {
                                case 4u: {
                                    if _e7032 {
                                        if !((abs(_e7030) <= 3.4028235e38f)) {
                                            axis1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                            axis1_u002e_sroa_u002e_8_u002e_0_ = 0f;
                                            axis1_u002e_sroa_u002e_10_u002e_0_ = 0f;
                                        } else {
                                            let _e7044 = (1f / _e7030);
                                            axis1_u002e_sroa_u002e_0_u002e_0_ = (_e7044 * _e6999);
                                            axis1_u002e_sroa_u002e_8_u002e_0_ = (_e7044 * _e7005);
                                            axis1_u002e_sroa_u002e_10_u002e_0_ = (_e7044 * _e7011);
                                        }
                                    } else {
                                        axis1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                        axis1_u002e_sroa_u002e_8_u002e_0_ = 0f;
                                        axis1_u002e_sroa_u002e_10_u002e_0_ = 0f;
                                    }
                                    let _e7058 = axis1_u002e_sroa_u002e_0_u002e_0_;
                                    let _e7060 = axis1_u002e_sroa_u002e_8_u002e_0_;
                                    let _e7062 = axis1_u002e_sroa_u002e_10_u002e_0_;
                                    if (((_e7058 == 0f) & (_e7060 == 0f)) & (_e7062 == 0f)) {
                                    } else {
                                        if !((abs(_e7017) <= 3.4028235e38f)) {
                                        } else {
                                            if ((_e7017 > _e7023) | !((abs(_e7023) <= 3.4028235e38f))) {
                                            } else {
                                                let _e7083 = ((_e6992 * 36u) + _e67);
                                                let _e7085 = (_e7083 + 4u);
                                                let _e7088 = storage_0_4_[_e7085];
                                                let _e7091 = (_e7083 + 5u);
                                                let _e7094 = storage_0_4_[_e7091];
                                                let _e7097 = (_e7083 + 6u);
                                                let _e7100 = storage_0_4_[_e7097];
                                                let _e7103 = (_e7083 + 7u);
                                                let _e7106 = storage_0_4_[_e7103];
                                                let _e7116 = (clamp((atan2(dot(vec3<f32>(bitcast<f32>(_e7088), bitcast<f32>(_e7094), bitcast<f32>(_e7100)), vec3<f32>(_e7058, _e7060, _e7062)), bitcast<f32>(_e7106)) * 2f), _e7017, _e7023) * 0.5f);
                                                let _e7117 = sin(_e7116);
                                                storage_0_4_[_e7085] = bitcast<u32>((_e7058 * _e7117));
                                                storage_0_4_[_e7091] = bitcast<u32>((_e7060 * _e7117));
                                                storage_0_4_[_e7097] = bitcast<u32>((_e7062 * _e7117));
                                                storage_0_4_[_e7103] = bitcast<u32>(cos(_e7116));
                                            }
                                        }
                                    }
                                }
                                case 5u: {
                                    if _e7032 {
                                        if !((abs(_e7030) <= 3.4028235e38f)) {
                                            axis1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                            axis1_u002e_sroa_u002e_10_u002e_0_1 = 0f;
                                            axis1_u002e_sroa_u002e_12_u002e_0_ = 0f;
                                        } else {
                                            let _e7145 = (1f / _e7030);
                                            axis1_u002e_sroa_u002e_0_u002e_0_1 = (_e7145 * _e6999);
                                            axis1_u002e_sroa_u002e_10_u002e_0_1 = (_e7145 * _e7005);
                                            axis1_u002e_sroa_u002e_12_u002e_0_ = (_e7145 * _e7011);
                                        }
                                    } else {
                                        axis1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        axis1_u002e_sroa_u002e_10_u002e_0_1 = 0f;
                                        axis1_u002e_sroa_u002e_12_u002e_0_ = 0f;
                                    }
                                    let _e7159 = axis1_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e7161 = axis1_u002e_sroa_u002e_10_u002e_0_1;
                                    let _e7163 = axis1_u002e_sroa_u002e_12_u002e_0_;
                                    if (((_e7159 == 0f) & (_e7161 == 0f)) & (_e7163 == 0f)) {
                                    } else {
                                        if ((_e7017 > 3.1415927f) | ((_e7017 < 0f) | !((abs(_e7017) <= 3.4028235e38f)))) {
                                        } else {
                                            let _e7184 = ((_e6992 * 36u) + _e67);
                                            let _e7186 = (_e7184 + 4u);
                                            let _e7189 = storage_0_4_[_e7186];
                                            let _e7190 = bitcast<f32>(_e7189);
                                            let _e7192 = (_e7184 + 5u);
                                            let _e7195 = storage_0_4_[_e7192];
                                            let _e7196 = bitcast<f32>(_e7195);
                                            let _e7198 = (_e7184 + 6u);
                                            let _e7201 = storage_0_4_[_e7198];
                                            let _e7202 = bitcast<f32>(_e7201);
                                            let _e7204 = (_e7184 + 7u);
                                            let _e7207 = storage_0_4_[_e7204];
                                            let _e7208 = bitcast<f32>(_e7207);
                                            unnamed_3[0u] = _e7189;
                                            unnamed_3[(0u + 1u)] = _e7195;
                                            unnamed_3[(0u + 2u)] = _e7201;
                                            unnamed_3[(0u + 3u)] = _e7207;
                                            unnamed_2[0u] = bitcast<u32>(_e7159);
                                            unnamed_2[(0u + 1u)] = bitcast<u32>(_e7161);
                                            unnamed_2[(0u + 2u)] = bitcast<u32>(_e7163);
                                            let _e7230 = unnamed_3[(0u + 3u)];
                                            let _e7231 = bitcast<f32>(_e7230);
                                            let _e7234 = unnamed_3[0u];
                                            let _e7235 = bitcast<f32>(_e7234);
                                            let _e7240 = unnamed_3[(0u + 1u)];
                                            let _e7241 = bitcast<f32>(_e7240);
                                            let _e7246 = unnamed_3[(0u + 2u)];
                                            let _e7247 = bitcast<f32>(_e7246);
                                            let _e7252 = ((_e7231 * _e7231) - dot(vec3<f32>(_e7235, _e7241, _e7247), vec3<f32>(_e7235, _e7241, _e7247)));
                                            let _e7255 = unnamed_2[0u];
                                            let _e7256 = bitcast<f32>(_e7255);
                                            let _e7261 = unnamed_2[(0u + 1u)];
                                            let _e7262 = bitcast<f32>(_e7261);
                                            let _e7267 = unnamed_2[(0u + 2u)];
                                            let _e7268 = bitcast<f32>(_e7267);
                                            let _e7276 = (dot(vec3<f32>(_e7256, _e7262, _e7268), vec3<f32>(_e7235, _e7241, _e7247)) * 2f);
                                            let _e7296 = (_e7231 * 2f);
                                            _14_[0u] = bitcast<u32>(((_e7296 * cross(vec3<f32>(_e7235, _e7241, _e7247), vec3<f32>(_e7256, _e7262, _e7268)).x) + ((_e7252 * _e7256) + (_e7235 * _e7276))));
                                            _14_[(0u + 1u)] = bitcast<u32>((((_e7252 * _e7262) + (_e7241 * _e7276)) + (_e7296 * cross(vec3<f32>(_e7235, _e7241, _e7247), vec3<f32>(_e7256, _e7262, _e7268)).y)));
                                            _14_[(0u + 2u)] = bitcast<u32>((((_e7252 * _e7268) + (_e7247 * _e7276)) + (_e7296 * cross(vec3<f32>(_e7235, _e7241, _e7247), vec3<f32>(_e7256, _e7262, _e7268)).z)));
                                            let _e7318 = _14_[0u];
                                            let _e7319 = bitcast<f32>(_e7318);
                                            let _e7322 = _14_[(0u + 1u)];
                                            let _e7323 = bitcast<f32>(_e7322);
                                            let _e7326 = _14_[(0u + 2u)];
                                            let _e7327 = bitcast<f32>(_e7326);
                                            let _e7329 = length(vec3<f32>(_e7319, _e7323, _e7327));
                                            if (_e7329 > 0f) {
                                                if !((abs(_e7329) <= 3.4028235e38f)) {
                                                    current_u002e_sroa_u002e_9_u002e_0_ = 0f;
                                                    current_u002e_sroa_u002e_11_u002e_0_ = 0f;
                                                    current_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                } else {
                                                    let _e7343 = (1f / _e7329);
                                                    current_u002e_sroa_u002e_9_u002e_0_ = (_e7323 * _e7343);
                                                    current_u002e_sroa_u002e_11_u002e_0_ = (_e7327 * _e7343);
                                                    current_u002e_sroa_u002e_0_u002e_0_ = (_e7319 * _e7343);
                                                }
                                            } else {
                                                current_u002e_sroa_u002e_9_u002e_0_ = 0f;
                                                current_u002e_sroa_u002e_11_u002e_0_ = 0f;
                                                current_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                            }
                                            let _e7357 = current_u002e_sroa_u002e_9_u002e_0_;
                                            let _e7359 = current_u002e_sroa_u002e_11_u002e_0_;
                                            let _e7361 = current_u002e_sroa_u002e_0_u002e_0_;
                                            if ((_e7359 == 0f) & ((_e7357 == 0f) & (_e7361 == 0f))) {
                                            } else {
                                                let _e7375 = clamp(dot(vec3<f32>(_e7361, _e7357, _e7359), vec3<f32>(_e7159, _e7161, _e7163)), -1f, 1f);
                                                let _e7376 = sin(_e7017);
                                                let _e7377 = cos(_e7017);
                                                if !((_e7375 >= _e7377)) {
                                                    let _e7383 = (_e7361 - (_e7159 * _e7375));
                                                    let _e7384 = (_e7357 - (_e7161 * _e7375));
                                                    let _e7385 = (_e7359 - (_e7163 * _e7375));
                                                    let _e7387 = length(vec3<f32>(_e7383, _e7384, _e7385));
                                                    if (_e7387 > 0f) {
                                                        if !((abs(_e7387) <= 3.4028235e38f)) {
                                                            perpendicular_u002e_sroa_u002e_9_u002e_0_ = 0f;
                                                            perpendicular_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                                            perpendicular_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        } else {
                                                            let _e7401 = (1f / _e7387);
                                                            perpendicular_u002e_sroa_u002e_9_u002e_0_ = (_e7385 * _e7401);
                                                            perpendicular_u002e_sroa_u002e_7_u002e_0_ = (_e7384 * _e7401);
                                                            perpendicular_u002e_sroa_u002e_0_u002e_0_ = (_e7383 * _e7401);
                                                        }
                                                    } else {
                                                        perpendicular_u002e_sroa_u002e_9_u002e_0_ = 0f;
                                                        perpendicular_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                                        perpendicular_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    }
                                                    let _e7415 = perpendicular_u002e_sroa_u002e_9_u002e_0_;
                                                    let _e7417 = perpendicular_u002e_sroa_u002e_7_u002e_0_;
                                                    let _e7419 = perpendicular_u002e_sroa_u002e_0_u002e_0_;
                                                    if ((_e7415 == 0f) & ((_e7417 == 0f) & (_e7419 == 0f))) {
                                                    } else {
                                                        boundary[0u] = bitcast<u32>(((_e7159 * _e7377) + (_e7376 * _e7419)));
                                                        boundary[(0u + 1u)] = bitcast<u32>(((_e7161 * _e7377) + (_e7376 * _e7417)));
                                                        boundary[(0u + 2u)] = bitcast<u32>(((_e7163 * _e7377) + (_e7376 * _e7415)));
                                                        unnamed_1[0u] = bitcast<u32>(_e7361);
                                                        unnamed_1[(0u + 1u)] = bitcast<u32>(_e7357);
                                                        unnamed_1[(0u + 2u)] = bitcast<u32>(_e7359);
                                                        let _e7457 = unnamed_1[0u];
                                                        let _e7458 = bitcast<f32>(_e7457);
                                                        let _e7463 = unnamed_1[(0u + 1u)];
                                                        let _e7464 = bitcast<f32>(_e7463);
                                                        let _e7469 = unnamed_1[(0u + 2u)];
                                                        let _e7470 = bitcast<f32>(_e7469);
                                                        let _e7473 = boundary[0u];
                                                        let _e7474 = bitcast<f32>(_e7473);
                                                        let _e7479 = boundary[(0u + 1u)];
                                                        let _e7480 = bitcast<f32>(_e7479);
                                                        let _e7485 = boundary[(0u + 2u)];
                                                        let _e7486 = bitcast<f32>(_e7485);
                                                        let _e7489 = dot(vec3<f32>(_e7458, _e7464, _e7470), vec3<f32>(_e7474, _e7480, _e7486));
                                                        if (_e7489 > 0.99999976f) {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        } else {
                                                            if (_e7489 < -0.99999976f) {
                                                                let _e7524 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e7470) & 2147483648u)));
                                                                let _e7527 = (-1f / (_e7470 + _e7524));
                                                                let _e7535 = sin(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e7535 * -(_e7464));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e7524 + ((_e7464 * _e7464) * _e7527)) * _e7535);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e7458 * _e7464) * _e7527) * _e7535);
                                                            } else {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e7489 + 1f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e7458, _e7464, _e7470), vec3<f32>(_e7474, _e7480, _e7486)).z;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e7458, _e7464, _e7470), vec3<f32>(_e7474, _e7480, _e7486)).y;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e7458, _e7464, _e7470), vec3<f32>(_e7474, _e7480, _e7486)).x;
                                                            }
                                                        }
                                                        let _e7550 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e7552 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e7554 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e7556 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_18_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e7566 = (1f / sqrt(((_e7550 * _e7550) + ((_e7552 * _e7552) + ((_e7554 * _e7554) + (_e7556 * _e7556))))));
                                                        _32_1[0u] = bitcast<u32>((_e7556 * _e7566));
                                                        _32_1[(0u + 1u)] = bitcast<u32>((_e7554 * _e7566));
                                                        _32_1[(0u + 2u)] = bitcast<u32>((_e7552 * _e7566));
                                                        _32_1[(0u + 3u)] = bitcast<u32>((_e7550 * _e7566));
                                                        let _e7591 = _32_1[0u];
                                                        let _e7592 = bitcast<f32>(_e7591);
                                                        let _e7595 = _32_1[(0u + 1u)];
                                                        let _e7596 = bitcast<f32>(_e7595);
                                                        let _e7599 = _32_1[(0u + 2u)];
                                                        let _e7600 = bitcast<f32>(_e7599);
                                                        let _e7603 = _32_1[(0u + 3u)];
                                                        let _e7604 = bitcast<f32>(_e7603);
                                                        storage_0_4_[_e7186] = bitcast<u32>((((_e7596 * _e7202) + ((_e7592 * _e7208) + (_e7604 * _e7190))) - (_e7600 * _e7196)));
                                                        storage_0_4_[_e7192] = bitcast<u32>(((_e7600 * _e7190) + ((_e7596 * _e7208) + ((_e7604 * _e7196) - (_e7592 * _e7202)))));
                                                        storage_0_4_[_e7198] = bitcast<u32>(((_e7600 * _e7208) + (((_e7592 * _e7196) + (_e7604 * _e7202)) - (_e7596 * _e7190))));
                                                        storage_0_4_[_e7204] = bitcast<u32>(((((_e7604 * _e7208) - (_e7592 * _e7190)) - (_e7596 * _e7196)) - (_e7600 * _e7202)));
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                default: {
                                    if _e7032 {
                                        if !((abs(_e7030) <= 3.4028235e38f)) {
                                            axis_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                            axis_u002e_sroa_u002e_9_u002e_0_ = 0f;
                                            axis_u002e_sroa_u002e_12_u002e_0_ = 0f;
                                        } else {
                                            let _e7656 = (1f / _e7030);
                                            axis_u002e_sroa_u002e_0_u002e_0_ = (_e7656 * _e6999);
                                            axis_u002e_sroa_u002e_9_u002e_0_ = (_e7656 * _e7005);
                                            axis_u002e_sroa_u002e_12_u002e_0_ = (_e7656 * _e7011);
                                        }
                                    } else {
                                        axis_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                        axis_u002e_sroa_u002e_9_u002e_0_ = 0f;
                                        axis_u002e_sroa_u002e_12_u002e_0_ = 0f;
                                    }
                                    let _e7670 = axis_u002e_sroa_u002e_0_u002e_0_;
                                    let _e7672 = axis_u002e_sroa_u002e_9_u002e_0_;
                                    let _e7674 = axis_u002e_sroa_u002e_12_u002e_0_;
                                    if (((_e7670 == 0f) & (_e7672 == 0f)) & (_e7674 == 0f)) {
                                    } else {
                                        if !((abs(_e7017) <= 3.4028235e38f)) {
                                        } else {
                                            if ((_e7023 < 0f) | ((_e7017 < 0f) | !((abs(_e7023) <= 3.4028235e38f)))) {
                                            } else {
                                                let _e7699 = ((_e6992 * 36u) + _e67);
                                                let _e7701 = (_e7699 + 4u);
                                                let _e7704 = storage_0_4_[_e7701];
                                                let _e7705 = bitcast<f32>(_e7704);
                                                let _e7707 = (_e7699 + 5u);
                                                let _e7710 = storage_0_4_[_e7707];
                                                let _e7711 = bitcast<f32>(_e7710);
                                                let _e7713 = (_e7699 + 6u);
                                                let _e7716 = storage_0_4_[_e7713];
                                                let _e7717 = bitcast<f32>(_e7716);
                                                let _e7719 = (_e7699 + 7u);
                                                let _e7722 = storage_0_4_[_e7719];
                                                let _e7723 = bitcast<f32>(_e7722);
                                                let _e7726 = dot(vec3<f32>(_e7705, _e7711, _e7717), vec3<f32>(_e7670, _e7672, _e7674));
                                                let _e7727 = (_e7670 * _e7726);
                                                let _e7728 = (_e7672 * _e7726);
                                                let _e7729 = (_e7674 * _e7726);
                                                let _e7736 = ((_e7723 * _e7723) + ((_e7729 * _e7729) + ((_e7727 * _e7727) + (_e7728 * _e7728))));
                                                if (_e7736 > 0.000000000001f) {
                                                    let _e7741 = (1f / sqrt(_e7736));
                                                    tw_u002e_sroa_u002e_0_u002e_0_ = (_e7741 * _e7723);
                                                    tz_u002e_sroa_u002e_0_u002e_0_ = (_e7729 * _e7741);
                                                    ty_u002e_sroa_u002e_0_u002e_0_ = (_e7728 * _e7741);
                                                    tx_u002e_sroa_u002e_0_u002e_0_ = (_e7727 * _e7741);
                                                } else {
                                                    tw_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                    tz_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    ty_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    tx_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                }
                                                let _e7759 = tw_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7761 = tz_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7763 = ty_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7765 = tx_u002e_sroa_u002e_0_u002e_0_;
                                                let _e7773 = ((_e7763 * _e7717) + (((_e7759 * _e7705) - (_e7765 * _e7723)) - (_e7761 * _e7711)));
                                                let _e7780 = (((_e7759 * _e7711) + ((_e7761 * _e7705) - (_e7763 * _e7723))) - (_e7765 * _e7717));
                                                let _e7787 = ((_e7759 * _e7717) + (((_e7723 * -(_e7761)) - (_e7763 * _e7705)) + (_e7765 * _e7711)));
                                                let _e7794 = ((_e7761 * _e7717) + ((_e7763 * _e7711) + ((_e7759 * _e7723) + (_e7765 * _e7705))));
                                                if ((atan2(length(vec3<f32>(_e7773, _e7780, _e7787)), select(_e7794, -(_e7794), (_e7794 < 0f))) * 2f) > _e7017) {
                                                    let _e7806 = length(vec3<f32>(_e7773, _e7780, _e7787));
                                                    if (_e7806 > 0f) {
                                                        if !((abs(_e7806) <= 3.4028235e38f)) {
                                                            direction_u002e_sroa_u002e_10_u002e_0_ = 0f;
                                                            direction_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                                            direction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        } else {
                                                            let _e7820 = (1f / _e7806);
                                                            direction_u002e_sroa_u002e_10_u002e_0_ = (_e7787 * _e7820);
                                                            direction_u002e_sroa_u002e_7_u002e_0_ = (_e7780 * _e7820);
                                                            direction_u002e_sroa_u002e_0_u002e_0_ = (_e7773 * _e7820);
                                                        }
                                                    } else {
                                                        direction_u002e_sroa_u002e_10_u002e_0_ = 0f;
                                                        direction_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                                        direction_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    }
                                                    let _e7834 = direction_u002e_sroa_u002e_10_u002e_0_;
                                                    let _e7836 = direction_u002e_sroa_u002e_7_u002e_0_;
                                                    let _e7838 = direction_u002e_sroa_u002e_0_u002e_0_;
                                                    if ((_e7834 == 0f) & ((_e7836 == 0f) & (_e7838 == 0f))) {
                                                    } else {
                                                        let _e7848 = (_e7017 * 0.5f);
                                                        let _e7849 = sin(_e7848);
                                                        sw_u002e_sroa_u002e_0_u002e_0_ = cos(_e7848);
                                                        sz_u002e_sroa_u002e_0_u002e_0_ = (_e7834 * _e7849);
                                                        sy_u002e_sroa_u002e_0_u002e_0_ = (_e7836 * _e7849);
                                                        sx_u002e_sroa_u002e_0_u002e_0_ = (_e7838 * _e7849);
                                                        let _e7859 = sw_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e7861 = sz_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e7863 = sy_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e7865 = sx_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e7872 = (clamp((atan2(_e7726, _e7723) * 2f), -(_e7023), _e7023) * 0.5f);
                                                        let _e7873 = sin(_e7872);
                                                        let _e7874 = cos(_e7872);
                                                        let _e7875 = (_e7670 * _e7873);
                                                        let _e7876 = (_e7672 * _e7873);
                                                        let _e7877 = (_e7674 * _e7873);
                                                        storage_0_4_[_e7701] = bitcast<u32>((((_e7863 * _e7877) + ((_e7859 * _e7875) + (_e7865 * _e7874))) - (_e7861 * _e7876)));
                                                        storage_0_4_[_e7707] = bitcast<u32>(((_e7861 * _e7875) + ((_e7863 * _e7874) + ((_e7859 * _e7876) - (_e7865 * _e7877)))));
                                                        storage_0_4_[_e7713] = bitcast<u32>(((_e7861 * _e7874) + (((_e7865 * _e7876) + (_e7859 * _e7877)) - (_e7863 * _e7875))));
                                                        storage_0_4_[_e7719] = bitcast<u32>(((((_e7859 * _e7874) - (_e7865 * _e7875)) - (_e7863 * _e7876)) - (_e7861 * _e7877)));
                                                    }
                                                } else {
                                                    sw_u002e_sroa_u002e_0_u002e_0_ = _e7794;
                                                    sz_u002e_sroa_u002e_0_u002e_0_ = _e7787;
                                                    sy_u002e_sroa_u002e_0_u002e_0_ = _e7780;
                                                    sx_u002e_sroa_u002e_0_u002e_0_ = _e7773;
                                                    let _e7923 = sw_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7925 = sz_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7927 = sy_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7929 = sx_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e7936 = (clamp((atan2(_e7726, _e7723) * 2f), -(_e7023), _e7023) * 0.5f);
                                                    let _e7937 = sin(_e7936);
                                                    let _e7938 = cos(_e7936);
                                                    let _e7939 = (_e7670 * _e7937);
                                                    let _e7940 = (_e7672 * _e7937);
                                                    let _e7941 = (_e7674 * _e7937);
                                                    storage_0_4_[_e7701] = bitcast<u32>((((_e7927 * _e7941) + ((_e7923 * _e7939) + (_e7929 * _e7938))) - (_e7925 * _e7940)));
                                                    storage_0_4_[_e7707] = bitcast<u32>(((_e7925 * _e7939) + ((_e7927 * _e7938) + ((_e7923 * _e7940) - (_e7929 * _e7941)))));
                                                    storage_0_4_[_e7713] = bitcast<u32>(((_e7925 * _e7938) + (((_e7929 * _e7940) + (_e7923 * _e7941)) - (_e7927 * _e7939))));
                                                    storage_0_4_[_e7719] = bitcast<u32>(((((_e7923 * _e7938) - (_e7929 * _e7939)) - (_e7927 * _e7940)) - (_e7925 * _e7941)));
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
            let _e7983 = (_e2372 + 1u);
            if (_e7983 == _e77) {
                break;
            } else {
                index_u002e_sroa_u002e_0_ = _e7983;
                continue;
            }
        }
    }
    let _e7998 = storage_0_0_[_e52];
    let _e8003 = storage_0_0_[(_e52 | 1u)];
    let _e8008 = storage_0_0_[(_e52 | 2u)];
    let _e8013 = storage_0_0_[(_e52 | 3u)];
    let _e8018 = storage_0_0_[(_e52 | 4u)];
    let _e8023 = storage_0_0_[(_e52 | 5u)];
    let _e8028 = storage_0_0_[(_e52 | 6u)];
    let _e8033 = storage_0_0_[(_e52 | 7u)];
    let _e8038 = storage_0_0_[(_e52 | 8u)];
    let _e8043 = storage_0_0_[(_e52 | 9u)];
    let _e8048 = storage_0_0_[(_e52 | 10u)];
    let _e8053 = storage_0_0_[(_e52 | 11u)];
    let _e8058 = storage_0_0_[(_e52 | 12u)];
    let _e8063 = storage_0_0_[(_e52 | 13u)];
    let _e8068 = storage_0_0_[(_e52 | 14u)];
    let _e8073 = storage_0_0_[(_e52 | 15u)];
    let _e8078 = storage_0_0_[(_e52 | 26u)];
    let _e8083 = storage_0_0_[(_e52 | 27u)];
    if (_e8083 == 0u) {
    } else {
        slot_index_u002e_sroa_u002e_0_ = 0u;
        loop {
            let _e8329 = slot_index_u002e_sroa_u002e_0_;
            let _e8333 = storage_0_6_[(_e8329 + _e8078)];
            let _e8335 = (_e8333 << 12u);
            if _e84 {
            } else {
                joint_u002e_sroa_u002e_0_2 = 0u;
                loop {
                    let _e8339 = joint_u002e_sroa_u002e_0_2;
                    let _e8342 = ((_e8339 * 36u) + _e67);
                    let _e8347 = storage_0_4_[(_e8342 + 8u)];
                    let _e8348 = bitcast<f32>(_e8347);
                    let _e8353 = storage_0_4_[(_e8342 + 9u)];
                    let _e8354 = bitcast<f32>(_e8353);
                    let _e8359 = storage_0_4_[(_e8342 + 10u)];
                    let _e8360 = bitcast<f32>(_e8359);
                    let _e8365 = storage_0_4_[(_e8342 + 4u)];
                    let _e8366 = bitcast<f32>(_e8365);
                    let _e8371 = storage_0_4_[(_e8342 + 5u)];
                    let _e8372 = bitcast<f32>(_e8371);
                    let _e8377 = storage_0_4_[(_e8342 + 6u)];
                    let _e8378 = bitcast<f32>(_e8377);
                    let _e8383 = storage_0_4_[(_e8342 + 7u)];
                    let _e8384 = bitcast<f32>(_e8383);
                    let _e8387 = storage_0_4_[_e8342];
                    let _e8392 = storage_0_4_[(_e8342 + 1u)];
                    let _e8397 = storage_0_4_[(_e8342 + 2u)];
                    let _e8398 = (_e8366 + _e8366);
                    let _e8399 = (_e8372 + _e8372);
                    let _e8400 = (_e8378 + _e8378);
                    let _e8401 = (_e8398 * _e8366);
                    let _e8402 = (_e8399 * _e8366);
                    let _e8403 = (_e8400 * _e8366);
                    let _e8404 = (_e8399 * _e8372);
                    let _e8405 = (_e8400 * _e8372);
                    let _e8406 = (_e8400 * _e8378);
                    let _e8407 = (_e8398 * _e8384);
                    let _e8408 = (_e8399 * _e8384);
                    let _e8409 = (_e8400 * _e8384);
                    local[0u] = bitcast<u32>(((1f - (_e8404 + _e8406)) * _e8348));
                    local[(0u + 1u)] = bitcast<u32>(((_e8402 + _e8409) * _e8348));
                    local[(0u + 2u)] = bitcast<u32>(((_e8403 - _e8408) * _e8348));
                    local[(0u + 3u)] = bitcast<u32>((_e8348 * 0f));
                    local[(0u + 4u)] = bitcast<u32>(((_e8402 - _e8409) * _e8354));
                    local[(0u + 5u)] = bitcast<u32>(((1f - (_e8401 + _e8406)) * _e8354));
                    local[(0u + 6u)] = bitcast<u32>(((_e8405 + _e8407) * _e8354));
                    local[(0u + 7u)] = bitcast<u32>((_e8354 * 0f));
                    local[(0u + 8u)] = bitcast<u32>(((_e8403 + _e8408) * _e8360));
                    local[(0u + 9u)] = bitcast<u32>(((_e8405 - _e8407) * _e8360));
                    local[(0u + 10u)] = bitcast<u32>(((1f - (_e8401 + _e8404)) * _e8360));
                    local[(0u + 11u)] = bitcast<u32>((_e8360 * 0f));
                    local[(0u + 12u)] = _e8387;
                    local[(0u + 13u)] = _e8392;
                    local[(0u + 14u)] = _e8397;
                    local[(0u + 15u)] = bitcast<u32>(1f);
                    let _e8491 = storage_0_2_[((_e8339 * 20u) + _e62)];
                    if (_e8491 < _e8339) {
                        let _e8495 = ((_e8491 << 5u) + _e8335);
                        let _e8498 = storage_0_5_[_e8495];
                        let _e8503 = storage_0_5_[(_e8495 | 1u)];
                        let _e8508 = storage_0_5_[(_e8495 | 2u)];
                        let _e8513 = storage_0_5_[(_e8495 | 3u)];
                        let _e8518 = storage_0_5_[(_e8495 | 4u)];
                        let _e8523 = storage_0_5_[(_e8495 | 5u)];
                        let _e8528 = storage_0_5_[(_e8495 | 6u)];
                        let _e8533 = storage_0_5_[(_e8495 | 7u)];
                        let _e8538 = storage_0_5_[(_e8495 | 8u)];
                        let _e8543 = storage_0_5_[(_e8495 | 9u)];
                        let _e8548 = storage_0_5_[(_e8495 | 10u)];
                        let _e8553 = storage_0_5_[(_e8495 | 11u)];
                        let _e8558 = storage_0_5_[(_e8495 | 12u)];
                        let _e8563 = storage_0_5_[(_e8495 | 13u)];
                        let _e8568 = storage_0_5_[(_e8495 | 14u)];
                        let _e8573 = storage_0_5_[(_e8495 | 15u)];
                        _32_[0u] = _e8498;
                        _32_[(0u + 1u)] = _e8503;
                        _32_[(0u + 2u)] = _e8508;
                        _32_[(0u + 3u)] = _e8513;
                        _32_[(0u + 4u)] = _e8518;
                        _32_[(0u + 5u)] = _e8523;
                        _32_[(0u + 6u)] = _e8528;
                        _32_[(0u + 7u)] = _e8533;
                        _32_[(0u + 8u)] = _e8538;
                        _32_[(0u + 9u)] = _e8543;
                        _32_[(0u + 10u)] = _e8548;
                        _32_[(0u + 11u)] = _e8553;
                        _32_[(0u + 12u)] = _e8558;
                        _32_[(0u + 13u)] = _e8563;
                        _32_[(0u + 14u)] = _e8568;
                        _32_[(0u + 15u)] = _e8573;
                        let _e8608 = _32_[0u];
                        let _e8609 = bitcast<f32>(_e8608);
                        let _e8614 = _32_[(0u + 1u)];
                        let _e8615 = bitcast<f32>(_e8614);
                        let _e8620 = _32_[(0u + 2u)];
                        let _e8621 = bitcast<f32>(_e8620);
                        let _e8626 = _32_[(0u + 3u)];
                        let _e8627 = bitcast<f32>(_e8626);
                        let _e8632 = _32_[(0u + 4u)];
                        let _e8633 = bitcast<f32>(_e8632);
                        let _e8638 = _32_[(0u + 5u)];
                        let _e8639 = bitcast<f32>(_e8638);
                        let _e8644 = _32_[(0u + 6u)];
                        let _e8645 = bitcast<f32>(_e8644);
                        let _e8650 = _32_[(0u + 7u)];
                        let _e8651 = bitcast<f32>(_e8650);
                        let _e8656 = _32_[(0u + 8u)];
                        let _e8657 = bitcast<f32>(_e8656);
                        let _e8662 = _32_[(0u + 9u)];
                        let _e8663 = bitcast<f32>(_e8662);
                        let _e8668 = _32_[(0u + 10u)];
                        let _e8669 = bitcast<f32>(_e8668);
                        let _e8674 = _32_[(0u + 11u)];
                        let _e8675 = bitcast<f32>(_e8674);
                        let _e8680 = _32_[(0u + 12u)];
                        let _e8681 = bitcast<f32>(_e8680);
                        let _e8686 = _32_[(0u + 13u)];
                        let _e8687 = bitcast<f32>(_e8686);
                        let _e8692 = _32_[(0u + 14u)];
                        let _e8693 = bitcast<f32>(_e8692);
                        let _e8698 = _32_[(0u + 15u)];
                        let _e8699 = bitcast<f32>(_e8698);
                        let _e8702 = local[0u];
                        let _e8703 = bitcast<f32>(_e8702);
                        let _e8709 = local[(0u + 1u)];
                        let _e8710 = bitcast<f32>(_e8709);
                        let _e8717 = local[(0u + 2u)];
                        let _e8718 = bitcast<f32>(_e8717);
                        let _e8725 = local[(0u + 3u)];
                        let _e8726 = bitcast<f32>(_e8725);
                        let _e8754 = local[(0u + 4u)];
                        let _e8755 = bitcast<f32>(_e8754);
                        let _e8760 = local[(0u + 5u)];
                        let _e8761 = bitcast<f32>(_e8760);
                        let _e8766 = local[(0u + 6u)];
                        let _e8767 = bitcast<f32>(_e8766);
                        let _e8772 = local[(0u + 7u)];
                        let _e8773 = bitcast<f32>(_e8772);
                        let _e8806 = local[(0u + 8u)];
                        let _e8807 = bitcast<f32>(_e8806);
                        let _e8812 = local[(0u + 9u)];
                        let _e8813 = bitcast<f32>(_e8812);
                        let _e8818 = local[(0u + 10u)];
                        let _e8819 = bitcast<f32>(_e8818);
                        let _e8824 = local[(0u + 11u)];
                        let _e8825 = bitcast<f32>(_e8824);
                        let _e8858 = local[(0u + 12u)];
                        let _e8859 = bitcast<f32>(_e8858);
                        let _e8864 = local[(0u + 13u)];
                        let _e8865 = bitcast<f32>(_e8864);
                        let _e8870 = local[(0u + 14u)];
                        let _e8871 = bitcast<f32>(_e8870);
                        let _e8876 = local[(0u + 15u)];
                        let _e8877 = bitcast<f32>(_e8876);
                        model[0u] = bitcast<u32>(((((_e8609 * _e8703) + (_e8633 * _e8710)) + (_e8657 * _e8718)) + (_e8681 * _e8726)));
                        model[(0u + 1u)] = bitcast<u32>(((((_e8615 * _e8703) + (_e8639 * _e8710)) + (_e8663 * _e8718)) + (_e8687 * _e8726)));
                        model[(0u + 2u)] = bitcast<u32>(((((_e8621 * _e8703) + (_e8645 * _e8710)) + (_e8669 * _e8718)) + (_e8693 * _e8726)));
                        model[(0u + 3u)] = bitcast<u32>(((((_e8627 * _e8703) + (_e8651 * _e8710)) + (_e8675 * _e8718)) + (_e8699 * _e8726)));
                        model[(0u + 4u)] = bitcast<u32>(((((_e8609 * _e8755) + (_e8633 * _e8761)) + (_e8657 * _e8767)) + (_e8681 * _e8773)));
                        model[(0u + 5u)] = bitcast<u32>(((((_e8615 * _e8755) + (_e8639 * _e8761)) + (_e8663 * _e8767)) + (_e8687 * _e8773)));
                        model[(0u + 6u)] = bitcast<u32>(((((_e8621 * _e8755) + (_e8645 * _e8761)) + (_e8669 * _e8767)) + (_e8693 * _e8773)));
                        model[(0u + 7u)] = bitcast<u32>(((((_e8627 * _e8755) + (_e8651 * _e8761)) + (_e8675 * _e8767)) + (_e8699 * _e8773)));
                        model[(0u + 8u)] = bitcast<u32>(((((_e8609 * _e8807) + (_e8633 * _e8813)) + (_e8657 * _e8819)) + (_e8681 * _e8825)));
                        model[(0u + 9u)] = bitcast<u32>(((((_e8615 * _e8807) + (_e8639 * _e8813)) + (_e8663 * _e8819)) + (_e8687 * _e8825)));
                        model[(0u + 10u)] = bitcast<u32>(((((_e8621 * _e8807) + (_e8645 * _e8813)) + (_e8669 * _e8819)) + (_e8693 * _e8825)));
                        model[(0u + 11u)] = bitcast<u32>(((((_e8627 * _e8807) + (_e8651 * _e8813)) + (_e8675 * _e8819)) + (_e8699 * _e8825)));
                        model[(0u + 12u)] = bitcast<u32>(((((_e8609 * _e8859) + (_e8633 * _e8865)) + (_e8657 * _e8871)) + (_e8681 * _e8877)));
                        model[(0u + 13u)] = bitcast<u32>(((((_e8615 * _e8859) + (_e8639 * _e8865)) + (_e8663 * _e8871)) + (_e8687 * _e8877)));
                        model[(0u + 14u)] = bitcast<u32>(((((_e8621 * _e8859) + (_e8645 * _e8865)) + (_e8669 * _e8871)) + (_e8693 * _e8877)));
                        model[(0u + 15u)] = bitcast<u32>(((((_e8627 * _e8859) + (_e8651 * _e8865)) + (_e8675 * _e8871)) + (_e8699 * _e8877)));
                    } else {
                        unnamed[0u] = _e7998;
                        unnamed[(0u + 1u)] = _e8003;
                        unnamed[(0u + 2u)] = _e8008;
                        unnamed[(0u + 3u)] = _e8013;
                        unnamed[(0u + 4u)] = _e8018;
                        unnamed[(0u + 5u)] = _e8023;
                        unnamed[(0u + 6u)] = _e8028;
                        unnamed[(0u + 7u)] = _e8033;
                        unnamed[(0u + 8u)] = _e8038;
                        unnamed[(0u + 9u)] = _e8043;
                        unnamed[(0u + 10u)] = _e8048;
                        unnamed[(0u + 11u)] = _e8053;
                        unnamed[(0u + 12u)] = _e8058;
                        unnamed[(0u + 13u)] = _e8063;
                        unnamed[(0u + 14u)] = _e8068;
                        unnamed[(0u + 15u)] = _e8073;
                        let _e9018 = unnamed[0u];
                        let _e9019 = bitcast<f32>(_e9018);
                        let _e9024 = unnamed[(0u + 1u)];
                        let _e9025 = bitcast<f32>(_e9024);
                        let _e9030 = unnamed[(0u + 2u)];
                        let _e9031 = bitcast<f32>(_e9030);
                        let _e9036 = unnamed[(0u + 3u)];
                        let _e9037 = bitcast<f32>(_e9036);
                        let _e9042 = unnamed[(0u + 4u)];
                        let _e9043 = bitcast<f32>(_e9042);
                        let _e9048 = unnamed[(0u + 5u)];
                        let _e9049 = bitcast<f32>(_e9048);
                        let _e9054 = unnamed[(0u + 6u)];
                        let _e9055 = bitcast<f32>(_e9054);
                        let _e9060 = unnamed[(0u + 7u)];
                        let _e9061 = bitcast<f32>(_e9060);
                        let _e9066 = unnamed[(0u + 8u)];
                        let _e9067 = bitcast<f32>(_e9066);
                        let _e9072 = unnamed[(0u + 9u)];
                        let _e9073 = bitcast<f32>(_e9072);
                        let _e9078 = unnamed[(0u + 10u)];
                        let _e9079 = bitcast<f32>(_e9078);
                        let _e9084 = unnamed[(0u + 11u)];
                        let _e9085 = bitcast<f32>(_e9084);
                        let _e9090 = unnamed[(0u + 12u)];
                        let _e9091 = bitcast<f32>(_e9090);
                        let _e9096 = unnamed[(0u + 13u)];
                        let _e9097 = bitcast<f32>(_e9096);
                        let _e9102 = unnamed[(0u + 14u)];
                        let _e9103 = bitcast<f32>(_e9102);
                        let _e9108 = unnamed[(0u + 15u)];
                        let _e9109 = bitcast<f32>(_e9108);
                        let _e9112 = local[0u];
                        let _e9113 = bitcast<f32>(_e9112);
                        let _e9119 = local[(0u + 1u)];
                        let _e9120 = bitcast<f32>(_e9119);
                        let _e9127 = local[(0u + 2u)];
                        let _e9128 = bitcast<f32>(_e9127);
                        let _e9135 = local[(0u + 3u)];
                        let _e9136 = bitcast<f32>(_e9135);
                        let _e9164 = local[(0u + 4u)];
                        let _e9165 = bitcast<f32>(_e9164);
                        let _e9170 = local[(0u + 5u)];
                        let _e9171 = bitcast<f32>(_e9170);
                        let _e9176 = local[(0u + 6u)];
                        let _e9177 = bitcast<f32>(_e9176);
                        let _e9182 = local[(0u + 7u)];
                        let _e9183 = bitcast<f32>(_e9182);
                        let _e9216 = local[(0u + 8u)];
                        let _e9217 = bitcast<f32>(_e9216);
                        let _e9222 = local[(0u + 9u)];
                        let _e9223 = bitcast<f32>(_e9222);
                        let _e9228 = local[(0u + 10u)];
                        let _e9229 = bitcast<f32>(_e9228);
                        let _e9234 = local[(0u + 11u)];
                        let _e9235 = bitcast<f32>(_e9234);
                        let _e9268 = local[(0u + 12u)];
                        let _e9269 = bitcast<f32>(_e9268);
                        let _e9274 = local[(0u + 13u)];
                        let _e9275 = bitcast<f32>(_e9274);
                        let _e9280 = local[(0u + 14u)];
                        let _e9281 = bitcast<f32>(_e9280);
                        let _e9286 = local[(0u + 15u)];
                        let _e9287 = bitcast<f32>(_e9286);
                        model[0u] = bitcast<u32>(((((_e9019 * _e9113) + (_e9043 * _e9120)) + (_e9067 * _e9128)) + (_e9091 * _e9136)));
                        model[(0u + 1u)] = bitcast<u32>(((((_e9025 * _e9113) + (_e9049 * _e9120)) + (_e9073 * _e9128)) + (_e9097 * _e9136)));
                        model[(0u + 2u)] = bitcast<u32>(((((_e9031 * _e9113) + (_e9055 * _e9120)) + (_e9079 * _e9128)) + (_e9103 * _e9136)));
                        model[(0u + 3u)] = bitcast<u32>(((((_e9037 * _e9113) + (_e9061 * _e9120)) + (_e9085 * _e9128)) + (_e9109 * _e9136)));
                        model[(0u + 4u)] = bitcast<u32>(((((_e9019 * _e9165) + (_e9043 * _e9171)) + (_e9067 * _e9177)) + (_e9091 * _e9183)));
                        model[(0u + 5u)] = bitcast<u32>(((((_e9025 * _e9165) + (_e9049 * _e9171)) + (_e9073 * _e9177)) + (_e9097 * _e9183)));
                        model[(0u + 6u)] = bitcast<u32>(((((_e9031 * _e9165) + (_e9055 * _e9171)) + (_e9079 * _e9177)) + (_e9103 * _e9183)));
                        model[(0u + 7u)] = bitcast<u32>(((((_e9037 * _e9165) + (_e9061 * _e9171)) + (_e9085 * _e9177)) + (_e9109 * _e9183)));
                        model[(0u + 8u)] = bitcast<u32>(((((_e9019 * _e9217) + (_e9043 * _e9223)) + (_e9067 * _e9229)) + (_e9091 * _e9235)));
                        model[(0u + 9u)] = bitcast<u32>(((((_e9025 * _e9217) + (_e9049 * _e9223)) + (_e9073 * _e9229)) + (_e9097 * _e9235)));
                        model[(0u + 10u)] = bitcast<u32>(((((_e9031 * _e9217) + (_e9055 * _e9223)) + (_e9079 * _e9229)) + (_e9103 * _e9235)));
                        model[(0u + 11u)] = bitcast<u32>(((((_e9037 * _e9217) + (_e9061 * _e9223)) + (_e9085 * _e9229)) + (_e9109 * _e9235)));
                        model[(0u + 12u)] = bitcast<u32>(((((_e9019 * _e9269) + (_e9043 * _e9275)) + (_e9067 * _e9281)) + (_e9091 * _e9287)));
                        model[(0u + 13u)] = bitcast<u32>(((((_e9025 * _e9269) + (_e9049 * _e9275)) + (_e9073 * _e9281)) + (_e9097 * _e9287)));
                        model[(0u + 14u)] = bitcast<u32>(((((_e9031 * _e9269) + (_e9055 * _e9275)) + (_e9079 * _e9281)) + (_e9103 * _e9287)));
                        model[(0u + 15u)] = bitcast<u32>(((((_e9037 * _e9269) + (_e9061 * _e9275)) + (_e9085 * _e9281)) + (_e9109 * _e9287)));
                    }
                    let _e9396 = model[(0u + 3u)];
                    let _e9399 = model[(0u + 2u)];
                    let _e9402 = model[(0u + 1u)];
                    let _e9405 = model[0u];
                    let _e9408 = model[(0u + 15u)];
                    let _e9411 = model[(0u + 14u)];
                    let _e9414 = model[(0u + 13u)];
                    let _e9417 = model[(0u + 12u)];
                    let _e9420 = model[(0u + 11u)];
                    let _e9423 = model[(0u + 10u)];
                    let _e9426 = model[(0u + 9u)];
                    let _e9429 = model[(0u + 8u)];
                    let _e9432 = model[(0u + 7u)];
                    let _e9435 = model[(0u + 6u)];
                    let _e9438 = model[(0u + 5u)];
                    let _e9441 = model[(0u + 4u)];
                    let _e9444 = ((_e8339 << 5u) + _e8335);
                    storage_0_5_[_e9444] = _e9405;
                    storage_0_5_[(_e9444 | 1u)] = _e9402;
                    storage_0_5_[(_e9444 | 2u)] = _e9399;
                    storage_0_5_[(_e9444 | 3u)] = _e9396;
                    storage_0_5_[(_e9444 | 4u)] = _e9441;
                    storage_0_5_[(_e9444 | 5u)] = _e9438;
                    storage_0_5_[(_e9444 | 6u)] = _e9435;
                    storage_0_5_[(_e9444 | 7u)] = _e9432;
                    storage_0_5_[(_e9444 | 8u)] = _e9429;
                    storage_0_5_[(_e9444 | 9u)] = _e9426;
                    storage_0_5_[(_e9444 | 10u)] = _e9423;
                    storage_0_5_[(_e9444 | 11u)] = _e9420;
                    storage_0_5_[(_e9444 | 12u)] = _e9417;
                    storage_0_5_[(_e9444 | 13u)] = _e9414;
                    storage_0_5_[(_e9444 | 14u)] = _e9411;
                    storage_0_5_[(_e9444 | 15u)] = _e9408;
                    let _e9508 = (_e8339 + 1u);
                    if (_e9508 == _e82) {
                        joint_u002e_sroa_u002e_0_1 = 0u;
                        break;
                    } else {
                        joint_u002e_sroa_u002e_0_2 = _e9508;
                        continue;
                    }
                }
                loop {
                    let _e9530 = joint_u002e_sroa_u002e_0_1;
                    let _e9533 = ((_e9530 << 5u) + _e8335);
                    let _e9536 = storage_0_5_[_e9533];
                    let _e9538 = (_e9533 | 1u);
                    let _e9541 = storage_0_5_[_e9538];
                    let _e9543 = (_e9533 | 2u);
                    let _e9546 = storage_0_5_[_e9543];
                    let _e9548 = (_e9533 | 3u);
                    let _e9551 = storage_0_5_[_e9548];
                    let _e9553 = (_e9533 | 4u);
                    let _e9556 = storage_0_5_[_e9553];
                    let _e9558 = (_e9533 | 5u);
                    let _e9561 = storage_0_5_[_e9558];
                    let _e9563 = (_e9533 | 6u);
                    let _e9566 = storage_0_5_[_e9563];
                    let _e9568 = (_e9533 | 7u);
                    let _e9571 = storage_0_5_[_e9568];
                    let _e9573 = (_e9533 | 8u);
                    let _e9576 = storage_0_5_[_e9573];
                    let _e9578 = (_e9533 | 9u);
                    let _e9581 = storage_0_5_[_e9578];
                    let _e9583 = (_e9533 | 10u);
                    let _e9586 = storage_0_5_[_e9583];
                    let _e9588 = (_e9533 | 11u);
                    let _e9591 = storage_0_5_[_e9588];
                    let _e9593 = (_e9533 | 12u);
                    let _e9596 = storage_0_5_[_e9593];
                    let _e9598 = (_e9533 | 13u);
                    let _e9601 = storage_0_5_[_e9598];
                    let _e9603 = (_e9533 | 14u);
                    let _e9606 = storage_0_5_[_e9603];
                    let _e9608 = (_e9533 | 15u);
                    let _e9611 = storage_0_5_[_e9608];
                    model1_[0u] = _e9536;
                    model1_[(0u + 1u)] = _e9541;
                    model1_[(0u + 2u)] = _e9546;
                    model1_[(0u + 3u)] = _e9551;
                    model1_[(0u + 4u)] = _e9556;
                    model1_[(0u + 5u)] = _e9561;
                    model1_[(0u + 6u)] = _e9566;
                    model1_[(0u + 7u)] = _e9571;
                    model1_[(0u + 8u)] = _e9576;
                    model1_[(0u + 9u)] = _e9581;
                    model1_[(0u + 10u)] = _e9586;
                    model1_[(0u + 11u)] = _e9591;
                    model1_[(0u + 12u)] = _e9596;
                    model1_[(0u + 13u)] = _e9601;
                    model1_[(0u + 14u)] = _e9606;
                    model1_[(0u + 15u)] = _e9611;
                    let _e9646 = ((_e9530 * 20u) + _e62);
                    let _e9651 = storage_0_2_[(_e9646 + 4u)];
                    let _e9656 = storage_0_2_[(_e9646 + 5u)];
                    let _e9661 = storage_0_2_[(_e9646 + 6u)];
                    let _e9666 = storage_0_2_[(_e9646 + 7u)];
                    let _e9671 = storage_0_2_[(_e9646 + 8u)];
                    let _e9676 = storage_0_2_[(_e9646 + 9u)];
                    let _e9681 = storage_0_2_[(_e9646 + 10u)];
                    let _e9686 = storage_0_2_[(_e9646 + 11u)];
                    let _e9691 = storage_0_2_[(_e9646 + 12u)];
                    let _e9696 = storage_0_2_[(_e9646 + 13u)];
                    let _e9701 = storage_0_2_[(_e9646 + 14u)];
                    let _e9706 = storage_0_2_[(_e9646 + 15u)];
                    let _e9711 = storage_0_2_[(_e9646 + 16u)];
                    let _e9716 = storage_0_2_[(_e9646 + 17u)];
                    let _e9721 = storage_0_2_[(_e9646 + 18u)];
                    let _e9726 = storage_0_2_[(_e9646 + 19u)];
                    inverse_bind[0u] = _e9651;
                    inverse_bind[(0u + 1u)] = _e9656;
                    inverse_bind[(0u + 2u)] = _e9661;
                    inverse_bind[(0u + 3u)] = _e9666;
                    inverse_bind[(0u + 4u)] = _e9671;
                    inverse_bind[(0u + 5u)] = _e9676;
                    inverse_bind[(0u + 6u)] = _e9681;
                    inverse_bind[(0u + 7u)] = _e9686;
                    inverse_bind[(0u + 8u)] = _e9691;
                    inverse_bind[(0u + 9u)] = _e9696;
                    inverse_bind[(0u + 10u)] = _e9701;
                    inverse_bind[(0u + 11u)] = _e9706;
                    inverse_bind[(0u + 12u)] = _e9711;
                    inverse_bind[(0u + 13u)] = _e9716;
                    inverse_bind[(0u + 14u)] = _e9721;
                    inverse_bind[(0u + 15u)] = _e9726;
                    let _e9761 = model1_[0u];
                    let _e9762 = bitcast<f32>(_e9761);
                    let _e9767 = model1_[(0u + 1u)];
                    let _e9768 = bitcast<f32>(_e9767);
                    let _e9773 = model1_[(0u + 2u)];
                    let _e9774 = bitcast<f32>(_e9773);
                    let _e9779 = model1_[(0u + 3u)];
                    let _e9780 = bitcast<f32>(_e9779);
                    let _e9785 = model1_[(0u + 4u)];
                    let _e9786 = bitcast<f32>(_e9785);
                    let _e9791 = model1_[(0u + 5u)];
                    let _e9792 = bitcast<f32>(_e9791);
                    let _e9797 = model1_[(0u + 6u)];
                    let _e9798 = bitcast<f32>(_e9797);
                    let _e9803 = model1_[(0u + 7u)];
                    let _e9804 = bitcast<f32>(_e9803);
                    let _e9809 = model1_[(0u + 8u)];
                    let _e9810 = bitcast<f32>(_e9809);
                    let _e9815 = model1_[(0u + 9u)];
                    let _e9816 = bitcast<f32>(_e9815);
                    let _e9821 = model1_[(0u + 10u)];
                    let _e9822 = bitcast<f32>(_e9821);
                    let _e9827 = model1_[(0u + 11u)];
                    let _e9828 = bitcast<f32>(_e9827);
                    let _e9833 = model1_[(0u + 12u)];
                    let _e9834 = bitcast<f32>(_e9833);
                    let _e9839 = model1_[(0u + 13u)];
                    let _e9840 = bitcast<f32>(_e9839);
                    let _e9845 = model1_[(0u + 14u)];
                    let _e9846 = bitcast<f32>(_e9845);
                    let _e9851 = model1_[(0u + 15u)];
                    let _e9852 = bitcast<f32>(_e9851);
                    let _e9855 = inverse_bind[0u];
                    let _e9856 = bitcast<f32>(_e9855);
                    let _e9862 = inverse_bind[(0u + 1u)];
                    let _e9863 = bitcast<f32>(_e9862);
                    let _e9870 = inverse_bind[(0u + 2u)];
                    let _e9871 = bitcast<f32>(_e9870);
                    let _e9878 = inverse_bind[(0u + 3u)];
                    let _e9879 = bitcast<f32>(_e9878);
                    let _e9907 = inverse_bind[(0u + 4u)];
                    let _e9908 = bitcast<f32>(_e9907);
                    let _e9913 = inverse_bind[(0u + 5u)];
                    let _e9914 = bitcast<f32>(_e9913);
                    let _e9919 = inverse_bind[(0u + 6u)];
                    let _e9920 = bitcast<f32>(_e9919);
                    let _e9925 = inverse_bind[(0u + 7u)];
                    let _e9926 = bitcast<f32>(_e9925);
                    let _e9959 = inverse_bind[(0u + 8u)];
                    let _e9960 = bitcast<f32>(_e9959);
                    let _e9965 = inverse_bind[(0u + 9u)];
                    let _e9966 = bitcast<f32>(_e9965);
                    let _e9971 = inverse_bind[(0u + 10u)];
                    let _e9972 = bitcast<f32>(_e9971);
                    let _e9977 = inverse_bind[(0u + 11u)];
                    let _e9978 = bitcast<f32>(_e9977);
                    let _e10011 = inverse_bind[(0u + 12u)];
                    let _e10012 = bitcast<f32>(_e10011);
                    let _e10017 = inverse_bind[(0u + 13u)];
                    let _e10018 = bitcast<f32>(_e10017);
                    let _e10023 = inverse_bind[(0u + 14u)];
                    let _e10024 = bitcast<f32>(_e10023);
                    let _e10029 = inverse_bind[(0u + 15u)];
                    let _e10030 = bitcast<f32>(_e10029);
                    skin[0u] = bitcast<u32>(((((_e9762 * _e9856) + (_e9786 * _e9863)) + (_e9810 * _e9871)) + (_e9834 * _e9879)));
                    skin[(0u + 1u)] = bitcast<u32>(((((_e9768 * _e9856) + (_e9792 * _e9863)) + (_e9816 * _e9871)) + (_e9840 * _e9879)));
                    skin[(0u + 2u)] = bitcast<u32>(((((_e9774 * _e9856) + (_e9798 * _e9863)) + (_e9822 * _e9871)) + (_e9846 * _e9879)));
                    skin[(0u + 3u)] = bitcast<u32>(((((_e9780 * _e9856) + (_e9804 * _e9863)) + (_e9828 * _e9871)) + (_e9852 * _e9879)));
                    skin[(0u + 4u)] = bitcast<u32>(((((_e9762 * _e9908) + (_e9786 * _e9914)) + (_e9810 * _e9920)) + (_e9834 * _e9926)));
                    skin[(0u + 5u)] = bitcast<u32>(((((_e9768 * _e9908) + (_e9792 * _e9914)) + (_e9816 * _e9920)) + (_e9840 * _e9926)));
                    skin[(0u + 6u)] = bitcast<u32>(((((_e9774 * _e9908) + (_e9798 * _e9914)) + (_e9822 * _e9920)) + (_e9846 * _e9926)));
                    skin[(0u + 7u)] = bitcast<u32>(((((_e9780 * _e9908) + (_e9804 * _e9914)) + (_e9828 * _e9920)) + (_e9852 * _e9926)));
                    skin[(0u + 8u)] = bitcast<u32>(((((_e9762 * _e9960) + (_e9786 * _e9966)) + (_e9810 * _e9972)) + (_e9834 * _e9978)));
                    skin[(0u + 9u)] = bitcast<u32>(((((_e9768 * _e9960) + (_e9792 * _e9966)) + (_e9816 * _e9972)) + (_e9840 * _e9978)));
                    skin[(0u + 10u)] = bitcast<u32>(((((_e9774 * _e9960) + (_e9798 * _e9966)) + (_e9822 * _e9972)) + (_e9846 * _e9978)));
                    skin[(0u + 11u)] = bitcast<u32>(((((_e9780 * _e9960) + (_e9804 * _e9966)) + (_e9828 * _e9972)) + (_e9852 * _e9978)));
                    skin[(0u + 12u)] = bitcast<u32>(((((_e9762 * _e10012) + (_e9786 * _e10018)) + (_e9810 * _e10024)) + (_e9834 * _e10030)));
                    skin[(0u + 13u)] = bitcast<u32>(((((_e9768 * _e10012) + (_e9792 * _e10018)) + (_e9816 * _e10024)) + (_e9840 * _e10030)));
                    skin[(0u + 14u)] = bitcast<u32>(((((_e9774 * _e10012) + (_e9798 * _e10018)) + (_e9822 * _e10024)) + (_e9846 * _e10030)));
                    skin[(0u + 15u)] = bitcast<u32>(((((_e9780 * _e10012) + (_e9804 * _e10018)) + (_e9828 * _e10024)) + (_e9852 * _e10030)));
                    let _e10139 = skin[(0u + 15u)];
                    let _e10142 = skin[(0u + 14u)];
                    let _e10145 = skin[(0u + 13u)];
                    let _e10148 = skin[(0u + 12u)];
                    let _e10151 = skin[(0u + 11u)];
                    let _e10154 = skin[(0u + 10u)];
                    let _e10157 = skin[(0u + 9u)];
                    let _e10160 = skin[(0u + 8u)];
                    let _e10163 = skin[(0u + 7u)];
                    let _e10166 = skin[(0u + 6u)];
                    let _e10169 = skin[(0u + 5u)];
                    let _e10172 = skin[(0u + 4u)];
                    let _e10175 = skin[(0u + 3u)];
                    let _e10178 = skin[(0u + 2u)];
                    let _e10181 = skin[(0u + 1u)];
                    let _e10184 = skin[0u];
                    storage_0_5_[_e9533] = _e10184;
                    storage_0_5_[_e9538] = _e10181;
                    storage_0_5_[_e9543] = _e10178;
                    storage_0_5_[_e9548] = _e10175;
                    storage_0_5_[_e9553] = _e10172;
                    storage_0_5_[_e9558] = _e10169;
                    storage_0_5_[_e9563] = _e10166;
                    storage_0_5_[_e9568] = _e10163;
                    storage_0_5_[_e9573] = _e10160;
                    storage_0_5_[_e9578] = _e10157;
                    storage_0_5_[_e9583] = _e10154;
                    storage_0_5_[_e9588] = _e10151;
                    storage_0_5_[_e9593] = _e10148;
                    storage_0_5_[_e9598] = _e10145;
                    storage_0_5_[_e9603] = _e10142;
                    storage_0_5_[_e9608] = _e10139;
                    let _e10219 = skin[0u];
                    let _e10220 = bitcast<f32>(_e10219);
                    let _e10225 = skin[(0u + 1u)];
                    let _e10226 = bitcast<f32>(_e10225);
                    let _e10231 = skin[(0u + 2u)];
                    let _e10232 = bitcast<f32>(_e10231);
                    let _e10237 = skin[(0u + 4u)];
                    let _e10238 = bitcast<f32>(_e10237);
                    let _e10243 = skin[(0u + 5u)];
                    let _e10244 = bitcast<f32>(_e10243);
                    let _e10249 = skin[(0u + 6u)];
                    let _e10250 = bitcast<f32>(_e10249);
                    let _e10255 = skin[(0u + 8u)];
                    let _e10256 = bitcast<f32>(_e10255);
                    let _e10261 = skin[(0u + 9u)];
                    let _e10262 = bitcast<f32>(_e10261);
                    let _e10267 = skin[(0u + 10u)];
                    let _e10268 = bitcast<f32>(_e10267);
                    let _e10283 = dot(vec3<f32>(cross(vec3<f32>(_e10220, _e10226, _e10232), vec3<f32>(_e10238, _e10244, _e10250)).x, cross(vec3<f32>(_e10220, _e10226, _e10232), vec3<f32>(_e10238, _e10244, _e10250)).y, cross(vec3<f32>(_e10220, _e10226, _e10232), vec3<f32>(_e10238, _e10244, _e10250)).z), vec3<f32>(_e10256, _e10262, _e10268));
                    let _e10296 = select((1f / _e10283), 0f, (!((abs(_e10283) <= 3.4028235e38f)) | !((abs(_e10283) >= 0.000000000001f))));
                    if (_e10296 == 0f) {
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
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e10220, _e10226, _e10232), vec3<f32>(_e10238, _e10244, _e10250)).z * _e10296);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e10220, _e10226, _e10232), vec3<f32>(_e10238, _e10244, _e10250)).y * _e10296);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e10220, _e10226, _e10232), vec3<f32>(_e10238, _e10244, _e10250)).x * _e10296);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_ = (_e10296 * cross(vec3<f32>(_e10256, _e10262, _e10268), vec3<f32>(_e10220, _e10226, _e10232)).z);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_ = (_e10296 * cross(vec3<f32>(_e10256, _e10262, _e10268), vec3<f32>(_e10220, _e10226, _e10232)).y);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_ = (_e10296 * cross(vec3<f32>(_e10256, _e10262, _e10268), vec3<f32>(_e10220, _e10226, _e10232)).x);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_ = (_e10296 * cross(vec3<f32>(_e10238, _e10244, _e10250), vec3<f32>(_e10256, _e10262, _e10268)).z);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e10238, _e10244, _e10250), vec3<f32>(_e10256, _e10262, _e10268)).y * _e10296);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e10238, _e10244, _e10250), vec3<f32>(_e10256, _e10262, _e10268)).x * _e10296);
                    }
                    let _e10360 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_;
                    let _e10362 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_;
                    let _e10364 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_;
                    let _e10366 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_;
                    let _e10368 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_;
                    let _e10370 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_;
                    let _e10372 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_;
                    let _e10374 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_;
                    let _e10376 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_;
                    _54_[0u] = bitcast<u32>(_e10376);
                    _54_[(0u + 1u)] = bitcast<u32>(_e10374);
                    _54_[(0u + 2u)] = bitcast<u32>(_e10372);
                    _54_[(0u + 3u)] = bitcast<u32>(0f);
                    _54_[(0u + 4u)] = bitcast<u32>(_e10370);
                    _54_[(0u + 5u)] = bitcast<u32>(_e10368);
                    _54_[(0u + 6u)] = bitcast<u32>(_e10366);
                    _54_[(0u + 7u)] = bitcast<u32>(0f);
                    _54_[(0u + 8u)] = bitcast<u32>(_e10364);
                    _54_[(0u + 9u)] = bitcast<u32>(_e10362);
                    _54_[(0u + 10u)] = bitcast<u32>(_e10360);
                    let _e10433 = (0u + 11u);
                    _54_[_e10433] = 0u;
                    _54_[(_e10433 + 1u)] = 0u;
                    _54_[(_e10433 + 2u)] = 0u;
                    _54_[(_e10433 + 3u)] = 0u;
                    _54_[(0u + 15u)] = bitcast<u32>(1f);
                    let _e10457 = _54_[(0u + 3u)];
                    let _e10460 = _54_[(0u + 2u)];
                    let _e10463 = _54_[(0u + 1u)];
                    let _e10466 = _54_[0u];
                    let _e10469 = _54_[(0u + 15u)];
                    let _e10472 = _54_[(0u + 14u)];
                    let _e10475 = _54_[(0u + 13u)];
                    let _e10478 = _54_[(0u + 12u)];
                    let _e10481 = _54_[(0u + 11u)];
                    let _e10484 = _54_[(0u + 10u)];
                    let _e10487 = _54_[(0u + 9u)];
                    let _e10490 = _54_[(0u + 8u)];
                    let _e10493 = _54_[(0u + 7u)];
                    let _e10496 = _54_[(0u + 6u)];
                    let _e10499 = _54_[(0u + 5u)];
                    let _e10502 = _54_[(0u + 4u)];
                    storage_0_5_[(_e9533 | 16u)] = _e10466;
                    storage_0_5_[(_e9533 | 17u)] = _e10463;
                    storage_0_5_[(_e9533 | 18u)] = _e10460;
                    storage_0_5_[(_e9533 | 19u)] = _e10457;
                    storage_0_5_[(_e9533 | 20u)] = _e10502;
                    storage_0_5_[(_e9533 | 21u)] = _e10499;
                    storage_0_5_[(_e9533 | 22u)] = _e10496;
                    storage_0_5_[(_e9533 | 23u)] = _e10493;
                    storage_0_5_[(_e9533 | 24u)] = _e10490;
                    storage_0_5_[(_e9533 | 25u)] = _e10487;
                    storage_0_5_[(_e9533 | 26u)] = _e10484;
                    storage_0_5_[(_e9533 | 27u)] = _e10481;
                    storage_0_5_[(_e9533 | 28u)] = _e10478;
                    storage_0_5_[(_e9533 | 29u)] = _e10475;
                    storage_0_5_[(_e9533 | 30u)] = _e10472;
                    storage_0_5_[(_e9533 | 31u)] = _e10469;
                    let _e10568 = (_e9530 + 1u);
                    if (_e10568 == _e82) {
                        break;
                    } else {
                        joint_u002e_sroa_u002e_0_1 = _e10568;
                        continue;
                    }
                }
            }
            let _e10572 = (_e8329 + 1u);
            if (_e10572 == _e8083) {
                break;
            } else {
                slot_index_u002e_sroa_u002e_0_ = _e10572;
                continue;
            }
        }
    }
    return;
}
