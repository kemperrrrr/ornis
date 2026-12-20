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
            joint_u002e_sroa_u002e_0_2 = _e329;
            continue;
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var _21_: array<u32, 16>;
    var _21_1: array<u32, 3>;
    var _23_: array<u32, 3>;
    var _29_: array<u32, 4>;
    var _33_: array<u32, 3>;
    var _34_: array<u32, 3>;
    var _42_: array<u32, 3>;
    var _43_: array<u32, 16>;
    var _43_1: array<u32, 4>;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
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
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_: f32;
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
    var aim: array<u32, 3>;
    var current: array<u32, 3>;
    var delta: array<u32, 4>;
    var index_u002e_sroa_u002e_0_u002e_023_: u32;
    var index_u002e_sroa_u002e_0_u002e_089_: u32;
    var inverse_bind: array<u32, 16>;
    var joint_u002e_sroa_u002e_0_: u32;
    var joint_u002e_sroa_u002e_0_1: u32;
    var joint_u002e_sroa_u002e_0_u002e_010_: u32;
    var local: array<u32, 16>;
    var local_1: array<u32, 4>;
    var mid_local: array<u32, 4>;
    var mid_value: array<u32, 4>;
    var model: array<u32, 16>;
    var model1_: array<u32, 16>;
    var out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_total_u002e_sroa_u002e_0_u002e_2_: f32;
    var out_u002e_total_u002e_sroa_u002e_4_u002e_2_: f32;
    var out_u002e_total_u002e_sroa_u002e_6_u002e_2_: f32;
    var out_u002e_weight_sum_u002e_sroa_u002e_0_u002e_2_: f32;
    var root_local: array<u32, 4>;
    var root_value: array<u32, 4>;
    var shift: array<u32, 3>;
    var skin: array<u32, 16>;
    var solved: array<u32, 4>;
    var solved_mid: array<u32, 4>;
    var solved_root: array<u32, 4>;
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
    var w_u002e_sroa_u002e_0_u002e_0_1: f32;
    var weight_sum_u002e_sroa_u002e_0_u002e_090_: f32;
    var weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var weight_sum_u002e_sroa_u002e_0_u002e_2_: f32;
    var x_u002e_sroa_u002e_0_u002e_0_: f32;
    var x_u002e_sroa_u002e_0_u002e_0_1: f32;
    var y_u002e_sroa_u002e_0_u002e_0_: f32;
    var y_u002e_sroa_u002e_0_u002e_0_1: f32;
    var z_u002e_sroa_u002e_0_u002e_0_: f32;
    var z_u002e_sroa_u002e_0_u002e_0_1: f32;

    if (global_invocation_id.x < (arrayLength((&storage_0_0_)) >> 5u)) {
    } else {
        return;
    }
    let _e40 = (global_invocation_id.x << 5u);
    let _e45 = storage_0_0_[(_e40 | 16u)];
    let _e50 = storage_0_0_[(_e40 | 17u)];
    let _e55 = storage_0_0_[(_e40 | 18u)];
    let _e60 = storage_0_0_[(_e40 | 19u)];
    let _e65 = storage_0_0_[(_e40 | 20u)];
    let _e70 = storage_0_0_[(_e40 | 21u)];
    let _e75 = storage_0_0_[(_e40 | 22u)];
    let _e77 = (_e75 << 12u);
    let _e79 = (_e70 == 0u);
    if _e79 {
    } else {
        joint_u002e_sroa_u002e_0_u002e_010_ = 0u;
        loop {
            let _e83 = joint_u002e_sroa_u002e_0_u002e_010_;
            let _e86 = ((_e83 * 36u) + _e55);
            let _e89 = ((_e83 * 12u) + _e45);
            let _e92 = storage_0_1_[_e89];
            storage_0_4_[_e86] = _e92;
            let _e101 = storage_0_1_[(_e89 + 1u)];
            storage_0_4_[(_e86 + 1u)] = _e101;
            let _e110 = storage_0_1_[(_e89 + 2u)];
            storage_0_4_[(_e86 + 2u)] = _e110;
            let _e119 = storage_0_1_[(_e89 + 3u)];
            storage_0_4_[(_e86 + 3u)] = _e119;
            let _e128 = storage_0_1_[(_e89 + 4u)];
            storage_0_4_[(_e86 + 4u)] = _e128;
            let _e137 = storage_0_1_[(_e89 + 5u)];
            storage_0_4_[(_e86 + 5u)] = _e137;
            let _e146 = storage_0_1_[(_e89 + 6u)];
            storage_0_4_[(_e86 + 6u)] = _e146;
            let _e155 = storage_0_1_[(_e89 + 7u)];
            storage_0_4_[(_e86 + 7u)] = _e155;
            let _e164 = storage_0_1_[(_e89 + 8u)];
            storage_0_4_[(_e86 + 8u)] = _e164;
            let _e173 = storage_0_1_[(_e89 + 9u)];
            storage_0_4_[(_e86 + 9u)] = _e173;
            let _e182 = storage_0_1_[(_e89 + 10u)];
            storage_0_4_[(_e86 + 10u)] = _e182;
            let _e191 = storage_0_1_[(_e89 + 11u)];
            storage_0_4_[(_e86 + 11u)] = _e191;
            let _e195 = (_e83 + 1u);
            if (_e195 == _e70) {
                break;
            } else {
                joint_u002e_sroa_u002e_0_u002e_010_ = _e195;
                continue;
            }
        }
    }
    let _e202 = storage_0_0_[(_e40 | 24u)];
    if (_e202 == 0u) {
    } else {
        let _e209 = storage_0_0_[(_e40 | 23u)];
        let _e214 = storage_0_0_[(_e40 | 25u)];
        let _e215 = bitcast<f32>(_e214);
        if ((_e209 >= _e70) | (_e215 <= 0f)) {
        } else {
            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e55, _e50, _e70);
            if (_e65 == 0u) {
                total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = 0f;
                total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa = 0f;
                total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
            } else {
                let _e236 = ((_e70 * 36u) + _e55);
                weight_sum_u002e_sroa_u002e_0_u002e_090_ = 0f;
                index_u002e_sroa_u002e_0_u002e_089_ = 0u;
                total_u002e_sroa_u002e_0_u002e_088_ = 0f;
                total_u002e_sroa_u002e_4_u002e_087_ = 0f;
                total_u002e_sroa_u002e_6_u002e_086_ = 0f;
                loop {
                    let _e252 = weight_sum_u002e_sroa_u002e_0_u002e_090_;
                    let _e254 = index_u002e_sroa_u002e_0_u002e_089_;
                    let _e256 = total_u002e_sroa_u002e_0_u002e_088_;
                    let _e258 = total_u002e_sroa_u002e_4_u002e_087_;
                    let _e260 = total_u002e_sroa_u002e_6_u002e_086_;
                    let _e263 = ((_e254 << 4u) + _e60);
                    let _e266 = storage_0_3_[_e263];
                    if (_e266 == 0u) {
                        let _e273 = storage_0_3_[(_e263 + 12u)];
                        let _e274 = bitcast<f32>(_e273);
                        if !((_e274 <= 0f)) {
                            let _e282 = storage_0_3_[(_e263 + 1u)];
                            let _e287 = storage_0_3_[(_e263 + 2u)];
                            let _e292 = storage_0_3_[(_e263 + 3u)];
                            triple[0u] = _e282;
                            triple[(0u + 1u)] = _e287;
                            triple[(0u + 2u)] = _e292;
                            let _e300 = (_e263 + 4u);
                            let _e303 = storage_0_3_[_e300];
                            let _e305 = (_e263 + 5u);
                            let _e308 = storage_0_3_[_e305];
                            let _e310 = (_e263 + 6u);
                            let _e313 = storage_0_3_[_e310];
                            _23_[0u] = _e303;
                            _23_[(0u + 1u)] = _e308;
                            _23_[(0u + 2u)] = _e313;
                            let _e336 = triple[0u];
                            let _e341 = triple[(0u + 1u)];
                            let _e346 = triple[(0u + 2u)];
                            if (((_e336 >= _e70) | (_e341 >= _e70)) | (_e346 >= _e70)) {
                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                            } else {
                                let _e356 = _23_[0u];
                                let _e357 = bitcast<f32>(_e356);
                                if !((abs(_e357) <= 3.4028235e38f)) {
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                } else {
                                    let _e368 = _23_[(0u + 1u)];
                                    let _e369 = bitcast<f32>(_e368);
                                    if !((abs(_e369) <= 3.4028235e38f)) {
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                    } else {
                                        let _e380 = _23_[(0u + 2u)];
                                        let _e381 = bitcast<f32>(_e380);
                                        if ((_e274 <= 0f) | !((abs(_e381) <= 3.4028235e38f))) {
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                        } else {
                                            let _e396 = storage_0_2_[((_e346 * 20u) + _e50)];
                                            if (_e396 < _e70) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_ = 0u;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_ = 0u;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_cursor_u002e_sroa_u002e_0_ = _e396;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_step_u002e_sroa_u002e_0_ = 0u;
                                                loop {
                                                    let _e406 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_;
                                                    let _e408 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_;
                                                    let _e410 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_cursor_u002e_sroa_u002e_0_;
                                                    let _e412 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_step_u002e_sroa_u002e_0_;
                                                    let _e414 = (_e410 == _e336);
                                                    if (_e410 == _e341) {
                                                        if _e414 {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e408;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                        }
                                                    } else {
                                                        if _e414 {
                                                            if (_e406 == 1u) {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e408;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 0u;
                                                            }
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e408;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = _e406;
                                                        }
                                                    }
                                                    let _e434 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e434;
                                                    let _e437 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_;
                                                    let _e443 = storage_0_2_[((_e410 * 20u) + _e50)];
                                                    let _e445 = (_e412 + 1u);
                                                    if ((_e445 < _e70) & (_e443 < _e70)) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_mid_u002e_sroa_u002e_0_ = _e437;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_ = _e434;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_cursor_u002e_sroa_u002e_0_ = _e443;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_step_u002e_sroa_u002e_0_ = _e445;
                                                        continue;
                                                    } else {
                                                        break;
                                                    }
                                                }
                                                let _e462 = out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                                if (_e462 == 0u) {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                } else {
                                                    let _e469 = ((_e336 * 36u) + _e55);
                                                    let _e474 = storage_0_4_[(_e469 + 12u)];
                                                    let _e475 = bitcast<f32>(_e474);
                                                    let _e480 = storage_0_4_[(_e469 + 13u)];
                                                    let _e481 = bitcast<f32>(_e480);
                                                    let _e486 = storage_0_4_[(_e469 + 14u)];
                                                    let _e487 = bitcast<f32>(_e486);
                                                    let _e490 = ((_e341 * 36u) + _e55);
                                                    let _e492 = (_e490 + 12u);
                                                    let _e495 = storage_0_4_[_e492];
                                                    let _e498 = (_e490 + 13u);
                                                    let _e501 = storage_0_4_[_e498];
                                                    let _e504 = (_e490 + 14u);
                                                    let _e507 = storage_0_4_[_e504];
                                                    let _e509 = (bitcast<f32>(_e495) - _e475);
                                                    let _e510 = (bitcast<f32>(_e501) - _e481);
                                                    let _e511 = (bitcast<f32>(_e507) - _e487);
                                                    let _e514 = ((_e346 * 36u) + _e55);
                                                    let _e519 = storage_0_4_[(_e514 + 12u)];
                                                    let _e525 = storage_0_4_[(_e514 + 13u)];
                                                    let _e531 = storage_0_4_[(_e514 + 14u)];
                                                    let _e535 = storage_0_4_[_e492];
                                                    let _e539 = storage_0_4_[_e498];
                                                    let _e543 = storage_0_4_[_e504];
                                                    let _e545 = (bitcast<f32>(_e519) - bitcast<f32>(_e535));
                                                    let _e546 = (bitcast<f32>(_e525) - bitcast<f32>(_e539));
                                                    let _e547 = (bitcast<f32>(_e531) - bitcast<f32>(_e543));
                                                    let _e549 = length(vec3<f32>(_e509, _e510, _e511));
                                                    let _e551 = length(vec3<f32>(_e545, _e546, _e547));
                                                    if ((_e549 <= 0.000001f) | (_e551 <= 0.000001f)) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                                    } else {
                                                        let _e559 = (_e357 - _e475);
                                                        let _e560 = (_e369 - _e481);
                                                        let _e561 = (_e381 - _e487);
                                                        let _e563 = length(vec3<f32>(_e559, _e560, _e561));
                                                        if !((_e563 <= 0.000001f)) {
                                                            let _e568 = (1f / _e563);
                                                            let _e569 = (_e559 * _e568);
                                                            let _e570 = (_e560 * _e568);
                                                            let _e571 = (_e561 * _e568);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[0u] = bitcast<u32>(_e509);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[(0u + 1u)] = bitcast<u32>(_e510);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[(0u + 2u)] = bitcast<u32>(_e511);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[0u] = bitcast<u32>(_e545);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[(0u + 1u)] = bitcast<u32>(_e546);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[(0u + 2u)] = bitcast<u32>(_e547);
                                                            let _e600 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[0u];
                                                            let _e601 = bitcast<f32>(_e600);
                                                            let _e606 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[(0u + 1u)];
                                                            let _e607 = bitcast<f32>(_e606);
                                                            let _e612 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_2_[(0u + 2u)];
                                                            let _e613 = bitcast<f32>(_e612);
                                                            let _e616 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[0u];
                                                            let _e617 = bitcast<f32>(_e616);
                                                            let _e622 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[(0u + 1u)];
                                                            let _e623 = bitcast<f32>(_e622);
                                                            let _e628 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_1_[(0u + 2u)];
                                                            let _e629 = bitcast<f32>(_e628);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[0u] = bitcast<u32>(cross(vec3<f32>(_e601, _e607, _e613), vec3<f32>(_e617, _e623, _e629)).x);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e601, _e607, _e613), vec3<f32>(_e617, _e623, _e629)).y);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e601, _e607, _e613), vec3<f32>(_e617, _e623, _e629)).z);
                                                            let _e655 = (_e549 * _e551);
                                                            let _e658 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[0u];
                                                            let _e665 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[(0u + 1u)];
                                                            let _e672 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_55_[(0u + 2u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[0u] = bitcast<u32>((bitcast<f32>(_e658) / _e655));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[(0u + 1u)] = bitcast<u32>((bitcast<f32>(_e665) / _e655));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[(0u + 2u)] = bitcast<u32>((bitcast<f32>(_e672) / _e655));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[0u] = bitcast<u32>(_e569);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[(0u + 1u)] = bitcast<u32>(_e570);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[(0u + 2u)] = bitcast<u32>(_e571);
                                                            let _e703 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[0u];
                                                            let _e704 = bitcast<f32>(_e703);
                                                            let _e709 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[(0u + 1u)];
                                                            let _e710 = bitcast<f32>(_e709);
                                                            let _e715 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_8[(0u + 2u)];
                                                            let _e716 = bitcast<f32>(_e715);
                                                            let _e719 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[0u];
                                                            let _e720 = bitcast<f32>(_e719);
                                                            let _e725 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[(0u + 1u)];
                                                            let _e726 = bitcast<f32>(_e725);
                                                            let _e731 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_54_[(0u + 2u)];
                                                            let _e732 = bitcast<f32>(_e731);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u] = bitcast<u32>(cross(vec3<f32>(_e704, _e710, _e716), vec3<f32>(_e720, _e726, _e732)).x);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e704, _e710, _e716), vec3<f32>(_e720, _e726, _e732)).y);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e704, _e710, _e716), vec3<f32>(_e720, _e726, _e732)).z);
                                                            let _e758 = (_e509 / _e549);
                                                            let _e759 = (_e510 / _e549);
                                                            let _e760 = (_e511 / _e549);
                                                            let _e763 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u];
                                                            let _e764 = bitcast<f32>(_e763);
                                                            let _e766 = (0u + 1u);
                                                            let _e769 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e766];
                                                            let _e770 = bitcast<f32>(_e769);
                                                            let _e772 = (0u + 2u);
                                                            let _e775 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e772];
                                                            let _e776 = bitcast<f32>(_e775);
                                                            if !((dot(vec3<f32>(_e764, _e770, _e776), vec3<f32>(_e764, _e770, _e776)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e785 = dot(vec3<f32>(_e758, _e759, _e760), vec3<f32>(_e569, _e570, _e571));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u] = bitcast<u32>((_e758 - (_e569 * _e785)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e766] = bitcast<u32>((_e759 - (_e570 * _e785)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e772] = bitcast<u32>((_e760 - (_e571 * _e785)));
                                                            }
                                                            let _e801 = (_e545 / _e551);
                                                            let _e802 = (_e546 / _e551);
                                                            let _e803 = (_e547 / _e551);
                                                            let _e806 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u];
                                                            let _e807 = bitcast<f32>(_e806);
                                                            let _e810 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e766];
                                                            let _e811 = bitcast<f32>(_e810);
                                                            let _e814 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e772];
                                                            let _e815 = bitcast<f32>(_e814);
                                                            if !((dot(vec3<f32>(_e807, _e811, _e815), vec3<f32>(_e807, _e811, _e815)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e824 = dot(vec3<f32>(_e801, _e802, _e803), vec3<f32>(_e569, _e570, _e571));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u] = bitcast<u32>((_e801 - (_e569 * _e824)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e766] = bitcast<u32>((_e802 - (_e570 * _e824)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e772] = bitcast<u32>((_e803 - (_e571 * _e824)));
                                                            }
                                                            let _e842 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u];
                                                            let _e843 = bitcast<f32>(_e842);
                                                            let _e846 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e766];
                                                            let _e847 = bitcast<f32>(_e846);
                                                            let _e850 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e772];
                                                            let _e851 = bitcast<f32>(_e850);
                                                            if !((dot(vec3<f32>(_e843, _e847, _e851), vec3<f32>(_e843, _e847, _e851)) <= 0.000000000001f)) {
                                                            } else {
                                                                let _e866 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e571) & 2147483648u)));
                                                                let _e869 = (-1f / (_e571 + _e866));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u] = bitcast<u32>(((_e569 * _e570) * _e869));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e766] = bitcast<u32>((_e866 + ((_e570 * _e570) * _e869)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e772] = bitcast<u32>(-(_e570));
                                                            }
                                                            let _e887 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[0u];
                                                            let _e888 = bitcast<f32>(_e887);
                                                            let _e891 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e766];
                                                            let _e892 = bitcast<f32>(_e891);
                                                            let _e895 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_side[_e772];
                                                            let _e896 = bitcast<f32>(_e895);
                                                            let _e900 = (1f / length(vec3<f32>(_e888, _e892, _e896)));
                                                            let _e904 = (_e549 - _e551);
                                                            let _e910 = (select(_e904, -(_e904), (_e904 < 0f)) + 0.000001f);
                                                            let _e913 = ((_e549 + _e551) + -0.000001f);
                                                            let _e916 = clamp(_e563, _e910, select(_e910, _e913, (_e913 > _e910)));
                                                            let _e929 = acos(clamp(((((_e549 * _e549) + (_e916 * _e916)) - (_e551 * _e551)) / ((_e549 * 2f) * _e916)), -1f, 1f));
                                                            let _e930 = sin(_e929);
                                                            let _e931 = cos(_e929);
                                                            let _e938 = (((_e888 * _e900) * _e930) + (_e569 * _e931));
                                                            let _e939 = (((_e892 * _e900) * _e930) + (_e570 * _e931));
                                                            let _e940 = (((_e896 * _e900) * _e930) + (_e571 * _e931));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[0u] = bitcast<u32>(_e938);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[(0u + 1u)] = bitcast<u32>(_e939);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[(0u + 2u)] = bitcast<u32>(_e940);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[0u] = bitcast<u32>(((_e569 * _e916) - (_e549 * _e938)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[(0u + 1u)] = bitcast<u32>(((_e570 * _e916) - (_e549 * _e939)));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[(0u + 2u)] = bitcast<u32>(((_e571 * _e916) - (_e549 * _e940)));
                                                            let _e978 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[0u];
                                                            let _e979 = bitcast<f32>(_e978);
                                                            let _e984 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[(0u + 1u)];
                                                            let _e985 = bitcast<f32>(_e984);
                                                            let _e990 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_100_[(0u + 2u)];
                                                            let _e991 = bitcast<f32>(_e990);
                                                            let _e993 = length(vec3<f32>(_e979, _e985, _e991));
                                                            if (_e993 > 0f) {
                                                                if !((abs(_e993) <= 3.4028235e38f)) {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u] = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)] = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)] = 0u;
                                                                } else {
                                                                    let _e1012 = (1f / _e993);
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u] = bitcast<u32>((_e979 * _e1012));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)] = bitcast<u32>((_e985 * _e1012));
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)] = bitcast<u32>((_e991 * _e1012));
                                                                }
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u] = 0u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)] = 0u;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)] = 0u;
                                                            }
                                                            let _e1042 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u];
                                                            let _e1050 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)];
                                                            let _e1060 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)];
                                                            if select(false, (bitcast<f32>(_e1060) == 0f), select(false, (bitcast<f32>(_e1050) == 0f), (bitcast<f32>(_e1042) == 0f))) {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 0u;
                                                            } else {
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[0u] = bitcast<u32>(_e758);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[(0u + 1u)] = bitcast<u32>(_e759);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[(0u + 2u)] = bitcast<u32>(_e760);
                                                                let _e1083 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[0u];
                                                                let _e1084 = bitcast<f32>(_e1083);
                                                                let _e1089 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[(0u + 1u)];
                                                                let _e1090 = bitcast<f32>(_e1089);
                                                                let _e1095 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_106_[(0u + 2u)];
                                                                let _e1096 = bitcast<f32>(_e1095);
                                                                let _e1099 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[0u];
                                                                let _e1100 = bitcast<f32>(_e1099);
                                                                let _e1105 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[(0u + 1u)];
                                                                let _e1106 = bitcast<f32>(_e1105);
                                                                let _e1111 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_u_desired[(0u + 2u)];
                                                                let _e1112 = bitcast<f32>(_e1111);
                                                                let _e1115 = dot(vec3<f32>(_e1084, _e1090, _e1096), vec3<f32>(_e1100, _e1106, _e1112));
                                                                if (_e1115 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e1115 < -0.99999976f) {
                                                                        let _e1150 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1096) & 2147483648u)));
                                                                        let _e1153 = (-1f / (_e1096 + _e1150));
                                                                        let _e1161 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e1161 * -(_e1090));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e1150 + ((_e1090 * _e1090) * _e1153)) * _e1161);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e1084 * _e1090) * _e1153) * _e1161);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e1115 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1084, _e1090, _e1096), vec3<f32>(_e1100, _e1106, _e1112)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1084, _e1090, _e1096), vec3<f32>(_e1100, _e1106, _e1112)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1084, _e1090, _e1096), vec3<f32>(_e1100, _e1106, _e1112)).x;
                                                                    }
                                                                }
                                                                let _e1176 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1178 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1180 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1182 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_6_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1192 = (1f / sqrt(((_e1176 * _e1176) + ((_e1178 * _e1178) + ((_e1180 * _e1180) + (_e1182 * _e1182))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[0u] = bitcast<u32>((_e1182 * _e1192));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 1u)] = bitcast<u32>((_e1180 * _e1192));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 2u)] = bitcast<u32>((_e1178 * _e1192));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 3u)] = bitcast<u32>((_e1176 * _e1192));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[0u] = bitcast<u32>(_e801);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[(0u + 1u)] = bitcast<u32>(_e802);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[(0u + 2u)] = bitcast<u32>(_e803);
                                                                let _e1232 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 3u)];
                                                                let _e1233 = bitcast<f32>(_e1232);
                                                                let _e1236 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[0u];
                                                                let _e1237 = bitcast<f32>(_e1236);
                                                                let _e1242 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 1u)];
                                                                let _e1243 = bitcast<f32>(_e1242);
                                                                let _e1248 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 2u)];
                                                                let _e1249 = bitcast<f32>(_e1248);
                                                                let _e1254 = ((_e1233 * _e1233) - dot(vec3<f32>(_e1237, _e1243, _e1249), vec3<f32>(_e1237, _e1243, _e1249)));
                                                                let _e1257 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[0u];
                                                                let _e1258 = bitcast<f32>(_e1257);
                                                                let _e1263 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[(0u + 1u)];
                                                                let _e1264 = bitcast<f32>(_e1263);
                                                                let _e1269 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_109_[(0u + 2u)];
                                                                let _e1270 = bitcast<f32>(_e1269);
                                                                let _e1278 = (dot(vec3<f32>(_e1258, _e1264, _e1270), vec3<f32>(_e1237, _e1243, _e1249)) * 2f);
                                                                let _e1298 = (_e1233 * 2f);
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[0u] = bitcast<u32>(((_e1298 * cross(vec3<f32>(_e1237, _e1243, _e1249), vec3<f32>(_e1258, _e1264, _e1270)).x) + ((_e1254 * _e1258) + (_e1237 * _e1278))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[(0u + 1u)] = bitcast<u32>((((_e1254 * _e1264) + (_e1243 * _e1278)) + (_e1298 * cross(vec3<f32>(_e1237, _e1243, _e1249), vec3<f32>(_e1258, _e1264, _e1270)).y)));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[(0u + 2u)] = bitcast<u32>((((_e1254 * _e1270) + (_e1249 * _e1278)) + (_e1298 * cross(vec3<f32>(_e1237, _e1243, _e1249), vec3<f32>(_e1258, _e1264, _e1270)).z)));
                                                                let _e1320 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[0u];
                                                                let _e1321 = bitcast<f32>(_e1320);
                                                                let _e1326 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[(0u + 1u)];
                                                                let _e1327 = bitcast<f32>(_e1326);
                                                                let _e1332 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_108_[(0u + 2u)];
                                                                let _e1333 = bitcast<f32>(_e1332);
                                                                let _e1336 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[0u];
                                                                let _e1337 = bitcast<f32>(_e1336);
                                                                let _e1342 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 1u)];
                                                                let _e1343 = bitcast<f32>(_e1342);
                                                                let _e1348 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_v_desired[(0u + 2u)];
                                                                let _e1349 = bitcast<f32>(_e1348);
                                                                let _e1352 = dot(vec3<f32>(_e1321, _e1327, _e1333), vec3<f32>(_e1337, _e1343, _e1349));
                                                                if (_e1352 > 0.99999976f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                } else {
                                                                    if (_e1352 < -0.99999976f) {
                                                                        let _e1387 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e1333) & 2147483648u)));
                                                                        let _e1390 = (-1f / (_e1333 + _e1387));
                                                                        let _e1398 = sin(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e1398 * -(_e1327));
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e1387 + ((_e1327 * _e1327) * _e1390)) * _e1398);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e1321 * _e1327) * _e1390) * _e1398);
                                                                    } else {
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e1352 + 1f);
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1321, _e1327, _e1333), vec3<f32>(_e1337, _e1343, _e1349)).z;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1321, _e1327, _e1333), vec3<f32>(_e1337, _e1343, _e1349)).y;
                                                                        _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e1321, _e1327, _e1333), vec3<f32>(_e1337, _e1343, _e1349)).x;
                                                                    }
                                                                }
                                                                let _e1413 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1415 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1417 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1419 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1429 = (1f / sqrt(((_e1413 * _e1413) + ((_e1415 * _e1415) + ((_e1417 * _e1417) + (_e1419 * _e1419))))));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[0u] = bitcast<u32>((_e1419 * _e1429));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 1u)] = bitcast<u32>((_e1417 * _e1429));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 2u)] = bitcast<u32>((_e1415 * _e1429));
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 3u)] = bitcast<u32>((_e1413 * _e1429));
                                                                let _e1456 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[0u];
                                                                storage_0_4_[(_e236 + 8u)] = _e1456;
                                                                let _e1465 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 1u)];
                                                                storage_0_4_[(_e236 + 9u)] = _e1465;
                                                                let _e1474 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 2u)];
                                                                storage_0_4_[(_e236 + 10u)] = _e1474;
                                                                let _e1483 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_root[(0u + 3u)];
                                                                storage_0_4_[(_e236 + 11u)] = _e1483;
                                                                let _e1490 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[0u];
                                                                storage_0_4_[(_e236 + 12u)] = _e1490;
                                                                let _e1499 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 1u)];
                                                                storage_0_4_[(_e236 + 13u)] = _e1499;
                                                                let _e1508 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 2u)];
                                                                storage_0_4_[(_e236 + 14u)] = _e1508;
                                                                let _e1517 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_delta_mid[(0u + 3u)];
                                                                storage_0_4_[(_e236 + 15u)] = _e1517;
                                                                let _e1525 = storage_0_2_[((_e336 * 20u) + _e50)];
                                                                if (_e1525 < _e336) {
                                                                    let _e1529 = ((_e1525 * 36u) + _e55);
                                                                    let _e1534 = storage_0_4_[(_e1529 + 16u)];
                                                                    let _e1539 = storage_0_4_[(_e1529 + 17u)];
                                                                    let _e1544 = storage_0_4_[(_e1529 + 18u)];
                                                                    let _e1549 = storage_0_4_[(_e1529 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_4 = _e1549;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_5 = _e1544;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_6 = _e1539;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_7 = _e1534;
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_4 = 1065353216u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_5 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_6 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_7 = 0u;
                                                                }
                                                                let _e1563 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_4;
                                                                let _e1565 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_5;
                                                                let _e1567 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_6;
                                                                let _e1569 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_7;
                                                                storage_0_4_[_e236] = _e1569;
                                                                storage_0_4_[(_e236 + 1u)] = _e1567;
                                                                storage_0_4_[(_e236 + 2u)] = _e1565;
                                                                storage_0_4_[(_e236 + 3u)] = _e1563;
                                                                let _e1591 = storage_0_2_[((_e341 * 20u) + _e50)];
                                                                if (_e1591 < _e341) {
                                                                    let _e1595 = ((_e1591 * 36u) + _e55);
                                                                    let _e1600 = storage_0_4_[(_e1595 + 16u)];
                                                                    let _e1605 = storage_0_4_[(_e1595 + 17u)];
                                                                    let _e1610 = storage_0_4_[(_e1595 + 18u)];
                                                                    let _e1615 = storage_0_4_[(_e1595 + 19u)];
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_ = _e1615;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_1 = _e1610;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_2 = _e1605;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_3 = _e1600;
                                                                } else {
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_ = 1065353216u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_1 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_2 = 0u;
                                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_3 = 0u;
                                                                }
                                                                let _e1629 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_;
                                                                let _e1631 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_1;
                                                                let _e1633 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_2;
                                                                let _e1635 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_3;
                                                                storage_0_4_[(_e236 + 4u)] = _e1635;
                                                                storage_0_4_[(_e236 + 5u)] = _e1633;
                                                                storage_0_4_[(_e236 + 6u)] = _e1631;
                                                                storage_0_4_[(_e236 + 7u)] = _e1629;
                                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                            }
                                                            let _e1653 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e1653;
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
                            let _e1660 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_ret[0u] = _e1660;
                            let _e1665 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_20_u002e_ret[0u];
                            if (_e1665 == 0u) {
                                total_u002e_sroa_u002e_6_u002e_2_ = _e260;
                                total_u002e_sroa_u002e_4_u002e_2_ = _e258;
                                total_u002e_sroa_u002e_0_u002e_2_ = _e256;
                                weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e252;
                            } else {
                                let _e1674 = ((_e287 * 36u) + _e55);
                                let _e1676 = (_e1674 + 12u);
                                let _e1679 = storage_0_4_[_e1676];
                                let _e1682 = (_e1674 + 13u);
                                let _e1685 = storage_0_4_[_e1682];
                                let _e1688 = (_e1674 + 14u);
                                let _e1691 = storage_0_4_[_e1688];
                                let _e1695 = ((_e282 * 36u) + _e55);
                                let _e1697 = (_e1695 + 12u);
                                let _e1700 = storage_0_4_[_e1697];
                                let _e1703 = (_e1695 + 13u);
                                let _e1706 = storage_0_4_[_e1703];
                                let _e1709 = (_e1695 + 14u);
                                let _e1712 = storage_0_4_[_e1709];
                                let _e1721 = ((_e292 * 36u) + _e55);
                                let _e1726 = storage_0_4_[(_e1721 + 12u)];
                                let _e1732 = storage_0_4_[(_e1721 + 13u)];
                                let _e1738 = storage_0_4_[(_e1721 + 14u)];
                                let _e1742 = storage_0_4_[_e1676];
                                let _e1746 = storage_0_4_[_e1682];
                                let _e1750 = storage_0_4_[_e1688];
                                let _e1757 = (length(vec3<f32>((bitcast<f32>(_e1679) - bitcast<f32>(_e1700)), (bitcast<f32>(_e1685) - bitcast<f32>(_e1706)), (bitcast<f32>(_e1691) - bitcast<f32>(_e1712)))) + length(vec3<f32>((bitcast<f32>(_e1726) - bitcast<f32>(_e1742)), (bitcast<f32>(_e1732) - bitcast<f32>(_e1746)), (bitcast<f32>(_e1738) - bitcast<f32>(_e1750)))));
                                let _e1760 = storage_0_3_[_e300];
                                let _e1764 = storage_0_3_[_e305];
                                let _e1768 = storage_0_3_[_e310];
                                let _e1772 = storage_0_4_[_e1697];
                                let _e1776 = storage_0_4_[_e1703];
                                let _e1780 = storage_0_4_[_e1709];
                                let _e1782 = (bitcast<f32>(_e1760) - bitcast<f32>(_e1772));
                                let _e1783 = (bitcast<f32>(_e1764) - bitcast<f32>(_e1776));
                                let _e1784 = (bitcast<f32>(_e1768) - bitcast<f32>(_e1780));
                                let _e1786 = length(vec3<f32>(_e1782, _e1783, _e1784));
                                if ((_e1757 <= 0f) | (_e1786 <= 0f)) {
                                    total_u002e_sroa_u002e_6_u002e_2_ = _e260;
                                    total_u002e_sroa_u002e_4_u002e_2_ = _e258;
                                    total_u002e_sroa_u002e_0_u002e_2_ = _e256;
                                    weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e252;
                                } else {
                                    let _e1799 = (_e1786 - _e1757);
                                    let _e1804 = (select(0f, _e1799, (_e1799 > 0f)) * _e274);
                                    total_u002e_sroa_u002e_6_u002e_2_ = (_e260 + ((_e1784 / _e1786) * _e1804));
                                    total_u002e_sroa_u002e_4_u002e_2_ = (_e258 + ((_e1783 / _e1786) * _e1804));
                                    total_u002e_sroa_u002e_0_u002e_2_ = (_e256 + ((_e1782 / _e1786) * _e1804));
                                    weight_sum_u002e_sroa_u002e_0_u002e_2_ = (_e252 + _e274);
                                }
                            }
                        } else {
                            total_u002e_sroa_u002e_6_u002e_2_ = _e260;
                            total_u002e_sroa_u002e_4_u002e_2_ = _e258;
                            total_u002e_sroa_u002e_0_u002e_2_ = _e256;
                            weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e252;
                        }
                    } else {
                        total_u002e_sroa_u002e_6_u002e_2_ = _e260;
                        total_u002e_sroa_u002e_4_u002e_2_ = _e258;
                        total_u002e_sroa_u002e_0_u002e_2_ = _e256;
                        weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e252;
                    }
                    let _e1825 = total_u002e_sroa_u002e_6_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_6_u002e_2_ = _e1825;
                    let _e1828 = total_u002e_sroa_u002e_4_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_4_u002e_2_ = _e1828;
                    let _e1831 = total_u002e_sroa_u002e_0_u002e_2_;
                    out_u002e_total_u002e_sroa_u002e_0_u002e_2_ = _e1831;
                    let _e1834 = weight_sum_u002e_sroa_u002e_0_u002e_2_;
                    out_u002e_weight_sum_u002e_sroa_u002e_0_u002e_2_ = _e1834;
                    let _e1837 = (_e254 + 1u);
                    if (_e1837 == _e65) {
                        total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e1825;
                        total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa = _e1828;
                        total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1831;
                        weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1834;
                        break;
                    } else {
                        weight_sum_u002e_sroa_u002e_0_u002e_090_ = _e1834;
                        index_u002e_sroa_u002e_0_u002e_089_ = _e1837;
                        total_u002e_sroa_u002e_0_u002e_088_ = _e1831;
                        total_u002e_sroa_u002e_4_u002e_087_ = _e1828;
                        total_u002e_sroa_u002e_6_u002e_086_ = _e1825;
                        continue;
                    }
                }
            }
            let _e1857 = total_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
            let _e1859 = total_u002e_sroa_u002e_4_u002e_0_u002e_lcssa;
            let _e1861 = total_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e1863 = weight_sum_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            if !((_e1863 <= 0f)) {
                let _e1870 = ((_e1861 / _e1863) * _e215);
                let _e1871 = ((_e1859 / _e1863) * _e215);
                let _e1872 = ((_e1857 / _e1863) * _e215);
                shift[0u] = bitcast<u32>(_e1870);
                shift[(0u + 1u)] = bitcast<u32>(_e1871);
                shift[(0u + 2u)] = bitcast<u32>(_e1872);
                if ((!((abs(_e1870) <= 3.4028235e38f)) | !((abs(_e1871) <= 3.4028235e38f))) | !((abs(_e1872) <= 3.4028235e38f))) {
                } else {
                    let _e1905 = storage_0_2_[((_e209 * 20u) + _e50)];
                    if (_e1905 < _e209) {
                        let _e1909 = ((_e1905 * 36u) + _e55);
                        let _e1914 = storage_0_4_[(_e1909 + 16u)];
                        let _e1920 = storage_0_4_[(_e1909 + 17u)];
                        let _e1926 = storage_0_4_[(_e1909 + 18u)];
                        let _e1932 = storage_0_4_[(_e1909 + 19u)];
                        w_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1932);
                        z_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1926);
                        y_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1920);
                        x_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e1914);
                    } else {
                        w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                        z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    }
                    let _e1947 = w_u002e_sroa_u002e_0_u002e_0_;
                    let _e1949 = z_u002e_sroa_u002e_0_u002e_0_;
                    let _e1951 = y_u002e_sroa_u002e_0_u002e_0_;
                    let _e1953 = x_u002e_sroa_u002e_0_u002e_0_;
                    let _e1960 = ((_e1947 * _e1947) + ((_e1949 * _e1949) + ((_e1951 * _e1951) + (_e1953 * _e1953))));
                    _43_1[0u] = bitcast<u32>((-(_e1953) / _e1960));
                    _43_1[(0u + 1u)] = bitcast<u32>((-(_e1951) / _e1960));
                    _43_1[(0u + 2u)] = bitcast<u32>((-(_e1949) / _e1960));
                    _43_1[(0u + 3u)] = bitcast<u32>((_e1947 / _e1960));
                    let _e1990 = _43_1[(0u + 3u)];
                    let _e1991 = bitcast<f32>(_e1990);
                    let _e1994 = _43_1[0u];
                    let _e1995 = bitcast<f32>(_e1994);
                    let _e2000 = _43_1[(0u + 1u)];
                    let _e2001 = bitcast<f32>(_e2000);
                    let _e2006 = _43_1[(0u + 2u)];
                    let _e2007 = bitcast<f32>(_e2006);
                    let _e2012 = ((_e1991 * _e1991) - dot(vec3<f32>(_e1995, _e2001, _e2007), vec3<f32>(_e1995, _e2001, _e2007)));
                    let _e2015 = shift[0u];
                    let _e2016 = bitcast<f32>(_e2015);
                    let _e2021 = shift[(0u + 1u)];
                    let _e2022 = bitcast<f32>(_e2021);
                    let _e2027 = shift[(0u + 2u)];
                    let _e2028 = bitcast<f32>(_e2027);
                    let _e2036 = (dot(vec3<f32>(_e2016, _e2022, _e2028), vec3<f32>(_e1995, _e2001, _e2007)) * 2f);
                    let _e2056 = (_e1991 * 2f);
                    _42_[0u] = bitcast<u32>(((_e2056 * cross(vec3<f32>(_e1995, _e2001, _e2007), vec3<f32>(_e2016, _e2022, _e2028)).x) + ((_e2012 * _e2016) + (_e1995 * _e2036))));
                    _42_[(0u + 1u)] = bitcast<u32>((((_e2012 * _e2022) + (_e2001 * _e2036)) + (_e2056 * cross(vec3<f32>(_e1995, _e2001, _e2007), vec3<f32>(_e2016, _e2022, _e2028)).y)));
                    _42_[(0u + 2u)] = bitcast<u32>((((_e2012 * _e2028) + (_e2007 * _e2036)) + (_e2056 * cross(vec3<f32>(_e1995, _e2001, _e2007), vec3<f32>(_e2016, _e2022, _e2028)).z)));
                    let _e2078 = ((_e209 * 36u) + _e55);
                    let _e2081 = storage_0_4_[_e2078];
                    let _e2084 = (_e2078 + 1u);
                    let _e2087 = storage_0_4_[_e2084];
                    let _e2090 = (_e2078 + 2u);
                    let _e2093 = storage_0_4_[_e2090];
                    let _e2097 = _42_[0u];
                    let _e2104 = _42_[(0u + 1u)];
                    let _e2111 = _42_[(0u + 2u)];
                    storage_0_4_[_e2078] = bitcast<u32>((bitcast<f32>(_e2097) + bitcast<f32>(_e2081)));
                    storage_0_4_[_e2084] = bitcast<u32>((bitcast<f32>(_e2104) + bitcast<f32>(_e2087)));
                    storage_0_4_[_e2090] = bitcast<u32>((bitcast<f32>(_e2111) + bitcast<f32>(_e2093)));
                }
            }
        }
    }
    if (_e65 == 0u) {
    } else {
        let _e2173 = ((_e70 * 36u) + _e55);
        let _e2189 = (_e2173 + 8u);
        let _e2191 = (_e2173 + 9u);
        let _e2193 = (_e2173 + 10u);
        let _e2195 = (_e2173 + 11u);
        index_u002e_sroa_u002e_0_u002e_023_ = 0u;
        loop {
            let _e2251 = index_u002e_sroa_u002e_0_u002e_023_;
            let _e2254 = ((_e2251 << 4u) + _e60);
            let _e2257 = storage_0_3_[_e2254];
            switch _e2257 {
                case 0u: {
                    let _e2262 = storage_0_3_[(_e2254 + 1u)];
                    let _e2267 = storage_0_3_[(_e2254 + 2u)];
                    let _e2272 = storage_0_3_[(_e2254 + 3u)];
                    _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e55, _e50, _e70);
                    let _e2277 = storage_0_3_[(_e2254 + 12u)];
                    let _e2278 = bitcast<f32>(_e2277);
                    let _e2283 = storage_0_3_[(_e2254 + 4u)];
                    let _e2288 = storage_0_3_[(_e2254 + 5u)];
                    let _e2293 = storage_0_3_[(_e2254 + 6u)];
                    _21_1[0u] = _e2283;
                    _21_1[(0u + 1u)] = _e2288;
                    _21_1[(0u + 2u)] = _e2293;
                    unnamed_1[0u] = _e2262;
                    unnamed_1[(0u + 1u)] = _e2267;
                    unnamed_1[(0u + 2u)] = _e2272;
                    let _e2322 = unnamed_1[0u];
                    let _e2327 = unnamed_1[(0u + 1u)];
                    let _e2332 = unnamed_1[(0u + 2u)];
                    if (((_e2322 >= _e70) | (_e2327 >= _e70)) | (_e2332 >= _e70)) {
                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                    } else {
                        let _e2342 = _21_1[0u];
                        let _e2343 = bitcast<f32>(_e2342);
                        if !((abs(_e2343) <= 3.4028235e38f)) {
                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                        } else {
                            let _e2354 = _21_1[(0u + 1u)];
                            let _e2355 = bitcast<f32>(_e2354);
                            if !((abs(_e2355) <= 3.4028235e38f)) {
                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                            } else {
                                let _e2366 = _21_1[(0u + 2u)];
                                let _e2367 = bitcast<f32>(_e2366);
                                if ((_e2278 <= 0f) | !((abs(_e2367) <= 3.4028235e38f))) {
                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                } else {
                                    let _e2382 = storage_0_2_[((_e2332 * 20u) + _e50)];
                                    if (_e2382 < _e70) {
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_ = 0u;
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_ = 0u;
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_cursor_u002e_sroa_u002e_0_ = _e2382;
                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_step_u002e_sroa_u002e_0_ = 0u;
                                        loop {
                                            let _e2392 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_;
                                            let _e2394 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_;
                                            let _e2396 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_cursor_u002e_sroa_u002e_0_;
                                            let _e2398 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_step_u002e_sroa_u002e_0_;
                                            let _e2400 = (_e2396 == _e2322);
                                            if (_e2396 == _e2327) {
                                                if _e2400 {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2394;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                }
                                            } else {
                                                if _e2400 {
                                                    if (_e2392 == 1u) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = 1u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 1u;
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2394;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = 0u;
                                                    }
                                                } else {
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2394;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_ = _e2392;
                                                }
                                            }
                                            let _e2420 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                            out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_ = _e2420;
                                            let _e2423 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_u002e_3_;
                                            let _e2429 = storage_0_2_[((_e2396 * 20u) + _e50)];
                                            let _e2431 = (_e2398 + 1u);
                                            if ((_e2431 < _e70) & (_e2429 < _e70)) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_mid_u002e_sroa_u002e_0_ = _e2423;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_ = _e2420;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_cursor_u002e_sroa_u002e_0_ = _e2429;
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_step_u002e_sroa_u002e_0_ = _e2431;
                                                continue;
                                            } else {
                                                break;
                                            }
                                        }
                                        let _e2450 = out_u002e_RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_found_root_u002e_sroa_u002e_0_u002e_1_;
                                        if (_e2450 == 0u) {
                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                        } else {
                                            let _e2457 = ((_e2322 * 36u) + _e55);
                                            let _e2462 = storage_0_4_[(_e2457 + 12u)];
                                            let _e2463 = bitcast<f32>(_e2462);
                                            let _e2468 = storage_0_4_[(_e2457 + 13u)];
                                            let _e2469 = bitcast<f32>(_e2468);
                                            let _e2474 = storage_0_4_[(_e2457 + 14u)];
                                            let _e2475 = bitcast<f32>(_e2474);
                                            let _e2478 = ((_e2327 * 36u) + _e55);
                                            let _e2480 = (_e2478 + 12u);
                                            let _e2483 = storage_0_4_[_e2480];
                                            let _e2486 = (_e2478 + 13u);
                                            let _e2489 = storage_0_4_[_e2486];
                                            let _e2492 = (_e2478 + 14u);
                                            let _e2495 = storage_0_4_[_e2492];
                                            let _e2497 = (bitcast<f32>(_e2483) - _e2463);
                                            let _e2498 = (bitcast<f32>(_e2489) - _e2469);
                                            let _e2499 = (bitcast<f32>(_e2495) - _e2475);
                                            let _e2502 = ((_e2332 * 36u) + _e55);
                                            let _e2507 = storage_0_4_[(_e2502 + 12u)];
                                            let _e2513 = storage_0_4_[(_e2502 + 13u)];
                                            let _e2519 = storage_0_4_[(_e2502 + 14u)];
                                            let _e2523 = storage_0_4_[_e2480];
                                            let _e2527 = storage_0_4_[_e2486];
                                            let _e2531 = storage_0_4_[_e2492];
                                            let _e2533 = (bitcast<f32>(_e2507) - bitcast<f32>(_e2523));
                                            let _e2534 = (bitcast<f32>(_e2513) - bitcast<f32>(_e2527));
                                            let _e2535 = (bitcast<f32>(_e2519) - bitcast<f32>(_e2531));
                                            let _e2537 = length(vec3<f32>(_e2497, _e2498, _e2499));
                                            let _e2539 = length(vec3<f32>(_e2533, _e2534, _e2535));
                                            if ((_e2537 <= 0.000001f) | (_e2539 <= 0.000001f)) {
                                                _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = 0u;
                                            } else {
                                                let _e2547 = (_e2343 - _e2463);
                                                let _e2548 = (_e2355 - _e2469);
                                                let _e2549 = (_e2367 - _e2475);
                                                let _e2551 = length(vec3<f32>(_e2547, _e2548, _e2549));
                                                if !((_e2551 <= 0.000001f)) {
                                                    let _e2556 = (1f / _e2551);
                                                    let _e2557 = (_e2547 * _e2556);
                                                    let _e2558 = (_e2548 * _e2556);
                                                    let _e2559 = (_e2549 * _e2556);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[0u] = bitcast<u32>(_e2497);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[(0u + 1u)] = bitcast<u32>(_e2498);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[(0u + 2u)] = bitcast<u32>(_e2499);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[0u] = bitcast<u32>(_e2533);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[(0u + 1u)] = bitcast<u32>(_e2534);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[(0u + 2u)] = bitcast<u32>(_e2535);
                                                    let _e2588 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[0u];
                                                    let _e2589 = bitcast<f32>(_e2588);
                                                    let _e2594 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[(0u + 1u)];
                                                    let _e2595 = bitcast<f32>(_e2594);
                                                    let _e2600 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_2_[(0u + 2u)];
                                                    let _e2601 = bitcast<f32>(_e2600);
                                                    let _e2604 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[0u];
                                                    let _e2605 = bitcast<f32>(_e2604);
                                                    let _e2610 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[(0u + 1u)];
                                                    let _e2611 = bitcast<f32>(_e2610);
                                                    let _e2616 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_1_[(0u + 2u)];
                                                    let _e2617 = bitcast<f32>(_e2616);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[0u] = bitcast<u32>(cross(vec3<f32>(_e2589, _e2595, _e2601), vec3<f32>(_e2605, _e2611, _e2617)).x);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e2589, _e2595, _e2601), vec3<f32>(_e2605, _e2611, _e2617)).y);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e2589, _e2595, _e2601), vec3<f32>(_e2605, _e2611, _e2617)).z);
                                                    let _e2643 = (_e2537 * _e2539);
                                                    let _e2646 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[0u];
                                                    let _e2653 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[(0u + 1u)];
                                                    let _e2660 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_55_[(0u + 2u)];
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[0u] = bitcast<u32>((bitcast<f32>(_e2646) / _e2643));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[(0u + 1u)] = bitcast<u32>((bitcast<f32>(_e2653) / _e2643));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[(0u + 2u)] = bitcast<u32>((bitcast<f32>(_e2660) / _e2643));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[0u] = bitcast<u32>(_e2557);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[(0u + 1u)] = bitcast<u32>(_e2558);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[(0u + 2u)] = bitcast<u32>(_e2559);
                                                    let _e2691 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[0u];
                                                    let _e2692 = bitcast<f32>(_e2691);
                                                    let _e2697 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[(0u + 1u)];
                                                    let _e2698 = bitcast<f32>(_e2697);
                                                    let _e2703 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_8[(0u + 2u)];
                                                    let _e2704 = bitcast<f32>(_e2703);
                                                    let _e2707 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[0u];
                                                    let _e2708 = bitcast<f32>(_e2707);
                                                    let _e2713 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[(0u + 1u)];
                                                    let _e2714 = bitcast<f32>(_e2713);
                                                    let _e2719 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_54_[(0u + 2u)];
                                                    let _e2720 = bitcast<f32>(_e2719);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u] = bitcast<u32>(cross(vec3<f32>(_e2692, _e2698, _e2704), vec3<f32>(_e2708, _e2714, _e2720)).x);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[(0u + 1u)] = bitcast<u32>(cross(vec3<f32>(_e2692, _e2698, _e2704), vec3<f32>(_e2708, _e2714, _e2720)).y);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[(0u + 2u)] = bitcast<u32>(cross(vec3<f32>(_e2692, _e2698, _e2704), vec3<f32>(_e2708, _e2714, _e2720)).z);
                                                    let _e2746 = (_e2497 / _e2537);
                                                    let _e2747 = (_e2498 / _e2537);
                                                    let _e2748 = (_e2499 / _e2537);
                                                    let _e2751 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u];
                                                    let _e2752 = bitcast<f32>(_e2751);
                                                    let _e2754 = (0u + 1u);
                                                    let _e2757 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2754];
                                                    let _e2758 = bitcast<f32>(_e2757);
                                                    let _e2760 = (0u + 2u);
                                                    let _e2763 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2760];
                                                    let _e2764 = bitcast<f32>(_e2763);
                                                    if !((dot(vec3<f32>(_e2752, _e2758, _e2764), vec3<f32>(_e2752, _e2758, _e2764)) <= 0.000000000001f)) {
                                                    } else {
                                                        let _e2773 = dot(vec3<f32>(_e2746, _e2747, _e2748), vec3<f32>(_e2557, _e2558, _e2559));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u] = bitcast<u32>((_e2746 - (_e2557 * _e2773)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2754] = bitcast<u32>((_e2747 - (_e2558 * _e2773)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2760] = bitcast<u32>((_e2748 - (_e2559 * _e2773)));
                                                    }
                                                    let _e2789 = (_e2533 / _e2539);
                                                    let _e2790 = (_e2534 / _e2539);
                                                    let _e2791 = (_e2535 / _e2539);
                                                    let _e2794 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u];
                                                    let _e2795 = bitcast<f32>(_e2794);
                                                    let _e2798 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2754];
                                                    let _e2799 = bitcast<f32>(_e2798);
                                                    let _e2802 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2760];
                                                    let _e2803 = bitcast<f32>(_e2802);
                                                    if !((dot(vec3<f32>(_e2795, _e2799, _e2803), vec3<f32>(_e2795, _e2799, _e2803)) <= 0.000000000001f)) {
                                                    } else {
                                                        let _e2812 = dot(vec3<f32>(_e2789, _e2790, _e2791), vec3<f32>(_e2557, _e2558, _e2559));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u] = bitcast<u32>((_e2789 - (_e2557 * _e2812)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2754] = bitcast<u32>((_e2790 - (_e2558 * _e2812)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2760] = bitcast<u32>((_e2791 - (_e2559 * _e2812)));
                                                    }
                                                    let _e2830 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u];
                                                    let _e2831 = bitcast<f32>(_e2830);
                                                    let _e2834 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2754];
                                                    let _e2835 = bitcast<f32>(_e2834);
                                                    let _e2838 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2760];
                                                    let _e2839 = bitcast<f32>(_e2838);
                                                    if !((dot(vec3<f32>(_e2831, _e2835, _e2839), vec3<f32>(_e2831, _e2835, _e2839)) <= 0.000000000001f)) {
                                                    } else {
                                                        let _e2854 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e2559) & 2147483648u)));
                                                        let _e2857 = (-1f / (_e2559 + _e2854));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u] = bitcast<u32>(((_e2557 * _e2558) * _e2857));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2754] = bitcast<u32>((_e2854 + ((_e2558 * _e2558) * _e2857)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2760] = bitcast<u32>(-(_e2558));
                                                    }
                                                    let _e2875 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[0u];
                                                    let _e2876 = bitcast<f32>(_e2875);
                                                    let _e2879 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2754];
                                                    let _e2880 = bitcast<f32>(_e2879);
                                                    let _e2883 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_side[_e2760];
                                                    let _e2884 = bitcast<f32>(_e2883);
                                                    let _e2888 = (1f / length(vec3<f32>(_e2876, _e2880, _e2884)));
                                                    let _e2892 = (_e2537 - _e2539);
                                                    let _e2898 = (select(_e2892, -(_e2892), (_e2892 < 0f)) + 0.000001f);
                                                    let _e2901 = ((_e2537 + _e2539) + -0.000001f);
                                                    let _e2904 = clamp(_e2551, _e2898, select(_e2898, _e2901, (_e2901 > _e2898)));
                                                    let _e2917 = acos(clamp(((((_e2537 * _e2537) + (_e2904 * _e2904)) - (_e2539 * _e2539)) / ((_e2537 * 2f) * _e2904)), -1f, 1f));
                                                    let _e2918 = sin(_e2917);
                                                    let _e2919 = cos(_e2917);
                                                    let _e2926 = (((_e2876 * _e2888) * _e2918) + (_e2557 * _e2919));
                                                    let _e2927 = (((_e2880 * _e2888) * _e2918) + (_e2558 * _e2919));
                                                    let _e2928 = (((_e2884 * _e2888) * _e2918) + (_e2559 * _e2919));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[0u] = bitcast<u32>(_e2926);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[(0u + 1u)] = bitcast<u32>(_e2927);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[(0u + 2u)] = bitcast<u32>(_e2928);
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[0u] = bitcast<u32>(((_e2557 * _e2904) - (_e2537 * _e2926)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[(0u + 1u)] = bitcast<u32>(((_e2558 * _e2904) - (_e2537 * _e2927)));
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[(0u + 2u)] = bitcast<u32>(((_e2559 * _e2904) - (_e2537 * _e2928)));
                                                    let _e2966 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[0u];
                                                    let _e2967 = bitcast<f32>(_e2966);
                                                    let _e2972 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[(0u + 1u)];
                                                    let _e2973 = bitcast<f32>(_e2972);
                                                    let _e2978 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_100_[(0u + 2u)];
                                                    let _e2979 = bitcast<f32>(_e2978);
                                                    let _e2981 = length(vec3<f32>(_e2967, _e2973, _e2979));
                                                    if (_e2981 > 0f) {
                                                        if !((abs(_e2981) <= 3.4028235e38f)) {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u] = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)] = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)] = 0u;
                                                        } else {
                                                            let _e3000 = (1f / _e2981);
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u] = bitcast<u32>((_e2967 * _e3000));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)] = bitcast<u32>((_e2973 * _e3000));
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)] = bitcast<u32>((_e2979 * _e3000));
                                                        }
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u] = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)] = 0u;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)] = 0u;
                                                    }
                                                    let _e3030 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u];
                                                    let _e3038 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)];
                                                    let _e3048 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)];
                                                    if select(false, (bitcast<f32>(_e3048) == 0f), select(false, (bitcast<f32>(_e3038) == 0f), (bitcast<f32>(_e3030) == 0f))) {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 0u;
                                                    } else {
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[0u] = bitcast<u32>(_e2746);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[(0u + 1u)] = bitcast<u32>(_e2747);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[(0u + 2u)] = bitcast<u32>(_e2748);
                                                        let _e3071 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[0u];
                                                        let _e3072 = bitcast<f32>(_e3071);
                                                        let _e3077 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[(0u + 1u)];
                                                        let _e3078 = bitcast<f32>(_e3077);
                                                        let _e3083 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_106_[(0u + 2u)];
                                                        let _e3084 = bitcast<f32>(_e3083);
                                                        let _e3087 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[0u];
                                                        let _e3088 = bitcast<f32>(_e3087);
                                                        let _e3093 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[(0u + 1u)];
                                                        let _e3094 = bitcast<f32>(_e3093);
                                                        let _e3099 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_u_desired[(0u + 2u)];
                                                        let _e3100 = bitcast<f32>(_e3099);
                                                        let _e3103 = dot(vec3<f32>(_e3072, _e3078, _e3084), vec3<f32>(_e3088, _e3094, _e3100));
                                                        if (_e3103 > 0.99999976f) {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        } else {
                                                            if (_e3103 < -0.99999976f) {
                                                                let _e3138 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e3084) & 2147483648u)));
                                                                let _e3141 = (-1f / (_e3084 + _e3138));
                                                                let _e3149 = sin(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e3149 * -(_e3078));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e3138 + ((_e3078 * _e3078) * _e3141)) * _e3149);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e3072 * _e3078) * _e3141) * _e3149);
                                                            } else {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e3103 + 1f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3072, _e3078, _e3084), vec3<f32>(_e3088, _e3094, _e3100)).z;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3072, _e3078, _e3084), vec3<f32>(_e3088, _e3094, _e3100)).y;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3072, _e3078, _e3084), vec3<f32>(_e3088, _e3094, _e3100)).x;
                                                            }
                                                        }
                                                        let _e3164 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3166 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3168 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3170 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_104_u002e_6_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3180 = (1f / sqrt(((_e3164 * _e3164) + ((_e3166 * _e3166) + ((_e3168 * _e3168) + (_e3170 * _e3170))))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[0u] = bitcast<u32>((_e3170 * _e3180));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 1u)] = bitcast<u32>((_e3168 * _e3180));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 2u)] = bitcast<u32>((_e3166 * _e3180));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 3u)] = bitcast<u32>((_e3164 * _e3180));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[0u] = bitcast<u32>(_e2789);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[(0u + 1u)] = bitcast<u32>(_e2790);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[(0u + 2u)] = bitcast<u32>(_e2791);
                                                        let _e3220 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 3u)];
                                                        let _e3221 = bitcast<f32>(_e3220);
                                                        let _e3224 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[0u];
                                                        let _e3225 = bitcast<f32>(_e3224);
                                                        let _e3230 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 1u)];
                                                        let _e3231 = bitcast<f32>(_e3230);
                                                        let _e3236 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 2u)];
                                                        let _e3237 = bitcast<f32>(_e3236);
                                                        let _e3242 = ((_e3221 * _e3221) - dot(vec3<f32>(_e3225, _e3231, _e3237), vec3<f32>(_e3225, _e3231, _e3237)));
                                                        let _e3245 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[0u];
                                                        let _e3246 = bitcast<f32>(_e3245);
                                                        let _e3251 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[(0u + 1u)];
                                                        let _e3252 = bitcast<f32>(_e3251);
                                                        let _e3257 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_109_[(0u + 2u)];
                                                        let _e3258 = bitcast<f32>(_e3257);
                                                        let _e3266 = (dot(vec3<f32>(_e3246, _e3252, _e3258), vec3<f32>(_e3225, _e3231, _e3237)) * 2f);
                                                        let _e3286 = (_e3221 * 2f);
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[0u] = bitcast<u32>(((_e3286 * cross(vec3<f32>(_e3225, _e3231, _e3237), vec3<f32>(_e3246, _e3252, _e3258)).x) + ((_e3242 * _e3246) + (_e3225 * _e3266))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[(0u + 1u)] = bitcast<u32>((((_e3242 * _e3252) + (_e3231 * _e3266)) + (_e3286 * cross(vec3<f32>(_e3225, _e3231, _e3237), vec3<f32>(_e3246, _e3252, _e3258)).y)));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[(0u + 2u)] = bitcast<u32>((((_e3242 * _e3258) + (_e3237 * _e3266)) + (_e3286 * cross(vec3<f32>(_e3225, _e3231, _e3237), vec3<f32>(_e3246, _e3252, _e3258)).z)));
                                                        let _e3308 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[0u];
                                                        let _e3309 = bitcast<f32>(_e3308);
                                                        let _e3314 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[(0u + 1u)];
                                                        let _e3315 = bitcast<f32>(_e3314);
                                                        let _e3320 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_108_[(0u + 2u)];
                                                        let _e3321 = bitcast<f32>(_e3320);
                                                        let _e3324 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[0u];
                                                        let _e3325 = bitcast<f32>(_e3324);
                                                        let _e3330 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 1u)];
                                                        let _e3331 = bitcast<f32>(_e3330);
                                                        let _e3336 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_v_desired[(0u + 2u)];
                                                        let _e3337 = bitcast<f32>(_e3336);
                                                        let _e3340 = dot(vec3<f32>(_e3309, _e3315, _e3321), vec3<f32>(_e3325, _e3331, _e3337));
                                                        if (_e3340 > 0.99999976f) {
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                        } else {
                                                            if (_e3340 < -0.99999976f) {
                                                                let _e3375 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e3321) & 2147483648u)));
                                                                let _e3378 = (-1f / (_e3321 + _e3375));
                                                                let _e3386 = sin(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e3386 * -(_e3315));
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e3375 + ((_e3315 * _e3315) * _e3378)) * _e3386);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e3309 * _e3315) * _e3378) * _e3386);
                                                            } else {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e3340 + 1f);
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3309, _e3315, _e3321), vec3<f32>(_e3325, _e3331, _e3337)).z;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3309, _e3315, _e3321), vec3<f32>(_e3325, _e3331, _e3337)).y;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e3309, _e3315, _e3321), vec3<f32>(_e3325, _e3331, _e3337)).x;
                                                            }
                                                        }
                                                        let _e3401 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3403 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3405 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3407 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_188_u002e_1_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e3417 = (1f / sqrt(((_e3401 * _e3401) + ((_e3403 * _e3403) + ((_e3405 * _e3405) + (_e3407 * _e3407))))));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[0u] = bitcast<u32>((_e3407 * _e3417));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 1u)] = bitcast<u32>((_e3405 * _e3417));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 2u)] = bitcast<u32>((_e3403 * _e3417));
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 3u)] = bitcast<u32>((_e3401 * _e3417));
                                                        let _e3444 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[0u];
                                                        storage_0_4_[(_e2173 + 8u)] = _e3444;
                                                        let _e3453 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 1u)];
                                                        storage_0_4_[(_e2173 + 9u)] = _e3453;
                                                        let _e3462 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 2u)];
                                                        storage_0_4_[(_e2173 + 10u)] = _e3462;
                                                        let _e3471 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_root[(0u + 3u)];
                                                        storage_0_4_[(_e2173 + 11u)] = _e3471;
                                                        let _e3478 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[0u];
                                                        storage_0_4_[(_e2173 + 12u)] = _e3478;
                                                        let _e3487 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 1u)];
                                                        storage_0_4_[(_e2173 + 13u)] = _e3487;
                                                        let _e3496 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 2u)];
                                                        storage_0_4_[(_e2173 + 14u)] = _e3496;
                                                        let _e3505 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_delta_mid[(0u + 3u)];
                                                        storage_0_4_[(_e2173 + 15u)] = _e3505;
                                                        let _e3513 = storage_0_2_[((_e2322 * 20u) + _e50)];
                                                        if (_e3513 < _e2322) {
                                                            let _e3517 = ((_e3513 * 36u) + _e55);
                                                            let _e3522 = storage_0_4_[(_e3517 + 16u)];
                                                            let _e3527 = storage_0_4_[(_e3517 + 17u)];
                                                            let _e3532 = storage_0_4_[(_e3517 + 18u)];
                                                            let _e3537 = storage_0_4_[(_e3517 + 19u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_4 = _e3537;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_5 = _e3532;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_6 = _e3527;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_7 = _e3522;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_4 = 1065353216u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_5 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_6 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_7 = 0u;
                                                        }
                                                        let _e3551 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_4;
                                                        let _e3553 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_5;
                                                        let _e3555 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_6;
                                                        let _e3557 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_7;
                                                        storage_0_4_[_e2173] = _e3557;
                                                        storage_0_4_[(_e2173 + 1u)] = _e3555;
                                                        storage_0_4_[(_e2173 + 2u)] = _e3553;
                                                        storage_0_4_[(_e2173 + 3u)] = _e3551;
                                                        let _e3579 = storage_0_2_[((_e2327 * 20u) + _e50)];
                                                        if (_e3579 < _e2327) {
                                                            let _e3583 = ((_e3579 * 36u) + _e55);
                                                            let _e3588 = storage_0_4_[(_e3583 + 16u)];
                                                            let _e3593 = storage_0_4_[(_e3583 + 17u)];
                                                            let _e3598 = storage_0_4_[(_e3583 + 18u)];
                                                            let _e3603 = storage_0_4_[(_e3583 + 19u)];
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_ = _e3603;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_1 = _e3598;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_2 = _e3593;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_3 = _e3588;
                                                        } else {
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_ = 1065353216u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_1 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_2 = 0u;
                                                            _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_3 = 0u;
                                                        }
                                                        let _e3617 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_;
                                                        let _e3619 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_1;
                                                        let _e3621 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_2;
                                                        let _e3623 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_3;
                                                        storage_0_4_[(_e2173 + 4u)] = _e3623;
                                                        storage_0_4_[(_e2173 + 5u)] = _e3621;
                                                        storage_0_4_[(_e2173 + 6u)] = _e3619;
                                                        storage_0_4_[(_e2173 + 7u)] = _e3617;
                                                        _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph = 1u;
                                                    }
                                                    let _e3641 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_u002e_ph;
                                                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_ = _e3641;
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
                    let _e3648 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_0_u002e_sroa_u002e_0_u002e_1_;
                    _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_ret[0u] = _e3648;
                    let _e3653 = _RNvNtCs_12ornis_gpu_ik6solver10fold_chain_u0023_24_u002e_ret[0u];
                    if (_e3653 == 0u) {
                    } else {
                        let _e3658 = storage_0_4_[_e2173];
                        let _e3659 = bitcast<f32>(_e3658);
                        let _e3662 = storage_0_4_[(_e2173 + 1u)];
                        let _e3663 = bitcast<f32>(_e3662);
                        let _e3666 = storage_0_4_[(_e2173 + 2u)];
                        let _e3667 = bitcast<f32>(_e3666);
                        let _e3670 = storage_0_4_[(_e2173 + 3u)];
                        let _e3671 = bitcast<f32>(_e3670);
                        let _e3674 = storage_0_4_[_e2189];
                        let _e3675 = bitcast<f32>(_e3674);
                        let _e3678 = storage_0_4_[_e2191];
                        let _e3679 = bitcast<f32>(_e3678);
                        let _e3682 = storage_0_4_[_e2193];
                        let _e3683 = bitcast<f32>(_e3682);
                        let _e3686 = storage_0_4_[_e2195];
                        let _e3687 = bitcast<f32>(_e3686);
                        let _e3690 = storage_0_4_[(_e2173 + 4u)];
                        let _e3691 = bitcast<f32>(_e3690);
                        let _e3694 = storage_0_4_[(_e2173 + 5u)];
                        let _e3695 = bitcast<f32>(_e3694);
                        let _e3698 = storage_0_4_[(_e2173 + 6u)];
                        let _e3699 = bitcast<f32>(_e3698);
                        let _e3702 = storage_0_4_[(_e2173 + 7u)];
                        let _e3703 = bitcast<f32>(_e3702);
                        let _e3710 = (((_e3679 * _e3699) + ((_e3687 * _e3691) + (_e3675 * _e3703))) - (_e3683 * _e3695));
                        let _e3717 = ((_e3683 * _e3691) + (((_e3687 * _e3695) - (_e3675 * _e3699)) + (_e3679 * _e3703)));
                        let _e3724 = ((_e3683 * _e3703) + (((_e3675 * _e3695) + (_e3687 * _e3699)) - (_e3679 * _e3691)));
                        let _e3731 = ((((_e3687 * _e3703) - (_e3675 * _e3691)) - (_e3679 * _e3695)) - (_e3683 * _e3699));
                        let _e3734 = storage_0_4_[_e2189];
                        let _e3735 = bitcast<f32>(_e3734);
                        let _e3738 = storage_0_4_[_e2191];
                        let _e3739 = bitcast<f32>(_e3738);
                        let _e3742 = storage_0_4_[_e2193];
                        let _e3743 = bitcast<f32>(_e3742);
                        let _e3746 = storage_0_4_[_e2195];
                        let _e3747 = bitcast<f32>(_e3746);
                        let _e3750 = storage_0_4_[(_e2173 + 12u)];
                        let _e3751 = bitcast<f32>(_e3750);
                        let _e3754 = storage_0_4_[(_e2173 + 13u)];
                        let _e3755 = bitcast<f32>(_e3754);
                        let _e3758 = storage_0_4_[(_e2173 + 14u)];
                        let _e3759 = bitcast<f32>(_e3758);
                        let _e3762 = storage_0_4_[(_e2173 + 15u)];
                        let _e3763 = bitcast<f32>(_e3762);
                        let _e3766 = ((_e2262 * 36u) + _e55);
                        let _e3768 = (_e3766 + 4u);
                        let _e3771 = storage_0_4_[_e3768];
                        let _e3772 = bitcast<f32>(_e3771);
                        let _e3774 = (_e3766 + 5u);
                        let _e3777 = storage_0_4_[_e3774];
                        let _e3778 = bitcast<f32>(_e3777);
                        let _e3780 = (_e3766 + 6u);
                        let _e3783 = storage_0_4_[_e3780];
                        let _e3784 = bitcast<f32>(_e3783);
                        let _e3786 = (_e3766 + 7u);
                        let _e3789 = storage_0_4_[_e3786];
                        let _e3790 = bitcast<f32>(_e3789);
                        root_local[0u] = _e3771;
                        root_local[(0u + 1u)] = _e3777;
                        root_local[(0u + 2u)] = _e3783;
                        root_local[(0u + 3u)] = _e3789;
                        let _e3801 = ((_e2267 * 36u) + _e55);
                        let _e3803 = (_e3801 + 4u);
                        let _e3806 = storage_0_4_[_e3803];
                        let _e3807 = bitcast<f32>(_e3806);
                        let _e3809 = (_e3801 + 5u);
                        let _e3812 = storage_0_4_[_e3809];
                        let _e3813 = bitcast<f32>(_e3812);
                        let _e3815 = (_e3801 + 6u);
                        let _e3818 = storage_0_4_[_e3815];
                        let _e3819 = bitcast<f32>(_e3818);
                        let _e3821 = (_e3801 + 7u);
                        let _e3824 = storage_0_4_[_e3821];
                        let _e3825 = bitcast<f32>(_e3824);
                        mid_local[0u] = _e3806;
                        mid_local[(0u + 1u)] = _e3812;
                        mid_local[(0u + 2u)] = _e3818;
                        mid_local[(0u + 3u)] = _e3824;
                        let _e3840 = ((((_e3659 * _e3659) + (_e3663 * _e3663)) + (_e3667 * _e3667)) + (_e3671 * _e3671));
                        let _e3842 = (-(_e3659) / _e3840);
                        let _e3844 = (-(_e3663) / _e3840);
                        let _e3846 = (-(_e3667) / _e3840);
                        let _e3847 = (_e3671 / _e3840);
                        let _e3854 = (((_e3844 * _e3743) + ((_e3847 * _e3735) + (_e3842 * _e3747))) - (_e3846 * _e3739));
                        let _e3861 = ((_e3846 * _e3735) + (((_e3847 * _e3739) - (_e3842 * _e3743)) + (_e3844 * _e3747)));
                        let _e3868 = ((_e3846 * _e3747) + (((_e3842 * _e3739) + (_e3847 * _e3743)) - (_e3844 * _e3735)));
                        let _e3875 = ((((_e3847 * _e3747) - (_e3842 * _e3735)) - (_e3844 * _e3739)) - (_e3846 * _e3743));
                        let _e3882 = (((_e3861 * _e3667) + ((_e3875 * _e3659) + (_e3854 * _e3671))) - (_e3868 * _e3663));
                        let _e3889 = ((_e3868 * _e3659) + ((_e3861 * _e3671) + ((_e3875 * _e3663) - (_e3854 * _e3667))));
                        let _e3896 = ((_e3868 * _e3671) + (((_e3854 * _e3663) + (_e3875 * _e3667)) - (_e3861 * _e3659)));
                        let _e3903 = ((((_e3875 * _e3671) - (_e3854 * _e3659)) - (_e3861 * _e3663)) - (_e3868 * _e3667));
                        solved_root[0u] = bitcast<u32>((((_e3889 * _e3784) + ((_e3903 * _e3772) + (_e3882 * _e3790))) - (_e3896 * _e3778)));
                        solved_root[(0u + 1u)] = bitcast<u32>(((_e3896 * _e3772) + (((_e3903 * _e3778) - (_e3882 * _e3784)) + (_e3889 * _e3790))));
                        solved_root[(0u + 2u)] = bitcast<u32>(((_e3896 * _e3790) + (((_e3882 * _e3778) + (_e3903 * _e3784)) - (_e3889 * _e3772))));
                        solved_root[(0u + 3u)] = bitcast<u32>(((((_e3903 * _e3790) - (_e3882 * _e3772)) - (_e3889 * _e3778)) - (_e3896 * _e3784)));
                        let _e3950 = ((_e3731 * _e3731) + ((_e3724 * _e3724) + ((_e3717 * _e3717) + (_e3710 * _e3710))));
                        let _e3952 = (-(_e3710) / _e3950);
                        let _e3954 = (-(_e3717) / _e3950);
                        let _e3956 = (-(_e3724) / _e3950);
                        let _e3957 = (_e3731 / _e3950);
                        let _e3964 = (((_e3954 * _e3759) + ((_e3957 * _e3751) + (_e3952 * _e3763))) - (_e3956 * _e3755));
                        let _e3971 = ((_e3956 * _e3751) + ((_e3954 * _e3763) + ((_e3957 * _e3755) - (_e3952 * _e3759))));
                        let _e3978 = ((_e3956 * _e3763) + (((_e3952 * _e3755) + (_e3957 * _e3759)) - (_e3954 * _e3751)));
                        let _e3985 = ((((_e3957 * _e3763) - (_e3952 * _e3751)) - (_e3954 * _e3755)) - (_e3956 * _e3759));
                        let _e3992 = (((_e3724 * _e3971) + ((_e3710 * _e3985) + (_e3731 * _e3964))) - (_e3717 * _e3978));
                        let _e3999 = ((_e3710 * _e3978) + ((_e3731 * _e3971) + ((_e3717 * _e3985) - (_e3724 * _e3964))));
                        let _e4006 = ((_e3731 * _e3978) + (((_e3717 * _e3964) + (_e3724 * _e3985)) - (_e3710 * _e3971)));
                        let _e4013 = ((((_e3731 * _e3985) - (_e3710 * _e3964)) - (_e3717 * _e3971)) - (_e3724 * _e3978));
                        solved_mid[0u] = bitcast<u32>((((_e3999 * _e3819) + ((_e4013 * _e3807) + (_e3992 * _e3825))) - (_e4006 * _e3813)));
                        solved_mid[(0u + 1u)] = bitcast<u32>(((_e4006 * _e3807) + (((_e4013 * _e3813) - (_e3992 * _e3819)) + (_e3999 * _e3825))));
                        solved_mid[(0u + 2u)] = bitcast<u32>(((_e4006 * _e3825) + (((_e3992 * _e3813) + (_e4013 * _e3819)) - (_e3999 * _e3807))));
                        solved_mid[(0u + 3u)] = bitcast<u32>(((((_e4013 * _e3825) - (_e3992 * _e3807)) - (_e3999 * _e3813)) - (_e4006 * _e3819)));
                        if !((_e2278 >= 1f)) {
                            let _e4059 = root_local[0u];
                            let _e4060 = bitcast<f32>(_e4059);
                            let _e4063 = solved_root[0u];
                            let _e4064 = bitcast<f32>(_e4063);
                            let _e4070 = root_local[(0u + 1u)];
                            let _e4071 = bitcast<f32>(_e4070);
                            let _e4076 = solved_root[(0u + 1u)];
                            let _e4077 = bitcast<f32>(_e4076);
                            let _e4084 = root_local[(0u + 2u)];
                            let _e4085 = bitcast<f32>(_e4084);
                            let _e4090 = solved_root[(0u + 2u)];
                            let _e4091 = bitcast<f32>(_e4090);
                            let _e4098 = root_local[(0u + 3u)];
                            let _e4099 = bitcast<f32>(_e4098);
                            let _e4104 = solved_root[(0u + 3u)];
                            let _e4105 = bitcast<f32>(_e4104);
                            let _e4107 = ((((_e4060 * _e4064) + (_e4071 * _e4077)) + (_e4085 * _e4091)) + (_e4099 * _e4105));
                            if (_e4107 < 0f) {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e4105);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e4091);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e4077);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e4064);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e4107);
                            } else {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e4105;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e4091;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e4077;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e4064;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e4107;
                            }
                            let _e4126 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                            let _e4128 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                            let _e4130 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                            let _e4132 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                            let _e4134 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                            if (_e4134 > 0.9999999f) {
                                let _e4138 = (1f - _e2278);
                                let _e4141 = ((_e4138 * _e4060) + (_e2278 * _e4132));
                                let _e4144 = ((_e4138 * _e4071) + (_e2278 * _e4130));
                                let _e4147 = ((_e4138 * _e4085) + (_e2278 * _e4128));
                                let _e4150 = ((_e4138 * _e4099) + (_e2278 * _e4126));
                                let _e4160 = (1f / sqrt(((_e4150 * _e4150) + ((_e4147 * _e4147) + ((_e4144 * _e4144) + (_e4141 * _e4141))))));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4150 * _e4160);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e4147 * _e4160);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e4144 * _e4160);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e4141 * _e4160);
                            } else {
                                let _e4169 = acos(_e4134);
                                let _e4173 = sin(((1f - _e2278) * _e4169));
                                let _e4175 = sin((_e2278 * _e4169));
                                let _e4178 = (1f / sin(_e4169));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e4099 * _e4173) + (_e4126 * _e4175)) * _e4178);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e4085 * _e4173) + (_e4128 * _e4175)) * _e4178);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e4071 * _e4173) + (_e4130 * _e4175)) * _e4178);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4060 * _e4173) + (_e4132 * _e4175)) * _e4178);
                            }
                            let _e4200 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                            let _e4202 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                            let _e4204 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                            let _e4206 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                            root_value[0u] = bitcast<u32>(_e4206);
                            root_value[(0u + 1u)] = bitcast<u32>(_e4204);
                            root_value[(0u + 2u)] = bitcast<u32>(_e4202);
                            root_value[(0u + 3u)] = bitcast<u32>(_e4200);
                            let _e4227 = mid_local[0u];
                            let _e4228 = bitcast<f32>(_e4227);
                            let _e4231 = solved_mid[0u];
                            let _e4232 = bitcast<f32>(_e4231);
                            let _e4238 = mid_local[(0u + 1u)];
                            let _e4239 = bitcast<f32>(_e4238);
                            let _e4244 = solved_mid[(0u + 1u)];
                            let _e4245 = bitcast<f32>(_e4244);
                            let _e4252 = mid_local[(0u + 2u)];
                            let _e4253 = bitcast<f32>(_e4252);
                            let _e4258 = solved_mid[(0u + 2u)];
                            let _e4259 = bitcast<f32>(_e4258);
                            let _e4266 = mid_local[(0u + 3u)];
                            let _e4267 = bitcast<f32>(_e4266);
                            let _e4272 = solved_mid[(0u + 3u)];
                            let _e4273 = bitcast<f32>(_e4272);
                            let _e4275 = ((((_e4228 * _e4232) + (_e4239 * _e4245)) + (_e4253 * _e4259)) + (_e4267 * _e4273));
                            if (_e4275 < 0f) {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e4273);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e4259);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e4245);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e4232);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e4275);
                            } else {
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e4273;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e4259;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e4245;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e4232;
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e4275;
                            }
                            let _e4294 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                            let _e4296 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                            let _e4298 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                            let _e4300 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                            let _e4302 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                            if (_e4302 > 0.9999999f) {
                                let _e4306 = (1f - _e2278);
                                let _e4309 = ((_e4306 * _e4228) + (_e2278 * _e4300));
                                let _e4312 = ((_e4306 * _e4239) + (_e2278 * _e4298));
                                let _e4315 = ((_e4306 * _e4253) + (_e2278 * _e4296));
                                let _e4318 = ((_e4306 * _e4267) + (_e2278 * _e4294));
                                let _e4328 = (1f / sqrt(((_e4318 * _e4318) + ((_e4315 * _e4315) + ((_e4312 * _e4312) + (_e4309 * _e4309))))));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4318 * _e4328);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e4315 * _e4328);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e4312 * _e4328);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e4309 * _e4328);
                            } else {
                                let _e4337 = acos(_e4302);
                                let _e4341 = sin(((1f - _e2278) * _e4337));
                                let _e4343 = sin((_e2278 * _e4337));
                                let _e4346 = (1f / sin(_e4337));
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e4267 * _e4341) + (_e4294 * _e4343)) * _e4346);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e4253 * _e4341) + (_e4296 * _e4343)) * _e4346);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e4239 * _e4341) + (_e4298 * _e4343)) * _e4346);
                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4228 * _e4341) + (_e4300 * _e4343)) * _e4346);
                            }
                            let _e4368 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                            let _e4370 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                            let _e4372 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                            let _e4374 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_123_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                            mid_value[0u] = bitcast<u32>(_e4374);
                            mid_value[(0u + 1u)] = bitcast<u32>(_e4372);
                            mid_value[(0u + 2u)] = bitcast<u32>(_e4370);
                            mid_value[(0u + 3u)] = bitcast<u32>(_e4368);
                        } else {
                            let _e4395 = solved_root[0u];
                            root_value[0u] = _e4395;
                            let _e4402 = solved_root[(0u + 1u)];
                            root_value[(0u + 1u)] = _e4402;
                            let _e4411 = solved_root[(0u + 2u)];
                            root_value[(0u + 2u)] = _e4411;
                            let _e4420 = solved_root[(0u + 3u)];
                            root_value[(0u + 3u)] = _e4420;
                            let _e4427 = solved_mid[0u];
                            mid_value[0u] = _e4427;
                            let _e4434 = solved_mid[(0u + 1u)];
                            mid_value[(0u + 1u)] = _e4434;
                            let _e4443 = solved_mid[(0u + 2u)];
                            mid_value[(0u + 2u)] = _e4443;
                            let _e4452 = solved_mid[(0u + 3u)];
                            mid_value[(0u + 3u)] = _e4452;
                        }
                        let _e4459 = root_value[0u];
                        storage_0_4_[_e3768] = _e4459;
                        let _e4464 = root_value[(0u + 1u)];
                        storage_0_4_[_e3774] = _e4464;
                        let _e4469 = root_value[(0u + 2u)];
                        storage_0_4_[_e3780] = _e4469;
                        let _e4474 = root_value[(0u + 3u)];
                        storage_0_4_[_e3786] = _e4474;
                        let _e4479 = mid_value[0u];
                        storage_0_4_[_e3803] = _e4479;
                        let _e4484 = mid_value[(0u + 1u)];
                        storage_0_4_[_e3809] = _e4484;
                        let _e4489 = mid_value[(0u + 2u)];
                        storage_0_4_[_e3815] = _e4489;
                        let _e4494 = mid_value[(0u + 3u)];
                        storage_0_4_[_e3821] = _e4494;
                    }
                }
                case 1u: {
                    let _e4501 = storage_0_3_[(_e2254 + 1u)];
                    let _e4506 = storage_0_3_[(_e2254 + 12u)];
                    let _e4507 = bitcast<f32>(_e4506);
                    let _e4512 = storage_0_3_[(_e2254 + 4u)];
                    let _e4513 = bitcast<f32>(_e4512);
                    let _e4518 = storage_0_3_[(_e2254 + 5u)];
                    let _e4519 = bitcast<f32>(_e4518);
                    let _e4524 = storage_0_3_[(_e2254 + 6u)];
                    let _e4525 = bitcast<f32>(_e4524);
                    let _e4530 = storage_0_3_[(_e2254 + 8u)];
                    let _e4531 = bitcast<f32>(_e4530);
                    let _e4536 = storage_0_3_[(_e2254 + 9u)];
                    let _e4537 = bitcast<f32>(_e4536);
                    let _e4542 = storage_0_3_[(_e2254 + 10u)];
                    let _e4543 = bitcast<f32>(_e4542);
                    aim[0u] = _e4530;
                    aim[(0u + 1u)] = _e4536;
                    aim[(0u + 2u)] = _e4542;
                    if ((_e4501 >= _e70) | (_e4507 <= 0f)) {
                    } else {
                        if !((abs(_e4513) <= 3.4028235e38f)) {
                        } else {
                            if !((abs(_e4519) <= 3.4028235e38f)) {
                            } else {
                                if !((abs(_e4525) <= 3.4028235e38f)) {
                                } else {
                                    if ((!((abs(_e4531) <= 3.4028235e38f)) | !((abs(_e4537) <= 3.4028235e38f))) | !((abs(_e4543) <= 3.4028235e38f))) {
                                    } else {
                                        if (dot(vec3<f32>(_e4531, _e4537, _e4543), vec3<f32>(_e4531, _e4537, _e4543)) > 0.000000000001f) {
                                            _RNvNtCs_12ornis_gpu_ik6solver9fk_refill(_e55, _e50, _e70);
                                            let _e4587 = ((_e4501 * 36u) + _e55);
                                            let _e4592 = storage_0_4_[(_e4587 + 12u)];
                                            let _e4598 = storage_0_4_[(_e4587 + 13u)];
                                            let _e4604 = storage_0_4_[(_e4587 + 14u)];
                                            let _e4606 = (_e4513 - bitcast<f32>(_e4592));
                                            let _e4607 = (_e4519 - bitcast<f32>(_e4598));
                                            let _e4608 = (_e4525 - bitcast<f32>(_e4604));
                                            let _e4610 = (_e4587 + 16u);
                                            let _e4613 = storage_0_4_[_e4610];
                                            let _e4615 = (_e4587 + 17u);
                                            let _e4618 = storage_0_4_[_e4615];
                                            let _e4620 = (_e4587 + 18u);
                                            let _e4623 = storage_0_4_[_e4620];
                                            let _e4625 = (_e4587 + 19u);
                                            let _e4628 = storage_0_4_[_e4625];
                                            _29_[0u] = _e4613;
                                            _29_[(0u + 1u)] = _e4618;
                                            _29_[(0u + 2u)] = _e4623;
                                            _29_[(0u + 3u)] = _e4628;
                                            let _e4641 = _29_[(0u + 3u)];
                                            let _e4642 = bitcast<f32>(_e4641);
                                            let _e4645 = _29_[0u];
                                            let _e4646 = bitcast<f32>(_e4645);
                                            let _e4651 = _29_[(0u + 1u)];
                                            let _e4652 = bitcast<f32>(_e4651);
                                            let _e4657 = _29_[(0u + 2u)];
                                            let _e4658 = bitcast<f32>(_e4657);
                                            let _e4663 = ((_e4642 * _e4642) - dot(vec3<f32>(_e4646, _e4652, _e4658), vec3<f32>(_e4646, _e4652, _e4658)));
                                            let _e4666 = aim[0u];
                                            let _e4667 = bitcast<f32>(_e4666);
                                            let _e4672 = aim[(0u + 1u)];
                                            let _e4673 = bitcast<f32>(_e4672);
                                            let _e4678 = aim[(0u + 2u)];
                                            let _e4679 = bitcast<f32>(_e4678);
                                            let _e4687 = (dot(vec3<f32>(_e4667, _e4673, _e4679), vec3<f32>(_e4646, _e4652, _e4658)) * 2f);
                                            let _e4707 = (_e4642 * 2f);
                                            current[0u] = bitcast<u32>(((_e4707 * cross(vec3<f32>(_e4646, _e4652, _e4658), vec3<f32>(_e4667, _e4673, _e4679)).x) + ((_e4663 * _e4667) + (_e4646 * _e4687))));
                                            current[(0u + 1u)] = bitcast<u32>((((_e4663 * _e4673) + (_e4652 * _e4687)) + (_e4707 * cross(vec3<f32>(_e4646, _e4652, _e4658), vec3<f32>(_e4667, _e4673, _e4679)).y)));
                                            current[(0u + 2u)] = bitcast<u32>((((_e4663 * _e4679) + (_e4658 * _e4687)) + (_e4707 * cross(vec3<f32>(_e4646, _e4652, _e4658), vec3<f32>(_e4667, _e4673, _e4679)).z)));
                                            if ((!((abs(_e4606) <= 3.4028235e38f)) | !((abs(_e4607) <= 3.4028235e38f))) | !((abs(_e4608) <= 3.4028235e38f))) {
                                            } else {
                                                if (dot(vec3<f32>(_e4606, _e4607, _e4608), vec3<f32>(_e4606, _e4607, _e4608)) > 0.000000000001f) {
                                                    let _e4748 = current[0u];
                                                    let _e4749 = bitcast<f32>(_e4748);
                                                    let _e4752 = current[(0u + 1u)];
                                                    let _e4753 = bitcast<f32>(_e4752);
                                                    let _e4756 = current[(0u + 2u)];
                                                    let _e4757 = bitcast<f32>(_e4756);
                                                    if ((!((abs(_e4749) <= 3.4028235e38f)) | !((abs(_e4753) <= 3.4028235e38f))) | !((abs(_e4757) <= 3.4028235e38f))) {
                                                    } else {
                                                        if (dot(vec3<f32>(_e4749, _e4753, _e4757), vec3<f32>(_e4749, _e4753, _e4757)) > 0.000000000001f) {
                                                            let _e4780 = (1f / length(vec3<f32>(_e4749, _e4753, _e4757)));
                                                            _33_[0u] = bitcast<u32>((_e4749 * _e4780));
                                                            _33_[(0u + 1u)] = bitcast<u32>((_e4753 * _e4780));
                                                            _33_[(0u + 2u)] = bitcast<u32>((_e4757 * _e4780));
                                                            let _e4796 = (1f / length(vec3<f32>(_e4606, _e4607, _e4608)));
                                                            _34_[0u] = bitcast<u32>((_e4606 * _e4796));
                                                            _34_[(0u + 1u)] = bitcast<u32>((_e4607 * _e4796));
                                                            _34_[(0u + 2u)] = bitcast<u32>((_e4608 * _e4796));
                                                            let _e4811 = _33_[0u];
                                                            let _e4812 = bitcast<f32>(_e4811);
                                                            let _e4817 = _33_[(0u + 1u)];
                                                            let _e4818 = bitcast<f32>(_e4817);
                                                            let _e4823 = _33_[(0u + 2u)];
                                                            let _e4824 = bitcast<f32>(_e4823);
                                                            let _e4827 = _34_[0u];
                                                            let _e4828 = bitcast<f32>(_e4827);
                                                            let _e4833 = _34_[(0u + 1u)];
                                                            let _e4834 = bitcast<f32>(_e4833);
                                                            let _e4839 = _34_[(0u + 2u)];
                                                            let _e4840 = bitcast<f32>(_e4839);
                                                            let _e4843 = dot(vec3<f32>(_e4812, _e4818, _e4824), vec3<f32>(_e4828, _e4834, _e4840));
                                                            if (_e4843 > 0.99999976f) {
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_w_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                                _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                            } else {
                                                                if (_e4843 < -0.99999976f) {
                                                                    let _e4878 = bitcast<f32>(((bitcast<u32>(1f) & ~(2147483648u)) | (bitcast<u32>(_e4824) & 2147483648u)));
                                                                    let _e4881 = (-1f / (_e4824 + _e4878));
                                                                    let _e4889 = sin(1.5707964f);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_w_u002e_sroa_u002e_0_u002e_0_ = cos(1.5707964f);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e4889 * -(_e4818));
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_y_u002e_sroa_u002e_0_u002e_0_ = ((_e4878 + ((_e4818 * _e4818) * _e4881)) * _e4889);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e4812 * _e4818) * _e4881) * _e4889);
                                                                } else {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e4843 + 1f);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_z_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e4812, _e4818, _e4824), vec3<f32>(_e4828, _e4834, _e4840)).z;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_y_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e4812, _e4818, _e4824), vec3<f32>(_e4828, _e4834, _e4840)).y;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_x_u002e_sroa_u002e_0_u002e_0_ = cross(vec3<f32>(_e4812, _e4818, _e4824), vec3<f32>(_e4828, _e4834, _e4840)).x;
                                                                }
                                                            }
                                                            let _e4904 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e4906 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e4908 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e4910 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat17from_rotation_arc_u0023_21_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e4920 = (1f / sqrt(((_e4904 * _e4904) + ((_e4906 * _e4906) + ((_e4908 * _e4908) + (_e4910 * _e4910))))));
                                                            delta[0u] = bitcast<u32>((_e4910 * _e4920));
                                                            delta[(0u + 1u)] = bitcast<u32>((_e4908 * _e4920));
                                                            delta[(0u + 2u)] = bitcast<u32>((_e4906 * _e4920));
                                                            delta[(0u + 3u)] = bitcast<u32>((_e4904 * _e4920));
                                                            let _e4948 = storage_0_2_[((_e4501 * 20u) + _e50)];
                                                            if (_e4948 < _e4501) {
                                                                let _e4952 = ((_e4948 * 36u) + _e55);
                                                                let _e4957 = storage_0_4_[(_e4952 + 16u)];
                                                                let _e4963 = storage_0_4_[(_e4952 + 17u)];
                                                                let _e4969 = storage_0_4_[(_e4952 + 18u)];
                                                                let _e4975 = storage_0_4_[(_e4952 + 19u)];
                                                                w_u002e_sroa_u002e_0_u002e_0_1 = bitcast<f32>(_e4975);
                                                                z_u002e_sroa_u002e_0_u002e_0_1 = bitcast<f32>(_e4969);
                                                                y_u002e_sroa_u002e_0_u002e_0_1 = bitcast<f32>(_e4963);
                                                                x_u002e_sroa_u002e_0_u002e_0_1 = bitcast<f32>(_e4957);
                                                            } else {
                                                                w_u002e_sroa_u002e_0_u002e_0_1 = 1f;
                                                                z_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                                y_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                                x_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                            }
                                                            let _e4990 = w_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e4992 = z_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e4994 = y_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e4996 = x_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e5003 = ((_e4990 * _e4990) + ((_e4992 * _e4992) + ((_e4994 * _e4994) + (_e4996 * _e4996))));
                                                            let _e5005 = (-(_e4996) / _e5003);
                                                            let _e5007 = (-(_e4994) / _e5003);
                                                            let _e5009 = (-(_e4992) / _e5003);
                                                            let _e5010 = (_e4990 / _e5003);
                                                            let _e5013 = delta[0u];
                                                            let _e5014 = bitcast<f32>(_e5013);
                                                            let _e5017 = delta[(0u + 1u)];
                                                            let _e5018 = bitcast<f32>(_e5017);
                                                            let _e5021 = delta[(0u + 2u)];
                                                            let _e5022 = bitcast<f32>(_e5021);
                                                            let _e5025 = delta[(0u + 3u)];
                                                            let _e5026 = bitcast<f32>(_e5025);
                                                            let _e5033 = (((_e5022 * _e5007) + ((_e5014 * _e5010) + (_e5005 * _e5026))) - (_e5018 * _e5009));
                                                            let _e5040 = ((_e5014 * _e5009) + ((_e5007 * _e5026) + ((_e5018 * _e5010) - (_e5022 * _e5005))));
                                                            let _e5047 = ((_e5009 * _e5026) + (((_e5018 * _e5005) + (_e5022 * _e5010)) - (_e5014 * _e5007)));
                                                            let _e5054 = ((((_e5010 * _e5026) - (_e5014 * _e5005)) - (_e5018 * _e5007)) - (_e5022 * _e5009));
                                                            let _e5057 = storage_0_4_[_e4610];
                                                            let _e5058 = bitcast<f32>(_e5057);
                                                            let _e5061 = storage_0_4_[_e4615];
                                                            let _e5062 = bitcast<f32>(_e5061);
                                                            let _e5065 = storage_0_4_[_e4620];
                                                            let _e5066 = bitcast<f32>(_e5065);
                                                            let _e5069 = storage_0_4_[_e4625];
                                                            let _e5070 = bitcast<f32>(_e5069);
                                                            solved[0u] = bitcast<u32>((((_e5040 * _e5066) + ((_e5054 * _e5058) + (_e5033 * _e5070))) - (_e5047 * _e5062)));
                                                            solved[(0u + 1u)] = bitcast<u32>(((_e5047 * _e5058) + (((_e5054 * _e5062) - (_e5033 * _e5066)) + (_e5040 * _e5070))));
                                                            solved[(0u + 2u)] = bitcast<u32>(((_e5047 * _e5070) + (((_e5033 * _e5062) + (_e5054 * _e5066)) - (_e5040 * _e5058))));
                                                            solved[(0u + 3u)] = bitcast<u32>(((((_e5054 * _e5070) - (_e5033 * _e5058)) - (_e5040 * _e5062)) - (_e5047 * _e5066)));
                                                            let _e5112 = (_e4587 + 4u);
                                                            let _e5115 = storage_0_4_[_e5112];
                                                            let _e5117 = (_e4587 + 5u);
                                                            let _e5120 = storage_0_4_[_e5117];
                                                            let _e5122 = (_e4587 + 6u);
                                                            let _e5125 = storage_0_4_[_e5122];
                                                            let _e5127 = (_e4587 + 7u);
                                                            let _e5130 = storage_0_4_[_e5127];
                                                            local_1[0u] = _e5115;
                                                            local_1[(0u + 1u)] = _e5120;
                                                            local_1[(0u + 2u)] = _e5125;
                                                            local_1[(0u + 3u)] = _e5130;
                                                            if !((_e4507 >= 1f)) {
                                                                let _e5144 = local_1[0u];
                                                                let _e5145 = bitcast<f32>(_e5144);
                                                                let _e5148 = solved[0u];
                                                                let _e5149 = bitcast<f32>(_e5148);
                                                                let _e5155 = local_1[(0u + 1u)];
                                                                let _e5156 = bitcast<f32>(_e5155);
                                                                let _e5161 = solved[(0u + 1u)];
                                                                let _e5162 = bitcast<f32>(_e5161);
                                                                let _e5169 = local_1[(0u + 2u)];
                                                                let _e5170 = bitcast<f32>(_e5169);
                                                                let _e5175 = solved[(0u + 2u)];
                                                                let _e5176 = bitcast<f32>(_e5175);
                                                                let _e5183 = local_1[(0u + 3u)];
                                                                let _e5184 = bitcast<f32>(_e5183);
                                                                let _e5189 = solved[(0u + 3u)];
                                                                let _e5190 = bitcast<f32>(_e5189);
                                                                let _e5192 = ((((_e5145 * _e5149) + (_e5156 * _e5162)) + (_e5170 * _e5176)) + (_e5184 * _e5190));
                                                                if (_e5192 < 0f) {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = -(_e5190);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = -(_e5176);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = -(_e5162);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = -(_e5149);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = -(_e5192);
                                                                } else {
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_ = _e5190;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_ = _e5176;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_ = _e5162;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_ = _e5149;
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_ = _e5192;
                                                                }
                                                                let _e5211 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_ew_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5213 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_ez_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5215 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_ey_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5217 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_ex_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5219 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_dot_u002e_sroa_u002e_0_u002e_0_;
                                                                if (_e5219 > 0.9999999f) {
                                                                    let _e5223 = (1f - _e4507);
                                                                    let _e5226 = ((_e5223 * _e5145) + (_e4507 * _e5217));
                                                                    let _e5229 = ((_e5223 * _e5156) + (_e4507 * _e5215));
                                                                    let _e5232 = ((_e5223 * _e5170) + (_e4507 * _e5213));
                                                                    let _e5235 = ((_e5223 * _e5184) + (_e4507 * _e5211));
                                                                    let _e5245 = (1f / sqrt(((_e5235 * _e5235) + ((_e5232 * _e5232) + ((_e5229 * _e5229) + (_e5226 * _e5226))))));
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (_e5235 * _e5245);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (_e5232 * _e5245);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (_e5229 * _e5245);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (_e5226 * _e5245);
                                                                } else {
                                                                    let _e5254 = acos(_e5219);
                                                                    let _e5258 = sin(((1f - _e4507) * _e5254));
                                                                    let _e5260 = sin((_e4507 * _e5254));
                                                                    let _e5263 = (1f / sin(_e5254));
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_ = (((_e5184 * _e5258) + (_e5211 * _e5260)) * _e5263);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_ = (((_e5170 * _e5258) + (_e5213 * _e5260)) * _e5263);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_ = (((_e5156 * _e5258) + (_e5215 * _e5260)) * _e5263);
                                                                    _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_ = (((_e5145 * _e5258) + (_e5217 * _e5260)) * _e5263);
                                                                }
                                                                let _e5285 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_w_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5287 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_z_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5289 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_y_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e5291 = _RNvMs_NtCs_12ornis_gpu_ik4mathNtB4_4Quat5slerp_u0023_42_u002e_0_u002e_x_u002e_sroa_u002e_0_u002e_0_;
                                                                value[0u] = bitcast<u32>(_e5291);
                                                                value[(0u + 1u)] = bitcast<u32>(_e5289);
                                                                value[(0u + 2u)] = bitcast<u32>(_e5287);
                                                                value[(0u + 3u)] = bitcast<u32>(_e5285);
                                                            } else {
                                                                let _e5312 = solved[0u];
                                                                value[0u] = _e5312;
                                                                let _e5319 = solved[(0u + 1u)];
                                                                value[(0u + 1u)] = _e5319;
                                                                let _e5328 = solved[(0u + 2u)];
                                                                value[(0u + 2u)] = _e5328;
                                                                let _e5337 = solved[(0u + 3u)];
                                                                value[(0u + 3u)] = _e5337;
                                                            }
                                                            let _e5344 = value[0u];
                                                            storage_0_4_[_e5112] = _e5344;
                                                            let _e5349 = value[(0u + 1u)];
                                                            storage_0_4_[_e5117] = _e5349;
                                                            let _e5354 = value[(0u + 2u)];
                                                            storage_0_4_[_e5122] = _e5354;
                                                            let _e5359 = value[(0u + 3u)];
                                                            storage_0_4_[_e5127] = _e5359;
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
                default: {
                }
            }
            let _e5363 = (_e2251 + 1u);
            if (_e5363 == _e65) {
                break;
            } else {
                index_u002e_sroa_u002e_0_u002e_023_ = _e5363;
                continue;
            }
        }
    }
    let _e5378 = storage_0_0_[_e40];
    let _e5383 = storage_0_0_[(_e40 | 1u)];
    let _e5388 = storage_0_0_[(_e40 | 2u)];
    let _e5393 = storage_0_0_[(_e40 | 3u)];
    let _e5398 = storage_0_0_[(_e40 | 4u)];
    let _e5403 = storage_0_0_[(_e40 | 5u)];
    let _e5408 = storage_0_0_[(_e40 | 6u)];
    let _e5413 = storage_0_0_[(_e40 | 7u)];
    let _e5418 = storage_0_0_[(_e40 | 8u)];
    let _e5423 = storage_0_0_[(_e40 | 9u)];
    let _e5428 = storage_0_0_[(_e40 | 10u)];
    let _e5433 = storage_0_0_[(_e40 | 11u)];
    let _e5438 = storage_0_0_[(_e40 | 12u)];
    let _e5443 = storage_0_0_[(_e40 | 13u)];
    let _e5448 = storage_0_0_[(_e40 | 14u)];
    let _e5453 = storage_0_0_[(_e40 | 15u)];
    if _e79 {
    } else {
        joint_u002e_sroa_u002e_0_1 = 0u;
        loop {
            let _e5577 = joint_u002e_sroa_u002e_0_1;
            let _e5580 = ((_e5577 * 36u) + _e55);
            let _e5585 = storage_0_4_[(_e5580 + 8u)];
            let _e5586 = bitcast<f32>(_e5585);
            let _e5591 = storage_0_4_[(_e5580 + 9u)];
            let _e5592 = bitcast<f32>(_e5591);
            let _e5597 = storage_0_4_[(_e5580 + 10u)];
            let _e5598 = bitcast<f32>(_e5597);
            let _e5603 = storage_0_4_[(_e5580 + 4u)];
            let _e5604 = bitcast<f32>(_e5603);
            let _e5609 = storage_0_4_[(_e5580 + 5u)];
            let _e5610 = bitcast<f32>(_e5609);
            let _e5615 = storage_0_4_[(_e5580 + 6u)];
            let _e5616 = bitcast<f32>(_e5615);
            let _e5621 = storage_0_4_[(_e5580 + 7u)];
            let _e5622 = bitcast<f32>(_e5621);
            let _e5625 = storage_0_4_[_e5580];
            let _e5630 = storage_0_4_[(_e5580 + 1u)];
            let _e5635 = storage_0_4_[(_e5580 + 2u)];
            let _e5636 = (_e5604 + _e5604);
            let _e5637 = (_e5610 + _e5610);
            let _e5638 = (_e5616 + _e5616);
            let _e5639 = (_e5636 * _e5604);
            let _e5640 = (_e5637 * _e5604);
            let _e5641 = (_e5638 * _e5604);
            let _e5642 = (_e5637 * _e5610);
            let _e5643 = (_e5638 * _e5610);
            let _e5644 = (_e5638 * _e5616);
            let _e5645 = (_e5636 * _e5622);
            let _e5646 = (_e5637 * _e5622);
            let _e5647 = (_e5638 * _e5622);
            local[0u] = bitcast<u32>(((1f - (_e5642 + _e5644)) * _e5586));
            local[(0u + 1u)] = bitcast<u32>(((_e5640 + _e5647) * _e5586));
            local[(0u + 2u)] = bitcast<u32>(((_e5641 - _e5646) * _e5586));
            local[(0u + 3u)] = bitcast<u32>((_e5586 * 0f));
            local[(0u + 4u)] = bitcast<u32>(((_e5640 - _e5647) * _e5592));
            local[(0u + 5u)] = bitcast<u32>(((1f - (_e5639 + _e5644)) * _e5592));
            local[(0u + 6u)] = bitcast<u32>(((_e5643 + _e5645) * _e5592));
            local[(0u + 7u)] = bitcast<u32>((_e5592 * 0f));
            local[(0u + 8u)] = bitcast<u32>(((_e5641 + _e5646) * _e5598));
            local[(0u + 9u)] = bitcast<u32>(((_e5643 - _e5645) * _e5598));
            local[(0u + 10u)] = bitcast<u32>(((1f - (_e5639 + _e5642)) * _e5598));
            local[(0u + 11u)] = bitcast<u32>((_e5598 * 0f));
            local[(0u + 12u)] = _e5625;
            local[(0u + 13u)] = _e5630;
            local[(0u + 14u)] = _e5635;
            local[(0u + 15u)] = bitcast<u32>(1f);
            let _e5729 = storage_0_2_[((_e5577 * 20u) + _e50)];
            if (_e5729 < _e5577) {
                let _e5733 = ((_e5729 << 5u) + _e77);
                let _e5736 = storage_0_5_[_e5733];
                let _e5741 = storage_0_5_[(_e5733 | 1u)];
                let _e5746 = storage_0_5_[(_e5733 | 2u)];
                let _e5751 = storage_0_5_[(_e5733 | 3u)];
                let _e5756 = storage_0_5_[(_e5733 | 4u)];
                let _e5761 = storage_0_5_[(_e5733 | 5u)];
                let _e5766 = storage_0_5_[(_e5733 | 6u)];
                let _e5771 = storage_0_5_[(_e5733 | 7u)];
                let _e5776 = storage_0_5_[(_e5733 | 8u)];
                let _e5781 = storage_0_5_[(_e5733 | 9u)];
                let _e5786 = storage_0_5_[(_e5733 | 10u)];
                let _e5791 = storage_0_5_[(_e5733 | 11u)];
                let _e5796 = storage_0_5_[(_e5733 | 12u)];
                let _e5801 = storage_0_5_[(_e5733 | 13u)];
                let _e5806 = storage_0_5_[(_e5733 | 14u)];
                let _e5811 = storage_0_5_[(_e5733 | 15u)];
                _21_[0u] = _e5736;
                _21_[(0u + 1u)] = _e5741;
                _21_[(0u + 2u)] = _e5746;
                _21_[(0u + 3u)] = _e5751;
                _21_[(0u + 4u)] = _e5756;
                _21_[(0u + 5u)] = _e5761;
                _21_[(0u + 6u)] = _e5766;
                _21_[(0u + 7u)] = _e5771;
                _21_[(0u + 8u)] = _e5776;
                _21_[(0u + 9u)] = _e5781;
                _21_[(0u + 10u)] = _e5786;
                _21_[(0u + 11u)] = _e5791;
                _21_[(0u + 12u)] = _e5796;
                _21_[(0u + 13u)] = _e5801;
                _21_[(0u + 14u)] = _e5806;
                _21_[(0u + 15u)] = _e5811;
                let _e5846 = _21_[0u];
                let _e5847 = bitcast<f32>(_e5846);
                let _e5852 = _21_[(0u + 1u)];
                let _e5853 = bitcast<f32>(_e5852);
                let _e5858 = _21_[(0u + 2u)];
                let _e5859 = bitcast<f32>(_e5858);
                let _e5864 = _21_[(0u + 3u)];
                let _e5865 = bitcast<f32>(_e5864);
                let _e5870 = _21_[(0u + 4u)];
                let _e5871 = bitcast<f32>(_e5870);
                let _e5876 = _21_[(0u + 5u)];
                let _e5877 = bitcast<f32>(_e5876);
                let _e5882 = _21_[(0u + 6u)];
                let _e5883 = bitcast<f32>(_e5882);
                let _e5888 = _21_[(0u + 7u)];
                let _e5889 = bitcast<f32>(_e5888);
                let _e5894 = _21_[(0u + 8u)];
                let _e5895 = bitcast<f32>(_e5894);
                let _e5900 = _21_[(0u + 9u)];
                let _e5901 = bitcast<f32>(_e5900);
                let _e5906 = _21_[(0u + 10u)];
                let _e5907 = bitcast<f32>(_e5906);
                let _e5912 = _21_[(0u + 11u)];
                let _e5913 = bitcast<f32>(_e5912);
                let _e5918 = _21_[(0u + 12u)];
                let _e5919 = bitcast<f32>(_e5918);
                let _e5924 = _21_[(0u + 13u)];
                let _e5925 = bitcast<f32>(_e5924);
                let _e5930 = _21_[(0u + 14u)];
                let _e5931 = bitcast<f32>(_e5930);
                let _e5936 = _21_[(0u + 15u)];
                let _e5937 = bitcast<f32>(_e5936);
                let _e5940 = local[0u];
                let _e5941 = bitcast<f32>(_e5940);
                let _e5947 = local[(0u + 1u)];
                let _e5948 = bitcast<f32>(_e5947);
                let _e5955 = local[(0u + 2u)];
                let _e5956 = bitcast<f32>(_e5955);
                let _e5963 = local[(0u + 3u)];
                let _e5964 = bitcast<f32>(_e5963);
                let _e5992 = local[(0u + 4u)];
                let _e5993 = bitcast<f32>(_e5992);
                let _e5998 = local[(0u + 5u)];
                let _e5999 = bitcast<f32>(_e5998);
                let _e6004 = local[(0u + 6u)];
                let _e6005 = bitcast<f32>(_e6004);
                let _e6010 = local[(0u + 7u)];
                let _e6011 = bitcast<f32>(_e6010);
                let _e6044 = local[(0u + 8u)];
                let _e6045 = bitcast<f32>(_e6044);
                let _e6050 = local[(0u + 9u)];
                let _e6051 = bitcast<f32>(_e6050);
                let _e6056 = local[(0u + 10u)];
                let _e6057 = bitcast<f32>(_e6056);
                let _e6062 = local[(0u + 11u)];
                let _e6063 = bitcast<f32>(_e6062);
                let _e6096 = local[(0u + 12u)];
                let _e6097 = bitcast<f32>(_e6096);
                let _e6102 = local[(0u + 13u)];
                let _e6103 = bitcast<f32>(_e6102);
                let _e6108 = local[(0u + 14u)];
                let _e6109 = bitcast<f32>(_e6108);
                let _e6114 = local[(0u + 15u)];
                let _e6115 = bitcast<f32>(_e6114);
                model[0u] = bitcast<u32>(((((_e5847 * _e5941) + (_e5871 * _e5948)) + (_e5895 * _e5956)) + (_e5919 * _e5964)));
                model[(0u + 1u)] = bitcast<u32>(((((_e5853 * _e5941) + (_e5877 * _e5948)) + (_e5901 * _e5956)) + (_e5925 * _e5964)));
                model[(0u + 2u)] = bitcast<u32>(((((_e5859 * _e5941) + (_e5883 * _e5948)) + (_e5907 * _e5956)) + (_e5931 * _e5964)));
                model[(0u + 3u)] = bitcast<u32>(((((_e5865 * _e5941) + (_e5889 * _e5948)) + (_e5913 * _e5956)) + (_e5937 * _e5964)));
                model[(0u + 4u)] = bitcast<u32>(((((_e5847 * _e5993) + (_e5871 * _e5999)) + (_e5895 * _e6005)) + (_e5919 * _e6011)));
                model[(0u + 5u)] = bitcast<u32>(((((_e5853 * _e5993) + (_e5877 * _e5999)) + (_e5901 * _e6005)) + (_e5925 * _e6011)));
                model[(0u + 6u)] = bitcast<u32>(((((_e5859 * _e5993) + (_e5883 * _e5999)) + (_e5907 * _e6005)) + (_e5931 * _e6011)));
                model[(0u + 7u)] = bitcast<u32>(((((_e5865 * _e5993) + (_e5889 * _e5999)) + (_e5913 * _e6005)) + (_e5937 * _e6011)));
                model[(0u + 8u)] = bitcast<u32>(((((_e5847 * _e6045) + (_e5871 * _e6051)) + (_e5895 * _e6057)) + (_e5919 * _e6063)));
                model[(0u + 9u)] = bitcast<u32>(((((_e5853 * _e6045) + (_e5877 * _e6051)) + (_e5901 * _e6057)) + (_e5925 * _e6063)));
                model[(0u + 10u)] = bitcast<u32>(((((_e5859 * _e6045) + (_e5883 * _e6051)) + (_e5907 * _e6057)) + (_e5931 * _e6063)));
                model[(0u + 11u)] = bitcast<u32>(((((_e5865 * _e6045) + (_e5889 * _e6051)) + (_e5913 * _e6057)) + (_e5937 * _e6063)));
                model[(0u + 12u)] = bitcast<u32>(((((_e5847 * _e6097) + (_e5871 * _e6103)) + (_e5895 * _e6109)) + (_e5919 * _e6115)));
                model[(0u + 13u)] = bitcast<u32>(((((_e5853 * _e6097) + (_e5877 * _e6103)) + (_e5901 * _e6109)) + (_e5925 * _e6115)));
                model[(0u + 14u)] = bitcast<u32>(((((_e5859 * _e6097) + (_e5883 * _e6103)) + (_e5907 * _e6109)) + (_e5931 * _e6115)));
                model[(0u + 15u)] = bitcast<u32>(((((_e5865 * _e6097) + (_e5889 * _e6103)) + (_e5913 * _e6109)) + (_e5937 * _e6115)));
            } else {
                unnamed[0u] = _e5378;
                unnamed[(0u + 1u)] = _e5383;
                unnamed[(0u + 2u)] = _e5388;
                unnamed[(0u + 3u)] = _e5393;
                unnamed[(0u + 4u)] = _e5398;
                unnamed[(0u + 5u)] = _e5403;
                unnamed[(0u + 6u)] = _e5408;
                unnamed[(0u + 7u)] = _e5413;
                unnamed[(0u + 8u)] = _e5418;
                unnamed[(0u + 9u)] = _e5423;
                unnamed[(0u + 10u)] = _e5428;
                unnamed[(0u + 11u)] = _e5433;
                unnamed[(0u + 12u)] = _e5438;
                unnamed[(0u + 13u)] = _e5443;
                unnamed[(0u + 14u)] = _e5448;
                unnamed[(0u + 15u)] = _e5453;
                let _e6256 = unnamed[0u];
                let _e6257 = bitcast<f32>(_e6256);
                let _e6262 = unnamed[(0u + 1u)];
                let _e6263 = bitcast<f32>(_e6262);
                let _e6268 = unnamed[(0u + 2u)];
                let _e6269 = bitcast<f32>(_e6268);
                let _e6274 = unnamed[(0u + 3u)];
                let _e6275 = bitcast<f32>(_e6274);
                let _e6280 = unnamed[(0u + 4u)];
                let _e6281 = bitcast<f32>(_e6280);
                let _e6286 = unnamed[(0u + 5u)];
                let _e6287 = bitcast<f32>(_e6286);
                let _e6292 = unnamed[(0u + 6u)];
                let _e6293 = bitcast<f32>(_e6292);
                let _e6298 = unnamed[(0u + 7u)];
                let _e6299 = bitcast<f32>(_e6298);
                let _e6304 = unnamed[(0u + 8u)];
                let _e6305 = bitcast<f32>(_e6304);
                let _e6310 = unnamed[(0u + 9u)];
                let _e6311 = bitcast<f32>(_e6310);
                let _e6316 = unnamed[(0u + 10u)];
                let _e6317 = bitcast<f32>(_e6316);
                let _e6322 = unnamed[(0u + 11u)];
                let _e6323 = bitcast<f32>(_e6322);
                let _e6328 = unnamed[(0u + 12u)];
                let _e6329 = bitcast<f32>(_e6328);
                let _e6334 = unnamed[(0u + 13u)];
                let _e6335 = bitcast<f32>(_e6334);
                let _e6340 = unnamed[(0u + 14u)];
                let _e6341 = bitcast<f32>(_e6340);
                let _e6346 = unnamed[(0u + 15u)];
                let _e6347 = bitcast<f32>(_e6346);
                let _e6350 = local[0u];
                let _e6351 = bitcast<f32>(_e6350);
                let _e6357 = local[(0u + 1u)];
                let _e6358 = bitcast<f32>(_e6357);
                let _e6365 = local[(0u + 2u)];
                let _e6366 = bitcast<f32>(_e6365);
                let _e6373 = local[(0u + 3u)];
                let _e6374 = bitcast<f32>(_e6373);
                let _e6402 = local[(0u + 4u)];
                let _e6403 = bitcast<f32>(_e6402);
                let _e6408 = local[(0u + 5u)];
                let _e6409 = bitcast<f32>(_e6408);
                let _e6414 = local[(0u + 6u)];
                let _e6415 = bitcast<f32>(_e6414);
                let _e6420 = local[(0u + 7u)];
                let _e6421 = bitcast<f32>(_e6420);
                let _e6454 = local[(0u + 8u)];
                let _e6455 = bitcast<f32>(_e6454);
                let _e6460 = local[(0u + 9u)];
                let _e6461 = bitcast<f32>(_e6460);
                let _e6466 = local[(0u + 10u)];
                let _e6467 = bitcast<f32>(_e6466);
                let _e6472 = local[(0u + 11u)];
                let _e6473 = bitcast<f32>(_e6472);
                let _e6506 = local[(0u + 12u)];
                let _e6507 = bitcast<f32>(_e6506);
                let _e6512 = local[(0u + 13u)];
                let _e6513 = bitcast<f32>(_e6512);
                let _e6518 = local[(0u + 14u)];
                let _e6519 = bitcast<f32>(_e6518);
                let _e6524 = local[(0u + 15u)];
                let _e6525 = bitcast<f32>(_e6524);
                model[0u] = bitcast<u32>(((((_e6257 * _e6351) + (_e6281 * _e6358)) + (_e6305 * _e6366)) + (_e6329 * _e6374)));
                model[(0u + 1u)] = bitcast<u32>(((((_e6263 * _e6351) + (_e6287 * _e6358)) + (_e6311 * _e6366)) + (_e6335 * _e6374)));
                model[(0u + 2u)] = bitcast<u32>(((((_e6269 * _e6351) + (_e6293 * _e6358)) + (_e6317 * _e6366)) + (_e6341 * _e6374)));
                model[(0u + 3u)] = bitcast<u32>(((((_e6275 * _e6351) + (_e6299 * _e6358)) + (_e6323 * _e6366)) + (_e6347 * _e6374)));
                model[(0u + 4u)] = bitcast<u32>(((((_e6257 * _e6403) + (_e6281 * _e6409)) + (_e6305 * _e6415)) + (_e6329 * _e6421)));
                model[(0u + 5u)] = bitcast<u32>(((((_e6263 * _e6403) + (_e6287 * _e6409)) + (_e6311 * _e6415)) + (_e6335 * _e6421)));
                model[(0u + 6u)] = bitcast<u32>(((((_e6269 * _e6403) + (_e6293 * _e6409)) + (_e6317 * _e6415)) + (_e6341 * _e6421)));
                model[(0u + 7u)] = bitcast<u32>(((((_e6275 * _e6403) + (_e6299 * _e6409)) + (_e6323 * _e6415)) + (_e6347 * _e6421)));
                model[(0u + 8u)] = bitcast<u32>(((((_e6257 * _e6455) + (_e6281 * _e6461)) + (_e6305 * _e6467)) + (_e6329 * _e6473)));
                model[(0u + 9u)] = bitcast<u32>(((((_e6263 * _e6455) + (_e6287 * _e6461)) + (_e6311 * _e6467)) + (_e6335 * _e6473)));
                model[(0u + 10u)] = bitcast<u32>(((((_e6269 * _e6455) + (_e6293 * _e6461)) + (_e6317 * _e6467)) + (_e6341 * _e6473)));
                model[(0u + 11u)] = bitcast<u32>(((((_e6275 * _e6455) + (_e6299 * _e6461)) + (_e6323 * _e6467)) + (_e6347 * _e6473)));
                model[(0u + 12u)] = bitcast<u32>(((((_e6257 * _e6507) + (_e6281 * _e6513)) + (_e6305 * _e6519)) + (_e6329 * _e6525)));
                model[(0u + 13u)] = bitcast<u32>(((((_e6263 * _e6507) + (_e6287 * _e6513)) + (_e6311 * _e6519)) + (_e6335 * _e6525)));
                model[(0u + 14u)] = bitcast<u32>(((((_e6269 * _e6507) + (_e6293 * _e6513)) + (_e6317 * _e6519)) + (_e6341 * _e6525)));
                model[(0u + 15u)] = bitcast<u32>(((((_e6275 * _e6507) + (_e6299 * _e6513)) + (_e6323 * _e6519)) + (_e6347 * _e6525)));
            }
            let _e6634 = model[(0u + 3u)];
            let _e6637 = model[(0u + 2u)];
            let _e6640 = model[(0u + 1u)];
            let _e6643 = model[0u];
            let _e6646 = model[(0u + 15u)];
            let _e6649 = model[(0u + 14u)];
            let _e6652 = model[(0u + 13u)];
            let _e6655 = model[(0u + 12u)];
            let _e6658 = model[(0u + 11u)];
            let _e6661 = model[(0u + 10u)];
            let _e6664 = model[(0u + 9u)];
            let _e6667 = model[(0u + 8u)];
            let _e6670 = model[(0u + 7u)];
            let _e6673 = model[(0u + 6u)];
            let _e6676 = model[(0u + 5u)];
            let _e6679 = model[(0u + 4u)];
            let _e6682 = ((_e5577 << 5u) + _e77);
            storage_0_5_[_e6682] = _e6643;
            storage_0_5_[(_e6682 | 1u)] = _e6640;
            storage_0_5_[(_e6682 | 2u)] = _e6637;
            storage_0_5_[(_e6682 | 3u)] = _e6634;
            storage_0_5_[(_e6682 | 4u)] = _e6679;
            storage_0_5_[(_e6682 | 5u)] = _e6676;
            storage_0_5_[(_e6682 | 6u)] = _e6673;
            storage_0_5_[(_e6682 | 7u)] = _e6670;
            storage_0_5_[(_e6682 | 8u)] = _e6667;
            storage_0_5_[(_e6682 | 9u)] = _e6664;
            storage_0_5_[(_e6682 | 10u)] = _e6661;
            storage_0_5_[(_e6682 | 11u)] = _e6658;
            storage_0_5_[(_e6682 | 12u)] = _e6655;
            storage_0_5_[(_e6682 | 13u)] = _e6652;
            storage_0_5_[(_e6682 | 14u)] = _e6649;
            storage_0_5_[(_e6682 | 15u)] = _e6646;
            let _e6746 = (_e5577 + 1u);
            if (_e6746 == _e70) {
                break;
            } else {
                joint_u002e_sroa_u002e_0_1 = _e6746;
                continue;
            }
        }
        joint_u002e_sroa_u002e_0_ = 0u;
        loop {
            let _e6884 = joint_u002e_sroa_u002e_0_;
            let _e6887 = ((_e6884 << 5u) + _e77);
            let _e6890 = storage_0_5_[_e6887];
            let _e6892 = (_e6887 | 1u);
            let _e6895 = storage_0_5_[_e6892];
            let _e6897 = (_e6887 | 2u);
            let _e6900 = storage_0_5_[_e6897];
            let _e6902 = (_e6887 | 3u);
            let _e6905 = storage_0_5_[_e6902];
            let _e6907 = (_e6887 | 4u);
            let _e6910 = storage_0_5_[_e6907];
            let _e6912 = (_e6887 | 5u);
            let _e6915 = storage_0_5_[_e6912];
            let _e6917 = (_e6887 | 6u);
            let _e6920 = storage_0_5_[_e6917];
            let _e6922 = (_e6887 | 7u);
            let _e6925 = storage_0_5_[_e6922];
            let _e6927 = (_e6887 | 8u);
            let _e6930 = storage_0_5_[_e6927];
            let _e6932 = (_e6887 | 9u);
            let _e6935 = storage_0_5_[_e6932];
            let _e6937 = (_e6887 | 10u);
            let _e6940 = storage_0_5_[_e6937];
            let _e6942 = (_e6887 | 11u);
            let _e6945 = storage_0_5_[_e6942];
            let _e6947 = (_e6887 | 12u);
            let _e6950 = storage_0_5_[_e6947];
            let _e6952 = (_e6887 | 13u);
            let _e6955 = storage_0_5_[_e6952];
            let _e6957 = (_e6887 | 14u);
            let _e6960 = storage_0_5_[_e6957];
            let _e6962 = (_e6887 | 15u);
            let _e6965 = storage_0_5_[_e6962];
            model1_[0u] = _e6890;
            model1_[(0u + 1u)] = _e6895;
            model1_[(0u + 2u)] = _e6900;
            model1_[(0u + 3u)] = _e6905;
            model1_[(0u + 4u)] = _e6910;
            model1_[(0u + 5u)] = _e6915;
            model1_[(0u + 6u)] = _e6920;
            model1_[(0u + 7u)] = _e6925;
            model1_[(0u + 8u)] = _e6930;
            model1_[(0u + 9u)] = _e6935;
            model1_[(0u + 10u)] = _e6940;
            model1_[(0u + 11u)] = _e6945;
            model1_[(0u + 12u)] = _e6950;
            model1_[(0u + 13u)] = _e6955;
            model1_[(0u + 14u)] = _e6960;
            model1_[(0u + 15u)] = _e6965;
            let _e7000 = ((_e6884 * 20u) + _e50);
            let _e7005 = storage_0_2_[(_e7000 + 4u)];
            let _e7010 = storage_0_2_[(_e7000 + 5u)];
            let _e7015 = storage_0_2_[(_e7000 + 6u)];
            let _e7020 = storage_0_2_[(_e7000 + 7u)];
            let _e7025 = storage_0_2_[(_e7000 + 8u)];
            let _e7030 = storage_0_2_[(_e7000 + 9u)];
            let _e7035 = storage_0_2_[(_e7000 + 10u)];
            let _e7040 = storage_0_2_[(_e7000 + 11u)];
            let _e7045 = storage_0_2_[(_e7000 + 12u)];
            let _e7050 = storage_0_2_[(_e7000 + 13u)];
            let _e7055 = storage_0_2_[(_e7000 + 14u)];
            let _e7060 = storage_0_2_[(_e7000 + 15u)];
            let _e7065 = storage_0_2_[(_e7000 + 16u)];
            let _e7070 = storage_0_2_[(_e7000 + 17u)];
            let _e7075 = storage_0_2_[(_e7000 + 18u)];
            let _e7080 = storage_0_2_[(_e7000 + 19u)];
            inverse_bind[0u] = _e7005;
            inverse_bind[(0u + 1u)] = _e7010;
            inverse_bind[(0u + 2u)] = _e7015;
            inverse_bind[(0u + 3u)] = _e7020;
            inverse_bind[(0u + 4u)] = _e7025;
            inverse_bind[(0u + 5u)] = _e7030;
            inverse_bind[(0u + 6u)] = _e7035;
            inverse_bind[(0u + 7u)] = _e7040;
            inverse_bind[(0u + 8u)] = _e7045;
            inverse_bind[(0u + 9u)] = _e7050;
            inverse_bind[(0u + 10u)] = _e7055;
            inverse_bind[(0u + 11u)] = _e7060;
            inverse_bind[(0u + 12u)] = _e7065;
            inverse_bind[(0u + 13u)] = _e7070;
            inverse_bind[(0u + 14u)] = _e7075;
            inverse_bind[(0u + 15u)] = _e7080;
            let _e7115 = model1_[0u];
            let _e7116 = bitcast<f32>(_e7115);
            let _e7121 = model1_[(0u + 1u)];
            let _e7122 = bitcast<f32>(_e7121);
            let _e7127 = model1_[(0u + 2u)];
            let _e7128 = bitcast<f32>(_e7127);
            let _e7133 = model1_[(0u + 3u)];
            let _e7134 = bitcast<f32>(_e7133);
            let _e7139 = model1_[(0u + 4u)];
            let _e7140 = bitcast<f32>(_e7139);
            let _e7145 = model1_[(0u + 5u)];
            let _e7146 = bitcast<f32>(_e7145);
            let _e7151 = model1_[(0u + 6u)];
            let _e7152 = bitcast<f32>(_e7151);
            let _e7157 = model1_[(0u + 7u)];
            let _e7158 = bitcast<f32>(_e7157);
            let _e7163 = model1_[(0u + 8u)];
            let _e7164 = bitcast<f32>(_e7163);
            let _e7169 = model1_[(0u + 9u)];
            let _e7170 = bitcast<f32>(_e7169);
            let _e7175 = model1_[(0u + 10u)];
            let _e7176 = bitcast<f32>(_e7175);
            let _e7181 = model1_[(0u + 11u)];
            let _e7182 = bitcast<f32>(_e7181);
            let _e7187 = model1_[(0u + 12u)];
            let _e7188 = bitcast<f32>(_e7187);
            let _e7193 = model1_[(0u + 13u)];
            let _e7194 = bitcast<f32>(_e7193);
            let _e7199 = model1_[(0u + 14u)];
            let _e7200 = bitcast<f32>(_e7199);
            let _e7205 = model1_[(0u + 15u)];
            let _e7206 = bitcast<f32>(_e7205);
            let _e7209 = inverse_bind[0u];
            let _e7210 = bitcast<f32>(_e7209);
            let _e7216 = inverse_bind[(0u + 1u)];
            let _e7217 = bitcast<f32>(_e7216);
            let _e7224 = inverse_bind[(0u + 2u)];
            let _e7225 = bitcast<f32>(_e7224);
            let _e7232 = inverse_bind[(0u + 3u)];
            let _e7233 = bitcast<f32>(_e7232);
            let _e7261 = inverse_bind[(0u + 4u)];
            let _e7262 = bitcast<f32>(_e7261);
            let _e7267 = inverse_bind[(0u + 5u)];
            let _e7268 = bitcast<f32>(_e7267);
            let _e7273 = inverse_bind[(0u + 6u)];
            let _e7274 = bitcast<f32>(_e7273);
            let _e7279 = inverse_bind[(0u + 7u)];
            let _e7280 = bitcast<f32>(_e7279);
            let _e7313 = inverse_bind[(0u + 8u)];
            let _e7314 = bitcast<f32>(_e7313);
            let _e7319 = inverse_bind[(0u + 9u)];
            let _e7320 = bitcast<f32>(_e7319);
            let _e7325 = inverse_bind[(0u + 10u)];
            let _e7326 = bitcast<f32>(_e7325);
            let _e7331 = inverse_bind[(0u + 11u)];
            let _e7332 = bitcast<f32>(_e7331);
            let _e7365 = inverse_bind[(0u + 12u)];
            let _e7366 = bitcast<f32>(_e7365);
            let _e7371 = inverse_bind[(0u + 13u)];
            let _e7372 = bitcast<f32>(_e7371);
            let _e7377 = inverse_bind[(0u + 14u)];
            let _e7378 = bitcast<f32>(_e7377);
            let _e7383 = inverse_bind[(0u + 15u)];
            let _e7384 = bitcast<f32>(_e7383);
            skin[0u] = bitcast<u32>(((((_e7116 * _e7210) + (_e7140 * _e7217)) + (_e7164 * _e7225)) + (_e7188 * _e7233)));
            skin[(0u + 1u)] = bitcast<u32>(((((_e7122 * _e7210) + (_e7146 * _e7217)) + (_e7170 * _e7225)) + (_e7194 * _e7233)));
            skin[(0u + 2u)] = bitcast<u32>(((((_e7128 * _e7210) + (_e7152 * _e7217)) + (_e7176 * _e7225)) + (_e7200 * _e7233)));
            skin[(0u + 3u)] = bitcast<u32>(((((_e7134 * _e7210) + (_e7158 * _e7217)) + (_e7182 * _e7225)) + (_e7206 * _e7233)));
            skin[(0u + 4u)] = bitcast<u32>(((((_e7116 * _e7262) + (_e7140 * _e7268)) + (_e7164 * _e7274)) + (_e7188 * _e7280)));
            skin[(0u + 5u)] = bitcast<u32>(((((_e7122 * _e7262) + (_e7146 * _e7268)) + (_e7170 * _e7274)) + (_e7194 * _e7280)));
            skin[(0u + 6u)] = bitcast<u32>(((((_e7128 * _e7262) + (_e7152 * _e7268)) + (_e7176 * _e7274)) + (_e7200 * _e7280)));
            skin[(0u + 7u)] = bitcast<u32>(((((_e7134 * _e7262) + (_e7158 * _e7268)) + (_e7182 * _e7274)) + (_e7206 * _e7280)));
            skin[(0u + 8u)] = bitcast<u32>(((((_e7116 * _e7314) + (_e7140 * _e7320)) + (_e7164 * _e7326)) + (_e7188 * _e7332)));
            skin[(0u + 9u)] = bitcast<u32>(((((_e7122 * _e7314) + (_e7146 * _e7320)) + (_e7170 * _e7326)) + (_e7194 * _e7332)));
            skin[(0u + 10u)] = bitcast<u32>(((((_e7128 * _e7314) + (_e7152 * _e7320)) + (_e7176 * _e7326)) + (_e7200 * _e7332)));
            skin[(0u + 11u)] = bitcast<u32>(((((_e7134 * _e7314) + (_e7158 * _e7320)) + (_e7182 * _e7326)) + (_e7206 * _e7332)));
            skin[(0u + 12u)] = bitcast<u32>(((((_e7116 * _e7366) + (_e7140 * _e7372)) + (_e7164 * _e7378)) + (_e7188 * _e7384)));
            skin[(0u + 13u)] = bitcast<u32>(((((_e7122 * _e7366) + (_e7146 * _e7372)) + (_e7170 * _e7378)) + (_e7194 * _e7384)));
            skin[(0u + 14u)] = bitcast<u32>(((((_e7128 * _e7366) + (_e7152 * _e7372)) + (_e7176 * _e7378)) + (_e7200 * _e7384)));
            skin[(0u + 15u)] = bitcast<u32>(((((_e7134 * _e7366) + (_e7158 * _e7372)) + (_e7182 * _e7378)) + (_e7206 * _e7384)));
            let _e7493 = skin[(0u + 15u)];
            let _e7496 = skin[(0u + 14u)];
            let _e7499 = skin[(0u + 13u)];
            let _e7502 = skin[(0u + 12u)];
            let _e7505 = skin[(0u + 11u)];
            let _e7508 = skin[(0u + 10u)];
            let _e7511 = skin[(0u + 9u)];
            let _e7514 = skin[(0u + 8u)];
            let _e7517 = skin[(0u + 7u)];
            let _e7520 = skin[(0u + 6u)];
            let _e7523 = skin[(0u + 5u)];
            let _e7526 = skin[(0u + 4u)];
            let _e7529 = skin[(0u + 3u)];
            let _e7532 = skin[(0u + 2u)];
            let _e7535 = skin[(0u + 1u)];
            let _e7538 = skin[0u];
            storage_0_5_[_e6887] = _e7538;
            storage_0_5_[_e6892] = _e7535;
            storage_0_5_[_e6897] = _e7532;
            storage_0_5_[_e6902] = _e7529;
            storage_0_5_[_e6907] = _e7526;
            storage_0_5_[_e6912] = _e7523;
            storage_0_5_[_e6917] = _e7520;
            storage_0_5_[_e6922] = _e7517;
            storage_0_5_[_e6927] = _e7514;
            storage_0_5_[_e6932] = _e7511;
            storage_0_5_[_e6937] = _e7508;
            storage_0_5_[_e6942] = _e7505;
            storage_0_5_[_e6947] = _e7502;
            storage_0_5_[_e6952] = _e7499;
            storage_0_5_[_e6957] = _e7496;
            storage_0_5_[_e6962] = _e7493;
            let _e7573 = skin[0u];
            let _e7574 = bitcast<f32>(_e7573);
            let _e7579 = skin[(0u + 1u)];
            let _e7580 = bitcast<f32>(_e7579);
            let _e7585 = skin[(0u + 2u)];
            let _e7586 = bitcast<f32>(_e7585);
            let _e7591 = skin[(0u + 4u)];
            let _e7592 = bitcast<f32>(_e7591);
            let _e7597 = skin[(0u + 5u)];
            let _e7598 = bitcast<f32>(_e7597);
            let _e7603 = skin[(0u + 6u)];
            let _e7604 = bitcast<f32>(_e7603);
            let _e7609 = skin[(0u + 8u)];
            let _e7610 = bitcast<f32>(_e7609);
            let _e7615 = skin[(0u + 9u)];
            let _e7616 = bitcast<f32>(_e7615);
            let _e7621 = skin[(0u + 10u)];
            let _e7622 = bitcast<f32>(_e7621);
            let _e7637 = dot(vec3<f32>(cross(vec3<f32>(_e7574, _e7580, _e7586), vec3<f32>(_e7592, _e7598, _e7604)).x, cross(vec3<f32>(_e7574, _e7580, _e7586), vec3<f32>(_e7592, _e7598, _e7604)).y, cross(vec3<f32>(_e7574, _e7580, _e7586), vec3<f32>(_e7592, _e7598, _e7604)).z), vec3<f32>(_e7610, _e7616, _e7622));
            let _e7650 = select((1f / _e7637), 0f, (!((abs(_e7637) <= 3.4028235e38f)) | !((abs(_e7637) >= 0.000000000001f))));
            if (_e7650 == 0f) {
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
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e7574, _e7580, _e7586), vec3<f32>(_e7592, _e7598, _e7604)).z * _e7650);
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e7574, _e7580, _e7586), vec3<f32>(_e7592, _e7598, _e7604)).y * _e7650);
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e7574, _e7580, _e7586), vec3<f32>(_e7592, _e7598, _e7604)).x * _e7650);
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_ = (_e7650 * cross(vec3<f32>(_e7610, _e7616, _e7622), vec3<f32>(_e7574, _e7580, _e7586)).z);
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_ = (_e7650 * cross(vec3<f32>(_e7610, _e7616, _e7622), vec3<f32>(_e7574, _e7580, _e7586)).y);
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_ = (_e7650 * cross(vec3<f32>(_e7610, _e7616, _e7622), vec3<f32>(_e7574, _e7580, _e7586)).x);
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_ = (_e7650 * cross(vec3<f32>(_e7592, _e7598, _e7604), vec3<f32>(_e7610, _e7616, _e7622)).z);
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e7592, _e7598, _e7604), vec3<f32>(_e7610, _e7616, _e7622)).y * _e7650);
                _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_ = (cross(vec3<f32>(_e7592, _e7598, _e7604), vec3<f32>(_e7610, _e7616, _e7622)).x * _e7650);
            }
            let _e7714 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zz_u002e_sroa_u002e_0_u002e_0_;
            let _e7716 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zy_u002e_sroa_u002e_0_u002e_0_;
            let _e7718 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_zx_u002e_sroa_u002e_0_u002e_0_;
            let _e7720 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yz_u002e_sroa_u002e_0_u002e_0_;
            let _e7722 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yy_u002e_sroa_u002e_0_u002e_0_;
            let _e7724 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_yx_u002e_sroa_u002e_0_u002e_0_;
            let _e7726 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xz_u002e_sroa_u002e_0_u002e_0_;
            let _e7728 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xy_u002e_sroa_u002e_0_u002e_0_;
            let _e7730 = _RNvMs2_NtCs_12ornis_gpu_ik4mathNtB5_2M413normal_matrix_u0023_33_u002e_xx_u002e_sroa_u002e_0_u002e_0_;
            _43_[0u] = bitcast<u32>(_e7730);
            _43_[(0u + 1u)] = bitcast<u32>(_e7728);
            _43_[(0u + 2u)] = bitcast<u32>(_e7726);
            _43_[(0u + 3u)] = bitcast<u32>(0f);
            _43_[(0u + 4u)] = bitcast<u32>(_e7724);
            _43_[(0u + 5u)] = bitcast<u32>(_e7722);
            _43_[(0u + 6u)] = bitcast<u32>(_e7720);
            _43_[(0u + 7u)] = bitcast<u32>(0f);
            _43_[(0u + 8u)] = bitcast<u32>(_e7718);
            _43_[(0u + 9u)] = bitcast<u32>(_e7716);
            _43_[(0u + 10u)] = bitcast<u32>(_e7714);
            let _e7787 = (0u + 11u);
            _43_[_e7787] = 0u;
            _43_[(_e7787 + 1u)] = 0u;
            _43_[(_e7787 + 2u)] = 0u;
            _43_[(_e7787 + 3u)] = 0u;
            _43_[(0u + 15u)] = bitcast<u32>(1f);
            let _e7811 = _43_[(0u + 3u)];
            let _e7814 = _43_[(0u + 2u)];
            let _e7817 = _43_[(0u + 1u)];
            let _e7820 = _43_[0u];
            let _e7823 = _43_[(0u + 15u)];
            let _e7826 = _43_[(0u + 14u)];
            let _e7829 = _43_[(0u + 13u)];
            let _e7832 = _43_[(0u + 12u)];
            let _e7835 = _43_[(0u + 11u)];
            let _e7838 = _43_[(0u + 10u)];
            let _e7841 = _43_[(0u + 9u)];
            let _e7844 = _43_[(0u + 8u)];
            let _e7847 = _43_[(0u + 7u)];
            let _e7850 = _43_[(0u + 6u)];
            let _e7853 = _43_[(0u + 5u)];
            let _e7856 = _43_[(0u + 4u)];
            storage_0_5_[(_e6887 | 16u)] = _e7820;
            storage_0_5_[(_e6887 | 17u)] = _e7817;
            storage_0_5_[(_e6887 | 18u)] = _e7814;
            storage_0_5_[(_e6887 | 19u)] = _e7811;
            storage_0_5_[(_e6887 | 20u)] = _e7856;
            storage_0_5_[(_e6887 | 21u)] = _e7853;
            storage_0_5_[(_e6887 | 22u)] = _e7850;
            storage_0_5_[(_e6887 | 23u)] = _e7847;
            storage_0_5_[(_e6887 | 24u)] = _e7844;
            storage_0_5_[(_e6887 | 25u)] = _e7841;
            storage_0_5_[(_e6887 | 26u)] = _e7838;
            storage_0_5_[(_e6887 | 27u)] = _e7835;
            storage_0_5_[(_e6887 | 28u)] = _e7832;
            storage_0_5_[(_e6887 | 29u)] = _e7829;
            storage_0_5_[(_e6887 | 30u)] = _e7826;
            storage_0_5_[(_e6887 | 31u)] = _e7823;
            let _e7922 = (_e6884 + 1u);
            if (_e7922 == _e70) {
                break;
            } else {
                joint_u002e_sroa_u002e_0_ = _e7922;
                continue;
            }
        }
    }
    return;
}
