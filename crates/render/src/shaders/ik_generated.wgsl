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
@group(0) @binding(5)
var<storage, read_write> storage_0_5_: array<u32>;

fn _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(base: u32, skeleton_base: u32, joint_count: u32) {
    var _21_2: array<u32, 3>;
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
            _21_2[0u] = bitcast<u32>(((_e230 * cross(vec3<f32>(_e169, _e175, _e181), vec3<f32>(_e190, _e196, _e202)).x) + ((_e186 * _e190) + (_e169 * _e210))));
            _21_2[(0u + 1u)] = bitcast<u32>((((_e186 * _e196) + (_e175 * _e210)) + (_e230 * cross(vec3<f32>(_e169, _e175, _e181), vec3<f32>(_e190, _e196, _e202)).y)));
            _21_2[(0u + 2u)] = bitcast<u32>((((_e186 * _e202) + (_e181 * _e210)) + (_e230 * cross(vec3<f32>(_e169, _e175, _e181), vec3<f32>(_e190, _e196, _e202)).z)));
            let _e252 = _21_2[0u];
            let _e257 = _21_2[(0u + 1u)];
            let _e262 = _21_2[(0u + 2u)];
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
    var _21_: array<u32, 16>;
    var _21_1: array<u32, 3>;
    var _23_: array<u32, 3>;
    var _29_: array<u32, 4>;
    var _42_: array<u32, 3>;
    var _43_: array<u32, 16>;
    var _43_1: array<u32, 4>;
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
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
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
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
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
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_: array<u32, 3>;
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
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_: array<u32, 3>;
    var _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_: array<u32, 3>;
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
    let _e79 = storage_0_0_[(_e44 | 22u)];
    let _e81 = (_e79 << 12u);
    let _e83 = (_e74 == 0u);
    if _e83 {
    } else {
        joint_u002e_sroa_u002e_0_u002e_010_ = 0u;
        loop {
            let _e87 = joint_u002e_sroa_u002e_0_u002e_010_;
            let _e90 = ((_e87 * 36u) + _e59);
            let _e93 = ((_e87 * 12u) + _e49);
            let _e96 = storage_0_1_[_e93];
            storage_0_4_[_e90] = _e96;
            let _e105 = storage_0_1_[(_e93 + 1u)];
            storage_0_4_[(_e90 + 1u)] = _e105;
            let _e114 = storage_0_1_[(_e93 + 2u)];
            storage_0_4_[(_e90 + 2u)] = _e114;
            let _e123 = storage_0_1_[(_e93 + 3u)];
            storage_0_4_[(_e90 + 3u)] = _e123;
            let _e132 = storage_0_1_[(_e93 + 4u)];
            storage_0_4_[(_e90 + 4u)] = _e132;
            let _e141 = storage_0_1_[(_e93 + 5u)];
            storage_0_4_[(_e90 + 5u)] = _e141;
            let _e150 = storage_0_1_[(_e93 + 6u)];
            storage_0_4_[(_e90 + 6u)] = _e150;
            let _e159 = storage_0_1_[(_e93 + 7u)];
            storage_0_4_[(_e90 + 7u)] = _e159;
            let _e168 = storage_0_1_[(_e93 + 8u)];
            storage_0_4_[(_e90 + 8u)] = _e168;
            let _e177 = storage_0_1_[(_e93 + 9u)];
            storage_0_4_[(_e90 + 9u)] = _e177;
            let _e186 = storage_0_1_[(_e93 + 10u)];
            storage_0_4_[(_e90 + 10u)] = _e186;
            let _e195 = storage_0_1_[(_e93 + 11u)];
            storage_0_4_[(_e90 + 11u)] = _e195;
            let _e199 = (_e87 + 1u);
            if (_e199 == _e74) {
                break;
            } else {
                joint_u002e_sroa_u002e_0_u002e_010_ = _e199;
                continue;
            }
        }
    }
    let _e206 = storage_0_0_[(_e44 | 24u)];
    if (_e206 == 0u) {
    } else {
        let _e213 = storage_0_0_[(_e44 | 23u)];
        let _e218 = storage_0_0_[(_e44 | 25u)];
        let _e219 = bitcast<f32>(_e218);
        if ((_e213 >= _e74) | (_e219 <= 0f)) {
        } else {
            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
            if (_e69 == 0u) {
                total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = 0f;
                total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa = 0f;
                total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
            } else {
                let _e240 = ((_e74 * 36u) + _e59);
                weight_sum_u002e_sroa_u002e_0_u002e_090_ = 0f;
                index_u002e_sroa_u002e_0_u002e_089_ = 0u;
                total_u002e_sroa_u002e_0_u002e_088_ = 0f;
                total_u002e_sroa_u002e_4_u002e_087_ = 0f;
                total_u002e_sroa_u002e_6_u002e_086_ = 0f;
                loop {
                    let _e256 = weight_sum_u002e_sroa_u002e_0_u002e_090_;
                    let _e258 = index_u002e_sroa_u002e_0_u002e_089_;
                    let _e260 = total_u002e_sroa_u002e_0_u002e_088_;
                    let _e262 = total_u002e_sroa_u002e_4_u002e_087_;
                    let _e264 = total_u002e_sroa_u002e_6_u002e_086_;
                    let _e267 = ((_e258 << 4u) + _e64);
                    let _e270 = storage_0_3_[_e267];
                    if (_e270 == 0u) {
                        let _e277 = storage_0_3_[(_e267 + 12u)];
                        let _e278 = bitcast<f32>(_e277);
                        if !((_e278 <= 0f)) {
                            let _e286 = storage_0_3_[(_e267 + 1u)];
                            let _e291 = storage_0_3_[(_e267 + 2u)];
                            let _e296 = storage_0_3_[(_e267 + 3u)];
                            triple[0u] = _e286;
                            triple[(0u + 1u)] = _e291;
                            triple[(0u + 2u)] = _e296;
                            let _e304 = (_e267 + 4u);
                            let _e307 = storage_0_3_[_e304];
                            let _e309 = (_e267 + 5u);
                            let _e312 = storage_0_3_[_e309];
                            let _e314 = (_e267 + 6u);
                            let _e317 = storage_0_3_[_e314];
                            _23_[0u] = _e307;
                            _23_[(0u + 1u)] = _e312;
                            _23_[(0u + 2u)] = _e317;
                            let _e340 = triple[0u];
                            let _e345 = triple[(0u + 1u)];
                            let _e350 = triple[(0u + 2u)];
                            if (((_e340 >= _e74) | (_e345 >= _e74)) | (_e350 >= _e74)) {
                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                            } else {
                                let _e360 = _23_[0u];
                                let _e361 = bitcast<f32>(_e360);
                                if !((abs(_e361) <= 3.4028235e38f)) {
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                } else {
                                    let _e372 = _23_[(0u + 1u)];
                                    let _e373 = bitcast<f32>(_e372);
                                    if !((abs(_e373) <= 3.4028235e38f)) {
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                    } else {
                                        let _e384 = _23_[(0u + 2u)];
                                        let _e385 = bitcast<f32>(_e384);
                                        if ((_e278 <= 0f) | !((abs(_e385) <= 3.4028235e38f))) {
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                        } else {
                                            let _e400 = storage_0_2_[((_e350 * 20u) + _e54)];
                                            if (_e400 < _e74) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_ = 0u;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_ = 0u;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_cursor_u002e_sroa_u002e_0_ = _e400;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_step_u002e_sroa_u002e_0_ = 0u;
                                                loop {
                                                    let _e410 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_;
                                                    let _e412 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_;
                                                    let _e414 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_cursor_u002e_sroa_u002e_0_;
                                                    let _e416 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_step_u002e_sroa_u002e_0_;
                                                    let _e418 = (_e414 == _e340);
                                                    if (_e414 == _e345) {
                                                        if _e418 {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e412;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                        }
                                                    } else {
                                                        if _e418 {
                                                            if (_e410 == 1u) {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e412;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 0u;
                                                            }
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e412;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = _e410;
                                                        }
                                                    }
                                                    let _e438 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e438;
                                                    let _e441 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_;
                                                    let _e447 = storage_0_2_[((_e414 * 20u) + _e54)];
                                                    let _e449 = (_e416 + 1u);
                                                    if ((_e449 < _e74) & (_e447 < _e74)) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_ = _e441;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_ = _e438;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_cursor_u002e_sroa_u002e_0_ = _e447;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_step_u002e_sroa_u002e_0_ = _e449;
                                                        continue;
                                                    } else {
                                                        break;
                                                    }
                                                }
                                                let _e466 = out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                                if (_e466 == 0u) {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                } else {
                                                    let _e473 = ((_e340 * 36u) + _e59);
                                                    let _e478 = storage_0_4_[(_e473 + 12u)];
                                                    let _e479 = bitcast<f32>(_e478);
                                                    let _e484 = storage_0_4_[(_e473 + 13u)];
                                                    let _e485 = bitcast<f32>(_e484);
                                                    let _e490 = storage_0_4_[(_e473 + 14u)];
                                                    let _e491 = bitcast<f32>(_e490);
                                                    let _e494 = ((_e345 * 36u) + _e59);
                                                    let _e496 = (_e494 + 12u);
                                                    let _e499 = storage_0_4_[_e496];
                                                    let _e502 = (_e494 + 13u);
                                                    let _e505 = storage_0_4_[_e502];
                                                    let _e508 = (_e494 + 14u);
                                                    let _e511 = storage_0_4_[_e508];
                                                    let _e513 = (bitcast<f32>(_e499) - _e479);
                                                    let _e514 = (bitcast<f32>(_e505) - _e485);
                                                    let _e515 = (bitcast<f32>(_e511) - _e491);
                                                    let _e518 = ((_e350 * 36u) + _e59);
                                                    let _e523 = storage_0_4_[(_e518 + 12u)];
                                                    let _e529 = storage_0_4_[(_e518 + 13u)];
                                                    let _e535 = storage_0_4_[(_e518 + 14u)];
                                                    let _e539 = storage_0_4_[_e496];
                                                    let _e543 = storage_0_4_[_e502];
                                                    let _e547 = storage_0_4_[_e508];
                                                    let _e549 = (bitcast<f32>(_e523) - bitcast<f32>(_e539));
                                                    let _e550 = (bitcast<f32>(_e529) - bitcast<f32>(_e543));
                                                    let _e551 = (bitcast<f32>(_e535) - bitcast<f32>(_e547));
                                                    let _e553 = length(vec3<f32>(_e513, _e514, _e515));
                                                    let _e555 = length(vec3<f32>(_e549, _e550, _e551));
                                                    if ((_e553 <= 0.000001f) | (_e555 <= 0.000001f)) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                    } else {
                                                        let _e563 = (_e361 - _e479);
                                                        let _e564 = (_e373 - _e485);
                                                        let _e565 = (_e385 - _e491);
                                                        let _e567 = length(vec3<f32>(_e563, _e564, _e565));
                                                        if !((_e567 <= 0.000001f)) {
                                                            let _e572 = (1f / _e567);
                                                            let _e573 = (_e563 * _e572);
                                                            let _e574 = (_e564 * _e572);
                                                            let _e575 = (_e565 * _e572);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[0u] = bitcast<u32>(_e513);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[(0u + 1u)] = bitcast<u32>(_e514);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[(0u + 2u)] = bitcast<u32>(_e515);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[0u] = bitcast<u32>(_e549);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[(0u + 1u)] = bitcast<u32>(_e550);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[(0u + 2u)] = bitcast<u32>(_e551);
                                                            let _e604 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[0u];
                                                            let _e605 = bitcast<f32>(_e604);
                                                            let _e610 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[(0u + 1u)];
                                                            let _e611 = bitcast<f32>(_e610);
                                                            let _e616 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[(0u + 2u)];
                                                            let _e617 = bitcast<f32>(_e616);
                                                            let _e620 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[0u];
                                                            let _e621 = bitcast<f32>(_e620);
                                                            let _e626 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[(0u + 1u)];
                                                            let _e627 = bitcast<f32>(_e626);
                                                            let _e632 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[(0u + 2u)];
                                                            let _e633 = bitcast<f32>(_e632);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[0u] = bitcast<u32>(cross(vec3<f32>(_e605, _e611, _e617), vec3<f32>(_e621, _e627, _e633)).x);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e605, _e611, _e617), vec3<f32>(_e621, _e627, _e633)).y);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e605, _e611, _e617), vec3<f32>(_e621, _e627, _e633)).z);
                                                            let _e659 = (_e553 * _e555);
                                                            let _e662 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[0u];
                                                            let _e669 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[(0u + 1u)];
                                                            let _e676 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[(0u + 2u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[0u] = bitcast<u32>((bitcast<f32>(_e662) / _e659));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[(0u + 1u)] = bitcast<u32>((bitcast<f32>(_e669) / _e659));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[(0u + 2u)] = bitcast<u32>((bitcast<f32>(_e676) / _e659));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[0u] = bitcast<u32>(_e573);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[(0u + 1u)] = bitcast<u32>(_e574);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[(0u + 2u)] = bitcast<u32>(_e575);
                                                            let _e707 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[0u];
                                                            let _e708 = bitcast<f32>(_e707);
                                                            let _e713 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[(0u + 1u)];
                                                            let _e714 = bitcast<f32>(_e713);
                                                            let _e719 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[(0u + 2u)];
                                                            let _e720 = bitcast<f32>(_e719);
                                                            let _e723 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[0u];
                                                            let _e724 = bitcast<f32>(_e723);
                                                            let _e729 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[(0u + 1u)];
                                                            let _e730 = bitcast<f32>(_e729);
                                                            let _e735 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[(0u + 2u)];
                                                            let _e736 = bitcast<f32>(_e735);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u] = bitcast<u32>(cross(vec3<f32>(_e708, _e714, _e720), vec3<f32>(_e724, _e730, _e736)).x);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e708, _e714, _e720), vec3<f32>(_e724, _e730, _e736)).y);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e708, _e714, _e720), vec3<f32>(_e724, _e730, _e736)).z);
                                                            let _e762 = (_e513 / _e553);
                                                            let _e763 = (_e514 / _e553);
                                                            let _e764 = (_e515 / _e553);
                                                            let _e767 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u];
                                                            let _e768 = bitcast<f32>(_e767);
                                                            let _e770 = (0u + 1u);
                                                            let _e773 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e770];
                                                            let _e774 = bitcast<f32>(_e773);
                                                            let _e776 = (0u + 2u);
                                                            let _e779 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e776];
                                                            let _e780 = bitcast<f32>(_e779);
                                                            if !((dot(vec3<f32>(_e768, _e774, _e780), vec3<f32>(_e768, _e774, _e780)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e789 = dot(vec3<f32>(_e762, _e763, _e764), vec3<f32>(_e573, _e574, _e575));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u] = bitcast<u32>((_e762 - (_e573 * _e789)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e770] = bitcast<u32>((_e763 - (_e574 * _e789)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e776] = bitcast<u32>((_e764 - (_e575 * _e789)));
                                                            }
                                                            let _e805 = (_e549 / _e555);
                                                            let _e806 = (_e550 / _e555);
                                                            let _e807 = (_e551 / _e555);
                                                            let _e810 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u];
                                                            let _e811 = bitcast<f32>(_e810);
                                                            let _e814 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e770];
                                                            let _e815 = bitcast<f32>(_e814);
                                                            let _e818 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e776];
                                                            let _e819 = bitcast<f32>(_e818);
                                                            if !((dot(vec3<f32>(_e811, _e815, _e819), vec3<f32>(_e811, _e815, _e819)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e828 = dot(vec3<f32>(_e805, _e806, _e807), vec3<f32>(_e573, _e574, _e575));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u] = bitcast<u32>((_e805 - (_e573 * _e828)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e770] = bitcast<u32>((_e806 - (_e574 * _e828)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e776] = bitcast<u32>((_e807 - (_e575 * _e828)));
                                                            }
                                                            let _e846 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u];
                                                            let _e847 = bitcast<f32>(_e846);
                                                            let _e850 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e770];
                                                            let _e851 = bitcast<f32>(_e850);
                                                            let _e854 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e776];
                                                            let _e855 = bitcast<f32>(_e854);
                                                            if !((dot(vec3<f32>(_e847, _e851, _e855), vec3<f32>(_e847, _e851, _e855)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e870 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e575) & 2147483648u)));
                                                                let _e873 = (-1f / (_e575 + _e870));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u] = bitcast<u32>(((_e573 * _e574) * _e873));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e770] = bitcast<u32>((_e870 + ((_e574 * _e574) * _e873)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e776] = bitcast<u32>(-(_e574));
                                                            }
                                                            let _e891 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u];
                                                            let _e892 = bitcast<f32>(_e891);
                                                            let _e895 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e770];
                                                            let _e896 = bitcast<f32>(_e895);
                                                            let _e899 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e776];
                                                            let _e900 = bitcast<f32>(_e899);
                                                            let _e904 = (1f / length(vec3<f32>(_e892, _e896, _e900)));
                                                            let _e908 = (_e553 - _e555);
                                                            let _e914 = (select(_e908, -(_e908), (_e908 < 0f)) + 0.000001f);
                                                            let _e917 = ((_e553 + _e555) + -0.000001f);
                                                            let _e920 = clamp(_e567, _e914, select(_e914, _e917, (_e917 > _e914)));
                                                            let _e933 = acos(clamp(((((_e553 * _e553) + (_e920 * _e920)) - (_e555 * _e555)) / ((_e553 * 2f) * _e920)), -1f, 1f));
                                                            let _e934 = sin(_e933);
                                                            let _e935 = cos(_e933);
                                                            let _e942 = (((_e892 * _e904) * _e934) + (_e573 * _e935));
                                                            let _e943 = (((_e896 * _e904) * _e934) + (_e574 * _e935));
                                                            let _e944 = (((_e900 * _e904) * _e934) + (_e575 * _e935));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[0u] = bitcast<u32>(_e942);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[(0u + 1u)] = bitcast<u32>(_e943);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[(0u + 2u)] = bitcast<u32>(_e944);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[0u] = bitcast<u32>(((_e573 * _e920) - (_e553 * _e942)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[(0u + 1u)] = bitcast<u32>(((_e574 * _e920) - (_e553 * _e943)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[(0u + 2u)] = bitcast<u32>(((_e575 * _e920) - (_e553 * _e944)));
                                                            let _e982 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[0u];
                                                            let _e983 = bitcast<f32>(_e982);
                                                            let _e988 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[(0u + 1u)];
                                                            let _e989 = bitcast<f32>(_e988);
                                                            let _e994 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[(0u + 2u)];
                                                            let _e995 = bitcast<f32>(_e994);
                                                            let _e997 = length(vec3<f32>(_e983, _e989, _e995));
                                                            if (_e997 > 0f) {
                                                                if !((abs(_e997) <= 3.4028235e38f)) {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u] = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)] = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)] = 0u;
                                                                } else {
                                                                    let _e1016 = (1f / _e997);
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u] = bitcast<u32>((_e983 * _e1016));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)] = bitcast<u32>((_e989 * _e1016));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)] = bitcast<u32>((_e995 * _e1016));
                                                                }
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u] = 0u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)] = 0u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)] = 0u;
                                                            }
                                                            let _e1046 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u];
                                                            let _e1054 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)];
                                                            let _e1064 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)];
                                                            if select(false, (bitcast<f32>(_e1064) == 0f), select(false, (bitcast<f32>(_e1054) == 0f), (bitcast<f32>(_e1046) == 0f))) {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 0u;
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[0u] = bitcast<u32>(_e762);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[(0u + 1u)] = bitcast<u32>(_e763);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[(0u + 2u)] = bitcast<u32>(_e764);
                                                                let _e1087 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[0u];
                                                                let _e1088 = bitcast<f32>(_e1087);
                                                                let _e1093 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[(0u + 1u)];
                                                                let _e1094 = bitcast<f32>(_e1093);
                                                                let _e1099 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[(0u + 2u)];
                                                                let _e1100 = bitcast<f32>(_e1099);
                                                                let _e1103 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[0u];
                                                                let _e1104 = bitcast<f32>(_e1103);
                                                                let _e1109 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[(0u + 1u)];
                                                                let _e1110 = bitcast<f32>(_e1109);
                                                                let _e1115 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[(0u + 2u)];
                                                                let _e1116 = bitcast<f32>(_e1115);
                                                                let _e1119 = dot(vec3<f32>(_e1088, _e1094, _e1100), vec3<f32>(_e1104, _e1110, _e1116));
                                                                if (_e1119 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e1119 < -0.99999976f) {
                                                                        let _e1154 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1100) & 2147483648u)));
                                                                        let _e1157 = (-1f / (_e1100 + _e1154));
                                                                        let _e1165 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e1165 * -(_e1094));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e1154 + ((_e1094 * _e1094) * _e1157)) * _e1165);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e1088 * _e1094) * _e1157) * _e1165);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e1119 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1088, _e1094, _e1100), vec3<f32>(_e1104, _e1110, _e1116)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1088, _e1094, _e1100), vec3<f32>(_e1104, _e1110, _e1116)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1088, _e1094, _e1100), vec3<f32>(_e1104, _e1110, _e1116)).x;
                                                                    }
                                                                }
                                                                let _e1180 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1182 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1184 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1186 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1196 = (1f / sqrt(((_e1180 * _e1180) + ((_e1182 * _e1182) + ((_e1184 * _e1184) + (_e1186 * _e1186))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[0u] = bitcast<u32>((_e1186 * _e1196));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 1u)] = bitcast<u32>((_e1184 * _e1196));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 2u)] = bitcast<u32>((_e1182 * _e1196));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 3u)] = bitcast<u32>((_e1180 * _e1196));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[0u] = bitcast<u32>(_e805);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[(0u + 1u)] = bitcast<u32>(_e806);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[(0u + 2u)] = bitcast<u32>(_e807);
                                                                let _e1236 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 3u)];
                                                                let _e1237 = bitcast<f32>(_e1236);
                                                                let _e1240 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[0u];
                                                                let _e1241 = bitcast<f32>(_e1240);
                                                                let _e1246 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 1u)];
                                                                let _e1247 = bitcast<f32>(_e1246);
                                                                let _e1252 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 2u)];
                                                                let _e1253 = bitcast<f32>(_e1252);
                                                                let _e1258 = ((_e1237 * _e1237) - dot(vec3<f32>(_e1241, _e1247, _e1253), vec3<f32>(_e1241, _e1247, _e1253)));
                                                                let _e1261 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[0u];
                                                                let _e1262 = bitcast<f32>(_e1261);
                                                                let _e1267 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[(0u + 1u)];
                                                                let _e1268 = bitcast<f32>(_e1267);
                                                                let _e1273 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[(0u + 2u)];
                                                                let _e1274 = bitcast<f32>(_e1273);
                                                                let _e1282 = (dot(vec3<f32>(_e1262, _e1268, _e1274), vec3<f32>(_e1241, _e1247, _e1253)) * 2f);
                                                                let _e1302 = (_e1237 * 2f);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[0u] = bitcast<u32>(((_e1302 * cross(vec3<f32>(_e1241, _e1247, _e1253), vec3<f32>(_e1262, _e1268, _e1274)).x) + ((_e1258 * _e1262) + (_e1241 * _e1282))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[(0u + 1u)] = bitcast<u32>((((_e1258 * _e1268) + (_e1247 * _e1282)) + (_e1302 * cross(vec3<f32>(_e1241, _e1247, _e1253), vec3<f32>(_e1262, _e1268, _e1274)).y)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[(0u + 2u)] = bitcast<u32>((((_e1258 * _e1274) + (_e1253 * _e1282)) + (_e1302 * cross(vec3<f32>(_e1241, _e1247, _e1253), vec3<f32>(_e1262, _e1268, _e1274)).z)));
                                                                let _e1324 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[0u];
                                                                let _e1325 = bitcast<f32>(_e1324);
                                                                let _e1330 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[(0u + 1u)];
                                                                let _e1331 = bitcast<f32>(_e1330);
                                                                let _e1336 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[(0u + 2u)];
                                                                let _e1337 = bitcast<f32>(_e1336);
                                                                let _e1340 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u];
                                                                let _e1341 = bitcast<f32>(_e1340);
                                                                let _e1346 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)];
                                                                let _e1347 = bitcast<f32>(_e1346);
                                                                let _e1352 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)];
                                                                let _e1353 = bitcast<f32>(_e1352);
                                                                let _e1356 = dot(vec3<f32>(_e1325, _e1331, _e1337), vec3<f32>(_e1341, _e1347, _e1353));
                                                                if (_e1356 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e1356 < -0.99999976f) {
                                                                        let _e1391 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1337) & 2147483648u)));
                                                                        let _e1394 = (-1f / (_e1337 + _e1391));
                                                                        let _e1402 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e1402 * -(_e1331));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e1391 + ((_e1331 * _e1331) * _e1394)) * _e1402);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e1325 * _e1331) * _e1394) * _e1402);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e1356 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1325, _e1331, _e1337), vec3<f32>(_e1341, _e1347, _e1353)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1325, _e1331, _e1337), vec3<f32>(_e1341, _e1347, _e1353)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1325, _e1331, _e1337), vec3<f32>(_e1341, _e1347, _e1353)).x;
                                                                    }
                                                                }
                                                                let _e1417 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1419 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1421 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1423 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1433 = (1f / sqrt(((_e1417 * _e1417) + ((_e1419 * _e1419) + ((_e1421 * _e1421) + (_e1423 * _e1423))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[0u] = bitcast<u32>((_e1423 * _e1433));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 1u)] = bitcast<u32>((_e1421 * _e1433));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 2u)] = bitcast<u32>((_e1419 * _e1433));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 3u)] = bitcast<u32>((_e1417 * _e1433));
                                                                let _e1460 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[0u];
                                                                storage_0_4_[(_e240 + 8u)] = _e1460;
                                                                let _e1469 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 1u)];
                                                                storage_0_4_[(_e240 + 9u)] = _e1469;
                                                                let _e1478 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 2u)];
                                                                storage_0_4_[(_e240 + 10u)] = _e1478;
                                                                let _e1487 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 3u)];
                                                                storage_0_4_[(_e240 + 11u)] = _e1487;
                                                                let _e1494 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[0u];
                                                                storage_0_4_[(_e240 + 12u)] = _e1494;
                                                                let _e1503 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 1u)];
                                                                storage_0_4_[(_e240 + 13u)] = _e1503;
                                                                let _e1512 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 2u)];
                                                                storage_0_4_[(_e240 + 14u)] = _e1512;
                                                                let _e1521 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 3u)];
                                                                storage_0_4_[(_e240 + 15u)] = _e1521;
                                                                let _e1529 = storage_0_2_[((_e340 * 20u) + _e54)];
                                                                if (_e1529 < _e340) {
                                                                    let _e1533 = ((_e1529 * 36u) + _e59);
                                                                    let _e1538 = storage_0_4_[(_e1533 + 16u)];
                                                                    let _e1543 = storage_0_4_[(_e1533 + 17u)];
                                                                    let _e1548 = storage_0_4_[(_e1533 + 18u)];
                                                                    let _e1553 = storage_0_4_[(_e1533 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_4 = _e1553;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_5 = _e1548;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_6 = _e1543;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_7 = _e1538;
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_4 = 1065353216u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_5 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_6 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_7 = 0u;
                                                                }
                                                                let _e1567 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_4;
                                                                let _e1569 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_5;
                                                                let _e1571 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_6;
                                                                let _e1573 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_7;
                                                                storage_0_4_[_e240] = _e1573;
                                                                storage_0_4_[(_e240 + 1u)] = _e1571;
                                                                storage_0_4_[(_e240 + 2u)] = _e1569;
                                                                storage_0_4_[(_e240 + 3u)] = _e1567;
                                                                let _e1595 = storage_0_2_[((_e345 * 20u) + _e54)];
                                                                if (_e1595 < _e345) {
                                                                    let _e1599 = ((_e1595 * 36u) + _e59);
                                                                    let _e1604 = storage_0_4_[(_e1599 + 16u)];
                                                                    let _e1609 = storage_0_4_[(_e1599 + 17u)];
                                                                    let _e1614 = storage_0_4_[(_e1599 + 18u)];
                                                                    let _e1619 = storage_0_4_[(_e1599 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_ = _e1619;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_1 = _e1614;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_2 = _e1609;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_3 = _e1604;
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_ = 1065353216u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_1 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_2 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_3 = 0u;
                                                                }
                                                                let _e1633 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_;
                                                                let _e1635 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_1;
                                                                let _e1637 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_2;
                                                                let _e1639 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_3;
                                                                storage_0_4_[(_e240 + 4u)] = _e1639;
                                                                storage_0_4_[(_e240 + 5u)] = _e1637;
                                                                storage_0_4_[(_e240 + 6u)] = _e1635;
                                                                storage_0_4_[(_e240 + 7u)] = _e1633;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                            }
                                                            let _e1657 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e1657;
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
                            let _e1664 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_ret[0u] = _e1664;
                            let _e1669 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_ret[0u];
                            if (_e1669 == 0u) {
                                total_u002e_sroa_u002e_6_u002e_2_ = _e264;
                                total_u002e_sroa_u002e_4_u002e_2_ = _e262;
                                total_u002e_sroa_u002e_0_u002e_2_ = _e260;
                                weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e256;
                            } else {
                                let _e1678 = ((_e291 * 36u) + _e59);
                                let _e1680 = (_e1678 + 12u);
                                let _e1683 = storage_0_4_[_e1680];
                                let _e1686 = (_e1678 + 13u);
                                let _e1689 = storage_0_4_[_e1686];
                                let _e1692 = (_e1678 + 14u);
                                let _e1695 = storage_0_4_[_e1692];
                                let _e1699 = ((_e286 * 36u) + _e59);
                                let _e1701 = (_e1699 + 12u);
                                let _e1704 = storage_0_4_[_e1701];
                                let _e1707 = (_e1699 + 13u);
                                let _e1710 = storage_0_4_[_e1707];
                                let _e1713 = (_e1699 + 14u);
                                let _e1716 = storage_0_4_[_e1713];
                                let _e1725 = ((_e296 * 36u) + _e59);
                                let _e1730 = storage_0_4_[(_e1725 + 12u)];
                                let _e1736 = storage_0_4_[(_e1725 + 13u)];
                                let _e1742 = storage_0_4_[(_e1725 + 14u)];
                                let _e1746 = storage_0_4_[_e1680];
                                let _e1750 = storage_0_4_[_e1686];
                                let _e1754 = storage_0_4_[_e1692];
                                let _e1761 = (length(vec3<f32>((bitcast<f32>(_e1683) - bitcast<f32>(_e1704)), (bitcast<f32>(_e1689) - bitcast<f32>(_e1710)), (bitcast<f32>(_e1695) - bitcast<f32>(_e1716)))) + length(vec3<f32>((bitcast<f32>(_e1730) - bitcast<f32>(_e1746)), (bitcast<f32>(_e1736) - bitcast<f32>(_e1750)), (bitcast<f32>(_e1742) - bitcast<f32>(_e1754)))));
                                let _e1764 = storage_0_3_[_e304];
                                let _e1768 = storage_0_3_[_e309];
                                let _e1772 = storage_0_3_[_e314];
                                let _e1776 = storage_0_4_[_e1701];
                                let _e1780 = storage_0_4_[_e1707];
                                let _e1784 = storage_0_4_[_e1713];
                                let _e1786 = (bitcast<f32>(_e1764) - bitcast<f32>(_e1776));
                                let _e1787 = (bitcast<f32>(_e1768) - bitcast<f32>(_e1780));
                                let _e1788 = (bitcast<f32>(_e1772) - bitcast<f32>(_e1784));
                                let _e1790 = length(vec3<f32>(_e1786, _e1787, _e1788));
                                if ((_e1761 <= 0f) | (_e1790 <= 0f)) {
                                    total_u002e_sroa_u002e_6_u002e_2_ = _e264;
                                    total_u002e_sroa_u002e_4_u002e_2_ = _e262;
                                    total_u002e_sroa_u002e_0_u002e_2_ = _e260;
                                    weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e256;
                                } else {
                                    let _e1803 = (_e1790 - _e1761);
                                    let _e1808 = (select(0f, _e1803, (_e1803 > 0f)) * _e278);
                                    total_u002e_sroa_u002e_6_u002e_2_ = (_e264 + ((_e1788 / _e1790) * _e1808));
                                    total_u002e_sroa_u002e_4_u002e_2_ = (_e262 + ((_e1787 / _e1790) * _e1808));
                                    total_u002e_sroa_u002e_0_u002e_2_ = (_e260 + ((_e1786 / _e1790) * _e1808));
                                    weight_sum_u002e_sroa_u002e_0_u002e_2_ = (_e256 + _e278);
                                }
                            }
                        } else {
                            total_u002e_sroa_u002e_6_u002e_2_ = _e264;
                            total_u002e_sroa_u002e_4_u002e_2_ = _e262;
                            total_u002e_sroa_u002e_0_u002e_2_ = _e260;
                            weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e256;
                        }
                    } else {
                        total_u002e_sroa_u002e_6_u002e_2_ = _e264;
                        total_u002e_sroa_u002e_4_u002e_2_ = _e262;
                        total_u002e_sroa_u002e_0_u002e_2_ = _e260;
                        weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e256;
                    }
                    let _e1829 = total_u002e_sroa_u002e_6_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_6_u002e_2_ = _e1829;
                    let _e1832 = total_u002e_sroa_u002e_4_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_4_u002e_2_ = _e1832;
                    let _e1835 = total_u002e_sroa_u002e_0_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_0_u002e_2_ = _e1835;
                    let _e1838 = weight_sum_u002e_sroa_u002e_0_u002e_2_;
                    out_u002e_weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e1838;
                    let _e1841 = (_e258 + 1u);
                    if (_e1841 == _e69) {
                        total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e1829;
                        total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa = _e1832;
                        total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1835;
                        weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1838;
                        break;
                    } else {
                        weight_sum_u002e_sroa_u002e_0_u002e_090_ = _e1838;
                        index_u002e_sroa_u002e_0_u002e_089_ = _e1841;
                        total_u002e_sroa_u002e_0_u002e_088_ = _e1835;
                        total_u002e_sroa_u002e_4_u002e_087_ = _e1832;
                        total_u002e_sroa_u002e_6_u002e_086_ = _e1829;
                        continue;
                    }
                }
            }
            let _e1861 = total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
            let _e1863 = total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa;
            let _e1865 = total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e1867 = weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            if !((_e1867 <= 0f)) {
                let _e1874 = ((_e1865 / _e1867) * _e219);
                let _e1875 = ((_e1863 / _e1867) * _e219);
                let _e1876 = ((_e1861 / _e1867) * _e219);
                shift[0u] = bitcast<u32>(_e1874);
                shift[(0u + 1u)] = bitcast<u32>(_e1875);
                shift[(0u + 2u)] = bitcast<u32>(_e1876);
                if ((!((abs(_e1874) <= 3.4028235e38f)) | !((abs(_e1875) <= 3.4028235e38f))) | !((abs(_e1876) <= 3.4028235e38f))) {
                } else {
                    let _e1909 = storage_0_2_[((_e213 * 20u) + _e54)];
                    if (_e1909 < _e213) {
                        let _e1913 = ((_e1909 * 36u) + _e59);
                        let _e1918 = storage_0_4_[(_e1913 + 16u)];
                        let _e1924 = storage_0_4_[(_e1913 + 17u)];
                        let _e1930 = storage_0_4_[(_e1913 + 18u)];
                        let _e1936 = storage_0_4_[(_e1913 + 19u)];
                        w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1936);
                        z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1930);
                        y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1924);
                        x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1918);
                    } else {
                        w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    }
                    let _e1951 = w_u002e_sroa_u002e_0_u002e_0_;
                    let _e1953 = z_u002e_sroa_u002e_0_u002e_0_;
                    let _e1955 = y_u002e_sroa_u002e_0_u002e_0_;
                    let _e1957 = x_u002e_sroa_u002e_0_u002e_0_;
                    let _e1964 = ((_e1951 * _e1951) + ((_e1953 * _e1953) + ((_e1955 * _e1955) + (_e1957 * _e1957))));
                    _43_1[0u] = bitcast<u32>((-(_e1957) / _e1964));
                    _43_1[(0u + 1u)] = bitcast<u32>((-(_e1955) / _e1964));
                    _43_1[(0u + 2u)] = bitcast<u32>((-(_e1953) / _e1964));
                    _43_1[(0u + 3u)] = bitcast<u32>((_e1951 / _e1964));
                    let _e1994 = _43_1[(0u + 3u)];
                    let _e1995 = bitcast<f32>(_e1994);
                    let _e1998 = _43_1[0u];
                    let _e1999 = bitcast<f32>(_e1998);
                    let _e2004 = _43_1[(0u + 1u)];
                    let _e2005 = bitcast<f32>(_e2004);
                    let _e2010 = _43_1[(0u + 2u)];
                    let _e2011 = bitcast<f32>(_e2010);
                    let _e2016 = ((_e1995 * _e1995) - dot(vec3<f32>(_e1999, _e2005, _e2011), vec3<f32>(_e1999, _e2005, _e2011)));
                    let _e2019 = shift[0u];
                    let _e2020 = bitcast<f32>(_e2019);
                    let _e2025 = shift[(0u + 1u)];
                    let _e2026 = bitcast<f32>(_e2025);
                    let _e2031 = shift[(0u + 2u)];
                    let _e2032 = bitcast<f32>(_e2031);
                    let _e2040 = (dot(vec3<f32>(_e2020, _e2026, _e2032), vec3<f32>(_e1999, _e2005, _e2011)) * 2f);
                    let _e2060 = (_e1995 * 2f);
                    _42_[0u] = bitcast<u32>(((_e2060 * cross(vec3<f32>(_e1999, _e2005, _e2011), vec3<f32>(_e2020, _e2026, _e2032)).x) + ((_e2016 * _e2020) + (_e1999 * _e2040))));
                    _42_[(0u + 1u)] = bitcast<u32>((((_e2016 * _e2026) + (_e2005 * _e2040)) + (_e2060 * cross(vec3<f32>(_e1999, _e2005, _e2011), vec3<f32>(_e2020, _e2026, _e2032)).y)));
                    _42_[(0u + 2u)] = bitcast<u32>((((_e2016 * _e2032) + (_e2011 * _e2040)) + (_e2060 * cross(vec3<f32>(_e1999, _e2005, _e2011), vec3<f32>(_e2020, _e2026, _e2032)).z)));
                    let _e2082 = ((_e213 * 36u) + _e59);
                    let _e2085 = storage_0_4_[_e2082];
                    let _e2088 = (_e2082 + 1u);
                    let _e2091 = storage_0_4_[_e2088];
                    let _e2094 = (_e2082 + 2u);
                    let _e2097 = storage_0_4_[_e2094];
                    let _e2101 = _42_[0u];
                    let _e2108 = _42_[(0u + 1u)];
                    let _e2115 = _42_[(0u + 2u)];
                    storage_0_4_[_e2082] = bitcast<u32>((bitcast<f32>(_e2101) + bitcast<f32>(_e2085)));
                    storage_0_4_[_e2088] = bitcast<u32>((bitcast<f32>(_e2108) + bitcast<f32>(_e2091)));
                    storage_0_4_[_e2094] = bitcast<u32>((bitcast<f32>(_e2115) + bitcast<f32>(_e2097)));
                }
            }
        }
    }
    if (_e69 == 0u) {
    } else {
        let _e2193 = ((_e74 * 36u) + _e59);
        let _e2209 = (_e2193 + 8u);
        let _e2211 = (_e2193 + 9u);
        let _e2213 = (_e2193 + 10u);
        let _e2215 = (_e2193 + 11u);
        index_u002e_sroa_u002e_0_u002e_047_ = 0u;
        loop {
            let _e2271 = index_u002e_sroa_u002e_0_u002e_047_;
            let _e2274 = ((_e2271 << 4u) + _e64);
            let _e2277 = storage_0_3_[_e2274];
            switch _e2277 {
                case 0u: {
                    let _e2282 = storage_0_3_[(_e2274 + 1u)];
                    let _e2287 = storage_0_3_[(_e2274 + 2u)];
                    let _e2292 = storage_0_3_[(_e2274 + 3u)];
                    _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                    let _e2297 = storage_0_3_[(_e2274 + 12u)];
                    let _e2298 = bitcast<f32>(_e2297);
                    let _e2303 = storage_0_3_[(_e2274 + 4u)];
                    let _e2308 = storage_0_3_[(_e2274 + 5u)];
                    let _e2313 = storage_0_3_[(_e2274 + 6u)];
                    _21_1[0u] = _e2303;
                    _21_1[(0u + 1u)] = _e2308;
                    _21_1[(0u + 2u)] = _e2313;
                    unnamed_1[0u] = _e2282;
                    unnamed_1[(0u + 1u)] = _e2287;
                    unnamed_1[(0u + 2u)] = _e2292;
                    let _e2342 = unnamed_1[0u];
                    let _e2347 = unnamed_1[(0u + 1u)];
                    let _e2352 = unnamed_1[(0u + 2u)];
                    if (((_e2342 >= _e74) | (_e2347 >= _e74)) | (_e2352 >= _e74)) {
                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                    } else {
                        let _e2362 = _21_1[0u];
                        let _e2363 = bitcast<f32>(_e2362);
                        if !((abs(_e2363) <= 3.4028235e38f)) {
                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        } else {
                            let _e2374 = _21_1[(0u + 1u)];
                            let _e2375 = bitcast<f32>(_e2374);
                            if !((abs(_e2375) <= 3.4028235e38f)) {
                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                            } else {
                                let _e2386 = _21_1[(0u + 2u)];
                                let _e2387 = bitcast<f32>(_e2386);
                                if ((_e2298 <= 0f) | !((abs(_e2387) <= 3.4028235e38f))) {
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                } else {
                                    let _e2402 = storage_0_2_[((_e2352 * 20u) + _e54)];
                                    if (_e2402 < _e74) {
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_ = 0u;
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_ = 0u;
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_cursor_u002e_sroa_u002e_0_ = _e2402;
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_step_u002e_sroa_u002e_0_ = 0u;
                                        loop {
                                            let _e2412 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_;
                                            let _e2414 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_;
                                            let _e2416 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_cursor_u002e_sroa_u002e_0_;
                                            let _e2418 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_step_u002e_sroa_u002e_0_;
                                            let _e2420 = (_e2416 == _e2342);
                                            if (_e2416 == _e2347) {
                                                if _e2420 {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2414;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                }
                                            } else {
                                                if _e2420 {
                                                    if (_e2412 == 1u) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2414;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 0u;
                                                    }
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2414;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = _e2412;
                                                }
                                            }
                                            let _e2440 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                            out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2440;
                                            let _e2443 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_;
                                            let _e2449 = storage_0_2_[((_e2416 * 20u) + _e54)];
                                            let _e2451 = (_e2418 + 1u);
                                            if ((_e2451 < _e74) & (_e2449 < _e74)) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_ = _e2443;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_ = _e2440;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_cursor_u002e_sroa_u002e_0_ = _e2449;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_step_u002e_sroa_u002e_0_ = _e2451;
                                                continue;
                                            } else {
                                                break;
                                            }
                                        }
                                        let _e2470 = out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                        if (_e2470 == 0u) {
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                        } else {
                                            let _e2477 = ((_e2342 * 36u) + _e59);
                                            let _e2482 = storage_0_4_[(_e2477 + 12u)];
                                            let _e2483 = bitcast<f32>(_e2482);
                                            let _e2488 = storage_0_4_[(_e2477 + 13u)];
                                            let _e2489 = bitcast<f32>(_e2488);
                                            let _e2494 = storage_0_4_[(_e2477 + 14u)];
                                            let _e2495 = bitcast<f32>(_e2494);
                                            let _e2498 = ((_e2347 * 36u) + _e59);
                                            let _e2500 = (_e2498 + 12u);
                                            let _e2503 = storage_0_4_[_e2500];
                                            let _e2506 = (_e2498 + 13u);
                                            let _e2509 = storage_0_4_[_e2506];
                                            let _e2512 = (_e2498 + 14u);
                                            let _e2515 = storage_0_4_[_e2512];
                                            let _e2517 = (bitcast<f32>(_e2503) - _e2483);
                                            let _e2518 = (bitcast<f32>(_e2509) - _e2489);
                                            let _e2519 = (bitcast<f32>(_e2515) - _e2495);
                                            let _e2522 = ((_e2352 * 36u) + _e59);
                                            let _e2527 = storage_0_4_[(_e2522 + 12u)];
                                            let _e2533 = storage_0_4_[(_e2522 + 13u)];
                                            let _e2539 = storage_0_4_[(_e2522 + 14u)];
                                            let _e2543 = storage_0_4_[_e2500];
                                            let _e2547 = storage_0_4_[_e2506];
                                            let _e2551 = storage_0_4_[_e2512];
                                            let _e2553 = (bitcast<f32>(_e2527) - bitcast<f32>(_e2543));
                                            let _e2554 = (bitcast<f32>(_e2533) - bitcast<f32>(_e2547));
                                            let _e2555 = (bitcast<f32>(_e2539) - bitcast<f32>(_e2551));
                                            let _e2557 = length(vec3<f32>(_e2517, _e2518, _e2519));
                                            let _e2559 = length(vec3<f32>(_e2553, _e2554, _e2555));
                                            if ((_e2557 <= 0.000001f) | (_e2559 <= 0.000001f)) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                            } else {
                                                let _e2567 = (_e2363 - _e2483);
                                                let _e2568 = (_e2375 - _e2489);
                                                let _e2569 = (_e2387 - _e2495);
                                                let _e2571 = length(vec3<f32>(_e2567, _e2568, _e2569));
                                                if !((_e2571 <= 0.000001f)) {
                                                    let _e2576 = (1f / _e2571);
                                                    let _e2577 = (_e2567 * _e2576);
                                                    let _e2578 = (_e2568 * _e2576);
                                                    let _e2579 = (_e2569 * _e2576);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[0u] = bitcast<u32>(_e2517);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[(0u + 1u)] = bitcast<u32>(_e2518);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[(0u + 2u)] = bitcast<u32>(_e2519);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[0u] = bitcast<u32>(_e2553);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[(0u + 1u)] = bitcast<u32>(_e2554);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[(0u + 2u)] = bitcast<u32>(_e2555);
                                                    let _e2608 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[0u];
                                                    let _e2609 = bitcast<f32>(_e2608);
                                                    let _e2614 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[(0u + 1u)];
                                                    let _e2615 = bitcast<f32>(_e2614);
                                                    let _e2620 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[(0u + 2u)];
                                                    let _e2621 = bitcast<f32>(_e2620);
                                                    let _e2624 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[0u];
                                                    let _e2625 = bitcast<f32>(_e2624);
                                                    let _e2630 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[(0u + 1u)];
                                                    let _e2631 = bitcast<f32>(_e2630);
                                                    let _e2636 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[(0u + 2u)];
                                                    let _e2637 = bitcast<f32>(_e2636);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[0u] = bitcast<u32>(cross(vec3<f32>(_e2609, _e2615, _e2621), vec3<f32>(_e2625, _e2631, _e2637)).x);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e2609, _e2615, _e2621), vec3<f32>(_e2625, _e2631, _e2637)).y);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e2609, _e2615, _e2621), vec3<f32>(_e2625, _e2631, _e2637)).z);
                                                    let _e2663 = (_e2557 * _e2559);
                                                    let _e2666 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[0u];
                                                    let _e2673 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[(0u + 1u)];
                                                    let _e2680 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[(0u + 2u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[0u] = bitcast<u32>((bitcast<f32>(_e2666) / _e2663));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[(0u + 1u)] = bitcast<u32>((bitcast<f32>(_e2673) / _e2663));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[(0u + 2u)] = bitcast<u32>((bitcast<f32>(_e2680) / _e2663));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[0u] = bitcast<u32>(_e2577);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[(0u + 1u)] = bitcast<u32>(_e2578);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[(0u + 2u)] = bitcast<u32>(_e2579);
                                                    let _e2711 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[0u];
                                                    let _e2712 = bitcast<f32>(_e2711);
                                                    let _e2717 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[(0u + 1u)];
                                                    let _e2718 = bitcast<f32>(_e2717);
                                                    let _e2723 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[(0u + 2u)];
                                                    let _e2724 = bitcast<f32>(_e2723);
                                                    let _e2727 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[0u];
                                                    let _e2728 = bitcast<f32>(_e2727);
                                                    let _e2733 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[(0u + 1u)];
                                                    let _e2734 = bitcast<f32>(_e2733);
                                                    let _e2739 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[(0u + 2u)];
                                                    let _e2740 = bitcast<f32>(_e2739);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u] = bitcast<u32>(cross(vec3<f32>(_e2712, _e2718, _e2724), vec3<f32>(_e2728, _e2734, _e2740)).x);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e2712, _e2718, _e2724), vec3<f32>(_e2728, _e2734, _e2740)).y);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e2712, _e2718, _e2724), vec3<f32>(_e2728, _e2734, _e2740)).z);
                                                    let _e2766 = (_e2517 / _e2557);
                                                    let _e2767 = (_e2518 / _e2557);
                                                    let _e2768 = (_e2519 / _e2557);
                                                    let _e2771 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u];
                                                    let _e2772 = bitcast<f32>(_e2771);
                                                    let _e2774 = (0u + 1u);
                                                    let _e2777 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2774];
                                                    let _e2778 = bitcast<f32>(_e2777);
                                                    let _e2780 = (0u + 2u);
                                                    let _e2783 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2780];
                                                    let _e2784 = bitcast<f32>(_e2783);
                                                    if !((dot(vec3<f32>(_e2772, _e2778, _e2784), vec3<f32>(_e2772, _e2778, _e2784)) <= 0.000000000001f)) {
                                                    } else {
                                                        let _e2793 = dot(vec3<f32>(_e2766, _e2767, _e2768), vec3<f32>(_e2577, _e2578, _e2579));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u] = bitcast<u32>((_e2766 - (_e2577 * _e2793)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2774] = bitcast<u32>((_e2767 - (_e2578 * _e2793)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2780] = bitcast<u32>((_e2768 - (_e2579 * _e2793)));
                                                    }
                                                    let _e2809 = (_e2553 / _e2559);
                                                    let _e2810 = (_e2554 / _e2559);
                                                    let _e2811 = (_e2555 / _e2559);
                                                    let _e2814 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u];
                                                    let _e2815 = bitcast<f32>(_e2814);
                                                    let _e2818 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2774];
                                                    let _e2819 = bitcast<f32>(_e2818);
                                                    let _e2822 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2780];
                                                    let _e2823 = bitcast<f32>(_e2822);
                                                    if !((dot(vec3<f32>(_e2815, _e2819, _e2823), vec3<f32>(_e2815, _e2819, _e2823)) <= 0.000000000001f)) {
                                                    } else {
                                                        let _e2832 = dot(vec3<f32>(_e2809, _e2810, _e2811), vec3<f32>(_e2577, _e2578, _e2579));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u] = bitcast<u32>((_e2809 - (_e2577 * _e2832)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2774] = bitcast<u32>((_e2810 - (_e2578 * _e2832)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2780] = bitcast<u32>((_e2811 - (_e2579 * _e2832)));
                                                    }
                                                    let _e2850 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u];
                                                    let _e2851 = bitcast<f32>(_e2850);
                                                    let _e2854 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2774];
                                                    let _e2855 = bitcast<f32>(_e2854);
                                                    let _e2858 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2780];
                                                    let _e2859 = bitcast<f32>(_e2858);
                                                    if !((dot(vec3<f32>(_e2851, _e2855, _e2859), vec3<f32>(_e2851, _e2855, _e2859)) <= 0.000000000001f)) {
                                                    } else {
                                                        let _e2874 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e2579) & 2147483648u)));
                                                        let _e2877 = (-1f / (_e2579 + _e2874));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u] = bitcast<u32>(((_e2577 * _e2578) * _e2877));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2774] = bitcast<u32>((_e2874 + ((_e2578 * _e2578) * _e2877)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2780] = bitcast<u32>(-(_e2578));
                                                    }
                                                    let _e2895 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u];
                                                    let _e2896 = bitcast<f32>(_e2895);
                                                    let _e2899 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2774];
                                                    let _e2900 = bitcast<f32>(_e2899);
                                                    let _e2903 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2780];
                                                    let _e2904 = bitcast<f32>(_e2903);
                                                    let _e2908 = (1f / length(vec3<f32>(_e2896, _e2900, _e2904)));
                                                    let _e2912 = (_e2557 - _e2559);
                                                    let _e2918 = (select(_e2912, -(_e2912), (_e2912 < 0f)) + 0.000001f);
                                                    let _e2921 = ((_e2557 + _e2559) + -0.000001f);
                                                    let _e2924 = clamp(_e2571, _e2918, select(_e2918, _e2921, (_e2921 > _e2918)));
                                                    let _e2937 = acos(clamp(((((_e2557 * _e2557) + (_e2924 * _e2924)) - (_e2559 * _e2559)) / ((_e2557 * 2f) * _e2924)), -1f, 1f));
                                                    let _e2938 = sin(_e2937);
                                                    let _e2939 = cos(_e2937);
                                                    let _e2946 = (((_e2896 * _e2908) * _e2938) + (_e2577 * _e2939));
                                                    let _e2947 = (((_e2900 * _e2908) * _e2938) + (_e2578 * _e2939));
                                                    let _e2948 = (((_e2904 * _e2908) * _e2938) + (_e2579 * _e2939));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[0u] = bitcast<u32>(_e2946);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[(0u + 1u)] = bitcast<u32>(_e2947);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[(0u + 2u)] = bitcast<u32>(_e2948);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[0u] = bitcast<u32>(((_e2577 * _e2924) - (_e2557 * _e2946)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[(0u + 1u)] = bitcast<u32>(((_e2578 * _e2924) - (_e2557 * _e2947)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[(0u + 2u)] = bitcast<u32>(((_e2579 * _e2924) - (_e2557 * _e2948)));
                                                    let _e2986 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[0u];
                                                    let _e2987 = bitcast<f32>(_e2986);
                                                    let _e2992 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[(0u + 1u)];
                                                    let _e2993 = bitcast<f32>(_e2992);
                                                    let _e2998 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[(0u + 2u)];
                                                    let _e2999 = bitcast<f32>(_e2998);
                                                    let _e3001 = length(vec3<f32>(_e2987, _e2993, _e2999));
                                                    if (_e3001 > 0f) {
                                                        if !((abs(_e3001) <= 3.4028235e38f)) {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u] = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)] = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)] = 0u;
                                                        } else {
                                                            let _e3020 = (1f / _e3001);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u] = bitcast<u32>((_e2987 * _e3020));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)] = bitcast<u32>((_e2993 * _e3020));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)] = bitcast<u32>((_e2999 * _e3020));
                                                        }
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u] = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)] = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)] = 0u;
                                                    }
                                                    let _e3050 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u];
                                                    let _e3058 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)];
                                                    let _e3068 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)];
                                                    if select(false, (bitcast<f32>(_e3068) == 0f), select(false, (bitcast<f32>(_e3058) == 0f), (bitcast<f32>(_e3050) == 0f))) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 0u;
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[0u] = bitcast<u32>(_e2766);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[(0u + 1u)] = bitcast<u32>(_e2767);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[(0u + 2u)] = bitcast<u32>(_e2768);
                                                        let _e3091 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[0u];
                                                        let _e3092 = bitcast<f32>(_e3091);
                                                        let _e3097 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[(0u + 1u)];
                                                        let _e3098 = bitcast<f32>(_e3097);
                                                        let _e3103 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[(0u + 2u)];
                                                        let _e3104 = bitcast<f32>(_e3103);
                                                        let _e3107 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[0u];
                                                        let _e3108 = bitcast<f32>(_e3107);
                                                        let _e3113 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[(0u + 1u)];
                                                        let _e3114 = bitcast<f32>(_e3113);
                                                        let _e3119 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[(0u + 2u)];
                                                        let _e3120 = bitcast<f32>(_e3119);
                                                        let _e3123 = dot(vec3<f32>(_e3092, _e3098, _e3104), vec3<f32>(_e3108, _e3114, _e3120));
                                                        if (_e3123 > 0.99999976f) {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        } else {
                                                            if (_e3123 < -0.99999976f) {
                                                                let _e3158 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e3104) & 2147483648u)));
                                                                let _e3161 = (-1f / (_e3104 + _e3158));
                                                                let _e3169 = sin(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e3169 * -(_e3098));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e3158 + ((_e3098 * _e3098) * _e3161)) * _e3169);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e3092 * _e3098) * _e3161) * _e3169);
                                                            } else {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e3123 + 1f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3092, _e3098, _e3104), vec3<f32>(_e3108, _e3114, _e3120)).z;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3092, _e3098, _e3104), vec3<f32>(_e3108, _e3114, _e3120)).y;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3092, _e3098, _e3104), vec3<f32>(_e3108, _e3114, _e3120)).x;
                                                            }
                                                        }
                                                        let _e3184 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3186 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3188 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3190 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_132_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3200 = (1f / sqrt(((_e3184 * _e3184) + ((_e3186 * _e3186) + ((_e3188 * _e3188) + (_e3190 * _e3190))))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[0u] = bitcast<u32>((_e3190 * _e3200));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 1u)] = bitcast<u32>((_e3188 * _e3200));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 2u)] = bitcast<u32>((_e3186 * _e3200));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 3u)] = bitcast<u32>((_e3184 * _e3200));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[0u] = bitcast<u32>(_e2809);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[(0u + 1u)] = bitcast<u32>(_e2810);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[(0u + 2u)] = bitcast<u32>(_e2811);
                                                        let _e3240 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 3u)];
                                                        let _e3241 = bitcast<f32>(_e3240);
                                                        let _e3244 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[0u];
                                                        let _e3245 = bitcast<f32>(_e3244);
                                                        let _e3250 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 1u)];
                                                        let _e3251 = bitcast<f32>(_e3250);
                                                        let _e3256 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 2u)];
                                                        let _e3257 = bitcast<f32>(_e3256);
                                                        let _e3262 = ((_e3241 * _e3241) - dot(vec3<f32>(_e3245, _e3251, _e3257), vec3<f32>(_e3245, _e3251, _e3257)));
                                                        let _e3265 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[0u];
                                                        let _e3266 = bitcast<f32>(_e3265);
                                                        let _e3271 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[(0u + 1u)];
                                                        let _e3272 = bitcast<f32>(_e3271);
                                                        let _e3277 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[(0u + 2u)];
                                                        let _e3278 = bitcast<f32>(_e3277);
                                                        let _e3286 = (dot(vec3<f32>(_e3266, _e3272, _e3278), vec3<f32>(_e3245, _e3251, _e3257)) * 2f);
                                                        let _e3306 = (_e3241 * 2f);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[0u] = bitcast<u32>(((_e3306 * cross(vec3<f32>(_e3245, _e3251, _e3257), vec3<f32>(_e3266, _e3272, _e3278)).x) + ((_e3262 * _e3266) + (_e3245 * _e3286))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[(0u + 1u)] = bitcast<u32>((((_e3262 * _e3272) + (_e3251 * _e3286)) + (_e3306 * cross(vec3<f32>(_e3245, _e3251, _e3257), vec3<f32>(_e3266, _e3272, _e3278)).y)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[(0u + 2u)] = bitcast<u32>((((_e3262 * _e3278) + (_e3257 * _e3286)) + (_e3306 * cross(vec3<f32>(_e3245, _e3251, _e3257), vec3<f32>(_e3266, _e3272, _e3278)).z)));
                                                        let _e3328 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[0u];
                                                        let _e3329 = bitcast<f32>(_e3328);
                                                        let _e3334 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[(0u + 1u)];
                                                        let _e3335 = bitcast<f32>(_e3334);
                                                        let _e3340 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[(0u + 2u)];
                                                        let _e3341 = bitcast<f32>(_e3340);
                                                        let _e3344 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u];
                                                        let _e3345 = bitcast<f32>(_e3344);
                                                        let _e3350 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)];
                                                        let _e3351 = bitcast<f32>(_e3350);
                                                        let _e3356 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)];
                                                        let _e3357 = bitcast<f32>(_e3356);
                                                        let _e3360 = dot(vec3<f32>(_e3329, _e3335, _e3341), vec3<f32>(_e3345, _e3351, _e3357));
                                                        if (_e3360 > 0.99999976f) {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        } else {
                                                            if (_e3360 < -0.99999976f) {
                                                                let _e3395 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e3341) & 2147483648u)));
                                                                let _e3398 = (-1f / (_e3341 + _e3395));
                                                                let _e3406 = sin(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e3406 * -(_e3335));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e3395 + ((_e3335 * _e3335) * _e3398)) * _e3406);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e3329 * _e3335) * _e3398) * _e3406);
                                                            } else {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e3360 + 1f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3329, _e3335, _e3341), vec3<f32>(_e3345, _e3351, _e3357)).z;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3329, _e3335, _e3341), vec3<f32>(_e3345, _e3351, _e3357)).y;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3329, _e3335, _e3341), vec3<f32>(_e3345, _e3351, _e3357)).x;
                                                            }
                                                        }
                                                        let _e3421 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3423 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3425 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3427 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_236_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3437 = (1f / sqrt(((_e3421 * _e3421) + ((_e3423 * _e3423) + ((_e3425 * _e3425) + (_e3427 * _e3427))))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[0u] = bitcast<u32>((_e3427 * _e3437));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 1u)] = bitcast<u32>((_e3425 * _e3437));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 2u)] = bitcast<u32>((_e3423 * _e3437));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 3u)] = bitcast<u32>((_e3421 * _e3437));
                                                        let _e3464 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[0u];
                                                        storage_0_4_[(_e2193 + 8u)] = _e3464;
                                                        let _e3473 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 1u)];
                                                        storage_0_4_[(_e2193 + 9u)] = _e3473;
                                                        let _e3482 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 2u)];
                                                        storage_0_4_[(_e2193 + 10u)] = _e3482;
                                                        let _e3491 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 3u)];
                                                        storage_0_4_[(_e2193 + 11u)] = _e3491;
                                                        let _e3498 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[0u];
                                                        storage_0_4_[(_e2193 + 12u)] = _e3498;
                                                        let _e3507 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 1u)];
                                                        storage_0_4_[(_e2193 + 13u)] = _e3507;
                                                        let _e3516 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 2u)];
                                                        storage_0_4_[(_e2193 + 14u)] = _e3516;
                                                        let _e3525 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 3u)];
                                                        storage_0_4_[(_e2193 + 15u)] = _e3525;
                                                        let _e3533 = storage_0_2_[((_e2342 * 20u) + _e54)];
                                                        if (_e3533 < _e2342) {
                                                            let _e3537 = ((_e3533 * 36u) + _e59);
                                                            let _e3542 = storage_0_4_[(_e3537 + 16u)];
                                                            let _e3547 = storage_0_4_[(_e3537 + 17u)];
                                                            let _e3552 = storage_0_4_[(_e3537 + 18u)];
                                                            let _e3557 = storage_0_4_[(_e3537 + 19u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_4 = _e3557;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_5 = _e3552;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_6 = _e3547;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_7 = _e3542;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_4 = 1065353216u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_5 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_6 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_7 = 0u;
                                                        }
                                                        let _e3571 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_4;
                                                        let _e3573 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_5;
                                                        let _e3575 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_6;
                                                        let _e3577 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_7;
                                                        storage_0_4_[_e2193] = _e3577;
                                                        storage_0_4_[(_e2193 + 1u)] = _e3575;
                                                        storage_0_4_[(_e2193 + 2u)] = _e3573;
                                                        storage_0_4_[(_e2193 + 3u)] = _e3571;
                                                        let _e3599 = storage_0_2_[((_e2347 * 20u) + _e54)];
                                                        if (_e3599 < _e2347) {
                                                            let _e3603 = ((_e3599 * 36u) + _e59);
                                                            let _e3608 = storage_0_4_[(_e3603 + 16u)];
                                                            let _e3613 = storage_0_4_[(_e3603 + 17u)];
                                                            let _e3618 = storage_0_4_[(_e3603 + 18u)];
                                                            let _e3623 = storage_0_4_[(_e3603 + 19u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_ = _e3623;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_1 = _e3618;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_2 = _e3613;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_3 = _e3608;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_ = 1065353216u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_1 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_2 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_3 = 0u;
                                                        }
                                                        let _e3637 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_;
                                                        let _e3639 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_1;
                                                        let _e3641 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_2;
                                                        let _e3643 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_3;
                                                        storage_0_4_[(_e2193 + 4u)] = _e3643;
                                                        storage_0_4_[(_e2193 + 5u)] = _e3641;
                                                        storage_0_4_[(_e2193 + 6u)] = _e3639;
                                                        storage_0_4_[(_e2193 + 7u)] = _e3637;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                    }
                                                    let _e3661 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e3661;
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
                    let _e3668 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_ret[0u] = _e3668;
                    let _e3673 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_ret[0u];
                    if (_e3673 == 0u) {
                    } else {
                        let _e3678 = storage_0_4_[_e2193];
                        let _e3679 = bitcast<f32>(_e3678);
                        let _e3682 = storage_0_4_[(_e2193 + 1u)];
                        let _e3683 = bitcast<f32>(_e3682);
                        let _e3686 = storage_0_4_[(_e2193 + 2u)];
                        let _e3687 = bitcast<f32>(_e3686);
                        let _e3690 = storage_0_4_[(_e2193 + 3u)];
                        let _e3691 = bitcast<f32>(_e3690);
                        let _e3694 = storage_0_4_[_e2209];
                        let _e3695 = bitcast<f32>(_e3694);
                        let _e3698 = storage_0_4_[_e2211];
                        let _e3699 = bitcast<f32>(_e3698);
                        let _e3702 = storage_0_4_[_e2213];
                        let _e3703 = bitcast<f32>(_e3702);
                        let _e3706 = storage_0_4_[_e2215];
                        let _e3707 = bitcast<f32>(_e3706);
                        let _e3710 = storage_0_4_[(_e2193 + 4u)];
                        let _e3711 = bitcast<f32>(_e3710);
                        let _e3714 = storage_0_4_[(_e2193 + 5u)];
                        let _e3715 = bitcast<f32>(_e3714);
                        let _e3718 = storage_0_4_[(_e2193 + 6u)];
                        let _e3719 = bitcast<f32>(_e3718);
                        let _e3722 = storage_0_4_[(_e2193 + 7u)];
                        let _e3723 = bitcast<f32>(_e3722);
                        let _e3730 = (((_e3699 * _e3719) + ((_e3707 * _e3711) + (_e3695 * _e3723))) - (_e3703 * _e3715));
                        let _e3737 = ((_e3703 * _e3711) + (((_e3707 * _e3715) - (_e3695 * _e3719)) + (_e3699 * _e3723)));
                        let _e3744 = ((_e3703 * _e3723) + (((_e3695 * _e3715) + (_e3707 * _e3719)) - (_e3699 * _e3711)));
                        let _e3751 = ((((_e3707 * _e3723) - (_e3695 * _e3711)) - (_e3699 * _e3715)) - (_e3703 * _e3719));
                        let _e3754 = storage_0_4_[_e2209];
                        let _e3755 = bitcast<f32>(_e3754);
                        let _e3758 = storage_0_4_[_e2211];
                        let _e3759 = bitcast<f32>(_e3758);
                        let _e3762 = storage_0_4_[_e2213];
                        let _e3763 = bitcast<f32>(_e3762);
                        let _e3766 = storage_0_4_[_e2215];
                        let _e3767 = bitcast<f32>(_e3766);
                        let _e3770 = storage_0_4_[(_e2193 + 12u)];
                        let _e3771 = bitcast<f32>(_e3770);
                        let _e3774 = storage_0_4_[(_e2193 + 13u)];
                        let _e3775 = bitcast<f32>(_e3774);
                        let _e3778 = storage_0_4_[(_e2193 + 14u)];
                        let _e3779 = bitcast<f32>(_e3778);
                        let _e3782 = storage_0_4_[(_e2193 + 15u)];
                        let _e3783 = bitcast<f32>(_e3782);
                        let _e3786 = ((_e2282 * 36u) + _e59);
                        let _e3788 = (_e3786 + 4u);
                        let _e3791 = storage_0_4_[_e3788];
                        let _e3792 = bitcast<f32>(_e3791);
                        let _e3794 = (_e3786 + 5u);
                        let _e3797 = storage_0_4_[_e3794];
                        let _e3798 = bitcast<f32>(_e3797);
                        let _e3800 = (_e3786 + 6u);
                        let _e3803 = storage_0_4_[_e3800];
                        let _e3804 = bitcast<f32>(_e3803);
                        let _e3806 = (_e3786 + 7u);
                        let _e3809 = storage_0_4_[_e3806];
                        let _e3810 = bitcast<f32>(_e3809);
                        root_local[0u] = _e3791;
                        root_local[(0u + 1u)] = _e3797;
                        root_local[(0u + 2u)] = _e3803;
                        root_local[(0u + 3u)] = _e3809;
                        let _e3821 = ((_e2287 * 36u) + _e59);
                        let _e3823 = (_e3821 + 4u);
                        let _e3826 = storage_0_4_[_e3823];
                        let _e3827 = bitcast<f32>(_e3826);
                        let _e3829 = (_e3821 + 5u);
                        let _e3832 = storage_0_4_[_e3829];
                        let _e3833 = bitcast<f32>(_e3832);
                        let _e3835 = (_e3821 + 6u);
                        let _e3838 = storage_0_4_[_e3835];
                        let _e3839 = bitcast<f32>(_e3838);
                        let _e3841 = (_e3821 + 7u);
                        let _e3844 = storage_0_4_[_e3841];
                        let _e3845 = bitcast<f32>(_e3844);
                        mid_local[0u] = _e3826;
                        mid_local[(0u + 1u)] = _e3832;
                        mid_local[(0u + 2u)] = _e3838;
                        mid_local[(0u + 3u)] = _e3844;
                        let _e3860 = ((((_e3679 * _e3679) + (_e3683 * _e3683)) + (_e3687 * _e3687)) + (_e3691 * _e3691));
                        let _e3862 = (-(_e3679) / _e3860);
                        let _e3864 = (-(_e3683) / _e3860);
                        let _e3866 = (-(_e3687) / _e3860);
                        let _e3867 = (_e3691 / _e3860);
                        let _e3874 = (((_e3864 * _e3763) + ((_e3867 * _e3755) + (_e3862 * _e3767))) - (_e3866 * _e3759));
                        let _e3881 = ((_e3866 * _e3755) + (((_e3867 * _e3759) - (_e3862 * _e3763)) + (_e3864 * _e3767)));
                        let _e3888 = ((_e3866 * _e3767) + (((_e3862 * _e3759) + (_e3867 * _e3763)) - (_e3864 * _e3755)));
                        let _e3895 = ((((_e3867 * _e3767) - (_e3862 * _e3755)) - (_e3864 * _e3759)) - (_e3866 * _e3763));
                        let _e3902 = (((_e3881 * _e3687) + ((_e3895 * _e3679) + (_e3874 * _e3691))) - (_e3888 * _e3683));
                        let _e3909 = ((_e3888 * _e3679) + ((_e3881 * _e3691) + ((_e3895 * _e3683) - (_e3874 * _e3687))));
                        let _e3916 = ((_e3888 * _e3691) + (((_e3874 * _e3683) + (_e3895 * _e3687)) - (_e3881 * _e3679)));
                        let _e3923 = ((((_e3895 * _e3691) - (_e3874 * _e3679)) - (_e3881 * _e3683)) - (_e3888 * _e3687));
                        solved_root[0u] = bitcast<u32>((((_e3909 * _e3804) + ((_e3923 * _e3792) + (_e3902 * _e3810))) - (_e3916 * _e3798)));
                        solved_root[(0u + 1u)] = bitcast<u32>(((_e3916 * _e3792) + (((_e3923 * _e3798) - (_e3902 * _e3804)) + (_e3909 * _e3810))));
                        solved_root[(0u + 2u)] = bitcast<u32>(((_e3916 * _e3810) + (((_e3902 * _e3798) + (_e3923 * _e3804)) - (_e3909 * _e3792))));
                        solved_root[(0u + 3u)] = bitcast<u32>(((((_e3923 * _e3810) - (_e3902 * _e3792)) - (_e3909 * _e3798)) - (_e3916 * _e3804)));
                        let _e3970 = ((_e3751 * _e3751) + ((_e3744 * _e3744) + ((_e3737 * _e3737) + (_e3730 * _e3730))));
                        let _e3972 = (-(_e3730) / _e3970);
                        let _e3974 = (-(_e3737) / _e3970);
                        let _e3976 = (-(_e3744) / _e3970);
                        let _e3977 = (_e3751 / _e3970);
                        let _e3984 = (((_e3974 * _e3779) + ((_e3977 * _e3771) + (_e3972 * _e3783))) - (_e3976 * _e3775));
                        let _e3991 = ((_e3976 * _e3771) + ((_e3974 * _e3783) + ((_e3977 * _e3775) - (_e3972 * _e3779))));
                        let _e3998 = ((_e3976 * _e3783) + (((_e3972 * _e3775) + (_e3977 * _e3779)) - (_e3974 * _e3771)));
                        let _e4005 = ((((_e3977 * _e3783) - (_e3972 * _e3771)) - (_e3974 * _e3775)) - (_e3976 * _e3779));
                        let _e4012 = (((_e3744 * _e3991) + ((_e3730 * _e4005) + (_e3751 * _e3984))) - (_e3737 * _e3998));
                        let _e4019 = ((_e3730 * _e3998) + ((_e3751 * _e3991) + ((_e3737 * _e4005) - (_e3744 * _e3984))));
                        let _e4026 = ((_e3751 * _e3998) + (((_e3737 * _e3984) + (_e3744 * _e4005)) - (_e3730 * _e3991)));
                        let _e4033 = ((((_e3751 * _e4005) - (_e3730 * _e3984)) - (_e3737 * _e3991)) - (_e3744 * _e3998));
                        solved_mid[0u] = bitcast<u32>((((_e4019 * _e3839) + ((_e4033 * _e3827) + (_e4012 * _e3845))) - (_e4026 * _e3833)));
                        solved_mid[(0u + 1u)] = bitcast<u32>(((_e4026 * _e3827) + (((_e4033 * _e3833) - (_e4012 * _e3839)) + (_e4019 * _e3845))));
                        solved_mid[(0u + 2u)] = bitcast<u32>(((_e4026 * _e3845) + (((_e4012 * _e3833) + (_e4033 * _e3839)) - (_e4019 * _e3827))));
                        solved_mid[(0u + 3u)] = bitcast<u32>(((((_e4033 * _e3845) - (_e4012 * _e3827)) - (_e4019 * _e3833)) - (_e4026 * _e3839)));
                        if !((_e2298 >= 1f)) {
                            let _e4079 = root_local[0u];
                            let _e4080 = bitcast<f32>(_e4079);
                            let _e4083 = solved_root[0u];
                            let _e4084 = bitcast<f32>(_e4083);
                            let _e4090 = root_local[(0u + 1u)];
                            let _e4091 = bitcast<f32>(_e4090);
                            let _e4096 = solved_root[(0u + 1u)];
                            let _e4097 = bitcast<f32>(_e4096);
                            let _e4104 = root_local[(0u + 2u)];
                            let _e4105 = bitcast<f32>(_e4104);
                            let _e4110 = solved_root[(0u + 2u)];
                            let _e4111 = bitcast<f32>(_e4110);
                            let _e4118 = root_local[(0u + 3u)];
                            let _e4119 = bitcast<f32>(_e4118);
                            let _e4124 = solved_root[(0u + 3u)];
                            let _e4125 = bitcast<f32>(_e4124);
                            let _e4127 = ((((_e4080 * _e4084) + (_e4091 * _e4097)) + (_e4105 * _e4111)) + (_e4119 * _e4125));
                            if (_e4127 < 0f) {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e4125);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e4111);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e4097);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e4084);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e4127);
                            } else {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e4125;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e4111;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e4097;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e4084;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e4127;
                            }
                            let _e4146 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                            let _e4148 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                            let _e4150 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                            let _e4152 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                            let _e4154 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                            if (_e4154 > 0.9999999f) {
                                let _e4158 = (1f - _e2298);
                                let _e4161 = ((_e4158 * _e4080) + (_e2298 * _e4152));
                                let _e4164 = ((_e4158 * _e4091) + (_e2298 * _e4150));
                                let _e4167 = ((_e4158 * _e4105) + (_e2298 * _e4148));
                                let _e4170 = ((_e4158 * _e4119) + (_e2298 * _e4146));
                                let _e4180 = (1f / sqrt(((_e4170 * _e4170) + ((_e4167 * _e4167) + ((_e4164 * _e4164) + (_e4161 * _e4161))))));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4170 * _e4180);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e4167 * _e4180);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e4164 * _e4180);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e4161 * _e4180);
                            } else {
                                let _e4195 = select(_e4154, -(_e4154), (_e4154 < 0f));
                                let _e4197 = (1f - _e4195);
                                let _e4225 = (((_e4195 * ((_e4195 * ((_e4195 * ((_e4195 * ((_e4195 * ((_e4195 * (0.00667009f - (_e4195 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e4197, 0f, (_e4197 < 0f))));
                                let _e4228 = select(_e4225, (3.1415927f - _e4225), !((_e4154 >= 0f)));
                                let _e4232 = sin(((1f - _e2298) * _e4228));
                                let _e4234 = sin((_e2298 * _e4228));
                                let _e4237 = (1f / sin(_e4228));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e4119 * _e4232) + (_e4146 * _e4234)) * _e4237);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e4105 * _e4232) + (_e4148 * _e4234)) * _e4237);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e4091 * _e4232) + (_e4150 * _e4234)) * _e4237);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4080 * _e4232) + (_e4152 * _e4234)) * _e4237);
                            }
                            let _e4259 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                            let _e4261 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                            let _e4263 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                            let _e4265 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                            root_value[0u] = bitcast<u32>(_e4265);
                            root_value[(0u + 1u)] = bitcast<u32>(_e4263);
                            root_value[(0u + 2u)] = bitcast<u32>(_e4261);
                            root_value[(0u + 3u)] = bitcast<u32>(_e4259);
                            let _e4286 = mid_local[0u];
                            let _e4287 = bitcast<f32>(_e4286);
                            let _e4290 = solved_mid[0u];
                            let _e4291 = bitcast<f32>(_e4290);
                            let _e4297 = mid_local[(0u + 1u)];
                            let _e4298 = bitcast<f32>(_e4297);
                            let _e4303 = solved_mid[(0u + 1u)];
                            let _e4304 = bitcast<f32>(_e4303);
                            let _e4311 = mid_local[(0u + 2u)];
                            let _e4312 = bitcast<f32>(_e4311);
                            let _e4317 = solved_mid[(0u + 2u)];
                            let _e4318 = bitcast<f32>(_e4317);
                            let _e4325 = mid_local[(0u + 3u)];
                            let _e4326 = bitcast<f32>(_e4325);
                            let _e4331 = solved_mid[(0u + 3u)];
                            let _e4332 = bitcast<f32>(_e4331);
                            let _e4334 = ((((_e4287 * _e4291) + (_e4298 * _e4304)) + (_e4312 * _e4318)) + (_e4326 * _e4332));
                            if (_e4334 < 0f) {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e4332);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e4318);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e4304);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e4291);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e4334);
                            } else {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e4332;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e4318;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e4304;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e4291;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e4334;
                            }
                            let _e4353 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                            let _e4355 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                            let _e4357 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                            let _e4359 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                            let _e4361 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                            if (_e4361 > 0.9999999f) {
                                let _e4365 = (1f - _e2298);
                                let _e4368 = ((_e4365 * _e4287) + (_e2298 * _e4359));
                                let _e4371 = ((_e4365 * _e4298) + (_e2298 * _e4357));
                                let _e4374 = ((_e4365 * _e4312) + (_e2298 * _e4355));
                                let _e4377 = ((_e4365 * _e4326) + (_e2298 * _e4353));
                                let _e4387 = (1f / sqrt(((_e4377 * _e4377) + ((_e4374 * _e4374) + ((_e4371 * _e4371) + (_e4368 * _e4368))))));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4377 * _e4387);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e4374 * _e4387);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e4371 * _e4387);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e4368 * _e4387);
                            } else {
                                let _e4402 = select(_e4361, -(_e4361), (_e4361 < 0f));
                                let _e4404 = (1f - _e4402);
                                let _e4432 = (((_e4402 * ((_e4402 * ((_e4402 * ((_e4402 * ((_e4402 * ((_e4402 * (0.00667009f - (_e4402 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e4404, 0f, (_e4404 < 0f))));
                                let _e4435 = select(_e4432, (3.1415927f - _e4432), !((_e4361 >= 0f)));
                                let _e4439 = sin(((1f - _e2298) * _e4435));
                                let _e4441 = sin((_e2298 * _e4435));
                                let _e4444 = (1f / sin(_e4435));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e4326 * _e4439) + (_e4353 * _e4441)) * _e4444);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e4312 * _e4439) + (_e4355 * _e4441)) * _e4444);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e4298 * _e4439) + (_e4357 * _e4441)) * _e4444);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4287 * _e4439) + (_e4359 * _e4441)) * _e4444);
                            }
                            let _e4466 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                            let _e4468 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                            let _e4470 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                            let _e4472 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_151_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                            mid_value[0u] = bitcast<u32>(_e4472);
                            mid_value[(0u + 1u)] = bitcast<u32>(_e4470);
                            mid_value[(0u + 2u)] = bitcast<u32>(_e4468);
                            mid_value[(0u + 3u)] = bitcast<u32>(_e4466);
                        } else {
                            let _e4493 = solved_root[0u];
                            root_value[0u] = _e4493;
                            let _e4500 = solved_root[(0u + 1u)];
                            root_value[(0u + 1u)] = _e4500;
                            let _e4509 = solved_root[(0u + 2u)];
                            root_value[(0u + 2u)] = _e4509;
                            let _e4518 = solved_root[(0u + 3u)];
                            root_value[(0u + 3u)] = _e4518;
                            let _e4525 = solved_mid[0u];
                            mid_value[0u] = _e4525;
                            let _e4532 = solved_mid[(0u + 1u)];
                            mid_value[(0u + 1u)] = _e4532;
                            let _e4541 = solved_mid[(0u + 2u)];
                            mid_value[(0u + 2u)] = _e4541;
                            let _e4550 = solved_mid[(0u + 3u)];
                            mid_value[(0u + 3u)] = _e4550;
                        }
                        let _e4557 = root_value[0u];
                        storage_0_4_[_e3788] = _e4557;
                        let _e4562 = root_value[(0u + 1u)];
                        storage_0_4_[_e3794] = _e4562;
                        let _e4567 = root_value[(0u + 2u)];
                        storage_0_4_[_e3800] = _e4567;
                        let _e4572 = root_value[(0u + 3u)];
                        storage_0_4_[_e3806] = _e4572;
                        let _e4577 = mid_value[0u];
                        storage_0_4_[_e3823] = _e4577;
                        let _e4582 = mid_value[(0u + 1u)];
                        storage_0_4_[_e3829] = _e4582;
                        let _e4587 = mid_value[(0u + 2u)];
                        storage_0_4_[_e3835] = _e4587;
                        let _e4592 = mid_value[(0u + 3u)];
                        storage_0_4_[_e3841] = _e4592;
                    }
                }
                case 1u: {
                    let _e4599 = storage_0_3_[(_e2274 + 1u)];
                    let _e4604 = storage_0_3_[(_e2274 + 12u)];
                    let _e4605 = bitcast<f32>(_e4604);
                    let _e4610 = storage_0_3_[(_e2274 + 4u)];
                    let _e4611 = bitcast<f32>(_e4610);
                    let _e4616 = storage_0_3_[(_e2274 + 5u)];
                    let _e4617 = bitcast<f32>(_e4616);
                    let _e4622 = storage_0_3_[(_e2274 + 6u)];
                    let _e4623 = bitcast<f32>(_e4622);
                    let _e4628 = storage_0_3_[(_e2274 + 8u)];
                    let _e4629 = bitcast<f32>(_e4628);
                    let _e4634 = storage_0_3_[(_e2274 + 9u)];
                    let _e4635 = bitcast<f32>(_e4634);
                    let _e4640 = storage_0_3_[(_e2274 + 10u)];
                    let _e4641 = bitcast<f32>(_e4640);
                    aim[0u] = _e4628;
                    aim[(0u + 1u)] = _e4634;
                    aim[(0u + 2u)] = _e4640;
                    if ((_e4599 >= _e74) | (_e4605 <= 0f)) {
                    } else {
                        if !((abs(_e4611) <= 3.4028235e38f)) {
                        } else {
                            if !((abs(_e4617) <= 3.4028235e38f)) {
                            } else {
                                if !((abs(_e4623) <= 3.4028235e38f)) {
                                } else {
                                    if ((!((abs(_e4629) <= 3.4028235e38f)) | !((abs(_e4635) <= 3.4028235e38f))) | !((abs(_e4641) <= 3.4028235e38f))) {
                                    } else {
                                        if (dot(vec3<f32>(_e4629, _e4635, _e4641), vec3<f32>(_e4629, _e4635, _e4641)) > 0.000000000001f) {
                                            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                            let _e4685 = ((_e4599 * 36u) + _e59);
                                            let _e4690 = storage_0_4_[(_e4685 + 12u)];
                                            let _e4696 = storage_0_4_[(_e4685 + 13u)];
                                            let _e4702 = storage_0_4_[(_e4685 + 14u)];
                                            let _e4704 = (_e4611 - bitcast<f32>(_e4690));
                                            let _e4705 = (_e4617 - bitcast<f32>(_e4696));
                                            let _e4706 = (_e4623 - bitcast<f32>(_e4702));
                                            offset[0u] = bitcast<u32>(_e4704);
                                            offset[(0u + 1u)] = bitcast<u32>(_e4705);
                                            offset[(0u + 2u)] = bitcast<u32>(_e4706);
                                            let _e4720 = storage_0_4_[(_e4685 + 16u)];
                                            let _e4725 = storage_0_4_[(_e4685 + 17u)];
                                            let _e4730 = storage_0_4_[(_e4685 + 18u)];
                                            let _e4735 = storage_0_4_[(_e4685 + 19u)];
                                            _29_[0u] = _e4720;
                                            _29_[(0u + 1u)] = _e4725;
                                            _29_[(0u + 2u)] = _e4730;
                                            _29_[(0u + 3u)] = _e4735;
                                            let _e4748 = _29_[(0u + 3u)];
                                            let _e4749 = bitcast<f32>(_e4748);
                                            let _e4752 = _29_[0u];
                                            let _e4753 = bitcast<f32>(_e4752);
                                            let _e4758 = _29_[(0u + 1u)];
                                            let _e4759 = bitcast<f32>(_e4758);
                                            let _e4764 = _29_[(0u + 2u)];
                                            let _e4765 = bitcast<f32>(_e4764);
                                            let _e4770 = ((_e4749 * _e4749) - dot(vec3<f32>(_e4753, _e4759, _e4765), vec3<f32>(_e4753, _e4759, _e4765)));
                                            let _e4773 = aim[0u];
                                            let _e4774 = bitcast<f32>(_e4773);
                                            let _e4779 = aim[(0u + 1u)];
                                            let _e4780 = bitcast<f32>(_e4779);
                                            let _e4785 = aim[(0u + 2u)];
                                            let _e4786 = bitcast<f32>(_e4785);
                                            let _e4794 = (dot(vec3<f32>(_e4774, _e4780, _e4786), vec3<f32>(_e4753, _e4759, _e4765)) * 2f);
                                            let _e4814 = (_e4749 * 2f);
                                            current_1[0u] = bitcast<u32>(((_e4814 * cross(vec3<f32>(_e4753, _e4759, _e4765), vec3<f32>(_e4774, _e4780, _e4786)).x) + ((_e4770 * _e4774) + (_e4753 * _e4794))));
                                            current_1[(0u + 1u)] = bitcast<u32>((((_e4770 * _e4780) + (_e4759 * _e4794)) + (_e4814 * cross(vec3<f32>(_e4753, _e4759, _e4765), vec3<f32>(_e4774, _e4780, _e4786)).y)));
                                            current_1[(0u + 2u)] = bitcast<u32>((((_e4770 * _e4786) + (_e4765 * _e4794)) + (_e4814 * cross(vec3<f32>(_e4753, _e4759, _e4765), vec3<f32>(_e4774, _e4780, _e4786)).z)));
                                            if ((!((abs(_e4704) <= 3.4028235e38f)) | !((abs(_e4705) <= 3.4028235e38f))) | !((abs(_e4706) <= 3.4028235e38f))) {
                                            } else {
                                                if (dot(vec3<f32>(_e4704, _e4705, _e4706), vec3<f32>(_e4704, _e4705, _e4706)) > 0.000000000001f) {
                                                    let _e4855 = current_1[0u];
                                                    let _e4856 = bitcast<f32>(_e4855);
                                                    let _e4859 = current_1[(0u + 1u)];
                                                    let _e4860 = bitcast<f32>(_e4859);
                                                    let _e4863 = current_1[(0u + 2u)];
                                                    let _e4864 = bitcast<f32>(_e4863);
                                                    if ((!((abs(_e4856) <= 3.4028235e38f)) | !((abs(_e4860) <= 3.4028235e38f))) | !((abs(_e4864) <= 3.4028235e38f))) {
                                                    } else {
                                                        if (dot(vec3<f32>(_e4856, _e4860, _e4864), vec3<f32>(_e4856, _e4860, _e4864)) > 0.000000000001f) {
                                                            let _e4889 = current_1[0u];
                                                            let _e4890 = bitcast<f32>(_e4889);
                                                            let _e4895 = current_1[(0u + 1u)];
                                                            let _e4896 = bitcast<f32>(_e4895);
                                                            let _e4901 = current_1[(0u + 2u)];
                                                            let _e4902 = bitcast<f32>(_e4901);
                                                            let _e4906 = (1f / length(vec3<f32>(_e4890, _e4896, _e4902)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[0u] = bitcast<u32>((_e4890 * _e4906));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 1u)] = bitcast<u32>((_e4896 * _e4906));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 2u)] = bitcast<u32>((_e4902 * _e4906));
                                                            let _e4925 = offset[0u];
                                                            let _e4926 = bitcast<f32>(_e4925);
                                                            let _e4931 = offset[(0u + 1u)];
                                                            let _e4932 = bitcast<f32>(_e4931);
                                                            let _e4937 = offset[(0u + 2u)];
                                                            let _e4938 = bitcast<f32>(_e4937);
                                                            let _e4942 = (1f / length(vec3<f32>(_e4926, _e4932, _e4938)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[0u] = bitcast<u32>((_e4926 * _e4942));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 1u)] = bitcast<u32>((_e4932 * _e4942));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 2u)] = bitcast<u32>((_e4938 * _e4942));
                                                            let _e4961 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[0u];
                                                            let _e4962 = bitcast<f32>(_e4961);
                                                            let _e4967 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 1u)];
                                                            let _e4968 = bitcast<f32>(_e4967);
                                                            let _e4973 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 2u)];
                                                            let _e4974 = bitcast<f32>(_e4973);
                                                            let _e4977 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[0u];
                                                            let _e4978 = bitcast<f32>(_e4977);
                                                            let _e4983 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 1u)];
                                                            let _e4984 = bitcast<f32>(_e4983);
                                                            let _e4989 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 2u)];
                                                            let _e4990 = bitcast<f32>(_e4989);
                                                            let _e4993 = dot(vec3<f32>(_e4962, _e4968, _e4974), vec3<f32>(_e4978, _e4984, _e4990));
                                                            if (_e4993 > 0.99999976f) {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            } else {
                                                                if (_e4993 < -0.99999976f) {
                                                                    let _e5028 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e4974) & 2147483648u)));
                                                                    let _e5031 = (-1f / (_e4974 + _e5028));
                                                                    let _e5039 = sin(1.5707964f);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e5039 * -(_e4968));
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e5028 + ((_e4968 * _e4968) * _e5031)) * _e5039);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4962 * _e4968) * _e5031) * _e5039);
                                                                } else {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4993 + 1f);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e4962, _e4968, _e4974), vec3<f32>(_e4978, _e4984, _e4990)).z;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e4962, _e4968, _e4974), vec3<f32>(_e4978, _e4984, _e4990)).y;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e4962, _e4968, _e4974), vec3<f32>(_e4978, _e4984, _e4990)).x;
                                                                }
                                                            }
                                                            let _e5054 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5056 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5058 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5060 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5070 = (1f / sqrt(((_e5054 * _e5054) + ((_e5056 * _e5056) + ((_e5058 * _e5058) + (_e5060 * _e5060))))));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[0u] = bitcast<u32>((_e5060 * _e5070));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 1u)] = bitcast<u32>((_e5058 * _e5070));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 2u)] = bitcast<u32>((_e5056 * _e5070));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 3u)] = bitcast<u32>((_e5054 * _e5070));
                                                            let _e5098 = storage_0_2_[((_e4599 * 20u) + _e54)];
                                                            if (_e5098 < _e4599) {
                                                                let _e5102 = ((_e5098 * 36u) + _e59);
                                                                let _e5107 = storage_0_4_[(_e5102 + 16u)];
                                                                let _e5113 = storage_0_4_[(_e5102 + 17u)];
                                                                let _e5119 = storage_0_4_[(_e5102 + 18u)];
                                                                let _e5125 = storage_0_4_[(_e5102 + 19u)];
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5125);
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5119);
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5113);
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5107);
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            }
                                                            let _e5140 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5142 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5144 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5146 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5153 = ((_e5140 * _e5140) + ((_e5142 * _e5142) + ((_e5144 * _e5144) + (_e5146 * _e5146))));
                                                            let _e5155 = (-(_e5146) / _e5153);
                                                            let _e5157 = (-(_e5144) / _e5153);
                                                            let _e5159 = (-(_e5142) / _e5153);
                                                            let _e5160 = (_e5140 / _e5153);
                                                            let _e5163 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[0u];
                                                            let _e5164 = bitcast<f32>(_e5163);
                                                            let _e5169 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 1u)];
                                                            let _e5170 = bitcast<f32>(_e5169);
                                                            let _e5175 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 2u)];
                                                            let _e5176 = bitcast<f32>(_e5175);
                                                            let _e5181 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 3u)];
                                                            let _e5182 = bitcast<f32>(_e5181);
                                                            let _e5189 = (((_e5176 * _e5157) + ((_e5164 * _e5160) + (_e5182 * _e5155))) - (_e5170 * _e5159));
                                                            let _e5196 = ((_e5164 * _e5159) + ((_e5182 * _e5157) + ((_e5170 * _e5160) - (_e5176 * _e5155))));
                                                            let _e5203 = ((_e5182 * _e5159) + (((_e5170 * _e5155) + (_e5176 * _e5160)) - (_e5164 * _e5157)));
                                                            let _e5210 = ((((_e5182 * _e5160) - (_e5164 * _e5155)) - (_e5170 * _e5157)) - (_e5176 * _e5159));
                                                            let _e5213 = ((_e4599 * 36u) + _e59);
                                                            let _e5218 = storage_0_4_[(_e5213 + 16u)];
                                                            let _e5219 = bitcast<f32>(_e5218);
                                                            let _e5224 = storage_0_4_[(_e5213 + 17u)];
                                                            let _e5225 = bitcast<f32>(_e5224);
                                                            let _e5230 = storage_0_4_[(_e5213 + 18u)];
                                                            let _e5231 = bitcast<f32>(_e5230);
                                                            let _e5236 = storage_0_4_[(_e5213 + 19u)];
                                                            let _e5237 = bitcast<f32>(_e5236);
                                                            solved_1[0u] = bitcast<u32>((((_e5196 * _e5231) + ((_e5210 * _e5219) + (_e5189 * _e5237))) - (_e5203 * _e5225)));
                                                            solved_1[(0u + 1u)] = bitcast<u32>(((_e5203 * _e5219) + ((_e5196 * _e5237) + ((_e5210 * _e5225) - (_e5189 * _e5231)))));
                                                            solved_1[(0u + 2u)] = bitcast<u32>(((_e5203 * _e5237) + (((_e5189 * _e5225) + (_e5210 * _e5231)) - (_e5196 * _e5219))));
                                                            solved_1[(0u + 3u)] = bitcast<u32>(((((_e5210 * _e5237) - (_e5189 * _e5219)) - (_e5196 * _e5225)) - (_e5203 * _e5231)));
                                                            let _e5285 = (_e4685 + 4u);
                                                            let _e5288 = storage_0_4_[_e5285];
                                                            let _e5290 = (_e4685 + 5u);
                                                            let _e5293 = storage_0_4_[_e5290];
                                                            let _e5295 = (_e4685 + 6u);
                                                            let _e5298 = storage_0_4_[_e5295];
                                                            let _e5300 = (_e4685 + 7u);
                                                            let _e5303 = storage_0_4_[_e5300];
                                                            local_1[0u] = _e5288;
                                                            local_1[(0u + 1u)] = _e5293;
                                                            local_1[(0u + 2u)] = _e5298;
                                                            local_1[(0u + 3u)] = _e5303;
                                                            if !((_e4605 >= 1f)) {
                                                                let _e5317 = local_1[0u];
                                                                let _e5318 = bitcast<f32>(_e5317);
                                                                let _e5321 = solved_1[0u];
                                                                let _e5322 = bitcast<f32>(_e5321);
                                                                let _e5328 = local_1[(0u + 1u)];
                                                                let _e5329 = bitcast<f32>(_e5328);
                                                                let _e5334 = solved_1[(0u + 1u)];
                                                                let _e5335 = bitcast<f32>(_e5334);
                                                                let _e5342 = local_1[(0u + 2u)];
                                                                let _e5343 = bitcast<f32>(_e5342);
                                                                let _e5348 = solved_1[(0u + 2u)];
                                                                let _e5349 = bitcast<f32>(_e5348);
                                                                let _e5356 = local_1[(0u + 3u)];
                                                                let _e5357 = bitcast<f32>(_e5356);
                                                                let _e5362 = solved_1[(0u + 3u)];
                                                                let _e5363 = bitcast<f32>(_e5362);
                                                                let _e5365 = ((((_e5318 * _e5322) + (_e5329 * _e5335)) + (_e5343 * _e5349)) + (_e5357 * _e5363));
                                                                if (_e5365 < 0f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e5363);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e5349);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e5335);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e5322);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e5365);
                                                                } else {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e5363;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e5349;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e5335;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e5322;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e5365;
                                                                }
                                                                let _e5384 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5386 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5388 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5390 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5392 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                                if (_e5392 > 0.9999999f) {
                                                                    let _e5396 = (1f - _e4605);
                                                                    let _e5399 = ((_e5396 * _e5318) + (_e4605 * _e5390));
                                                                    let _e5402 = ((_e5396 * _e5329) + (_e4605 * _e5388));
                                                                    let _e5405 = ((_e5396 * _e5343) + (_e4605 * _e5386));
                                                                    let _e5408 = ((_e5396 * _e5357) + (_e4605 * _e5384));
                                                                    let _e5418 = (1f / sqrt(((_e5408 * _e5408) + ((_e5405 * _e5405) + ((_e5402 * _e5402) + (_e5399 * _e5399))))));
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e5408 * _e5418);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e5405 * _e5418);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e5402 * _e5418);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e5399 * _e5418);
                                                                } else {
                                                                    let _e5433 = select(_e5392, -(_e5392), (_e5392 < 0f));
                                                                    let _e5435 = (1f - _e5433);
                                                                    let _e5463 = (((_e5433 * ((_e5433 * ((_e5433 * ((_e5433 * ((_e5433 * ((_e5433 * (0.00667009f - (_e5433 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e5435, 0f, (_e5435 < 0f))));
                                                                    let _e5466 = select(_e5463, (3.1415927f - _e5463), !((_e5392 >= 0f)));
                                                                    let _e5470 = sin(((1f - _e4605) * _e5466));
                                                                    let _e5472 = sin((_e4605 * _e5466));
                                                                    let _e5475 = (1f / sin(_e5466));
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e5357 * _e5470) + (_e5384 * _e5472)) * _e5475);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e5343 * _e5470) + (_e5386 * _e5472)) * _e5475);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e5329 * _e5470) + (_e5388 * _e5472)) * _e5475);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e5318 * _e5470) + (_e5390 * _e5472)) * _e5475);
                                                                }
                                                                let _e5497 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5499 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5501 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5503 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                value[0u] = bitcast<u32>(_e5503);
                                                                value[(0u + 1u)] = bitcast<u32>(_e5501);
                                                                value[(0u + 2u)] = bitcast<u32>(_e5499);
                                                                value[(0u + 3u)] = bitcast<u32>(_e5497);
                                                            } else {
                                                                let _e5524 = solved_1[0u];
                                                                value[0u] = _e5524;
                                                                let _e5531 = solved_1[(0u + 1u)];
                                                                value[(0u + 1u)] = _e5531;
                                                                let _e5540 = solved_1[(0u + 2u)];
                                                                value[(0u + 2u)] = _e5540;
                                                                let _e5549 = solved_1[(0u + 3u)];
                                                                value[(0u + 3u)] = _e5549;
                                                            }
                                                            let _e5556 = value[0u];
                                                            storage_0_4_[_e5285] = _e5556;
                                                            let _e5561 = value[(0u + 1u)];
                                                            storage_0_4_[_e5290] = _e5561;
                                                            let _e5566 = value[(0u + 2u)];
                                                            storage_0_4_[_e5295] = _e5566;
                                                            let _e5571 = value[(0u + 3u)];
                                                            storage_0_4_[_e5300] = _e5571;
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
                    let _e5575 = (_e2274 + 1u);
                    let _e5578 = storage_0_3_[_e5575];
                    let _e5580 = (_e2274 + 2u);
                    let _e5583 = storage_0_3_[_e5580];
                    let _e5588 = storage_0_3_[(_e2274 + 12u)];
                    let _e5589 = bitcast<f32>(_e5588);
                    let _e5591 = (_e2274 + 4u);
                    let _e5594 = storage_0_3_[_e5591];
                    let _e5595 = bitcast<f32>(_e5594);
                    let _e5597 = (_e2274 + 5u);
                    let _e5600 = storage_0_3_[_e5597];
                    let _e5601 = bitcast<f32>(_e5600);
                    let _e5603 = (_e2274 + 6u);
                    let _e5606 = storage_0_3_[_e5603];
                    let _e5607 = bitcast<f32>(_e5606);
                    if !((_e5589 <= 0f)) {
                        if ((_e5578 == _e5583) | ((_e5583 >= _e74) | ((_e5578 >= _e74) | ((!((abs(_e5595) <= 3.4028235e38f)) | !((abs(_e5601) <= 3.4028235e38f))) | !((abs(_e5607) <= 3.4028235e38f)))))) {
                        } else {
                            let _e5633 = ((_e5583 * 20u) + _e54);
                            let _e5636 = storage_0_2_[_e5633];
                            if (_e5636 < _e74) {
                                cursor_u002e_sroa_u002e_0_u002e_014_ = _e5636;
                                step_u002e_sroa_u002e_0_u002e_013_ = 0u;
                                loop {
                                    let _e5642 = cursor_u002e_sroa_u002e_0_u002e_014_;
                                    let _e5644 = step_u002e_sroa_u002e_0_u002e_013_;
                                    if (_e5642 == _e5578) {
                                        joint_u002e_sroa_u002e_0_1 = 0u;
                                        exit_id = 2u;
                                        break;
                                    } else {
                                        let _e5651 = storage_0_2_[((_e5642 * 20u) + _e54)];
                                        let _e5653 = (_e5644 + 1u);
                                        if ((_e5653 < _e74) & (_e5651 < _e74)) {
                                            cursor_u002e_sroa_u002e_0_u002e_014_ = _e5651;
                                            step_u002e_sroa_u002e_0_u002e_013_ = _e5653;
                                            continue;
                                        } else {
                                            exit_id = 1u;
                                            break;
                                        }
                                    }
                                }
                                let _e5678 = exit_id;
                                if (_e5678 == 1u) {
                                }
                                let _e5682 = exit_id;
                                if (_e5682 == 2u) {
                                    loop {
                                        let _e5686 = joint_u002e_sroa_u002e_0_1;
                                        let _e5689 = ((_e5686 * 36u) + _e59);
                                        let _e5694 = storage_0_4_[(_e5689 + 4u)];
                                        let _e5699 = storage_0_4_[(_e5689 + 5u)];
                                        let _e5704 = storage_0_4_[(_e5689 + 6u)];
                                        let _e5709 = storage_0_4_[(_e5689 + 7u)];
                                        storage_0_4_[(_e5689 + 20u)] = _e5694;
                                        storage_0_4_[(_e5689 + 21u)] = _e5699;
                                        storage_0_4_[(_e5689 + 22u)] = _e5704;
                                        storage_0_4_[(_e5689 + 23u)] = _e5709;
                                        let _e5727 = (_e5686 + 1u);
                                        if (_e5727 == _e74) {
                                            break;
                                        } else {
                                            joint_u002e_sroa_u002e_0_1 = _e5727;
                                            continue;
                                        }
                                    }
                                    let _e5732 = ((_e5583 * 36u) + _e59);
                                    moved_u002e_sroa_u002e_0_ = 0u;
                                    iteration_u002e_sroa_u002e_0_ = 0u;
                                    loop {
                                        let _e5744 = moved_u002e_sroa_u002e_0_;
                                        let _e5746 = iteration_u002e_sroa_u002e_0_;
                                        _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                        let _e5749 = storage_0_4_[(_e5732 + 12u)];
                                        let _e5753 = storage_0_4_[(_e5732 + 13u)];
                                        let _e5757 = storage_0_4_[(_e5732 + 14u)];
                                        if !((length(vec3<f32>((bitcast<f32>(_e5749) - _e5595), (bitcast<f32>(_e5753) - _e5601), (bitcast<f32>(_e5757) - _e5607))) <= 0.0001f)) {
                                            let _e5769 = storage_0_3_[_e5575];
                                            let _e5772 = storage_0_3_[_e5580];
                                            let _e5778 = storage_0_2_[((_e5772 * 20u) + _e54)];
                                            if (_e5778 < _e74) {
                                                moved_u002e_sroa_u002e_0_u002e_026_ = 0u;
                                                cursor_u002e_sroa_u002e_0_u002e_024_ = _e5778;
                                                step_u002e_sroa_u002e_0_u002e_022_ = 0u;
                                                loop {
                                                    let _e5786 = moved_u002e_sroa_u002e_0_u002e_026_;
                                                    let _e5788 = cursor_u002e_sroa_u002e_0_u002e_024_;
                                                    let _e5790 = step_u002e_sroa_u002e_0_u002e_022_;
                                                    let _e5793 = storage_0_3_[_e5580];
                                                    let _e5796 = storage_0_3_[_e5591];
                                                    let _e5800 = storage_0_3_[_e5597];
                                                    let _e5804 = storage_0_3_[_e5603];
                                                    let _e5808 = ((_e5793 * 36u) + _e59);
                                                    let _e5813 = storage_0_4_[(_e5808 + 12u)];
                                                    let _e5819 = storage_0_4_[(_e5808 + 13u)];
                                                    let _e5825 = storage_0_4_[(_e5808 + 14u)];
                                                    let _e5829 = ((_e5788 * 36u) + _e59);
                                                    let _e5834 = storage_0_4_[(_e5829 + 12u)];
                                                    let _e5835 = bitcast<f32>(_e5834);
                                                    let _e5840 = storage_0_4_[(_e5829 + 13u)];
                                                    let _e5841 = bitcast<f32>(_e5840);
                                                    let _e5846 = storage_0_4_[(_e5829 + 14u)];
                                                    let _e5847 = bitcast<f32>(_e5846);
                                                    let _e5848 = (bitcast<f32>(_e5813) - _e5835);
                                                    let _e5849 = (bitcast<f32>(_e5819) - _e5841);
                                                    let _e5850 = (bitcast<f32>(_e5825) - _e5847);
                                                    to_tip[0u] = bitcast<u32>(_e5848);
                                                    to_tip[(0u + 1u)] = bitcast<u32>(_e5849);
                                                    to_tip[(0u + 2u)] = bitcast<u32>(_e5850);
                                                    let _e5860 = (bitcast<f32>(_e5796) - _e5835);
                                                    let _e5861 = (bitcast<f32>(_e5800) - _e5841);
                                                    let _e5862 = (bitcast<f32>(_e5804) - _e5847);
                                                    to_target[0u] = bitcast<u32>(_e5860);
                                                    to_target[(0u + 1u)] = bitcast<u32>(_e5861);
                                                    to_target[(0u + 2u)] = bitcast<u32>(_e5862);
                                                    if ((!((abs(_e5848) <= 3.4028235e38f)) | !((abs(_e5849) <= 3.4028235e38f))) | !((abs(_e5850) <= 3.4028235e38f))) {
                                                        _0_u002e_sroa_u002e_0_u002e_1_ = _e5786;
                                                    } else {
                                                        if (dot(vec3<f32>(_e5848, _e5849, _e5850), vec3<f32>(_e5848, _e5849, _e5850)) > 0.000000000001f) {
                                                            if ((!((abs(_e5860) <= 3.4028235e38f)) | !((abs(_e5861) <= 3.4028235e38f))) | !((abs(_e5862) <= 3.4028235e38f))) {
                                                                _0_u002e_sroa_u002e_0_u002e_1_ = _e5786;
                                                            } else {
                                                                if (dot(vec3<f32>(_e5860, _e5861, _e5862), vec3<f32>(_e5860, _e5861, _e5862)) > 0.000000000001f) {
                                                                    let _e5917 = to_tip[0u];
                                                                    let _e5918 = bitcast<f32>(_e5917);
                                                                    let _e5923 = to_tip[(0u + 1u)];
                                                                    let _e5924 = bitcast<f32>(_e5923);
                                                                    let _e5929 = to_tip[(0u + 2u)];
                                                                    let _e5930 = bitcast<f32>(_e5929);
                                                                    let _e5934 = (1f / length(vec3<f32>(_e5918, _e5924, _e5930)));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[0u] = bitcast<u32>((_e5918 * _e5934));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[(0u + 1u)] = bitcast<u32>((_e5924 * _e5934));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[(0u + 2u)] = bitcast<u32>((_e5930 * _e5934));
                                                                    let _e5953 = to_target[0u];
                                                                    let _e5954 = bitcast<f32>(_e5953);
                                                                    let _e5959 = to_target[(0u + 1u)];
                                                                    let _e5960 = bitcast<f32>(_e5959);
                                                                    let _e5965 = to_target[(0u + 2u)];
                                                                    let _e5966 = bitcast<f32>(_e5965);
                                                                    let _e5970 = (1f / length(vec3<f32>(_e5954, _e5960, _e5966)));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[0u] = bitcast<u32>((_e5954 * _e5970));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[(0u + 1u)] = bitcast<u32>((_e5960 * _e5970));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[(0u + 2u)] = bitcast<u32>((_e5966 * _e5970));
                                                                    let _e5989 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[0u];
                                                                    let _e5990 = bitcast<f32>(_e5989);
                                                                    let _e5995 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[(0u + 1u)];
                                                                    let _e5996 = bitcast<f32>(_e5995);
                                                                    let _e6001 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[(0u + 2u)];
                                                                    let _e6002 = bitcast<f32>(_e6001);
                                                                    let _e6005 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[0u];
                                                                    let _e6006 = bitcast<f32>(_e6005);
                                                                    let _e6011 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[(0u + 1u)];
                                                                    let _e6012 = bitcast<f32>(_e6011);
                                                                    let _e6017 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[(0u + 2u)];
                                                                    let _e6018 = bitcast<f32>(_e6017);
                                                                    let _e6021 = dot(vec3<f32>(_e5990, _e5996, _e6002), vec3<f32>(_e6006, _e6012, _e6018));
                                                                    if (_e6021 > 0.99999976f) {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    } else {
                                                                        if (_e6021 < -0.99999976f) {
                                                                            let _e6056 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e6002) & 2147483648u)));
                                                                            let _e6059 = (-1f / (_e6002 + _e6056));
                                                                            let _e6067 = sin(1.5707964f);
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e6067 * -(_e5996));
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e6056 + ((_e5996 * _e5996) * _e6059)) * _e6067);
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e5990 * _e5996) * _e6059) * _e6067);
                                                                        } else {
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e6021 + 1f);
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5990, _e5996, _e6002), vec3<f32>(_e6006, _e6012, _e6018)).z;
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5990, _e5996, _e6002), vec3<f32>(_e6006, _e6012, _e6018)).y;
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5990, _e5996, _e6002), vec3<f32>(_e6006, _e6012, _e6018)).x;
                                                                        }
                                                                    }
                                                                    let _e6082 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6084 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6086 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6088 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_172_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6098 = (1f / sqrt(((_e6082 * _e6082) + ((_e6084 * _e6084) + ((_e6086 * _e6086) + (_e6088 * _e6088))))));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[0u] = bitcast<u32>((_e6088 * _e6098));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 1u)] = bitcast<u32>((_e6086 * _e6098));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 2u)] = bitcast<u32>((_e6084 * _e6098));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 3u)] = bitcast<u32>((_e6082 * _e6098));
                                                                    let _e6126 = storage_0_2_[((_e5788 * 20u) + _e54)];
                                                                    if (_e6126 < _e5788) {
                                                                        let _e6130 = ((_e6126 * 36u) + _e59);
                                                                        let _e6135 = storage_0_4_[(_e6130 + 16u)];
                                                                        let _e6141 = storage_0_4_[(_e6130 + 17u)];
                                                                        let _e6147 = storage_0_4_[(_e6130 + 18u)];
                                                                        let _e6153 = storage_0_4_[(_e6130 + 19u)];
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6153);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6147);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6141);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6135);
                                                                    } else {
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    }
                                                                    let _e6168 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6170 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6172 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6174 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6181 = ((_e6168 * _e6168) + ((_e6170 * _e6170) + ((_e6172 * _e6172) + (_e6174 * _e6174))));
                                                                    let _e6183 = (-(_e6174) / _e6181);
                                                                    let _e6185 = (-(_e6172) / _e6181);
                                                                    let _e6187 = (-(_e6170) / _e6181);
                                                                    let _e6188 = (_e6168 / _e6181);
                                                                    let _e6191 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[0u];
                                                                    let _e6192 = bitcast<f32>(_e6191);
                                                                    let _e6197 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 1u)];
                                                                    let _e6198 = bitcast<f32>(_e6197);
                                                                    let _e6203 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 2u)];
                                                                    let _e6204 = bitcast<f32>(_e6203);
                                                                    let _e6209 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 3u)];
                                                                    let _e6210 = bitcast<f32>(_e6209);
                                                                    let _e6217 = (((_e6204 * _e6185) + ((_e6192 * _e6188) + (_e6210 * _e6183))) - (_e6198 * _e6187));
                                                                    let _e6224 = ((_e6192 * _e6187) + ((_e6210 * _e6185) + ((_e6198 * _e6188) - (_e6204 * _e6183))));
                                                                    let _e6231 = ((_e6210 * _e6187) + (((_e6198 * _e6183) + (_e6204 * _e6188)) - (_e6192 * _e6185)));
                                                                    let _e6238 = ((((_e6210 * _e6188) - (_e6192 * _e6183)) - (_e6198 * _e6185)) - (_e6204 * _e6187));
                                                                    let _e6241 = ((_e5788 * 36u) + _e59);
                                                                    let _e6246 = storage_0_4_[(_e6241 + 16u)];
                                                                    let _e6247 = bitcast<f32>(_e6246);
                                                                    let _e6252 = storage_0_4_[(_e6241 + 17u)];
                                                                    let _e6253 = bitcast<f32>(_e6252);
                                                                    let _e6258 = storage_0_4_[(_e6241 + 18u)];
                                                                    let _e6259 = bitcast<f32>(_e6258);
                                                                    let _e6264 = storage_0_4_[(_e6241 + 19u)];
                                                                    let _e6265 = bitcast<f32>(_e6264);
                                                                    solved[0u] = bitcast<u32>((((_e6224 * _e6259) + ((_e6238 * _e6247) + (_e6217 * _e6265))) - (_e6231 * _e6253)));
                                                                    solved[(0u + 1u)] = bitcast<u32>(((_e6231 * _e6247) + ((_e6224 * _e6265) + ((_e6238 * _e6253) - (_e6217 * _e6259)))));
                                                                    solved[(0u + 2u)] = bitcast<u32>(((_e6231 * _e6265) + (((_e6217 * _e6253) + (_e6238 * _e6259)) - (_e6224 * _e6247))));
                                                                    solved[(0u + 3u)] = bitcast<u32>(((((_e6238 * _e6265) - (_e6217 * _e6247)) - (_e6224 * _e6253)) - (_e6231 * _e6259)));
                                                                    let _e6313 = (_e5829 + 4u);
                                                                    let _e6316 = storage_0_4_[_e6313];
                                                                    let _e6319 = (_e5829 + 5u);
                                                                    let _e6322 = storage_0_4_[_e6319];
                                                                    let _e6324 = (_e5829 + 6u);
                                                                    let _e6327 = storage_0_4_[_e6324];
                                                                    let _e6330 = (_e5829 + 7u);
                                                                    let _e6333 = storage_0_4_[_e6330];
                                                                    let _e6337 = solved[0u];
                                                                    let _e6338 = bitcast<f32>(_e6337);
                                                                    let _e6341 = solved[(0u + 1u)];
                                                                    let _e6342 = bitcast<f32>(_e6341);
                                                                    let _e6345 = solved[(0u + 2u)];
                                                                    let _e6346 = bitcast<f32>(_e6345);
                                                                    let _e6349 = solved[(0u + 3u)];
                                                                    let _e6350 = bitcast<f32>(_e6349);
                                                                    if !((abs((_e6338 - bitcast<f32>(_e6316))) <= 0.000001f)) {
                                                                        storage_0_4_[_e6313] = bitcast<u32>(_e6338);
                                                                        storage_0_4_[_e6319] = bitcast<u32>(_e6342);
                                                                        storage_0_4_[_e6324] = bitcast<u32>(_e6346);
                                                                        storage_0_4_[_e6330] = bitcast<u32>(_e6350);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                                                        _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                    } else {
                                                                        if !((abs((_e6342 - bitcast<f32>(_e6322))) <= 0.000001f)) {
                                                                            storage_0_4_[_e6313] = bitcast<u32>(_e6338);
                                                                            storage_0_4_[_e6319] = bitcast<u32>(_e6342);
                                                                            storage_0_4_[_e6324] = bitcast<u32>(_e6346);
                                                                            storage_0_4_[_e6330] = bitcast<u32>(_e6350);
                                                                            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                                                            _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                        } else {
                                                                            if !((abs((_e6346 - bitcast<f32>(_e6327))) <= 0.000001f)) {
                                                                                storage_0_4_[_e6313] = bitcast<u32>(_e6338);
                                                                                storage_0_4_[_e6319] = bitcast<u32>(_e6342);
                                                                                storage_0_4_[_e6324] = bitcast<u32>(_e6346);
                                                                                storage_0_4_[_e6330] = bitcast<u32>(_e6350);
                                                                                _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                                                                _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                            } else {
                                                                                if !((abs((_e6350 - bitcast<f32>(_e6333))) <= 0.000001f)) {
                                                                                    storage_0_4_[_e6313] = bitcast<u32>(_e6338);
                                                                                    storage_0_4_[_e6319] = bitcast<u32>(_e6342);
                                                                                    storage_0_4_[_e6324] = bitcast<u32>(_e6346);
                                                                                    storage_0_4_[_e6330] = bitcast<u32>(_e6350);
                                                                                    _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                                                                    _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                                } else {
                                                                                    _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = _e5786;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    let _e6430 = _0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                                    _0_u002e_sroa_u002e_0_u002e_1_ = _e6430;
                                                                } else {
                                                                    _0_u002e_sroa_u002e_0_u002e_1_ = _e5786;
                                                                }
                                                            }
                                                        } else {
                                                            _0_u002e_sroa_u002e_0_u002e_1_ = _e5786;
                                                        }
                                                    }
                                                    let _e6435 = _0_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e6435;
                                                    let _e6437 = (_e5788 != _e5769);
                                                    if _e6437 {
                                                        let _e6443 = storage_0_2_[((_e5788 * 20u) + _e54)];
                                                        cursor_u002e_sroa_u002e_0_u002e_1_ = _e6443;
                                                    } else {
                                                        cursor_u002e_sroa_u002e_0_u002e_1_ = _e5788;
                                                    }
                                                    let _e6447 = cursor_u002e_sroa_u002e_0_u002e_1_;
                                                    let _e6449 = (_e5790 + 1u);
                                                    if select(false, (_e6449 < _e74), (_e6437 & (_e6447 < _e74))) {
                                                        moved_u002e_sroa_u002e_0_u002e_026_ = _e6435;
                                                        cursor_u002e_sroa_u002e_0_u002e_024_ = _e6447;
                                                        step_u002e_sroa_u002e_0_u002e_022_ = _e6449;
                                                        continue;
                                                    } else {
                                                        break;
                                                    }
                                                }
                                                let _e6461 = out_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                                                moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = (_e6461 | _e5744);
                                            } else {
                                                moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e5744;
                                            }
                                            let _e6466 = moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                                            iteration_u002e_sroa_u002e_0_u002e_1_ = (_e5746 + 1u);
                                            moved_u002e_sroa_u002e_0_u002e_1_ = _e6466;
                                        } else {
                                            iteration_u002e_sroa_u002e_0_u002e_1_ = 8u;
                                            moved_u002e_sroa_u002e_0_u002e_1_ = _e5744;
                                        }
                                        let _e6475 = iteration_u002e_sroa_u002e_0_u002e_1_;
                                        let _e6477 = moved_u002e_sroa_u002e_0_u002e_1_;
                                        out_u002e_moved_u002e_sroa_u002e_0_u002e_1_ = _e6477;
                                        if (_e6475 < 8u) {
                                            moved_u002e_sroa_u002e_0_ = _e6477;
                                            iteration_u002e_sroa_u002e_0_ = _e6475;
                                            continue;
                                        } else {
                                            break;
                                        }
                                    }
                                    let _e6484 = out_u002e_moved_u002e_sroa_u002e_0_u002e_1_;
                                    if ((_e5589 < 1f) & (_e6484 != 0u)) {
                                        let _e6492 = storage_0_2_[_e5633];
                                        if (_e6492 < _e74) {
                                            cursor_u002e_sroa_u002e_0_ = _e6492;
                                            step_u002e_sroa_u002e_0_ = 0u;
                                            loop {
                                                let _e6498 = cursor_u002e_sroa_u002e_0_;
                                                let _e6500 = step_u002e_sroa_u002e_0_;
                                                let _e6503 = ((_e6498 * 36u) + _e59);
                                                let _e6508 = storage_0_4_[(_e6503 + 20u)];
                                                let _e6513 = storage_0_4_[(_e6503 + 21u)];
                                                let _e6518 = storage_0_4_[(_e6503 + 22u)];
                                                let _e6523 = storage_0_4_[(_e6503 + 23u)];
                                                original[0u] = _e6508;
                                                original[(0u + 1u)] = _e6513;
                                                original[(0u + 2u)] = _e6518;
                                                original[(0u + 3u)] = _e6523;
                                                let _e6533 = (_e6503 + 4u);
                                                let _e6536 = storage_0_4_[_e6533];
                                                let _e6538 = (_e6503 + 5u);
                                                let _e6541 = storage_0_4_[_e6538];
                                                let _e6543 = (_e6503 + 6u);
                                                let _e6546 = storage_0_4_[_e6543];
                                                let _e6548 = (_e6503 + 7u);
                                                let _e6551 = storage_0_4_[_e6548];
                                                current[0u] = _e6536;
                                                current[(0u + 1u)] = _e6541;
                                                current[(0u + 2u)] = _e6546;
                                                current[(0u + 3u)] = _e6551;
                                                let _e6562 = original[0u];
                                                let _e6563 = bitcast<f32>(_e6562);
                                                let _e6566 = current[0u];
                                                let _e6567 = bitcast<f32>(_e6566);
                                                let _e6573 = original[(0u + 1u)];
                                                let _e6574 = bitcast<f32>(_e6573);
                                                let _e6579 = current[(0u + 1u)];
                                                let _e6580 = bitcast<f32>(_e6579);
                                                let _e6587 = original[(0u + 2u)];
                                                let _e6588 = bitcast<f32>(_e6587);
                                                let _e6593 = current[(0u + 2u)];
                                                let _e6594 = bitcast<f32>(_e6593);
                                                let _e6601 = original[(0u + 3u)];
                                                let _e6602 = bitcast<f32>(_e6601);
                                                let _e6607 = current[(0u + 3u)];
                                                let _e6608 = bitcast<f32>(_e6607);
                                                let _e6610 = ((((_e6563 * _e6567) + (_e6574 * _e6580)) + (_e6588 * _e6594)) + (_e6602 * _e6608));
                                                if (_e6610 < 0f) {
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e6608);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e6594);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e6580);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e6567);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e6610);
                                                } else {
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e6608;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e6594;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e6580;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e6567;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e6610;
                                                }
                                                let _e6629 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6631 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6633 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6635 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6637 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                if (_e6637 > 0.9999999f) {
                                                    let _e6641 = (1f - _e5589);
                                                    let _e6644 = ((_e6641 * _e6563) + (_e5589 * _e6635));
                                                    let _e6647 = ((_e6641 * _e6574) + (_e5589 * _e6633));
                                                    let _e6650 = ((_e6641 * _e6588) + (_e5589 * _e6631));
                                                    let _e6653 = ((_e6641 * _e6602) + (_e5589 * _e6629));
                                                    let _e6663 = (1f / sqrt(((_e6653 * _e6653) + ((_e6650 * _e6650) + ((_e6647 * _e6647) + (_e6644 * _e6644))))));
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e6653 * _e6663);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e6650 * _e6663);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e6647 * _e6663);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e6644 * _e6663);
                                                } else {
                                                    let _e6678 = select(_e6637, -(_e6637), (_e6637 < 0f));
                                                    let _e6680 = (1f - _e6678);
                                                    let _e6708 = (((_e6678 * ((_e6678 * ((_e6678 * ((_e6678 * ((_e6678 * ((_e6678 * (0.00667009f - (_e6678 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e6680, 0f, (_e6680 < 0f))));
                                                    let _e6711 = select(_e6708, (3.1415927f - _e6708), !((_e6637 >= 0f)));
                                                    let _e6715 = sin(((1f - _e5589) * _e6711));
                                                    let _e6717 = sin((_e5589 * _e6711));
                                                    let _e6720 = (1f / sin(_e6711));
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e6602 * _e6715) + (_e6629 * _e6717)) * _e6720);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e6588 * _e6715) + (_e6631 * _e6717)) * _e6720);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e6574 * _e6715) + (_e6633 * _e6717)) * _e6720);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e6563 * _e6715) + (_e6635 * _e6717)) * _e6720);
                                                }
                                                let _e6742 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6744 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6746 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6748 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                _68_[0u] = bitcast<u32>(_e6748);
                                                _68_[(0u + 1u)] = bitcast<u32>(_e6746);
                                                _68_[(0u + 2u)] = bitcast<u32>(_e6744);
                                                _68_[(0u + 3u)] = bitcast<u32>(_e6742);
                                                let _e6769 = _68_[0u];
                                                storage_0_4_[_e6533] = _e6769;
                                                let _e6774 = _68_[(0u + 1u)];
                                                storage_0_4_[_e6538] = _e6774;
                                                let _e6779 = _68_[(0u + 2u)];
                                                storage_0_4_[_e6543] = _e6779;
                                                let _e6784 = _68_[(0u + 3u)];
                                                storage_0_4_[_e6548] = _e6784;
                                                let _e6787 = (_e6498 != _e5578);
                                                if _e6787 {
                                                    let _e6793 = storage_0_2_[((_e6498 * 20u) + _e54)];
                                                    cursor_u002e_sroa_u002e_0_u002e_1_1 = _e6793;
                                                } else {
                                                    cursor_u002e_sroa_u002e_0_u002e_1_1 = _e6498;
                                                }
                                                let _e6797 = cursor_u002e_sroa_u002e_0_u002e_1_1;
                                                let _e6799 = (_e6500 + 1u);
                                                if select(false, (_e6799 < _e74), (_e6787 & (_e6797 < _e74))) {
                                                    cursor_u002e_sroa_u002e_0_ = _e6797;
                                                    step_u002e_sroa_u002e_0_ = _e6799;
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
            let _e6812 = (_e2271 + 1u);
            if (_e6812 == _e69) {
                break;
            } else {
                index_u002e_sroa_u002e_0_u002e_047_ = _e6812;
                continue;
            }
        }
    }
    let _e6827 = storage_0_0_[_e44];
    let _e6832 = storage_0_0_[(_e44 | 1u)];
    let _e6837 = storage_0_0_[(_e44 | 2u)];
    let _e6842 = storage_0_0_[(_e44 | 3u)];
    let _e6847 = storage_0_0_[(_e44 | 4u)];
    let _e6852 = storage_0_0_[(_e44 | 5u)];
    let _e6857 = storage_0_0_[(_e44 | 6u)];
    let _e6862 = storage_0_0_[(_e44 | 7u)];
    let _e6867 = storage_0_0_[(_e44 | 8u)];
    let _e6872 = storage_0_0_[(_e44 | 9u)];
    let _e6877 = storage_0_0_[(_e44 | 10u)];
    let _e6882 = storage_0_0_[(_e44 | 11u)];
    let _e6887 = storage_0_0_[(_e44 | 12u)];
    let _e6892 = storage_0_0_[(_e44 | 13u)];
    let _e6897 = storage_0_0_[(_e44 | 14u)];
    let _e6902 = storage_0_0_[(_e44 | 15u)];
    if _e83 {
    } else {
        joint_u002e_sroa_u002e_0_2 = 0u;
        loop {
            let _e7026 = joint_u002e_sroa_u002e_0_2;
            let _e7029 = ((_e7026 * 36u) + _e59);
            let _e7034 = storage_0_4_[(_e7029 + 8u)];
            let _e7035 = bitcast<f32>(_e7034);
            let _e7040 = storage_0_4_[(_e7029 + 9u)];
            let _e7041 = bitcast<f32>(_e7040);
            let _e7046 = storage_0_4_[(_e7029 + 10u)];
            let _e7047 = bitcast<f32>(_e7046);
            let _e7052 = storage_0_4_[(_e7029 + 4u)];
            let _e7053 = bitcast<f32>(_e7052);
            let _e7058 = storage_0_4_[(_e7029 + 5u)];
            let _e7059 = bitcast<f32>(_e7058);
            let _e7064 = storage_0_4_[(_e7029 + 6u)];
            let _e7065 = bitcast<f32>(_e7064);
            let _e7070 = storage_0_4_[(_e7029 + 7u)];
            let _e7071 = bitcast<f32>(_e7070);
            let _e7074 = storage_0_4_[_e7029];
            let _e7079 = storage_0_4_[(_e7029 + 1u)];
            let _e7084 = storage_0_4_[(_e7029 + 2u)];
            let _e7085 = (_e7053 + _e7053);
            let _e7086 = (_e7059 + _e7059);
            let _e7087 = (_e7065 + _e7065);
            let _e7088 = (_e7085 * _e7053);
            let _e7089 = (_e7086 * _e7053);
            let _e7090 = (_e7087 * _e7053);
            let _e7091 = (_e7086 * _e7059);
            let _e7092 = (_e7087 * _e7059);
            let _e7093 = (_e7087 * _e7065);
            let _e7094 = (_e7085 * _e7071);
            let _e7095 = (_e7086 * _e7071);
            let _e7096 = (_e7087 * _e7071);
            local[0u] = bitcast<u32>(((1f - (_e7091 + _e7093)) * _e7035));
            local[(0u + 1u)] = bitcast<u32>(((_e7089 + _e7096) * _e7035));
            local[(0u + 2u)] = bitcast<u32>(((_e7090 - _e7095) * _e7035));
            local[(0u + 3u)] = bitcast<u32>((_e7035 * 0f));
            local[(0u + 4u)] = bitcast<u32>(((_e7089 - _e7096) * _e7041));
            local[(0u + 5u)] = bitcast<u32>(((1f - (_e7088 + _e7093)) * _e7041));
            local[(0u + 6u)] = bitcast<u32>(((_e7092 + _e7094) * _e7041));
            local[(0u + 7u)] = bitcast<u32>((_e7041 * 0f));
            local[(0u + 8u)] = bitcast<u32>(((_e7090 + _e7095) * _e7047));
            local[(0u + 9u)] = bitcast<u32>(((_e7092 - _e7094) * _e7047));
            local[(0u + 10u)] = bitcast<u32>(((1f - (_e7088 + _e7091)) * _e7047));
            local[(0u + 11u)] = bitcast<u32>((_e7047 * 0f));
            local[(0u + 12u)] = _e7074;
            local[(0u + 13u)] = _e7079;
            local[(0u + 14u)] = _e7084;
            local[(0u + 15u)] = bitcast<u32>(1f);
            let _e7178 = storage_0_2_[((_e7026 * 20u) + _e54)];
            if (_e7178 < _e7026) {
                let _e7182 = ((_e7178 << 5u) + _e81);
                let _e7185 = storage_0_5_[_e7182];
                let _e7190 = storage_0_5_[(_e7182 | 1u)];
                let _e7195 = storage_0_5_[(_e7182 | 2u)];
                let _e7200 = storage_0_5_[(_e7182 | 3u)];
                let _e7205 = storage_0_5_[(_e7182 | 4u)];
                let _e7210 = storage_0_5_[(_e7182 | 5u)];
                let _e7215 = storage_0_5_[(_e7182 | 6u)];
                let _e7220 = storage_0_5_[(_e7182 | 7u)];
                let _e7225 = storage_0_5_[(_e7182 | 8u)];
                let _e7230 = storage_0_5_[(_e7182 | 9u)];
                let _e7235 = storage_0_5_[(_e7182 | 10u)];
                let _e7240 = storage_0_5_[(_e7182 | 11u)];
                let _e7245 = storage_0_5_[(_e7182 | 12u)];
                let _e7250 = storage_0_5_[(_e7182 | 13u)];
                let _e7255 = storage_0_5_[(_e7182 | 14u)];
                let _e7260 = storage_0_5_[(_e7182 | 15u)];
                _21_[0u] = _e7185;
                _21_[(0u + 1u)] = _e7190;
                _21_[(0u + 2u)] = _e7195;
                _21_[(0u + 3u)] = _e7200;
                _21_[(0u + 4u)] = _e7205;
                _21_[(0u + 5u)] = _e7210;
                _21_[(0u + 6u)] = _e7215;
                _21_[(0u + 7u)] = _e7220;
                _21_[(0u + 8u)] = _e7225;
                _21_[(0u + 9u)] = _e7230;
                _21_[(0u + 10u)] = _e7235;
                _21_[(0u + 11u)] = _e7240;
                _21_[(0u + 12u)] = _e7245;
                _21_[(0u + 13u)] = _e7250;
                _21_[(0u + 14u)] = _e7255;
                _21_[(0u + 15u)] = _e7260;
                let _e7295 = _21_[0u];
                let _e7296 = bitcast<f32>(_e7295);
                let _e7301 = _21_[(0u + 1u)];
                let _e7302 = bitcast<f32>(_e7301);
                let _e7307 = _21_[(0u + 2u)];
                let _e7308 = bitcast<f32>(_e7307);
                let _e7313 = _21_[(0u + 3u)];
                let _e7314 = bitcast<f32>(_e7313);
                let _e7319 = _21_[(0u + 4u)];
                let _e7320 = bitcast<f32>(_e7319);
                let _e7325 = _21_[(0u + 5u)];
                let _e7326 = bitcast<f32>(_e7325);
                let _e7331 = _21_[(0u + 6u)];
                let _e7332 = bitcast<f32>(_e7331);
                let _e7337 = _21_[(0u + 7u)];
                let _e7338 = bitcast<f32>(_e7337);
                let _e7343 = _21_[(0u + 8u)];
                let _e7344 = bitcast<f32>(_e7343);
                let _e7349 = _21_[(0u + 9u)];
                let _e7350 = bitcast<f32>(_e7349);
                let _e7355 = _21_[(0u + 10u)];
                let _e7356 = bitcast<f32>(_e7355);
                let _e7361 = _21_[(0u + 11u)];
                let _e7362 = bitcast<f32>(_e7361);
                let _e7367 = _21_[(0u + 12u)];
                let _e7368 = bitcast<f32>(_e7367);
                let _e7373 = _21_[(0u + 13u)];
                let _e7374 = bitcast<f32>(_e7373);
                let _e7379 = _21_[(0u + 14u)];
                let _e7380 = bitcast<f32>(_e7379);
                let _e7385 = _21_[(0u + 15u)];
                let _e7386 = bitcast<f32>(_e7385);
                let _e7389 = local[0u];
                let _e7390 = bitcast<f32>(_e7389);
                let _e7396 = local[(0u + 1u)];
                let _e7397 = bitcast<f32>(_e7396);
                let _e7404 = local[(0u + 2u)];
                let _e7405 = bitcast<f32>(_e7404);
                let _e7412 = local[(0u + 3u)];
                let _e7413 = bitcast<f32>(_e7412);
                let _e7441 = local[(0u + 4u)];
                let _e7442 = bitcast<f32>(_e7441);
                let _e7447 = local[(0u + 5u)];
                let _e7448 = bitcast<f32>(_e7447);
                let _e7453 = local[(0u + 6u)];
                let _e7454 = bitcast<f32>(_e7453);
                let _e7459 = local[(0u + 7u)];
                let _e7460 = bitcast<f32>(_e7459);
                let _e7493 = local[(0u + 8u)];
                let _e7494 = bitcast<f32>(_e7493);
                let _e7499 = local[(0u + 9u)];
                let _e7500 = bitcast<f32>(_e7499);
                let _e7505 = local[(0u + 10u)];
                let _e7506 = bitcast<f32>(_e7505);
                let _e7511 = local[(0u + 11u)];
                let _e7512 = bitcast<f32>(_e7511);
                let _e7545 = local[(0u + 12u)];
                let _e7546 = bitcast<f32>(_e7545);
                let _e7551 = local[(0u + 13u)];
                let _e7552 = bitcast<f32>(_e7551);
                let _e7557 = local[(0u + 14u)];
                let _e7558 = bitcast<f32>(_e7557);
                let _e7563 = local[(0u + 15u)];
                let _e7564 = bitcast<f32>(_e7563);
                model[0u] = bitcast<u32>(((((_e7296 * _e7390) + (_e7320 * _e7397)) + (_e7344 * _e7405)) + (_e7368 * _e7413)));
                model[(0u + 1u)] = bitcast<u32>(((((_e7302 * _e7390) + (_e7326 * _e7397)) + (_e7350 * _e7405)) + (_e7374 * _e7413)));
                model[(0u + 2u)] = bitcast<u32>(((((_e7308 * _e7390) + (_e7332 * _e7397)) + (_e7356 * _e7405)) + (_e7380 * _e7413)));
                model[(0u + 3u)] = bitcast<u32>(((((_e7314 * _e7390) + (_e7338 * _e7397)) + (_e7362 * _e7405)) + (_e7386 * _e7413)));
                model[(0u + 4u)] = bitcast<u32>(((((_e7296 * _e7442) + (_e7320 * _e7448)) + (_e7344 * _e7454)) + (_e7368 * _e7460)));
                model[(0u + 5u)] = bitcast<u32>(((((_e7302 * _e7442) + (_e7326 * _e7448)) + (_e7350 * _e7454)) + (_e7374 * _e7460)));
                model[(0u + 6u)] = bitcast<u32>(((((_e7308 * _e7442) + (_e7332 * _e7448)) + (_e7356 * _e7454)) + (_e7380 * _e7460)));
                model[(0u + 7u)] = bitcast<u32>(((((_e7314 * _e7442) + (_e7338 * _e7448)) + (_e7362 * _e7454)) + (_e7386 * _e7460)));
                model[(0u + 8u)] = bitcast<u32>(((((_e7296 * _e7494) + (_e7320 * _e7500)) + (_e7344 * _e7506)) + (_e7368 * _e7512)));
                model[(0u + 9u)] = bitcast<u32>(((((_e7302 * _e7494) + (_e7326 * _e7500)) + (_e7350 * _e7506)) + (_e7374 * _e7512)));
                model[(0u + 10u)] = bitcast<u32>(((((_e7308 * _e7494) + (_e7332 * _e7500)) + (_e7356 * _e7506)) + (_e7380 * _e7512)));
                model[(0u + 11u)] = bitcast<u32>(((((_e7314 * _e7494) + (_e7338 * _e7500)) + (_e7362 * _e7506)) + (_e7386 * _e7512)));
                model[(0u + 12u)] = bitcast<u32>(((((_e7296 * _e7546) + (_e7320 * _e7552)) + (_e7344 * _e7558)) + (_e7368 * _e7564)));
                model[(0u + 13u)] = bitcast<u32>(((((_e7302 * _e7546) + (_e7326 * _e7552)) + (_e7350 * _e7558)) + (_e7374 * _e7564)));
                model[(0u + 14u)] = bitcast<u32>(((((_e7308 * _e7546) + (_e7332 * _e7552)) + (_e7356 * _e7558)) + (_e7380 * _e7564)));
                model[(0u + 15u)] = bitcast<u32>(((((_e7314 * _e7546) + (_e7338 * _e7552)) + (_e7362 * _e7558)) + (_e7386 * _e7564)));
            } else {
                unnamed[0u] = _e6827;
                unnamed[(0u + 1u)] = _e6832;
                unnamed[(0u + 2u)] = _e6837;
                unnamed[(0u + 3u)] = _e6842;
                unnamed[(0u + 4u)] = _e6847;
                unnamed[(0u + 5u)] = _e6852;
                unnamed[(0u + 6u)] = _e6857;
                unnamed[(0u + 7u)] = _e6862;
                unnamed[(0u + 8u)] = _e6867;
                unnamed[(0u + 9u)] = _e6872;
                unnamed[(0u + 10u)] = _e6877;
                unnamed[(0u + 11u)] = _e6882;
                unnamed[(0u + 12u)] = _e6887;
                unnamed[(0u + 13u)] = _e6892;
                unnamed[(0u + 14u)] = _e6897;
                unnamed[(0u + 15u)] = _e6902;
                let _e7705 = unnamed[0u];
                let _e7706 = bitcast<f32>(_e7705);
                let _e7711 = unnamed[(0u + 1u)];
                let _e7712 = bitcast<f32>(_e7711);
                let _e7717 = unnamed[(0u + 2u)];
                let _e7718 = bitcast<f32>(_e7717);
                let _e7723 = unnamed[(0u + 3u)];
                let _e7724 = bitcast<f32>(_e7723);
                let _e7729 = unnamed[(0u + 4u)];
                let _e7730 = bitcast<f32>(_e7729);
                let _e7735 = unnamed[(0u + 5u)];
                let _e7736 = bitcast<f32>(_e7735);
                let _e7741 = unnamed[(0u + 6u)];
                let _e7742 = bitcast<f32>(_e7741);
                let _e7747 = unnamed[(0u + 7u)];
                let _e7748 = bitcast<f32>(_e7747);
                let _e7753 = unnamed[(0u + 8u)];
                let _e7754 = bitcast<f32>(_e7753);
                let _e7759 = unnamed[(0u + 9u)];
                let _e7760 = bitcast<f32>(_e7759);
                let _e7765 = unnamed[(0u + 10u)];
                let _e7766 = bitcast<f32>(_e7765);
                let _e7771 = unnamed[(0u + 11u)];
                let _e7772 = bitcast<f32>(_e7771);
                let _e7777 = unnamed[(0u + 12u)];
                let _e7778 = bitcast<f32>(_e7777);
                let _e7783 = unnamed[(0u + 13u)];
                let _e7784 = bitcast<f32>(_e7783);
                let _e7789 = unnamed[(0u + 14u)];
                let _e7790 = bitcast<f32>(_e7789);
                let _e7795 = unnamed[(0u + 15u)];
                let _e7796 = bitcast<f32>(_e7795);
                let _e7799 = local[0u];
                let _e7800 = bitcast<f32>(_e7799);
                let _e7806 = local[(0u + 1u)];
                let _e7807 = bitcast<f32>(_e7806);
                let _e7814 = local[(0u + 2u)];
                let _e7815 = bitcast<f32>(_e7814);
                let _e7822 = local[(0u + 3u)];
                let _e7823 = bitcast<f32>(_e7822);
                let _e7851 = local[(0u + 4u)];
                let _e7852 = bitcast<f32>(_e7851);
                let _e7857 = local[(0u + 5u)];
                let _e7858 = bitcast<f32>(_e7857);
                let _e7863 = local[(0u + 6u)];
                let _e7864 = bitcast<f32>(_e7863);
                let _e7869 = local[(0u + 7u)];
                let _e7870 = bitcast<f32>(_e7869);
                let _e7903 = local[(0u + 8u)];
                let _e7904 = bitcast<f32>(_e7903);
                let _e7909 = local[(0u + 9u)];
                let _e7910 = bitcast<f32>(_e7909);
                let _e7915 = local[(0u + 10u)];
                let _e7916 = bitcast<f32>(_e7915);
                let _e7921 = local[(0u + 11u)];
                let _e7922 = bitcast<f32>(_e7921);
                let _e7955 = local[(0u + 12u)];
                let _e7956 = bitcast<f32>(_e7955);
                let _e7961 = local[(0u + 13u)];
                let _e7962 = bitcast<f32>(_e7961);
                let _e7967 = local[(0u + 14u)];
                let _e7968 = bitcast<f32>(_e7967);
                let _e7973 = local[(0u + 15u)];
                let _e7974 = bitcast<f32>(_e7973);
                model[0u] = bitcast<u32>(((((_e7706 * _e7800) + (_e7730 * _e7807)) + (_e7754 * _e7815)) + (_e7778 * _e7823)));
                model[(0u + 1u)] = bitcast<u32>(((((_e7712 * _e7800) + (_e7736 * _e7807)) + (_e7760 * _e7815)) + (_e7784 * _e7823)));
                model[(0u + 2u)] = bitcast<u32>(((((_e7718 * _e7800) + (_e7742 * _e7807)) + (_e7766 * _e7815)) + (_e7790 * _e7823)));
                model[(0u + 3u)] = bitcast<u32>(((((_e7724 * _e7800) + (_e7748 * _e7807)) + (_e7772 * _e7815)) + (_e7796 * _e7823)));
                model[(0u + 4u)] = bitcast<u32>(((((_e7706 * _e7852) + (_e7730 * _e7858)) + (_e7754 * _e7864)) + (_e7778 * _e7870)));
                model[(0u + 5u)] = bitcast<u32>(((((_e7712 * _e7852) + (_e7736 * _e7858)) + (_e7760 * _e7864)) + (_e7784 * _e7870)));
                model[(0u + 6u)] = bitcast<u32>(((((_e7718 * _e7852) + (_e7742 * _e7858)) + (_e7766 * _e7864)) + (_e7790 * _e7870)));
                model[(0u + 7u)] = bitcast<u32>(((((_e7724 * _e7852) + (_e7748 * _e7858)) + (_e7772 * _e7864)) + (_e7796 * _e7870)));
                model[(0u + 8u)] = bitcast<u32>(((((_e7706 * _e7904) + (_e7730 * _e7910)) + (_e7754 * _e7916)) + (_e7778 * _e7922)));
                model[(0u + 9u)] = bitcast<u32>(((((_e7712 * _e7904) + (_e7736 * _e7910)) + (_e7760 * _e7916)) + (_e7784 * _e7922)));
                model[(0u + 10u)] = bitcast<u32>(((((_e7718 * _e7904) + (_e7742 * _e7910)) + (_e7766 * _e7916)) + (_e7790 * _e7922)));
                model[(0u + 11u)] = bitcast<u32>(((((_e7724 * _e7904) + (_e7748 * _e7910)) + (_e7772 * _e7916)) + (_e7796 * _e7922)));
                model[(0u + 12u)] = bitcast<u32>(((((_e7706 * _e7956) + (_e7730 * _e7962)) + (_e7754 * _e7968)) + (_e7778 * _e7974)));
                model[(0u + 13u)] = bitcast<u32>(((((_e7712 * _e7956) + (_e7736 * _e7962)) + (_e7760 * _e7968)) + (_e7784 * _e7974)));
                model[(0u + 14u)] = bitcast<u32>(((((_e7718 * _e7956) + (_e7742 * _e7962)) + (_e7766 * _e7968)) + (_e7790 * _e7974)));
                model[(0u + 15u)] = bitcast<u32>(((((_e7724 * _e7956) + (_e7748 * _e7962)) + (_e7772 * _e7968)) + (_e7796 * _e7974)));
            }
            let _e8083 = model[(0u + 3u)];
            let _e8086 = model[(0u + 2u)];
            let _e8089 = model[(0u + 1u)];
            let _e8092 = model[0u];
            let _e8095 = model[(0u + 15u)];
            let _e8098 = model[(0u + 14u)];
            let _e8101 = model[(0u + 13u)];
            let _e8104 = model[(0u + 12u)];
            let _e8107 = model[(0u + 11u)];
            let _e8110 = model[(0u + 10u)];
            let _e8113 = model[(0u + 9u)];
            let _e8116 = model[(0u + 8u)];
            let _e8119 = model[(0u + 7u)];
            let _e8122 = model[(0u + 6u)];
            let _e8125 = model[(0u + 5u)];
            let _e8128 = model[(0u + 4u)];
            let _e8131 = ((_e7026 << 5u) + _e81);
            storage_0_5_[_e8131] = _e8092;
            storage_0_5_[(_e8131 | 1u)] = _e8089;
            storage_0_5_[(_e8131 | 2u)] = _e8086;
            storage_0_5_[(_e8131 | 3u)] = _e8083;
            storage_0_5_[(_e8131 | 4u)] = _e8128;
            storage_0_5_[(_e8131 | 5u)] = _e8125;
            storage_0_5_[(_e8131 | 6u)] = _e8122;
            storage_0_5_[(_e8131 | 7u)] = _e8119;
            storage_0_5_[(_e8131 | 8u)] = _e8116;
            storage_0_5_[(_e8131 | 9u)] = _e8113;
            storage_0_5_[(_e8131 | 10u)] = _e8110;
            storage_0_5_[(_e8131 | 11u)] = _e8107;
            storage_0_5_[(_e8131 | 12u)] = _e8104;
            storage_0_5_[(_e8131 | 13u)] = _e8101;
            storage_0_5_[(_e8131 | 14u)] = _e8098;
            storage_0_5_[(_e8131 | 15u)] = _e8095;
            let _e8195 = (_e7026 + 1u);
            if (_e8195 == _e74) {
                break;
            } else {
                joint_u002e_sroa_u002e_0_2 = _e8195;
                continue;
            }
        }
        joint_u002e_sroa_u002e_0_ = 0u;
        loop {
            let _e8337 = joint_u002e_sroa_u002e_0_;
            let _e8340 = ((_e8337 << 5u) + _e81);
            let _e8343 = storage_0_5_[_e8340];
            let _e8345 = (_e8340 | 1u);
            let _e8348 = storage_0_5_[_e8345];
            let _e8350 = (_e8340 | 2u);
            let _e8353 = storage_0_5_[_e8350];
            let _e8355 = (_e8340 | 3u);
            let _e8358 = storage_0_5_[_e8355];
            let _e8360 = (_e8340 | 4u);
            let _e8363 = storage_0_5_[_e8360];
            let _e8365 = (_e8340 | 5u);
            let _e8368 = storage_0_5_[_e8365];
            let _e8370 = (_e8340 | 6u);
            let _e8373 = storage_0_5_[_e8370];
            let _e8375 = (_e8340 | 7u);
            let _e8378 = storage_0_5_[_e8375];
            let _e8380 = (_e8340 | 8u);
            let _e8383 = storage_0_5_[_e8380];
            let _e8385 = (_e8340 | 9u);
            let _e8388 = storage_0_5_[_e8385];
            let _e8390 = (_e8340 | 10u);
            let _e8393 = storage_0_5_[_e8390];
            let _e8395 = (_e8340 | 11u);
            let _e8398 = storage_0_5_[_e8395];
            let _e8400 = (_e8340 | 12u);
            let _e8403 = storage_0_5_[_e8400];
            let _e8405 = (_e8340 | 13u);
            let _e8408 = storage_0_5_[_e8405];
            let _e8410 = (_e8340 | 14u);
            let _e8413 = storage_0_5_[_e8410];
            let _e8415 = (_e8340 | 15u);
            let _e8418 = storage_0_5_[_e8415];
            model1_[0u] = _e8343;
            model1_[(0u + 1u)] = _e8348;
            model1_[(0u + 2u)] = _e8353;
            model1_[(0u + 3u)] = _e8358;
            model1_[(0u + 4u)] = _e8363;
            model1_[(0u + 5u)] = _e8368;
            model1_[(0u + 6u)] = _e8373;
            model1_[(0u + 7u)] = _e8378;
            model1_[(0u + 8u)] = _e8383;
            model1_[(0u + 9u)] = _e8388;
            model1_[(0u + 10u)] = _e8393;
            model1_[(0u + 11u)] = _e8398;
            model1_[(0u + 12u)] = _e8403;
            model1_[(0u + 13u)] = _e8408;
            model1_[(0u + 14u)] = _e8413;
            model1_[(0u + 15u)] = _e8418;
            let _e8453 = ((_e8337 * 20u) + _e54);
            let _e8458 = storage_0_2_[(_e8453 + 4u)];
            let _e8463 = storage_0_2_[(_e8453 + 5u)];
            let _e8468 = storage_0_2_[(_e8453 + 6u)];
            let _e8473 = storage_0_2_[(_e8453 + 7u)];
            let _e8478 = storage_0_2_[(_e8453 + 8u)];
            let _e8483 = storage_0_2_[(_e8453 + 9u)];
            let _e8488 = storage_0_2_[(_e8453 + 10u)];
            let _e8493 = storage_0_2_[(_e8453 + 11u)];
            let _e8498 = storage_0_2_[(_e8453 + 12u)];
            let _e8503 = storage_0_2_[(_e8453 + 13u)];
            let _e8508 = storage_0_2_[(_e8453 + 14u)];
            let _e8513 = storage_0_2_[(_e8453 + 15u)];
            let _e8518 = storage_0_2_[(_e8453 + 16u)];
            let _e8523 = storage_0_2_[(_e8453 + 17u)];
            let _e8528 = storage_0_2_[(_e8453 + 18u)];
            let _e8533 = storage_0_2_[(_e8453 + 19u)];
            inverse_bind[0u] = _e8458;
            inverse_bind[(0u + 1u)] = _e8463;
            inverse_bind[(0u + 2u)] = _e8468;
            inverse_bind[(0u + 3u)] = _e8473;
            inverse_bind[(0u + 4u)] = _e8478;
            inverse_bind[(0u + 5u)] = _e8483;
            inverse_bind[(0u + 6u)] = _e8488;
            inverse_bind[(0u + 7u)] = _e8493;
            inverse_bind[(0u + 8u)] = _e8498;
            inverse_bind[(0u + 9u)] = _e8503;
            inverse_bind[(0u + 10u)] = _e8508;
            inverse_bind[(0u + 11u)] = _e8513;
            inverse_bind[(0u + 12u)] = _e8518;
            inverse_bind[(0u + 13u)] = _e8523;
            inverse_bind[(0u + 14u)] = _e8528;
            inverse_bind[(0u + 15u)] = _e8533;
            let _e8568 = model1_[0u];
            let _e8569 = bitcast<f32>(_e8568);
            let _e8574 = model1_[(0u + 1u)];
            let _e8575 = bitcast<f32>(_e8574);
            let _e8580 = model1_[(0u + 2u)];
            let _e8581 = bitcast<f32>(_e8580);
            let _e8586 = model1_[(0u + 3u)];
            let _e8587 = bitcast<f32>(_e8586);
            let _e8592 = model1_[(0u + 4u)];
            let _e8593 = bitcast<f32>(_e8592);
            let _e8598 = model1_[(0u + 5u)];
            let _e8599 = bitcast<f32>(_e8598);
            let _e8604 = model1_[(0u + 6u)];
            let _e8605 = bitcast<f32>(_e8604);
            let _e8610 = model1_[(0u + 7u)];
            let _e8611 = bitcast<f32>(_e8610);
            let _e8616 = model1_[(0u + 8u)];
            let _e8617 = bitcast<f32>(_e8616);
            let _e8622 = model1_[(0u + 9u)];
            let _e8623 = bitcast<f32>(_e8622);
            let _e8628 = model1_[(0u + 10u)];
            let _e8629 = bitcast<f32>(_e8628);
            let _e8634 = model1_[(0u + 11u)];
            let _e8635 = bitcast<f32>(_e8634);
            let _e8640 = model1_[(0u + 12u)];
            let _e8641 = bitcast<f32>(_e8640);
            let _e8646 = model1_[(0u + 13u)];
            let _e8647 = bitcast<f32>(_e8646);
            let _e8652 = model1_[(0u + 14u)];
            let _e8653 = bitcast<f32>(_e8652);
            let _e8658 = model1_[(0u + 15u)];
            let _e8659 = bitcast<f32>(_e8658);
            let _e8662 = inverse_bind[0u];
            let _e8663 = bitcast<f32>(_e8662);
            let _e8669 = inverse_bind[(0u + 1u)];
            let _e8670 = bitcast<f32>(_e8669);
            let _e8677 = inverse_bind[(0u + 2u)];
            let _e8678 = bitcast<f32>(_e8677);
            let _e8685 = inverse_bind[(0u + 3u)];
            let _e8686 = bitcast<f32>(_e8685);
            let _e8714 = inverse_bind[(0u + 4u)];
            let _e8715 = bitcast<f32>(_e8714);
            let _e8720 = inverse_bind[(0u + 5u)];
            let _e8721 = bitcast<f32>(_e8720);
            let _e8726 = inverse_bind[(0u + 6u)];
            let _e8727 = bitcast<f32>(_e8726);
            let _e8732 = inverse_bind[(0u + 7u)];
            let _e8733 = bitcast<f32>(_e8732);
            let _e8766 = inverse_bind[(0u + 8u)];
            let _e8767 = bitcast<f32>(_e8766);
            let _e8772 = inverse_bind[(0u + 9u)];
            let _e8773 = bitcast<f32>(_e8772);
            let _e8778 = inverse_bind[(0u + 10u)];
            let _e8779 = bitcast<f32>(_e8778);
            let _e8784 = inverse_bind[(0u + 11u)];
            let _e8785 = bitcast<f32>(_e8784);
            let _e8818 = inverse_bind[(0u + 12u)];
            let _e8819 = bitcast<f32>(_e8818);
            let _e8824 = inverse_bind[(0u + 13u)];
            let _e8825 = bitcast<f32>(_e8824);
            let _e8830 = inverse_bind[(0u + 14u)];
            let _e8831 = bitcast<f32>(_e8830);
            let _e8836 = inverse_bind[(0u + 15u)];
            let _e8837 = bitcast<f32>(_e8836);
            skin[0u] = bitcast<u32>(((((_e8569 * _e8663) + (_e8593 * _e8670)) + (_e8617 * _e8678)) + (_e8641 * _e8686)));
            skin[(0u + 1u)] = bitcast<u32>(((((_e8575 * _e8663) + (_e8599 * _e8670)) + (_e8623 * _e8678)) + (_e8647 * _e8686)));
            skin[(0u + 2u)] = bitcast<u32>(((((_e8581 * _e8663) + (_e8605 * _e8670)) + (_e8629 * _e8678)) + (_e8653 * _e8686)));
            skin[(0u + 3u)] = bitcast<u32>(((((_e8587 * _e8663) + (_e8611 * _e8670)) + (_e8635 * _e8678)) + (_e8659 * _e8686)));
            skin[(0u + 4u)] = bitcast<u32>(((((_e8569 * _e8715) + (_e8593 * _e8721)) + (_e8617 * _e8727)) + (_e8641 * _e8733)));
            skin[(0u + 5u)] = bitcast<u32>(((((_e8575 * _e8715) + (_e8599 * _e8721)) + (_e8623 * _e8727)) + (_e8647 * _e8733)));
            skin[(0u + 6u)] = bitcast<u32>(((((_e8581 * _e8715) + (_e8605 * _e8721)) + (_e8629 * _e8727)) + (_e8653 * _e8733)));
            skin[(0u + 7u)] = bitcast<u32>(((((_e8587 * _e8715) + (_e8611 * _e8721)) + (_e8635 * _e8727)) + (_e8659 * _e8733)));
            skin[(0u + 8u)] = bitcast<u32>(((((_e8569 * _e8767) + (_e8593 * _e8773)) + (_e8617 * _e8779)) + (_e8641 * _e8785)));
            skin[(0u + 9u)] = bitcast<u32>(((((_e8575 * _e8767) + (_e8599 * _e8773)) + (_e8623 * _e8779)) + (_e8647 * _e8785)));
            skin[(0u + 10u)] = bitcast<u32>(((((_e8581 * _e8767) + (_e8605 * _e8773)) + (_e8629 * _e8779)) + (_e8653 * _e8785)));
            skin[(0u + 11u)] = bitcast<u32>(((((_e8587 * _e8767) + (_e8611 * _e8773)) + (_e8635 * _e8779)) + (_e8659 * _e8785)));
            skin[(0u + 12u)] = bitcast<u32>(((((_e8569 * _e8819) + (_e8593 * _e8825)) + (_e8617 * _e8831)) + (_e8641 * _e8837)));
            skin[(0u + 13u)] = bitcast<u32>(((((_e8575 * _e8819) + (_e8599 * _e8825)) + (_e8623 * _e8831)) + (_e8647 * _e8837)));
            skin[(0u + 14u)] = bitcast<u32>(((((_e8581 * _e8819) + (_e8605 * _e8825)) + (_e8629 * _e8831)) + (_e8653 * _e8837)));
            skin[(0u + 15u)] = bitcast<u32>(((((_e8587 * _e8819) + (_e8611 * _e8825)) + (_e8635 * _e8831)) + (_e8659 * _e8837)));
            let _e8946 = skin[(0u + 15u)];
            let _e8949 = skin[(0u + 14u)];
            let _e8952 = skin[(0u + 13u)];
            let _e8955 = skin[(0u + 12u)];
            let _e8958 = skin[(0u + 11u)];
            let _e8961 = skin[(0u + 10u)];
            let _e8964 = skin[(0u + 9u)];
            let _e8967 = skin[(0u + 8u)];
            let _e8970 = skin[(0u + 7u)];
            let _e8973 = skin[(0u + 6u)];
            let _e8976 = skin[(0u + 5u)];
            let _e8979 = skin[(0u + 4u)];
            let _e8982 = skin[(0u + 3u)];
            let _e8985 = skin[(0u + 2u)];
            let _e8988 = skin[(0u + 1u)];
            let _e8991 = skin[0u];
            storage_0_5_[_e8340] = _e8991;
            storage_0_5_[_e8345] = _e8988;
            storage_0_5_[_e8350] = _e8985;
            storage_0_5_[_e8355] = _e8982;
            storage_0_5_[_e8360] = _e8979;
            storage_0_5_[_e8365] = _e8976;
            storage_0_5_[_e8370] = _e8973;
            storage_0_5_[_e8375] = _e8970;
            storage_0_5_[_e8380] = _e8967;
            storage_0_5_[_e8385] = _e8964;
            storage_0_5_[_e8390] = _e8961;
            storage_0_5_[_e8395] = _e8958;
            storage_0_5_[_e8400] = _e8955;
            storage_0_5_[_e8405] = _e8952;
            storage_0_5_[_e8410] = _e8949;
            storage_0_5_[_e8415] = _e8946;
            let _e9026 = skin[0u];
            let _e9027 = bitcast<f32>(_e9026);
            let _e9032 = skin[(0u + 1u)];
            let _e9033 = bitcast<f32>(_e9032);
            let _e9038 = skin[(0u + 2u)];
            let _e9039 = bitcast<f32>(_e9038);
            let _e9044 = skin[(0u + 4u)];
            let _e9045 = bitcast<f32>(_e9044);
            let _e9050 = skin[(0u + 5u)];
            let _e9051 = bitcast<f32>(_e9050);
            let _e9056 = skin[(0u + 6u)];
            let _e9057 = bitcast<f32>(_e9056);
            let _e9062 = skin[(0u + 8u)];
            let _e9063 = bitcast<f32>(_e9062);
            let _e9068 = skin[(0u + 9u)];
            let _e9069 = bitcast<f32>(_e9068);
            let _e9074 = skin[(0u + 10u)];
            let _e9075 = bitcast<f32>(_e9074);
            let _e9090 = dot(vec3<f32>(cross(vec3<f32>(_e9027, _e9033, _e9039), vec3<f32>(_e9045, _e9051, _e9057)).x, cross(vec3<f32>(_e9027, _e9033, _e9039), vec3<f32>(_e9045, _e9051, _e9057)).y, cross(vec3<f32>(_e9027, _e9033, _e9039), vec3<f32>(_e9045, _e9051, _e9057)).z), vec3<f32>(_e9063, _e9069, _e9075));
            let _e9103 = select((1f / _e9090), 0f, (!((abs(_e9090) <= 3.4028235e38f)) | !((abs(_e9090) >= 0.000000000001f))));
            if (_e9103 == 0f) {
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
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e9027, _e9033, _e9039), vec3<f32>(_e9045, _e9051, _e9057)).z * _e9103);
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e9027, _e9033, _e9039), vec3<f32>(_e9045, _e9051, _e9057)).y * _e9103);
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e9027, _e9033, _e9039), vec3<f32>(_e9045, _e9051, _e9057)).x * _e9103);
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_ = (_e9103 * cross(vec3<f32>(_e9063, _e9069, _e9075), vec3<f32>(_e9027, _e9033, _e9039)).z);
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_ = (_e9103 * cross(vec3<f32>(_e9063, _e9069, _e9075), vec3<f32>(_e9027, _e9033, _e9039)).y);
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_ = (_e9103 * cross(vec3<f32>(_e9063, _e9069, _e9075), vec3<f32>(_e9027, _e9033, _e9039)).x);
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_ = (_e9103 * cross(vec3<f32>(_e9045, _e9051, _e9057), vec3<f32>(_e9063, _e9069, _e9075)).z);
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e9045, _e9051, _e9057), vec3<f32>(_e9063, _e9069, _e9075)).y * _e9103);
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e9045, _e9051, _e9057), vec3<f32>(_e9063, _e9069, _e9075)).x * _e9103);
            }
            let _e9167 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_;
            let _e9169 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_;
            let _e9171 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_;
            let _e9173 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_;
            let _e9175 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_;
            let _e9177 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_;
            let _e9179 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_;
            let _e9181 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_;
            let _e9183 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_;
            _43_[0u] = bitcast<u32>(_e9183);
            _43_[(0u + 1u)] = bitcast<u32>(_e9181);
            _43_[(0u + 2u)] = bitcast<u32>(_e9179);
            _43_[(0u + 3u)] = bitcast<u32>(0f);
            _43_[(0u + 4u)] = bitcast<u32>(_e9177);
            _43_[(0u + 5u)] = bitcast<u32>(_e9175);
            _43_[(0u + 6u)] = bitcast<u32>(_e9173);
            _43_[(0u + 7u)] = bitcast<u32>(0f);
            _43_[(0u + 8u)] = bitcast<u32>(_e9171);
            _43_[(0u + 9u)] = bitcast<u32>(_e9169);
            _43_[(0u + 10u)] = bitcast<u32>(_e9167);
            let _e9240 = (0u + 11u);
            _43_[_e9240] = 0u;
            _43_[(_e9240 + 1u)] = 0u;
            _43_[(_e9240 + 2u)] = 0u;
            _43_[(_e9240 + 3u)] = 0u;
            _43_[(0u + 15u)] = bitcast<u32>(1f);
            let _e9264 = _43_[(0u + 3u)];
            let _e9267 = _43_[(0u + 2u)];
            let _e9270 = _43_[(0u + 1u)];
            let _e9273 = _43_[0u];
            let _e9276 = _43_[(0u + 15u)];
            let _e9279 = _43_[(0u + 14u)];
            let _e9282 = _43_[(0u + 13u)];
            let _e9285 = _43_[(0u + 12u)];
            let _e9288 = _43_[(0u + 11u)];
            let _e9291 = _43_[(0u + 10u)];
            let _e9294 = _43_[(0u + 9u)];
            let _e9297 = _43_[(0u + 8u)];
            let _e9300 = _43_[(0u + 7u)];
            let _e9303 = _43_[(0u + 6u)];
            let _e9306 = _43_[(0u + 5u)];
            let _e9309 = _43_[(0u + 4u)];
            storage_0_5_[(_e8340 | 16u)] = _e9273;
            storage_0_5_[(_e8340 | 17u)] = _e9270;
            storage_0_5_[(_e8340 | 18u)] = _e9267;
            storage_0_5_[(_e8340 | 19u)] = _e9264;
            storage_0_5_[(_e8340 | 20u)] = _e9309;
            storage_0_5_[(_e8340 | 21u)] = _e9306;
            storage_0_5_[(_e8340 | 22u)] = _e9303;
            storage_0_5_[(_e8340 | 23u)] = _e9300;
            storage_0_5_[(_e8340 | 24u)] = _e9297;
            storage_0_5_[(_e8340 | 25u)] = _e9294;
            storage_0_5_[(_e8340 | 26u)] = _e9291;
            storage_0_5_[(_e8340 | 27u)] = _e9288;
            storage_0_5_[(_e8340 | 28u)] = _e9285;
            storage_0_5_[(_e8340 | 29u)] = _e9282;
            storage_0_5_[(_e8340 | 30u)] = _e9279;
            storage_0_5_[(_e8340 | 31u)] = _e9276;
            let _e9375 = (_e8337 + 1u);
            if (_e9375 == _e74) {
                break;
            } else {
                joint_u002e_sroa_u002e_0_ = _e9375;
                continue;
            }
        }
    }
    return;
}
