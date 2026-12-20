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

fn _RNvNtCs_12ornis_gpu_ik6solver13triangle_area(unnamed_2: f32, unnamed_3: f32, unnamed_4: f32) -> f32 {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e3 = (unnamed_2 < unnamed_3);
    let _e4 = select(unnamed_3, unnamed_2, _e3);
    let _e5 = select(unnamed_2, unnamed_3, _e3);
    let _e6 = (_e5 < unnamed_4);
    let _e7 = select(unnamed_4, _e5, _e6);
    let _e8 = select(_e5, unnamed_4, _e6);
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
    var _21_1: array<u32, 3>;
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
            _21_1[0u] = bitcast<u32>(((_e230 * cross(vec3<f32>(_e169, _e175, _e181), vec3<f32>(_e190, _e196, _e202)).x) + ((_e186 * _e190) + (_e169 * _e210))));
            _21_1[(0u + 1u)] = bitcast<u32>((((_e186 * _e196) + (_e175 * _e210)) + (_e230 * cross(vec3<f32>(_e169, _e175, _e181), vec3<f32>(_e190, _e196, _e202)).y)));
            _21_1[(0u + 2u)] = bitcast<u32>((((_e186 * _e202) + (_e181 * _e210)) + (_e230 * cross(vec3<f32>(_e169, _e175, _e181), vec3<f32>(_e190, _e196, _e202)).z)));
            let _e252 = _21_1[0u];
            let _e257 = _21_1[(0u + 1u)];
            let _e262 = _21_1[(0u + 2u)];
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
    var _21_: array<u32, 3>;
    var _23_: array<u32, 3>;
    var _29_: array<u32, 4>;
    var _32_: array<u32, 16>;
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
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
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
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_1: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_2: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_3: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_4: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_5: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_6: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_7: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_101_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_107_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_110_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_cursor_u002e_sroa_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_ret: array<u32, 1>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_step_u002e_sroa_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_1: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_2: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_3: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_4: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_5: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_6: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_7: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_101_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_107_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_110_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_cursor_u002e_sroa_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_ret: array<u32, 1>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_step_u002e_sroa_u002e_0_: u32;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta: array<u32, 4>;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var aim: array<u32, 3>;
    var current: array<u32, 4>;
    var current_1: array<u32, 3>;
    var cursor_u002e_sroa_u002e_0_: u32;
    var cursor_u002e_sroa_u002e_0_u002e_014_: u32;
    var cursor_u002e_sroa_u002e_0_u002e_024_: u32;
    var cursor_u002e_sroa_u002e_0_u002e_1_: u32;
    var cursor_u002e_sroa_u002e_0_u002e_1_1: u32;
    var exit_id: u32;
    var index_u002e_sroa_u002e_0_u002e_047_: u32;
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
    var out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_moved_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_total_u002e_sroa_u002e_0_u002e_2_: f32;
    var out_u002e_total_u002e_sroa_u002e_4_u002e_2_: f32;
    var out_u002e_total_u002e_sroa_u002e_6_u002e_2_: f32;
    var out_u002e_weight_sum_u002e_sroa_u002e_0_u002e_2_: f32;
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
    var unnamed: array<u32, 16>;
    var unnamed_1: array<u32, 3>;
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
    let _e44 = (global_invocation_id.x << 5u);
    let _e49 = storage_0_0_[(_e44 | 16u)];
    let _e54 = storage_0_0_[(_e44 | 17u)];
    let _e59 = storage_0_0_[(_e44 | 18u)];
    let _e64 = storage_0_0_[(_e44 | 19u)];
    let _e69 = storage_0_0_[(_e44 | 20u)];
    let _e74 = storage_0_0_[(_e44 | 21u)];
    let _e76 = (_e74 == 0u);
    if _e76 {
    } else {
        joint_u002e_sroa_u002e_0_u002e_010_ = 0u;
        loop {
            let _e80 = joint_u002e_sroa_u002e_0_u002e_010_;
            let _e83 = ((_e80 * 36u) + _e59);
            let _e86 = ((_e80 * 12u) + _e49);
            let _e89 = storage_0_1_[_e86];
            storage_0_4_[_e83] = _e89;
            let _e98 = storage_0_1_[(_e86 + 1u)];
            storage_0_4_[(_e83 + 1u)] = _e98;
            let _e107 = storage_0_1_[(_e86 + 2u)];
            storage_0_4_[(_e83 + 2u)] = _e107;
            let _e116 = storage_0_1_[(_e86 + 3u)];
            storage_0_4_[(_e83 + 3u)] = _e116;
            let _e125 = storage_0_1_[(_e86 + 4u)];
            storage_0_4_[(_e83 + 4u)] = _e125;
            let _e134 = storage_0_1_[(_e86 + 5u)];
            storage_0_4_[(_e83 + 5u)] = _e134;
            let _e143 = storage_0_1_[(_e86 + 6u)];
            storage_0_4_[(_e83 + 6u)] = _e143;
            let _e152 = storage_0_1_[(_e86 + 7u)];
            storage_0_4_[(_e83 + 7u)] = _e152;
            let _e161 = storage_0_1_[(_e86 + 8u)];
            storage_0_4_[(_e83 + 8u)] = _e161;
            let _e170 = storage_0_1_[(_e86 + 9u)];
            storage_0_4_[(_e83 + 9u)] = _e170;
            let _e179 = storage_0_1_[(_e86 + 10u)];
            storage_0_4_[(_e83 + 10u)] = _e179;
            let _e188 = storage_0_1_[(_e86 + 11u)];
            storage_0_4_[(_e83 + 11u)] = _e188;
            let _e192 = (_e80 + 1u);
            if (_e192 == _e74) {
                break;
            } else {
                joint_u002e_sroa_u002e_0_u002e_010_ = _e192;
                continue;
            }
        }
    }
    let _e199 = storage_0_0_[(_e44 | 24u)];
    if (_e199 == 0u) {
    } else {
        let _e206 = storage_0_0_[(_e44 | 23u)];
        let _e211 = storage_0_0_[(_e44 | 25u)];
        let _e212 = bitcast<f32>(_e211);
        if ((_e206 >= _e74) | (_e212 <= 0f)) {
        } else {
            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
            if (_e69 == 0u) {
                total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = 0f;
                total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa = 0f;
                total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
            } else {
                let _e233 = ((_e74 * 36u) + _e59);
                weight_sum_u002e_sroa_u002e_0_u002e_090_ = 0f;
                index_u002e_sroa_u002e_0_u002e_089_ = 0u;
                total_u002e_sroa_u002e_0_u002e_088_ = 0f;
                total_u002e_sroa_u002e_4_u002e_087_ = 0f;
                total_u002e_sroa_u002e_6_u002e_086_ = 0f;
                loop {
                    let _e249 = weight_sum_u002e_sroa_u002e_0_u002e_090_;
                    let _e251 = index_u002e_sroa_u002e_0_u002e_089_;
                    let _e253 = total_u002e_sroa_u002e_0_u002e_088_;
                    let _e255 = total_u002e_sroa_u002e_4_u002e_087_;
                    let _e257 = total_u002e_sroa_u002e_6_u002e_086_;
                    let _e260 = ((_e251 << 4u) + _e64);
                    let _e263 = storage_0_3_[_e260];
                    if (_e263 == 0u) {
                        let _e270 = storage_0_3_[(_e260 + 12u)];
                        let _e271 = bitcast<f32>(_e270);
                        if !((_e271 <= 0f)) {
                            let _e279 = storage_0_3_[(_e260 + 1u)];
                            let _e284 = storage_0_3_[(_e260 + 2u)];
                            let _e289 = storage_0_3_[(_e260 + 3u)];
                            triple[0u] = _e279;
                            triple[(0u + 1u)] = _e284;
                            triple[(0u + 2u)] = _e289;
                            let _e297 = (_e260 + 4u);
                            let _e300 = storage_0_3_[_e297];
                            let _e302 = (_e260 + 5u);
                            let _e305 = storage_0_3_[_e302];
                            let _e307 = (_e260 + 6u);
                            let _e310 = storage_0_3_[_e307];
                            _23_[0u] = _e300;
                            _23_[(0u + 1u)] = _e305;
                            _23_[(0u + 2u)] = _e310;
                            let _e333 = triple[0u];
                            let _e338 = triple[(0u + 1u)];
                            let _e343 = triple[(0u + 2u)];
                            if (((_e333 >= _e74) | (_e338 >= _e74)) | (_e343 >= _e74)) {
                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                            } else {
                                let _e353 = _23_[0u];
                                let _e354 = bitcast<f32>(_e353);
                                if !((abs(_e354) <= 3.4028235e38f)) {
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                } else {
                                    let _e365 = _23_[(0u + 1u)];
                                    let _e366 = bitcast<f32>(_e365);
                                    if !((abs(_e366) <= 3.4028235e38f)) {
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                    } else {
                                        let _e377 = _23_[(0u + 2u)];
                                        let _e378 = bitcast<f32>(_e377);
                                        if ((_e271 <= 0f) | !((abs(_e378) <= 3.4028235e38f))) {
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                        } else {
                                            let _e393 = storage_0_2_[((_e343 * 20u) + _e54)];
                                            if (_e393 < _e74) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_ = 0u;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_ = 0u;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_cursor_u002e_sroa_u002e_0_ = _e393;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_step_u002e_sroa_u002e_0_ = 0u;
                                                loop {
                                                    let _e403 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_;
                                                    let _e405 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_;
                                                    let _e407 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_cursor_u002e_sroa_u002e_0_;
                                                    let _e409 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_step_u002e_sroa_u002e_0_;
                                                    let _e411 = (_e407 == _e333);
                                                    if (_e407 == _e338) {
                                                        if _e411 {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e405;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                        }
                                                    } else {
                                                        if _e411 {
                                                            if (_e403 == 1u) {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e405;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 0u;
                                                            }
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e405;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = _e403;
                                                        }
                                                    }
                                                    let _e431 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e431;
                                                    let _e434 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_;
                                                    let _e440 = storage_0_2_[((_e407 * 20u) + _e54)];
                                                    let _e442 = (_e409 + 1u);
                                                    if ((_e442 < _e74) & (_e440 < _e74)) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_ = _e434;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_ = _e431;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_cursor_u002e_sroa_u002e_0_ = _e440;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_step_u002e_sroa_u002e_0_ = _e442;
                                                        continue;
                                                    } else {
                                                        break;
                                                    }
                                                }
                                                let _e459 = out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                                if (_e459 == 0u) {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                } else {
                                                    let _e466 = ((_e333 * 36u) + _e59);
                                                    let _e471 = storage_0_4_[(_e466 + 12u)];
                                                    let _e472 = bitcast<f32>(_e471);
                                                    let _e477 = storage_0_4_[(_e466 + 13u)];
                                                    let _e478 = bitcast<f32>(_e477);
                                                    let _e483 = storage_0_4_[(_e466 + 14u)];
                                                    let _e484 = bitcast<f32>(_e483);
                                                    let _e487 = ((_e338 * 36u) + _e59);
                                                    let _e489 = (_e487 + 12u);
                                                    let _e492 = storage_0_4_[_e489];
                                                    let _e495 = (_e487 + 13u);
                                                    let _e498 = storage_0_4_[_e495];
                                                    let _e501 = (_e487 + 14u);
                                                    let _e504 = storage_0_4_[_e501];
                                                    let _e506 = (bitcast<f32>(_e492) - _e472);
                                                    let _e507 = (bitcast<f32>(_e498) - _e478);
                                                    let _e508 = (bitcast<f32>(_e504) - _e484);
                                                    let _e511 = ((_e343 * 36u) + _e59);
                                                    let _e516 = storage_0_4_[(_e511 + 12u)];
                                                    let _e522 = storage_0_4_[(_e511 + 13u)];
                                                    let _e528 = storage_0_4_[(_e511 + 14u)];
                                                    let _e532 = storage_0_4_[_e489];
                                                    let _e536 = storage_0_4_[_e495];
                                                    let _e540 = storage_0_4_[_e501];
                                                    let _e542 = (bitcast<f32>(_e516) - bitcast<f32>(_e532));
                                                    let _e543 = (bitcast<f32>(_e522) - bitcast<f32>(_e536));
                                                    let _e544 = (bitcast<f32>(_e528) - bitcast<f32>(_e540));
                                                    let _e546 = length(vec3<f32>(_e506, _e507, _e508));
                                                    let _e548 = length(vec3<f32>(_e542, _e543, _e544));
                                                    if ((_e546 <= 0.000001f) | (_e548 <= 0.000001f)) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                    } else {
                                                        let _e556 = (_e354 - _e472);
                                                        let _e557 = (_e366 - _e478);
                                                        let _e558 = (_e378 - _e484);
                                                        let _e560 = length(vec3<f32>(_e556, _e557, _e558));
                                                        if !((_e560 <= 0.000001f)) {
                                                            let _e565 = (1f / _e560);
                                                            let _e566 = (_e556 * _e565);
                                                            let _e567 = (_e557 * _e565);
                                                            let _e568 = (_e558 * _e565);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[0u] = bitcast<u32>(_e506);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[(0u + 1u)] = bitcast<u32>(_e507);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[(0u + 2u)] = bitcast<u32>(_e508);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[0u] = bitcast<u32>(_e542);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[(0u + 1u)] = bitcast<u32>(_e543);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[(0u + 2u)] = bitcast<u32>(_e544);
                                                            let _e597 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[0u];
                                                            let _e598 = bitcast<f32>(_e597);
                                                            let _e603 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[(0u + 1u)];
                                                            let _e604 = bitcast<f32>(_e603);
                                                            let _e609 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[(0u + 2u)];
                                                            let _e610 = bitcast<f32>(_e609);
                                                            let _e613 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[0u];
                                                            let _e614 = bitcast<f32>(_e613);
                                                            let _e619 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[(0u + 1u)];
                                                            let _e620 = bitcast<f32>(_e619);
                                                            let _e625 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[(0u + 2u)];
                                                            let _e626 = bitcast<f32>(_e625);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[0u] = bitcast<u32>(cross(vec3<f32>(_e598, _e604, _e610), vec3<f32>(_e614, _e620, _e626)).x);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e598, _e604, _e610), vec3<f32>(_e614, _e620, _e626)).y);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e598, _e604, _e610), vec3<f32>(_e614, _e620, _e626)).z);
                                                            let _e652 = (_e546 * _e548);
                                                            let _e655 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[0u];
                                                            let _e662 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[(0u + 1u)];
                                                            let _e669 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[(0u + 2u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[0u] = bitcast<u32>((bitcast<f32>(_e655) / _e652));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[(0u + 1u)] = bitcast<u32>((bitcast<f32>(_e662) / _e652));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[(0u + 2u)] = bitcast<u32>((bitcast<f32>(_e669) / _e652));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[0u] = bitcast<u32>(_e566);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[(0u + 1u)] = bitcast<u32>(_e567);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[(0u + 2u)] = bitcast<u32>(_e568);
                                                            let _e700 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[0u];
                                                            let _e701 = bitcast<f32>(_e700);
                                                            let _e706 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[(0u + 1u)];
                                                            let _e707 = bitcast<f32>(_e706);
                                                            let _e712 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[(0u + 2u)];
                                                            let _e713 = bitcast<f32>(_e712);
                                                            let _e716 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[0u];
                                                            let _e717 = bitcast<f32>(_e716);
                                                            let _e722 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[(0u + 1u)];
                                                            let _e723 = bitcast<f32>(_e722);
                                                            let _e728 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[(0u + 2u)];
                                                            let _e729 = bitcast<f32>(_e728);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u] = bitcast<u32>(cross(vec3<f32>(_e701, _e707, _e713), vec3<f32>(_e717, _e723, _e729)).x);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e701, _e707, _e713), vec3<f32>(_e717, _e723, _e729)).y);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e701, _e707, _e713), vec3<f32>(_e717, _e723, _e729)).z);
                                                            let _e755 = (_e506 / _e546);
                                                            let _e756 = (_e507 / _e546);
                                                            let _e757 = (_e508 / _e546);
                                                            let _e760 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u];
                                                            let _e761 = bitcast<f32>(_e760);
                                                            let _e763 = (0u + 1u);
                                                            let _e766 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e763];
                                                            let _e767 = bitcast<f32>(_e766);
                                                            let _e769 = (0u + 2u);
                                                            let _e772 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e769];
                                                            let _e773 = bitcast<f32>(_e772);
                                                            if !((dot(vec3<f32>(_e761, _e767, _e773), vec3<f32>(_e761, _e767, _e773)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e782 = dot(vec3<f32>(_e755, _e756, _e757), vec3<f32>(_e566, _e567, _e568));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u] = bitcast<u32>((_e755 - (_e566 * _e782)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e763] = bitcast<u32>((_e756 - (_e567 * _e782)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e769] = bitcast<u32>((_e757 - (_e568 * _e782)));
                                                            }
                                                            let _e798 = (_e542 / _e548);
                                                            let _e799 = (_e543 / _e548);
                                                            let _e800 = (_e544 / _e548);
                                                            let _e803 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u];
                                                            let _e804 = bitcast<f32>(_e803);
                                                            let _e807 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e763];
                                                            let _e808 = bitcast<f32>(_e807);
                                                            let _e811 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e769];
                                                            let _e812 = bitcast<f32>(_e811);
                                                            if !((dot(vec3<f32>(_e804, _e808, _e812), vec3<f32>(_e804, _e808, _e812)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e821 = dot(vec3<f32>(_e798, _e799, _e800), vec3<f32>(_e566, _e567, _e568));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u] = bitcast<u32>((_e798 - (_e566 * _e821)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e763] = bitcast<u32>((_e799 - (_e567 * _e821)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e769] = bitcast<u32>((_e800 - (_e568 * _e821)));
                                                            }
                                                            let _e839 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u];
                                                            let _e840 = bitcast<f32>(_e839);
                                                            let _e843 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e763];
                                                            let _e844 = bitcast<f32>(_e843);
                                                            let _e847 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e769];
                                                            let _e848 = bitcast<f32>(_e847);
                                                            if !((dot(vec3<f32>(_e840, _e844, _e848), vec3<f32>(_e840, _e844, _e848)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e863 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e568) & 2147483648u)));
                                                                let _e866 = (-1f / (_e568 + _e863));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u] = bitcast<u32>(((_e566 * _e567) * _e866));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e763] = bitcast<u32>((_e863 + ((_e567 * _e567) * _e866)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e769] = bitcast<u32>(-(_e567));
                                                            }
                                                            let _e884 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u];
                                                            let _e885 = bitcast<f32>(_e884);
                                                            let _e888 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e763];
                                                            let _e889 = bitcast<f32>(_e888);
                                                            let _e892 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e769];
                                                            let _e893 = bitcast<f32>(_e892);
                                                            let _e897 = (1f / length(vec3<f32>(_e885, _e889, _e893)));
                                                            let _e901 = (_e546 - _e548);
                                                            let _e907 = (select(_e901, -(_e901), (_e901 < 0f)) + 0.000001f);
                                                            let _e910 = ((_e546 + _e548) + -0.000001f);
                                                            let _e913 = clamp(_e560, _e907, select(_e907, _e910, (_e910 > _e907)));
                                                            let _e925 = clamp(((((_e546 * _e546) + (_e913 * _e913)) - (_e548 * _e548)) / ((_e546 * 2f) * _e913)), -1f, 1f);
                                                            let _e926 = _RNvNtCs_12ornis_gpu_ik6solver13triangle_area(_e546, _e548, _e913);
                                                            let _e930 = ((_e926 * 2f) / (_e546 * _e913));
                                                            let _e937 = ((_e566 * _e925) + ((_e885 * _e897) * _e930));
                                                            let _e938 = ((_e567 * _e925) + ((_e889 * _e897) * _e930));
                                                            let _e939 = ((_e568 * _e925) + ((_e893 * _e897) * _e930));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[0u] = bitcast<u32>(_e937);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[(0u + 1u)] = bitcast<u32>(_e938);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[(0u + 2u)] = bitcast<u32>(_e939);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_101_[0u] = bitcast<u32>(((_e566 * _e913) - (_e546 * _e937)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_101_[(0u + 1u)] = bitcast<u32>(((_e567 * _e913) - (_e546 * _e938)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_101_[(0u + 2u)] = bitcast<u32>(((_e568 * _e913) - (_e546 * _e939)));
                                                            let _e977 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_101_[0u];
                                                            let _e978 = bitcast<f32>(_e977);
                                                            let _e983 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_101_[(0u + 1u)];
                                                            let _e984 = bitcast<f32>(_e983);
                                                            let _e989 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_101_[(0u + 2u)];
                                                            let _e990 = bitcast<f32>(_e989);
                                                            let _e992 = length(vec3<f32>(_e978, _e984, _e990));
                                                            if (_e992 > 0f) {
                                                                if !((abs(_e992) <= 3.4028235e38f)) {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u] = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)] = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)] = 0u;
                                                                } else {
                                                                    let _e1011 = (1f / _e992);
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u] = bitcast<u32>((_e978 * _e1011));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)] = bitcast<u32>((_e984 * _e1011));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)] = bitcast<u32>((_e990 * _e1011));
                                                                }
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u] = 0u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)] = 0u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)] = 0u;
                                                            }
                                                            let _e1041 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u];
                                                            let _e1049 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)];
                                                            let _e1059 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)];
                                                            if select(false, (bitcast<f32>(_e1059) == 0f), select(false, (bitcast<f32>(_e1049) == 0f), (bitcast<f32>(_e1041) == 0f))) {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 0u;
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_107_[0u] = bitcast<u32>(_e755);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_107_[(0u + 1u)] = bitcast<u32>(_e756);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_107_[(0u + 2u)] = bitcast<u32>(_e757);
                                                                let _e1082 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_107_[0u];
                                                                let _e1083 = bitcast<f32>(_e1082);
                                                                let _e1088 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_107_[(0u + 1u)];
                                                                let _e1089 = bitcast<f32>(_e1088);
                                                                let _e1094 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_107_[(0u + 2u)];
                                                                let _e1095 = bitcast<f32>(_e1094);
                                                                let _e1098 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[0u];
                                                                let _e1099 = bitcast<f32>(_e1098);
                                                                let _e1104 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[(0u + 1u)];
                                                                let _e1105 = bitcast<f32>(_e1104);
                                                                let _e1110 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[(0u + 2u)];
                                                                let _e1111 = bitcast<f32>(_e1110);
                                                                let _e1114 = dot(vec3<f32>(_e1083, _e1089, _e1095), vec3<f32>(_e1099, _e1105, _e1111));
                                                                if (_e1114 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e1114 < -0.99999976f) {
                                                                        let _e1149 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1095) & 2147483648u)));
                                                                        let _e1152 = (-1f / (_e1095 + _e1149));
                                                                        let _e1160 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e1160 * -(_e1089));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e1149 + ((_e1089 * _e1089) * _e1152)) * _e1160);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e1083 * _e1089) * _e1152) * _e1160);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e1114 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1083, _e1089, _e1095), vec3<f32>(_e1099, _e1105, _e1111)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1083, _e1089, _e1095), vec3<f32>(_e1099, _e1105, _e1111)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1083, _e1089, _e1095), vec3<f32>(_e1099, _e1105, _e1111)).x;
                                                                    }
                                                                }
                                                                let _e1175 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1177 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1179 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1181 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1191 = (1f / sqrt(((_e1175 * _e1175) + ((_e1177 * _e1177) + ((_e1179 * _e1179) + (_e1181 * _e1181))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[0u] = bitcast<u32>((_e1181 * _e1191));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 1u)] = bitcast<u32>((_e1179 * _e1191));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 2u)] = bitcast<u32>((_e1177 * _e1191));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 3u)] = bitcast<u32>((_e1175 * _e1191));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_110_[0u] = bitcast<u32>(_e798);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_110_[(0u + 1u)] = bitcast<u32>(_e799);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_110_[(0u + 2u)] = bitcast<u32>(_e800);
                                                                let _e1231 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 3u)];
                                                                let _e1232 = bitcast<f32>(_e1231);
                                                                let _e1235 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[0u];
                                                                let _e1236 = bitcast<f32>(_e1235);
                                                                let _e1241 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 1u)];
                                                                let _e1242 = bitcast<f32>(_e1241);
                                                                let _e1247 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 2u)];
                                                                let _e1248 = bitcast<f32>(_e1247);
                                                                let _e1253 = ((_e1232 * _e1232) - dot(vec3<f32>(_e1236, _e1242, _e1248), vec3<f32>(_e1236, _e1242, _e1248)));
                                                                let _e1256 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_110_[0u];
                                                                let _e1257 = bitcast<f32>(_e1256);
                                                                let _e1262 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_110_[(0u + 1u)];
                                                                let _e1263 = bitcast<f32>(_e1262);
                                                                let _e1268 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_110_[(0u + 2u)];
                                                                let _e1269 = bitcast<f32>(_e1268);
                                                                let _e1277 = (dot(vec3<f32>(_e1257, _e1263, _e1269), vec3<f32>(_e1236, _e1242, _e1248)) * 2f);
                                                                let _e1297 = (_e1232 * 2f);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[0u] = bitcast<u32>(((_e1297 * cross(vec3<f32>(_e1236, _e1242, _e1248), vec3<f32>(_e1257, _e1263, _e1269)).x) + ((_e1253 * _e1257) + (_e1236 * _e1277))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[(0u + 1u)] = bitcast<u32>((((_e1253 * _e1263) + (_e1242 * _e1277)) + (_e1297 * cross(vec3<f32>(_e1236, _e1242, _e1248), vec3<f32>(_e1257, _e1263, _e1269)).y)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[(0u + 2u)] = bitcast<u32>((((_e1253 * _e1269) + (_e1248 * _e1277)) + (_e1297 * cross(vec3<f32>(_e1236, _e1242, _e1248), vec3<f32>(_e1257, _e1263, _e1269)).z)));
                                                                let _e1319 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[0u];
                                                                let _e1320 = bitcast<f32>(_e1319);
                                                                let _e1325 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[(0u + 1u)];
                                                                let _e1326 = bitcast<f32>(_e1325);
                                                                let _e1331 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[(0u + 2u)];
                                                                let _e1332 = bitcast<f32>(_e1331);
                                                                let _e1335 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u];
                                                                let _e1336 = bitcast<f32>(_e1335);
                                                                let _e1341 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)];
                                                                let _e1342 = bitcast<f32>(_e1341);
                                                                let _e1347 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)];
                                                                let _e1348 = bitcast<f32>(_e1347);
                                                                let _e1351 = dot(vec3<f32>(_e1320, _e1326, _e1332), vec3<f32>(_e1336, _e1342, _e1348));
                                                                if (_e1351 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e1351 < -0.99999976f) {
                                                                        let _e1386 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1332) & 2147483648u)));
                                                                        let _e1389 = (-1f / (_e1332 + _e1386));
                                                                        let _e1397 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e1397 * -(_e1326));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e1386 + ((_e1326 * _e1326) * _e1389)) * _e1397);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e1320 * _e1326) * _e1389) * _e1397);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e1351 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1320, _e1326, _e1332), vec3<f32>(_e1336, _e1342, _e1348)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1320, _e1326, _e1332), vec3<f32>(_e1336, _e1342, _e1348)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1320, _e1326, _e1332), vec3<f32>(_e1336, _e1342, _e1348)).x;
                                                                    }
                                                                }
                                                                let _e1412 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1414 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1416 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1418 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1428 = (1f / sqrt(((_e1412 * _e1412) + ((_e1414 * _e1414) + ((_e1416 * _e1416) + (_e1418 * _e1418))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[0u] = bitcast<u32>((_e1418 * _e1428));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 1u)] = bitcast<u32>((_e1416 * _e1428));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 2u)] = bitcast<u32>((_e1414 * _e1428));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 3u)] = bitcast<u32>((_e1412 * _e1428));
                                                                let _e1455 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[0u];
                                                                storage_0_4_[(_e233 + 8u)] = _e1455;
                                                                let _e1464 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 1u)];
                                                                storage_0_4_[(_e233 + 9u)] = _e1464;
                                                                let _e1473 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 2u)];
                                                                storage_0_4_[(_e233 + 10u)] = _e1473;
                                                                let _e1482 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 3u)];
                                                                storage_0_4_[(_e233 + 11u)] = _e1482;
                                                                let _e1489 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[0u];
                                                                storage_0_4_[(_e233 + 12u)] = _e1489;
                                                                let _e1498 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 1u)];
                                                                storage_0_4_[(_e233 + 13u)] = _e1498;
                                                                let _e1507 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 2u)];
                                                                storage_0_4_[(_e233 + 14u)] = _e1507;
                                                                let _e1516 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 3u)];
                                                                storage_0_4_[(_e233 + 15u)] = _e1516;
                                                                let _e1524 = storage_0_2_[((_e333 * 20u) + _e54)];
                                                                if (_e1524 < _e333) {
                                                                    let _e1528 = ((_e1524 * 36u) + _e59);
                                                                    let _e1533 = storage_0_4_[(_e1528 + 16u)];
                                                                    let _e1538 = storage_0_4_[(_e1528 + 17u)];
                                                                    let _e1543 = storage_0_4_[(_e1528 + 18u)];
                                                                    let _e1548 = storage_0_4_[(_e1528 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_4 = _e1548;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_5 = _e1543;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_6 = _e1538;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_7 = _e1533;
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_4 = 1065353216u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_5 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_6 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_7 = 0u;
                                                                }
                                                                let _e1562 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_4;
                                                                let _e1564 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_5;
                                                                let _e1566 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_6;
                                                                let _e1568 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_7;
                                                                storage_0_4_[_e233] = _e1568;
                                                                storage_0_4_[(_e233 + 1u)] = _e1566;
                                                                storage_0_4_[(_e233 + 2u)] = _e1564;
                                                                storage_0_4_[(_e233 + 3u)] = _e1562;
                                                                let _e1590 = storage_0_2_[((_e338 * 20u) + _e54)];
                                                                if (_e1590 < _e338) {
                                                                    let _e1594 = ((_e1590 * 36u) + _e59);
                                                                    let _e1599 = storage_0_4_[(_e1594 + 16u)];
                                                                    let _e1604 = storage_0_4_[(_e1594 + 17u)];
                                                                    let _e1609 = storage_0_4_[(_e1594 + 18u)];
                                                                    let _e1614 = storage_0_4_[(_e1594 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_ = _e1614;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_1 = _e1609;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_2 = _e1604;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_3 = _e1599;
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_ = 1065353216u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_1 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_2 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_3 = 0u;
                                                                }
                                                                let _e1628 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_;
                                                                let _e1630 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_1;
                                                                let _e1632 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_2;
                                                                let _e1634 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_3;
                                                                storage_0_4_[(_e233 + 4u)] = _e1634;
                                                                storage_0_4_[(_e233 + 5u)] = _e1632;
                                                                storage_0_4_[(_e233 + 6u)] = _e1630;
                                                                storage_0_4_[(_e233 + 7u)] = _e1628;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                            }
                                                            let _e1652 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e1652;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                        }
                                                    }
                                                }
                                            } else {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                            }
                                        }
                                    }
                                }
                            }
                            let _e1659 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_ret[0u] = _e1659;
                            let _e1664 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_ret[0u];
                            if (_e1664 == 0u) {
                                total_u002e_sroa_u002e_6_u002e_2_ = _e257;
                                total_u002e_sroa_u002e_4_u002e_2_ = _e255;
                                total_u002e_sroa_u002e_0_u002e_2_ = _e253;
                                weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e249;
                            } else {
                                let _e1673 = ((_e284 * 36u) + _e59);
                                let _e1675 = (_e1673 + 12u);
                                let _e1678 = storage_0_4_[_e1675];
                                let _e1681 = (_e1673 + 13u);
                                let _e1684 = storage_0_4_[_e1681];
                                let _e1687 = (_e1673 + 14u);
                                let _e1690 = storage_0_4_[_e1687];
                                let _e1694 = ((_e279 * 36u) + _e59);
                                let _e1696 = (_e1694 + 12u);
                                let _e1699 = storage_0_4_[_e1696];
                                let _e1702 = (_e1694 + 13u);
                                let _e1705 = storage_0_4_[_e1702];
                                let _e1708 = (_e1694 + 14u);
                                let _e1711 = storage_0_4_[_e1708];
                                let _e1720 = ((_e289 * 36u) + _e59);
                                let _e1725 = storage_0_4_[(_e1720 + 12u)];
                                let _e1731 = storage_0_4_[(_e1720 + 13u)];
                                let _e1737 = storage_0_4_[(_e1720 + 14u)];
                                let _e1741 = storage_0_4_[_e1675];
                                let _e1745 = storage_0_4_[_e1681];
                                let _e1749 = storage_0_4_[_e1687];
                                let _e1756 = (length(vec3<f32>((bitcast<f32>(_e1678) - bitcast<f32>(_e1699)), (bitcast<f32>(_e1684) - bitcast<f32>(_e1705)), (bitcast<f32>(_e1690) - bitcast<f32>(_e1711)))) + length(vec3<f32>((bitcast<f32>(_e1725) - bitcast<f32>(_e1741)), (bitcast<f32>(_e1731) - bitcast<f32>(_e1745)), (bitcast<f32>(_e1737) - bitcast<f32>(_e1749)))));
                                let _e1759 = storage_0_3_[_e297];
                                let _e1763 = storage_0_3_[_e302];
                                let _e1767 = storage_0_3_[_e307];
                                let _e1771 = storage_0_4_[_e1696];
                                let _e1775 = storage_0_4_[_e1702];
                                let _e1779 = storage_0_4_[_e1708];
                                let _e1781 = (bitcast<f32>(_e1759) - bitcast<f32>(_e1771));
                                let _e1782 = (bitcast<f32>(_e1763) - bitcast<f32>(_e1775));
                                let _e1783 = (bitcast<f32>(_e1767) - bitcast<f32>(_e1779));
                                let _e1785 = length(vec3<f32>(_e1781, _e1782, _e1783));
                                if ((_e1756 <= 0f) | (_e1785 <= 0f)) {
                                    total_u002e_sroa_u002e_6_u002e_2_ = _e257;
                                    total_u002e_sroa_u002e_4_u002e_2_ = _e255;
                                    total_u002e_sroa_u002e_0_u002e_2_ = _e253;
                                    weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e249;
                                } else {
                                    let _e1798 = (_e1785 - _e1756);
                                    let _e1803 = (select(0f, _e1798, (_e1798 > 0f)) * _e271);
                                    total_u002e_sroa_u002e_6_u002e_2_ = (_e257 + ((_e1783 / _e1785) * _e1803));
                                    total_u002e_sroa_u002e_4_u002e_2_ = (_e255 + ((_e1782 / _e1785) * _e1803));
                                    total_u002e_sroa_u002e_0_u002e_2_ = (_e253 + ((_e1781 / _e1785) * _e1803));
                                    weight_sum_u002e_sroa_u002e_0_u002e_2_ = (_e249 + _e271);
                                }
                            }
                        } else {
                            total_u002e_sroa_u002e_6_u002e_2_ = _e257;
                            total_u002e_sroa_u002e_4_u002e_2_ = _e255;
                            total_u002e_sroa_u002e_0_u002e_2_ = _e253;
                            weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e249;
                        }
                    } else {
                        total_u002e_sroa_u002e_6_u002e_2_ = _e257;
                        total_u002e_sroa_u002e_4_u002e_2_ = _e255;
                        total_u002e_sroa_u002e_0_u002e_2_ = _e253;
                        weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e249;
                    }
                    let _e1824 = total_u002e_sroa_u002e_6_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_6_u002e_2_ = _e1824;
                    let _e1827 = total_u002e_sroa_u002e_4_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_4_u002e_2_ = _e1827;
                    let _e1830 = total_u002e_sroa_u002e_0_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_0_u002e_2_ = _e1830;
                    let _e1833 = weight_sum_u002e_sroa_u002e_0_u002e_2_;
                    out_u002e_weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e1833;
                    let _e1836 = (_e251 + 1u);
                    if (_e1836 == _e69) {
                        total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e1824;
                        total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa = _e1827;
                        total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1830;
                        weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1833;
                        break;
                    } else {
                        weight_sum_u002e_sroa_u002e_0_u002e_090_ = _e1833;
                        index_u002e_sroa_u002e_0_u002e_089_ = _e1836;
                        total_u002e_sroa_u002e_0_u002e_088_ = _e1830;
                        total_u002e_sroa_u002e_4_u002e_087_ = _e1827;
                        total_u002e_sroa_u002e_6_u002e_086_ = _e1824;
                        continue;
                    }
                }
            }
            let _e1856 = total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
            let _e1858 = total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa;
            let _e1860 = total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e1862 = weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            if !((_e1862 <= 0f)) {
                let _e1869 = ((_e1860 / _e1862) * _e212);
                let _e1870 = ((_e1858 / _e1862) * _e212);
                let _e1871 = ((_e1856 / _e1862) * _e212);
                shift[0u] = bitcast<u32>(_e1869);
                shift[(0u + 1u)] = bitcast<u32>(_e1870);
                shift[(0u + 2u)] = bitcast<u32>(_e1871);
                if ((!((abs(_e1869) <= 3.4028235e38f)) | !((abs(_e1870) <= 3.4028235e38f))) | !((abs(_e1871) <= 3.4028235e38f))) {
                } else {
                    let _e1904 = storage_0_2_[((_e206 * 20u) + _e54)];
                    if (_e1904 < _e206) {
                        let _e1908 = ((_e1904 * 36u) + _e59);
                        let _e1913 = storage_0_4_[(_e1908 + 16u)];
                        let _e1919 = storage_0_4_[(_e1908 + 17u)];
                        let _e1925 = storage_0_4_[(_e1908 + 18u)];
                        let _e1931 = storage_0_4_[(_e1908 + 19u)];
                        w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1931);
                        z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1925);
                        y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1919);
                        x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1913);
                    } else {
                        w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    }
                    let _e1946 = w_u002e_sroa_u002e_0_u002e_0_;
                    let _e1948 = z_u002e_sroa_u002e_0_u002e_0_;
                    let _e1950 = y_u002e_sroa_u002e_0_u002e_0_;
                    let _e1952 = x_u002e_sroa_u002e_0_u002e_0_;
                    let _e1959 = ((_e1946 * _e1946) + ((_e1948 * _e1948) + ((_e1950 * _e1950) + (_e1952 * _e1952))));
                    _43_[0u] = bitcast<u32>((-(_e1952) / _e1959));
                    _43_[(0u + 1u)] = bitcast<u32>((-(_e1950) / _e1959));
                    _43_[(0u + 2u)] = bitcast<u32>((-(_e1948) / _e1959));
                    _43_[(0u + 3u)] = bitcast<u32>((_e1946 / _e1959));
                    let _e1989 = _43_[(0u + 3u)];
                    let _e1990 = bitcast<f32>(_e1989);
                    let _e1993 = _43_[0u];
                    let _e1994 = bitcast<f32>(_e1993);
                    let _e1999 = _43_[(0u + 1u)];
                    let _e2000 = bitcast<f32>(_e1999);
                    let _e2005 = _43_[(0u + 2u)];
                    let _e2006 = bitcast<f32>(_e2005);
                    let _e2011 = ((_e1990 * _e1990) - dot(vec3<f32>(_e1994, _e2000, _e2006), vec3<f32>(_e1994, _e2000, _e2006)));
                    let _e2014 = shift[0u];
                    let _e2015 = bitcast<f32>(_e2014);
                    let _e2020 = shift[(0u + 1u)];
                    let _e2021 = bitcast<f32>(_e2020);
                    let _e2026 = shift[(0u + 2u)];
                    let _e2027 = bitcast<f32>(_e2026);
                    let _e2035 = (dot(vec3<f32>(_e2015, _e2021, _e2027), vec3<f32>(_e1994, _e2000, _e2006)) * 2f);
                    let _e2055 = (_e1990 * 2f);
                    _42_[0u] = bitcast<u32>(((_e2055 * cross(vec3<f32>(_e1994, _e2000, _e2006), vec3<f32>(_e2015, _e2021, _e2027)).x) + ((_e2011 * _e2015) + (_e1994 * _e2035))));
                    _42_[(0u + 1u)] = bitcast<u32>((((_e2011 * _e2021) + (_e2000 * _e2035)) + (_e2055 * cross(vec3<f32>(_e1994, _e2000, _e2006), vec3<f32>(_e2015, _e2021, _e2027)).y)));
                    _42_[(0u + 2u)] = bitcast<u32>((((_e2011 * _e2027) + (_e2006 * _e2035)) + (_e2055 * cross(vec3<f32>(_e1994, _e2000, _e2006), vec3<f32>(_e2015, _e2021, _e2027)).z)));
                    let _e2077 = ((_e206 * 36u) + _e59);
                    let _e2080 = storage_0_4_[_e2077];
                    let _e2083 = (_e2077 + 1u);
                    let _e2086 = storage_0_4_[_e2083];
                    let _e2089 = (_e2077 + 2u);
                    let _e2092 = storage_0_4_[_e2089];
                    let _e2096 = _42_[0u];
                    let _e2103 = _42_[(0u + 1u)];
                    let _e2110 = _42_[(0u + 2u)];
                    storage_0_4_[_e2077] = bitcast<u32>((bitcast<f32>(_e2096) + bitcast<f32>(_e2080)));
                    storage_0_4_[_e2083] = bitcast<u32>((bitcast<f32>(_e2103) + bitcast<f32>(_e2086)));
                    storage_0_4_[_e2089] = bitcast<u32>((bitcast<f32>(_e2110) + bitcast<f32>(_e2092)));
                }
            }
        }
    }
    if (_e69 == 0u) {
    } else {
        let _e2188 = ((_e74 * 36u) + _e59);
        let _e2204 = (_e2188 + 8u);
        let _e2206 = (_e2188 + 9u);
        let _e2208 = (_e2188 + 10u);
        let _e2210 = (_e2188 + 11u);
        index_u002e_sroa_u002e_0_u002e_047_ = 0u;
        loop {
            let _e2266 = index_u002e_sroa_u002e_0_u002e_047_;
            let _e2269 = ((_e2266 << 4u) + _e64);
            let _e2272 = storage_0_3_[_e2269];
            switch _e2272 {
                case 0u: {
                    let _e2277 = storage_0_3_[(_e2269 + 1u)];
                    let _e2282 = storage_0_3_[(_e2269 + 2u)];
                    let _e2287 = storage_0_3_[(_e2269 + 3u)];
                    _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                    let _e2292 = storage_0_3_[(_e2269 + 12u)];
                    let _e2293 = bitcast<f32>(_e2292);
                    let _e2298 = storage_0_3_[(_e2269 + 4u)];
                    let _e2303 = storage_0_3_[(_e2269 + 5u)];
                    let _e2308 = storage_0_3_[(_e2269 + 6u)];
                    _21_[0u] = _e2298;
                    _21_[(0u + 1u)] = _e2303;
                    _21_[(0u + 2u)] = _e2308;
                    unnamed_1[0u] = _e2277;
                    unnamed_1[(0u + 1u)] = _e2282;
                    unnamed_1[(0u + 2u)] = _e2287;
                    let _e2337 = unnamed_1[0u];
                    let _e2342 = unnamed_1[(0u + 1u)];
                    let _e2347 = unnamed_1[(0u + 2u)];
                    if (((_e2337 >= _e74) | (_e2342 >= _e74)) | (_e2347 >= _e74)) {
                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                    } else {
                        let _e2357 = _21_[0u];
                        let _e2358 = bitcast<f32>(_e2357);
                        if !((abs(_e2358) <= 3.4028235e38f)) {
                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        } else {
                            let _e2369 = _21_[(0u + 1u)];
                            let _e2370 = bitcast<f32>(_e2369);
                            if !((abs(_e2370) <= 3.4028235e38f)) {
                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                            } else {
                                let _e2381 = _21_[(0u + 2u)];
                                let _e2382 = bitcast<f32>(_e2381);
                                if ((_e2293 <= 0f) | !((abs(_e2382) <= 3.4028235e38f))) {
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                } else {
                                    let _e2397 = storage_0_2_[((_e2347 * 20u) + _e54)];
                                    if (_e2397 < _e74) {
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_ = 0u;
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_ = 0u;
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_cursor_u002e_sroa_u002e_0_ = _e2397;
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_step_u002e_sroa_u002e_0_ = 0u;
                                        loop {
                                            let _e2407 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_;
                                            let _e2409 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_;
                                            let _e2411 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_cursor_u002e_sroa_u002e_0_;
                                            let _e2413 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_step_u002e_sroa_u002e_0_;
                                            let _e2415 = (_e2411 == _e2337);
                                            if (_e2411 == _e2342) {
                                                if _e2415 {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2409;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                }
                                            } else {
                                                if _e2415 {
                                                    if (_e2407 == 1u) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2409;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 0u;
                                                    }
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2409;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = _e2407;
                                                }
                                            }
                                            let _e2435 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                            out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2435;
                                            let _e2438 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_;
                                            let _e2444 = storage_0_2_[((_e2411 * 20u) + _e54)];
                                            let _e2446 = (_e2413 + 1u);
                                            if ((_e2446 < _e74) & (_e2444 < _e74)) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_ = _e2438;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_ = _e2435;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_cursor_u002e_sroa_u002e_0_ = _e2444;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_step_u002e_sroa_u002e_0_ = _e2446;
                                                continue;
                                            } else {
                                                break;
                                            }
                                        }
                                        let _e2465 = out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                        if (_e2465 == 0u) {
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                        } else {
                                            let _e2472 = ((_e2337 * 36u) + _e59);
                                            let _e2477 = storage_0_4_[(_e2472 + 12u)];
                                            let _e2478 = bitcast<f32>(_e2477);
                                            let _e2483 = storage_0_4_[(_e2472 + 13u)];
                                            let _e2484 = bitcast<f32>(_e2483);
                                            let _e2489 = storage_0_4_[(_e2472 + 14u)];
                                            let _e2490 = bitcast<f32>(_e2489);
                                            let _e2493 = ((_e2342 * 36u) + _e59);
                                            let _e2495 = (_e2493 + 12u);
                                            let _e2498 = storage_0_4_[_e2495];
                                            let _e2501 = (_e2493 + 13u);
                                            let _e2504 = storage_0_4_[_e2501];
                                            let _e2507 = (_e2493 + 14u);
                                            let _e2510 = storage_0_4_[_e2507];
                                            let _e2512 = (bitcast<f32>(_e2498) - _e2478);
                                            let _e2513 = (bitcast<f32>(_e2504) - _e2484);
                                            let _e2514 = (bitcast<f32>(_e2510) - _e2490);
                                            let _e2517 = ((_e2347 * 36u) + _e59);
                                            let _e2522 = storage_0_4_[(_e2517 + 12u)];
                                            let _e2528 = storage_0_4_[(_e2517 + 13u)];
                                            let _e2534 = storage_0_4_[(_e2517 + 14u)];
                                            let _e2538 = storage_0_4_[_e2495];
                                            let _e2542 = storage_0_4_[_e2501];
                                            let _e2546 = storage_0_4_[_e2507];
                                            let _e2548 = (bitcast<f32>(_e2522) - bitcast<f32>(_e2538));
                                            let _e2549 = (bitcast<f32>(_e2528) - bitcast<f32>(_e2542));
                                            let _e2550 = (bitcast<f32>(_e2534) - bitcast<f32>(_e2546));
                                            let _e2552 = length(vec3<f32>(_e2512, _e2513, _e2514));
                                            let _e2554 = length(vec3<f32>(_e2548, _e2549, _e2550));
                                            if ((_e2552 <= 0.000001f) | (_e2554 <= 0.000001f)) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                            } else {
                                                let _e2562 = (_e2358 - _e2478);
                                                let _e2563 = (_e2370 - _e2484);
                                                let _e2564 = (_e2382 - _e2490);
                                                let _e2566 = length(vec3<f32>(_e2562, _e2563, _e2564));
                                                if !((_e2566 <= 0.000001f)) {
                                                    let _e2571 = (1f / _e2566);
                                                    let _e2572 = (_e2562 * _e2571);
                                                    let _e2573 = (_e2563 * _e2571);
                                                    let _e2574 = (_e2564 * _e2571);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[0u] = bitcast<u32>(_e2512);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[(0u + 1u)] = bitcast<u32>(_e2513);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[(0u + 2u)] = bitcast<u32>(_e2514);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[0u] = bitcast<u32>(_e2548);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[(0u + 1u)] = bitcast<u32>(_e2549);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[(0u + 2u)] = bitcast<u32>(_e2550);
                                                    let _e2603 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[0u];
                                                    let _e2604 = bitcast<f32>(_e2603);
                                                    let _e2609 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[(0u + 1u)];
                                                    let _e2610 = bitcast<f32>(_e2609);
                                                    let _e2615 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[(0u + 2u)];
                                                    let _e2616 = bitcast<f32>(_e2615);
                                                    let _e2619 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[0u];
                                                    let _e2620 = bitcast<f32>(_e2619);
                                                    let _e2625 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[(0u + 1u)];
                                                    let _e2626 = bitcast<f32>(_e2625);
                                                    let _e2631 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[(0u + 2u)];
                                                    let _e2632 = bitcast<f32>(_e2631);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[0u] = bitcast<u32>(cross(vec3<f32>(_e2604, _e2610, _e2616), vec3<f32>(_e2620, _e2626, _e2632)).x);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e2604, _e2610, _e2616), vec3<f32>(_e2620, _e2626, _e2632)).y);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e2604, _e2610, _e2616), vec3<f32>(_e2620, _e2626, _e2632)).z);
                                                    let _e2658 = (_e2552 * _e2554);
                                                    let _e2661 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[0u];
                                                    let _e2668 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[(0u + 1u)];
                                                    let _e2675 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[(0u + 2u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[0u] = bitcast<u32>((bitcast<f32>(_e2661) / _e2658));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[(0u + 1u)] = bitcast<u32>((bitcast<f32>(_e2668) / _e2658));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[(0u + 2u)] = bitcast<u32>((bitcast<f32>(_e2675) / _e2658));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[0u] = bitcast<u32>(_e2572);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[(0u + 1u)] = bitcast<u32>(_e2573);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[(0u + 2u)] = bitcast<u32>(_e2574);
                                                    let _e2706 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[0u];
                                                    let _e2707 = bitcast<f32>(_e2706);
                                                    let _e2712 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[(0u + 1u)];
                                                    let _e2713 = bitcast<f32>(_e2712);
                                                    let _e2718 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[(0u + 2u)];
                                                    let _e2719 = bitcast<f32>(_e2718);
                                                    let _e2722 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[0u];
                                                    let _e2723 = bitcast<f32>(_e2722);
                                                    let _e2728 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[(0u + 1u)];
                                                    let _e2729 = bitcast<f32>(_e2728);
                                                    let _e2734 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[(0u + 2u)];
                                                    let _e2735 = bitcast<f32>(_e2734);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u] = bitcast<u32>(cross(vec3<f32>(_e2707, _e2713, _e2719), vec3<f32>(_e2723, _e2729, _e2735)).x);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e2707, _e2713, _e2719), vec3<f32>(_e2723, _e2729, _e2735)).y);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e2707, _e2713, _e2719), vec3<f32>(_e2723, _e2729, _e2735)).z);
                                                    let _e2761 = (_e2512 / _e2552);
                                                    let _e2762 = (_e2513 / _e2552);
                                                    let _e2763 = (_e2514 / _e2552);
                                                    let _e2766 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u];
                                                    let _e2767 = bitcast<f32>(_e2766);
                                                    let _e2769 = (0u + 1u);
                                                    let _e2772 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2769];
                                                    let _e2773 = bitcast<f32>(_e2772);
                                                    let _e2775 = (0u + 2u);
                                                    let _e2778 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2775];
                                                    let _e2779 = bitcast<f32>(_e2778);
                                                    if !((dot(vec3<f32>(_e2767, _e2773, _e2779), vec3<f32>(_e2767, _e2773, _e2779)) <= 0.000000000001f)) {
                                                    } else {
                                                        let _e2788 = dot(vec3<f32>(_e2761, _e2762, _e2763), vec3<f32>(_e2572, _e2573, _e2574));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u] = bitcast<u32>((_e2761 - (_e2572 * _e2788)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2769] = bitcast<u32>((_e2762 - (_e2573 * _e2788)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2775] = bitcast<u32>((_e2763 - (_e2574 * _e2788)));
                                                    }
                                                    let _e2804 = (_e2548 / _e2554);
                                                    let _e2805 = (_e2549 / _e2554);
                                                    let _e2806 = (_e2550 / _e2554);
                                                    let _e2809 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u];
                                                    let _e2810 = bitcast<f32>(_e2809);
                                                    let _e2813 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2769];
                                                    let _e2814 = bitcast<f32>(_e2813);
                                                    let _e2817 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2775];
                                                    let _e2818 = bitcast<f32>(_e2817);
                                                    if !((dot(vec3<f32>(_e2810, _e2814, _e2818), vec3<f32>(_e2810, _e2814, _e2818)) <= 0.000000000001f)) {
                                                    } else {
                                                        let _e2827 = dot(vec3<f32>(_e2804, _e2805, _e2806), vec3<f32>(_e2572, _e2573, _e2574));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u] = bitcast<u32>((_e2804 - (_e2572 * _e2827)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2769] = bitcast<u32>((_e2805 - (_e2573 * _e2827)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2775] = bitcast<u32>((_e2806 - (_e2574 * _e2827)));
                                                    }
                                                    let _e2845 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u];
                                                    let _e2846 = bitcast<f32>(_e2845);
                                                    let _e2849 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2769];
                                                    let _e2850 = bitcast<f32>(_e2849);
                                                    let _e2853 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2775];
                                                    let _e2854 = bitcast<f32>(_e2853);
                                                    if !((dot(vec3<f32>(_e2846, _e2850, _e2854), vec3<f32>(_e2846, _e2850, _e2854)) <= 0.000000000001f)) {
                                                    } else {
                                                        let _e2869 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e2574) & 2147483648u)));
                                                        let _e2872 = (-1f / (_e2574 + _e2869));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u] = bitcast<u32>(((_e2572 * _e2573) * _e2872));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2769] = bitcast<u32>((_e2869 + ((_e2573 * _e2573) * _e2872)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2775] = bitcast<u32>(-(_e2573));
                                                    }
                                                    let _e2890 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u];
                                                    let _e2891 = bitcast<f32>(_e2890);
                                                    let _e2894 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2769];
                                                    let _e2895 = bitcast<f32>(_e2894);
                                                    let _e2898 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2775];
                                                    let _e2899 = bitcast<f32>(_e2898);
                                                    let _e2903 = (1f / length(vec3<f32>(_e2891, _e2895, _e2899)));
                                                    let _e2907 = (_e2552 - _e2554);
                                                    let _e2913 = (select(_e2907, -(_e2907), (_e2907 < 0f)) + 0.000001f);
                                                    let _e2916 = ((_e2552 + _e2554) + -0.000001f);
                                                    let _e2919 = clamp(_e2566, _e2913, select(_e2913, _e2916, (_e2916 > _e2913)));
                                                    let _e2931 = clamp(((((_e2552 * _e2552) + (_e2919 * _e2919)) - (_e2554 * _e2554)) / ((_e2552 * 2f) * _e2919)), -1f, 1f);
                                                    let _e2932 = _RNvNtCs_12ornis_gpu_ik6solver13triangle_area(_e2552, _e2554, _e2919);
                                                    let _e2936 = ((_e2932 * 2f) / (_e2552 * _e2919));
                                                    let _e2943 = ((_e2572 * _e2931) + ((_e2891 * _e2903) * _e2936));
                                                    let _e2944 = ((_e2573 * _e2931) + ((_e2895 * _e2903) * _e2936));
                                                    let _e2945 = ((_e2574 * _e2931) + ((_e2899 * _e2903) * _e2936));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[0u] = bitcast<u32>(_e2943);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[(0u + 1u)] = bitcast<u32>(_e2944);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[(0u + 2u)] = bitcast<u32>(_e2945);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_101_[0u] = bitcast<u32>(((_e2572 * _e2919) - (_e2552 * _e2943)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_101_[(0u + 1u)] = bitcast<u32>(((_e2573 * _e2919) - (_e2552 * _e2944)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_101_[(0u + 2u)] = bitcast<u32>(((_e2574 * _e2919) - (_e2552 * _e2945)));
                                                    let _e2983 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_101_[0u];
                                                    let _e2984 = bitcast<f32>(_e2983);
                                                    let _e2989 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_101_[(0u + 1u)];
                                                    let _e2990 = bitcast<f32>(_e2989);
                                                    let _e2995 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_101_[(0u + 2u)];
                                                    let _e2996 = bitcast<f32>(_e2995);
                                                    let _e2998 = length(vec3<f32>(_e2984, _e2990, _e2996));
                                                    if (_e2998 > 0f) {
                                                        if !((abs(_e2998) <= 3.4028235e38f)) {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u] = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)] = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)] = 0u;
                                                        } else {
                                                            let _e3017 = (1f / _e2998);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u] = bitcast<u32>((_e2984 * _e3017));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)] = bitcast<u32>((_e2990 * _e3017));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)] = bitcast<u32>((_e2996 * _e3017));
                                                        }
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u] = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)] = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)] = 0u;
                                                    }
                                                    let _e3047 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u];
                                                    let _e3055 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)];
                                                    let _e3065 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)];
                                                    if select(false, (bitcast<f32>(_e3065) == 0f), select(false, (bitcast<f32>(_e3055) == 0f), (bitcast<f32>(_e3047) == 0f))) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 0u;
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_107_[0u] = bitcast<u32>(_e2761);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_107_[(0u + 1u)] = bitcast<u32>(_e2762);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_107_[(0u + 2u)] = bitcast<u32>(_e2763);
                                                        let _e3088 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_107_[0u];
                                                        let _e3089 = bitcast<f32>(_e3088);
                                                        let _e3094 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_107_[(0u + 1u)];
                                                        let _e3095 = bitcast<f32>(_e3094);
                                                        let _e3100 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_107_[(0u + 2u)];
                                                        let _e3101 = bitcast<f32>(_e3100);
                                                        let _e3104 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[0u];
                                                        let _e3105 = bitcast<f32>(_e3104);
                                                        let _e3110 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[(0u + 1u)];
                                                        let _e3111 = bitcast<f32>(_e3110);
                                                        let _e3116 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[(0u + 2u)];
                                                        let _e3117 = bitcast<f32>(_e3116);
                                                        let _e3120 = dot(vec3<f32>(_e3089, _e3095, _e3101), vec3<f32>(_e3105, _e3111, _e3117));
                                                        if (_e3120 > 0.99999976f) {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        } else {
                                                            if (_e3120 < -0.99999976f) {
                                                                let _e3155 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e3101) & 2147483648u)));
                                                                let _e3158 = (-1f / (_e3101 + _e3155));
                                                                let _e3166 = sin(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e3166 * -(_e3095));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e3155 + ((_e3095 * _e3095) * _e3158)) * _e3166);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e3089 * _e3095) * _e3158) * _e3166);
                                                            } else {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e3120 + 1f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3089, _e3095, _e3101), vec3<f32>(_e3105, _e3111, _e3117)).z;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3089, _e3095, _e3101), vec3<f32>(_e3105, _e3111, _e3117)).y;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3089, _e3095, _e3101), vec3<f32>(_e3105, _e3111, _e3117)).x;
                                                            }
                                                        }
                                                        let _e3181 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3183 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3185 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3187 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3197 = (1f / sqrt(((_e3181 * _e3181) + ((_e3183 * _e3183) + ((_e3185 * _e3185) + (_e3187 * _e3187))))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[0u] = bitcast<u32>((_e3187 * _e3197));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 1u)] = bitcast<u32>((_e3185 * _e3197));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 2u)] = bitcast<u32>((_e3183 * _e3197));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 3u)] = bitcast<u32>((_e3181 * _e3197));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_110_[0u] = bitcast<u32>(_e2804);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_110_[(0u + 1u)] = bitcast<u32>(_e2805);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_110_[(0u + 2u)] = bitcast<u32>(_e2806);
                                                        let _e3237 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 3u)];
                                                        let _e3238 = bitcast<f32>(_e3237);
                                                        let _e3241 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[0u];
                                                        let _e3242 = bitcast<f32>(_e3241);
                                                        let _e3247 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 1u)];
                                                        let _e3248 = bitcast<f32>(_e3247);
                                                        let _e3253 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 2u)];
                                                        let _e3254 = bitcast<f32>(_e3253);
                                                        let _e3259 = ((_e3238 * _e3238) - dot(vec3<f32>(_e3242, _e3248, _e3254), vec3<f32>(_e3242, _e3248, _e3254)));
                                                        let _e3262 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_110_[0u];
                                                        let _e3263 = bitcast<f32>(_e3262);
                                                        let _e3268 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_110_[(0u + 1u)];
                                                        let _e3269 = bitcast<f32>(_e3268);
                                                        let _e3274 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_110_[(0u + 2u)];
                                                        let _e3275 = bitcast<f32>(_e3274);
                                                        let _e3283 = (dot(vec3<f32>(_e3263, _e3269, _e3275), vec3<f32>(_e3242, _e3248, _e3254)) * 2f);
                                                        let _e3303 = (_e3238 * 2f);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[0u] = bitcast<u32>(((_e3303 * cross(vec3<f32>(_e3242, _e3248, _e3254), vec3<f32>(_e3263, _e3269, _e3275)).x) + ((_e3259 * _e3263) + (_e3242 * _e3283))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[(0u + 1u)] = bitcast<u32>((((_e3259 * _e3269) + (_e3248 * _e3283)) + (_e3303 * cross(vec3<f32>(_e3242, _e3248, _e3254), vec3<f32>(_e3263, _e3269, _e3275)).y)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[(0u + 2u)] = bitcast<u32>((((_e3259 * _e3275) + (_e3254 * _e3283)) + (_e3303 * cross(vec3<f32>(_e3242, _e3248, _e3254), vec3<f32>(_e3263, _e3269, _e3275)).z)));
                                                        let _e3325 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[0u];
                                                        let _e3326 = bitcast<f32>(_e3325);
                                                        let _e3331 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[(0u + 1u)];
                                                        let _e3332 = bitcast<f32>(_e3331);
                                                        let _e3337 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[(0u + 2u)];
                                                        let _e3338 = bitcast<f32>(_e3337);
                                                        let _e3341 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u];
                                                        let _e3342 = bitcast<f32>(_e3341);
                                                        let _e3347 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)];
                                                        let _e3348 = bitcast<f32>(_e3347);
                                                        let _e3353 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)];
                                                        let _e3354 = bitcast<f32>(_e3353);
                                                        let _e3357 = dot(vec3<f32>(_e3326, _e3332, _e3338), vec3<f32>(_e3342, _e3348, _e3354));
                                                        if (_e3357 > 0.99999976f) {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        } else {
                                                            if (_e3357 < -0.99999976f) {
                                                                let _e3392 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e3338) & 2147483648u)));
                                                                let _e3395 = (-1f / (_e3338 + _e3392));
                                                                let _e3403 = sin(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e3403 * -(_e3332));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e3392 + ((_e3332 * _e3332) * _e3395)) * _e3403);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e3326 * _e3332) * _e3395) * _e3403);
                                                            } else {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e3357 + 1f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3326, _e3332, _e3338), vec3<f32>(_e3342, _e3348, _e3354)).z;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3326, _e3332, _e3338), vec3<f32>(_e3342, _e3348, _e3354)).y;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3326, _e3332, _e3338), vec3<f32>(_e3342, _e3348, _e3354)).x;
                                                            }
                                                        }
                                                        let _e3418 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3420 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3422 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3424 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3434 = (1f / sqrt(((_e3418 * _e3418) + ((_e3420 * _e3420) + ((_e3422 * _e3422) + (_e3424 * _e3424))))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[0u] = bitcast<u32>((_e3424 * _e3434));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 1u)] = bitcast<u32>((_e3422 * _e3434));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 2u)] = bitcast<u32>((_e3420 * _e3434));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 3u)] = bitcast<u32>((_e3418 * _e3434));
                                                        let _e3461 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[0u];
                                                        storage_0_4_[(_e2188 + 8u)] = _e3461;
                                                        let _e3470 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 1u)];
                                                        storage_0_4_[(_e2188 + 9u)] = _e3470;
                                                        let _e3479 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 2u)];
                                                        storage_0_4_[(_e2188 + 10u)] = _e3479;
                                                        let _e3488 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 3u)];
                                                        storage_0_4_[(_e2188 + 11u)] = _e3488;
                                                        let _e3495 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[0u];
                                                        storage_0_4_[(_e2188 + 12u)] = _e3495;
                                                        let _e3504 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 1u)];
                                                        storage_0_4_[(_e2188 + 13u)] = _e3504;
                                                        let _e3513 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 2u)];
                                                        storage_0_4_[(_e2188 + 14u)] = _e3513;
                                                        let _e3522 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 3u)];
                                                        storage_0_4_[(_e2188 + 15u)] = _e3522;
                                                        let _e3530 = storage_0_2_[((_e2337 * 20u) + _e54)];
                                                        if (_e3530 < _e2337) {
                                                            let _e3534 = ((_e3530 * 36u) + _e59);
                                                            let _e3539 = storage_0_4_[(_e3534 + 16u)];
                                                            let _e3544 = storage_0_4_[(_e3534 + 17u)];
                                                            let _e3549 = storage_0_4_[(_e3534 + 18u)];
                                                            let _e3554 = storage_0_4_[(_e3534 + 19u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_4 = _e3554;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_5 = _e3549;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_6 = _e3544;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_7 = _e3539;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_4 = 1065353216u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_5 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_6 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_7 = 0u;
                                                        }
                                                        let _e3568 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_4;
                                                        let _e3570 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_5;
                                                        let _e3572 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_6;
                                                        let _e3574 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_7;
                                                        storage_0_4_[_e2188] = _e3574;
                                                        storage_0_4_[(_e2188 + 1u)] = _e3572;
                                                        storage_0_4_[(_e2188 + 2u)] = _e3570;
                                                        storage_0_4_[(_e2188 + 3u)] = _e3568;
                                                        let _e3596 = storage_0_2_[((_e2342 * 20u) + _e54)];
                                                        if (_e3596 < _e2342) {
                                                            let _e3600 = ((_e3596 * 36u) + _e59);
                                                            let _e3605 = storage_0_4_[(_e3600 + 16u)];
                                                            let _e3610 = storage_0_4_[(_e3600 + 17u)];
                                                            let _e3615 = storage_0_4_[(_e3600 + 18u)];
                                                            let _e3620 = storage_0_4_[(_e3600 + 19u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_ = _e3620;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_1 = _e3615;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_2 = _e3610;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_3 = _e3605;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_ = 1065353216u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_1 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_2 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_3 = 0u;
                                                        }
                                                        let _e3634 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_;
                                                        let _e3636 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_1;
                                                        let _e3638 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_2;
                                                        let _e3640 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_3;
                                                        storage_0_4_[(_e2188 + 4u)] = _e3640;
                                                        storage_0_4_[(_e2188 + 5u)] = _e3638;
                                                        storage_0_4_[(_e2188 + 6u)] = _e3636;
                                                        storage_0_4_[(_e2188 + 7u)] = _e3634;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                    }
                                                    let _e3658 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e3658;
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                }
                                            }
                                        }
                                    } else {
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                    }
                                }
                            }
                        }
                    }
                    let _e3665 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_ret[0u] = _e3665;
                    let _e3670 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_ret[0u];
                    if (_e3670 == 0u) {
                    } else {
                        let _e3675 = storage_0_4_[_e2188];
                        let _e3676 = bitcast<f32>(_e3675);
                        let _e3679 = storage_0_4_[(_e2188 + 1u)];
                        let _e3680 = bitcast<f32>(_e3679);
                        let _e3683 = storage_0_4_[(_e2188 + 2u)];
                        let _e3684 = bitcast<f32>(_e3683);
                        let _e3687 = storage_0_4_[(_e2188 + 3u)];
                        let _e3688 = bitcast<f32>(_e3687);
                        let _e3691 = storage_0_4_[_e2204];
                        let _e3692 = bitcast<f32>(_e3691);
                        let _e3695 = storage_0_4_[_e2206];
                        let _e3696 = bitcast<f32>(_e3695);
                        let _e3699 = storage_0_4_[_e2208];
                        let _e3700 = bitcast<f32>(_e3699);
                        let _e3703 = storage_0_4_[_e2210];
                        let _e3704 = bitcast<f32>(_e3703);
                        let _e3707 = storage_0_4_[(_e2188 + 4u)];
                        let _e3708 = bitcast<f32>(_e3707);
                        let _e3711 = storage_0_4_[(_e2188 + 5u)];
                        let _e3712 = bitcast<f32>(_e3711);
                        let _e3715 = storage_0_4_[(_e2188 + 6u)];
                        let _e3716 = bitcast<f32>(_e3715);
                        let _e3719 = storage_0_4_[(_e2188 + 7u)];
                        let _e3720 = bitcast<f32>(_e3719);
                        let _e3727 = (((_e3696 * _e3716) + ((_e3704 * _e3708) + (_e3692 * _e3720))) - (_e3700 * _e3712));
                        let _e3734 = ((_e3700 * _e3708) + (((_e3704 * _e3712) - (_e3692 * _e3716)) + (_e3696 * _e3720)));
                        let _e3741 = ((_e3700 * _e3720) + (((_e3692 * _e3712) + (_e3704 * _e3716)) - (_e3696 * _e3708)));
                        let _e3748 = ((((_e3704 * _e3720) - (_e3692 * _e3708)) - (_e3696 * _e3712)) - (_e3700 * _e3716));
                        let _e3751 = storage_0_4_[_e2204];
                        let _e3752 = bitcast<f32>(_e3751);
                        let _e3755 = storage_0_4_[_e2206];
                        let _e3756 = bitcast<f32>(_e3755);
                        let _e3759 = storage_0_4_[_e2208];
                        let _e3760 = bitcast<f32>(_e3759);
                        let _e3763 = storage_0_4_[_e2210];
                        let _e3764 = bitcast<f32>(_e3763);
                        let _e3767 = storage_0_4_[(_e2188 + 12u)];
                        let _e3768 = bitcast<f32>(_e3767);
                        let _e3771 = storage_0_4_[(_e2188 + 13u)];
                        let _e3772 = bitcast<f32>(_e3771);
                        let _e3775 = storage_0_4_[(_e2188 + 14u)];
                        let _e3776 = bitcast<f32>(_e3775);
                        let _e3779 = storage_0_4_[(_e2188 + 15u)];
                        let _e3780 = bitcast<f32>(_e3779);
                        let _e3783 = ((_e2277 * 36u) + _e59);
                        let _e3785 = (_e3783 + 4u);
                        let _e3788 = storage_0_4_[_e3785];
                        let _e3789 = bitcast<f32>(_e3788);
                        let _e3791 = (_e3783 + 5u);
                        let _e3794 = storage_0_4_[_e3791];
                        let _e3795 = bitcast<f32>(_e3794);
                        let _e3797 = (_e3783 + 6u);
                        let _e3800 = storage_0_4_[_e3797];
                        let _e3801 = bitcast<f32>(_e3800);
                        let _e3803 = (_e3783 + 7u);
                        let _e3806 = storage_0_4_[_e3803];
                        let _e3807 = bitcast<f32>(_e3806);
                        root_local[0u] = _e3788;
                        root_local[(0u + 1u)] = _e3794;
                        root_local[(0u + 2u)] = _e3800;
                        root_local[(0u + 3u)] = _e3806;
                        let _e3818 = ((_e2282 * 36u) + _e59);
                        let _e3820 = (_e3818 + 4u);
                        let _e3823 = storage_0_4_[_e3820];
                        let _e3824 = bitcast<f32>(_e3823);
                        let _e3826 = (_e3818 + 5u);
                        let _e3829 = storage_0_4_[_e3826];
                        let _e3830 = bitcast<f32>(_e3829);
                        let _e3832 = (_e3818 + 6u);
                        let _e3835 = storage_0_4_[_e3832];
                        let _e3836 = bitcast<f32>(_e3835);
                        let _e3838 = (_e3818 + 7u);
                        let _e3841 = storage_0_4_[_e3838];
                        let _e3842 = bitcast<f32>(_e3841);
                        mid_local[0u] = _e3823;
                        mid_local[(0u + 1u)] = _e3829;
                        mid_local[(0u + 2u)] = _e3835;
                        mid_local[(0u + 3u)] = _e3841;
                        let _e3857 = ((((_e3676 * _e3676) + (_e3680 * _e3680)) + (_e3684 * _e3684)) + (_e3688 * _e3688));
                        let _e3859 = (-(_e3676) / _e3857);
                        let _e3861 = (-(_e3680) / _e3857);
                        let _e3863 = (-(_e3684) / _e3857);
                        let _e3864 = (_e3688 / _e3857);
                        let _e3871 = (((_e3861 * _e3760) + ((_e3864 * _e3752) + (_e3859 * _e3764))) - (_e3863 * _e3756));
                        let _e3878 = ((_e3863 * _e3752) + (((_e3864 * _e3756) - (_e3859 * _e3760)) + (_e3861 * _e3764)));
                        let _e3885 = ((_e3863 * _e3764) + (((_e3859 * _e3756) + (_e3864 * _e3760)) - (_e3861 * _e3752)));
                        let _e3892 = ((((_e3864 * _e3764) - (_e3859 * _e3752)) - (_e3861 * _e3756)) - (_e3863 * _e3760));
                        let _e3899 = (((_e3878 * _e3684) + ((_e3892 * _e3676) + (_e3871 * _e3688))) - (_e3885 * _e3680));
                        let _e3906 = ((_e3885 * _e3676) + ((_e3878 * _e3688) + ((_e3892 * _e3680) - (_e3871 * _e3684))));
                        let _e3913 = ((_e3885 * _e3688) + (((_e3871 * _e3680) + (_e3892 * _e3684)) - (_e3878 * _e3676)));
                        let _e3920 = ((((_e3892 * _e3688) - (_e3871 * _e3676)) - (_e3878 * _e3680)) - (_e3885 * _e3684));
                        solved_root[0u] = bitcast<u32>((((_e3906 * _e3801) + ((_e3920 * _e3789) + (_e3899 * _e3807))) - (_e3913 * _e3795)));
                        solved_root[(0u + 1u)] = bitcast<u32>(((_e3913 * _e3789) + (((_e3920 * _e3795) - (_e3899 * _e3801)) + (_e3906 * _e3807))));
                        solved_root[(0u + 2u)] = bitcast<u32>(((_e3913 * _e3807) + (((_e3899 * _e3795) + (_e3920 * _e3801)) - (_e3906 * _e3789))));
                        solved_root[(0u + 3u)] = bitcast<u32>(((((_e3920 * _e3807) - (_e3899 * _e3789)) - (_e3906 * _e3795)) - (_e3913 * _e3801)));
                        let _e3967 = ((_e3748 * _e3748) + ((_e3741 * _e3741) + ((_e3734 * _e3734) + (_e3727 * _e3727))));
                        let _e3969 = (-(_e3727) / _e3967);
                        let _e3971 = (-(_e3734) / _e3967);
                        let _e3973 = (-(_e3741) / _e3967);
                        let _e3974 = (_e3748 / _e3967);
                        let _e3981 = (((_e3971 * _e3776) + ((_e3974 * _e3768) + (_e3969 * _e3780))) - (_e3973 * _e3772));
                        let _e3988 = ((_e3973 * _e3768) + ((_e3971 * _e3780) + ((_e3974 * _e3772) - (_e3969 * _e3776))));
                        let _e3995 = ((_e3973 * _e3780) + (((_e3969 * _e3772) + (_e3974 * _e3776)) - (_e3971 * _e3768)));
                        let _e4002 = ((((_e3974 * _e3780) - (_e3969 * _e3768)) - (_e3971 * _e3772)) - (_e3973 * _e3776));
                        let _e4009 = (((_e3741 * _e3988) + ((_e3727 * _e4002) + (_e3748 * _e3981))) - (_e3734 * _e3995));
                        let _e4016 = ((_e3727 * _e3995) + ((_e3748 * _e3988) + ((_e3734 * _e4002) - (_e3741 * _e3981))));
                        let _e4023 = ((_e3748 * _e3995) + (((_e3734 * _e3981) + (_e3741 * _e4002)) - (_e3727 * _e3988)));
                        let _e4030 = ((((_e3748 * _e4002) - (_e3727 * _e3981)) - (_e3734 * _e3988)) - (_e3741 * _e3995));
                        solved_mid[0u] = bitcast<u32>((((_e4016 * _e3836) + ((_e4030 * _e3824) + (_e4009 * _e3842))) - (_e4023 * _e3830)));
                        solved_mid[(0u + 1u)] = bitcast<u32>(((_e4023 * _e3824) + (((_e4030 * _e3830) - (_e4009 * _e3836)) + (_e4016 * _e3842))));
                        solved_mid[(0u + 2u)] = bitcast<u32>(((_e4023 * _e3842) + (((_e4009 * _e3830) + (_e4030 * _e3836)) - (_e4016 * _e3824))));
                        solved_mid[(0u + 3u)] = bitcast<u32>(((((_e4030 * _e3842) - (_e4009 * _e3824)) - (_e4016 * _e3830)) - (_e4023 * _e3836)));
                        if !((_e2293 >= 1f)) {
                            let _e4076 = root_local[0u];
                            let _e4077 = bitcast<f32>(_e4076);
                            let _e4080 = solved_root[0u];
                            let _e4081 = bitcast<f32>(_e4080);
                            let _e4087 = root_local[(0u + 1u)];
                            let _e4088 = bitcast<f32>(_e4087);
                            let _e4093 = solved_root[(0u + 1u)];
                            let _e4094 = bitcast<f32>(_e4093);
                            let _e4101 = root_local[(0u + 2u)];
                            let _e4102 = bitcast<f32>(_e4101);
                            let _e4107 = solved_root[(0u + 2u)];
                            let _e4108 = bitcast<f32>(_e4107);
                            let _e4115 = root_local[(0u + 3u)];
                            let _e4116 = bitcast<f32>(_e4115);
                            let _e4121 = solved_root[(0u + 3u)];
                            let _e4122 = bitcast<f32>(_e4121);
                            let _e4124 = ((((_e4077 * _e4081) + (_e4088 * _e4094)) + (_e4102 * _e4108)) + (_e4116 * _e4122));
                            if (_e4124 < 0f) {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e4122);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e4108);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e4094);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e4081);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e4124);
                            } else {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e4122;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e4108;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e4094;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e4081;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e4124;
                            }
                            let _e4143 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                            let _e4145 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                            let _e4147 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                            let _e4149 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                            let _e4151 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                            if (_e4151 > 0.9999999f) {
                                let _e4155 = (1f - _e2293);
                                let _e4158 = ((_e4155 * _e4077) + (_e2293 * _e4149));
                                let _e4161 = ((_e4155 * _e4088) + (_e2293 * _e4147));
                                let _e4164 = ((_e4155 * _e4102) + (_e2293 * _e4145));
                                let _e4167 = ((_e4155 * _e4116) + (_e2293 * _e4143));
                                let _e4177 = (1f / sqrt(((_e4167 * _e4167) + ((_e4164 * _e4164) + ((_e4161 * _e4161) + (_e4158 * _e4158))))));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4167 * _e4177);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e4164 * _e4177);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e4161 * _e4177);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e4158 * _e4177);
                            } else {
                                let _e4192 = select(_e4151, -(_e4151), (_e4151 < 0f));
                                let _e4194 = (1f - _e4192);
                                let _e4222 = (((_e4192 * ((_e4192 * ((_e4192 * ((_e4192 * ((_e4192 * ((_e4192 * (0.00667009f - (_e4192 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e4194, 0f, (_e4194 < 0f))));
                                let _e4225 = select(_e4222, (3.1415927f - _e4222), !((_e4151 >= 0f)));
                                let _e4229 = sin(((1f - _e2293) * _e4225));
                                let _e4231 = sin((_e2293 * _e4225));
                                let _e4234 = (1f / sin(_e4225));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e4116 * _e4229) + (_e4143 * _e4231)) * _e4234);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e4102 * _e4229) + (_e4145 * _e4231)) * _e4234);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e4088 * _e4229) + (_e4147 * _e4231)) * _e4234);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4077 * _e4229) + (_e4149 * _e4231)) * _e4234);
                            }
                            let _e4256 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                            let _e4258 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                            let _e4260 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                            let _e4262 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                            root_value[0u] = bitcast<u32>(_e4262);
                            root_value[(0u + 1u)] = bitcast<u32>(_e4260);
                            root_value[(0u + 2u)] = bitcast<u32>(_e4258);
                            root_value[(0u + 3u)] = bitcast<u32>(_e4256);
                            let _e4283 = mid_local[0u];
                            let _e4284 = bitcast<f32>(_e4283);
                            let _e4287 = solved_mid[0u];
                            let _e4288 = bitcast<f32>(_e4287);
                            let _e4294 = mid_local[(0u + 1u)];
                            let _e4295 = bitcast<f32>(_e4294);
                            let _e4300 = solved_mid[(0u + 1u)];
                            let _e4301 = bitcast<f32>(_e4300);
                            let _e4308 = mid_local[(0u + 2u)];
                            let _e4309 = bitcast<f32>(_e4308);
                            let _e4314 = solved_mid[(0u + 2u)];
                            let _e4315 = bitcast<f32>(_e4314);
                            let _e4322 = mid_local[(0u + 3u)];
                            let _e4323 = bitcast<f32>(_e4322);
                            let _e4328 = solved_mid[(0u + 3u)];
                            let _e4329 = bitcast<f32>(_e4328);
                            let _e4331 = ((((_e4284 * _e4288) + (_e4295 * _e4301)) + (_e4309 * _e4315)) + (_e4323 * _e4329));
                            if (_e4331 < 0f) {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e4329);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e4315);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e4301);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e4288);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e4331);
                            } else {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e4329;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e4315;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e4301;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e4288;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e4331;
                            }
                            let _e4350 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                            let _e4352 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                            let _e4354 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                            let _e4356 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                            let _e4358 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                            if (_e4358 > 0.9999999f) {
                                let _e4362 = (1f - _e2293);
                                let _e4365 = ((_e4362 * _e4284) + (_e2293 * _e4356));
                                let _e4368 = ((_e4362 * _e4295) + (_e2293 * _e4354));
                                let _e4371 = ((_e4362 * _e4309) + (_e2293 * _e4352));
                                let _e4374 = ((_e4362 * _e4323) + (_e2293 * _e4350));
                                let _e4384 = (1f / sqrt(((_e4374 * _e4374) + ((_e4371 * _e4371) + ((_e4368 * _e4368) + (_e4365 * _e4365))))));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4374 * _e4384);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e4371 * _e4384);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e4368 * _e4384);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e4365 * _e4384);
                            } else {
                                let _e4399 = select(_e4358, -(_e4358), (_e4358 < 0f));
                                let _e4401 = (1f - _e4399);
                                let _e4429 = (((_e4399 * ((_e4399 * ((_e4399 * ((_e4399 * ((_e4399 * ((_e4399 * (0.00667009f - (_e4399 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e4401, 0f, (_e4401 < 0f))));
                                let _e4432 = select(_e4429, (3.1415927f - _e4429), !((_e4358 >= 0f)));
                                let _e4436 = sin(((1f - _e2293) * _e4432));
                                let _e4438 = sin((_e2293 * _e4432));
                                let _e4441 = (1f / sin(_e4432));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e4323 * _e4436) + (_e4350 * _e4438)) * _e4441);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e4309 * _e4436) + (_e4352 * _e4438)) * _e4441);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e4295 * _e4436) + (_e4354 * _e4438)) * _e4441);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4284 * _e4436) + (_e4356 * _e4438)) * _e4441);
                            }
                            let _e4463 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                            let _e4465 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                            let _e4467 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                            let _e4469 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                            mid_value[0u] = bitcast<u32>(_e4469);
                            mid_value[(0u + 1u)] = bitcast<u32>(_e4467);
                            mid_value[(0u + 2u)] = bitcast<u32>(_e4465);
                            mid_value[(0u + 3u)] = bitcast<u32>(_e4463);
                        } else {
                            let _e4490 = solved_root[0u];
                            root_value[0u] = _e4490;
                            let _e4497 = solved_root[(0u + 1u)];
                            root_value[(0u + 1u)] = _e4497;
                            let _e4506 = solved_root[(0u + 2u)];
                            root_value[(0u + 2u)] = _e4506;
                            let _e4515 = solved_root[(0u + 3u)];
                            root_value[(0u + 3u)] = _e4515;
                            let _e4522 = solved_mid[0u];
                            mid_value[0u] = _e4522;
                            let _e4529 = solved_mid[(0u + 1u)];
                            mid_value[(0u + 1u)] = _e4529;
                            let _e4538 = solved_mid[(0u + 2u)];
                            mid_value[(0u + 2u)] = _e4538;
                            let _e4547 = solved_mid[(0u + 3u)];
                            mid_value[(0u + 3u)] = _e4547;
                        }
                        let _e4554 = root_value[0u];
                        storage_0_4_[_e3785] = _e4554;
                        let _e4559 = root_value[(0u + 1u)];
                        storage_0_4_[_e3791] = _e4559;
                        let _e4564 = root_value[(0u + 2u)];
                        storage_0_4_[_e3797] = _e4564;
                        let _e4569 = root_value[(0u + 3u)];
                        storage_0_4_[_e3803] = _e4569;
                        let _e4574 = mid_value[0u];
                        storage_0_4_[_e3820] = _e4574;
                        let _e4579 = mid_value[(0u + 1u)];
                        storage_0_4_[_e3826] = _e4579;
                        let _e4584 = mid_value[(0u + 2u)];
                        storage_0_4_[_e3832] = _e4584;
                        let _e4589 = mid_value[(0u + 3u)];
                        storage_0_4_[_e3838] = _e4589;
                    }
                }
                case 1u: {
                    let _e4596 = storage_0_3_[(_e2269 + 1u)];
                    let _e4601 = storage_0_3_[(_e2269 + 12u)];
                    let _e4602 = bitcast<f32>(_e4601);
                    let _e4607 = storage_0_3_[(_e2269 + 4u)];
                    let _e4608 = bitcast<f32>(_e4607);
                    let _e4613 = storage_0_3_[(_e2269 + 5u)];
                    let _e4614 = bitcast<f32>(_e4613);
                    let _e4619 = storage_0_3_[(_e2269 + 6u)];
                    let _e4620 = bitcast<f32>(_e4619);
                    let _e4625 = storage_0_3_[(_e2269 + 8u)];
                    let _e4626 = bitcast<f32>(_e4625);
                    let _e4631 = storage_0_3_[(_e2269 + 9u)];
                    let _e4632 = bitcast<f32>(_e4631);
                    let _e4637 = storage_0_3_[(_e2269 + 10u)];
                    let _e4638 = bitcast<f32>(_e4637);
                    aim[0u] = _e4625;
                    aim[(0u + 1u)] = _e4631;
                    aim[(0u + 2u)] = _e4637;
                    if ((_e4596 >= _e74) | (_e4602 <= 0f)) {
                    } else {
                        if !((abs(_e4608) <= 3.4028235e38f)) {
                        } else {
                            if !((abs(_e4614) <= 3.4028235e38f)) {
                            } else {
                                if !((abs(_e4620) <= 3.4028235e38f)) {
                                } else {
                                    if ((!((abs(_e4626) <= 3.4028235e38f)) | !((abs(_e4632) <= 3.4028235e38f))) | !((abs(_e4638) <= 3.4028235e38f))) {
                                    } else {
                                        if (dot(vec3<f32>(_e4626, _e4632, _e4638), vec3<f32>(_e4626, _e4632, _e4638)) > 0.000000000001f) {
                                            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                            let _e4682 = ((_e4596 * 36u) + _e59);
                                            let _e4687 = storage_0_4_[(_e4682 + 12u)];
                                            let _e4693 = storage_0_4_[(_e4682 + 13u)];
                                            let _e4699 = storage_0_4_[(_e4682 + 14u)];
                                            let _e4701 = (_e4608 - bitcast<f32>(_e4687));
                                            let _e4702 = (_e4614 - bitcast<f32>(_e4693));
                                            let _e4703 = (_e4620 - bitcast<f32>(_e4699));
                                            offset[0u] = bitcast<u32>(_e4701);
                                            offset[(0u + 1u)] = bitcast<u32>(_e4702);
                                            offset[(0u + 2u)] = bitcast<u32>(_e4703);
                                            let _e4717 = storage_0_4_[(_e4682 + 16u)];
                                            let _e4722 = storage_0_4_[(_e4682 + 17u)];
                                            let _e4727 = storage_0_4_[(_e4682 + 18u)];
                                            let _e4732 = storage_0_4_[(_e4682 + 19u)];
                                            _29_[0u] = _e4717;
                                            _29_[(0u + 1u)] = _e4722;
                                            _29_[(0u + 2u)] = _e4727;
                                            _29_[(0u + 3u)] = _e4732;
                                            let _e4745 = _29_[(0u + 3u)];
                                            let _e4746 = bitcast<f32>(_e4745);
                                            let _e4749 = _29_[0u];
                                            let _e4750 = bitcast<f32>(_e4749);
                                            let _e4755 = _29_[(0u + 1u)];
                                            let _e4756 = bitcast<f32>(_e4755);
                                            let _e4761 = _29_[(0u + 2u)];
                                            let _e4762 = bitcast<f32>(_e4761);
                                            let _e4767 = ((_e4746 * _e4746) - dot(vec3<f32>(_e4750, _e4756, _e4762), vec3<f32>(_e4750, _e4756, _e4762)));
                                            let _e4770 = aim[0u];
                                            let _e4771 = bitcast<f32>(_e4770);
                                            let _e4776 = aim[(0u + 1u)];
                                            let _e4777 = bitcast<f32>(_e4776);
                                            let _e4782 = aim[(0u + 2u)];
                                            let _e4783 = bitcast<f32>(_e4782);
                                            let _e4791 = (dot(vec3<f32>(_e4771, _e4777, _e4783), vec3<f32>(_e4750, _e4756, _e4762)) * 2f);
                                            let _e4811 = (_e4746 * 2f);
                                            current_1[0u] = bitcast<u32>(((_e4811 * cross(vec3<f32>(_e4750, _e4756, _e4762), vec3<f32>(_e4771, _e4777, _e4783)).x) + ((_e4767 * _e4771) + (_e4750 * _e4791))));
                                            current_1[(0u + 1u)] = bitcast<u32>((((_e4767 * _e4777) + (_e4756 * _e4791)) + (_e4811 * cross(vec3<f32>(_e4750, _e4756, _e4762), vec3<f32>(_e4771, _e4777, _e4783)).y)));
                                            current_1[(0u + 2u)] = bitcast<u32>((((_e4767 * _e4783) + (_e4762 * _e4791)) + (_e4811 * cross(vec3<f32>(_e4750, _e4756, _e4762), vec3<f32>(_e4771, _e4777, _e4783)).z)));
                                            if ((!((abs(_e4701) <= 3.4028235e38f)) | !((abs(_e4702) <= 3.4028235e38f))) | !((abs(_e4703) <= 3.4028235e38f))) {
                                            } else {
                                                if (dot(vec3<f32>(_e4701, _e4702, _e4703), vec3<f32>(_e4701, _e4702, _e4703)) > 0.000000000001f) {
                                                    let _e4852 = current_1[0u];
                                                    let _e4853 = bitcast<f32>(_e4852);
                                                    let _e4856 = current_1[(0u + 1u)];
                                                    let _e4857 = bitcast<f32>(_e4856);
                                                    let _e4860 = current_1[(0u + 2u)];
                                                    let _e4861 = bitcast<f32>(_e4860);
                                                    if ((!((abs(_e4853) <= 3.4028235e38f)) | !((abs(_e4857) <= 3.4028235e38f))) | !((abs(_e4861) <= 3.4028235e38f))) {
                                                    } else {
                                                        if (dot(vec3<f32>(_e4853, _e4857, _e4861), vec3<f32>(_e4853, _e4857, _e4861)) > 0.000000000001f) {
                                                            let _e4886 = current_1[0u];
                                                            let _e4887 = bitcast<f32>(_e4886);
                                                            let _e4892 = current_1[(0u + 1u)];
                                                            let _e4893 = bitcast<f32>(_e4892);
                                                            let _e4898 = current_1[(0u + 2u)];
                                                            let _e4899 = bitcast<f32>(_e4898);
                                                            let _e4903 = (1f / length(vec3<f32>(_e4887, _e4893, _e4899)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[0u] = bitcast<u32>((_e4887 * _e4903));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 1u)] = bitcast<u32>((_e4893 * _e4903));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 2u)] = bitcast<u32>((_e4899 * _e4903));
                                                            let _e4922 = offset[0u];
                                                            let _e4923 = bitcast<f32>(_e4922);
                                                            let _e4928 = offset[(0u + 1u)];
                                                            let _e4929 = bitcast<f32>(_e4928);
                                                            let _e4934 = offset[(0u + 2u)];
                                                            let _e4935 = bitcast<f32>(_e4934);
                                                            let _e4939 = (1f / length(vec3<f32>(_e4923, _e4929, _e4935)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[0u] = bitcast<u32>((_e4923 * _e4939));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 1u)] = bitcast<u32>((_e4929 * _e4939));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 2u)] = bitcast<u32>((_e4935 * _e4939));
                                                            let _e4958 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[0u];
                                                            let _e4959 = bitcast<f32>(_e4958);
                                                            let _e4964 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 1u)];
                                                            let _e4965 = bitcast<f32>(_e4964);
                                                            let _e4970 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 2u)];
                                                            let _e4971 = bitcast<f32>(_e4970);
                                                            let _e4974 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[0u];
                                                            let _e4975 = bitcast<f32>(_e4974);
                                                            let _e4980 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 1u)];
                                                            let _e4981 = bitcast<f32>(_e4980);
                                                            let _e4986 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 2u)];
                                                            let _e4987 = bitcast<f32>(_e4986);
                                                            let _e4990 = dot(vec3<f32>(_e4959, _e4965, _e4971), vec3<f32>(_e4975, _e4981, _e4987));
                                                            if (_e4990 > 0.99999976f) {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            } else {
                                                                if (_e4990 < -0.99999976f) {
                                                                    let _e5025 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e4971) & 2147483648u)));
                                                                    let _e5028 = (-1f / (_e4971 + _e5025));
                                                                    let _e5036 = sin(1.5707964f);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e5036 * -(_e4965));
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e5025 + ((_e4965 * _e4965) * _e5028)) * _e5036);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4959 * _e4965) * _e5028) * _e5036);
                                                                } else {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4990 + 1f);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e4959, _e4965, _e4971), vec3<f32>(_e4975, _e4981, _e4987)).z;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e4959, _e4965, _e4971), vec3<f32>(_e4975, _e4981, _e4987)).y;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e4959, _e4965, _e4971), vec3<f32>(_e4975, _e4981, _e4987)).x;
                                                                }
                                                            }
                                                            let _e5051 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5053 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5055 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5057 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5067 = (1f / sqrt(((_e5051 * _e5051) + ((_e5053 * _e5053) + ((_e5055 * _e5055) + (_e5057 * _e5057))))));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[0u] = bitcast<u32>((_e5057 * _e5067));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 1u)] = bitcast<u32>((_e5055 * _e5067));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 2u)] = bitcast<u32>((_e5053 * _e5067));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 3u)] = bitcast<u32>((_e5051 * _e5067));
                                                            let _e5095 = storage_0_2_[((_e4596 * 20u) + _e54)];
                                                            if (_e5095 < _e4596) {
                                                                let _e5099 = ((_e5095 * 36u) + _e59);
                                                                let _e5104 = storage_0_4_[(_e5099 + 16u)];
                                                                let _e5110 = storage_0_4_[(_e5099 + 17u)];
                                                                let _e5116 = storage_0_4_[(_e5099 + 18u)];
                                                                let _e5122 = storage_0_4_[(_e5099 + 19u)];
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5122);
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5116);
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5110);
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5104);
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            }
                                                            let _e5137 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5139 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5141 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5143 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5150 = ((_e5137 * _e5137) + ((_e5139 * _e5139) + ((_e5141 * _e5141) + (_e5143 * _e5143))));
                                                            let _e5152 = (-(_e5143) / _e5150);
                                                            let _e5154 = (-(_e5141) / _e5150);
                                                            let _e5156 = (-(_e5139) / _e5150);
                                                            let _e5157 = (_e5137 / _e5150);
                                                            let _e5160 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[0u];
                                                            let _e5161 = bitcast<f32>(_e5160);
                                                            let _e5166 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 1u)];
                                                            let _e5167 = bitcast<f32>(_e5166);
                                                            let _e5172 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 2u)];
                                                            let _e5173 = bitcast<f32>(_e5172);
                                                            let _e5178 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 3u)];
                                                            let _e5179 = bitcast<f32>(_e5178);
                                                            let _e5186 = (((_e5173 * _e5154) + ((_e5161 * _e5157) + (_e5179 * _e5152))) - (_e5167 * _e5156));
                                                            let _e5193 = ((_e5161 * _e5156) + ((_e5179 * _e5154) + ((_e5167 * _e5157) - (_e5173 * _e5152))));
                                                            let _e5200 = ((_e5179 * _e5156) + (((_e5167 * _e5152) + (_e5173 * _e5157)) - (_e5161 * _e5154)));
                                                            let _e5207 = ((((_e5179 * _e5157) - (_e5161 * _e5152)) - (_e5167 * _e5154)) - (_e5173 * _e5156));
                                                            let _e5210 = ((_e4596 * 36u) + _e59);
                                                            let _e5215 = storage_0_4_[(_e5210 + 16u)];
                                                            let _e5216 = bitcast<f32>(_e5215);
                                                            let _e5221 = storage_0_4_[(_e5210 + 17u)];
                                                            let _e5222 = bitcast<f32>(_e5221);
                                                            let _e5227 = storage_0_4_[(_e5210 + 18u)];
                                                            let _e5228 = bitcast<f32>(_e5227);
                                                            let _e5233 = storage_0_4_[(_e5210 + 19u)];
                                                            let _e5234 = bitcast<f32>(_e5233);
                                                            solved_1[0u] = bitcast<u32>((((_e5193 * _e5228) + ((_e5207 * _e5216) + (_e5186 * _e5234))) - (_e5200 * _e5222)));
                                                            solved_1[(0u + 1u)] = bitcast<u32>(((_e5200 * _e5216) + ((_e5193 * _e5234) + ((_e5207 * _e5222) - (_e5186 * _e5228)))));
                                                            solved_1[(0u + 2u)] = bitcast<u32>(((_e5200 * _e5234) + (((_e5186 * _e5222) + (_e5207 * _e5228)) - (_e5193 * _e5216))));
                                                            solved_1[(0u + 3u)] = bitcast<u32>(((((_e5207 * _e5234) - (_e5186 * _e5216)) - (_e5193 * _e5222)) - (_e5200 * _e5228)));
                                                            let _e5282 = (_e4682 + 4u);
                                                            let _e5285 = storage_0_4_[_e5282];
                                                            let _e5287 = (_e4682 + 5u);
                                                            let _e5290 = storage_0_4_[_e5287];
                                                            let _e5292 = (_e4682 + 6u);
                                                            let _e5295 = storage_0_4_[_e5292];
                                                            let _e5297 = (_e4682 + 7u);
                                                            let _e5300 = storage_0_4_[_e5297];
                                                            local_1[0u] = _e5285;
                                                            local_1[(0u + 1u)] = _e5290;
                                                            local_1[(0u + 2u)] = _e5295;
                                                            local_1[(0u + 3u)] = _e5300;
                                                            if !((_e4602 >= 1f)) {
                                                                let _e5314 = local_1[0u];
                                                                let _e5315 = bitcast<f32>(_e5314);
                                                                let _e5318 = solved_1[0u];
                                                                let _e5319 = bitcast<f32>(_e5318);
                                                                let _e5325 = local_1[(0u + 1u)];
                                                                let _e5326 = bitcast<f32>(_e5325);
                                                                let _e5331 = solved_1[(0u + 1u)];
                                                                let _e5332 = bitcast<f32>(_e5331);
                                                                let _e5339 = local_1[(0u + 2u)];
                                                                let _e5340 = bitcast<f32>(_e5339);
                                                                let _e5345 = solved_1[(0u + 2u)];
                                                                let _e5346 = bitcast<f32>(_e5345);
                                                                let _e5353 = local_1[(0u + 3u)];
                                                                let _e5354 = bitcast<f32>(_e5353);
                                                                let _e5359 = solved_1[(0u + 3u)];
                                                                let _e5360 = bitcast<f32>(_e5359);
                                                                let _e5362 = ((((_e5315 * _e5319) + (_e5326 * _e5332)) + (_e5340 * _e5346)) + (_e5354 * _e5360));
                                                                if (_e5362 < 0f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e5360);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e5346);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e5332);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e5319);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e5362);
                                                                } else {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e5360;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e5346;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e5332;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e5319;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e5362;
                                                                }
                                                                let _e5381 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5383 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5385 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5387 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5389 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                                if (_e5389 > 0.9999999f) {
                                                                    let _e5393 = (1f - _e4602);
                                                                    let _e5396 = ((_e5393 * _e5315) + (_e4602 * _e5387));
                                                                    let _e5399 = ((_e5393 * _e5326) + (_e4602 * _e5385));
                                                                    let _e5402 = ((_e5393 * _e5340) + (_e4602 * _e5383));
                                                                    let _e5405 = ((_e5393 * _e5354) + (_e4602 * _e5381));
                                                                    let _e5415 = (1f / sqrt(((_e5405 * _e5405) + ((_e5402 * _e5402) + ((_e5399 * _e5399) + (_e5396 * _e5396))))));
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e5405 * _e5415);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e5402 * _e5415);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e5399 * _e5415);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e5396 * _e5415);
                                                                } else {
                                                                    let _e5430 = select(_e5389, -(_e5389), (_e5389 < 0f));
                                                                    let _e5432 = (1f - _e5430);
                                                                    let _e5460 = (((_e5430 * ((_e5430 * ((_e5430 * ((_e5430 * ((_e5430 * ((_e5430 * (0.00667009f - (_e5430 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e5432, 0f, (_e5432 < 0f))));
                                                                    let _e5463 = select(_e5460, (3.1415927f - _e5460), !((_e5389 >= 0f)));
                                                                    let _e5467 = sin(((1f - _e4602) * _e5463));
                                                                    let _e5469 = sin((_e4602 * _e5463));
                                                                    let _e5472 = (1f / sin(_e5463));
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e5354 * _e5467) + (_e5381 * _e5469)) * _e5472);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e5340 * _e5467) + (_e5383 * _e5469)) * _e5472);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e5326 * _e5467) + (_e5385 * _e5469)) * _e5472);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e5315 * _e5467) + (_e5387 * _e5469)) * _e5472);
                                                                }
                                                                let _e5494 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5496 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5498 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5500 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                value[0u] = bitcast<u32>(_e5500);
                                                                value[(0u + 1u)] = bitcast<u32>(_e5498);
                                                                value[(0u + 2u)] = bitcast<u32>(_e5496);
                                                                value[(0u + 3u)] = bitcast<u32>(_e5494);
                                                            } else {
                                                                let _e5521 = solved_1[0u];
                                                                value[0u] = _e5521;
                                                                let _e5528 = solved_1[(0u + 1u)];
                                                                value[(0u + 1u)] = _e5528;
                                                                let _e5537 = solved_1[(0u + 2u)];
                                                                value[(0u + 2u)] = _e5537;
                                                                let _e5546 = solved_1[(0u + 3u)];
                                                                value[(0u + 3u)] = _e5546;
                                                            }
                                                            let _e5553 = value[0u];
                                                            storage_0_4_[_e5282] = _e5553;
                                                            let _e5558 = value[(0u + 1u)];
                                                            storage_0_4_[_e5287] = _e5558;
                                                            let _e5563 = value[(0u + 2u)];
                                                            storage_0_4_[_e5292] = _e5563;
                                                            let _e5568 = value[(0u + 3u)];
                                                            storage_0_4_[_e5297] = _e5568;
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
                    let _e5572 = (_e2269 + 1u);
                    let _e5575 = storage_0_3_[_e5572];
                    let _e5577 = (_e2269 + 2u);
                    let _e5580 = storage_0_3_[_e5577];
                    let _e5585 = storage_0_3_[(_e2269 + 12u)];
                    let _e5586 = bitcast<f32>(_e5585);
                    let _e5588 = (_e2269 + 4u);
                    let _e5591 = storage_0_3_[_e5588];
                    let _e5592 = bitcast<f32>(_e5591);
                    let _e5594 = (_e2269 + 5u);
                    let _e5597 = storage_0_3_[_e5594];
                    let _e5598 = bitcast<f32>(_e5597);
                    let _e5600 = (_e2269 + 6u);
                    let _e5603 = storage_0_3_[_e5600];
                    let _e5604 = bitcast<f32>(_e5603);
                    if !((_e5586 <= 0f)) {
                        if ((_e5575 == _e5580) | ((_e5580 >= _e74) | ((_e5575 >= _e74) | ((!((abs(_e5592) <= 3.4028235e38f)) | !((abs(_e5598) <= 3.4028235e38f))) | !((abs(_e5604) <= 3.4028235e38f)))))) {
                        } else {
                            let _e5630 = ((_e5580 * 20u) + _e54);
                            let _e5633 = storage_0_2_[_e5630];
                            if (_e5633 < _e74) {
                                cursor_u002e_sroa_u002e_0_u002e_014_ = _e5633;
                                step_u002e_sroa_u002e_0_u002e_013_ = 0u;
                                loop {
                                    let _e5639 = cursor_u002e_sroa_u002e_0_u002e_014_;
                                    let _e5641 = step_u002e_sroa_u002e_0_u002e_013_;
                                    if (_e5639 == _e5575) {
                                        joint_u002e_sroa_u002e_0_ = 0u;
                                        exit_id = 2u;
                                        break;
                                    } else {
                                        let _e5648 = storage_0_2_[((_e5639 * 20u) + _e54)];
                                        let _e5650 = (_e5641 + 1u);
                                        if ((_e5650 < _e74) & (_e5648 < _e74)) {
                                            cursor_u002e_sroa_u002e_0_u002e_014_ = _e5648;
                                            step_u002e_sroa_u002e_0_u002e_013_ = _e5650;
                                            continue;
                                        } else {
                                            exit_id = 1u;
                                            break;
                                        }
                                    }
                                }
                                let _e5675 = exit_id;
                                if (_e5675 == 1u) {
                                }
                                let _e5679 = exit_id;
                                if (_e5679 == 2u) {
                                    loop {
                                        let _e5683 = joint_u002e_sroa_u002e_0_;
                                        let _e5686 = ((_e5683 * 36u) + _e59);
                                        let _e5691 = storage_0_4_[(_e5686 + 4u)];
                                        let _e5696 = storage_0_4_[(_e5686 + 5u)];
                                        let _e5701 = storage_0_4_[(_e5686 + 6u)];
                                        let _e5706 = storage_0_4_[(_e5686 + 7u)];
                                        storage_0_4_[(_e5686 + 20u)] = _e5691;
                                        storage_0_4_[(_e5686 + 21u)] = _e5696;
                                        storage_0_4_[(_e5686 + 22u)] = _e5701;
                                        storage_0_4_[(_e5686 + 23u)] = _e5706;
                                        let _e5724 = (_e5683 + 1u);
                                        if (_e5724 == _e74) {
                                            break;
                                        } else {
                                            joint_u002e_sroa_u002e_0_ = _e5724;
                                            continue;
                                        }
                                    }
                                    let _e5729 = ((_e5580 * 36u) + _e59);
                                    moved_u002e_sroa_u002e_0_ = 0u;
                                    iteration_u002e_sroa_u002e_0_ = 0u;
                                    loop {
                                        let _e5741 = moved_u002e_sroa_u002e_0_;
                                        let _e5743 = iteration_u002e_sroa_u002e_0_;
                                        _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                        let _e5746 = storage_0_4_[(_e5729 + 12u)];
                                        let _e5750 = storage_0_4_[(_e5729 + 13u)];
                                        let _e5754 = storage_0_4_[(_e5729 + 14u)];
                                        if !((length(vec3<f32>((bitcast<f32>(_e5746) - _e5592), (bitcast<f32>(_e5750) - _e5598), (bitcast<f32>(_e5754) - _e5604))) <= 0.0001f)) {
                                            let _e5766 = storage_0_3_[_e5572];
                                            let _e5769 = storage_0_3_[_e5577];
                                            let _e5775 = storage_0_2_[((_e5769 * 20u) + _e54)];
                                            if (_e5775 < _e74) {
                                                moved_u002e_sroa_u002e_0_u002e_026_ = 0u;
                                                cursor_u002e_sroa_u002e_0_u002e_024_ = _e5775;
                                                step_u002e_sroa_u002e_0_u002e_022_ = 0u;
                                                loop {
                                                    let _e5783 = moved_u002e_sroa_u002e_0_u002e_026_;
                                                    let _e5785 = cursor_u002e_sroa_u002e_0_u002e_024_;
                                                    let _e5787 = step_u002e_sroa_u002e_0_u002e_022_;
                                                    let _e5790 = storage_0_3_[_e5577];
                                                    let _e5793 = storage_0_3_[_e5588];
                                                    let _e5797 = storage_0_3_[_e5594];
                                                    let _e5801 = storage_0_3_[_e5600];
                                                    let _e5805 = ((_e5790 * 36u) + _e59);
                                                    let _e5810 = storage_0_4_[(_e5805 + 12u)];
                                                    let _e5816 = storage_0_4_[(_e5805 + 13u)];
                                                    let _e5822 = storage_0_4_[(_e5805 + 14u)];
                                                    let _e5826 = ((_e5785 * 36u) + _e59);
                                                    let _e5831 = storage_0_4_[(_e5826 + 12u)];
                                                    let _e5832 = bitcast<f32>(_e5831);
                                                    let _e5837 = storage_0_4_[(_e5826 + 13u)];
                                                    let _e5838 = bitcast<f32>(_e5837);
                                                    let _e5843 = storage_0_4_[(_e5826 + 14u)];
                                                    let _e5844 = bitcast<f32>(_e5843);
                                                    let _e5845 = (bitcast<f32>(_e5810) - _e5832);
                                                    let _e5846 = (bitcast<f32>(_e5816) - _e5838);
                                                    let _e5847 = (bitcast<f32>(_e5822) - _e5844);
                                                    to_tip[0u] = bitcast<u32>(_e5845);
                                                    to_tip[(0u + 1u)] = bitcast<u32>(_e5846);
                                                    to_tip[(0u + 2u)] = bitcast<u32>(_e5847);
                                                    let _e5857 = (bitcast<f32>(_e5793) - _e5832);
                                                    let _e5858 = (bitcast<f32>(_e5797) - _e5838);
                                                    let _e5859 = (bitcast<f32>(_e5801) - _e5844);
                                                    to_target[0u] = bitcast<u32>(_e5857);
                                                    to_target[(0u + 1u)] = bitcast<u32>(_e5858);
                                                    to_target[(0u + 2u)] = bitcast<u32>(_e5859);
                                                    if ((!((abs(_e5845) <= 3.4028235e38f)) | !((abs(_e5846) <= 3.4028235e38f))) | !((abs(_e5847) <= 3.4028235e38f))) {
                                                        _0_u002e_sroa_u002e_0_u002e_1_ = _e5783;
                                                    } else {
                                                        if (dot(vec3<f32>(_e5845, _e5846, _e5847), vec3<f32>(_e5845, _e5846, _e5847)) > 0.000000000001f) {
                                                            if ((!((abs(_e5857) <= 3.4028235e38f)) | !((abs(_e5858) <= 3.4028235e38f))) | !((abs(_e5859) <= 3.4028235e38f))) {
                                                                _0_u002e_sroa_u002e_0_u002e_1_ = _e5783;
                                                            } else {
                                                                if (dot(vec3<f32>(_e5857, _e5858, _e5859), vec3<f32>(_e5857, _e5858, _e5859)) > 0.000000000001f) {
                                                                    let _e5914 = to_tip[0u];
                                                                    let _e5915 = bitcast<f32>(_e5914);
                                                                    let _e5920 = to_tip[(0u + 1u)];
                                                                    let _e5921 = bitcast<f32>(_e5920);
                                                                    let _e5926 = to_tip[(0u + 2u)];
                                                                    let _e5927 = bitcast<f32>(_e5926);
                                                                    let _e5931 = (1f / length(vec3<f32>(_e5915, _e5921, _e5927)));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[0u] = bitcast<u32>((_e5915 * _e5931));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[(0u + 1u)] = bitcast<u32>((_e5921 * _e5931));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[(0u + 2u)] = bitcast<u32>((_e5927 * _e5931));
                                                                    let _e5950 = to_target[0u];
                                                                    let _e5951 = bitcast<f32>(_e5950);
                                                                    let _e5956 = to_target[(0u + 1u)];
                                                                    let _e5957 = bitcast<f32>(_e5956);
                                                                    let _e5962 = to_target[(0u + 2u)];
                                                                    let _e5963 = bitcast<f32>(_e5962);
                                                                    let _e5967 = (1f / length(vec3<f32>(_e5951, _e5957, _e5963)));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[0u] = bitcast<u32>((_e5951 * _e5967));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[(0u + 1u)] = bitcast<u32>((_e5957 * _e5967));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[(0u + 2u)] = bitcast<u32>((_e5963 * _e5967));
                                                                    let _e5986 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[0u];
                                                                    let _e5987 = bitcast<f32>(_e5986);
                                                                    let _e5992 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[(0u + 1u)];
                                                                    let _e5993 = bitcast<f32>(_e5992);
                                                                    let _e5998 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[(0u + 2u)];
                                                                    let _e5999 = bitcast<f32>(_e5998);
                                                                    let _e6002 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[0u];
                                                                    let _e6003 = bitcast<f32>(_e6002);
                                                                    let _e6008 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[(0u + 1u)];
                                                                    let _e6009 = bitcast<f32>(_e6008);
                                                                    let _e6014 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[(0u + 2u)];
                                                                    let _e6015 = bitcast<f32>(_e6014);
                                                                    let _e6018 = dot(vec3<f32>(_e5987, _e5993, _e5999), vec3<f32>(_e6003, _e6009, _e6015));
                                                                    if (_e6018 > 0.99999976f) {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    } else {
                                                                        if (_e6018 < -0.99999976f) {
                                                                            let _e6053 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e5999) & 2147483648u)));
                                                                            let _e6056 = (-1f / (_e5999 + _e6053));
                                                                            let _e6064 = sin(1.5707964f);
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e6064 * -(_e5993));
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e6053 + ((_e5993 * _e5993) * _e6056)) * _e6064);
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e5987 * _e5993) * _e6056) * _e6064);
                                                                        } else {
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e6018 + 1f);
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5987, _e5993, _e5999), vec3<f32>(_e6003, _e6009, _e6015)).z;
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5987, _e5993, _e5999), vec3<f32>(_e6003, _e6009, _e6015)).y;
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5987, _e5993, _e5999), vec3<f32>(_e6003, _e6009, _e6015)).x;
                                                                        }
                                                                    }
                                                                    let _e6079 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6081 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6083 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6085 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6095 = (1f / sqrt(((_e6079 * _e6079) + ((_e6081 * _e6081) + ((_e6083 * _e6083) + (_e6085 * _e6085))))));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[0u] = bitcast<u32>((_e6085 * _e6095));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 1u)] = bitcast<u32>((_e6083 * _e6095));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 2u)] = bitcast<u32>((_e6081 * _e6095));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 3u)] = bitcast<u32>((_e6079 * _e6095));
                                                                    let _e6123 = storage_0_2_[((_e5785 * 20u) + _e54)];
                                                                    if (_e6123 < _e5785) {
                                                                        let _e6127 = ((_e6123 * 36u) + _e59);
                                                                        let _e6132 = storage_0_4_[(_e6127 + 16u)];
                                                                        let _e6138 = storage_0_4_[(_e6127 + 17u)];
                                                                        let _e6144 = storage_0_4_[(_e6127 + 18u)];
                                                                        let _e6150 = storage_0_4_[(_e6127 + 19u)];
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6150);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6144);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6138);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6132);
                                                                    } else {
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    }
                                                                    let _e6165 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6167 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6169 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6171 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6178 = ((_e6165 * _e6165) + ((_e6167 * _e6167) + ((_e6169 * _e6169) + (_e6171 * _e6171))));
                                                                    let _e6180 = (-(_e6171) / _e6178);
                                                                    let _e6182 = (-(_e6169) / _e6178);
                                                                    let _e6184 = (-(_e6167) / _e6178);
                                                                    let _e6185 = (_e6165 / _e6178);
                                                                    let _e6188 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[0u];
                                                                    let _e6189 = bitcast<f32>(_e6188);
                                                                    let _e6194 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 1u)];
                                                                    let _e6195 = bitcast<f32>(_e6194);
                                                                    let _e6200 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 2u)];
                                                                    let _e6201 = bitcast<f32>(_e6200);
                                                                    let _e6206 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 3u)];
                                                                    let _e6207 = bitcast<f32>(_e6206);
                                                                    let _e6214 = (((_e6201 * _e6182) + ((_e6189 * _e6185) + (_e6207 * _e6180))) - (_e6195 * _e6184));
                                                                    let _e6221 = ((_e6189 * _e6184) + ((_e6207 * _e6182) + ((_e6195 * _e6185) - (_e6201 * _e6180))));
                                                                    let _e6228 = ((_e6207 * _e6184) + (((_e6195 * _e6180) + (_e6201 * _e6185)) - (_e6189 * _e6182)));
                                                                    let _e6235 = ((((_e6207 * _e6185) - (_e6189 * _e6180)) - (_e6195 * _e6182)) - (_e6201 * _e6184));
                                                                    let _e6238 = ((_e5785 * 36u) + _e59);
                                                                    let _e6243 = storage_0_4_[(_e6238 + 16u)];
                                                                    let _e6244 = bitcast<f32>(_e6243);
                                                                    let _e6249 = storage_0_4_[(_e6238 + 17u)];
                                                                    let _e6250 = bitcast<f32>(_e6249);
                                                                    let _e6255 = storage_0_4_[(_e6238 + 18u)];
                                                                    let _e6256 = bitcast<f32>(_e6255);
                                                                    let _e6261 = storage_0_4_[(_e6238 + 19u)];
                                                                    let _e6262 = bitcast<f32>(_e6261);
                                                                    solved[0u] = bitcast<u32>((((_e6221 * _e6256) + ((_e6235 * _e6244) + (_e6214 * _e6262))) - (_e6228 * _e6250)));
                                                                    solved[(0u + 1u)] = bitcast<u32>(((_e6228 * _e6244) + ((_e6221 * _e6262) + ((_e6235 * _e6250) - (_e6214 * _e6256)))));
                                                                    solved[(0u + 2u)] = bitcast<u32>(((_e6228 * _e6262) + (((_e6214 * _e6250) + (_e6235 * _e6256)) - (_e6221 * _e6244))));
                                                                    solved[(0u + 3u)] = bitcast<u32>(((((_e6235 * _e6262) - (_e6214 * _e6244)) - (_e6221 * _e6250)) - (_e6228 * _e6256)));
                                                                    let _e6310 = (_e5826 + 4u);
                                                                    let _e6313 = storage_0_4_[_e6310];
                                                                    let _e6316 = (_e5826 + 5u);
                                                                    let _e6319 = storage_0_4_[_e6316];
                                                                    let _e6321 = (_e5826 + 6u);
                                                                    let _e6324 = storage_0_4_[_e6321];
                                                                    let _e6327 = (_e5826 + 7u);
                                                                    let _e6330 = storage_0_4_[_e6327];
                                                                    let _e6334 = solved[0u];
                                                                    let _e6335 = bitcast<f32>(_e6334);
                                                                    let _e6338 = solved[(0u + 1u)];
                                                                    let _e6339 = bitcast<f32>(_e6338);
                                                                    let _e6342 = solved[(0u + 2u)];
                                                                    let _e6343 = bitcast<f32>(_e6342);
                                                                    let _e6346 = solved[(0u + 3u)];
                                                                    let _e6347 = bitcast<f32>(_e6346);
                                                                    if !((abs((_e6335 - bitcast<f32>(_e6313))) <= 0.000001f)) {
                                                                        storage_0_4_[_e6310] = bitcast<u32>(_e6335);
                                                                        storage_0_4_[_e6316] = bitcast<u32>(_e6339);
                                                                        storage_0_4_[_e6321] = bitcast<u32>(_e6343);
                                                                        storage_0_4_[_e6327] = bitcast<u32>(_e6347);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                                                        _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                    } else {
                                                                        if !((abs((_e6339 - bitcast<f32>(_e6319))) <= 0.000001f)) {
                                                                            storage_0_4_[_e6310] = bitcast<u32>(_e6335);
                                                                            storage_0_4_[_e6316] = bitcast<u32>(_e6339);
                                                                            storage_0_4_[_e6321] = bitcast<u32>(_e6343);
                                                                            storage_0_4_[_e6327] = bitcast<u32>(_e6347);
                                                                            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                                                            _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                        } else {
                                                                            if !((abs((_e6343 - bitcast<f32>(_e6324))) <= 0.000001f)) {
                                                                                storage_0_4_[_e6310] = bitcast<u32>(_e6335);
                                                                                storage_0_4_[_e6316] = bitcast<u32>(_e6339);
                                                                                storage_0_4_[_e6321] = bitcast<u32>(_e6343);
                                                                                storage_0_4_[_e6327] = bitcast<u32>(_e6347);
                                                                                _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                                                                _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                            } else {
                                                                                if !((abs((_e6347 - bitcast<f32>(_e6330))) <= 0.000001f)) {
                                                                                    storage_0_4_[_e6310] = bitcast<u32>(_e6335);
                                                                                    storage_0_4_[_e6316] = bitcast<u32>(_e6339);
                                                                                    storage_0_4_[_e6321] = bitcast<u32>(_e6343);
                                                                                    storage_0_4_[_e6327] = bitcast<u32>(_e6347);
                                                                                    _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                                                                    _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                                } else {
                                                                                    _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = _e5783;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    let _e6427 = _0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                                    _0_u002e_sroa_u002e_0_u002e_1_ = _e6427;
                                                                } else {
                                                                    _0_u002e_sroa_u002e_0_u002e_1_ = _e5783;
                                                                }
                                                            }
                                                        } else {
                                                            _0_u002e_sroa_u002e_0_u002e_1_ = _e5783;
                                                        }
                                                    }
                                                    let _e6432 = _0_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e6432;
                                                    let _e6434 = (_e5785 != _e5766);
                                                    if _e6434 {
                                                        let _e6440 = storage_0_2_[((_e5785 * 20u) + _e54)];
                                                        cursor_u002e_sroa_u002e_0_u002e_1_ = _e6440;
                                                    } else {
                                                        cursor_u002e_sroa_u002e_0_u002e_1_ = _e5785;
                                                    }
                                                    let _e6444 = cursor_u002e_sroa_u002e_0_u002e_1_;
                                                    let _e6446 = (_e5787 + 1u);
                                                    if select(false, (_e6446 < _e74), (_e6434 & (_e6444 < _e74))) {
                                                        moved_u002e_sroa_u002e_0_u002e_026_ = _e6432;
                                                        cursor_u002e_sroa_u002e_0_u002e_024_ = _e6444;
                                                        step_u002e_sroa_u002e_0_u002e_022_ = _e6446;
                                                        continue;
                                                    } else {
                                                        break;
                                                    }
                                                }
                                                let _e6458 = out_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                                                moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = (_e6458 | _e5741);
                                            } else {
                                                moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e5741;
                                            }
                                            let _e6463 = moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                                            iteration_u002e_sroa_u002e_0_u002e_1_ = (_e5743 + 1u);
                                            moved_u002e_sroa_u002e_0_u002e_1_ = _e6463;
                                        } else {
                                            iteration_u002e_sroa_u002e_0_u002e_1_ = 8u;
                                            moved_u002e_sroa_u002e_0_u002e_1_ = _e5741;
                                        }
                                        let _e6472 = iteration_u002e_sroa_u002e_0_u002e_1_;
                                        let _e6474 = moved_u002e_sroa_u002e_0_u002e_1_;
                                        out_u002e_moved_u002e_sroa_u002e_0_u002e_1_ = _e6474;
                                        if (_e6472 < 8u) {
                                            moved_u002e_sroa_u002e_0_ = _e6474;
                                            iteration_u002e_sroa_u002e_0_ = _e6472;
                                            continue;
                                        } else {
                                            break;
                                        }
                                    }
                                    let _e6481 = out_u002e_moved_u002e_sroa_u002e_0_u002e_1_;
                                    if ((_e5586 < 1f) & (_e6481 != 0u)) {
                                        let _e6489 = storage_0_2_[_e5630];
                                        if (_e6489 < _e74) {
                                            cursor_u002e_sroa_u002e_0_ = _e6489;
                                            step_u002e_sroa_u002e_0_ = 0u;
                                            loop {
                                                let _e6495 = cursor_u002e_sroa_u002e_0_;
                                                let _e6497 = step_u002e_sroa_u002e_0_;
                                                let _e6500 = ((_e6495 * 36u) + _e59);
                                                let _e6505 = storage_0_4_[(_e6500 + 20u)];
                                                let _e6510 = storage_0_4_[(_e6500 + 21u)];
                                                let _e6515 = storage_0_4_[(_e6500 + 22u)];
                                                let _e6520 = storage_0_4_[(_e6500 + 23u)];
                                                original[0u] = _e6505;
                                                original[(0u + 1u)] = _e6510;
                                                original[(0u + 2u)] = _e6515;
                                                original[(0u + 3u)] = _e6520;
                                                let _e6530 = (_e6500 + 4u);
                                                let _e6533 = storage_0_4_[_e6530];
                                                let _e6535 = (_e6500 + 5u);
                                                let _e6538 = storage_0_4_[_e6535];
                                                let _e6540 = (_e6500 + 6u);
                                                let _e6543 = storage_0_4_[_e6540];
                                                let _e6545 = (_e6500 + 7u);
                                                let _e6548 = storage_0_4_[_e6545];
                                                current[0u] = _e6533;
                                                current[(0u + 1u)] = _e6538;
                                                current[(0u + 2u)] = _e6543;
                                                current[(0u + 3u)] = _e6548;
                                                let _e6559 = original[0u];
                                                let _e6560 = bitcast<f32>(_e6559);
                                                let _e6563 = current[0u];
                                                let _e6564 = bitcast<f32>(_e6563);
                                                let _e6570 = original[(0u + 1u)];
                                                let _e6571 = bitcast<f32>(_e6570);
                                                let _e6576 = current[(0u + 1u)];
                                                let _e6577 = bitcast<f32>(_e6576);
                                                let _e6584 = original[(0u + 2u)];
                                                let _e6585 = bitcast<f32>(_e6584);
                                                let _e6590 = current[(0u + 2u)];
                                                let _e6591 = bitcast<f32>(_e6590);
                                                let _e6598 = original[(0u + 3u)];
                                                let _e6599 = bitcast<f32>(_e6598);
                                                let _e6604 = current[(0u + 3u)];
                                                let _e6605 = bitcast<f32>(_e6604);
                                                let _e6607 = ((((_e6560 * _e6564) + (_e6571 * _e6577)) + (_e6585 * _e6591)) + (_e6599 * _e6605));
                                                if (_e6607 < 0f) {
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e6605);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e6591);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e6577);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e6564);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e6607);
                                                } else {
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e6605;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e6591;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e6577;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e6564;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e6607;
                                                }
                                                let _e6626 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6628 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6630 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6632 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6634 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                if (_e6634 > 0.9999999f) {
                                                    let _e6638 = (1f - _e5586);
                                                    let _e6641 = ((_e6638 * _e6560) + (_e5586 * _e6632));
                                                    let _e6644 = ((_e6638 * _e6571) + (_e5586 * _e6630));
                                                    let _e6647 = ((_e6638 * _e6585) + (_e5586 * _e6628));
                                                    let _e6650 = ((_e6638 * _e6599) + (_e5586 * _e6626));
                                                    let _e6660 = (1f / sqrt(((_e6650 * _e6650) + ((_e6647 * _e6647) + ((_e6644 * _e6644) + (_e6641 * _e6641))))));
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e6650 * _e6660);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e6647 * _e6660);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e6644 * _e6660);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e6641 * _e6660);
                                                } else {
                                                    let _e6675 = select(_e6634, -(_e6634), (_e6634 < 0f));
                                                    let _e6677 = (1f - _e6675);
                                                    let _e6705 = (((_e6675 * ((_e6675 * ((_e6675 * ((_e6675 * ((_e6675 * ((_e6675 * (0.00667009f - (_e6675 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e6677, 0f, (_e6677 < 0f))));
                                                    let _e6708 = select(_e6705, (3.1415927f - _e6705), !((_e6634 >= 0f)));
                                                    let _e6712 = sin(((1f - _e5586) * _e6708));
                                                    let _e6714 = sin((_e5586 * _e6708));
                                                    let _e6717 = (1f / sin(_e6708));
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e6599 * _e6712) + (_e6626 * _e6714)) * _e6717);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e6585 * _e6712) + (_e6628 * _e6714)) * _e6717);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e6571 * _e6712) + (_e6630 * _e6714)) * _e6717);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e6560 * _e6712) + (_e6632 * _e6714)) * _e6717);
                                                }
                                                let _e6739 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6741 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6743 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6745 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                _68_[0u] = bitcast<u32>(_e6745);
                                                _68_[(0u + 1u)] = bitcast<u32>(_e6743);
                                                _68_[(0u + 2u)] = bitcast<u32>(_e6741);
                                                _68_[(0u + 3u)] = bitcast<u32>(_e6739);
                                                let _e6766 = _68_[0u];
                                                storage_0_4_[_e6530] = _e6766;
                                                let _e6771 = _68_[(0u + 1u)];
                                                storage_0_4_[_e6535] = _e6771;
                                                let _e6776 = _68_[(0u + 2u)];
                                                storage_0_4_[_e6540] = _e6776;
                                                let _e6781 = _68_[(0u + 3u)];
                                                storage_0_4_[_e6545] = _e6781;
                                                let _e6784 = (_e6495 != _e5575);
                                                if _e6784 {
                                                    let _e6790 = storage_0_2_[((_e6495 * 20u) + _e54)];
                                                    cursor_u002e_sroa_u002e_0_u002e_1_1 = _e6790;
                                                } else {
                                                    cursor_u002e_sroa_u002e_0_u002e_1_1 = _e6495;
                                                }
                                                let _e6794 = cursor_u002e_sroa_u002e_0_u002e_1_1;
                                                let _e6796 = (_e6497 + 1u);
                                                if select(false, (_e6796 < _e74), (_e6784 & (_e6794 < _e74))) {
                                                    cursor_u002e_sroa_u002e_0_ = _e6794;
                                                    step_u002e_sroa_u002e_0_ = _e6796;
                                                    continue;
                                                } else {
                                                    exit_id = 1u;
                                                    break;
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
                }
            }
            let _e6809 = (_e2266 + 1u);
            if (_e6809 == _e69) {
                break;
            } else {
                index_u002e_sroa_u002e_0_u002e_047_ = _e6809;
                continue;
            }
        }
    }
    let _e6824 = storage_0_0_[_e44];
    let _e6829 = storage_0_0_[(_e44 | 1u)];
    let _e6834 = storage_0_0_[(_e44 | 2u)];
    let _e6839 = storage_0_0_[(_e44 | 3u)];
    let _e6844 = storage_0_0_[(_e44 | 4u)];
    let _e6849 = storage_0_0_[(_e44 | 5u)];
    let _e6854 = storage_0_0_[(_e44 | 6u)];
    let _e6859 = storage_0_0_[(_e44 | 7u)];
    let _e6864 = storage_0_0_[(_e44 | 8u)];
    let _e6869 = storage_0_0_[(_e44 | 9u)];
    let _e6874 = storage_0_0_[(_e44 | 10u)];
    let _e6879 = storage_0_0_[(_e44 | 11u)];
    let _e6884 = storage_0_0_[(_e44 | 12u)];
    let _e6889 = storage_0_0_[(_e44 | 13u)];
    let _e6894 = storage_0_0_[(_e44 | 14u)];
    let _e6899 = storage_0_0_[(_e44 | 15u)];
    let _e6904 = storage_0_0_[(_e44 | 26u)];
    let _e6909 = storage_0_0_[(_e44 | 27u)];
    if (_e6909 == 0u) {
    } else {
        slot_index_u002e_sroa_u002e_0_ = 0u;
        loop {
            let _e7155 = slot_index_u002e_sroa_u002e_0_;
            let _e7159 = storage_0_6_[(_e7155 + _e6904)];
            let _e7161 = (_e7159 << 12u);
            if _e76 {
            } else {
                joint_u002e_sroa_u002e_0_2 = 0u;
                loop {
                    let _e7165 = joint_u002e_sroa_u002e_0_2;
                    let _e7168 = ((_e7165 * 36u) + _e59);
                    let _e7173 = storage_0_4_[(_e7168 + 8u)];
                    let _e7174 = bitcast<f32>(_e7173);
                    let _e7179 = storage_0_4_[(_e7168 + 9u)];
                    let _e7180 = bitcast<f32>(_e7179);
                    let _e7185 = storage_0_4_[(_e7168 + 10u)];
                    let _e7186 = bitcast<f32>(_e7185);
                    let _e7191 = storage_0_4_[(_e7168 + 4u)];
                    let _e7192 = bitcast<f32>(_e7191);
                    let _e7197 = storage_0_4_[(_e7168 + 5u)];
                    let _e7198 = bitcast<f32>(_e7197);
                    let _e7203 = storage_0_4_[(_e7168 + 6u)];
                    let _e7204 = bitcast<f32>(_e7203);
                    let _e7209 = storage_0_4_[(_e7168 + 7u)];
                    let _e7210 = bitcast<f32>(_e7209);
                    let _e7213 = storage_0_4_[_e7168];
                    let _e7218 = storage_0_4_[(_e7168 + 1u)];
                    let _e7223 = storage_0_4_[(_e7168 + 2u)];
                    let _e7224 = (_e7192 + _e7192);
                    let _e7225 = (_e7198 + _e7198);
                    let _e7226 = (_e7204 + _e7204);
                    let _e7227 = (_e7224 * _e7192);
                    let _e7228 = (_e7225 * _e7192);
                    let _e7229 = (_e7226 * _e7192);
                    let _e7230 = (_e7225 * _e7198);
                    let _e7231 = (_e7226 * _e7198);
                    let _e7232 = (_e7226 * _e7204);
                    let _e7233 = (_e7224 * _e7210);
                    let _e7234 = (_e7225 * _e7210);
                    let _e7235 = (_e7226 * _e7210);
                    local[0u] = bitcast<u32>(((1f - (_e7230 + _e7232)) * _e7174));
                    local[(0u + 1u)] = bitcast<u32>(((_e7228 + _e7235) * _e7174));
                    local[(0u + 2u)] = bitcast<u32>(((_e7229 - _e7234) * _e7174));
                    local[(0u + 3u)] = bitcast<u32>((_e7174 * 0f));
                    local[(0u + 4u)] = bitcast<u32>(((_e7228 - _e7235) * _e7180));
                    local[(0u + 5u)] = bitcast<u32>(((1f - (_e7227 + _e7232)) * _e7180));
                    local[(0u + 6u)] = bitcast<u32>(((_e7231 + _e7233) * _e7180));
                    local[(0u + 7u)] = bitcast<u32>((_e7180 * 0f));
                    local[(0u + 8u)] = bitcast<u32>(((_e7229 + _e7234) * _e7186));
                    local[(0u + 9u)] = bitcast<u32>(((_e7231 - _e7233) * _e7186));
                    local[(0u + 10u)] = bitcast<u32>(((1f - (_e7227 + _e7230)) * _e7186));
                    local[(0u + 11u)] = bitcast<u32>((_e7186 * 0f));
                    local[(0u + 12u)] = _e7213;
                    local[(0u + 13u)] = _e7218;
                    local[(0u + 14u)] = _e7223;
                    local[(0u + 15u)] = bitcast<u32>(1f);
                    let _e7317 = storage_0_2_[((_e7165 * 20u) + _e54)];
                    if (_e7317 < _e7165) {
                        let _e7321 = ((_e7317 << 5u) + _e7161);
                        let _e7324 = storage_0_5_[_e7321];
                        let _e7329 = storage_0_5_[(_e7321 | 1u)];
                        let _e7334 = storage_0_5_[(_e7321 | 2u)];
                        let _e7339 = storage_0_5_[(_e7321 | 3u)];
                        let _e7344 = storage_0_5_[(_e7321 | 4u)];
                        let _e7349 = storage_0_5_[(_e7321 | 5u)];
                        let _e7354 = storage_0_5_[(_e7321 | 6u)];
                        let _e7359 = storage_0_5_[(_e7321 | 7u)];
                        let _e7364 = storage_0_5_[(_e7321 | 8u)];
                        let _e7369 = storage_0_5_[(_e7321 | 9u)];
                        let _e7374 = storage_0_5_[(_e7321 | 10u)];
                        let _e7379 = storage_0_5_[(_e7321 | 11u)];
                        let _e7384 = storage_0_5_[(_e7321 | 12u)];
                        let _e7389 = storage_0_5_[(_e7321 | 13u)];
                        let _e7394 = storage_0_5_[(_e7321 | 14u)];
                        let _e7399 = storage_0_5_[(_e7321 | 15u)];
                        _32_[0u] = _e7324;
                        _32_[(0u + 1u)] = _e7329;
                        _32_[(0u + 2u)] = _e7334;
                        _32_[(0u + 3u)] = _e7339;
                        _32_[(0u + 4u)] = _e7344;
                        _32_[(0u + 5u)] = _e7349;
                        _32_[(0u + 6u)] = _e7354;
                        _32_[(0u + 7u)] = _e7359;
                        _32_[(0u + 8u)] = _e7364;
                        _32_[(0u + 9u)] = _e7369;
                        _32_[(0u + 10u)] = _e7374;
                        _32_[(0u + 11u)] = _e7379;
                        _32_[(0u + 12u)] = _e7384;
                        _32_[(0u + 13u)] = _e7389;
                        _32_[(0u + 14u)] = _e7394;
                        _32_[(0u + 15u)] = _e7399;
                        let _e7434 = _32_[0u];
                        let _e7435 = bitcast<f32>(_e7434);
                        let _e7440 = _32_[(0u + 1u)];
                        let _e7441 = bitcast<f32>(_e7440);
                        let _e7446 = _32_[(0u + 2u)];
                        let _e7447 = bitcast<f32>(_e7446);
                        let _e7452 = _32_[(0u + 3u)];
                        let _e7453 = bitcast<f32>(_e7452);
                        let _e7458 = _32_[(0u + 4u)];
                        let _e7459 = bitcast<f32>(_e7458);
                        let _e7464 = _32_[(0u + 5u)];
                        let _e7465 = bitcast<f32>(_e7464);
                        let _e7470 = _32_[(0u + 6u)];
                        let _e7471 = bitcast<f32>(_e7470);
                        let _e7476 = _32_[(0u + 7u)];
                        let _e7477 = bitcast<f32>(_e7476);
                        let _e7482 = _32_[(0u + 8u)];
                        let _e7483 = bitcast<f32>(_e7482);
                        let _e7488 = _32_[(0u + 9u)];
                        let _e7489 = bitcast<f32>(_e7488);
                        let _e7494 = _32_[(0u + 10u)];
                        let _e7495 = bitcast<f32>(_e7494);
                        let _e7500 = _32_[(0u + 11u)];
                        let _e7501 = bitcast<f32>(_e7500);
                        let _e7506 = _32_[(0u + 12u)];
                        let _e7507 = bitcast<f32>(_e7506);
                        let _e7512 = _32_[(0u + 13u)];
                        let _e7513 = bitcast<f32>(_e7512);
                        let _e7518 = _32_[(0u + 14u)];
                        let _e7519 = bitcast<f32>(_e7518);
                        let _e7524 = _32_[(0u + 15u)];
                        let _e7525 = bitcast<f32>(_e7524);
                        let _e7528 = local[0u];
                        let _e7529 = bitcast<f32>(_e7528);
                        let _e7535 = local[(0u + 1u)];
                        let _e7536 = bitcast<f32>(_e7535);
                        let _e7543 = local[(0u + 2u)];
                        let _e7544 = bitcast<f32>(_e7543);
                        let _e7551 = local[(0u + 3u)];
                        let _e7552 = bitcast<f32>(_e7551);
                        let _e7580 = local[(0u + 4u)];
                        let _e7581 = bitcast<f32>(_e7580);
                        let _e7586 = local[(0u + 5u)];
                        let _e7587 = bitcast<f32>(_e7586);
                        let _e7592 = local[(0u + 6u)];
                        let _e7593 = bitcast<f32>(_e7592);
                        let _e7598 = local[(0u + 7u)];
                        let _e7599 = bitcast<f32>(_e7598);
                        let _e7632 = local[(0u + 8u)];
                        let _e7633 = bitcast<f32>(_e7632);
                        let _e7638 = local[(0u + 9u)];
                        let _e7639 = bitcast<f32>(_e7638);
                        let _e7644 = local[(0u + 10u)];
                        let _e7645 = bitcast<f32>(_e7644);
                        let _e7650 = local[(0u + 11u)];
                        let _e7651 = bitcast<f32>(_e7650);
                        let _e7684 = local[(0u + 12u)];
                        let _e7685 = bitcast<f32>(_e7684);
                        let _e7690 = local[(0u + 13u)];
                        let _e7691 = bitcast<f32>(_e7690);
                        let _e7696 = local[(0u + 14u)];
                        let _e7697 = bitcast<f32>(_e7696);
                        let _e7702 = local[(0u + 15u)];
                        let _e7703 = bitcast<f32>(_e7702);
                        model[0u] = bitcast<u32>(((((_e7435 * _e7529) + (_e7459 * _e7536)) + (_e7483 * _e7544)) + (_e7507 * _e7552)));
                        model[(0u + 1u)] = bitcast<u32>(((((_e7441 * _e7529) + (_e7465 * _e7536)) + (_e7489 * _e7544)) + (_e7513 * _e7552)));
                        model[(0u + 2u)] = bitcast<u32>(((((_e7447 * _e7529) + (_e7471 * _e7536)) + (_e7495 * _e7544)) + (_e7519 * _e7552)));
                        model[(0u + 3u)] = bitcast<u32>(((((_e7453 * _e7529) + (_e7477 * _e7536)) + (_e7501 * _e7544)) + (_e7525 * _e7552)));
                        model[(0u + 4u)] = bitcast<u32>(((((_e7435 * _e7581) + (_e7459 * _e7587)) + (_e7483 * _e7593)) + (_e7507 * _e7599)));
                        model[(0u + 5u)] = bitcast<u32>(((((_e7441 * _e7581) + (_e7465 * _e7587)) + (_e7489 * _e7593)) + (_e7513 * _e7599)));
                        model[(0u + 6u)] = bitcast<u32>(((((_e7447 * _e7581) + (_e7471 * _e7587)) + (_e7495 * _e7593)) + (_e7519 * _e7599)));
                        model[(0u + 7u)] = bitcast<u32>(((((_e7453 * _e7581) + (_e7477 * _e7587)) + (_e7501 * _e7593)) + (_e7525 * _e7599)));
                        model[(0u + 8u)] = bitcast<u32>(((((_e7435 * _e7633) + (_e7459 * _e7639)) + (_e7483 * _e7645)) + (_e7507 * _e7651)));
                        model[(0u + 9u)] = bitcast<u32>(((((_e7441 * _e7633) + (_e7465 * _e7639)) + (_e7489 * _e7645)) + (_e7513 * _e7651)));
                        model[(0u + 10u)] = bitcast<u32>(((((_e7447 * _e7633) + (_e7471 * _e7639)) + (_e7495 * _e7645)) + (_e7519 * _e7651)));
                        model[(0u + 11u)] = bitcast<u32>(((((_e7453 * _e7633) + (_e7477 * _e7639)) + (_e7501 * _e7645)) + (_e7525 * _e7651)));
                        model[(0u + 12u)] = bitcast<u32>(((((_e7435 * _e7685) + (_e7459 * _e7691)) + (_e7483 * _e7697)) + (_e7507 * _e7703)));
                        model[(0u + 13u)] = bitcast<u32>(((((_e7441 * _e7685) + (_e7465 * _e7691)) + (_e7489 * _e7697)) + (_e7513 * _e7703)));
                        model[(0u + 14u)] = bitcast<u32>(((((_e7447 * _e7685) + (_e7471 * _e7691)) + (_e7495 * _e7697)) + (_e7519 * _e7703)));
                        model[(0u + 15u)] = bitcast<u32>(((((_e7453 * _e7685) + (_e7477 * _e7691)) + (_e7501 * _e7697)) + (_e7525 * _e7703)));
                    } else {
                        unnamed[0u] = _e6824;
                        unnamed[(0u + 1u)] = _e6829;
                        unnamed[(0u + 2u)] = _e6834;
                        unnamed[(0u + 3u)] = _e6839;
                        unnamed[(0u + 4u)] = _e6844;
                        unnamed[(0u + 5u)] = _e6849;
                        unnamed[(0u + 6u)] = _e6854;
                        unnamed[(0u + 7u)] = _e6859;
                        unnamed[(0u + 8u)] = _e6864;
                        unnamed[(0u + 9u)] = _e6869;
                        unnamed[(0u + 10u)] = _e6874;
                        unnamed[(0u + 11u)] = _e6879;
                        unnamed[(0u + 12u)] = _e6884;
                        unnamed[(0u + 13u)] = _e6889;
                        unnamed[(0u + 14u)] = _e6894;
                        unnamed[(0u + 15u)] = _e6899;
                        let _e7844 = unnamed[0u];
                        let _e7845 = bitcast<f32>(_e7844);
                        let _e7850 = unnamed[(0u + 1u)];
                        let _e7851 = bitcast<f32>(_e7850);
                        let _e7856 = unnamed[(0u + 2u)];
                        let _e7857 = bitcast<f32>(_e7856);
                        let _e7862 = unnamed[(0u + 3u)];
                        let _e7863 = bitcast<f32>(_e7862);
                        let _e7868 = unnamed[(0u + 4u)];
                        let _e7869 = bitcast<f32>(_e7868);
                        let _e7874 = unnamed[(0u + 5u)];
                        let _e7875 = bitcast<f32>(_e7874);
                        let _e7880 = unnamed[(0u + 6u)];
                        let _e7881 = bitcast<f32>(_e7880);
                        let _e7886 = unnamed[(0u + 7u)];
                        let _e7887 = bitcast<f32>(_e7886);
                        let _e7892 = unnamed[(0u + 8u)];
                        let _e7893 = bitcast<f32>(_e7892);
                        let _e7898 = unnamed[(0u + 9u)];
                        let _e7899 = bitcast<f32>(_e7898);
                        let _e7904 = unnamed[(0u + 10u)];
                        let _e7905 = bitcast<f32>(_e7904);
                        let _e7910 = unnamed[(0u + 11u)];
                        let _e7911 = bitcast<f32>(_e7910);
                        let _e7916 = unnamed[(0u + 12u)];
                        let _e7917 = bitcast<f32>(_e7916);
                        let _e7922 = unnamed[(0u + 13u)];
                        let _e7923 = bitcast<f32>(_e7922);
                        let _e7928 = unnamed[(0u + 14u)];
                        let _e7929 = bitcast<f32>(_e7928);
                        let _e7934 = unnamed[(0u + 15u)];
                        let _e7935 = bitcast<f32>(_e7934);
                        let _e7938 = local[0u];
                        let _e7939 = bitcast<f32>(_e7938);
                        let _e7945 = local[(0u + 1u)];
                        let _e7946 = bitcast<f32>(_e7945);
                        let _e7953 = local[(0u + 2u)];
                        let _e7954 = bitcast<f32>(_e7953);
                        let _e7961 = local[(0u + 3u)];
                        let _e7962 = bitcast<f32>(_e7961);
                        let _e7990 = local[(0u + 4u)];
                        let _e7991 = bitcast<f32>(_e7990);
                        let _e7996 = local[(0u + 5u)];
                        let _e7997 = bitcast<f32>(_e7996);
                        let _e8002 = local[(0u + 6u)];
                        let _e8003 = bitcast<f32>(_e8002);
                        let _e8008 = local[(0u + 7u)];
                        let _e8009 = bitcast<f32>(_e8008);
                        let _e8042 = local[(0u + 8u)];
                        let _e8043 = bitcast<f32>(_e8042);
                        let _e8048 = local[(0u + 9u)];
                        let _e8049 = bitcast<f32>(_e8048);
                        let _e8054 = local[(0u + 10u)];
                        let _e8055 = bitcast<f32>(_e8054);
                        let _e8060 = local[(0u + 11u)];
                        let _e8061 = bitcast<f32>(_e8060);
                        let _e8094 = local[(0u + 12u)];
                        let _e8095 = bitcast<f32>(_e8094);
                        let _e8100 = local[(0u + 13u)];
                        let _e8101 = bitcast<f32>(_e8100);
                        let _e8106 = local[(0u + 14u)];
                        let _e8107 = bitcast<f32>(_e8106);
                        let _e8112 = local[(0u + 15u)];
                        let _e8113 = bitcast<f32>(_e8112);
                        model[0u] = bitcast<u32>(((((_e7845 * _e7939) + (_e7869 * _e7946)) + (_e7893 * _e7954)) + (_e7917 * _e7962)));
                        model[(0u + 1u)] = bitcast<u32>(((((_e7851 * _e7939) + (_e7875 * _e7946)) + (_e7899 * _e7954)) + (_e7923 * _e7962)));
                        model[(0u + 2u)] = bitcast<u32>(((((_e7857 * _e7939) + (_e7881 * _e7946)) + (_e7905 * _e7954)) + (_e7929 * _e7962)));
                        model[(0u + 3u)] = bitcast<u32>(((((_e7863 * _e7939) + (_e7887 * _e7946)) + (_e7911 * _e7954)) + (_e7935 * _e7962)));
                        model[(0u + 4u)] = bitcast<u32>(((((_e7845 * _e7991) + (_e7869 * _e7997)) + (_e7893 * _e8003)) + (_e7917 * _e8009)));
                        model[(0u + 5u)] = bitcast<u32>(((((_e7851 * _e7991) + (_e7875 * _e7997)) + (_e7899 * _e8003)) + (_e7923 * _e8009)));
                        model[(0u + 6u)] = bitcast<u32>(((((_e7857 * _e7991) + (_e7881 * _e7997)) + (_e7905 * _e8003)) + (_e7929 * _e8009)));
                        model[(0u + 7u)] = bitcast<u32>(((((_e7863 * _e7991) + (_e7887 * _e7997)) + (_e7911 * _e8003)) + (_e7935 * _e8009)));
                        model[(0u + 8u)] = bitcast<u32>(((((_e7845 * _e8043) + (_e7869 * _e8049)) + (_e7893 * _e8055)) + (_e7917 * _e8061)));
                        model[(0u + 9u)] = bitcast<u32>(((((_e7851 * _e8043) + (_e7875 * _e8049)) + (_e7899 * _e8055)) + (_e7923 * _e8061)));
                        model[(0u + 10u)] = bitcast<u32>(((((_e7857 * _e8043) + (_e7881 * _e8049)) + (_e7905 * _e8055)) + (_e7929 * _e8061)));
                        model[(0u + 11u)] = bitcast<u32>(((((_e7863 * _e8043) + (_e7887 * _e8049)) + (_e7911 * _e8055)) + (_e7935 * _e8061)));
                        model[(0u + 12u)] = bitcast<u32>(((((_e7845 * _e8095) + (_e7869 * _e8101)) + (_e7893 * _e8107)) + (_e7917 * _e8113)));
                        model[(0u + 13u)] = bitcast<u32>(((((_e7851 * _e8095) + (_e7875 * _e8101)) + (_e7899 * _e8107)) + (_e7923 * _e8113)));
                        model[(0u + 14u)] = bitcast<u32>(((((_e7857 * _e8095) + (_e7881 * _e8101)) + (_e7905 * _e8107)) + (_e7929 * _e8113)));
                        model[(0u + 15u)] = bitcast<u32>(((((_e7863 * _e8095) + (_e7887 * _e8101)) + (_e7911 * _e8107)) + (_e7935 * _e8113)));
                    }
                    let _e8222 = model[(0u + 3u)];
                    let _e8225 = model[(0u + 2u)];
                    let _e8228 = model[(0u + 1u)];
                    let _e8231 = model[0u];
                    let _e8234 = model[(0u + 15u)];
                    let _e8237 = model[(0u + 14u)];
                    let _e8240 = model[(0u + 13u)];
                    let _e8243 = model[(0u + 12u)];
                    let _e8246 = model[(0u + 11u)];
                    let _e8249 = model[(0u + 10u)];
                    let _e8252 = model[(0u + 9u)];
                    let _e8255 = model[(0u + 8u)];
                    let _e8258 = model[(0u + 7u)];
                    let _e8261 = model[(0u + 6u)];
                    let _e8264 = model[(0u + 5u)];
                    let _e8267 = model[(0u + 4u)];
                    let _e8270 = ((_e7165 << 5u) + _e7161);
                    storage_0_5_[_e8270] = _e8231;
                    storage_0_5_[(_e8270 | 1u)] = _e8228;
                    storage_0_5_[(_e8270 | 2u)] = _e8225;
                    storage_0_5_[(_e8270 | 3u)] = _e8222;
                    storage_0_5_[(_e8270 | 4u)] = _e8267;
                    storage_0_5_[(_e8270 | 5u)] = _e8264;
                    storage_0_5_[(_e8270 | 6u)] = _e8261;
                    storage_0_5_[(_e8270 | 7u)] = _e8258;
                    storage_0_5_[(_e8270 | 8u)] = _e8255;
                    storage_0_5_[(_e8270 | 9u)] = _e8252;
                    storage_0_5_[(_e8270 | 10u)] = _e8249;
                    storage_0_5_[(_e8270 | 11u)] = _e8246;
                    storage_0_5_[(_e8270 | 12u)] = _e8243;
                    storage_0_5_[(_e8270 | 13u)] = _e8240;
                    storage_0_5_[(_e8270 | 14u)] = _e8237;
                    storage_0_5_[(_e8270 | 15u)] = _e8234;
                    let _e8334 = (_e7165 + 1u);
                    if (_e8334 == _e74) {
                        joint_u002e_sroa_u002e_0_1 = 0u;
                        break;
                    } else {
                        joint_u002e_sroa_u002e_0_2 = _e8334;
                        continue;
                    }
                }
                loop {
                    let _e8356 = joint_u002e_sroa_u002e_0_1;
                    let _e8359 = ((_e8356 << 5u) + _e7161);
                    let _e8362 = storage_0_5_[_e8359];
                    let _e8364 = (_e8359 | 1u);
                    let _e8367 = storage_0_5_[_e8364];
                    let _e8369 = (_e8359 | 2u);
                    let _e8372 = storage_0_5_[_e8369];
                    let _e8374 = (_e8359 | 3u);
                    let _e8377 = storage_0_5_[_e8374];
                    let _e8379 = (_e8359 | 4u);
                    let _e8382 = storage_0_5_[_e8379];
                    let _e8384 = (_e8359 | 5u);
                    let _e8387 = storage_0_5_[_e8384];
                    let _e8389 = (_e8359 | 6u);
                    let _e8392 = storage_0_5_[_e8389];
                    let _e8394 = (_e8359 | 7u);
                    let _e8397 = storage_0_5_[_e8394];
                    let _e8399 = (_e8359 | 8u);
                    let _e8402 = storage_0_5_[_e8399];
                    let _e8404 = (_e8359 | 9u);
                    let _e8407 = storage_0_5_[_e8404];
                    let _e8409 = (_e8359 | 10u);
                    let _e8412 = storage_0_5_[_e8409];
                    let _e8414 = (_e8359 | 11u);
                    let _e8417 = storage_0_5_[_e8414];
                    let _e8419 = (_e8359 | 12u);
                    let _e8422 = storage_0_5_[_e8419];
                    let _e8424 = (_e8359 | 13u);
                    let _e8427 = storage_0_5_[_e8424];
                    let _e8429 = (_e8359 | 14u);
                    let _e8432 = storage_0_5_[_e8429];
                    let _e8434 = (_e8359 | 15u);
                    let _e8437 = storage_0_5_[_e8434];
                    model1_[0u] = _e8362;
                    model1_[(0u + 1u)] = _e8367;
                    model1_[(0u + 2u)] = _e8372;
                    model1_[(0u + 3u)] = _e8377;
                    model1_[(0u + 4u)] = _e8382;
                    model1_[(0u + 5u)] = _e8387;
                    model1_[(0u + 6u)] = _e8392;
                    model1_[(0u + 7u)] = _e8397;
                    model1_[(0u + 8u)] = _e8402;
                    model1_[(0u + 9u)] = _e8407;
                    model1_[(0u + 10u)] = _e8412;
                    model1_[(0u + 11u)] = _e8417;
                    model1_[(0u + 12u)] = _e8422;
                    model1_[(0u + 13u)] = _e8427;
                    model1_[(0u + 14u)] = _e8432;
                    model1_[(0u + 15u)] = _e8437;
                    let _e8472 = ((_e8356 * 20u) + _e54);
                    let _e8477 = storage_0_2_[(_e8472 + 4u)];
                    let _e8482 = storage_0_2_[(_e8472 + 5u)];
                    let _e8487 = storage_0_2_[(_e8472 + 6u)];
                    let _e8492 = storage_0_2_[(_e8472 + 7u)];
                    let _e8497 = storage_0_2_[(_e8472 + 8u)];
                    let _e8502 = storage_0_2_[(_e8472 + 9u)];
                    let _e8507 = storage_0_2_[(_e8472 + 10u)];
                    let _e8512 = storage_0_2_[(_e8472 + 11u)];
                    let _e8517 = storage_0_2_[(_e8472 + 12u)];
                    let _e8522 = storage_0_2_[(_e8472 + 13u)];
                    let _e8527 = storage_0_2_[(_e8472 + 14u)];
                    let _e8532 = storage_0_2_[(_e8472 + 15u)];
                    let _e8537 = storage_0_2_[(_e8472 + 16u)];
                    let _e8542 = storage_0_2_[(_e8472 + 17u)];
                    let _e8547 = storage_0_2_[(_e8472 + 18u)];
                    let _e8552 = storage_0_2_[(_e8472 + 19u)];
                    inverse_bind[0u] = _e8477;
                    inverse_bind[(0u + 1u)] = _e8482;
                    inverse_bind[(0u + 2u)] = _e8487;
                    inverse_bind[(0u + 3u)] = _e8492;
                    inverse_bind[(0u + 4u)] = _e8497;
                    inverse_bind[(0u + 5u)] = _e8502;
                    inverse_bind[(0u + 6u)] = _e8507;
                    inverse_bind[(0u + 7u)] = _e8512;
                    inverse_bind[(0u + 8u)] = _e8517;
                    inverse_bind[(0u + 9u)] = _e8522;
                    inverse_bind[(0u + 10u)] = _e8527;
                    inverse_bind[(0u + 11u)] = _e8532;
                    inverse_bind[(0u + 12u)] = _e8537;
                    inverse_bind[(0u + 13u)] = _e8542;
                    inverse_bind[(0u + 14u)] = _e8547;
                    inverse_bind[(0u + 15u)] = _e8552;
                    let _e8587 = model1_[0u];
                    let _e8588 = bitcast<f32>(_e8587);
                    let _e8593 = model1_[(0u + 1u)];
                    let _e8594 = bitcast<f32>(_e8593);
                    let _e8599 = model1_[(0u + 2u)];
                    let _e8600 = bitcast<f32>(_e8599);
                    let _e8605 = model1_[(0u + 3u)];
                    let _e8606 = bitcast<f32>(_e8605);
                    let _e8611 = model1_[(0u + 4u)];
                    let _e8612 = bitcast<f32>(_e8611);
                    let _e8617 = model1_[(0u + 5u)];
                    let _e8618 = bitcast<f32>(_e8617);
                    let _e8623 = model1_[(0u + 6u)];
                    let _e8624 = bitcast<f32>(_e8623);
                    let _e8629 = model1_[(0u + 7u)];
                    let _e8630 = bitcast<f32>(_e8629);
                    let _e8635 = model1_[(0u + 8u)];
                    let _e8636 = bitcast<f32>(_e8635);
                    let _e8641 = model1_[(0u + 9u)];
                    let _e8642 = bitcast<f32>(_e8641);
                    let _e8647 = model1_[(0u + 10u)];
                    let _e8648 = bitcast<f32>(_e8647);
                    let _e8653 = model1_[(0u + 11u)];
                    let _e8654 = bitcast<f32>(_e8653);
                    let _e8659 = model1_[(0u + 12u)];
                    let _e8660 = bitcast<f32>(_e8659);
                    let _e8665 = model1_[(0u + 13u)];
                    let _e8666 = bitcast<f32>(_e8665);
                    let _e8671 = model1_[(0u + 14u)];
                    let _e8672 = bitcast<f32>(_e8671);
                    let _e8677 = model1_[(0u + 15u)];
                    let _e8678 = bitcast<f32>(_e8677);
                    let _e8681 = inverse_bind[0u];
                    let _e8682 = bitcast<f32>(_e8681);
                    let _e8688 = inverse_bind[(0u + 1u)];
                    let _e8689 = bitcast<f32>(_e8688);
                    let _e8696 = inverse_bind[(0u + 2u)];
                    let _e8697 = bitcast<f32>(_e8696);
                    let _e8704 = inverse_bind[(0u + 3u)];
                    let _e8705 = bitcast<f32>(_e8704);
                    let _e8733 = inverse_bind[(0u + 4u)];
                    let _e8734 = bitcast<f32>(_e8733);
                    let _e8739 = inverse_bind[(0u + 5u)];
                    let _e8740 = bitcast<f32>(_e8739);
                    let _e8745 = inverse_bind[(0u + 6u)];
                    let _e8746 = bitcast<f32>(_e8745);
                    let _e8751 = inverse_bind[(0u + 7u)];
                    let _e8752 = bitcast<f32>(_e8751);
                    let _e8785 = inverse_bind[(0u + 8u)];
                    let _e8786 = bitcast<f32>(_e8785);
                    let _e8791 = inverse_bind[(0u + 9u)];
                    let _e8792 = bitcast<f32>(_e8791);
                    let _e8797 = inverse_bind[(0u + 10u)];
                    let _e8798 = bitcast<f32>(_e8797);
                    let _e8803 = inverse_bind[(0u + 11u)];
                    let _e8804 = bitcast<f32>(_e8803);
                    let _e8837 = inverse_bind[(0u + 12u)];
                    let _e8838 = bitcast<f32>(_e8837);
                    let _e8843 = inverse_bind[(0u + 13u)];
                    let _e8844 = bitcast<f32>(_e8843);
                    let _e8849 = inverse_bind[(0u + 14u)];
                    let _e8850 = bitcast<f32>(_e8849);
                    let _e8855 = inverse_bind[(0u + 15u)];
                    let _e8856 = bitcast<f32>(_e8855);
                    skin[0u] = bitcast<u32>(((((_e8588 * _e8682) + (_e8612 * _e8689)) + (_e8636 * _e8697)) + (_e8660 * _e8705)));
                    skin[(0u + 1u)] = bitcast<u32>(((((_e8594 * _e8682) + (_e8618 * _e8689)) + (_e8642 * _e8697)) + (_e8666 * _e8705)));
                    skin[(0u + 2u)] = bitcast<u32>(((((_e8600 * _e8682) + (_e8624 * _e8689)) + (_e8648 * _e8697)) + (_e8672 * _e8705)));
                    skin[(0u + 3u)] = bitcast<u32>(((((_e8606 * _e8682) + (_e8630 * _e8689)) + (_e8654 * _e8697)) + (_e8678 * _e8705)));
                    skin[(0u + 4u)] = bitcast<u32>(((((_e8588 * _e8734) + (_e8612 * _e8740)) + (_e8636 * _e8746)) + (_e8660 * _e8752)));
                    skin[(0u + 5u)] = bitcast<u32>(((((_e8594 * _e8734) + (_e8618 * _e8740)) + (_e8642 * _e8746)) + (_e8666 * _e8752)));
                    skin[(0u + 6u)] = bitcast<u32>(((((_e8600 * _e8734) + (_e8624 * _e8740)) + (_e8648 * _e8746)) + (_e8672 * _e8752)));
                    skin[(0u + 7u)] = bitcast<u32>(((((_e8606 * _e8734) + (_e8630 * _e8740)) + (_e8654 * _e8746)) + (_e8678 * _e8752)));
                    skin[(0u + 8u)] = bitcast<u32>(((((_e8588 * _e8786) + (_e8612 * _e8792)) + (_e8636 * _e8798)) + (_e8660 * _e8804)));
                    skin[(0u + 9u)] = bitcast<u32>(((((_e8594 * _e8786) + (_e8618 * _e8792)) + (_e8642 * _e8798)) + (_e8666 * _e8804)));
                    skin[(0u + 10u)] = bitcast<u32>(((((_e8600 * _e8786) + (_e8624 * _e8792)) + (_e8648 * _e8798)) + (_e8672 * _e8804)));
                    skin[(0u + 11u)] = bitcast<u32>(((((_e8606 * _e8786) + (_e8630 * _e8792)) + (_e8654 * _e8798)) + (_e8678 * _e8804)));
                    skin[(0u + 12u)] = bitcast<u32>(((((_e8588 * _e8838) + (_e8612 * _e8844)) + (_e8636 * _e8850)) + (_e8660 * _e8856)));
                    skin[(0u + 13u)] = bitcast<u32>(((((_e8594 * _e8838) + (_e8618 * _e8844)) + (_e8642 * _e8850)) + (_e8666 * _e8856)));
                    skin[(0u + 14u)] = bitcast<u32>(((((_e8600 * _e8838) + (_e8624 * _e8844)) + (_e8648 * _e8850)) + (_e8672 * _e8856)));
                    skin[(0u + 15u)] = bitcast<u32>(((((_e8606 * _e8838) + (_e8630 * _e8844)) + (_e8654 * _e8850)) + (_e8678 * _e8856)));
                    let _e8965 = skin[(0u + 15u)];
                    let _e8968 = skin[(0u + 14u)];
                    let _e8971 = skin[(0u + 13u)];
                    let _e8974 = skin[(0u + 12u)];
                    let _e8977 = skin[(0u + 11u)];
                    let _e8980 = skin[(0u + 10u)];
                    let _e8983 = skin[(0u + 9u)];
                    let _e8986 = skin[(0u + 8u)];
                    let _e8989 = skin[(0u + 7u)];
                    let _e8992 = skin[(0u + 6u)];
                    let _e8995 = skin[(0u + 5u)];
                    let _e8998 = skin[(0u + 4u)];
                    let _e9001 = skin[(0u + 3u)];
                    let _e9004 = skin[(0u + 2u)];
                    let _e9007 = skin[(0u + 1u)];
                    let _e9010 = skin[0u];
                    storage_0_5_[_e8359] = _e9010;
                    storage_0_5_[_e8364] = _e9007;
                    storage_0_5_[_e8369] = _e9004;
                    storage_0_5_[_e8374] = _e9001;
                    storage_0_5_[_e8379] = _e8998;
                    storage_0_5_[_e8384] = _e8995;
                    storage_0_5_[_e8389] = _e8992;
                    storage_0_5_[_e8394] = _e8989;
                    storage_0_5_[_e8399] = _e8986;
                    storage_0_5_[_e8404] = _e8983;
                    storage_0_5_[_e8409] = _e8980;
                    storage_0_5_[_e8414] = _e8977;
                    storage_0_5_[_e8419] = _e8974;
                    storage_0_5_[_e8424] = _e8971;
                    storage_0_5_[_e8429] = _e8968;
                    storage_0_5_[_e8434] = _e8965;
                    let _e9045 = skin[0u];
                    let _e9046 = bitcast<f32>(_e9045);
                    let _e9051 = skin[(0u + 1u)];
                    let _e9052 = bitcast<f32>(_e9051);
                    let _e9057 = skin[(0u + 2u)];
                    let _e9058 = bitcast<f32>(_e9057);
                    let _e9063 = skin[(0u + 4u)];
                    let _e9064 = bitcast<f32>(_e9063);
                    let _e9069 = skin[(0u + 5u)];
                    let _e9070 = bitcast<f32>(_e9069);
                    let _e9075 = skin[(0u + 6u)];
                    let _e9076 = bitcast<f32>(_e9075);
                    let _e9081 = skin[(0u + 8u)];
                    let _e9082 = bitcast<f32>(_e9081);
                    let _e9087 = skin[(0u + 9u)];
                    let _e9088 = bitcast<f32>(_e9087);
                    let _e9093 = skin[(0u + 10u)];
                    let _e9094 = bitcast<f32>(_e9093);
                    let _e9109 = dot(vec3<f32>(cross(vec3<f32>(_e9046, _e9052, _e9058), vec3<f32>(_e9064, _e9070, _e9076)).x, cross(vec3<f32>(_e9046, _e9052, _e9058), vec3<f32>(_e9064, _e9070, _e9076)).y, cross(vec3<f32>(_e9046, _e9052, _e9058), vec3<f32>(_e9064, _e9070, _e9076)).z), vec3<f32>(_e9082, _e9088, _e9094));
                    let _e9122 = select((1f / _e9109), 0f, (!((abs(_e9109) <= 3.4028235e38f)) | !((abs(_e9109) >= 0.000000000001f))));
                    if (_e9122 == 0f) {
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
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e9046, _e9052, _e9058), vec3<f32>(_e9064, _e9070, _e9076)).z * _e9122);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e9046, _e9052, _e9058), vec3<f32>(_e9064, _e9070, _e9076)).y * _e9122);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e9046, _e9052, _e9058), vec3<f32>(_e9064, _e9070, _e9076)).x * _e9122);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_ = (_e9122 * cross(vec3<f32>(_e9082, _e9088, _e9094), vec3<f32>(_e9046, _e9052, _e9058)).z);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_ = (_e9122 * cross(vec3<f32>(_e9082, _e9088, _e9094), vec3<f32>(_e9046, _e9052, _e9058)).y);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_ = (_e9122 * cross(vec3<f32>(_e9082, _e9088, _e9094), vec3<f32>(_e9046, _e9052, _e9058)).x);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_ = (_e9122 * cross(vec3<f32>(_e9064, _e9070, _e9076), vec3<f32>(_e9082, _e9088, _e9094)).z);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e9064, _e9070, _e9076), vec3<f32>(_e9082, _e9088, _e9094)).y * _e9122);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e9064, _e9070, _e9076), vec3<f32>(_e9082, _e9088, _e9094)).x * _e9122);
                    }
                    let _e9186 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_;
                    let _e9188 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_;
                    let _e9190 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_;
                    let _e9192 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_;
                    let _e9194 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_;
                    let _e9196 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_;
                    let _e9198 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_;
                    let _e9200 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_;
                    let _e9202 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_;
                    _54_[0u] = bitcast<u32>(_e9202);
                    _54_[(0u + 1u)] = bitcast<u32>(_e9200);
                    _54_[(0u + 2u)] = bitcast<u32>(_e9198);
                    _54_[(0u + 3u)] = bitcast<u32>(0f);
                    _54_[(0u + 4u)] = bitcast<u32>(_e9196);
                    _54_[(0u + 5u)] = bitcast<u32>(_e9194);
                    _54_[(0u + 6u)] = bitcast<u32>(_e9192);
                    _54_[(0u + 7u)] = bitcast<u32>(0f);
                    _54_[(0u + 8u)] = bitcast<u32>(_e9190);
                    _54_[(0u + 9u)] = bitcast<u32>(_e9188);
                    _54_[(0u + 10u)] = bitcast<u32>(_e9186);
                    let _e9259 = (0u + 11u);
                    _54_[_e9259] = 0u;
                    _54_[(_e9259 + 1u)] = 0u;
                    _54_[(_e9259 + 2u)] = 0u;
                    _54_[(_e9259 + 3u)] = 0u;
                    _54_[(0u + 15u)] = bitcast<u32>(1f);
                    let _e9283 = _54_[(0u + 3u)];
                    let _e9286 = _54_[(0u + 2u)];
                    let _e9289 = _54_[(0u + 1u)];
                    let _e9292 = _54_[0u];
                    let _e9295 = _54_[(0u + 15u)];
                    let _e9298 = _54_[(0u + 14u)];
                    let _e9301 = _54_[(0u + 13u)];
                    let _e9304 = _54_[(0u + 12u)];
                    let _e9307 = _54_[(0u + 11u)];
                    let _e9310 = _54_[(0u + 10u)];
                    let _e9313 = _54_[(0u + 9u)];
                    let _e9316 = _54_[(0u + 8u)];
                    let _e9319 = _54_[(0u + 7u)];
                    let _e9322 = _54_[(0u + 6u)];
                    let _e9325 = _54_[(0u + 5u)];
                    let _e9328 = _54_[(0u + 4u)];
                    storage_0_5_[(_e8359 | 16u)] = _e9292;
                    storage_0_5_[(_e8359 | 17u)] = _e9289;
                    storage_0_5_[(_e8359 | 18u)] = _e9286;
                    storage_0_5_[(_e8359 | 19u)] = _e9283;
                    storage_0_5_[(_e8359 | 20u)] = _e9328;
                    storage_0_5_[(_e8359 | 21u)] = _e9325;
                    storage_0_5_[(_e8359 | 22u)] = _e9322;
                    storage_0_5_[(_e8359 | 23u)] = _e9319;
                    storage_0_5_[(_e8359 | 24u)] = _e9316;
                    storage_0_5_[(_e8359 | 25u)] = _e9313;
                    storage_0_5_[(_e8359 | 26u)] = _e9310;
                    storage_0_5_[(_e8359 | 27u)] = _e9307;
                    storage_0_5_[(_e8359 | 28u)] = _e9304;
                    storage_0_5_[(_e8359 | 29u)] = _e9301;
                    storage_0_5_[(_e8359 | 30u)] = _e9298;
                    storage_0_5_[(_e8359 | 31u)] = _e9295;
                    let _e9394 = (_e8356 + 1u);
                    if (_e9394 == _e74) {
                        break;
                    } else {
                        joint_u002e_sroa_u002e_0_1 = _e9394;
                        continue;
                    }
                }
            }
            let _e9398 = (_e7155 + 1u);
            if (_e9398 == _e6909) {
                break;
            } else {
                slot_index_u002e_sroa_u002e_0_ = _e9398;
                continue;
            }
        }
    }
    return;
}
