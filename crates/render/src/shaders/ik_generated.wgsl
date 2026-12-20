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
                                                            let _e926 = acos(clamp(((((_e546 * _e546) + (_e913 * _e913)) - (_e548 * _e548)) / ((_e546 * 2f) * _e913)), -1f, 1f));
                                                            let _e927 = sin(_e926);
                                                            let _e928 = cos(_e926);
                                                            let _e935 = (((_e885 * _e897) * _e927) + (_e566 * _e928));
                                                            let _e936 = (((_e889 * _e897) * _e927) + (_e567 * _e928));
                                                            let _e937 = (((_e893 * _e897) * _e927) + (_e568 * _e928));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[0u] = bitcast<u32>(_e935);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[(0u + 1u)] = bitcast<u32>(_e936);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[(0u + 2u)] = bitcast<u32>(_e937);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[0u] = bitcast<u32>(((_e566 * _e913) - (_e546 * _e935)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[(0u + 1u)] = bitcast<u32>(((_e567 * _e913) - (_e546 * _e936)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[(0u + 2u)] = bitcast<u32>(((_e568 * _e913) - (_e546 * _e937)));
                                                            let _e975 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[0u];
                                                            let _e976 = bitcast<f32>(_e975);
                                                            let _e981 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[(0u + 1u)];
                                                            let _e982 = bitcast<f32>(_e981);
                                                            let _e987 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[(0u + 2u)];
                                                            let _e988 = bitcast<f32>(_e987);
                                                            let _e990 = length(vec3<f32>(_e976, _e982, _e988));
                                                            if (_e990 > 0f) {
                                                                if !((abs(_e990) <= 3.4028235e38f)) {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u] = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)] = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)] = 0u;
                                                                } else {
                                                                    let _e1009 = (1f / _e990);
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u] = bitcast<u32>((_e976 * _e1009));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)] = bitcast<u32>((_e982 * _e1009));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)] = bitcast<u32>((_e988 * _e1009));
                                                                }
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u] = 0u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)] = 0u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)] = 0u;
                                                            }
                                                            let _e1039 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u];
                                                            let _e1047 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)];
                                                            let _e1057 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)];
                                                            if select(false, (bitcast<f32>(_e1057) == 0f), select(false, (bitcast<f32>(_e1047) == 0f), (bitcast<f32>(_e1039) == 0f))) {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 0u;
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[0u] = bitcast<u32>(_e755);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[(0u + 1u)] = bitcast<u32>(_e756);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[(0u + 2u)] = bitcast<u32>(_e757);
                                                                let _e1080 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[0u];
                                                                let _e1081 = bitcast<f32>(_e1080);
                                                                let _e1086 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[(0u + 1u)];
                                                                let _e1087 = bitcast<f32>(_e1086);
                                                                let _e1092 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[(0u + 2u)];
                                                                let _e1093 = bitcast<f32>(_e1092);
                                                                let _e1096 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[0u];
                                                                let _e1097 = bitcast<f32>(_e1096);
                                                                let _e1102 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[(0u + 1u)];
                                                                let _e1103 = bitcast<f32>(_e1102);
                                                                let _e1108 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[(0u + 2u)];
                                                                let _e1109 = bitcast<f32>(_e1108);
                                                                let _e1112 = dot(vec3<f32>(_e1081, _e1087, _e1093), vec3<f32>(_e1097, _e1103, _e1109));
                                                                if (_e1112 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e1112 < -0.99999976f) {
                                                                        let _e1147 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1093) & 2147483648u)));
                                                                        let _e1150 = (-1f / (_e1093 + _e1147));
                                                                        let _e1158 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e1158 * -(_e1087));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e1147 + ((_e1087 * _e1087) * _e1150)) * _e1158);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e1081 * _e1087) * _e1150) * _e1158);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e1112 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1081, _e1087, _e1093), vec3<f32>(_e1097, _e1103, _e1109)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1081, _e1087, _e1093), vec3<f32>(_e1097, _e1103, _e1109)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1081, _e1087, _e1093), vec3<f32>(_e1097, _e1103, _e1109)).x;
                                                                    }
                                                                }
                                                                let _e1173 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1175 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1177 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1179 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1189 = (1f / sqrt(((_e1173 * _e1173) + ((_e1175 * _e1175) + ((_e1177 * _e1177) + (_e1179 * _e1179))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[0u] = bitcast<u32>((_e1179 * _e1189));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 1u)] = bitcast<u32>((_e1177 * _e1189));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 2u)] = bitcast<u32>((_e1175 * _e1189));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 3u)] = bitcast<u32>((_e1173 * _e1189));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[0u] = bitcast<u32>(_e798);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[(0u + 1u)] = bitcast<u32>(_e799);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[(0u + 2u)] = bitcast<u32>(_e800);
                                                                let _e1229 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 3u)];
                                                                let _e1230 = bitcast<f32>(_e1229);
                                                                let _e1233 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[0u];
                                                                let _e1234 = bitcast<f32>(_e1233);
                                                                let _e1239 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 1u)];
                                                                let _e1240 = bitcast<f32>(_e1239);
                                                                let _e1245 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 2u)];
                                                                let _e1246 = bitcast<f32>(_e1245);
                                                                let _e1251 = ((_e1230 * _e1230) - dot(vec3<f32>(_e1234, _e1240, _e1246), vec3<f32>(_e1234, _e1240, _e1246)));
                                                                let _e1254 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[0u];
                                                                let _e1255 = bitcast<f32>(_e1254);
                                                                let _e1260 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[(0u + 1u)];
                                                                let _e1261 = bitcast<f32>(_e1260);
                                                                let _e1266 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[(0u + 2u)];
                                                                let _e1267 = bitcast<f32>(_e1266);
                                                                let _e1275 = (dot(vec3<f32>(_e1255, _e1261, _e1267), vec3<f32>(_e1234, _e1240, _e1246)) * 2f);
                                                                let _e1295 = (_e1230 * 2f);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[0u] = bitcast<u32>(((_e1295 * cross(vec3<f32>(_e1234, _e1240, _e1246), vec3<f32>(_e1255, _e1261, _e1267)).x) + ((_e1251 * _e1255) + (_e1234 * _e1275))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[(0u + 1u)] = bitcast<u32>((((_e1251 * _e1261) + (_e1240 * _e1275)) + (_e1295 * cross(vec3<f32>(_e1234, _e1240, _e1246), vec3<f32>(_e1255, _e1261, _e1267)).y)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[(0u + 2u)] = bitcast<u32>((((_e1251 * _e1267) + (_e1246 * _e1275)) + (_e1295 * cross(vec3<f32>(_e1234, _e1240, _e1246), vec3<f32>(_e1255, _e1261, _e1267)).z)));
                                                                let _e1317 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[0u];
                                                                let _e1318 = bitcast<f32>(_e1317);
                                                                let _e1323 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[(0u + 1u)];
                                                                let _e1324 = bitcast<f32>(_e1323);
                                                                let _e1329 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[(0u + 2u)];
                                                                let _e1330 = bitcast<f32>(_e1329);
                                                                let _e1333 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u];
                                                                let _e1334 = bitcast<f32>(_e1333);
                                                                let _e1339 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)];
                                                                let _e1340 = bitcast<f32>(_e1339);
                                                                let _e1345 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)];
                                                                let _e1346 = bitcast<f32>(_e1345);
                                                                let _e1349 = dot(vec3<f32>(_e1318, _e1324, _e1330), vec3<f32>(_e1334, _e1340, _e1346));
                                                                if (_e1349 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e1349 < -0.99999976f) {
                                                                        let _e1384 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1330) & 2147483648u)));
                                                                        let _e1387 = (-1f / (_e1330 + _e1384));
                                                                        let _e1395 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e1395 * -(_e1324));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e1384 + ((_e1324 * _e1324) * _e1387)) * _e1395);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e1318 * _e1324) * _e1387) * _e1395);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e1349 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1318, _e1324, _e1330), vec3<f32>(_e1334, _e1340, _e1346)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1318, _e1324, _e1330), vec3<f32>(_e1334, _e1340, _e1346)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1318, _e1324, _e1330), vec3<f32>(_e1334, _e1340, _e1346)).x;
                                                                    }
                                                                }
                                                                let _e1410 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1412 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1414 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1416 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1426 = (1f / sqrt(((_e1410 * _e1410) + ((_e1412 * _e1412) + ((_e1414 * _e1414) + (_e1416 * _e1416))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[0u] = bitcast<u32>((_e1416 * _e1426));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 1u)] = bitcast<u32>((_e1414 * _e1426));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 2u)] = bitcast<u32>((_e1412 * _e1426));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 3u)] = bitcast<u32>((_e1410 * _e1426));
                                                                let _e1453 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[0u];
                                                                storage_0_4_[(_e233 + 8u)] = _e1453;
                                                                let _e1462 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 1u)];
                                                                storage_0_4_[(_e233 + 9u)] = _e1462;
                                                                let _e1471 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 2u)];
                                                                storage_0_4_[(_e233 + 10u)] = _e1471;
                                                                let _e1480 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 3u)];
                                                                storage_0_4_[(_e233 + 11u)] = _e1480;
                                                                let _e1487 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[0u];
                                                                storage_0_4_[(_e233 + 12u)] = _e1487;
                                                                let _e1496 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 1u)];
                                                                storage_0_4_[(_e233 + 13u)] = _e1496;
                                                                let _e1505 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 2u)];
                                                                storage_0_4_[(_e233 + 14u)] = _e1505;
                                                                let _e1514 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 3u)];
                                                                storage_0_4_[(_e233 + 15u)] = _e1514;
                                                                let _e1522 = storage_0_2_[((_e333 * 20u) + _e54)];
                                                                if (_e1522 < _e333) {
                                                                    let _e1526 = ((_e1522 * 36u) + _e59);
                                                                    let _e1531 = storage_0_4_[(_e1526 + 16u)];
                                                                    let _e1536 = storage_0_4_[(_e1526 + 17u)];
                                                                    let _e1541 = storage_0_4_[(_e1526 + 18u)];
                                                                    let _e1546 = storage_0_4_[(_e1526 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_4 = _e1546;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_5 = _e1541;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_6 = _e1536;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_7 = _e1531;
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_4 = 1065353216u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_5 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_6 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_7 = 0u;
                                                                }
                                                                let _e1560 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_4;
                                                                let _e1562 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_5;
                                                                let _e1564 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_6;
                                                                let _e1566 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_7;
                                                                storage_0_4_[_e233] = _e1566;
                                                                storage_0_4_[(_e233 + 1u)] = _e1564;
                                                                storage_0_4_[(_e233 + 2u)] = _e1562;
                                                                storage_0_4_[(_e233 + 3u)] = _e1560;
                                                                let _e1588 = storage_0_2_[((_e338 * 20u) + _e54)];
                                                                if (_e1588 < _e338) {
                                                                    let _e1592 = ((_e1588 * 36u) + _e59);
                                                                    let _e1597 = storage_0_4_[(_e1592 + 16u)];
                                                                    let _e1602 = storage_0_4_[(_e1592 + 17u)];
                                                                    let _e1607 = storage_0_4_[(_e1592 + 18u)];
                                                                    let _e1612 = storage_0_4_[(_e1592 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_ = _e1612;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_1 = _e1607;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_2 = _e1602;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_3 = _e1597;
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_ = 1065353216u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_1 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_2 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_3 = 0u;
                                                                }
                                                                let _e1626 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_;
                                                                let _e1628 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_1;
                                                                let _e1630 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_2;
                                                                let _e1632 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_3;
                                                                storage_0_4_[(_e233 + 4u)] = _e1632;
                                                                storage_0_4_[(_e233 + 5u)] = _e1630;
                                                                storage_0_4_[(_e233 + 6u)] = _e1628;
                                                                storage_0_4_[(_e233 + 7u)] = _e1626;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                            }
                                                            let _e1650 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e1650;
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
                            let _e1657 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_ret[0u] = _e1657;
                            let _e1662 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_ret[0u];
                            if (_e1662 == 0u) {
                                total_u002e_sroa_u002e_6_u002e_2_ = _e257;
                                total_u002e_sroa_u002e_4_u002e_2_ = _e255;
                                total_u002e_sroa_u002e_0_u002e_2_ = _e253;
                                weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e249;
                            } else {
                                let _e1671 = ((_e284 * 36u) + _e59);
                                let _e1673 = (_e1671 + 12u);
                                let _e1676 = storage_0_4_[_e1673];
                                let _e1679 = (_e1671 + 13u);
                                let _e1682 = storage_0_4_[_e1679];
                                let _e1685 = (_e1671 + 14u);
                                let _e1688 = storage_0_4_[_e1685];
                                let _e1692 = ((_e279 * 36u) + _e59);
                                let _e1694 = (_e1692 + 12u);
                                let _e1697 = storage_0_4_[_e1694];
                                let _e1700 = (_e1692 + 13u);
                                let _e1703 = storage_0_4_[_e1700];
                                let _e1706 = (_e1692 + 14u);
                                let _e1709 = storage_0_4_[_e1706];
                                let _e1718 = ((_e289 * 36u) + _e59);
                                let _e1723 = storage_0_4_[(_e1718 + 12u)];
                                let _e1729 = storage_0_4_[(_e1718 + 13u)];
                                let _e1735 = storage_0_4_[(_e1718 + 14u)];
                                let _e1739 = storage_0_4_[_e1673];
                                let _e1743 = storage_0_4_[_e1679];
                                let _e1747 = storage_0_4_[_e1685];
                                let _e1754 = (length(vec3<f32>((bitcast<f32>(_e1676) - bitcast<f32>(_e1697)), (bitcast<f32>(_e1682) - bitcast<f32>(_e1703)), (bitcast<f32>(_e1688) - bitcast<f32>(_e1709)))) + length(vec3<f32>((bitcast<f32>(_e1723) - bitcast<f32>(_e1739)), (bitcast<f32>(_e1729) - bitcast<f32>(_e1743)), (bitcast<f32>(_e1735) - bitcast<f32>(_e1747)))));
                                let _e1757 = storage_0_3_[_e297];
                                let _e1761 = storage_0_3_[_e302];
                                let _e1765 = storage_0_3_[_e307];
                                let _e1769 = storage_0_4_[_e1694];
                                let _e1773 = storage_0_4_[_e1700];
                                let _e1777 = storage_0_4_[_e1706];
                                let _e1779 = (bitcast<f32>(_e1757) - bitcast<f32>(_e1769));
                                let _e1780 = (bitcast<f32>(_e1761) - bitcast<f32>(_e1773));
                                let _e1781 = (bitcast<f32>(_e1765) - bitcast<f32>(_e1777));
                                let _e1783 = length(vec3<f32>(_e1779, _e1780, _e1781));
                                if ((_e1754 <= 0f) | (_e1783 <= 0f)) {
                                    total_u002e_sroa_u002e_6_u002e_2_ = _e257;
                                    total_u002e_sroa_u002e_4_u002e_2_ = _e255;
                                    total_u002e_sroa_u002e_0_u002e_2_ = _e253;
                                    weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e249;
                                } else {
                                    let _e1796 = (_e1783 - _e1754);
                                    let _e1801 = (select(0f, _e1796, (_e1796 > 0f)) * _e271);
                                    total_u002e_sroa_u002e_6_u002e_2_ = (_e257 + ((_e1781 / _e1783) * _e1801));
                                    total_u002e_sroa_u002e_4_u002e_2_ = (_e255 + ((_e1780 / _e1783) * _e1801));
                                    total_u002e_sroa_u002e_0_u002e_2_ = (_e253 + ((_e1779 / _e1783) * _e1801));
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
                    let _e1822 = total_u002e_sroa_u002e_6_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_6_u002e_2_ = _e1822;
                    let _e1825 = total_u002e_sroa_u002e_4_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_4_u002e_2_ = _e1825;
                    let _e1828 = total_u002e_sroa_u002e_0_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_0_u002e_2_ = _e1828;
                    let _e1831 = weight_sum_u002e_sroa_u002e_0_u002e_2_;
                    out_u002e_weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e1831;
                    let _e1834 = (_e251 + 1u);
                    if (_e1834 == _e69) {
                        total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e1822;
                        total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa = _e1825;
                        total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1828;
                        weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1831;
                        break;
                    } else {
                        weight_sum_u002e_sroa_u002e_0_u002e_090_ = _e1831;
                        index_u002e_sroa_u002e_0_u002e_089_ = _e1834;
                        total_u002e_sroa_u002e_0_u002e_088_ = _e1828;
                        total_u002e_sroa_u002e_4_u002e_087_ = _e1825;
                        total_u002e_sroa_u002e_6_u002e_086_ = _e1822;
                        continue;
                    }
                }
            }
            let _e1854 = total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
            let _e1856 = total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa;
            let _e1858 = total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e1860 = weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            if !((_e1860 <= 0f)) {
                let _e1867 = ((_e1858 / _e1860) * _e212);
                let _e1868 = ((_e1856 / _e1860) * _e212);
                let _e1869 = ((_e1854 / _e1860) * _e212);
                shift[0u] = bitcast<u32>(_e1867);
                shift[(0u + 1u)] = bitcast<u32>(_e1868);
                shift[(0u + 2u)] = bitcast<u32>(_e1869);
                if ((!((abs(_e1867) <= 3.4028235e38f)) | !((abs(_e1868) <= 3.4028235e38f))) | !((abs(_e1869) <= 3.4028235e38f))) {
                } else {
                    let _e1902 = storage_0_2_[((_e206 * 20u) + _e54)];
                    if (_e1902 < _e206) {
                        let _e1906 = ((_e1902 * 36u) + _e59);
                        let _e1911 = storage_0_4_[(_e1906 + 16u)];
                        let _e1917 = storage_0_4_[(_e1906 + 17u)];
                        let _e1923 = storage_0_4_[(_e1906 + 18u)];
                        let _e1929 = storage_0_4_[(_e1906 + 19u)];
                        w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1929);
                        z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1923);
                        y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1917);
                        x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1911);
                    } else {
                        w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    }
                    let _e1944 = w_u002e_sroa_u002e_0_u002e_0_;
                    let _e1946 = z_u002e_sroa_u002e_0_u002e_0_;
                    let _e1948 = y_u002e_sroa_u002e_0_u002e_0_;
                    let _e1950 = x_u002e_sroa_u002e_0_u002e_0_;
                    let _e1957 = ((_e1944 * _e1944) + ((_e1946 * _e1946) + ((_e1948 * _e1948) + (_e1950 * _e1950))));
                    _43_[0u] = bitcast<u32>((-(_e1950) / _e1957));
                    _43_[(0u + 1u)] = bitcast<u32>((-(_e1948) / _e1957));
                    _43_[(0u + 2u)] = bitcast<u32>((-(_e1946) / _e1957));
                    _43_[(0u + 3u)] = bitcast<u32>((_e1944 / _e1957));
                    let _e1987 = _43_[(0u + 3u)];
                    let _e1988 = bitcast<f32>(_e1987);
                    let _e1991 = _43_[0u];
                    let _e1992 = bitcast<f32>(_e1991);
                    let _e1997 = _43_[(0u + 1u)];
                    let _e1998 = bitcast<f32>(_e1997);
                    let _e2003 = _43_[(0u + 2u)];
                    let _e2004 = bitcast<f32>(_e2003);
                    let _e2009 = ((_e1988 * _e1988) - dot(vec3<f32>(_e1992, _e1998, _e2004), vec3<f32>(_e1992, _e1998, _e2004)));
                    let _e2012 = shift[0u];
                    let _e2013 = bitcast<f32>(_e2012);
                    let _e2018 = shift[(0u + 1u)];
                    let _e2019 = bitcast<f32>(_e2018);
                    let _e2024 = shift[(0u + 2u)];
                    let _e2025 = bitcast<f32>(_e2024);
                    let _e2033 = (dot(vec3<f32>(_e2013, _e2019, _e2025), vec3<f32>(_e1992, _e1998, _e2004)) * 2f);
                    let _e2053 = (_e1988 * 2f);
                    _42_[0u] = bitcast<u32>(((_e2053 * cross(vec3<f32>(_e1992, _e1998, _e2004), vec3<f32>(_e2013, _e2019, _e2025)).x) + ((_e2009 * _e2013) + (_e1992 * _e2033))));
                    _42_[(0u + 1u)] = bitcast<u32>((((_e2009 * _e2019) + (_e1998 * _e2033)) + (_e2053 * cross(vec3<f32>(_e1992, _e1998, _e2004), vec3<f32>(_e2013, _e2019, _e2025)).y)));
                    _42_[(0u + 2u)] = bitcast<u32>((((_e2009 * _e2025) + (_e2004 * _e2033)) + (_e2053 * cross(vec3<f32>(_e1992, _e1998, _e2004), vec3<f32>(_e2013, _e2019, _e2025)).z)));
                    let _e2075 = ((_e206 * 36u) + _e59);
                    let _e2078 = storage_0_4_[_e2075];
                    let _e2081 = (_e2075 + 1u);
                    let _e2084 = storage_0_4_[_e2081];
                    let _e2087 = (_e2075 + 2u);
                    let _e2090 = storage_0_4_[_e2087];
                    let _e2094 = _42_[0u];
                    let _e2101 = _42_[(0u + 1u)];
                    let _e2108 = _42_[(0u + 2u)];
                    storage_0_4_[_e2075] = bitcast<u32>((bitcast<f32>(_e2094) + bitcast<f32>(_e2078)));
                    storage_0_4_[_e2081] = bitcast<u32>((bitcast<f32>(_e2101) + bitcast<f32>(_e2084)));
                    storage_0_4_[_e2087] = bitcast<u32>((bitcast<f32>(_e2108) + bitcast<f32>(_e2090)));
                }
            }
        }
    }
    if (_e69 == 0u) {
    } else {
        let _e2186 = ((_e74 * 36u) + _e59);
        let _e2202 = (_e2186 + 8u);
        let _e2204 = (_e2186 + 9u);
        let _e2206 = (_e2186 + 10u);
        let _e2208 = (_e2186 + 11u);
        index_u002e_sroa_u002e_0_u002e_047_ = 0u;
        loop {
            let _e2264 = index_u002e_sroa_u002e_0_u002e_047_;
            let _e2267 = ((_e2264 << 4u) + _e64);
            let _e2270 = storage_0_3_[_e2267];
            switch _e2270 {
                case 0u: {
                    let _e2275 = storage_0_3_[(_e2267 + 1u)];
                    let _e2280 = storage_0_3_[(_e2267 + 2u)];
                    let _e2285 = storage_0_3_[(_e2267 + 3u)];
                    _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                    let _e2290 = storage_0_3_[(_e2267 + 12u)];
                    let _e2291 = bitcast<f32>(_e2290);
                    let _e2296 = storage_0_3_[(_e2267 + 4u)];
                    let _e2301 = storage_0_3_[(_e2267 + 5u)];
                    let _e2306 = storage_0_3_[(_e2267 + 6u)];
                    _21_[0u] = _e2296;
                    _21_[(0u + 1u)] = _e2301;
                    _21_[(0u + 2u)] = _e2306;
                    unnamed_1[0u] = _e2275;
                    unnamed_1[(0u + 1u)] = _e2280;
                    unnamed_1[(0u + 2u)] = _e2285;
                    let _e2335 = unnamed_1[0u];
                    let _e2340 = unnamed_1[(0u + 1u)];
                    let _e2345 = unnamed_1[(0u + 2u)];
                    if (((_e2335 >= _e74) | (_e2340 >= _e74)) | (_e2345 >= _e74)) {
                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                    } else {
                        let _e2355 = _21_[0u];
                        let _e2356 = bitcast<f32>(_e2355);
                        if !((abs(_e2356) <= 3.4028235e38f)) {
                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        } else {
                            let _e2367 = _21_[(0u + 1u)];
                            let _e2368 = bitcast<f32>(_e2367);
                            if !((abs(_e2368) <= 3.4028235e38f)) {
                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                            } else {
                                let _e2379 = _21_[(0u + 2u)];
                                let _e2380 = bitcast<f32>(_e2379);
                                if ((_e2291 <= 0f) | !((abs(_e2380) <= 3.4028235e38f))) {
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                } else {
                                    let _e2395 = storage_0_2_[((_e2345 * 20u) + _e54)];
                                    if (_e2395 < _e74) {
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_ = 0u;
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_ = 0u;
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_cursor_u002e_sroa_u002e_0_ = _e2395;
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_step_u002e_sroa_u002e_0_ = 0u;
                                        loop {
                                            let _e2405 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_;
                                            let _e2407 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_;
                                            let _e2409 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_cursor_u002e_sroa_u002e_0_;
                                            let _e2411 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_step_u002e_sroa_u002e_0_;
                                            let _e2413 = (_e2409 == _e2335);
                                            if (_e2409 == _e2340) {
                                                if _e2413 {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2407;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                }
                                            } else {
                                                if _e2413 {
                                                    if (_e2405 == 1u) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2407;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 0u;
                                                    }
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2407;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = _e2405;
                                                }
                                            }
                                            let _e2433 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                            out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2433;
                                            let _e2436 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_;
                                            let _e2442 = storage_0_2_[((_e2409 * 20u) + _e54)];
                                            let _e2444 = (_e2411 + 1u);
                                            if ((_e2444 < _e74) & (_e2442 < _e74)) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_ = _e2436;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_ = _e2433;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_cursor_u002e_sroa_u002e_0_ = _e2442;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_step_u002e_sroa_u002e_0_ = _e2444;
                                                continue;
                                            } else {
                                                break;
                                            }
                                        }
                                        let _e2463 = out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                        if (_e2463 == 0u) {
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                        } else {
                                            let _e2470 = ((_e2335 * 36u) + _e59);
                                            let _e2475 = storage_0_4_[(_e2470 + 12u)];
                                            let _e2476 = bitcast<f32>(_e2475);
                                            let _e2481 = storage_0_4_[(_e2470 + 13u)];
                                            let _e2482 = bitcast<f32>(_e2481);
                                            let _e2487 = storage_0_4_[(_e2470 + 14u)];
                                            let _e2488 = bitcast<f32>(_e2487);
                                            let _e2491 = ((_e2340 * 36u) + _e59);
                                            let _e2493 = (_e2491 + 12u);
                                            let _e2496 = storage_0_4_[_e2493];
                                            let _e2499 = (_e2491 + 13u);
                                            let _e2502 = storage_0_4_[_e2499];
                                            let _e2505 = (_e2491 + 14u);
                                            let _e2508 = storage_0_4_[_e2505];
                                            let _e2510 = (bitcast<f32>(_e2496) - _e2476);
                                            let _e2511 = (bitcast<f32>(_e2502) - _e2482);
                                            let _e2512 = (bitcast<f32>(_e2508) - _e2488);
                                            let _e2515 = ((_e2345 * 36u) + _e59);
                                            let _e2520 = storage_0_4_[(_e2515 + 12u)];
                                            let _e2526 = storage_0_4_[(_e2515 + 13u)];
                                            let _e2532 = storage_0_4_[(_e2515 + 14u)];
                                            let _e2536 = storage_0_4_[_e2493];
                                            let _e2540 = storage_0_4_[_e2499];
                                            let _e2544 = storage_0_4_[_e2505];
                                            let _e2546 = (bitcast<f32>(_e2520) - bitcast<f32>(_e2536));
                                            let _e2547 = (bitcast<f32>(_e2526) - bitcast<f32>(_e2540));
                                            let _e2548 = (bitcast<f32>(_e2532) - bitcast<f32>(_e2544));
                                            let _e2550 = length(vec3<f32>(_e2510, _e2511, _e2512));
                                            let _e2552 = length(vec3<f32>(_e2546, _e2547, _e2548));
                                            if ((_e2550 <= 0.000001f) | (_e2552 <= 0.000001f)) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                            } else {
                                                let _e2560 = (_e2356 - _e2476);
                                                let _e2561 = (_e2368 - _e2482);
                                                let _e2562 = (_e2380 - _e2488);
                                                let _e2564 = length(vec3<f32>(_e2560, _e2561, _e2562));
                                                if !((_e2564 <= 0.000001f)) {
                                                    let _e2569 = (1f / _e2564);
                                                    let _e2570 = (_e2560 * _e2569);
                                                    let _e2571 = (_e2561 * _e2569);
                                                    let _e2572 = (_e2562 * _e2569);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[0u] = bitcast<u32>(_e2510);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[(0u + 1u)] = bitcast<u32>(_e2511);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[(0u + 2u)] = bitcast<u32>(_e2512);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[0u] = bitcast<u32>(_e2546);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[(0u + 1u)] = bitcast<u32>(_e2547);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[(0u + 2u)] = bitcast<u32>(_e2548);
                                                    let _e2601 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[0u];
                                                    let _e2602 = bitcast<f32>(_e2601);
                                                    let _e2607 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[(0u + 1u)];
                                                    let _e2608 = bitcast<f32>(_e2607);
                                                    let _e2613 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[(0u + 2u)];
                                                    let _e2614 = bitcast<f32>(_e2613);
                                                    let _e2617 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[0u];
                                                    let _e2618 = bitcast<f32>(_e2617);
                                                    let _e2623 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[(0u + 1u)];
                                                    let _e2624 = bitcast<f32>(_e2623);
                                                    let _e2629 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[(0u + 2u)];
                                                    let _e2630 = bitcast<f32>(_e2629);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[0u] = bitcast<u32>(cross(vec3<f32>(_e2602, _e2608, _e2614), vec3<f32>(_e2618, _e2624, _e2630)).x);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e2602, _e2608, _e2614), vec3<f32>(_e2618, _e2624, _e2630)).y);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e2602, _e2608, _e2614), vec3<f32>(_e2618, _e2624, _e2630)).z);
                                                    let _e2656 = (_e2550 * _e2552);
                                                    let _e2659 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[0u];
                                                    let _e2666 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[(0u + 1u)];
                                                    let _e2673 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[(0u + 2u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[0u] = bitcast<u32>((bitcast<f32>(_e2659) / _e2656));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[(0u + 1u)] = bitcast<u32>((bitcast<f32>(_e2666) / _e2656));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[(0u + 2u)] = bitcast<u32>((bitcast<f32>(_e2673) / _e2656));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[0u] = bitcast<u32>(_e2570);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[(0u + 1u)] = bitcast<u32>(_e2571);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[(0u + 2u)] = bitcast<u32>(_e2572);
                                                    let _e2704 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[0u];
                                                    let _e2705 = bitcast<f32>(_e2704);
                                                    let _e2710 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[(0u + 1u)];
                                                    let _e2711 = bitcast<f32>(_e2710);
                                                    let _e2716 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[(0u + 2u)];
                                                    let _e2717 = bitcast<f32>(_e2716);
                                                    let _e2720 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[0u];
                                                    let _e2721 = bitcast<f32>(_e2720);
                                                    let _e2726 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[(0u + 1u)];
                                                    let _e2727 = bitcast<f32>(_e2726);
                                                    let _e2732 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[(0u + 2u)];
                                                    let _e2733 = bitcast<f32>(_e2732);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u] = bitcast<u32>(cross(vec3<f32>(_e2705, _e2711, _e2717), vec3<f32>(_e2721, _e2727, _e2733)).x);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e2705, _e2711, _e2717), vec3<f32>(_e2721, _e2727, _e2733)).y);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e2705, _e2711, _e2717), vec3<f32>(_e2721, _e2727, _e2733)).z);
                                                    let _e2759 = (_e2510 / _e2550);
                                                    let _e2760 = (_e2511 / _e2550);
                                                    let _e2761 = (_e2512 / _e2550);
                                                    let _e2764 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u];
                                                    let _e2765 = bitcast<f32>(_e2764);
                                                    let _e2767 = (0u + 1u);
                                                    let _e2770 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2767];
                                                    let _e2771 = bitcast<f32>(_e2770);
                                                    let _e2773 = (0u + 2u);
                                                    let _e2776 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2773];
                                                    let _e2777 = bitcast<f32>(_e2776);
                                                    if !((dot(vec3<f32>(_e2765, _e2771, _e2777), vec3<f32>(_e2765, _e2771, _e2777)) <= 0.000000000001f)) {
                                                    } else {
                                                        let _e2786 = dot(vec3<f32>(_e2759, _e2760, _e2761), vec3<f32>(_e2570, _e2571, _e2572));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u] = bitcast<u32>((_e2759 - (_e2570 * _e2786)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2767] = bitcast<u32>((_e2760 - (_e2571 * _e2786)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2773] = bitcast<u32>((_e2761 - (_e2572 * _e2786)));
                                                    }
                                                    let _e2802 = (_e2546 / _e2552);
                                                    let _e2803 = (_e2547 / _e2552);
                                                    let _e2804 = (_e2548 / _e2552);
                                                    let _e2807 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u];
                                                    let _e2808 = bitcast<f32>(_e2807);
                                                    let _e2811 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2767];
                                                    let _e2812 = bitcast<f32>(_e2811);
                                                    let _e2815 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2773];
                                                    let _e2816 = bitcast<f32>(_e2815);
                                                    if !((dot(vec3<f32>(_e2808, _e2812, _e2816), vec3<f32>(_e2808, _e2812, _e2816)) <= 0.000000000001f)) {
                                                    } else {
                                                        let _e2825 = dot(vec3<f32>(_e2802, _e2803, _e2804), vec3<f32>(_e2570, _e2571, _e2572));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u] = bitcast<u32>((_e2802 - (_e2570 * _e2825)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2767] = bitcast<u32>((_e2803 - (_e2571 * _e2825)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2773] = bitcast<u32>((_e2804 - (_e2572 * _e2825)));
                                                    }
                                                    let _e2843 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u];
                                                    let _e2844 = bitcast<f32>(_e2843);
                                                    let _e2847 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2767];
                                                    let _e2848 = bitcast<f32>(_e2847);
                                                    let _e2851 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2773];
                                                    let _e2852 = bitcast<f32>(_e2851);
                                                    if !((dot(vec3<f32>(_e2844, _e2848, _e2852), vec3<f32>(_e2844, _e2848, _e2852)) <= 0.000000000001f)) {
                                                    } else {
                                                        let _e2867 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e2572) & 2147483648u)));
                                                        let _e2870 = (-1f / (_e2572 + _e2867));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u] = bitcast<u32>(((_e2570 * _e2571) * _e2870));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2767] = bitcast<u32>((_e2867 + ((_e2571 * _e2571) * _e2870)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2773] = bitcast<u32>(-(_e2571));
                                                    }
                                                    let _e2888 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u];
                                                    let _e2889 = bitcast<f32>(_e2888);
                                                    let _e2892 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2767];
                                                    let _e2893 = bitcast<f32>(_e2892);
                                                    let _e2896 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2773];
                                                    let _e2897 = bitcast<f32>(_e2896);
                                                    let _e2901 = (1f / length(vec3<f32>(_e2889, _e2893, _e2897)));
                                                    let _e2905 = (_e2550 - _e2552);
                                                    let _e2911 = (select(_e2905, -(_e2905), (_e2905 < 0f)) + 0.000001f);
                                                    let _e2914 = ((_e2550 + _e2552) + -0.000001f);
                                                    let _e2917 = clamp(_e2564, _e2911, select(_e2911, _e2914, (_e2914 > _e2911)));
                                                    let _e2930 = acos(clamp(((((_e2550 * _e2550) + (_e2917 * _e2917)) - (_e2552 * _e2552)) / ((_e2550 * 2f) * _e2917)), -1f, 1f));
                                                    let _e2931 = sin(_e2930);
                                                    let _e2932 = cos(_e2930);
                                                    let _e2939 = (((_e2889 * _e2901) * _e2931) + (_e2570 * _e2932));
                                                    let _e2940 = (((_e2893 * _e2901) * _e2931) + (_e2571 * _e2932));
                                                    let _e2941 = (((_e2897 * _e2901) * _e2931) + (_e2572 * _e2932));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[0u] = bitcast<u32>(_e2939);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[(0u + 1u)] = bitcast<u32>(_e2940);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[(0u + 2u)] = bitcast<u32>(_e2941);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[0u] = bitcast<u32>(((_e2570 * _e2917) - (_e2550 * _e2939)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[(0u + 1u)] = bitcast<u32>(((_e2571 * _e2917) - (_e2550 * _e2940)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[(0u + 2u)] = bitcast<u32>(((_e2572 * _e2917) - (_e2550 * _e2941)));
                                                    let _e2979 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[0u];
                                                    let _e2980 = bitcast<f32>(_e2979);
                                                    let _e2985 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[(0u + 1u)];
                                                    let _e2986 = bitcast<f32>(_e2985);
                                                    let _e2991 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[(0u + 2u)];
                                                    let _e2992 = bitcast<f32>(_e2991);
                                                    let _e2994 = length(vec3<f32>(_e2980, _e2986, _e2992));
                                                    if (_e2994 > 0f) {
                                                        if !((abs(_e2994) <= 3.4028235e38f)) {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u] = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)] = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)] = 0u;
                                                        } else {
                                                            let _e3013 = (1f / _e2994);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u] = bitcast<u32>((_e2980 * _e3013));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)] = bitcast<u32>((_e2986 * _e3013));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)] = bitcast<u32>((_e2992 * _e3013));
                                                        }
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u] = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)] = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)] = 0u;
                                                    }
                                                    let _e3043 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u];
                                                    let _e3051 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)];
                                                    let _e3061 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)];
                                                    if select(false, (bitcast<f32>(_e3061) == 0f), select(false, (bitcast<f32>(_e3051) == 0f), (bitcast<f32>(_e3043) == 0f))) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 0u;
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[0u] = bitcast<u32>(_e2759);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[(0u + 1u)] = bitcast<u32>(_e2760);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[(0u + 2u)] = bitcast<u32>(_e2761);
                                                        let _e3084 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[0u];
                                                        let _e3085 = bitcast<f32>(_e3084);
                                                        let _e3090 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[(0u + 1u)];
                                                        let _e3091 = bitcast<f32>(_e3090);
                                                        let _e3096 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[(0u + 2u)];
                                                        let _e3097 = bitcast<f32>(_e3096);
                                                        let _e3100 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[0u];
                                                        let _e3101 = bitcast<f32>(_e3100);
                                                        let _e3106 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[(0u + 1u)];
                                                        let _e3107 = bitcast<f32>(_e3106);
                                                        let _e3112 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[(0u + 2u)];
                                                        let _e3113 = bitcast<f32>(_e3112);
                                                        let _e3116 = dot(vec3<f32>(_e3085, _e3091, _e3097), vec3<f32>(_e3101, _e3107, _e3113));
                                                        if (_e3116 > 0.99999976f) {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        } else {
                                                            if (_e3116 < -0.99999976f) {
                                                                let _e3151 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e3097) & 2147483648u)));
                                                                let _e3154 = (-1f / (_e3097 + _e3151));
                                                                let _e3162 = sin(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e3162 * -(_e3091));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e3151 + ((_e3091 * _e3091) * _e3154)) * _e3162);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e3085 * _e3091) * _e3154) * _e3162);
                                                            } else {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e3116 + 1f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3085, _e3091, _e3097), vec3<f32>(_e3101, _e3107, _e3113)).z;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3085, _e3091, _e3097), vec3<f32>(_e3101, _e3107, _e3113)).y;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3085, _e3091, _e3097), vec3<f32>(_e3101, _e3107, _e3113)).x;
                                                            }
                                                        }
                                                        let _e3177 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3179 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3181 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3183 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_133_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3193 = (1f / sqrt(((_e3177 * _e3177) + ((_e3179 * _e3179) + ((_e3181 * _e3181) + (_e3183 * _e3183))))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[0u] = bitcast<u32>((_e3183 * _e3193));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 1u)] = bitcast<u32>((_e3181 * _e3193));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 2u)] = bitcast<u32>((_e3179 * _e3193));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 3u)] = bitcast<u32>((_e3177 * _e3193));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[0u] = bitcast<u32>(_e2802);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[(0u + 1u)] = bitcast<u32>(_e2803);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[(0u + 2u)] = bitcast<u32>(_e2804);
                                                        let _e3233 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 3u)];
                                                        let _e3234 = bitcast<f32>(_e3233);
                                                        let _e3237 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[0u];
                                                        let _e3238 = bitcast<f32>(_e3237);
                                                        let _e3243 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 1u)];
                                                        let _e3244 = bitcast<f32>(_e3243);
                                                        let _e3249 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 2u)];
                                                        let _e3250 = bitcast<f32>(_e3249);
                                                        let _e3255 = ((_e3234 * _e3234) - dot(vec3<f32>(_e3238, _e3244, _e3250), vec3<f32>(_e3238, _e3244, _e3250)));
                                                        let _e3258 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[0u];
                                                        let _e3259 = bitcast<f32>(_e3258);
                                                        let _e3264 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[(0u + 1u)];
                                                        let _e3265 = bitcast<f32>(_e3264);
                                                        let _e3270 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[(0u + 2u)];
                                                        let _e3271 = bitcast<f32>(_e3270);
                                                        let _e3279 = (dot(vec3<f32>(_e3259, _e3265, _e3271), vec3<f32>(_e3238, _e3244, _e3250)) * 2f);
                                                        let _e3299 = (_e3234 * 2f);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[0u] = bitcast<u32>(((_e3299 * cross(vec3<f32>(_e3238, _e3244, _e3250), vec3<f32>(_e3259, _e3265, _e3271)).x) + ((_e3255 * _e3259) + (_e3238 * _e3279))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[(0u + 1u)] = bitcast<u32>((((_e3255 * _e3265) + (_e3244 * _e3279)) + (_e3299 * cross(vec3<f32>(_e3238, _e3244, _e3250), vec3<f32>(_e3259, _e3265, _e3271)).y)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[(0u + 2u)] = bitcast<u32>((((_e3255 * _e3271) + (_e3250 * _e3279)) + (_e3299 * cross(vec3<f32>(_e3238, _e3244, _e3250), vec3<f32>(_e3259, _e3265, _e3271)).z)));
                                                        let _e3321 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[0u];
                                                        let _e3322 = bitcast<f32>(_e3321);
                                                        let _e3327 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[(0u + 1u)];
                                                        let _e3328 = bitcast<f32>(_e3327);
                                                        let _e3333 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[(0u + 2u)];
                                                        let _e3334 = bitcast<f32>(_e3333);
                                                        let _e3337 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u];
                                                        let _e3338 = bitcast<f32>(_e3337);
                                                        let _e3343 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)];
                                                        let _e3344 = bitcast<f32>(_e3343);
                                                        let _e3349 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)];
                                                        let _e3350 = bitcast<f32>(_e3349);
                                                        let _e3353 = dot(vec3<f32>(_e3322, _e3328, _e3334), vec3<f32>(_e3338, _e3344, _e3350));
                                                        if (_e3353 > 0.99999976f) {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        } else {
                                                            if (_e3353 < -0.99999976f) {
                                                                let _e3388 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e3334) & 2147483648u)));
                                                                let _e3391 = (-1f / (_e3334 + _e3388));
                                                                let _e3399 = sin(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e3399 * -(_e3328));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e3388 + ((_e3328 * _e3328) * _e3391)) * _e3399);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e3322 * _e3328) * _e3391) * _e3399);
                                                            } else {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e3353 + 1f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3322, _e3328, _e3334), vec3<f32>(_e3338, _e3344, _e3350)).z;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3322, _e3328, _e3334), vec3<f32>(_e3338, _e3344, _e3350)).y;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3322, _e3328, _e3334), vec3<f32>(_e3338, _e3344, _e3350)).x;
                                                            }
                                                        }
                                                        let _e3414 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3416 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3418 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3420 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_237_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3430 = (1f / sqrt(((_e3414 * _e3414) + ((_e3416 * _e3416) + ((_e3418 * _e3418) + (_e3420 * _e3420))))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[0u] = bitcast<u32>((_e3420 * _e3430));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 1u)] = bitcast<u32>((_e3418 * _e3430));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 2u)] = bitcast<u32>((_e3416 * _e3430));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 3u)] = bitcast<u32>((_e3414 * _e3430));
                                                        let _e3457 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[0u];
                                                        storage_0_4_[(_e2186 + 8u)] = _e3457;
                                                        let _e3466 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 1u)];
                                                        storage_0_4_[(_e2186 + 9u)] = _e3466;
                                                        let _e3475 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 2u)];
                                                        storage_0_4_[(_e2186 + 10u)] = _e3475;
                                                        let _e3484 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 3u)];
                                                        storage_0_4_[(_e2186 + 11u)] = _e3484;
                                                        let _e3491 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[0u];
                                                        storage_0_4_[(_e2186 + 12u)] = _e3491;
                                                        let _e3500 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 1u)];
                                                        storage_0_4_[(_e2186 + 13u)] = _e3500;
                                                        let _e3509 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 2u)];
                                                        storage_0_4_[(_e2186 + 14u)] = _e3509;
                                                        let _e3518 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 3u)];
                                                        storage_0_4_[(_e2186 + 15u)] = _e3518;
                                                        let _e3526 = storage_0_2_[((_e2335 * 20u) + _e54)];
                                                        if (_e3526 < _e2335) {
                                                            let _e3530 = ((_e3526 * 36u) + _e59);
                                                            let _e3535 = storage_0_4_[(_e3530 + 16u)];
                                                            let _e3540 = storage_0_4_[(_e3530 + 17u)];
                                                            let _e3545 = storage_0_4_[(_e3530 + 18u)];
                                                            let _e3550 = storage_0_4_[(_e3530 + 19u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_4 = _e3550;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_5 = _e3545;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_6 = _e3540;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_7 = _e3535;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_4 = 1065353216u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_5 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_6 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_7 = 0u;
                                                        }
                                                        let _e3564 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_4;
                                                        let _e3566 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_5;
                                                        let _e3568 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_6;
                                                        let _e3570 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_7;
                                                        storage_0_4_[_e2186] = _e3570;
                                                        storage_0_4_[(_e2186 + 1u)] = _e3568;
                                                        storage_0_4_[(_e2186 + 2u)] = _e3566;
                                                        storage_0_4_[(_e2186 + 3u)] = _e3564;
                                                        let _e3592 = storage_0_2_[((_e2340 * 20u) + _e54)];
                                                        if (_e3592 < _e2340) {
                                                            let _e3596 = ((_e3592 * 36u) + _e59);
                                                            let _e3601 = storage_0_4_[(_e3596 + 16u)];
                                                            let _e3606 = storage_0_4_[(_e3596 + 17u)];
                                                            let _e3611 = storage_0_4_[(_e3596 + 18u)];
                                                            let _e3616 = storage_0_4_[(_e3596 + 19u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_ = _e3616;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_1 = _e3611;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_2 = _e3606;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_3 = _e3601;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_ = 1065353216u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_1 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_2 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_3 = 0u;
                                                        }
                                                        let _e3630 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_;
                                                        let _e3632 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_1;
                                                        let _e3634 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_2;
                                                        let _e3636 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_3;
                                                        storage_0_4_[(_e2186 + 4u)] = _e3636;
                                                        storage_0_4_[(_e2186 + 5u)] = _e3634;
                                                        storage_0_4_[(_e2186 + 6u)] = _e3632;
                                                        storage_0_4_[(_e2186 + 7u)] = _e3630;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                    }
                                                    let _e3654 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e3654;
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
                    let _e3661 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_ret[0u] = _e3661;
                    let _e3666 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_ret[0u];
                    if (_e3666 == 0u) {
                    } else {
                        let _e3671 = storage_0_4_[_e2186];
                        let _e3672 = bitcast<f32>(_e3671);
                        let _e3675 = storage_0_4_[(_e2186 + 1u)];
                        let _e3676 = bitcast<f32>(_e3675);
                        let _e3679 = storage_0_4_[(_e2186 + 2u)];
                        let _e3680 = bitcast<f32>(_e3679);
                        let _e3683 = storage_0_4_[(_e2186 + 3u)];
                        let _e3684 = bitcast<f32>(_e3683);
                        let _e3687 = storage_0_4_[_e2202];
                        let _e3688 = bitcast<f32>(_e3687);
                        let _e3691 = storage_0_4_[_e2204];
                        let _e3692 = bitcast<f32>(_e3691);
                        let _e3695 = storage_0_4_[_e2206];
                        let _e3696 = bitcast<f32>(_e3695);
                        let _e3699 = storage_0_4_[_e2208];
                        let _e3700 = bitcast<f32>(_e3699);
                        let _e3703 = storage_0_4_[(_e2186 + 4u)];
                        let _e3704 = bitcast<f32>(_e3703);
                        let _e3707 = storage_0_4_[(_e2186 + 5u)];
                        let _e3708 = bitcast<f32>(_e3707);
                        let _e3711 = storage_0_4_[(_e2186 + 6u)];
                        let _e3712 = bitcast<f32>(_e3711);
                        let _e3715 = storage_0_4_[(_e2186 + 7u)];
                        let _e3716 = bitcast<f32>(_e3715);
                        let _e3723 = (((_e3692 * _e3712) + ((_e3700 * _e3704) + (_e3688 * _e3716))) - (_e3696 * _e3708));
                        let _e3730 = ((_e3696 * _e3704) + (((_e3700 * _e3708) - (_e3688 * _e3712)) + (_e3692 * _e3716)));
                        let _e3737 = ((_e3696 * _e3716) + (((_e3688 * _e3708) + (_e3700 * _e3712)) - (_e3692 * _e3704)));
                        let _e3744 = ((((_e3700 * _e3716) - (_e3688 * _e3704)) - (_e3692 * _e3708)) - (_e3696 * _e3712));
                        let _e3747 = storage_0_4_[_e2202];
                        let _e3748 = bitcast<f32>(_e3747);
                        let _e3751 = storage_0_4_[_e2204];
                        let _e3752 = bitcast<f32>(_e3751);
                        let _e3755 = storage_0_4_[_e2206];
                        let _e3756 = bitcast<f32>(_e3755);
                        let _e3759 = storage_0_4_[_e2208];
                        let _e3760 = bitcast<f32>(_e3759);
                        let _e3763 = storage_0_4_[(_e2186 + 12u)];
                        let _e3764 = bitcast<f32>(_e3763);
                        let _e3767 = storage_0_4_[(_e2186 + 13u)];
                        let _e3768 = bitcast<f32>(_e3767);
                        let _e3771 = storage_0_4_[(_e2186 + 14u)];
                        let _e3772 = bitcast<f32>(_e3771);
                        let _e3775 = storage_0_4_[(_e2186 + 15u)];
                        let _e3776 = bitcast<f32>(_e3775);
                        let _e3779 = ((_e2275 * 36u) + _e59);
                        let _e3781 = (_e3779 + 4u);
                        let _e3784 = storage_0_4_[_e3781];
                        let _e3785 = bitcast<f32>(_e3784);
                        let _e3787 = (_e3779 + 5u);
                        let _e3790 = storage_0_4_[_e3787];
                        let _e3791 = bitcast<f32>(_e3790);
                        let _e3793 = (_e3779 + 6u);
                        let _e3796 = storage_0_4_[_e3793];
                        let _e3797 = bitcast<f32>(_e3796);
                        let _e3799 = (_e3779 + 7u);
                        let _e3802 = storage_0_4_[_e3799];
                        let _e3803 = bitcast<f32>(_e3802);
                        root_local[0u] = _e3784;
                        root_local[(0u + 1u)] = _e3790;
                        root_local[(0u + 2u)] = _e3796;
                        root_local[(0u + 3u)] = _e3802;
                        let _e3814 = ((_e2280 * 36u) + _e59);
                        let _e3816 = (_e3814 + 4u);
                        let _e3819 = storage_0_4_[_e3816];
                        let _e3820 = bitcast<f32>(_e3819);
                        let _e3822 = (_e3814 + 5u);
                        let _e3825 = storage_0_4_[_e3822];
                        let _e3826 = bitcast<f32>(_e3825);
                        let _e3828 = (_e3814 + 6u);
                        let _e3831 = storage_0_4_[_e3828];
                        let _e3832 = bitcast<f32>(_e3831);
                        let _e3834 = (_e3814 + 7u);
                        let _e3837 = storage_0_4_[_e3834];
                        let _e3838 = bitcast<f32>(_e3837);
                        mid_local[0u] = _e3819;
                        mid_local[(0u + 1u)] = _e3825;
                        mid_local[(0u + 2u)] = _e3831;
                        mid_local[(0u + 3u)] = _e3837;
                        let _e3853 = ((((_e3672 * _e3672) + (_e3676 * _e3676)) + (_e3680 * _e3680)) + (_e3684 * _e3684));
                        let _e3855 = (-(_e3672) / _e3853);
                        let _e3857 = (-(_e3676) / _e3853);
                        let _e3859 = (-(_e3680) / _e3853);
                        let _e3860 = (_e3684 / _e3853);
                        let _e3867 = (((_e3857 * _e3756) + ((_e3860 * _e3748) + (_e3855 * _e3760))) - (_e3859 * _e3752));
                        let _e3874 = ((_e3859 * _e3748) + (((_e3860 * _e3752) - (_e3855 * _e3756)) + (_e3857 * _e3760)));
                        let _e3881 = ((_e3859 * _e3760) + (((_e3855 * _e3752) + (_e3860 * _e3756)) - (_e3857 * _e3748)));
                        let _e3888 = ((((_e3860 * _e3760) - (_e3855 * _e3748)) - (_e3857 * _e3752)) - (_e3859 * _e3756));
                        let _e3895 = (((_e3874 * _e3680) + ((_e3888 * _e3672) + (_e3867 * _e3684))) - (_e3881 * _e3676));
                        let _e3902 = ((_e3881 * _e3672) + ((_e3874 * _e3684) + ((_e3888 * _e3676) - (_e3867 * _e3680))));
                        let _e3909 = ((_e3881 * _e3684) + (((_e3867 * _e3676) + (_e3888 * _e3680)) - (_e3874 * _e3672)));
                        let _e3916 = ((((_e3888 * _e3684) - (_e3867 * _e3672)) - (_e3874 * _e3676)) - (_e3881 * _e3680));
                        solved_root[0u] = bitcast<u32>((((_e3902 * _e3797) + ((_e3916 * _e3785) + (_e3895 * _e3803))) - (_e3909 * _e3791)));
                        solved_root[(0u + 1u)] = bitcast<u32>(((_e3909 * _e3785) + (((_e3916 * _e3791) - (_e3895 * _e3797)) + (_e3902 * _e3803))));
                        solved_root[(0u + 2u)] = bitcast<u32>(((_e3909 * _e3803) + (((_e3895 * _e3791) + (_e3916 * _e3797)) - (_e3902 * _e3785))));
                        solved_root[(0u + 3u)] = bitcast<u32>(((((_e3916 * _e3803) - (_e3895 * _e3785)) - (_e3902 * _e3791)) - (_e3909 * _e3797)));
                        let _e3963 = ((_e3744 * _e3744) + ((_e3737 * _e3737) + ((_e3730 * _e3730) + (_e3723 * _e3723))));
                        let _e3965 = (-(_e3723) / _e3963);
                        let _e3967 = (-(_e3730) / _e3963);
                        let _e3969 = (-(_e3737) / _e3963);
                        let _e3970 = (_e3744 / _e3963);
                        let _e3977 = (((_e3967 * _e3772) + ((_e3970 * _e3764) + (_e3965 * _e3776))) - (_e3969 * _e3768));
                        let _e3984 = ((_e3969 * _e3764) + ((_e3967 * _e3776) + ((_e3970 * _e3768) - (_e3965 * _e3772))));
                        let _e3991 = ((_e3969 * _e3776) + (((_e3965 * _e3768) + (_e3970 * _e3772)) - (_e3967 * _e3764)));
                        let _e3998 = ((((_e3970 * _e3776) - (_e3965 * _e3764)) - (_e3967 * _e3768)) - (_e3969 * _e3772));
                        let _e4005 = (((_e3737 * _e3984) + ((_e3723 * _e3998) + (_e3744 * _e3977))) - (_e3730 * _e3991));
                        let _e4012 = ((_e3723 * _e3991) + ((_e3744 * _e3984) + ((_e3730 * _e3998) - (_e3737 * _e3977))));
                        let _e4019 = ((_e3744 * _e3991) + (((_e3730 * _e3977) + (_e3737 * _e3998)) - (_e3723 * _e3984)));
                        let _e4026 = ((((_e3744 * _e3998) - (_e3723 * _e3977)) - (_e3730 * _e3984)) - (_e3737 * _e3991));
                        solved_mid[0u] = bitcast<u32>((((_e4012 * _e3832) + ((_e4026 * _e3820) + (_e4005 * _e3838))) - (_e4019 * _e3826)));
                        solved_mid[(0u + 1u)] = bitcast<u32>(((_e4019 * _e3820) + (((_e4026 * _e3826) - (_e4005 * _e3832)) + (_e4012 * _e3838))));
                        solved_mid[(0u + 2u)] = bitcast<u32>(((_e4019 * _e3838) + (((_e4005 * _e3826) + (_e4026 * _e3832)) - (_e4012 * _e3820))));
                        solved_mid[(0u + 3u)] = bitcast<u32>(((((_e4026 * _e3838) - (_e4005 * _e3820)) - (_e4012 * _e3826)) - (_e4019 * _e3832)));
                        if !((_e2291 >= 1f)) {
                            let _e4072 = root_local[0u];
                            let _e4073 = bitcast<f32>(_e4072);
                            let _e4076 = solved_root[0u];
                            let _e4077 = bitcast<f32>(_e4076);
                            let _e4083 = root_local[(0u + 1u)];
                            let _e4084 = bitcast<f32>(_e4083);
                            let _e4089 = solved_root[(0u + 1u)];
                            let _e4090 = bitcast<f32>(_e4089);
                            let _e4097 = root_local[(0u + 2u)];
                            let _e4098 = bitcast<f32>(_e4097);
                            let _e4103 = solved_root[(0u + 2u)];
                            let _e4104 = bitcast<f32>(_e4103);
                            let _e4111 = root_local[(0u + 3u)];
                            let _e4112 = bitcast<f32>(_e4111);
                            let _e4117 = solved_root[(0u + 3u)];
                            let _e4118 = bitcast<f32>(_e4117);
                            let _e4120 = ((((_e4073 * _e4077) + (_e4084 * _e4090)) + (_e4098 * _e4104)) + (_e4112 * _e4118));
                            if (_e4120 < 0f) {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e4118);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e4104);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e4090);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e4077);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e4120);
                            } else {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e4118;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e4104;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e4090;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e4077;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e4120;
                            }
                            let _e4139 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                            let _e4141 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                            let _e4143 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                            let _e4145 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                            let _e4147 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                            if (_e4147 > 0.9999999f) {
                                let _e4151 = (1f - _e2291);
                                let _e4154 = ((_e4151 * _e4073) + (_e2291 * _e4145));
                                let _e4157 = ((_e4151 * _e4084) + (_e2291 * _e4143));
                                let _e4160 = ((_e4151 * _e4098) + (_e2291 * _e4141));
                                let _e4163 = ((_e4151 * _e4112) + (_e2291 * _e4139));
                                let _e4173 = (1f / sqrt(((_e4163 * _e4163) + ((_e4160 * _e4160) + ((_e4157 * _e4157) + (_e4154 * _e4154))))));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4163 * _e4173);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e4160 * _e4173);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e4157 * _e4173);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e4154 * _e4173);
                            } else {
                                let _e4188 = select(_e4147, -(_e4147), (_e4147 < 0f));
                                let _e4190 = (1f - _e4188);
                                let _e4218 = (((_e4188 * ((_e4188 * ((_e4188 * ((_e4188 * ((_e4188 * ((_e4188 * (0.00667009f - (_e4188 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e4190, 0f, (_e4190 < 0f))));
                                let _e4221 = select(_e4218, (3.1415927f - _e4218), !((_e4147 >= 0f)));
                                let _e4225 = sin(((1f - _e2291) * _e4221));
                                let _e4227 = sin((_e2291 * _e4221));
                                let _e4230 = (1f / sin(_e4221));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e4112 * _e4225) + (_e4139 * _e4227)) * _e4230);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e4098 * _e4225) + (_e4141 * _e4227)) * _e4230);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e4084 * _e4225) + (_e4143 * _e4227)) * _e4230);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4073 * _e4225) + (_e4145 * _e4227)) * _e4230);
                            }
                            let _e4252 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                            let _e4254 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                            let _e4256 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                            let _e4258 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                            root_value[0u] = bitcast<u32>(_e4258);
                            root_value[(0u + 1u)] = bitcast<u32>(_e4256);
                            root_value[(0u + 2u)] = bitcast<u32>(_e4254);
                            root_value[(0u + 3u)] = bitcast<u32>(_e4252);
                            let _e4279 = mid_local[0u];
                            let _e4280 = bitcast<f32>(_e4279);
                            let _e4283 = solved_mid[0u];
                            let _e4284 = bitcast<f32>(_e4283);
                            let _e4290 = mid_local[(0u + 1u)];
                            let _e4291 = bitcast<f32>(_e4290);
                            let _e4296 = solved_mid[(0u + 1u)];
                            let _e4297 = bitcast<f32>(_e4296);
                            let _e4304 = mid_local[(0u + 2u)];
                            let _e4305 = bitcast<f32>(_e4304);
                            let _e4310 = solved_mid[(0u + 2u)];
                            let _e4311 = bitcast<f32>(_e4310);
                            let _e4318 = mid_local[(0u + 3u)];
                            let _e4319 = bitcast<f32>(_e4318);
                            let _e4324 = solved_mid[(0u + 3u)];
                            let _e4325 = bitcast<f32>(_e4324);
                            let _e4327 = ((((_e4280 * _e4284) + (_e4291 * _e4297)) + (_e4305 * _e4311)) + (_e4319 * _e4325));
                            if (_e4327 < 0f) {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e4325);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e4311);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e4297);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e4284);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e4327);
                            } else {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e4325;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e4311;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e4297;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e4284;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e4327;
                            }
                            let _e4346 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                            let _e4348 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                            let _e4350 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                            let _e4352 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                            let _e4354 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                            if (_e4354 > 0.9999999f) {
                                let _e4358 = (1f - _e2291);
                                let _e4361 = ((_e4358 * _e4280) + (_e2291 * _e4352));
                                let _e4364 = ((_e4358 * _e4291) + (_e2291 * _e4350));
                                let _e4367 = ((_e4358 * _e4305) + (_e2291 * _e4348));
                                let _e4370 = ((_e4358 * _e4319) + (_e2291 * _e4346));
                                let _e4380 = (1f / sqrt(((_e4370 * _e4370) + ((_e4367 * _e4367) + ((_e4364 * _e4364) + (_e4361 * _e4361))))));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4370 * _e4380);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e4367 * _e4380);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e4364 * _e4380);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e4361 * _e4380);
                            } else {
                                let _e4395 = select(_e4354, -(_e4354), (_e4354 < 0f));
                                let _e4397 = (1f - _e4395);
                                let _e4425 = (((_e4395 * ((_e4395 * ((_e4395 * ((_e4395 * ((_e4395 * ((_e4395 * (0.00667009f - (_e4395 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e4397, 0f, (_e4397 < 0f))));
                                let _e4428 = select(_e4425, (3.1415927f - _e4425), !((_e4354 >= 0f)));
                                let _e4432 = sin(((1f - _e2291) * _e4428));
                                let _e4434 = sin((_e2291 * _e4428));
                                let _e4437 = (1f / sin(_e4428));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e4319 * _e4432) + (_e4346 * _e4434)) * _e4437);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e4305 * _e4432) + (_e4348 * _e4434)) * _e4437);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e4291 * _e4432) + (_e4350 * _e4434)) * _e4437);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4280 * _e4432) + (_e4352 * _e4434)) * _e4437);
                            }
                            let _e4459 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                            let _e4461 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                            let _e4463 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                            let _e4465 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_152_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                            mid_value[0u] = bitcast<u32>(_e4465);
                            mid_value[(0u + 1u)] = bitcast<u32>(_e4463);
                            mid_value[(0u + 2u)] = bitcast<u32>(_e4461);
                            mid_value[(0u + 3u)] = bitcast<u32>(_e4459);
                        } else {
                            let _e4486 = solved_root[0u];
                            root_value[0u] = _e4486;
                            let _e4493 = solved_root[(0u + 1u)];
                            root_value[(0u + 1u)] = _e4493;
                            let _e4502 = solved_root[(0u + 2u)];
                            root_value[(0u + 2u)] = _e4502;
                            let _e4511 = solved_root[(0u + 3u)];
                            root_value[(0u + 3u)] = _e4511;
                            let _e4518 = solved_mid[0u];
                            mid_value[0u] = _e4518;
                            let _e4525 = solved_mid[(0u + 1u)];
                            mid_value[(0u + 1u)] = _e4525;
                            let _e4534 = solved_mid[(0u + 2u)];
                            mid_value[(0u + 2u)] = _e4534;
                            let _e4543 = solved_mid[(0u + 3u)];
                            mid_value[(0u + 3u)] = _e4543;
                        }
                        let _e4550 = root_value[0u];
                        storage_0_4_[_e3781] = _e4550;
                        let _e4555 = root_value[(0u + 1u)];
                        storage_0_4_[_e3787] = _e4555;
                        let _e4560 = root_value[(0u + 2u)];
                        storage_0_4_[_e3793] = _e4560;
                        let _e4565 = root_value[(0u + 3u)];
                        storage_0_4_[_e3799] = _e4565;
                        let _e4570 = mid_value[0u];
                        storage_0_4_[_e3816] = _e4570;
                        let _e4575 = mid_value[(0u + 1u)];
                        storage_0_4_[_e3822] = _e4575;
                        let _e4580 = mid_value[(0u + 2u)];
                        storage_0_4_[_e3828] = _e4580;
                        let _e4585 = mid_value[(0u + 3u)];
                        storage_0_4_[_e3834] = _e4585;
                    }
                }
                case 1u: {
                    let _e4592 = storage_0_3_[(_e2267 + 1u)];
                    let _e4597 = storage_0_3_[(_e2267 + 12u)];
                    let _e4598 = bitcast<f32>(_e4597);
                    let _e4603 = storage_0_3_[(_e2267 + 4u)];
                    let _e4604 = bitcast<f32>(_e4603);
                    let _e4609 = storage_0_3_[(_e2267 + 5u)];
                    let _e4610 = bitcast<f32>(_e4609);
                    let _e4615 = storage_0_3_[(_e2267 + 6u)];
                    let _e4616 = bitcast<f32>(_e4615);
                    let _e4621 = storage_0_3_[(_e2267 + 8u)];
                    let _e4622 = bitcast<f32>(_e4621);
                    let _e4627 = storage_0_3_[(_e2267 + 9u)];
                    let _e4628 = bitcast<f32>(_e4627);
                    let _e4633 = storage_0_3_[(_e2267 + 10u)];
                    let _e4634 = bitcast<f32>(_e4633);
                    aim[0u] = _e4621;
                    aim[(0u + 1u)] = _e4627;
                    aim[(0u + 2u)] = _e4633;
                    if ((_e4592 >= _e74) | (_e4598 <= 0f)) {
                    } else {
                        if !((abs(_e4604) <= 3.4028235e38f)) {
                        } else {
                            if !((abs(_e4610) <= 3.4028235e38f)) {
                            } else {
                                if !((abs(_e4616) <= 3.4028235e38f)) {
                                } else {
                                    if ((!((abs(_e4622) <= 3.4028235e38f)) | !((abs(_e4628) <= 3.4028235e38f))) | !((abs(_e4634) <= 3.4028235e38f))) {
                                    } else {
                                        if (dot(vec3<f32>(_e4622, _e4628, _e4634), vec3<f32>(_e4622, _e4628, _e4634)) > 0.000000000001f) {
                                            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                            let _e4678 = ((_e4592 * 36u) + _e59);
                                            let _e4683 = storage_0_4_[(_e4678 + 12u)];
                                            let _e4689 = storage_0_4_[(_e4678 + 13u)];
                                            let _e4695 = storage_0_4_[(_e4678 + 14u)];
                                            let _e4697 = (_e4604 - bitcast<f32>(_e4683));
                                            let _e4698 = (_e4610 - bitcast<f32>(_e4689));
                                            let _e4699 = (_e4616 - bitcast<f32>(_e4695));
                                            offset[0u] = bitcast<u32>(_e4697);
                                            offset[(0u + 1u)] = bitcast<u32>(_e4698);
                                            offset[(0u + 2u)] = bitcast<u32>(_e4699);
                                            let _e4713 = storage_0_4_[(_e4678 + 16u)];
                                            let _e4718 = storage_0_4_[(_e4678 + 17u)];
                                            let _e4723 = storage_0_4_[(_e4678 + 18u)];
                                            let _e4728 = storage_0_4_[(_e4678 + 19u)];
                                            _29_[0u] = _e4713;
                                            _29_[(0u + 1u)] = _e4718;
                                            _29_[(0u + 2u)] = _e4723;
                                            _29_[(0u + 3u)] = _e4728;
                                            let _e4741 = _29_[(0u + 3u)];
                                            let _e4742 = bitcast<f32>(_e4741);
                                            let _e4745 = _29_[0u];
                                            let _e4746 = bitcast<f32>(_e4745);
                                            let _e4751 = _29_[(0u + 1u)];
                                            let _e4752 = bitcast<f32>(_e4751);
                                            let _e4757 = _29_[(0u + 2u)];
                                            let _e4758 = bitcast<f32>(_e4757);
                                            let _e4763 = ((_e4742 * _e4742) - dot(vec3<f32>(_e4746, _e4752, _e4758), vec3<f32>(_e4746, _e4752, _e4758)));
                                            let _e4766 = aim[0u];
                                            let _e4767 = bitcast<f32>(_e4766);
                                            let _e4772 = aim[(0u + 1u)];
                                            let _e4773 = bitcast<f32>(_e4772);
                                            let _e4778 = aim[(0u + 2u)];
                                            let _e4779 = bitcast<f32>(_e4778);
                                            let _e4787 = (dot(vec3<f32>(_e4767, _e4773, _e4779), vec3<f32>(_e4746, _e4752, _e4758)) * 2f);
                                            let _e4807 = (_e4742 * 2f);
                                            current_1[0u] = bitcast<u32>(((_e4807 * cross(vec3<f32>(_e4746, _e4752, _e4758), vec3<f32>(_e4767, _e4773, _e4779)).x) + ((_e4763 * _e4767) + (_e4746 * _e4787))));
                                            current_1[(0u + 1u)] = bitcast<u32>((((_e4763 * _e4773) + (_e4752 * _e4787)) + (_e4807 * cross(vec3<f32>(_e4746, _e4752, _e4758), vec3<f32>(_e4767, _e4773, _e4779)).y)));
                                            current_1[(0u + 2u)] = bitcast<u32>((((_e4763 * _e4779) + (_e4758 * _e4787)) + (_e4807 * cross(vec3<f32>(_e4746, _e4752, _e4758), vec3<f32>(_e4767, _e4773, _e4779)).z)));
                                            if ((!((abs(_e4697) <= 3.4028235e38f)) | !((abs(_e4698) <= 3.4028235e38f))) | !((abs(_e4699) <= 3.4028235e38f))) {
                                            } else {
                                                if (dot(vec3<f32>(_e4697, _e4698, _e4699), vec3<f32>(_e4697, _e4698, _e4699)) > 0.000000000001f) {
                                                    let _e4848 = current_1[0u];
                                                    let _e4849 = bitcast<f32>(_e4848);
                                                    let _e4852 = current_1[(0u + 1u)];
                                                    let _e4853 = bitcast<f32>(_e4852);
                                                    let _e4856 = current_1[(0u + 2u)];
                                                    let _e4857 = bitcast<f32>(_e4856);
                                                    if ((!((abs(_e4849) <= 3.4028235e38f)) | !((abs(_e4853) <= 3.4028235e38f))) | !((abs(_e4857) <= 3.4028235e38f))) {
                                                    } else {
                                                        if (dot(vec3<f32>(_e4849, _e4853, _e4857), vec3<f32>(_e4849, _e4853, _e4857)) > 0.000000000001f) {
                                                            let _e4882 = current_1[0u];
                                                            let _e4883 = bitcast<f32>(_e4882);
                                                            let _e4888 = current_1[(0u + 1u)];
                                                            let _e4889 = bitcast<f32>(_e4888);
                                                            let _e4894 = current_1[(0u + 2u)];
                                                            let _e4895 = bitcast<f32>(_e4894);
                                                            let _e4899 = (1f / length(vec3<f32>(_e4883, _e4889, _e4895)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[0u] = bitcast<u32>((_e4883 * _e4899));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 1u)] = bitcast<u32>((_e4889 * _e4899));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 2u)] = bitcast<u32>((_e4895 * _e4899));
                                                            let _e4918 = offset[0u];
                                                            let _e4919 = bitcast<f32>(_e4918);
                                                            let _e4924 = offset[(0u + 1u)];
                                                            let _e4925 = bitcast<f32>(_e4924);
                                                            let _e4930 = offset[(0u + 2u)];
                                                            let _e4931 = bitcast<f32>(_e4930);
                                                            let _e4935 = (1f / length(vec3<f32>(_e4919, _e4925, _e4931)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[0u] = bitcast<u32>((_e4919 * _e4935));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 1u)] = bitcast<u32>((_e4925 * _e4935));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 2u)] = bitcast<u32>((_e4931 * _e4935));
                                                            let _e4954 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[0u];
                                                            let _e4955 = bitcast<f32>(_e4954);
                                                            let _e4960 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 1u)];
                                                            let _e4961 = bitcast<f32>(_e4960);
                                                            let _e4966 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_9_[(0u + 2u)];
                                                            let _e4967 = bitcast<f32>(_e4966);
                                                            let _e4970 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[0u];
                                                            let _e4971 = bitcast<f32>(_e4970);
                                                            let _e4976 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 1u)];
                                                            let _e4977 = bitcast<f32>(_e4976);
                                                            let _e4982 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_10_[(0u + 2u)];
                                                            let _e4983 = bitcast<f32>(_e4982);
                                                            let _e4986 = dot(vec3<f32>(_e4955, _e4961, _e4967), vec3<f32>(_e4971, _e4977, _e4983));
                                                            if (_e4986 > 0.99999976f) {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            } else {
                                                                if (_e4986 < -0.99999976f) {
                                                                    let _e5021 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e4967) & 2147483648u)));
                                                                    let _e5024 = (-1f / (_e4967 + _e5021));
                                                                    let _e5032 = sin(1.5707964f);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e5032 * -(_e4961));
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e5021 + ((_e4961 * _e4961) * _e5024)) * _e5032);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4955 * _e4961) * _e5024) * _e5032);
                                                                } else {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4986 + 1f);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e4955, _e4961, _e4967), vec3<f32>(_e4971, _e4977, _e4983)).z;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e4955, _e4961, _e4967), vec3<f32>(_e4971, _e4977, _e4983)).y;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e4955, _e4961, _e4967), vec3<f32>(_e4971, _e4977, _e4983)).x;
                                                                }
                                                            }
                                                            let _e5047 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5049 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5051 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5053 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_40_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5063 = (1f / sqrt(((_e5047 * _e5047) + ((_e5049 * _e5049) + ((_e5051 * _e5051) + (_e5053 * _e5053))))));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[0u] = bitcast<u32>((_e5053 * _e5063));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 1u)] = bitcast<u32>((_e5051 * _e5063));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 2u)] = bitcast<u32>((_e5049 * _e5063));
                                                            _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 3u)] = bitcast<u32>((_e5047 * _e5063));
                                                            let _e5091 = storage_0_2_[((_e4592 * 20u) + _e54)];
                                                            if (_e5091 < _e4592) {
                                                                let _e5095 = ((_e5091 * 36u) + _e59);
                                                                let _e5100 = storage_0_4_[(_e5095 + 16u)];
                                                                let _e5106 = storage_0_4_[(_e5095 + 17u)];
                                                                let _e5112 = storage_0_4_[(_e5095 + 18u)];
                                                                let _e5118 = storage_0_4_[(_e5095 + 19u)];
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5118);
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5112);
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5106);
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5100);
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            }
                                                            let _e5133 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5135 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5137 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5139 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e5146 = ((_e5133 * _e5133) + ((_e5135 * _e5135) + ((_e5137 * _e5137) + (_e5139 * _e5139))));
                                                            let _e5148 = (-(_e5139) / _e5146);
                                                            let _e5150 = (-(_e5137) / _e5146);
                                                            let _e5152 = (-(_e5135) / _e5146);
                                                            let _e5153 = (_e5133 / _e5146);
                                                            let _e5156 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[0u];
                                                            let _e5157 = bitcast<f32>(_e5156);
                                                            let _e5162 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 1u)];
                                                            let _e5163 = bitcast<f32>(_e5162);
                                                            let _e5168 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 2u)];
                                                            let _e5169 = bitcast<f32>(_e5168);
                                                            let _e5174 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_1_u002e_delta[(0u + 3u)];
                                                            let _e5175 = bitcast<f32>(_e5174);
                                                            let _e5182 = (((_e5169 * _e5150) + ((_e5157 * _e5153) + (_e5175 * _e5148))) - (_e5163 * _e5152));
                                                            let _e5189 = ((_e5157 * _e5152) + ((_e5175 * _e5150) + ((_e5163 * _e5153) - (_e5169 * _e5148))));
                                                            let _e5196 = ((_e5175 * _e5152) + (((_e5163 * _e5148) + (_e5169 * _e5153)) - (_e5157 * _e5150)));
                                                            let _e5203 = ((((_e5175 * _e5153) - (_e5157 * _e5148)) - (_e5163 * _e5150)) - (_e5169 * _e5152));
                                                            let _e5206 = ((_e4592 * 36u) + _e59);
                                                            let _e5211 = storage_0_4_[(_e5206 + 16u)];
                                                            let _e5212 = bitcast<f32>(_e5211);
                                                            let _e5217 = storage_0_4_[(_e5206 + 17u)];
                                                            let _e5218 = bitcast<f32>(_e5217);
                                                            let _e5223 = storage_0_4_[(_e5206 + 18u)];
                                                            let _e5224 = bitcast<f32>(_e5223);
                                                            let _e5229 = storage_0_4_[(_e5206 + 19u)];
                                                            let _e5230 = bitcast<f32>(_e5229);
                                                            solved_1[0u] = bitcast<u32>((((_e5189 * _e5224) + ((_e5203 * _e5212) + (_e5182 * _e5230))) - (_e5196 * _e5218)));
                                                            solved_1[(0u + 1u)] = bitcast<u32>(((_e5196 * _e5212) + ((_e5189 * _e5230) + ((_e5203 * _e5218) - (_e5182 * _e5224)))));
                                                            solved_1[(0u + 2u)] = bitcast<u32>(((_e5196 * _e5230) + (((_e5182 * _e5218) + (_e5203 * _e5224)) - (_e5189 * _e5212))));
                                                            solved_1[(0u + 3u)] = bitcast<u32>(((((_e5203 * _e5230) - (_e5182 * _e5212)) - (_e5189 * _e5218)) - (_e5196 * _e5224)));
                                                            let _e5278 = (_e4678 + 4u);
                                                            let _e5281 = storage_0_4_[_e5278];
                                                            let _e5283 = (_e4678 + 5u);
                                                            let _e5286 = storage_0_4_[_e5283];
                                                            let _e5288 = (_e4678 + 6u);
                                                            let _e5291 = storage_0_4_[_e5288];
                                                            let _e5293 = (_e4678 + 7u);
                                                            let _e5296 = storage_0_4_[_e5293];
                                                            local_1[0u] = _e5281;
                                                            local_1[(0u + 1u)] = _e5286;
                                                            local_1[(0u + 2u)] = _e5291;
                                                            local_1[(0u + 3u)] = _e5296;
                                                            if !((_e4598 >= 1f)) {
                                                                let _e5310 = local_1[0u];
                                                                let _e5311 = bitcast<f32>(_e5310);
                                                                let _e5314 = solved_1[0u];
                                                                let _e5315 = bitcast<f32>(_e5314);
                                                                let _e5321 = local_1[(0u + 1u)];
                                                                let _e5322 = bitcast<f32>(_e5321);
                                                                let _e5327 = solved_1[(0u + 1u)];
                                                                let _e5328 = bitcast<f32>(_e5327);
                                                                let _e5335 = local_1[(0u + 2u)];
                                                                let _e5336 = bitcast<f32>(_e5335);
                                                                let _e5341 = solved_1[(0u + 2u)];
                                                                let _e5342 = bitcast<f32>(_e5341);
                                                                let _e5349 = local_1[(0u + 3u)];
                                                                let _e5350 = bitcast<f32>(_e5349);
                                                                let _e5355 = solved_1[(0u + 3u)];
                                                                let _e5356 = bitcast<f32>(_e5355);
                                                                let _e5358 = ((((_e5311 * _e5315) + (_e5322 * _e5328)) + (_e5336 * _e5342)) + (_e5350 * _e5356));
                                                                if (_e5358 < 0f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e5356);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e5342);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e5328);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e5315);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e5358);
                                                                } else {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e5356;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e5342;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e5328;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e5315;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e5358;
                                                                }
                                                                let _e5377 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5379 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5381 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5383 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5385 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                                if (_e5385 > 0.9999999f) {
                                                                    let _e5389 = (1f - _e4598);
                                                                    let _e5392 = ((_e5389 * _e5311) + (_e4598 * _e5383));
                                                                    let _e5395 = ((_e5389 * _e5322) + (_e4598 * _e5381));
                                                                    let _e5398 = ((_e5389 * _e5336) + (_e4598 * _e5379));
                                                                    let _e5401 = ((_e5389 * _e5350) + (_e4598 * _e5377));
                                                                    let _e5411 = (1f / sqrt(((_e5401 * _e5401) + ((_e5398 * _e5398) + ((_e5395 * _e5395) + (_e5392 * _e5392))))));
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e5401 * _e5411);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e5398 * _e5411);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e5395 * _e5411);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e5392 * _e5411);
                                                                } else {
                                                                    let _e5426 = select(_e5385, -(_e5385), (_e5385 < 0f));
                                                                    let _e5428 = (1f - _e5426);
                                                                    let _e5456 = (((_e5426 * ((_e5426 * ((_e5426 * ((_e5426 * ((_e5426 * ((_e5426 * (0.00667009f - (_e5426 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e5428, 0f, (_e5428 < 0f))));
                                                                    let _e5459 = select(_e5456, (3.1415927f - _e5456), !((_e5385 >= 0f)));
                                                                    let _e5463 = sin(((1f - _e4598) * _e5459));
                                                                    let _e5465 = sin((_e4598 * _e5459));
                                                                    let _e5468 = (1f / sin(_e5459));
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e5350 * _e5463) + (_e5377 * _e5465)) * _e5468);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e5336 * _e5463) + (_e5379 * _e5465)) * _e5468);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e5322 * _e5463) + (_e5381 * _e5465)) * _e5468);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e5311 * _e5463) + (_e5383 * _e5465)) * _e5468);
                                                                }
                                                                let _e5490 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5492 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5494 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5496 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_40_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                value[0u] = bitcast<u32>(_e5496);
                                                                value[(0u + 1u)] = bitcast<u32>(_e5494);
                                                                value[(0u + 2u)] = bitcast<u32>(_e5492);
                                                                value[(0u + 3u)] = bitcast<u32>(_e5490);
                                                            } else {
                                                                let _e5517 = solved_1[0u];
                                                                value[0u] = _e5517;
                                                                let _e5524 = solved_1[(0u + 1u)];
                                                                value[(0u + 1u)] = _e5524;
                                                                let _e5533 = solved_1[(0u + 2u)];
                                                                value[(0u + 2u)] = _e5533;
                                                                let _e5542 = solved_1[(0u + 3u)];
                                                                value[(0u + 3u)] = _e5542;
                                                            }
                                                            let _e5549 = value[0u];
                                                            storage_0_4_[_e5278] = _e5549;
                                                            let _e5554 = value[(0u + 1u)];
                                                            storage_0_4_[_e5283] = _e5554;
                                                            let _e5559 = value[(0u + 2u)];
                                                            storage_0_4_[_e5288] = _e5559;
                                                            let _e5564 = value[(0u + 3u)];
                                                            storage_0_4_[_e5293] = _e5564;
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
                    let _e5568 = (_e2267 + 1u);
                    let _e5571 = storage_0_3_[_e5568];
                    let _e5573 = (_e2267 + 2u);
                    let _e5576 = storage_0_3_[_e5573];
                    let _e5581 = storage_0_3_[(_e2267 + 12u)];
                    let _e5582 = bitcast<f32>(_e5581);
                    let _e5584 = (_e2267 + 4u);
                    let _e5587 = storage_0_3_[_e5584];
                    let _e5588 = bitcast<f32>(_e5587);
                    let _e5590 = (_e2267 + 5u);
                    let _e5593 = storage_0_3_[_e5590];
                    let _e5594 = bitcast<f32>(_e5593);
                    let _e5596 = (_e2267 + 6u);
                    let _e5599 = storage_0_3_[_e5596];
                    let _e5600 = bitcast<f32>(_e5599);
                    if !((_e5582 <= 0f)) {
                        if ((_e5571 == _e5576) | ((_e5576 >= _e74) | ((_e5571 >= _e74) | ((!((abs(_e5588) <= 3.4028235e38f)) | !((abs(_e5594) <= 3.4028235e38f))) | !((abs(_e5600) <= 3.4028235e38f)))))) {
                        } else {
                            let _e5626 = ((_e5576 * 20u) + _e54);
                            let _e5629 = storage_0_2_[_e5626];
                            if (_e5629 < _e74) {
                                cursor_u002e_sroa_u002e_0_u002e_014_ = _e5629;
                                step_u002e_sroa_u002e_0_u002e_013_ = 0u;
                                loop {
                                    let _e5635 = cursor_u002e_sroa_u002e_0_u002e_014_;
                                    let _e5637 = step_u002e_sroa_u002e_0_u002e_013_;
                                    if (_e5635 == _e5571) {
                                        joint_u002e_sroa_u002e_0_ = 0u;
                                        exit_id = 2u;
                                        break;
                                    } else {
                                        let _e5644 = storage_0_2_[((_e5635 * 20u) + _e54)];
                                        let _e5646 = (_e5637 + 1u);
                                        if ((_e5646 < _e74) & (_e5644 < _e74)) {
                                            cursor_u002e_sroa_u002e_0_u002e_014_ = _e5644;
                                            step_u002e_sroa_u002e_0_u002e_013_ = _e5646;
                                            continue;
                                        } else {
                                            exit_id = 1u;
                                            break;
                                        }
                                    }
                                }
                                let _e5671 = exit_id;
                                if (_e5671 == 1u) {
                                }
                                let _e5675 = exit_id;
                                if (_e5675 == 2u) {
                                    loop {
                                        let _e5679 = joint_u002e_sroa_u002e_0_;
                                        let _e5682 = ((_e5679 * 36u) + _e59);
                                        let _e5687 = storage_0_4_[(_e5682 + 4u)];
                                        let _e5692 = storage_0_4_[(_e5682 + 5u)];
                                        let _e5697 = storage_0_4_[(_e5682 + 6u)];
                                        let _e5702 = storage_0_4_[(_e5682 + 7u)];
                                        storage_0_4_[(_e5682 + 20u)] = _e5687;
                                        storage_0_4_[(_e5682 + 21u)] = _e5692;
                                        storage_0_4_[(_e5682 + 22u)] = _e5697;
                                        storage_0_4_[(_e5682 + 23u)] = _e5702;
                                        let _e5720 = (_e5679 + 1u);
                                        if (_e5720 == _e74) {
                                            break;
                                        } else {
                                            joint_u002e_sroa_u002e_0_ = _e5720;
                                            continue;
                                        }
                                    }
                                    let _e5725 = ((_e5576 * 36u) + _e59);
                                    moved_u002e_sroa_u002e_0_ = 0u;
                                    iteration_u002e_sroa_u002e_0_ = 0u;
                                    loop {
                                        let _e5737 = moved_u002e_sroa_u002e_0_;
                                        let _e5739 = iteration_u002e_sroa_u002e_0_;
                                        _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                        let _e5742 = storage_0_4_[(_e5725 + 12u)];
                                        let _e5746 = storage_0_4_[(_e5725 + 13u)];
                                        let _e5750 = storage_0_4_[(_e5725 + 14u)];
                                        if !((length(vec3<f32>((bitcast<f32>(_e5742) - _e5588), (bitcast<f32>(_e5746) - _e5594), (bitcast<f32>(_e5750) - _e5600))) <= 0.0001f)) {
                                            let _e5762 = storage_0_3_[_e5568];
                                            let _e5765 = storage_0_3_[_e5573];
                                            let _e5771 = storage_0_2_[((_e5765 * 20u) + _e54)];
                                            if (_e5771 < _e74) {
                                                moved_u002e_sroa_u002e_0_u002e_026_ = 0u;
                                                cursor_u002e_sroa_u002e_0_u002e_024_ = _e5771;
                                                step_u002e_sroa_u002e_0_u002e_022_ = 0u;
                                                loop {
                                                    let _e5779 = moved_u002e_sroa_u002e_0_u002e_026_;
                                                    let _e5781 = cursor_u002e_sroa_u002e_0_u002e_024_;
                                                    let _e5783 = step_u002e_sroa_u002e_0_u002e_022_;
                                                    let _e5786 = storage_0_3_[_e5573];
                                                    let _e5789 = storage_0_3_[_e5584];
                                                    let _e5793 = storage_0_3_[_e5590];
                                                    let _e5797 = storage_0_3_[_e5596];
                                                    let _e5801 = ((_e5786 * 36u) + _e59);
                                                    let _e5806 = storage_0_4_[(_e5801 + 12u)];
                                                    let _e5812 = storage_0_4_[(_e5801 + 13u)];
                                                    let _e5818 = storage_0_4_[(_e5801 + 14u)];
                                                    let _e5822 = ((_e5781 * 36u) + _e59);
                                                    let _e5827 = storage_0_4_[(_e5822 + 12u)];
                                                    let _e5828 = bitcast<f32>(_e5827);
                                                    let _e5833 = storage_0_4_[(_e5822 + 13u)];
                                                    let _e5834 = bitcast<f32>(_e5833);
                                                    let _e5839 = storage_0_4_[(_e5822 + 14u)];
                                                    let _e5840 = bitcast<f32>(_e5839);
                                                    let _e5841 = (bitcast<f32>(_e5806) - _e5828);
                                                    let _e5842 = (bitcast<f32>(_e5812) - _e5834);
                                                    let _e5843 = (bitcast<f32>(_e5818) - _e5840);
                                                    to_tip[0u] = bitcast<u32>(_e5841);
                                                    to_tip[(0u + 1u)] = bitcast<u32>(_e5842);
                                                    to_tip[(0u + 2u)] = bitcast<u32>(_e5843);
                                                    let _e5853 = (bitcast<f32>(_e5789) - _e5828);
                                                    let _e5854 = (bitcast<f32>(_e5793) - _e5834);
                                                    let _e5855 = (bitcast<f32>(_e5797) - _e5840);
                                                    to_target[0u] = bitcast<u32>(_e5853);
                                                    to_target[(0u + 1u)] = bitcast<u32>(_e5854);
                                                    to_target[(0u + 2u)] = bitcast<u32>(_e5855);
                                                    if ((!((abs(_e5841) <= 3.4028235e38f)) | !((abs(_e5842) <= 3.4028235e38f))) | !((abs(_e5843) <= 3.4028235e38f))) {
                                                        _0_u002e_sroa_u002e_0_u002e_1_ = _e5779;
                                                    } else {
                                                        if (dot(vec3<f32>(_e5841, _e5842, _e5843), vec3<f32>(_e5841, _e5842, _e5843)) > 0.000000000001f) {
                                                            if ((!((abs(_e5853) <= 3.4028235e38f)) | !((abs(_e5854) <= 3.4028235e38f))) | !((abs(_e5855) <= 3.4028235e38f))) {
                                                                _0_u002e_sroa_u002e_0_u002e_1_ = _e5779;
                                                            } else {
                                                                if (dot(vec3<f32>(_e5853, _e5854, _e5855), vec3<f32>(_e5853, _e5854, _e5855)) > 0.000000000001f) {
                                                                    let _e5910 = to_tip[0u];
                                                                    let _e5911 = bitcast<f32>(_e5910);
                                                                    let _e5916 = to_tip[(0u + 1u)];
                                                                    let _e5917 = bitcast<f32>(_e5916);
                                                                    let _e5922 = to_tip[(0u + 2u)];
                                                                    let _e5923 = bitcast<f32>(_e5922);
                                                                    let _e5927 = (1f / length(vec3<f32>(_e5911, _e5917, _e5923)));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[0u] = bitcast<u32>((_e5911 * _e5927));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[(0u + 1u)] = bitcast<u32>((_e5917 * _e5927));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[(0u + 2u)] = bitcast<u32>((_e5923 * _e5927));
                                                                    let _e5946 = to_target[0u];
                                                                    let _e5947 = bitcast<f32>(_e5946);
                                                                    let _e5952 = to_target[(0u + 1u)];
                                                                    let _e5953 = bitcast<f32>(_e5952);
                                                                    let _e5958 = to_target[(0u + 2u)];
                                                                    let _e5959 = bitcast<f32>(_e5958);
                                                                    let _e5963 = (1f / length(vec3<f32>(_e5947, _e5953, _e5959)));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[0u] = bitcast<u32>((_e5947 * _e5963));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[(0u + 1u)] = bitcast<u32>((_e5953 * _e5963));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[(0u + 2u)] = bitcast<u32>((_e5959 * _e5963));
                                                                    let _e5982 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[0u];
                                                                    let _e5983 = bitcast<f32>(_e5982);
                                                                    let _e5988 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[(0u + 1u)];
                                                                    let _e5989 = bitcast<f32>(_e5988);
                                                                    let _e5994 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_9_[(0u + 2u)];
                                                                    let _e5995 = bitcast<f32>(_e5994);
                                                                    let _e5998 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[0u];
                                                                    let _e5999 = bitcast<f32>(_e5998);
                                                                    let _e6004 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[(0u + 1u)];
                                                                    let _e6005 = bitcast<f32>(_e6004);
                                                                    let _e6010 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_10_[(0u + 2u)];
                                                                    let _e6011 = bitcast<f32>(_e6010);
                                                                    let _e6014 = dot(vec3<f32>(_e5983, _e5989, _e5995), vec3<f32>(_e5999, _e6005, _e6011));
                                                                    if (_e6014 > 0.99999976f) {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    } else {
                                                                        if (_e6014 < -0.99999976f) {
                                                                            let _e6049 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e5995) & 2147483648u)));
                                                                            let _e6052 = (-1f / (_e5995 + _e6049));
                                                                            let _e6060 = sin(1.5707964f);
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e6060 * -(_e5989));
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e6049 + ((_e5989 * _e5989) * _e6052)) * _e6060);
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e5983 * _e5989) * _e6052) * _e6060);
                                                                        } else {
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e6014 + 1f);
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5983, _e5989, _e5995), vec3<f32>(_e5999, _e6005, _e6011)).z;
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5983, _e5989, _e5995), vec3<f32>(_e5999, _e6005, _e6011)).y;
                                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e5983, _e5989, _e5995), vec3<f32>(_e5999, _e6005, _e6011)).x;
                                                                        }
                                                                    }
                                                                    let _e6075 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6077 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6079 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6081 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_173_u002e_40_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6091 = (1f / sqrt(((_e6075 * _e6075) + ((_e6077 * _e6077) + ((_e6079 * _e6079) + (_e6081 * _e6081))))));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[0u] = bitcast<u32>((_e6081 * _e6091));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 1u)] = bitcast<u32>((_e6079 * _e6091));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 2u)] = bitcast<u32>((_e6077 * _e6091));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 3u)] = bitcast<u32>((_e6075 * _e6091));
                                                                    let _e6119 = storage_0_2_[((_e5781 * 20u) + _e54)];
                                                                    if (_e6119 < _e5781) {
                                                                        let _e6123 = ((_e6119 * 36u) + _e59);
                                                                        let _e6128 = storage_0_4_[(_e6123 + 16u)];
                                                                        let _e6134 = storage_0_4_[(_e6123 + 17u)];
                                                                        let _e6140 = storage_0_4_[(_e6123 + 18u)];
                                                                        let _e6146 = storage_0_4_[(_e6123 + 19u)];
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6146);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6140);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6134);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e6128);
                                                                    } else {
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                        _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    }
                                                                    let _e6161 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6163 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6165 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6167 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                    let _e6174 = ((_e6161 * _e6161) + ((_e6163 * _e6163) + ((_e6165 * _e6165) + (_e6167 * _e6167))));
                                                                    let _e6176 = (-(_e6167) / _e6174);
                                                                    let _e6178 = (-(_e6165) / _e6174);
                                                                    let _e6180 = (-(_e6163) / _e6174);
                                                                    let _e6181 = (_e6161 / _e6174);
                                                                    let _e6184 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[0u];
                                                                    let _e6185 = bitcast<f32>(_e6184);
                                                                    let _e6190 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 1u)];
                                                                    let _e6191 = bitcast<f32>(_e6190);
                                                                    let _e6196 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 2u)];
                                                                    let _e6197 = bitcast<f32>(_e6196);
                                                                    let _e6202 = _RNvNtCs_12ornis_gpu_ik6solver11aimed_local_u0023_63_u002e_1_u002e_delta[(0u + 3u)];
                                                                    let _e6203 = bitcast<f32>(_e6202);
                                                                    let _e6210 = (((_e6197 * _e6178) + ((_e6185 * _e6181) + (_e6203 * _e6176))) - (_e6191 * _e6180));
                                                                    let _e6217 = ((_e6185 * _e6180) + ((_e6203 * _e6178) + ((_e6191 * _e6181) - (_e6197 * _e6176))));
                                                                    let _e6224 = ((_e6203 * _e6180) + (((_e6191 * _e6176) + (_e6197 * _e6181)) - (_e6185 * _e6178)));
                                                                    let _e6231 = ((((_e6203 * _e6181) - (_e6185 * _e6176)) - (_e6191 * _e6178)) - (_e6197 * _e6180));
                                                                    let _e6234 = ((_e5781 * 36u) + _e59);
                                                                    let _e6239 = storage_0_4_[(_e6234 + 16u)];
                                                                    let _e6240 = bitcast<f32>(_e6239);
                                                                    let _e6245 = storage_0_4_[(_e6234 + 17u)];
                                                                    let _e6246 = bitcast<f32>(_e6245);
                                                                    let _e6251 = storage_0_4_[(_e6234 + 18u)];
                                                                    let _e6252 = bitcast<f32>(_e6251);
                                                                    let _e6257 = storage_0_4_[(_e6234 + 19u)];
                                                                    let _e6258 = bitcast<f32>(_e6257);
                                                                    solved[0u] = bitcast<u32>((((_e6217 * _e6252) + ((_e6231 * _e6240) + (_e6210 * _e6258))) - (_e6224 * _e6246)));
                                                                    solved[(0u + 1u)] = bitcast<u32>(((_e6224 * _e6240) + ((_e6217 * _e6258) + ((_e6231 * _e6246) - (_e6210 * _e6252)))));
                                                                    solved[(0u + 2u)] = bitcast<u32>(((_e6224 * _e6258) + (((_e6210 * _e6246) + (_e6231 * _e6252)) - (_e6217 * _e6240))));
                                                                    solved[(0u + 3u)] = bitcast<u32>(((((_e6231 * _e6258) - (_e6210 * _e6240)) - (_e6217 * _e6246)) - (_e6224 * _e6252)));
                                                                    let _e6306 = (_e5822 + 4u);
                                                                    let _e6309 = storage_0_4_[_e6306];
                                                                    let _e6312 = (_e5822 + 5u);
                                                                    let _e6315 = storage_0_4_[_e6312];
                                                                    let _e6317 = (_e5822 + 6u);
                                                                    let _e6320 = storage_0_4_[_e6317];
                                                                    let _e6323 = (_e5822 + 7u);
                                                                    let _e6326 = storage_0_4_[_e6323];
                                                                    let _e6330 = solved[0u];
                                                                    let _e6331 = bitcast<f32>(_e6330);
                                                                    let _e6334 = solved[(0u + 1u)];
                                                                    let _e6335 = bitcast<f32>(_e6334);
                                                                    let _e6338 = solved[(0u + 2u)];
                                                                    let _e6339 = bitcast<f32>(_e6338);
                                                                    let _e6342 = solved[(0u + 3u)];
                                                                    let _e6343 = bitcast<f32>(_e6342);
                                                                    if !((abs((_e6331 - bitcast<f32>(_e6309))) <= 0.000001f)) {
                                                                        storage_0_4_[_e6306] = bitcast<u32>(_e6331);
                                                                        storage_0_4_[_e6312] = bitcast<u32>(_e6335);
                                                                        storage_0_4_[_e6317] = bitcast<u32>(_e6339);
                                                                        storage_0_4_[_e6323] = bitcast<u32>(_e6343);
                                                                        _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                                                        _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                    } else {
                                                                        if !((abs((_e6335 - bitcast<f32>(_e6315))) <= 0.000001f)) {
                                                                            storage_0_4_[_e6306] = bitcast<u32>(_e6331);
                                                                            storage_0_4_[_e6312] = bitcast<u32>(_e6335);
                                                                            storage_0_4_[_e6317] = bitcast<u32>(_e6339);
                                                                            storage_0_4_[_e6323] = bitcast<u32>(_e6343);
                                                                            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                                                            _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                        } else {
                                                                            if !((abs((_e6339 - bitcast<f32>(_e6320))) <= 0.000001f)) {
                                                                                storage_0_4_[_e6306] = bitcast<u32>(_e6331);
                                                                                storage_0_4_[_e6312] = bitcast<u32>(_e6335);
                                                                                storage_0_4_[_e6317] = bitcast<u32>(_e6339);
                                                                                storage_0_4_[_e6323] = bitcast<u32>(_e6343);
                                                                                _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                                                                _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                            } else {
                                                                                if !((abs((_e6343 - bitcast<f32>(_e6326))) <= 0.000001f)) {
                                                                                    storage_0_4_[_e6306] = bitcast<u32>(_e6331);
                                                                                    storage_0_4_[_e6312] = bitcast<u32>(_e6335);
                                                                                    storage_0_4_[_e6317] = bitcast<u32>(_e6339);
                                                                                    storage_0_4_[_e6323] = bitcast<u32>(_e6343);
                                                                                    _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e59, _e54, _e74);
                                                                                    _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                                                } else {
                                                                                    _0_u002e_sroa_u002e_0_u002e_1_u002e_ph = _e5779;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    let _e6423 = _0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                                    _0_u002e_sroa_u002e_0_u002e_1_ = _e6423;
                                                                } else {
                                                                    _0_u002e_sroa_u002e_0_u002e_1_ = _e5779;
                                                                }
                                                            }
                                                        } else {
                                                            _0_u002e_sroa_u002e_0_u002e_1_ = _e5779;
                                                        }
                                                    }
                                                    let _e6428 = _0_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e6428;
                                                    let _e6430 = (_e5781 != _e5762);
                                                    if _e6430 {
                                                        let _e6436 = storage_0_2_[((_e5781 * 20u) + _e54)];
                                                        cursor_u002e_sroa_u002e_0_u002e_1_ = _e6436;
                                                    } else {
                                                        cursor_u002e_sroa_u002e_0_u002e_1_ = _e5781;
                                                    }
                                                    let _e6440 = cursor_u002e_sroa_u002e_0_u002e_1_;
                                                    let _e6442 = (_e5783 + 1u);
                                                    if select(false, (_e6442 < _e74), (_e6430 & (_e6440 < _e74))) {
                                                        moved_u002e_sroa_u002e_0_u002e_026_ = _e6428;
                                                        cursor_u002e_sroa_u002e_0_u002e_024_ = _e6440;
                                                        step_u002e_sroa_u002e_0_u002e_022_ = _e6442;
                                                        continue;
                                                    } else {
                                                        break;
                                                    }
                                                }
                                                let _e6454 = out_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                                                moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = (_e6454 | _e5737);
                                            } else {
                                                moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e5737;
                                            }
                                            let _e6459 = moved_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                                            iteration_u002e_sroa_u002e_0_u002e_1_ = (_e5739 + 1u);
                                            moved_u002e_sroa_u002e_0_u002e_1_ = _e6459;
                                        } else {
                                            iteration_u002e_sroa_u002e_0_u002e_1_ = 8u;
                                            moved_u002e_sroa_u002e_0_u002e_1_ = _e5737;
                                        }
                                        let _e6468 = iteration_u002e_sroa_u002e_0_u002e_1_;
                                        let _e6470 = moved_u002e_sroa_u002e_0_u002e_1_;
                                        out_u002e_moved_u002e_sroa_u002e_0_u002e_1_ = _e6470;
                                        if (_e6468 < 8u) {
                                            moved_u002e_sroa_u002e_0_ = _e6470;
                                            iteration_u002e_sroa_u002e_0_ = _e6468;
                                            continue;
                                        } else {
                                            break;
                                        }
                                    }
                                    let _e6477 = out_u002e_moved_u002e_sroa_u002e_0_u002e_1_;
                                    if ((_e5582 < 1f) & (_e6477 != 0u)) {
                                        let _e6485 = storage_0_2_[_e5626];
                                        if (_e6485 < _e74) {
                                            cursor_u002e_sroa_u002e_0_ = _e6485;
                                            step_u002e_sroa_u002e_0_ = 0u;
                                            loop {
                                                let _e6491 = cursor_u002e_sroa_u002e_0_;
                                                let _e6493 = step_u002e_sroa_u002e_0_;
                                                let _e6496 = ((_e6491 * 36u) + _e59);
                                                let _e6501 = storage_0_4_[(_e6496 + 20u)];
                                                let _e6506 = storage_0_4_[(_e6496 + 21u)];
                                                let _e6511 = storage_0_4_[(_e6496 + 22u)];
                                                let _e6516 = storage_0_4_[(_e6496 + 23u)];
                                                original[0u] = _e6501;
                                                original[(0u + 1u)] = _e6506;
                                                original[(0u + 2u)] = _e6511;
                                                original[(0u + 3u)] = _e6516;
                                                let _e6526 = (_e6496 + 4u);
                                                let _e6529 = storage_0_4_[_e6526];
                                                let _e6531 = (_e6496 + 5u);
                                                let _e6534 = storage_0_4_[_e6531];
                                                let _e6536 = (_e6496 + 6u);
                                                let _e6539 = storage_0_4_[_e6536];
                                                let _e6541 = (_e6496 + 7u);
                                                let _e6544 = storage_0_4_[_e6541];
                                                current[0u] = _e6529;
                                                current[(0u + 1u)] = _e6534;
                                                current[(0u + 2u)] = _e6539;
                                                current[(0u + 3u)] = _e6544;
                                                let _e6555 = original[0u];
                                                let _e6556 = bitcast<f32>(_e6555);
                                                let _e6559 = current[0u];
                                                let _e6560 = bitcast<f32>(_e6559);
                                                let _e6566 = original[(0u + 1u)];
                                                let _e6567 = bitcast<f32>(_e6566);
                                                let _e6572 = current[(0u + 1u)];
                                                let _e6573 = bitcast<f32>(_e6572);
                                                let _e6580 = original[(0u + 2u)];
                                                let _e6581 = bitcast<f32>(_e6580);
                                                let _e6586 = current[(0u + 2u)];
                                                let _e6587 = bitcast<f32>(_e6586);
                                                let _e6594 = original[(0u + 3u)];
                                                let _e6595 = bitcast<f32>(_e6594);
                                                let _e6600 = current[(0u + 3u)];
                                                let _e6601 = bitcast<f32>(_e6600);
                                                let _e6603 = ((((_e6556 * _e6560) + (_e6567 * _e6573)) + (_e6581 * _e6587)) + (_e6595 * _e6601));
                                                if (_e6603 < 0f) {
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e6601);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e6587);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e6573);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e6560);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e6603);
                                                } else {
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e6601;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e6587;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e6573;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e6560;
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e6603;
                                                }
                                                let _e6622 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6624 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6626 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6628 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6630 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                if (_e6630 > 0.9999999f) {
                                                    let _e6634 = (1f - _e5582);
                                                    let _e6637 = ((_e6634 * _e6556) + (_e5582 * _e6628));
                                                    let _e6640 = ((_e6634 * _e6567) + (_e5582 * _e6626));
                                                    let _e6643 = ((_e6634 * _e6581) + (_e5582 * _e6624));
                                                    let _e6646 = ((_e6634 * _e6595) + (_e5582 * _e6622));
                                                    let _e6656 = (1f / sqrt(((_e6646 * _e6646) + ((_e6643 * _e6643) + ((_e6640 * _e6640) + (_e6637 * _e6637))))));
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e6646 * _e6656);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e6643 * _e6656);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e6640 * _e6656);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e6637 * _e6656);
                                                } else {
                                                    let _e6671 = select(_e6630, -(_e6630), (_e6630 < 0f));
                                                    let _e6673 = (1f - _e6671);
                                                    let _e6701 = (((_e6671 * ((_e6671 * ((_e6671 * ((_e6671 * ((_e6671 * ((_e6671 * (0.00667009f - (_e6671 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f) * sqrt(select(_e6673, 0f, (_e6673 < 0f))));
                                                    let _e6704 = select(_e6701, (3.1415927f - _e6701), !((_e6630 >= 0f)));
                                                    let _e6708 = sin(((1f - _e5582) * _e6704));
                                                    let _e6710 = sin((_e5582 * _e6704));
                                                    let _e6713 = (1f / sin(_e6704));
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e6595 * _e6708) + (_e6622 * _e6710)) * _e6713);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e6581 * _e6708) + (_e6624 * _e6710)) * _e6713);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e6567 * _e6708) + (_e6626 * _e6710)) * _e6713);
                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e6556 * _e6708) + (_e6628 * _e6710)) * _e6713);
                                                }
                                                let _e6735 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6737 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6739 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                let _e6741 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_31_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                _68_[0u] = bitcast<u32>(_e6741);
                                                _68_[(0u + 1u)] = bitcast<u32>(_e6739);
                                                _68_[(0u + 2u)] = bitcast<u32>(_e6737);
                                                _68_[(0u + 3u)] = bitcast<u32>(_e6735);
                                                let _e6762 = _68_[0u];
                                                storage_0_4_[_e6526] = _e6762;
                                                let _e6767 = _68_[(0u + 1u)];
                                                storage_0_4_[_e6531] = _e6767;
                                                let _e6772 = _68_[(0u + 2u)];
                                                storage_0_4_[_e6536] = _e6772;
                                                let _e6777 = _68_[(0u + 3u)];
                                                storage_0_4_[_e6541] = _e6777;
                                                let _e6780 = (_e6491 != _e5571);
                                                if _e6780 {
                                                    let _e6786 = storage_0_2_[((_e6491 * 20u) + _e54)];
                                                    cursor_u002e_sroa_u002e_0_u002e_1_1 = _e6786;
                                                } else {
                                                    cursor_u002e_sroa_u002e_0_u002e_1_1 = _e6491;
                                                }
                                                let _e6790 = cursor_u002e_sroa_u002e_0_u002e_1_1;
                                                let _e6792 = (_e6493 + 1u);
                                                if select(false, (_e6792 < _e74), (_e6780 & (_e6790 < _e74))) {
                                                    cursor_u002e_sroa_u002e_0_ = _e6790;
                                                    step_u002e_sroa_u002e_0_ = _e6792;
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
            let _e6805 = (_e2264 + 1u);
            if (_e6805 == _e69) {
                break;
            } else {
                index_u002e_sroa_u002e_0_u002e_047_ = _e6805;
                continue;
            }
        }
    }
    let _e6820 = storage_0_0_[_e44];
    let _e6825 = storage_0_0_[(_e44 | 1u)];
    let _e6830 = storage_0_0_[(_e44 | 2u)];
    let _e6835 = storage_0_0_[(_e44 | 3u)];
    let _e6840 = storage_0_0_[(_e44 | 4u)];
    let _e6845 = storage_0_0_[(_e44 | 5u)];
    let _e6850 = storage_0_0_[(_e44 | 6u)];
    let _e6855 = storage_0_0_[(_e44 | 7u)];
    let _e6860 = storage_0_0_[(_e44 | 8u)];
    let _e6865 = storage_0_0_[(_e44 | 9u)];
    let _e6870 = storage_0_0_[(_e44 | 10u)];
    let _e6875 = storage_0_0_[(_e44 | 11u)];
    let _e6880 = storage_0_0_[(_e44 | 12u)];
    let _e6885 = storage_0_0_[(_e44 | 13u)];
    let _e6890 = storage_0_0_[(_e44 | 14u)];
    let _e6895 = storage_0_0_[(_e44 | 15u)];
    let _e6900 = storage_0_0_[(_e44 | 26u)];
    let _e6905 = storage_0_0_[(_e44 | 27u)];
    if (_e6905 == 0u) {
    } else {
        slot_index_u002e_sroa_u002e_0_ = 0u;
        loop {
            let _e7151 = slot_index_u002e_sroa_u002e_0_;
            let _e7155 = storage_0_6_[(_e7151 + _e6900)];
            let _e7157 = (_e7155 << 12u);
            if _e76 {
            } else {
                joint_u002e_sroa_u002e_0_2 = 0u;
                loop {
                    let _e7161 = joint_u002e_sroa_u002e_0_2;
                    let _e7164 = ((_e7161 * 36u) + _e59);
                    let _e7169 = storage_0_4_[(_e7164 + 8u)];
                    let _e7170 = bitcast<f32>(_e7169);
                    let _e7175 = storage_0_4_[(_e7164 + 9u)];
                    let _e7176 = bitcast<f32>(_e7175);
                    let _e7181 = storage_0_4_[(_e7164 + 10u)];
                    let _e7182 = bitcast<f32>(_e7181);
                    let _e7187 = storage_0_4_[(_e7164 + 4u)];
                    let _e7188 = bitcast<f32>(_e7187);
                    let _e7193 = storage_0_4_[(_e7164 + 5u)];
                    let _e7194 = bitcast<f32>(_e7193);
                    let _e7199 = storage_0_4_[(_e7164 + 6u)];
                    let _e7200 = bitcast<f32>(_e7199);
                    let _e7205 = storage_0_4_[(_e7164 + 7u)];
                    let _e7206 = bitcast<f32>(_e7205);
                    let _e7209 = storage_0_4_[_e7164];
                    let _e7214 = storage_0_4_[(_e7164 + 1u)];
                    let _e7219 = storage_0_4_[(_e7164 + 2u)];
                    let _e7220 = (_e7188 + _e7188);
                    let _e7221 = (_e7194 + _e7194);
                    let _e7222 = (_e7200 + _e7200);
                    let _e7223 = (_e7220 * _e7188);
                    let _e7224 = (_e7221 * _e7188);
                    let _e7225 = (_e7222 * _e7188);
                    let _e7226 = (_e7221 * _e7194);
                    let _e7227 = (_e7222 * _e7194);
                    let _e7228 = (_e7222 * _e7200);
                    let _e7229 = (_e7220 * _e7206);
                    let _e7230 = (_e7221 * _e7206);
                    let _e7231 = (_e7222 * _e7206);
                    local[0u] = bitcast<u32>(((1f - (_e7226 + _e7228)) * _e7170));
                    local[(0u + 1u)] = bitcast<u32>(((_e7224 + _e7231) * _e7170));
                    local[(0u + 2u)] = bitcast<u32>(((_e7225 - _e7230) * _e7170));
                    local[(0u + 3u)] = bitcast<u32>((_e7170 * 0f));
                    local[(0u + 4u)] = bitcast<u32>(((_e7224 - _e7231) * _e7176));
                    local[(0u + 5u)] = bitcast<u32>(((1f - (_e7223 + _e7228)) * _e7176));
                    local[(0u + 6u)] = bitcast<u32>(((_e7227 + _e7229) * _e7176));
                    local[(0u + 7u)] = bitcast<u32>((_e7176 * 0f));
                    local[(0u + 8u)] = bitcast<u32>(((_e7225 + _e7230) * _e7182));
                    local[(0u + 9u)] = bitcast<u32>(((_e7227 - _e7229) * _e7182));
                    local[(0u + 10u)] = bitcast<u32>(((1f - (_e7223 + _e7226)) * _e7182));
                    local[(0u + 11u)] = bitcast<u32>((_e7182 * 0f));
                    local[(0u + 12u)] = _e7209;
                    local[(0u + 13u)] = _e7214;
                    local[(0u + 14u)] = _e7219;
                    local[(0u + 15u)] = bitcast<u32>(1f);
                    let _e7313 = storage_0_2_[((_e7161 * 20u) + _e54)];
                    if (_e7313 < _e7161) {
                        let _e7317 = ((_e7313 << 5u) + _e7157);
                        let _e7320 = storage_0_5_[_e7317];
                        let _e7325 = storage_0_5_[(_e7317 | 1u)];
                        let _e7330 = storage_0_5_[(_e7317 | 2u)];
                        let _e7335 = storage_0_5_[(_e7317 | 3u)];
                        let _e7340 = storage_0_5_[(_e7317 | 4u)];
                        let _e7345 = storage_0_5_[(_e7317 | 5u)];
                        let _e7350 = storage_0_5_[(_e7317 | 6u)];
                        let _e7355 = storage_0_5_[(_e7317 | 7u)];
                        let _e7360 = storage_0_5_[(_e7317 | 8u)];
                        let _e7365 = storage_0_5_[(_e7317 | 9u)];
                        let _e7370 = storage_0_5_[(_e7317 | 10u)];
                        let _e7375 = storage_0_5_[(_e7317 | 11u)];
                        let _e7380 = storage_0_5_[(_e7317 | 12u)];
                        let _e7385 = storage_0_5_[(_e7317 | 13u)];
                        let _e7390 = storage_0_5_[(_e7317 | 14u)];
                        let _e7395 = storage_0_5_[(_e7317 | 15u)];
                        _32_[0u] = _e7320;
                        _32_[(0u + 1u)] = _e7325;
                        _32_[(0u + 2u)] = _e7330;
                        _32_[(0u + 3u)] = _e7335;
                        _32_[(0u + 4u)] = _e7340;
                        _32_[(0u + 5u)] = _e7345;
                        _32_[(0u + 6u)] = _e7350;
                        _32_[(0u + 7u)] = _e7355;
                        _32_[(0u + 8u)] = _e7360;
                        _32_[(0u + 9u)] = _e7365;
                        _32_[(0u + 10u)] = _e7370;
                        _32_[(0u + 11u)] = _e7375;
                        _32_[(0u + 12u)] = _e7380;
                        _32_[(0u + 13u)] = _e7385;
                        _32_[(0u + 14u)] = _e7390;
                        _32_[(0u + 15u)] = _e7395;
                        let _e7430 = _32_[0u];
                        let _e7431 = bitcast<f32>(_e7430);
                        let _e7436 = _32_[(0u + 1u)];
                        let _e7437 = bitcast<f32>(_e7436);
                        let _e7442 = _32_[(0u + 2u)];
                        let _e7443 = bitcast<f32>(_e7442);
                        let _e7448 = _32_[(0u + 3u)];
                        let _e7449 = bitcast<f32>(_e7448);
                        let _e7454 = _32_[(0u + 4u)];
                        let _e7455 = bitcast<f32>(_e7454);
                        let _e7460 = _32_[(0u + 5u)];
                        let _e7461 = bitcast<f32>(_e7460);
                        let _e7466 = _32_[(0u + 6u)];
                        let _e7467 = bitcast<f32>(_e7466);
                        let _e7472 = _32_[(0u + 7u)];
                        let _e7473 = bitcast<f32>(_e7472);
                        let _e7478 = _32_[(0u + 8u)];
                        let _e7479 = bitcast<f32>(_e7478);
                        let _e7484 = _32_[(0u + 9u)];
                        let _e7485 = bitcast<f32>(_e7484);
                        let _e7490 = _32_[(0u + 10u)];
                        let _e7491 = bitcast<f32>(_e7490);
                        let _e7496 = _32_[(0u + 11u)];
                        let _e7497 = bitcast<f32>(_e7496);
                        let _e7502 = _32_[(0u + 12u)];
                        let _e7503 = bitcast<f32>(_e7502);
                        let _e7508 = _32_[(0u + 13u)];
                        let _e7509 = bitcast<f32>(_e7508);
                        let _e7514 = _32_[(0u + 14u)];
                        let _e7515 = bitcast<f32>(_e7514);
                        let _e7520 = _32_[(0u + 15u)];
                        let _e7521 = bitcast<f32>(_e7520);
                        let _e7524 = local[0u];
                        let _e7525 = bitcast<f32>(_e7524);
                        let _e7531 = local[(0u + 1u)];
                        let _e7532 = bitcast<f32>(_e7531);
                        let _e7539 = local[(0u + 2u)];
                        let _e7540 = bitcast<f32>(_e7539);
                        let _e7547 = local[(0u + 3u)];
                        let _e7548 = bitcast<f32>(_e7547);
                        let _e7576 = local[(0u + 4u)];
                        let _e7577 = bitcast<f32>(_e7576);
                        let _e7582 = local[(0u + 5u)];
                        let _e7583 = bitcast<f32>(_e7582);
                        let _e7588 = local[(0u + 6u)];
                        let _e7589 = bitcast<f32>(_e7588);
                        let _e7594 = local[(0u + 7u)];
                        let _e7595 = bitcast<f32>(_e7594);
                        let _e7628 = local[(0u + 8u)];
                        let _e7629 = bitcast<f32>(_e7628);
                        let _e7634 = local[(0u + 9u)];
                        let _e7635 = bitcast<f32>(_e7634);
                        let _e7640 = local[(0u + 10u)];
                        let _e7641 = bitcast<f32>(_e7640);
                        let _e7646 = local[(0u + 11u)];
                        let _e7647 = bitcast<f32>(_e7646);
                        let _e7680 = local[(0u + 12u)];
                        let _e7681 = bitcast<f32>(_e7680);
                        let _e7686 = local[(0u + 13u)];
                        let _e7687 = bitcast<f32>(_e7686);
                        let _e7692 = local[(0u + 14u)];
                        let _e7693 = bitcast<f32>(_e7692);
                        let _e7698 = local[(0u + 15u)];
                        let _e7699 = bitcast<f32>(_e7698);
                        model[0u] = bitcast<u32>(((((_e7431 * _e7525) + (_e7455 * _e7532)) + (_e7479 * _e7540)) + (_e7503 * _e7548)));
                        model[(0u + 1u)] = bitcast<u32>(((((_e7437 * _e7525) + (_e7461 * _e7532)) + (_e7485 * _e7540)) + (_e7509 * _e7548)));
                        model[(0u + 2u)] = bitcast<u32>(((((_e7443 * _e7525) + (_e7467 * _e7532)) + (_e7491 * _e7540)) + (_e7515 * _e7548)));
                        model[(0u + 3u)] = bitcast<u32>(((((_e7449 * _e7525) + (_e7473 * _e7532)) + (_e7497 * _e7540)) + (_e7521 * _e7548)));
                        model[(0u + 4u)] = bitcast<u32>(((((_e7431 * _e7577) + (_e7455 * _e7583)) + (_e7479 * _e7589)) + (_e7503 * _e7595)));
                        model[(0u + 5u)] = bitcast<u32>(((((_e7437 * _e7577) + (_e7461 * _e7583)) + (_e7485 * _e7589)) + (_e7509 * _e7595)));
                        model[(0u + 6u)] = bitcast<u32>(((((_e7443 * _e7577) + (_e7467 * _e7583)) + (_e7491 * _e7589)) + (_e7515 * _e7595)));
                        model[(0u + 7u)] = bitcast<u32>(((((_e7449 * _e7577) + (_e7473 * _e7583)) + (_e7497 * _e7589)) + (_e7521 * _e7595)));
                        model[(0u + 8u)] = bitcast<u32>(((((_e7431 * _e7629) + (_e7455 * _e7635)) + (_e7479 * _e7641)) + (_e7503 * _e7647)));
                        model[(0u + 9u)] = bitcast<u32>(((((_e7437 * _e7629) + (_e7461 * _e7635)) + (_e7485 * _e7641)) + (_e7509 * _e7647)));
                        model[(0u + 10u)] = bitcast<u32>(((((_e7443 * _e7629) + (_e7467 * _e7635)) + (_e7491 * _e7641)) + (_e7515 * _e7647)));
                        model[(0u + 11u)] = bitcast<u32>(((((_e7449 * _e7629) + (_e7473 * _e7635)) + (_e7497 * _e7641)) + (_e7521 * _e7647)));
                        model[(0u + 12u)] = bitcast<u32>(((((_e7431 * _e7681) + (_e7455 * _e7687)) + (_e7479 * _e7693)) + (_e7503 * _e7699)));
                        model[(0u + 13u)] = bitcast<u32>(((((_e7437 * _e7681) + (_e7461 * _e7687)) + (_e7485 * _e7693)) + (_e7509 * _e7699)));
                        model[(0u + 14u)] = bitcast<u32>(((((_e7443 * _e7681) + (_e7467 * _e7687)) + (_e7491 * _e7693)) + (_e7515 * _e7699)));
                        model[(0u + 15u)] = bitcast<u32>(((((_e7449 * _e7681) + (_e7473 * _e7687)) + (_e7497 * _e7693)) + (_e7521 * _e7699)));
                    } else {
                        unnamed[0u] = _e6820;
                        unnamed[(0u + 1u)] = _e6825;
                        unnamed[(0u + 2u)] = _e6830;
                        unnamed[(0u + 3u)] = _e6835;
                        unnamed[(0u + 4u)] = _e6840;
                        unnamed[(0u + 5u)] = _e6845;
                        unnamed[(0u + 6u)] = _e6850;
                        unnamed[(0u + 7u)] = _e6855;
                        unnamed[(0u + 8u)] = _e6860;
                        unnamed[(0u + 9u)] = _e6865;
                        unnamed[(0u + 10u)] = _e6870;
                        unnamed[(0u + 11u)] = _e6875;
                        unnamed[(0u + 12u)] = _e6880;
                        unnamed[(0u + 13u)] = _e6885;
                        unnamed[(0u + 14u)] = _e6890;
                        unnamed[(0u + 15u)] = _e6895;
                        let _e7840 = unnamed[0u];
                        let _e7841 = bitcast<f32>(_e7840);
                        let _e7846 = unnamed[(0u + 1u)];
                        let _e7847 = bitcast<f32>(_e7846);
                        let _e7852 = unnamed[(0u + 2u)];
                        let _e7853 = bitcast<f32>(_e7852);
                        let _e7858 = unnamed[(0u + 3u)];
                        let _e7859 = bitcast<f32>(_e7858);
                        let _e7864 = unnamed[(0u + 4u)];
                        let _e7865 = bitcast<f32>(_e7864);
                        let _e7870 = unnamed[(0u + 5u)];
                        let _e7871 = bitcast<f32>(_e7870);
                        let _e7876 = unnamed[(0u + 6u)];
                        let _e7877 = bitcast<f32>(_e7876);
                        let _e7882 = unnamed[(0u + 7u)];
                        let _e7883 = bitcast<f32>(_e7882);
                        let _e7888 = unnamed[(0u + 8u)];
                        let _e7889 = bitcast<f32>(_e7888);
                        let _e7894 = unnamed[(0u + 9u)];
                        let _e7895 = bitcast<f32>(_e7894);
                        let _e7900 = unnamed[(0u + 10u)];
                        let _e7901 = bitcast<f32>(_e7900);
                        let _e7906 = unnamed[(0u + 11u)];
                        let _e7907 = bitcast<f32>(_e7906);
                        let _e7912 = unnamed[(0u + 12u)];
                        let _e7913 = bitcast<f32>(_e7912);
                        let _e7918 = unnamed[(0u + 13u)];
                        let _e7919 = bitcast<f32>(_e7918);
                        let _e7924 = unnamed[(0u + 14u)];
                        let _e7925 = bitcast<f32>(_e7924);
                        let _e7930 = unnamed[(0u + 15u)];
                        let _e7931 = bitcast<f32>(_e7930);
                        let _e7934 = local[0u];
                        let _e7935 = bitcast<f32>(_e7934);
                        let _e7941 = local[(0u + 1u)];
                        let _e7942 = bitcast<f32>(_e7941);
                        let _e7949 = local[(0u + 2u)];
                        let _e7950 = bitcast<f32>(_e7949);
                        let _e7957 = local[(0u + 3u)];
                        let _e7958 = bitcast<f32>(_e7957);
                        let _e7986 = local[(0u + 4u)];
                        let _e7987 = bitcast<f32>(_e7986);
                        let _e7992 = local[(0u + 5u)];
                        let _e7993 = bitcast<f32>(_e7992);
                        let _e7998 = local[(0u + 6u)];
                        let _e7999 = bitcast<f32>(_e7998);
                        let _e8004 = local[(0u + 7u)];
                        let _e8005 = bitcast<f32>(_e8004);
                        let _e8038 = local[(0u + 8u)];
                        let _e8039 = bitcast<f32>(_e8038);
                        let _e8044 = local[(0u + 9u)];
                        let _e8045 = bitcast<f32>(_e8044);
                        let _e8050 = local[(0u + 10u)];
                        let _e8051 = bitcast<f32>(_e8050);
                        let _e8056 = local[(0u + 11u)];
                        let _e8057 = bitcast<f32>(_e8056);
                        let _e8090 = local[(0u + 12u)];
                        let _e8091 = bitcast<f32>(_e8090);
                        let _e8096 = local[(0u + 13u)];
                        let _e8097 = bitcast<f32>(_e8096);
                        let _e8102 = local[(0u + 14u)];
                        let _e8103 = bitcast<f32>(_e8102);
                        let _e8108 = local[(0u + 15u)];
                        let _e8109 = bitcast<f32>(_e8108);
                        model[0u] = bitcast<u32>(((((_e7841 * _e7935) + (_e7865 * _e7942)) + (_e7889 * _e7950)) + (_e7913 * _e7958)));
                        model[(0u + 1u)] = bitcast<u32>(((((_e7847 * _e7935) + (_e7871 * _e7942)) + (_e7895 * _e7950)) + (_e7919 * _e7958)));
                        model[(0u + 2u)] = bitcast<u32>(((((_e7853 * _e7935) + (_e7877 * _e7942)) + (_e7901 * _e7950)) + (_e7925 * _e7958)));
                        model[(0u + 3u)] = bitcast<u32>(((((_e7859 * _e7935) + (_e7883 * _e7942)) + (_e7907 * _e7950)) + (_e7931 * _e7958)));
                        model[(0u + 4u)] = bitcast<u32>(((((_e7841 * _e7987) + (_e7865 * _e7993)) + (_e7889 * _e7999)) + (_e7913 * _e8005)));
                        model[(0u + 5u)] = bitcast<u32>(((((_e7847 * _e7987) + (_e7871 * _e7993)) + (_e7895 * _e7999)) + (_e7919 * _e8005)));
                        model[(0u + 6u)] = bitcast<u32>(((((_e7853 * _e7987) + (_e7877 * _e7993)) + (_e7901 * _e7999)) + (_e7925 * _e8005)));
                        model[(0u + 7u)] = bitcast<u32>(((((_e7859 * _e7987) + (_e7883 * _e7993)) + (_e7907 * _e7999)) + (_e7931 * _e8005)));
                        model[(0u + 8u)] = bitcast<u32>(((((_e7841 * _e8039) + (_e7865 * _e8045)) + (_e7889 * _e8051)) + (_e7913 * _e8057)));
                        model[(0u + 9u)] = bitcast<u32>(((((_e7847 * _e8039) + (_e7871 * _e8045)) + (_e7895 * _e8051)) + (_e7919 * _e8057)));
                        model[(0u + 10u)] = bitcast<u32>(((((_e7853 * _e8039) + (_e7877 * _e8045)) + (_e7901 * _e8051)) + (_e7925 * _e8057)));
                        model[(0u + 11u)] = bitcast<u32>(((((_e7859 * _e8039) + (_e7883 * _e8045)) + (_e7907 * _e8051)) + (_e7931 * _e8057)));
                        model[(0u + 12u)] = bitcast<u32>(((((_e7841 * _e8091) + (_e7865 * _e8097)) + (_e7889 * _e8103)) + (_e7913 * _e8109)));
                        model[(0u + 13u)] = bitcast<u32>(((((_e7847 * _e8091) + (_e7871 * _e8097)) + (_e7895 * _e8103)) + (_e7919 * _e8109)));
                        model[(0u + 14u)] = bitcast<u32>(((((_e7853 * _e8091) + (_e7877 * _e8097)) + (_e7901 * _e8103)) + (_e7925 * _e8109)));
                        model[(0u + 15u)] = bitcast<u32>(((((_e7859 * _e8091) + (_e7883 * _e8097)) + (_e7907 * _e8103)) + (_e7931 * _e8109)));
                    }
                    let _e8218 = model[(0u + 3u)];
                    let _e8221 = model[(0u + 2u)];
                    let _e8224 = model[(0u + 1u)];
                    let _e8227 = model[0u];
                    let _e8230 = model[(0u + 15u)];
                    let _e8233 = model[(0u + 14u)];
                    let _e8236 = model[(0u + 13u)];
                    let _e8239 = model[(0u + 12u)];
                    let _e8242 = model[(0u + 11u)];
                    let _e8245 = model[(0u + 10u)];
                    let _e8248 = model[(0u + 9u)];
                    let _e8251 = model[(0u + 8u)];
                    let _e8254 = model[(0u + 7u)];
                    let _e8257 = model[(0u + 6u)];
                    let _e8260 = model[(0u + 5u)];
                    let _e8263 = model[(0u + 4u)];
                    let _e8266 = ((_e7161 << 5u) + _e7157);
                    storage_0_5_[_e8266] = _e8227;
                    storage_0_5_[(_e8266 | 1u)] = _e8224;
                    storage_0_5_[(_e8266 | 2u)] = _e8221;
                    storage_0_5_[(_e8266 | 3u)] = _e8218;
                    storage_0_5_[(_e8266 | 4u)] = _e8263;
                    storage_0_5_[(_e8266 | 5u)] = _e8260;
                    storage_0_5_[(_e8266 | 6u)] = _e8257;
                    storage_0_5_[(_e8266 | 7u)] = _e8254;
                    storage_0_5_[(_e8266 | 8u)] = _e8251;
                    storage_0_5_[(_e8266 | 9u)] = _e8248;
                    storage_0_5_[(_e8266 | 10u)] = _e8245;
                    storage_0_5_[(_e8266 | 11u)] = _e8242;
                    storage_0_5_[(_e8266 | 12u)] = _e8239;
                    storage_0_5_[(_e8266 | 13u)] = _e8236;
                    storage_0_5_[(_e8266 | 14u)] = _e8233;
                    storage_0_5_[(_e8266 | 15u)] = _e8230;
                    let _e8330 = (_e7161 + 1u);
                    if (_e8330 == _e74) {
                        joint_u002e_sroa_u002e_0_1 = 0u;
                        break;
                    } else {
                        joint_u002e_sroa_u002e_0_2 = _e8330;
                        continue;
                    }
                }
                loop {
                    let _e8352 = joint_u002e_sroa_u002e_0_1;
                    let _e8355 = ((_e8352 << 5u) + _e7157);
                    let _e8358 = storage_0_5_[_e8355];
                    let _e8360 = (_e8355 | 1u);
                    let _e8363 = storage_0_5_[_e8360];
                    let _e8365 = (_e8355 | 2u);
                    let _e8368 = storage_0_5_[_e8365];
                    let _e8370 = (_e8355 | 3u);
                    let _e8373 = storage_0_5_[_e8370];
                    let _e8375 = (_e8355 | 4u);
                    let _e8378 = storage_0_5_[_e8375];
                    let _e8380 = (_e8355 | 5u);
                    let _e8383 = storage_0_5_[_e8380];
                    let _e8385 = (_e8355 | 6u);
                    let _e8388 = storage_0_5_[_e8385];
                    let _e8390 = (_e8355 | 7u);
                    let _e8393 = storage_0_5_[_e8390];
                    let _e8395 = (_e8355 | 8u);
                    let _e8398 = storage_0_5_[_e8395];
                    let _e8400 = (_e8355 | 9u);
                    let _e8403 = storage_0_5_[_e8400];
                    let _e8405 = (_e8355 | 10u);
                    let _e8408 = storage_0_5_[_e8405];
                    let _e8410 = (_e8355 | 11u);
                    let _e8413 = storage_0_5_[_e8410];
                    let _e8415 = (_e8355 | 12u);
                    let _e8418 = storage_0_5_[_e8415];
                    let _e8420 = (_e8355 | 13u);
                    let _e8423 = storage_0_5_[_e8420];
                    let _e8425 = (_e8355 | 14u);
                    let _e8428 = storage_0_5_[_e8425];
                    let _e8430 = (_e8355 | 15u);
                    let _e8433 = storage_0_5_[_e8430];
                    model1_[0u] = _e8358;
                    model1_[(0u + 1u)] = _e8363;
                    model1_[(0u + 2u)] = _e8368;
                    model1_[(0u + 3u)] = _e8373;
                    model1_[(0u + 4u)] = _e8378;
                    model1_[(0u + 5u)] = _e8383;
                    model1_[(0u + 6u)] = _e8388;
                    model1_[(0u + 7u)] = _e8393;
                    model1_[(0u + 8u)] = _e8398;
                    model1_[(0u + 9u)] = _e8403;
                    model1_[(0u + 10u)] = _e8408;
                    model1_[(0u + 11u)] = _e8413;
                    model1_[(0u + 12u)] = _e8418;
                    model1_[(0u + 13u)] = _e8423;
                    model1_[(0u + 14u)] = _e8428;
                    model1_[(0u + 15u)] = _e8433;
                    let _e8468 = ((_e8352 * 20u) + _e54);
                    let _e8473 = storage_0_2_[(_e8468 + 4u)];
                    let _e8478 = storage_0_2_[(_e8468 + 5u)];
                    let _e8483 = storage_0_2_[(_e8468 + 6u)];
                    let _e8488 = storage_0_2_[(_e8468 + 7u)];
                    let _e8493 = storage_0_2_[(_e8468 + 8u)];
                    let _e8498 = storage_0_2_[(_e8468 + 9u)];
                    let _e8503 = storage_0_2_[(_e8468 + 10u)];
                    let _e8508 = storage_0_2_[(_e8468 + 11u)];
                    let _e8513 = storage_0_2_[(_e8468 + 12u)];
                    let _e8518 = storage_0_2_[(_e8468 + 13u)];
                    let _e8523 = storage_0_2_[(_e8468 + 14u)];
                    let _e8528 = storage_0_2_[(_e8468 + 15u)];
                    let _e8533 = storage_0_2_[(_e8468 + 16u)];
                    let _e8538 = storage_0_2_[(_e8468 + 17u)];
                    let _e8543 = storage_0_2_[(_e8468 + 18u)];
                    let _e8548 = storage_0_2_[(_e8468 + 19u)];
                    inverse_bind[0u] = _e8473;
                    inverse_bind[(0u + 1u)] = _e8478;
                    inverse_bind[(0u + 2u)] = _e8483;
                    inverse_bind[(0u + 3u)] = _e8488;
                    inverse_bind[(0u + 4u)] = _e8493;
                    inverse_bind[(0u + 5u)] = _e8498;
                    inverse_bind[(0u + 6u)] = _e8503;
                    inverse_bind[(0u + 7u)] = _e8508;
                    inverse_bind[(0u + 8u)] = _e8513;
                    inverse_bind[(0u + 9u)] = _e8518;
                    inverse_bind[(0u + 10u)] = _e8523;
                    inverse_bind[(0u + 11u)] = _e8528;
                    inverse_bind[(0u + 12u)] = _e8533;
                    inverse_bind[(0u + 13u)] = _e8538;
                    inverse_bind[(0u + 14u)] = _e8543;
                    inverse_bind[(0u + 15u)] = _e8548;
                    let _e8583 = model1_[0u];
                    let _e8584 = bitcast<f32>(_e8583);
                    let _e8589 = model1_[(0u + 1u)];
                    let _e8590 = bitcast<f32>(_e8589);
                    let _e8595 = model1_[(0u + 2u)];
                    let _e8596 = bitcast<f32>(_e8595);
                    let _e8601 = model1_[(0u + 3u)];
                    let _e8602 = bitcast<f32>(_e8601);
                    let _e8607 = model1_[(0u + 4u)];
                    let _e8608 = bitcast<f32>(_e8607);
                    let _e8613 = model1_[(0u + 5u)];
                    let _e8614 = bitcast<f32>(_e8613);
                    let _e8619 = model1_[(0u + 6u)];
                    let _e8620 = bitcast<f32>(_e8619);
                    let _e8625 = model1_[(0u + 7u)];
                    let _e8626 = bitcast<f32>(_e8625);
                    let _e8631 = model1_[(0u + 8u)];
                    let _e8632 = bitcast<f32>(_e8631);
                    let _e8637 = model1_[(0u + 9u)];
                    let _e8638 = bitcast<f32>(_e8637);
                    let _e8643 = model1_[(0u + 10u)];
                    let _e8644 = bitcast<f32>(_e8643);
                    let _e8649 = model1_[(0u + 11u)];
                    let _e8650 = bitcast<f32>(_e8649);
                    let _e8655 = model1_[(0u + 12u)];
                    let _e8656 = bitcast<f32>(_e8655);
                    let _e8661 = model1_[(0u + 13u)];
                    let _e8662 = bitcast<f32>(_e8661);
                    let _e8667 = model1_[(0u + 14u)];
                    let _e8668 = bitcast<f32>(_e8667);
                    let _e8673 = model1_[(0u + 15u)];
                    let _e8674 = bitcast<f32>(_e8673);
                    let _e8677 = inverse_bind[0u];
                    let _e8678 = bitcast<f32>(_e8677);
                    let _e8684 = inverse_bind[(0u + 1u)];
                    let _e8685 = bitcast<f32>(_e8684);
                    let _e8692 = inverse_bind[(0u + 2u)];
                    let _e8693 = bitcast<f32>(_e8692);
                    let _e8700 = inverse_bind[(0u + 3u)];
                    let _e8701 = bitcast<f32>(_e8700);
                    let _e8729 = inverse_bind[(0u + 4u)];
                    let _e8730 = bitcast<f32>(_e8729);
                    let _e8735 = inverse_bind[(0u + 5u)];
                    let _e8736 = bitcast<f32>(_e8735);
                    let _e8741 = inverse_bind[(0u + 6u)];
                    let _e8742 = bitcast<f32>(_e8741);
                    let _e8747 = inverse_bind[(0u + 7u)];
                    let _e8748 = bitcast<f32>(_e8747);
                    let _e8781 = inverse_bind[(0u + 8u)];
                    let _e8782 = bitcast<f32>(_e8781);
                    let _e8787 = inverse_bind[(0u + 9u)];
                    let _e8788 = bitcast<f32>(_e8787);
                    let _e8793 = inverse_bind[(0u + 10u)];
                    let _e8794 = bitcast<f32>(_e8793);
                    let _e8799 = inverse_bind[(0u + 11u)];
                    let _e8800 = bitcast<f32>(_e8799);
                    let _e8833 = inverse_bind[(0u + 12u)];
                    let _e8834 = bitcast<f32>(_e8833);
                    let _e8839 = inverse_bind[(0u + 13u)];
                    let _e8840 = bitcast<f32>(_e8839);
                    let _e8845 = inverse_bind[(0u + 14u)];
                    let _e8846 = bitcast<f32>(_e8845);
                    let _e8851 = inverse_bind[(0u + 15u)];
                    let _e8852 = bitcast<f32>(_e8851);
                    skin[0u] = bitcast<u32>(((((_e8584 * _e8678) + (_e8608 * _e8685)) + (_e8632 * _e8693)) + (_e8656 * _e8701)));
                    skin[(0u + 1u)] = bitcast<u32>(((((_e8590 * _e8678) + (_e8614 * _e8685)) + (_e8638 * _e8693)) + (_e8662 * _e8701)));
                    skin[(0u + 2u)] = bitcast<u32>(((((_e8596 * _e8678) + (_e8620 * _e8685)) + (_e8644 * _e8693)) + (_e8668 * _e8701)));
                    skin[(0u + 3u)] = bitcast<u32>(((((_e8602 * _e8678) + (_e8626 * _e8685)) + (_e8650 * _e8693)) + (_e8674 * _e8701)));
                    skin[(0u + 4u)] = bitcast<u32>(((((_e8584 * _e8730) + (_e8608 * _e8736)) + (_e8632 * _e8742)) + (_e8656 * _e8748)));
                    skin[(0u + 5u)] = bitcast<u32>(((((_e8590 * _e8730) + (_e8614 * _e8736)) + (_e8638 * _e8742)) + (_e8662 * _e8748)));
                    skin[(0u + 6u)] = bitcast<u32>(((((_e8596 * _e8730) + (_e8620 * _e8736)) + (_e8644 * _e8742)) + (_e8668 * _e8748)));
                    skin[(0u + 7u)] = bitcast<u32>(((((_e8602 * _e8730) + (_e8626 * _e8736)) + (_e8650 * _e8742)) + (_e8674 * _e8748)));
                    skin[(0u + 8u)] = bitcast<u32>(((((_e8584 * _e8782) + (_e8608 * _e8788)) + (_e8632 * _e8794)) + (_e8656 * _e8800)));
                    skin[(0u + 9u)] = bitcast<u32>(((((_e8590 * _e8782) + (_e8614 * _e8788)) + (_e8638 * _e8794)) + (_e8662 * _e8800)));
                    skin[(0u + 10u)] = bitcast<u32>(((((_e8596 * _e8782) + (_e8620 * _e8788)) + (_e8644 * _e8794)) + (_e8668 * _e8800)));
                    skin[(0u + 11u)] = bitcast<u32>(((((_e8602 * _e8782) + (_e8626 * _e8788)) + (_e8650 * _e8794)) + (_e8674 * _e8800)));
                    skin[(0u + 12u)] = bitcast<u32>(((((_e8584 * _e8834) + (_e8608 * _e8840)) + (_e8632 * _e8846)) + (_e8656 * _e8852)));
                    skin[(0u + 13u)] = bitcast<u32>(((((_e8590 * _e8834) + (_e8614 * _e8840)) + (_e8638 * _e8846)) + (_e8662 * _e8852)));
                    skin[(0u + 14u)] = bitcast<u32>(((((_e8596 * _e8834) + (_e8620 * _e8840)) + (_e8644 * _e8846)) + (_e8668 * _e8852)));
                    skin[(0u + 15u)] = bitcast<u32>(((((_e8602 * _e8834) + (_e8626 * _e8840)) + (_e8650 * _e8846)) + (_e8674 * _e8852)));
                    let _e8961 = skin[(0u + 15u)];
                    let _e8964 = skin[(0u + 14u)];
                    let _e8967 = skin[(0u + 13u)];
                    let _e8970 = skin[(0u + 12u)];
                    let _e8973 = skin[(0u + 11u)];
                    let _e8976 = skin[(0u + 10u)];
                    let _e8979 = skin[(0u + 9u)];
                    let _e8982 = skin[(0u + 8u)];
                    let _e8985 = skin[(0u + 7u)];
                    let _e8988 = skin[(0u + 6u)];
                    let _e8991 = skin[(0u + 5u)];
                    let _e8994 = skin[(0u + 4u)];
                    let _e8997 = skin[(0u + 3u)];
                    let _e9000 = skin[(0u + 2u)];
                    let _e9003 = skin[(0u + 1u)];
                    let _e9006 = skin[0u];
                    storage_0_5_[_e8355] = _e9006;
                    storage_0_5_[_e8360] = _e9003;
                    storage_0_5_[_e8365] = _e9000;
                    storage_0_5_[_e8370] = _e8997;
                    storage_0_5_[_e8375] = _e8994;
                    storage_0_5_[_e8380] = _e8991;
                    storage_0_5_[_e8385] = _e8988;
                    storage_0_5_[_e8390] = _e8985;
                    storage_0_5_[_e8395] = _e8982;
                    storage_0_5_[_e8400] = _e8979;
                    storage_0_5_[_e8405] = _e8976;
                    storage_0_5_[_e8410] = _e8973;
                    storage_0_5_[_e8415] = _e8970;
                    storage_0_5_[_e8420] = _e8967;
                    storage_0_5_[_e8425] = _e8964;
                    storage_0_5_[_e8430] = _e8961;
                    let _e9041 = skin[0u];
                    let _e9042 = bitcast<f32>(_e9041);
                    let _e9047 = skin[(0u + 1u)];
                    let _e9048 = bitcast<f32>(_e9047);
                    let _e9053 = skin[(0u + 2u)];
                    let _e9054 = bitcast<f32>(_e9053);
                    let _e9059 = skin[(0u + 4u)];
                    let _e9060 = bitcast<f32>(_e9059);
                    let _e9065 = skin[(0u + 5u)];
                    let _e9066 = bitcast<f32>(_e9065);
                    let _e9071 = skin[(0u + 6u)];
                    let _e9072 = bitcast<f32>(_e9071);
                    let _e9077 = skin[(0u + 8u)];
                    let _e9078 = bitcast<f32>(_e9077);
                    let _e9083 = skin[(0u + 9u)];
                    let _e9084 = bitcast<f32>(_e9083);
                    let _e9089 = skin[(0u + 10u)];
                    let _e9090 = bitcast<f32>(_e9089);
                    let _e9105 = dot(vec3<f32>(cross(vec3<f32>(_e9042, _e9048, _e9054), vec3<f32>(_e9060, _e9066, _e9072)).x, cross(vec3<f32>(_e9042, _e9048, _e9054), vec3<f32>(_e9060, _e9066, _e9072)).y, cross(vec3<f32>(_e9042, _e9048, _e9054), vec3<f32>(_e9060, _e9066, _e9072)).z), vec3<f32>(_e9078, _e9084, _e9090));
                    let _e9118 = select((1f / _e9105), 0f, (!((abs(_e9105) <= 3.4028235e38f)) | !((abs(_e9105) >= 0.000000000001f))));
                    if (_e9118 == 0f) {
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
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e9042, _e9048, _e9054), vec3<f32>(_e9060, _e9066, _e9072)).z * _e9118);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e9042, _e9048, _e9054), vec3<f32>(_e9060, _e9066, _e9072)).y * _e9118);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e9042, _e9048, _e9054), vec3<f32>(_e9060, _e9066, _e9072)).x * _e9118);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_ = (_e9118 * cross(vec3<f32>(_e9078, _e9084, _e9090), vec3<f32>(_e9042, _e9048, _e9054)).z);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_ = (_e9118 * cross(vec3<f32>(_e9078, _e9084, _e9090), vec3<f32>(_e9042, _e9048, _e9054)).y);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_ = (_e9118 * cross(vec3<f32>(_e9078, _e9084, _e9090), vec3<f32>(_e9042, _e9048, _e9054)).x);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_ = (_e9118 * cross(vec3<f32>(_e9060, _e9066, _e9072), vec3<f32>(_e9078, _e9084, _e9090)).z);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e9060, _e9066, _e9072), vec3<f32>(_e9078, _e9084, _e9090)).y * _e9118);
                        _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e9060, _e9066, _e9072), vec3<f32>(_e9078, _e9084, _e9090)).x * _e9118);
                    }
                    let _e9182 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_;
                    let _e9184 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_;
                    let _e9186 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_;
                    let _e9188 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_;
                    let _e9190 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_;
                    let _e9192 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_;
                    let _e9194 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_;
                    let _e9196 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_;
                    let _e9198 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_;
                    _54_[0u] = bitcast<u32>(_e9198);
                    _54_[(0u + 1u)] = bitcast<u32>(_e9196);
                    _54_[(0u + 2u)] = bitcast<u32>(_e9194);
                    _54_[(0u + 3u)] = bitcast<u32>(0f);
                    _54_[(0u + 4u)] = bitcast<u32>(_e9192);
                    _54_[(0u + 5u)] = bitcast<u32>(_e9190);
                    _54_[(0u + 6u)] = bitcast<u32>(_e9188);
                    _54_[(0u + 7u)] = bitcast<u32>(0f);
                    _54_[(0u + 8u)] = bitcast<u32>(_e9186);
                    _54_[(0u + 9u)] = bitcast<u32>(_e9184);
                    _54_[(0u + 10u)] = bitcast<u32>(_e9182);
                    let _e9255 = (0u + 11u);
                    _54_[_e9255] = 0u;
                    _54_[(_e9255 + 1u)] = 0u;
                    _54_[(_e9255 + 2u)] = 0u;
                    _54_[(_e9255 + 3u)] = 0u;
                    _54_[(0u + 15u)] = bitcast<u32>(1f);
                    let _e9279 = _54_[(0u + 3u)];
                    let _e9282 = _54_[(0u + 2u)];
                    let _e9285 = _54_[(0u + 1u)];
                    let _e9288 = _54_[0u];
                    let _e9291 = _54_[(0u + 15u)];
                    let _e9294 = _54_[(0u + 14u)];
                    let _e9297 = _54_[(0u + 13u)];
                    let _e9300 = _54_[(0u + 12u)];
                    let _e9303 = _54_[(0u + 11u)];
                    let _e9306 = _54_[(0u + 10u)];
                    let _e9309 = _54_[(0u + 9u)];
                    let _e9312 = _54_[(0u + 8u)];
                    let _e9315 = _54_[(0u + 7u)];
                    let _e9318 = _54_[(0u + 6u)];
                    let _e9321 = _54_[(0u + 5u)];
                    let _e9324 = _54_[(0u + 4u)];
                    storage_0_5_[(_e8355 | 16u)] = _e9288;
                    storage_0_5_[(_e8355 | 17u)] = _e9285;
                    storage_0_5_[(_e8355 | 18u)] = _e9282;
                    storage_0_5_[(_e8355 | 19u)] = _e9279;
                    storage_0_5_[(_e8355 | 20u)] = _e9324;
                    storage_0_5_[(_e8355 | 21u)] = _e9321;
                    storage_0_5_[(_e8355 | 22u)] = _e9318;
                    storage_0_5_[(_e8355 | 23u)] = _e9315;
                    storage_0_5_[(_e8355 | 24u)] = _e9312;
                    storage_0_5_[(_e8355 | 25u)] = _e9309;
                    storage_0_5_[(_e8355 | 26u)] = _e9306;
                    storage_0_5_[(_e8355 | 27u)] = _e9303;
                    storage_0_5_[(_e8355 | 28u)] = _e9300;
                    storage_0_5_[(_e8355 | 29u)] = _e9297;
                    storage_0_5_[(_e8355 | 30u)] = _e9294;
                    storage_0_5_[(_e8355 | 31u)] = _e9291;
                    let _e9390 = (_e8352 + 1u);
                    if (_e9390 == _e74) {
                        break;
                    } else {
                        joint_u002e_sroa_u002e_0_1 = _e9390;
                        continue;
                    }
                }
            }
            let _e9394 = (_e7151 + 1u);
            if (_e9394 == _e6905) {
                break;
            } else {
                slot_index_u002e_sroa_u002e_0_ = _e9394;
                continue;
            }
        }
    }
    return;
}
