struct UniformStruct0_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
}

struct UniformStruct1_ {
    f0_: f32,
    f1_: f32,
    f2_: f32,
    f3_: f32,
}

@group(0) @binding(4)
var<uniform> uniform_struct_0_4_: UniformStruct0_;
@group(0) @binding(0)
var<storage> storage_0_0_: array<f32>;
@group(0) @binding(5)
var<uniform> uniform_struct_0_5_: UniformStruct1_;
@group(0) @binding(6)
var<storage, read_write> storage_0_6_: array<f32>;
@group(0) @binding(7)
var<storage> storage_0_7_: array<f32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<f32>;
@group(0) @binding(3)
var<storage, read_write> storage_0_3_: array<f32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_multi(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var _0_u002e_0_: f32;
    var _0_u002e_0_1: f32;
    var _0_u002e_0_2: f32;
    var _0_u002e_0_3: f32;
    var _0_u002e_0_4: f32;
    var _0_u002e_0_5: f32;
    var _0_u002e_pn: f32;
    var _134_: array<u32, 3>;
    var _14_u002e_sroa_u002e_0_u002e_0_: f32;
    var _14_u002e_sroa_u002e_7_u002e_0_: f32;
    var _14_u002e_sroa_u002e_9_u002e_0_: f32;
    var _17_: f32;
    var _17_1: f32;
    var _17_10: f32;
    var _17_11: f32;
    var _17_12: f32;
    var _17_13: f32;
    var _17_14: f32;
    var _17_15: f32;
    var _17_16: f32;
    var _17_17: f32;
    var _17_18: f32;
    var _17_19: f32;
    var _17_2: f32;
    var _17_20: f32;
    var _17_21: f32;
    var _17_22: f32;
    var _17_23: f32;
    var _17_24: f32;
    var _17_3: f32;
    var _17_4: f32;
    var _17_5: f32;
    var _17_6: f32;
    var _17_7: f32;
    var _17_8: f32;
    var _17_9: f32;
    var _17_u002e_161_: f32;
    var _17_u002e_161_u002e_1_: f32;
    var _17_u002e_1_: f32;
    var _17_u002e_1_1: f32;
    var _17_u002e_1_2: f32;
    var _17_u002e_1_3: f32;
    var _17_u002e_1_4: f32;
    var _17_u002e_1_5: f32;
    var _17_u002e_1_6: f32;
    var _17_u002e_1_7: f32;
    var _17_u002e_1_8: f32;
    var _17_u002e_1_9: f32;
    var _17_u002e_1_u002e_1_: f32;
    var _17_u002e_1_u002e_1_1: f32;
    var _17_u002e_1_u002e_1_2: f32;
    var _17_u002e_1_u002e_1_3: f32;
    var _17_u002e_1_u002e_1_4: f32;
    var _17_u002e_1_u002e_1_5: f32;
    var _17_u002e_1_u002e_1_6: f32;
    var _17_u002e_1_u002e_1_7: f32;
    var _17_u002e_1_u002e_1_8: f32;
    var _17_u002e_1_u002e_1_9: f32;
    var _17_u002e_1_u002e_1_u002e_1_: f32;
    var _17_u002e_1_u002e_2_: f32;
    var _17_u002e_1_u002e_2_1: f32;
    var _17_u002e_1_u002e_2_2: f32;
    var _17_u002e_1_u002e_2_3: f32;
    var _17_u002e_1_u002e_2_4: f32;
    var _17_u002e_1_u002e_2_5: f32;
    var _17_u002e_1_u002e_2_6: f32;
    var _17_u002e_1_u002e_2_7: f32;
    var _17_u002e_1_u002e_2_8: f32;
    var _17_u002e_1_u002e_2_u002e_1_: f32;
    var _17_u002e_265_: f32;
    var _17_u002e_265_u002e_1_: f32;
    var _17_u002e_2_: f32;
    var _17_u002e_2_1: f32;
    var _17_u002e_2_2: f32;
    var _17_u002e_2_3: f32;
    var _17_u002e_2_4: f32;
    var _17_u002e_2_5: f32;
    var _17_u002e_2_6: f32;
    var _17_u002e_2_7: f32;
    var _17_u002e_2_8: f32;
    var _17_u002e_2_u002e_1_: f32;
    var _17_u002e_2_u002e_1_1: f32;
    var _17_u002e_2_u002e_1_2: f32;
    var _17_u002e_2_u002e_1_3: f32;
    var _17_u002e_2_u002e_1_4: f32;
    var _17_u002e_2_u002e_1_5: f32;
    var _17_u002e_2_u002e_1_6: f32;
    var _17_u002e_2_u002e_1_7: f32;
    var _17_u002e_2_u002e_1_8: f32;
    var _17_u002e_2_u002e_1_9: f32;
    var _17_u002e_2_u002e_1_u002e_1_: f32;
    var _17_u002e_2_u002e_2_: f32;
    var _17_u002e_2_u002e_2_1: f32;
    var _17_u002e_2_u002e_2_2: f32;
    var _17_u002e_2_u002e_2_3: f32;
    var _17_u002e_2_u002e_2_4: f32;
    var _17_u002e_2_u002e_2_5: f32;
    var _17_u002e_2_u002e_2_6: f32;
    var _17_u002e_2_u002e_2_7: f32;
    var _17_u002e_2_u002e_2_8: f32;
    var _17_u002e_2_u002e_2_u002e_1_: f32;
    var axis0_u002e_sroa_u002e_0_u002e_0_: f32;
    var axis0_u002e_sroa_u002e_5_u002e_0_: f32;
    var axis0_u002e_sroa_u002e_7_u002e_0_: f32;
    var b: array<u32, 6>;
    var c0_u002e_sroa_u002e_0_u002e_0_u002e_in: f32;
    var c3_u002e_sroa_u002e_0_u002e_0_: f32;
    var c_u002e_sroa_u002e_0_u002e_0_: f32;
    var d: array<u32, 6>;
    var diff: array<u32, 3>;
    var diff0_: array<u32, 3>;
    var dir_u002e_sroa_u002e_0_u002e_0_: f32;
    var dir_u002e_sroa_u002e_18_u002e_0_: f32;
    var dir_u002e_sroa_u002e_9_u002e_0_: f32;
    var dual: array<u32, 60>;
    var entry_u002e_sroa_u002e_0_: u32;
    var f6_u002e_sroa_u002e_0_u002e_0_: f32;
    var f_u002e_sroa_u002e_0_u002e_0_: f32;
    var f_u002e_sroa_u002e_5_u002e_0_: f32;
    var f_u002e_sroa_u002e_8_u002e_0_: f32;
    var fl: array<u32, 3>;
    var frames: array<u32, 24>;
    var g_u002e_sroa_u002e_0_u002e_0_: f32;
    var g_u002e_sroa_u002e_14_u002e_0_: f32;
    var g_u002e_sroa_u002e_7_u002e_0_: f32;
    var h: array<u32, 36>;
    var h_u002e_sroa_u002e_0_u002e_0_: f32;
    var k_u002e_sroa_u002e_0_u002e_0_: f32;
    var l: array<u32, 36>;
    var lam: array<u32, 3>;
    var lam_1: array<u32, 3>;
    var lam_2: array<u32, 3>;
    var lane1_u002e_sroa_u002e_0_: u32;
    var lane_u002e_sroa_u002e_0_: u32;
    var lane_u002e_sroa_u002e_0_1: u32;
    var lane_u002e_sroa_u002e_0_2: u32;
    var my_world_u002e_sroa_u002e_0_u002e_0_: f32;
    var my_world_u002e_sroa_u002e_6_u002e_0_: f32;
    var my_world_u002e_sroa_u002e_9_u002e_0_: f32;
    var na: array<u32, 3>;
    var na_1: array<u32, 3>;
    var na_2: array<u32, 3>;
    var na_3: array<u32, 3>;
    var na_4: array<u32, 3>;
    var na_5: array<u32, 3>;
    var na_6: array<u32, 3>;
    var na_7: array<u32, 3>;
    var ok_u002e_sroa_u002e_0_u002e_0_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_1_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_2_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_4_: f32;
    var ok_u002e_sroa_u002e_0_u002e_2_u002e_5_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_1_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_2_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_3_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_4_: f32;
    var ok_u002e_sroa_u002e_0_u002e_3_u002e_5_: f32;
    var other_q0_u002e_sroa_u002e_0_u002e_0_: f32;
    var other_q0_u002e_sroa_u002e_11_u002e_0_: f32;
    var other_q0_u002e_sroa_u002e_7_u002e_0_: f32;
    var other_q0_u002e_sroa_u002e_9_u002e_0_: f32;
    var other_world_u002e_sroa_u002e_0_u002e_1_: f32;
    var other_world_u002e_sroa_u002e_14_u002e_1_: f32;
    var other_world_u002e_sroa_u002e_20_u002e_1_: f32;
    var out_u002e_17_: f32;
    var out_u002e_17_1: f32;
    var out_u002e_17_2: f32;
    var out_u002e_17_3: f32;
    var out_u002e_17_4: f32;
    var out_u002e_17_5: f32;
    var out_u002e_17_u002e_1_: f32;
    var out_u002e_17_u002e_1_1: f32;
    var out_u002e_17_u002e_1_u002e_1_: f32;
    var out_u002e_17_u002e_1_u002e_1_1: f32;
    var out_u002e_17_u002e_1_u002e_2_: f32;
    var out_u002e_17_u002e_1_u002e_2_1: f32;
    var out_u002e_17_u002e_2_: f32;
    var out_u002e_17_u002e_2_1: f32;
    var out_u002e_17_u002e_2_u002e_1_: f32;
    var out_u002e_17_u002e_2_u002e_1_1: f32;
    var out_u002e_17_u002e_2_u002e_2_: f32;
    var out_u002e_17_u002e_2_u002e_2_1: f32;
    var out_u002e_380_: f32;
    var out_u002e_381_: f32;
    var out_u002e_382_: f32;
    var out_u002e_482_: f32;
    var out_u002e_483_: f32;
    var out_u002e_484_: f32;
    var out_u002e_563_: f32;
    var out_u002e_564_: f32;
    var out_u002e_565_: f32;
    var out_u002e_584_: f32;
    var out_u002e_585_: f32;
    var out_u002e_586_: f32;
    var out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_: f32;
    var owner_u002e_sroa_u002e_0_u002e_051_: u32;
    var pair_index_u002e_sroa_u002e_0_u002e_0_: u32;
    var pen: array<u32, 3>;
    var pen_1: array<u32, 3>;
    var pen_2: array<u32, 3>;
    var point_index_u002e_sroa_u002e_0_u002e_0_: u32;
    var q0_a_u002e_sroa_u002e_0_u002e_0_: f32;
    var q0_a_u002e_sroa_u002e_10_u002e_0_: f32;
    var q0_a_u002e_sroa_u002e_6_u002e_0_: f32;
    var q0_a_u002e_sroa_u002e_8_u002e_0_: f32;
    var q3_u002e_sroa_u002e_0_u002e_0_: f32;
    var q3_u002e_sroa_u002e_10_u002e_0_: f32;
    var q3_u002e_sroa_u002e_6_u002e_0_: f32;
    var q3_u002e_sroa_u002e_8_u002e_0_: f32;
    var q_a_u002e_sroa_u002e_0_u002e_0_: f32;
    var q_a_u002e_sroa_u002e_11_u002e_0_: f32;
    var q_a_u002e_sroa_u002e_5_u002e_0_: f32;
    var q_a_u002e_sroa_u002e_8_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_0_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_11_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_5_u002e_0_: f32;
    var q_b_u002e_sroa_u002e_8_u002e_0_: f32;
    var r_side_f_u002e_sroa_u002e_0_u002e_0_: f32;
    var r_side_f_u002e_sroa_u002e_6_u002e_0_: f32;
    var r_side_f_u002e_sroa_u002e_9_u002e_0_: f32;
    var r_side_u002e_sroa_u002e_0_u002e_0_: f32;
    var r_side_u002e_sroa_u002e_0_u002e_0_1: f32;
    var r_side_u002e_sroa_u002e_12_u002e_0_: f32;
    var r_side_u002e_sroa_u002e_3_u002e_0_: f32;
    var r_side_u002e_sroa_u002e_4_u002e_0_: f32;
    var r_side_u002e_sroa_u002e_8_u002e_0_: f32;
    var r_u002e_sroa_u002e_0_u002e_0_: f32;
    var r_u002e_sroa_u002e_6_u002e_0_: f32;
    var r_u002e_sroa_u002e_8_u002e_0_: f32;
    var ra_f_u002e_sroa_u002e_0_u002e_0_: f32;
    var ra_f_u002e_sroa_u002e_11_u002e_0_: f32;
    var ra_f_u002e_sroa_u002e_8_u002e_0_: f32;
    var rb_f_u002e_sroa_u002e_0_u002e_0_: f32;
    var rb_f_u002e_sroa_u002e_11_u002e_0_: f32;
    var rb_f_u002e_sroa_u002e_8_u002e_0_: f32;
    var row_index_u002e_sroa_u002e_0_: u32;
    var sign_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_0_u002e_0_: f32;
    var spin_u002e_sroa_u002e_0_u002e_1_: f32;
    var spin_u002e_sroa_u002e_0_u002e_1_1: f32;
    var spin_u002e_sroa_u002e_0_u002e_2_: f32;
    var spin_u002e_sroa_u002e_0_u002e_2_1: f32;
    var spin_u002e_sroa_u002e_5_u002e_0_: f32;
    var spin_u002e_sroa_u002e_5_u002e_1_: f32;
    var spin_u002e_sroa_u002e_5_u002e_1_1: f32;
    var spin_u002e_sroa_u002e_5_u002e_2_: f32;
    var spin_u002e_sroa_u002e_5_u002e_2_1: f32;
    var spin_u002e_sroa_u002e_6_u002e_1_: f32;
    var spin_u002e_sroa_u002e_6_u002e_1_1: f32;
    var spin_u002e_sroa_u002e_7_u002e_0_: f32;
    var spin_u002e_sroa_u002e_7_u002e_2_: f32;
    var spin_u002e_sroa_u002e_7_u002e_2_1: f32;
    var sroa_u002e_0_u002e_0_: u32;
    var state_u002e_sroa_u002e_0_u002e_0_: u32;
    var state_u002e_sroa_u002e_0_u002e_0_1: u32;
    var t1_u002e_sroa_u002e_0_u002e_0_: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_1: f32;
    var t1_u002e_sroa_u002e_0_u002e_0_2: f32;
    var t1_u002e_sroa_u002e_6_u002e_0_: f32;
    var t1_u002e_sroa_u002e_6_u002e_0_1: f32;
    var t1_u002e_sroa_u002e_9_u002e_0_: f32;
    var t1_u002e_sroa_u002e_9_u002e_0_1: f32;
    var ta: array<u32, 3>;
    var ta_1: array<u32, 3>;
    var ta_2: array<u32, 3>;
    var ta_3: array<u32, 3>;
    var ta_4: array<u32, 3>;
    var ta_5: array<u32, 3>;
    var ta_6: array<u32, 3>;
    var ta_7: array<u32, 3>;
    var u002e_promoted396418_: f32;
    var u002e_promoted396421_: f32;
    var u002e_promoted406423_: f32;
    var u002e_promoted406426_: f32;
    var u002e_promoted416428_: f32;
    var u002e_promoted416431_: f32;
    var unnamed: f32;
    var unnamed_1: f32;
    var unnamed_10: f32;
    var unnamed_11: f32;
    var unnamed_12: f32;
    var unnamed_13: f32;
    var unnamed_14: f32;
    var unnamed_15: f32;
    var unnamed_16: f32;
    var unnamed_17: f32;
    var unnamed_18: f32;
    var unnamed_19: f32;
    var unnamed_2: f32;
    var unnamed_20: f32;
    var unnamed_21: f32;
    var unnamed_22: f32;
    var unnamed_23: f32;
    var unnamed_24: f32;
    var unnamed_25: f32;
    var unnamed_26: f32;
    var unnamed_27: f32;
    var unnamed_28: f32;
    var unnamed_29: f32;
    var unnamed_3: f32;
    var unnamed_30: f32;
    var unnamed_31: f32;
    var unnamed_32: f32;
    var unnamed_33: f32;
    var unnamed_34: f32;
    var unnamed_35: f32;
    var unnamed_36: f32;
    var unnamed_37: f32;
    var unnamed_38: f32;
    var unnamed_39: f32;
    var unnamed_4: f32;
    var unnamed_40: f32;
    var unnamed_41: f32;
    var unnamed_42: f32;
    var unnamed_43: f32;
    var unnamed_44: f32;
    var unnamed_45: f32;
    var unnamed_46: f32;
    var unnamed_47: f32;
    var unnamed_5: f32;
    var unnamed_6: f32;
    var unnamed_7: f32;
    var unnamed_8: f32;
    var unnamed_9: f32;
    var wa1_u002e_sroa_u002e_0_u002e_0_: f32;
    var wa1_u002e_sroa_u002e_10_u002e_0_: f32;
    var wa1_u002e_sroa_u002e_7_u002e_0_: f32;
    var wa_u002e_sroa_u002e_0_u002e_1_: f32;
    var wa_u002e_sroa_u002e_16_u002e_1_: f32;
    var wa_u002e_sroa_u002e_8_u002e_1_: f32;
    var x_u002e_sroa_u002e_0_u002e_0_: u32;
    var x_u002e_sroa_u002e_0_u002e_0_1: u32;
    var x_u002e_sroa_u002e_0_u002e_0_2: u32;
    var x_u002e_sroa_u002e_0_u002e_0_3: u32;
    var x_u002e_sroa_u002e_0_u002e_0_4: u32;
    var x_u002e_sroa_u002e_0_u002e_0_5: u32;
    var x_u002e_sroa_u002e_0_u002e_0_6: u32;
    var x_u002e_sroa_u002e_0_u002e_0_7: u32;

    let _e37 = uniform_struct_0_4_.f0_;
    if (global_invocation_id.x < _e37) {
    } else {
        return;
    }
    let _e40 = (global_invocation_id.x * 40u);
    let _e45 = storage_0_0_[(_e40 + 34u)];
    if !((_e45 <= 0.5f)) {
        let _e51 = uniform_struct_0_5_.f0_;
        let _e56 = storage_0_0_[(_e40 | 3u)];
        if (_e56 > 0f) {
            let _e59 = (_e51 * _e51);
            if (_e59 > 0.000000000001f) {
                h_u002e_sroa_u002e_0_u002e_0_ = (1f / (_e56 * _e59));
            } else {
                h_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
        } else {
            h_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e71 = h_u002e_sroa_u002e_0_u002e_0_;
        let _e73 = (global_invocation_id.x << 3u);
        let _e75 = (_e73 | 4u);
        let _e78 = storage_0_6_[_e75];
        let _e83 = storage_0_6_[(_e73 | 5u)];
        let _e88 = storage_0_6_[(_e73 | 6u)];
        let _e93 = storage_0_6_[(_e73 | 7u)];
        let _e96 = storage_0_0_[_e40];
        let _e101 = storage_0_0_[(_e40 | 1u)];
        let _e106 = storage_0_0_[(_e40 | 2u)];
        h[0u] = 0u;
        h[(0u + 1u)] = 0u;
        h[(0u + 2u)] = 0u;
        h[(0u + 3u)] = 0u;
        h[(0u + 4u)] = 0u;
        h[(0u + 5u)] = 0u;
        h[(0u + 6u)] = 0u;
        h[(0u + 7u)] = 0u;
        h[(0u + 8u)] = 0u;
        h[(0u + 9u)] = 0u;
        h[(0u + 10u)] = 0u;
        h[(0u + 11u)] = 0u;
        h[(0u + 12u)] = 0u;
        h[(0u + 13u)] = 0u;
        h[(0u + 14u)] = 0u;
        h[(0u + 15u)] = 0u;
        h[(0u + 16u)] = 0u;
        h[(0u + 17u)] = 0u;
        h[(0u + 18u)] = 0u;
        h[(0u + 19u)] = 0u;
        h[(0u + 20u)] = 0u;
        h[(0u + 21u)] = 0u;
        h[(0u + 22u)] = 0u;
        h[(0u + 23u)] = 0u;
        h[(0u + 24u)] = 0u;
        h[(0u + 25u)] = 0u;
        h[(0u + 26u)] = 0u;
        h[(0u + 27u)] = 0u;
        h[(0u + 28u)] = 0u;
        h[(0u + 29u)] = 0u;
        h[(0u + 30u)] = 0u;
        h[(0u + 31u)] = 0u;
        h[(0u + 32u)] = 0u;
        h[(0u + 33u)] = 0u;
        h[(0u + 34u)] = 0u;
        h[(0u + 35u)] = 0u;
        h[0u] = bitcast<u32>(_e71);
        h[(0u + 7u)] = bitcast<u32>(_e71);
        h[(0u + 14u)] = bitcast<u32>(_e71);
        let _e264 = (_e83 * 0f);
        let _e266 = (_e88 * 0f);
        let _e268 = (_e93 + (_e264 - _e266));
        let _e270 = (_e78 * 0f);
        let _e273 = (_e93 * 0f);
        let _e274 = ((_e88 - _e270) + _e273);
        let _e276 = ((_e270 - _e83) + _e273);
        let _e283 = ((((_e83 * _e276) - (_e88 * _e274)) * 2f) + 1f);
        let _e290 = ((((_e88 * _e268) - (_e78 * _e276)) * 2f) + 0f);
        let _e297 = ((((_e78 * _e274) - (_e83 * _e268)) * 2f) + 0f);
        let _e299 = ((_e264 - _e88) + _e273);
        let _e301 = (_e93 + (_e266 - _e270));
        let _e303 = ((_e78 - _e264) + _e273);
        let _e310 = ((((_e83 * _e303) - (_e88 * _e301)) * 2f) + 0f);
        let _e317 = ((((_e88 * _e299) - (_e78 * _e303)) * 2f) + 1f);
        let _e324 = ((((_e78 * _e301) - (_e83 * _e299)) * 2f) + 0f);
        let _e326 = ((_e83 - _e266) + _e273);
        let _e328 = ((_e266 - _e78) + _e273);
        let _e330 = ((_e270 - _e264) + _e93);
        let _e337 = ((((_e83 * _e330) - (_e88 * _e328)) * 2f) + 0f);
        let _e344 = ((((_e88 * _e326) - (_e78 * _e330)) * 2f) + 0f);
        let _e351 = ((((_e78 * _e328) - (_e83 * _e326)) * 2f) + 1f);
        let _e352 = (_e51 * _e51);
        let _e354 = (_e352 > 0.000000000001f);
        let _e357 = (_e106 * _e337);
        let _e358 = (_e101 * _e310);
        let _e359 = (_e96 * _e283);
        h[(0u + 21u)] = bitcast<u32>(select(0f, ((((_e359 * _e283) + (_e358 * _e310)) + (_e357 * _e337)) / _e352), _e354));
        h[(0u + 22u)] = bitcast<u32>(select(0f, ((((_e359 * _e290) + (_e358 * _e317)) + (_e357 * _e344)) / _e352), _e354));
        h[(0u + 23u)] = bitcast<u32>(select(0f, ((((_e359 * _e297) + (_e358 * _e324)) + (_e357 * _e351)) / _e352), _e354));
        let _e399 = (_e106 * _e344);
        let _e400 = (_e101 * _e317);
        let _e401 = (_e96 * _e290);
        h[(0u + 27u)] = bitcast<u32>(select(0f, ((((_e401 * _e283) + (_e400 * _e310)) + (_e399 * _e337)) / _e352), _e354));
        h[(0u + 28u)] = bitcast<u32>(select(0f, ((((_e401 * _e290) + (_e400 * _e317)) + (_e399 * _e344)) / _e352), _e354));
        h[(0u + 29u)] = bitcast<u32>(select(0f, ((((_e401 * _e297) + (_e400 * _e324)) + (_e399 * _e351)) / _e352), _e354));
        let _e441 = (_e106 * _e351);
        let _e442 = (_e101 * _e324);
        let _e443 = (_e96 * _e297);
        h[(0u + 33u)] = bitcast<u32>(select(0f, ((((_e443 * _e283) + (_e442 * _e310)) + (_e441 * _e337)) / _e352), _e354));
        h[(0u + 34u)] = bitcast<u32>(select(0f, ((((_e443 * _e290) + (_e442 * _e317)) + (_e441 * _e344)) / _e352), _e354));
        h[(0u + 35u)] = bitcast<u32>(select(0f, ((((_e443 * _e297) + (_e442 * _e324)) + (_e441 * _e351)) / _e352), _e354));
        let _e483 = storage_0_6_[_e73];
        let _e488 = storage_0_6_[(_e73 | 1u)];
        let _e493 = storage_0_6_[(_e73 | 2u)];
        let _e498 = storage_0_0_[(_e40 + 16u)];
        let _e503 = storage_0_0_[(_e40 + 17u)];
        let _e508 = storage_0_0_[(_e40 + 18u)];
        let _e513 = storage_0_0_[(_e40 + 20u)];
        let _e518 = storage_0_0_[(_e40 + 21u)];
        let _e523 = storage_0_0_[(_e40 + 22u)];
        let _e528 = storage_0_0_[(_e40 + 23u)];
        b[0u] = 0u;
        b[(0u + 1u)] = 0u;
        b[(0u + 2u)] = 0u;
        b[(0u + 3u)] = 0u;
        b[(0u + 4u)] = 0u;
        b[(0u + 5u)] = 0u;
        b[0u] = bitcast<u32>((_e71 * (_e483 - _e498)));
        b[(0u + 1u)] = bitcast<u32>((_e71 * (_e488 - _e503)));
        b[(0u + 2u)] = bitcast<u32>((_e71 * (_e493 - _e508)));
        let _e578 = ((_e88 * _e518) + (((_e78 * _e528) - (_e93 * _e513)) - (_e83 * _e523)));
        let _e585 = ((((_e78 * _e523) - (_e93 * _e518)) + (_e83 * _e528)) - (_e88 * _e513));
        let _e592 = ((_e88 * _e528) + ((_e83 * _e513) + ((_e78 * -(_e518)) - (_e93 * _e523))));
        let _e599 = ((_e88 * _e523) + ((_e83 * _e518) + ((_e78 * _e513) + (_e93 * _e528))));
        let _e601 = (_e599 < 0f);
        let _e605 = select(_e592, -(_e592), _e601);
        let _e606 = select(_e585, -(_e585), _e601);
        let _e607 = select(_e578, -(_e578), _e601);
        let _e609 = length(vec3<f32>(_e607, _e606, _e605));
        if (_e609 < 0.000000001f) {
            spin_u002e_sroa_u002e_0_u002e_0_ = 0f;
            spin_u002e_sroa_u002e_5_u002e_0_ = 0f;
            spin_u002e_sroa_u002e_7_u002e_0_ = 0f;
        } else {
            let _e621 = (atan2(_e609, abs(_e599)) * 2f);
            spin_u002e_sroa_u002e_0_u002e_0_ = ((_e607 * _e621) / _e609);
            spin_u002e_sroa_u002e_5_u002e_0_ = ((_e606 * _e621) / _e609);
            spin_u002e_sroa_u002e_7_u002e_0_ = ((_e605 * _e621) / _e609);
        }
        let _e632 = spin_u002e_sroa_u002e_0_u002e_0_;
        let _e634 = spin_u002e_sroa_u002e_5_u002e_0_;
        let _e636 = spin_u002e_sroa_u002e_7_u002e_0_;
        let _e637 = (_e51 * _e51);
        let _e639 = (1f / _e637);
        let _e644 = (((_e88 * _e634) - (_e83 * _e636)) + (_e93 * _e632));
        let _e650 = ((_e93 * _e634) + ((_e78 * _e636) - (_e88 * _e632)));
        let _e656 = (_e106 * (_e636 + (((_e83 * _e644) - (_e78 * _e650)) * 2f)));
        let _e661 = ((_e93 * _e636) + ((_e83 * _e632) - (_e78 * _e634)));
        let _e668 = (_e101 * (_e634 + (((_e78 * _e661) - (_e88 * _e644)) * 2f)));
        let _e676 = (_e96 * (_e632 + (((_e88 * _e650) - (_e83 * _e661)) * 2f)));
        let _e680 = ((_e93 * _e668) + ((_e88 * _e676) - (_e78 * _e656)));
        let _e686 = ((_e93 * _e676) + ((_e83 * _e656) - (_e88 * _e668)));
        let _e697 = ((_e93 * _e656) + ((_e78 * _e668) - (_e83 * _e676)));
        b[(0u + 3u)] = bitcast<u32>((_e639 * (_e676 + (((_e83 * _e697) - (_e88 * _e680)) * 2f))));
        b[(0u + 4u)] = bitcast<u32>((_e639 * (_e668 + (((_e88 * _e686) - (_e78 * _e697)) * 2f))));
        b[(0u + 5u)] = bitcast<u32>((_e639 * (_e656 + (((_e78 * _e680) - (_e83 * _e686)) * 2f))));
        let _e729 = uniform_struct_0_4_.f1_;
        let _e732 = uniform_struct_0_4_.f3_;
        let _e737 = storage_0_0_[(_e40 + 36u)];
        let _e742 = storage_0_0_[(_e40 + 37u)];
        let _e743 = u32(_e742);
        if (_e743 == 0u) {
        } else {
            let _e768 = (0u + 12u);
            let _e774 = (0u + 15u);
            let _e798 = (0u + 29u);
            let _e804 = (0u + 32u);
            let _e866 = (0u + 3u);
            let _e872 = (0u + 6u);
            let _e878 = (0u + 9u);
            let _e896 = (0u + 18u);
            let _e902 = (0u + 21u);
            let _e928 = (0u + 1u);
            let _e930 = (0u + 2u);
            let _e940 = (0u + 21u);
            let _e942 = (0u + 22u);
            let _e944 = (0u + 23u);
            let _e946 = (0u + 3u);
            let _e948 = (0u + 27u);
            let _e950 = (0u + 28u);
            let _e952 = (0u + 29u);
            let _e954 = (0u + 4u);
            let _e956 = (0u + 33u);
            let _e958 = (0u + 34u);
            let _e960 = (0u + 35u);
            let _e962 = (0u + 5u);
            entry_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e1006 = entry_u002e_sroa_u002e_0_;
                let _e1010 = storage_0_7_[(((_e732 + (_e729 * 44u)) + u32(_e737)) + _e1006)];
                let _e1014 = ((u32(_e1010) * 44u) + _e732);
                let _e1017 = storage_0_7_[_e1014];
                let _e1018 = u32(_e1017);
                let _e1023 = storage_0_7_[(_e1014 + 1u)];
                let _e1024 = u32(_e1023);
                let _e1026 = (_e1018 * 40u);
                let _e1028 = (_e1018 << 3u);
                let _e1031 = storage_0_6_[_e1028];
                let _e1036 = storage_0_6_[(_e1028 | 1u)];
                let _e1041 = storage_0_6_[(_e1028 | 2u)];
                let _e1046 = storage_0_0_[(_e1026 + 24u)];
                let _e1051 = storage_0_0_[(_e1026 + 25u)];
                let _e1056 = storage_0_0_[(_e1026 + 26u)];
                let _e1061 = storage_0_6_[(_e1028 | 4u)];
                let _e1066 = storage_0_6_[(_e1028 | 5u)];
                let _e1071 = storage_0_6_[(_e1028 | 6u)];
                let _e1076 = storage_0_6_[(_e1028 | 7u)];
                let _e1081 = storage_0_0_[(_e1026 + 28u)];
                let _e1086 = storage_0_0_[(_e1026 + 29u)];
                let _e1091 = storage_0_0_[(_e1026 + 30u)];
                let _e1096 = storage_0_0_[(_e1026 + 31u)];
                let _e1104 = ((_e1071 * _e1086) + (((_e1061 * _e1096) - (_e1076 * _e1081)) - (_e1066 * _e1091)));
                let _e1111 = ((((_e1061 * _e1091) - (_e1076 * _e1086)) + (_e1066 * _e1096)) - (_e1071 * _e1081));
                let _e1118 = ((_e1071 * _e1096) + ((_e1066 * _e1081) + ((_e1061 * -(_e1086)) - (_e1076 * _e1091))));
                let _e1125 = ((_e1071 * _e1091) + ((_e1066 * _e1086) + ((_e1061 * _e1081) + (_e1076 * _e1096))));
                let _e1127 = (_e1125 < 0f);
                let _e1131 = select(_e1118, -(_e1118), _e1127);
                let _e1132 = select(_e1111, -(_e1111), _e1127);
                let _e1133 = select(_e1104, -(_e1104), _e1127);
                let _e1135 = length(vec3<f32>(_e1133, _e1132, _e1131));
                if (_e1135 < 0.000000001f) {
                    spin_u002e_sroa_u002e_6_u002e_1_1 = 0f;
                    spin_u002e_sroa_u002e_5_u002e_1_1 = 0f;
                    spin_u002e_sroa_u002e_0_u002e_1_1 = 0f;
                } else {
                    let _e1147 = (atan2(_e1135, abs(_e1125)) * 2f);
                    spin_u002e_sroa_u002e_6_u002e_1_1 = ((_e1131 * _e1147) / _e1135);
                    spin_u002e_sroa_u002e_5_u002e_1_1 = ((_e1132 * _e1147) / _e1135);
                    spin_u002e_sroa_u002e_0_u002e_1_1 = ((_e1133 * _e1147) / _e1135);
                }
                let _e1158 = spin_u002e_sroa_u002e_6_u002e_1_1;
                let _e1160 = spin_u002e_sroa_u002e_5_u002e_1_1;
                let _e1162 = spin_u002e_sroa_u002e_0_u002e_1_1;
                let _e1164 = (_e1024 * 40u);
                let _e1166 = (_e1024 << 3u);
                let _e1169 = storage_0_6_[_e1166];
                let _e1174 = storage_0_6_[(_e1166 | 1u)];
                let _e1179 = storage_0_6_[(_e1166 | 2u)];
                let _e1184 = storage_0_0_[(_e1164 + 24u)];
                let _e1189 = storage_0_0_[(_e1164 + 25u)];
                let _e1194 = storage_0_0_[(_e1164 + 26u)];
                let _e1199 = storage_0_6_[(_e1166 | 4u)];
                let _e1204 = storage_0_6_[(_e1166 | 5u)];
                let _e1209 = storage_0_6_[(_e1166 | 6u)];
                let _e1214 = storage_0_6_[(_e1166 | 7u)];
                let _e1219 = storage_0_0_[(_e1164 + 28u)];
                let _e1224 = storage_0_0_[(_e1164 + 29u)];
                let _e1229 = storage_0_0_[(_e1164 + 30u)];
                let _e1234 = storage_0_0_[(_e1164 + 31u)];
                let _e1242 = ((_e1209 * _e1224) + (((_e1199 * _e1234) - (_e1214 * _e1219)) - (_e1204 * _e1229)));
                let _e1249 = ((((_e1199 * _e1229) - (_e1214 * _e1224)) + (_e1204 * _e1234)) - (_e1209 * _e1219));
                let _e1256 = ((_e1209 * _e1234) + ((_e1204 * _e1219) + ((_e1199 * -(_e1224)) - (_e1214 * _e1229))));
                let _e1263 = ((_e1209 * _e1229) + ((_e1204 * _e1224) + ((_e1199 * _e1219) + (_e1214 * _e1234))));
                let _e1265 = (_e1263 < 0f);
                let _e1269 = select(_e1256, -(_e1256), _e1265);
                let _e1270 = select(_e1249, -(_e1249), _e1265);
                let _e1271 = select(_e1242, -(_e1242), _e1265);
                let _e1273 = length(vec3<f32>(_e1271, _e1270, _e1269));
                if (_e1273 < 0.000000001f) {
                    spin_u002e_sroa_u002e_0_u002e_1_ = 0f;
                    spin_u002e_sroa_u002e_5_u002e_1_ = 0f;
                    spin_u002e_sroa_u002e_6_u002e_1_ = 0f;
                } else {
                    let _e1285 = (atan2(_e1273, abs(_e1263)) * 2f);
                    spin_u002e_sroa_u002e_0_u002e_1_ = ((_e1271 * _e1285) / _e1273);
                    spin_u002e_sroa_u002e_5_u002e_1_ = ((_e1270 * _e1285) / _e1273);
                    spin_u002e_sroa_u002e_6_u002e_1_ = ((_e1269 * _e1285) / _e1273);
                }
                let _e1296 = spin_u002e_sroa_u002e_0_u002e_1_;
                let _e1298 = spin_u002e_sroa_u002e_5_u002e_1_;
                let _e1300 = spin_u002e_sroa_u002e_6_u002e_1_;
                let _e1305 = storage_0_7_[(_e1014 + 4u)];
                let _e1310 = storage_0_7_[(_e1014 + 5u)];
                let _e1315 = storage_0_7_[(_e1014 + 6u)];
                let _e1320 = storage_0_7_[(_e1014 + 7u)];
                let _e1325 = storage_0_7_[(_e1014 + 8u)];
                let _e1330 = storage_0_7_[(_e1014 + 9u)];
                let _e1335 = storage_0_7_[(_e1014 + 10u)];
                let _e1340 = storage_0_7_[(_e1014 + 11u)];
                let _e1345 = storage_0_7_[(_e1014 + 12u)];
                let _e1350 = storage_0_7_[(_e1014 + 13u)];
                let _e1355 = storage_0_7_[(_e1014 + 14u)];
                let _e1360 = storage_0_7_[(_e1014 + 15u)];
                let _e1365 = storage_0_7_[(_e1014 + 16u)];
                let _e1370 = storage_0_7_[(_e1014 + 2u)];
                let _e1371 = u32(_e1370);
                let _e1376 = storage_0_7_[(_e1014 + 32u)];
                let _e1381 = storage_0_7_[(_e1014 + 33u)];
                let _e1386 = storage_0_7_[(_e1014 + 34u)];
                let _e1391 = storage_0_7_[(_e1014 + 35u)];
                let _e1396 = storage_0_7_[(_e1014 + 36u)];
                let _e1401 = storage_0_7_[(_e1014 + 37u)];
                let _e1406 = storage_0_7_[(_e1014 + 29u)];
                let _e1411 = storage_0_7_[(_e1014 + 30u)];
                let _e1416 = storage_0_7_[(_e1014 + 31u)];
                let _e1421 = storage_0_7_[(_e1014 + 42u)];
                dual[(0u + 4u)] = bitcast<u32>(_e1061);
                dual[(0u + 5u)] = bitcast<u32>(_e1066);
                dual[(0u + 6u)] = bitcast<u32>(_e1071);
                dual[(0u + 7u)] = bitcast<u32>(_e1076);
                dual[(0u + 8u)] = bitcast<u32>(_e1081);
                dual[(0u + 9u)] = bitcast<u32>(_e1086);
                dual[(0u + 10u)] = bitcast<u32>(_e1091);
                dual[(0u + 11u)] = bitcast<u32>(_e1096);
                dual[_e768] = bitcast<u32>(_e1031);
                dual[(0u + 13u)] = bitcast<u32>(_e1036);
                dual[(0u + 14u)] = bitcast<u32>(_e1041);
                dual[_e774] = bitcast<u32>(_e1046);
                dual[(0u + 16u)] = bitcast<u32>(_e1051);
                dual[(0u + 17u)] = bitcast<u32>(_e1056);
                dual[(0u + 18u)] = bitcast<u32>(_e1162);
                dual[(0u + 19u)] = bitcast<u32>(_e1160);
                dual[(0u + 20u)] = bitcast<u32>(_e1158);
                dual[(0u + 21u)] = bitcast<u32>(_e1199);
                dual[(0u + 22u)] = bitcast<u32>(_e1204);
                dual[(0u + 23u)] = bitcast<u32>(_e1209);
                dual[(0u + 24u)] = bitcast<u32>(_e1214);
                dual[(0u + 25u)] = bitcast<u32>(_e1219);
                dual[(0u + 26u)] = bitcast<u32>(_e1224);
                dual[(0u + 27u)] = bitcast<u32>(_e1229);
                dual[(0u + 28u)] = bitcast<u32>(_e1234);
                dual[_e798] = bitcast<u32>(_e1169);
                dual[(0u + 30u)] = bitcast<u32>(_e1174);
                dual[(0u + 31u)] = bitcast<u32>(_e1179);
                dual[_e804] = bitcast<u32>(_e1184);
                dual[(0u + 33u)] = bitcast<u32>(_e1189);
                dual[(0u + 34u)] = bitcast<u32>(_e1194);
                dual[(0u + 35u)] = bitcast<u32>(_e1296);
                dual[(0u + 36u)] = bitcast<u32>(_e1298);
                dual[(0u + 37u)] = bitcast<u32>(_e1300);
                dual[(0u + 38u)] = _e1018;
                dual[(0u + 39u)] = _e1024;
                dual[(0u + 40u)] = bitcast<u32>(_e1305);
                dual[(0u + 41u)] = bitcast<u32>(_e1310);
                dual[(0u + 42u)] = bitcast<u32>(_e1315);
                dual[(0u + 43u)] = bitcast<u32>(_e1320);
                dual[(0u + 44u)] = bitcast<u32>(_e1325);
                dual[(0u + 45u)] = bitcast<u32>(_e1330);
                dual[(0u + 46u)] = bitcast<u32>(_e1335);
                dual[(0u + 47u)] = bitcast<u32>(_e1340);
                dual[(0u + 48u)] = bitcast<u32>(_e1345);
                dual[0u] = bitcast<u32>(_e1350);
                dual[(0u + 1u)] = bitcast<u32>(_e1355);
                dual[(0u + 2u)] = bitcast<u32>(_e1360);
                dual[(0u + 3u)] = bitcast<u32>(_e1365);
                dual[(0u + 49u)] = _e1371;
                dual[(0u + 50u)] = bitcast<u32>(_e1376);
                dual[(0u + 51u)] = bitcast<u32>(_e1381);
                dual[(0u + 52u)] = bitcast<u32>(_e1386);
                dual[(0u + 53u)] = bitcast<u32>(_e1391);
                dual[(0u + 54u)] = bitcast<u32>(_e1396);
                dual[(0u + 55u)] = bitcast<u32>(_e1401);
                dual[(0u + 56u)] = bitcast<u32>(_e1406);
                dual[(0u + 57u)] = bitcast<u32>(_e1411);
                dual[(0u + 58u)] = bitcast<u32>(_e1416);
                dual[(0u + 59u)] = bitcast<u32>(_e1421);
                let _e1603 = ((_e1076 * _e1305) + ((_e1066 * _e1315) - (_e1071 * _e1310)));
                let _e1608 = ((_e1076 * _e1310) + ((_e1071 * _e1305) - (_e1061 * _e1315)));
                let _e1613 = (((_e1061 * _e1310) - (_e1066 * _e1305)) + (_e1076 * _e1315));
                let _e1619 = (_e1305 + (((_e1066 * _e1613) - (_e1071 * _e1608)) * 2f));
                let _e1625 = (_e1310 + (((_e1071 * _e1603) - (_e1061 * _e1613)) * 2f));
                let _e1631 = (_e1315 + (((_e1061 * _e1608) - (_e1066 * _e1603)) * 2f));
                let _e1636 = ((_e1214 * _e1320) + ((_e1204 * _e1330) - (_e1209 * _e1325)));
                let _e1641 = ((_e1214 * _e1325) + ((_e1209 * _e1320) - (_e1199 * _e1330)));
                let _e1646 = (((_e1199 * _e1325) - (_e1204 * _e1320)) + (_e1214 * _e1330));
                let _e1652 = (_e1320 + (((_e1204 * _e1646) - (_e1209 * _e1641)) * 2f));
                let _e1658 = (_e1325 + (((_e1209 * _e1636) - (_e1199 * _e1646)) * 2f));
                let _e1664 = (_e1330 + (((_e1199 * _e1641) - (_e1204 * _e1636)) * 2f));
                let _e1669 = ((_e1096 * _e1305) + ((_e1086 * _e1315) - (_e1091 * _e1310)));
                let _e1674 = ((_e1096 * _e1310) + ((_e1091 * _e1305) - (_e1081 * _e1315)));
                let _e1679 = (((_e1081 * _e1310) - (_e1086 * _e1305)) + (_e1096 * _e1315));
                let _e1685 = (_e1305 + (((_e1086 * _e1679) - (_e1091 * _e1674)) * 2f));
                let _e1691 = (_e1310 + (((_e1091 * _e1669) - (_e1081 * _e1679)) * 2f));
                let _e1697 = (_e1315 + (((_e1081 * _e1674) - (_e1086 * _e1669)) * 2f));
                let _e1702 = ((_e1234 * _e1320) + ((_e1224 * _e1330) - (_e1229 * _e1325)));
                let _e1707 = ((_e1234 * _e1325) + ((_e1229 * _e1320) - (_e1219 * _e1330)));
                let _e1712 = (((_e1219 * _e1325) - (_e1224 * _e1320)) + (_e1234 * _e1330));
                let _e1718 = (_e1320 + (((_e1224 * _e1712) - (_e1229 * _e1707)) * 2f));
                let _e1724 = (_e1325 + (((_e1229 * _e1702) - (_e1219 * _e1712)) * 2f));
                let _e1730 = (_e1330 + (((_e1219 * _e1707) - (_e1224 * _e1702)) * 2f));
                let _e1735 = ((_e1076 * _e1335) + ((_e1066 * _e1345) - (_e1071 * _e1340)));
                let _e1740 = ((_e1076 * _e1340) + ((_e1071 * _e1335) - (_e1061 * _e1345)));
                let _e1745 = (((_e1061 * _e1340) - (_e1066 * _e1335)) + (_e1076 * _e1345));
                let _e1751 = (_e1335 + (((_e1066 * _e1745) - (_e1071 * _e1740)) * 2f));
                let _e1757 = (_e1340 + (((_e1071 * _e1735) - (_e1061 * _e1745)) * 2f));
                let _e1763 = (_e1345 + (((_e1061 * _e1740) - (_e1066 * _e1735)) * 2f));
                let _e1768 = ((_e1096 * _e1335) + ((_e1086 * _e1345) - (_e1091 * _e1340)));
                let _e1773 = ((_e1096 * _e1340) + ((_e1091 * _e1335) - (_e1081 * _e1345)));
                let _e1778 = (((_e1081 * _e1340) - (_e1086 * _e1335)) + (_e1096 * _e1345));
                let _e1784 = (_e1335 + (((_e1086 * _e1778) - (_e1091 * _e1773)) * 2f));
                let _e1790 = (_e1340 + (((_e1091 * _e1768) - (_e1081 * _e1778)) * 2f));
                let _e1796 = (_e1345 + (((_e1081 * _e1773) - (_e1086 * _e1768)) * 2f));
                let _e1798 = (_e1371 == 1u);
                let _e1800 = select(0f, _e1751, _e1798);
                let _e1802 = select(0f, _e1757, _e1798);
                let _e1804 = select(0f, _e1763, _e1798);
                frames[0u] = bitcast<u32>(_e1619);
                frames[(0u + 1u)] = bitcast<u32>(_e1625);
                frames[(0u + 2u)] = bitcast<u32>(_e1631);
                frames[_e866] = bitcast<u32>(_e1652);
                frames[(0u + 4u)] = bitcast<u32>(_e1658);
                frames[(0u + 5u)] = bitcast<u32>(_e1664);
                frames[_e872] = bitcast<u32>(_e1685);
                frames[(0u + 7u)] = bitcast<u32>(_e1691);
                frames[(0u + 8u)] = bitcast<u32>(_e1697);
                frames[_e878] = bitcast<u32>(_e1718);
                frames[(0u + 10u)] = bitcast<u32>(_e1724);
                frames[(0u + 11u)] = bitcast<u32>(_e1730);
                frames[(0u + 12u)] = bitcast<u32>(_e1751);
                frames[(0u + 13u)] = bitcast<u32>(_e1757);
                frames[(0u + 14u)] = bitcast<u32>(_e1763);
                frames[(0u + 15u)] = bitcast<u32>(_e1784);
                frames[(0u + 16u)] = bitcast<u32>(_e1790);
                frames[(0u + 17u)] = bitcast<u32>(_e1796);
                frames[_e896] = bitcast<u32>(_e1800);
                frames[(0u + 19u)] = bitcast<u32>(_e1802);
                frames[(0u + 20u)] = bitcast<u32>(_e1804);
                frames[_e902] = bitcast<u32>(select(0f, _e1784, _e1798));
                frames[(0u + 22u)] = bitcast<u32>(select(0f, _e1790, _e1798));
                frames[(0u + 23u)] = bitcast<u32>(select(0f, _e1796, _e1798));
                let _e1887 = storage_0_7_[(_e1014 + 17u)];
                let _e1892 = storage_0_7_[(_e1014 + 18u)];
                let _e1897 = storage_0_7_[(_e1014 + 19u)];
                lam_2[0u] = bitcast<u32>(_e1887);
                lam_2[(0u + 1u)] = bitcast<u32>(_e1892);
                lam_2[(0u + 2u)] = bitcast<u32>(_e1897);
                let _e1911 = storage_0_7_[(_e1014 + 20u)];
                let _e1916 = storage_0_7_[(_e1014 + 21u)];
                let _e1918 = (_e1014 + 22u);
                let _e1921 = storage_0_7_[_e1918];
                pen_2[0u] = bitcast<u32>(_e1911);
                pen_2[(0u + 1u)] = bitcast<u32>(_e1916);
                pen_2[(0u + 2u)] = bitcast<u32>(_e1921);
                fl[0u] = 0u;
                fl[(0u + 1u)] = 0u;
                fl[(0u + 2u)] = 0u;
                if (_e1371 == 3u) {
                    let _e1948 = ((_e1076 * _e1376) + ((_e1066 * _e1386) - (_e1071 * _e1381)));
                    let _e1953 = ((_e1076 * _e1381) + ((_e1071 * _e1376) - (_e1061 * _e1386)));
                    let _e1958 = (((_e1061 * _e1381) - (_e1066 * _e1376)) + (_e1076 * _e1386));
                    let _e1964 = (_e1376 + (((_e1066 * _e1958) - (_e1071 * _e1953)) * 2f));
                    let _e1970 = (_e1381 + (((_e1071 * _e1948) - (_e1061 * _e1958)) * 2f));
                    let _e1976 = (_e1386 + (((_e1061 * _e1953) - (_e1066 * _e1948)) * 2f));
                    let _e1978 = length(vec3<f32>(_e1964, _e1970, _e1976));
                    if (_e1978 > 0.000000001f) {
                        _14_u002e_sroa_u002e_9_u002e_0_ = (_e1976 / _e1978);
                        _14_u002e_sroa_u002e_7_u002e_0_ = (_e1970 / _e1978);
                        _14_u002e_sroa_u002e_0_u002e_0_ = (_e1964 / _e1978);
                    } else {
                        _14_u002e_sroa_u002e_9_u002e_0_ = 1f;
                        _14_u002e_sroa_u002e_7_u002e_0_ = 0f;
                        _14_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    }
                    let _e1994 = _14_u002e_sroa_u002e_9_u002e_0_;
                    let _e1996 = _14_u002e_sroa_u002e_7_u002e_0_;
                    let _e1998 = _14_u002e_sroa_u002e_0_u002e_0_;
                    let _e2001 = (abs(_e1998) < 0.9f);
                    let _e2004 = select(0f, 1f, _e2001);
                    let _e2007 = select(1f, 0f, _e2001);
                    let _e2011 = ((_e1996 * 0f) - (_e1994 * _e2007));
                    let _e2015 = ((_e1994 * _e2004) - (_e1998 * 0f));
                    let _e2018 = ((_e1998 * _e2007) - (_e1996 * _e2004));
                    let _e2020 = length(vec3<f32>(_e2011, _e2015, _e2018));
                    if (_e2020 > 0.000000001f) {
                        t1_u002e_sroa_u002e_0_u002e_0_ = (_e2011 / _e2020);
                        t1_u002e_sroa_u002e_6_u002e_0_ = (_e2015 / _e2020);
                        t1_u002e_sroa_u002e_9_u002e_0_ = (_e2018 / _e2020);
                    } else {
                        t1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        t1_u002e_sroa_u002e_6_u002e_0_ = 0f;
                        t1_u002e_sroa_u002e_9_u002e_0_ = 1f;
                    }
                    let _e2036 = t1_u002e_sroa_u002e_0_u002e_0_;
                    let _e2038 = t1_u002e_sroa_u002e_6_u002e_0_;
                    let _e2040 = t1_u002e_sroa_u002e_9_u002e_0_;
                    let _e2079 = fl[0u];
                    let _e2084 = fl[_e928];
                    let _e2088 = fl[_e930];
                    unnamed_45 = bitcast<f32>(_e2088);
                    unnamed_46 = bitcast<f32>(_e2084);
                    lane_u002e_sroa_u002e_0_2 = 0u;
                    unnamed_47 = bitcast<f32>(_e2079);
                    loop {
                        let _e2096 = unnamed_45;
                        let _e2098 = unnamed_46;
                        let _e2100 = lane_u002e_sroa_u002e_0_2;
                        let _e2102 = unnamed_47;
                        let _e2104 = (_e2100 == 0u);
                        let _e2105 = select(((_e1996 * _e2036) - (_e1998 * _e2038)), _e2040, _e2104);
                        let _e2106 = select(((_e1998 * _e2040) - (_e1994 * _e2036)), _e2038, _e2104);
                        let _e2107 = select(((_e1994 * _e2038) - (_e1996 * _e2040)), _e2036, _e2104);
                        let _e2110 = dot(vec3<f32>(_e2107, _e2106, _e2105), vec3<f32>(((((_e1031 + _e1619) - _e1169) - _e1652) - ((((_e1046 + _e1685) - _e1184) - _e1718) * 0.99f)), ((((_e1036 + _e1625) - _e1174) - _e1658) - ((((_e1051 + _e1691) - _e1189) - _e1724) * 0.99f)), ((((_e1041 + _e1631) - _e1179) - _e1664) - ((((_e1056 + _e1697) - _e1194) - _e1730) * 0.99f))));
                        let _e2114 = pen_2[(0u + _e2100)];
                        let _e2115 = bitcast<f32>(_e2114);
                        let _e2120 = lam_2[(0u + _e2100)];
                        let _e2122 = ((_e2110 * _e2115) + bitcast<f32>(_e2120));
                        if ((abs(_e2110) >= 0.0000001f) | !((((_e2122 <= _e2122) && (0f <= 0f)) && (_e2122 == 0f)))) {
                            if (_e1018 == global_invocation_id.x) {
                                r_side_u002e_sroa_u002e_4_u002e_0_ = _e1631;
                                r_side_u002e_sroa_u002e_3_u002e_0_ = _e1625;
                                r_side_u002e_sroa_u002e_0_u002e_0_ = _e1619;
                                sign_u002e_sroa_u002e_0_u002e_0_ = 1f;
                            } else {
                                r_side_u002e_sroa_u002e_4_u002e_0_ = _e1664;
                                r_side_u002e_sroa_u002e_3_u002e_0_ = _e1658;
                                r_side_u002e_sroa_u002e_0_u002e_0_ = _e1652;
                                sign_u002e_sroa_u002e_0_u002e_0_ = -1f;
                            }
                            let _e2151 = r_side_u002e_sroa_u002e_4_u002e_0_;
                            let _e2153 = r_side_u002e_sroa_u002e_3_u002e_0_;
                            let _e2155 = r_side_u002e_sroa_u002e_0_u002e_0_;
                            let _e2157 = sign_u002e_sroa_u002e_0_u002e_0_;
                            let _e2158 = (_e2107 * _e2157);
                            let _e2159 = (_e2106 * _e2157);
                            let _e2160 = (_e2105 * _e2157);
                            na_1[0u] = bitcast<u32>(_e2158);
                            na_1[(0u + 1u)] = bitcast<u32>(_e2159);
                            na_1[(0u + 2u)] = bitcast<u32>(_e2160);
                            let _e2172 = ((_e2153 * _e2160) - (_e2151 * _e2159));
                            let _e2175 = ((_e2151 * _e2158) - (_e2155 * _e2160));
                            let _e2178 = ((_e2155 * _e2159) - (_e2153 * _e2158));
                            ta_1[0u] = bitcast<u32>(_e2172);
                            ta_1[(0u + 1u)] = bitcast<u32>(_e2175);
                            ta_1[(0u + 2u)] = bitcast<u32>(_e2178);
                            x_u002e_sroa_u002e_0_u002e_0_6 = 0u;
                            loop {
                                let _e2191 = x_u002e_sroa_u002e_0_u002e_0_6;
                                let _e2195 = ta_1[(0u + _e2191)];
                                let _e2196 = bitcast<f32>(_e2195);
                                let _e2197 = (_e2115 * _e2196);
                                let _e2202 = (0u + ((_e2191 * 24u) / 4u));
                                let _e2204 = (_e2202 + 18u);
                                let _e2208 = na_1[(0u + _e2191)];
                                let _e2209 = bitcast<f32>(_e2208);
                                let _e2210 = (_e2115 * _e2209);
                                let _e2213 = h[_e2202];
                                h[_e2202] = bitcast<u32>((bitcast<f32>(_e2213) + (_e2158 * _e2210)));
                                let _e2221 = (_e2202 + 21u);
                                let _e2224 = h[_e2221];
                                h[_e2221] = bitcast<u32>(((_e2172 * _e2197) + bitcast<f32>(_e2224)));
                                let _e2232 = (_e2202 + 3u);
                                let _e2235 = h[_e2232];
                                h[_e2232] = bitcast<u32>(((_e2172 * _e2210) + bitcast<f32>(_e2235)));
                                let _e2244 = h[_e2204];
                                h[_e2204] = bitcast<u32>(((_e2158 * _e2197) + bitcast<f32>(_e2244)));
                                let _e2252 = (_e2202 + 1u);
                                let _e2255 = h[_e2252];
                                h[_e2252] = bitcast<u32>(((_e2159 * _e2210) + bitcast<f32>(_e2255)));
                                let _e2263 = (_e2202 + 22u);
                                let _e2266 = h[_e2263];
                                h[_e2263] = bitcast<u32>(((_e2175 * _e2197) + bitcast<f32>(_e2266)));
                                let _e2274 = (_e2202 + 4u);
                                let _e2277 = h[_e2274];
                                h[_e2274] = bitcast<u32>(((_e2175 * _e2210) + bitcast<f32>(_e2277)));
                                let _e2285 = (_e2202 + 19u);
                                let _e2288 = h[_e2285];
                                h[_e2285] = bitcast<u32>(((_e2159 * _e2197) + bitcast<f32>(_e2288)));
                                let _e2296 = (_e2202 + 2u);
                                let _e2299 = h[_e2296];
                                h[_e2296] = bitcast<u32>(((_e2160 * _e2210) + bitcast<f32>(_e2299)));
                                let _e2307 = (_e2202 + 23u);
                                let _e2310 = h[_e2307];
                                h[_e2307] = bitcast<u32>(((_e2178 * _e2197) + bitcast<f32>(_e2310)));
                                let _e2318 = (_e2202 + 5u);
                                let _e2321 = h[_e2318];
                                h[_e2318] = bitcast<u32>(((_e2178 * _e2210) + bitcast<f32>(_e2321)));
                                let _e2329 = (_e2202 + 20u);
                                let _e2332 = h[_e2329];
                                h[_e2329] = bitcast<u32>(((_e2160 * _e2197) + bitcast<f32>(_e2332)));
                                let _e2340 = (0u + _e2191);
                                let _e2343 = b[_e2340];
                                b[_e2340] = bitcast<u32>(((_e2122 * _e2209) + bitcast<f32>(_e2343)));
                                let _e2351 = (_e2340 + 3u);
                                let _e2354 = b[_e2351];
                                b[_e2351] = bitcast<u32>(((_e2122 * _e2196) + bitcast<f32>(_e2354)));
                                let _e2361 = (_e2191 + 1u);
                                if (_e2361 == 3u) {
                                    break;
                                } else {
                                    x_u002e_sroa_u002e_0_u002e_0_6 = _e2361;
                                    continue;
                                }
                            }
                            unnamed_18 = (_e2096 + (_e2105 * _e2122));
                            unnamed_19 = (_e2098 + (_e2106 * _e2122));
                            unnamed_20 = (_e2102 + (_e2107 * _e2122));
                        } else {
                            unnamed_18 = _e2096;
                            unnamed_19 = _e2098;
                            unnamed_20 = _e2102;
                        }
                        let _e2378 = unnamed_18;
                        out_u002e_380_ = _e2378;
                        let _e2381 = unnamed_19;
                        out_u002e_381_ = _e2381;
                        let _e2384 = unnamed_20;
                        out_u002e_382_ = _e2384;
                        if _e2104 {
                            unnamed_45 = _e2378;
                            unnamed_46 = _e2381;
                            lane_u002e_sroa_u002e_0_2 = (_e2100 + 1u);
                            unnamed_47 = _e2384;
                            continue;
                        } else {
                            break;
                        }
                    }
                    let _e2393 = out_u002e_381_;
                    let _e2395 = out_u002e_380_;
                    let _e2397 = out_u002e_382_;
                    fl[_e928] = bitcast<u32>(_e2393);
                    fl[_e930] = bitcast<u32>(_e2395);
                    fl[0u] = bitcast<u32>(_e2397);
                } else {
                    let _e2407 = (_e1018 == global_invocation_id.x);
                    let _e2411 = select(_e1664, (_e1631 + _e1804), _e2407);
                    let _e2412 = select(_e1658, (_e1625 + _e1802), _e2407);
                    let _e2413 = select(_e1652, (_e1619 + _e1800), _e2407);
                    let _e2416 = select(-1f, 1f, _e2407);
                    lane1_u002e_sroa_u002e_0_ = 0u;
                    loop {
                        let _e2420 = lane1_u002e_sroa_u002e_0_;
                        let _e2424 = dual[(_e768 + _e2420)];
                        let _e2429 = frames[(0u + _e2420)];
                        let _e2435 = dual[(_e798 + _e2420)];
                        let _e2441 = frames[(_e866 + _e2420)];
                        let _e2447 = dual[(_e774 + _e2420)];
                        let _e2452 = frames[(_e872 + _e2420)];
                        let _e2458 = dual[(_e804 + _e2420)];
                        let _e2464 = frames[(_e878 + _e2420)];
                        let _e2470 = frames[(_e896 + _e2420)];
                        let _e2476 = frames[(_e902 + _e2420)];
                        let _e2481 = (((((bitcast<f32>(_e2424) + bitcast<f32>(_e2429)) - bitcast<f32>(_e2435)) - bitcast<f32>(_e2441)) + bitcast<f32>(_e2470)) - (((((bitcast<f32>(_e2447) + bitcast<f32>(_e2452)) - bitcast<f32>(_e2458)) - bitcast<f32>(_e2464)) + bitcast<f32>(_e2476)) * 0.99f));
                        let _e2485 = pen_2[(0u + _e2420)];
                        let _e2486 = bitcast<f32>(_e2485);
                        let _e2491 = lam_2[(0u + _e2420)];
                        let _e2493 = (bitcast<f32>(_e2491) + (_e2486 * _e2481));
                        if ((abs(_e2481) >= 0.0000001f) | !((((_e2493 <= _e2493) && (0f <= 0f)) && (_e2493 == 0f)))) {
                            fl[(0u + _e2420)] = bitcast<u32>(_e2493);
                            _134_[0u] = 0u;
                            _134_[(0u + 1u)] = 0u;
                            _134_[(0u + 2u)] = 0u;
                            _134_[(0u + _e2420)] = bitcast<u32>(1f);
                            let _e2527 = _134_[0u];
                            let _e2529 = (_e2416 * bitcast<f32>(_e2527));
                            let _e2532 = _134_[(0u + 1u)];
                            let _e2534 = (_e2416 * bitcast<f32>(_e2532));
                            let _e2537 = _134_[(0u + 2u)];
                            let _e2539 = (_e2416 * bitcast<f32>(_e2537));
                            na_2[0u] = bitcast<u32>(_e2529);
                            na_2[(0u + 1u)] = bitcast<u32>(_e2534);
                            na_2[(0u + 2u)] = bitcast<u32>(_e2539);
                            let _e2551 = ((_e2412 * _e2539) - (_e2411 * _e2534));
                            let _e2554 = ((_e2411 * _e2529) - (_e2413 * _e2539));
                            let _e2557 = ((_e2413 * _e2534) - (_e2412 * _e2529));
                            ta_2[0u] = bitcast<u32>(_e2551);
                            ta_2[(0u + 1u)] = bitcast<u32>(_e2554);
                            ta_2[(0u + 2u)] = bitcast<u32>(_e2557);
                            x_u002e_sroa_u002e_0_u002e_0_7 = 0u;
                            loop {
                                let _e2570 = x_u002e_sroa_u002e_0_u002e_0_7;
                                let _e2574 = ta_2[(0u + _e2570)];
                                let _e2575 = bitcast<f32>(_e2574);
                                let _e2576 = (_e2486 * _e2575);
                                let _e2581 = (0u + ((_e2570 * 24u) / 4u));
                                let _e2583 = (_e2581 + 18u);
                                let _e2587 = na_2[(0u + _e2570)];
                                let _e2588 = bitcast<f32>(_e2587);
                                let _e2589 = (_e2486 * _e2588);
                                let _e2592 = h[_e2581];
                                h[_e2581] = bitcast<u32>((bitcast<f32>(_e2592) + (_e2529 * _e2589)));
                                let _e2600 = (_e2581 + 21u);
                                let _e2603 = h[_e2600];
                                h[_e2600] = bitcast<u32>(((_e2551 * _e2576) + bitcast<f32>(_e2603)));
                                let _e2611 = (_e2581 + 3u);
                                let _e2614 = h[_e2611];
                                h[_e2611] = bitcast<u32>(((_e2551 * _e2589) + bitcast<f32>(_e2614)));
                                let _e2623 = h[_e2583];
                                h[_e2583] = bitcast<u32>(((_e2529 * _e2576) + bitcast<f32>(_e2623)));
                                let _e2631 = (_e2581 + 1u);
                                let _e2634 = h[_e2631];
                                h[_e2631] = bitcast<u32>(((_e2534 * _e2589) + bitcast<f32>(_e2634)));
                                let _e2642 = (_e2581 + 22u);
                                let _e2645 = h[_e2642];
                                h[_e2642] = bitcast<u32>(((_e2554 * _e2576) + bitcast<f32>(_e2645)));
                                let _e2653 = (_e2581 + 4u);
                                let _e2656 = h[_e2653];
                                h[_e2653] = bitcast<u32>(((_e2554 * _e2589) + bitcast<f32>(_e2656)));
                                let _e2664 = (_e2581 + 19u);
                                let _e2667 = h[_e2664];
                                h[_e2664] = bitcast<u32>(((_e2534 * _e2576) + bitcast<f32>(_e2667)));
                                let _e2675 = (_e2581 + 2u);
                                let _e2678 = h[_e2675];
                                h[_e2675] = bitcast<u32>(((_e2539 * _e2589) + bitcast<f32>(_e2678)));
                                let _e2686 = (_e2581 + 23u);
                                let _e2689 = h[_e2686];
                                h[_e2686] = bitcast<u32>(((_e2557 * _e2576) + bitcast<f32>(_e2689)));
                                let _e2697 = (_e2581 + 5u);
                                let _e2700 = h[_e2697];
                                h[_e2697] = bitcast<u32>(((_e2557 * _e2589) + bitcast<f32>(_e2700)));
                                let _e2708 = (_e2581 + 20u);
                                let _e2711 = h[_e2708];
                                h[_e2708] = bitcast<u32>(((_e2539 * _e2576) + bitcast<f32>(_e2711)));
                                let _e2719 = (0u + _e2570);
                                let _e2722 = b[_e2719];
                                b[_e2719] = bitcast<u32>(((_e2493 * _e2588) + bitcast<f32>(_e2722)));
                                let _e2730 = (_e2719 + 3u);
                                let _e2733 = b[_e2730];
                                b[_e2730] = bitcast<u32>(((_e2493 * _e2575) + bitcast<f32>(_e2733)));
                                let _e2740 = (_e2570 + 1u);
                                if (_e2740 == 3u) {
                                    break;
                                } else {
                                    x_u002e_sroa_u002e_0_u002e_0_7 = _e2740;
                                    continue;
                                }
                            }
                        }
                        let _e2751 = (_e2420 + 1u);
                        if (_e2751 == 3u) {
                            break;
                        } else {
                            lane1_u002e_sroa_u002e_0_ = _e2751;
                            continue;
                        }
                    }
                }
                let _e2768 = (_e1018 == global_invocation_id.x);
                let _e2771 = b[_e946];
                let _e2775 = b[_e954];
                let _e2779 = b[_e962];
                let _e2783 = fl[0u];
                let _e2784 = bitcast<f32>(_e2783);
                let _e2788 = ((_e2784 * 0f) + 0f);
                let _e2791 = fl[_e928];
                let _e2792 = bitcast<f32>(_e2791);
                let _e2794 = (_e2792 * 0f);
                let _e2795 = (_e2788 + _e2794);
                let _e2798 = fl[_e930];
                let _e2799 = bitcast<f32>(_e2798);
                let _e2801 = (_e2799 * 0f);
                let _e2804 = b[_e946];
                let _e2808 = b[_e954];
                let _e2812 = b[_e962];
                unnamed_15 = bitcast<f32>(_e2812);
                unnamed_16 = bitcast<f32>(_e2808);
                unnamed_17 = bitcast<f32>(_e2804);
                u002e_promoted416431_ = bitcast<f32>(_e2779);
                u002e_promoted406426_ = bitcast<f32>(_e2775);
                u002e_promoted396421_ = bitcast<f32>(_e2771);
                owner_u002e_sroa_u002e_0_u002e_051_ = 0u;
                loop {
                    let _e2823 = unnamed_15;
                    let _e2825 = unnamed_16;
                    let _e2827 = unnamed_17;
                    let _e2829 = u002e_promoted416431_;
                    let _e2831 = u002e_promoted406426_;
                    let _e2833 = u002e_promoted396421_;
                    let _e2835 = owner_u002e_sroa_u002e_0_u002e_051_;
                    let _e2837 = (_e2835 == 0u);
                    if _e2837 {
                        if _e2768 {
                            r_u002e_sroa_u002e_0_u002e_0_ = (_e1619 + _e1800);
                            r_u002e_sroa_u002e_6_u002e_0_ = (_e1625 + _e1802);
                            r_u002e_sroa_u002e_8_u002e_0_ = (_e1631 + _e1804);
                            let _e2842 = r_u002e_sroa_u002e_0_u002e_0_;
                            let _e2844 = r_u002e_sroa_u002e_6_u002e_0_;
                            let _e2846 = r_u002e_sroa_u002e_8_u002e_0_;
                            let _e2849 = (_e2844 + 0f);
                            let _e2851 = (_e2846 + 0f);
                            let _e2860 = (0f - (_e2784 * _e2842));
                            let _e2865 = (_e2842 + 0f);
                            let _e2867 = (_e2792 * _e2844);
                            let _e2879 = (_e2799 * _e2846);
                            let _e2893 = length(vec3<f32>(((((_e2784 * (_e2842 - _e2842)) + 0f) - _e2867) - _e2879), (_e2801 + (_e2794 + ((_e2784 * _e2849) + 0f))), (_e2801 + (_e2794 + ((_e2784 * _e2851) + 0f)))));
                            let _e2895 = length(vec3<f32>((_e2801 + (_e2788 + (_e2792 * _e2865))), ((_e2860 + (_e2792 * (_e2844 - _e2844))) - _e2879), (_e2801 + (_e2788 + (_e2792 * _e2851)))));
                            let _e2897 = length(vec3<f32>((_e2795 + (_e2799 * _e2865)), (_e2795 + (_e2799 * _e2849)), ((_e2860 - _e2867) + (_e2799 * (_e2846 - _e2846)))));
                            let _e2900 = h[_e940];
                            let _e2901 = bitcast<f32>(_e2900);
                            let _e2904 = h[_e942];
                            let _e2905 = bitcast<f32>(_e2904);
                            let _e2908 = h[_e944];
                            let _e2909 = bitcast<f32>(_e2908);
                            let _e2912 = h[_e948];
                            let _e2913 = bitcast<f32>(_e2912);
                            let _e2916 = h[_e950];
                            let _e2917 = bitcast<f32>(_e2916);
                            let _e2920 = h[_e952];
                            let _e2921 = bitcast<f32>(_e2920);
                            let _e2924 = h[_e956];
                            let _e2925 = bitcast<f32>(_e2924);
                            let _e2928 = h[_e958];
                            let _e2929 = bitcast<f32>(_e2928);
                            let _e2932 = h[_e960];
                            let _e2933 = bitcast<f32>(_e2932);
                            if !((((_e2893 <= _e2893) && (0f <= 0f)) && (_e2893 == 0f))) {
                                let _e2941 = (_e2893 + _e2901);
                                h[_e940] = bitcast<u32>(_e2941);
                                let _e2946 = (_e2893 * 0f);
                                let _e2947 = (_e2946 + _e2905);
                                h[_e942] = bitcast<u32>(_e2947);
                                let _e2951 = (_e2946 + _e2909);
                                h[_e944] = bitcast<u32>(_e2951);
                                let _e2956 = (_e2833 + 0f);
                                let _e2957 = (_e2946 + _e2913);
                                h[_e948] = bitcast<u32>(_e2957);
                                let _e2962 = (_e2946 * 0f);
                                let _e2963 = (_e2962 + _e2917);
                                h[_e950] = bitcast<u32>(_e2963);
                                let _e2967 = (_e2962 + _e2921);
                                h[_e952] = bitcast<u32>(_e2967);
                                let _e2972 = (_e2831 + 0f);
                                let _e2973 = (_e2946 + _e2925);
                                h[_e956] = bitcast<u32>(_e2973);
                                let _e2977 = (_e2962 + _e2929);
                                h[_e958] = bitcast<u32>(_e2977);
                                let _e2981 = (_e2962 + _e2933);
                                h[_e960] = bitcast<u32>(_e2981);
                                let _e2986 = (_e2829 + 0f);
                                unnamed_39 = _e2986;
                                unnamed_40 = _e2972;
                                unnamed_41 = _e2956;
                                unnamed_42 = _e2986;
                                _17_u002e_2_u002e_2_8 = _e2981;
                                _17_u002e_1_u002e_2_8 = _e2977;
                                _17_u002e_265_ = _e2973;
                                unnamed_43 = _e2972;
                                _17_u002e_2_u002e_1_9 = _e2967;
                                _17_u002e_1_u002e_1_9 = _e2963;
                                _17_u002e_161_ = _e2957;
                                unnamed_44 = _e2956;
                                _17_u002e_2_8 = _e2951;
                                _17_u002e_1_9 = _e2947;
                                _17_24 = _e2941;
                            } else {
                                unnamed_39 = _e2823;
                                unnamed_40 = _e2825;
                                unnamed_41 = _e2827;
                                unnamed_42 = _e2829;
                                _17_u002e_2_u002e_2_8 = _e2933;
                                _17_u002e_1_u002e_2_8 = _e2929;
                                _17_u002e_265_ = _e2925;
                                unnamed_43 = _e2831;
                                _17_u002e_2_u002e_1_9 = _e2921;
                                _17_u002e_1_u002e_1_9 = _e2917;
                                _17_u002e_161_ = _e2913;
                                unnamed_44 = _e2833;
                                _17_u002e_2_8 = _e2909;
                                _17_u002e_1_9 = _e2905;
                                _17_24 = _e2901;
                            }
                            let _e3018 = unnamed_39;
                            let _e3020 = unnamed_40;
                            let _e3022 = unnamed_41;
                            let _e3024 = unnamed_42;
                            let _e3026 = _17_u002e_2_u002e_2_8;
                            let _e3028 = _17_u002e_1_u002e_2_8;
                            let _e3030 = _17_u002e_265_;
                            let _e3032 = unnamed_43;
                            let _e3034 = _17_u002e_2_u002e_1_9;
                            let _e3036 = _17_u002e_1_u002e_1_9;
                            let _e3038 = _17_u002e_161_;
                            let _e3040 = unnamed_44;
                            let _e3042 = _17_u002e_2_8;
                            let _e3044 = _17_u002e_1_9;
                            let _e3046 = _17_24;
                            if !((((_e2895 <= _e2895) && (0f <= 0f)) && (_e2895 == 0f))) {
                                let _e3055 = (_e2895 * 0f);
                                let _e3057 = (_e3055 * 0f);
                                let _e3058 = (_e3057 + _e3046);
                                h[_e940] = bitcast<u32>(_e3058);
                                let _e3062 = (_e3055 + _e3044);
                                h[_e942] = bitcast<u32>(_e3062);
                                let _e3066 = (_e3057 + _e3042);
                                h[_e944] = bitcast<u32>(_e3066);
                                let _e3071 = (_e3040 + 0f);
                                let _e3072 = (_e3055 + _e3038);
                                h[_e948] = bitcast<u32>(_e3072);
                                let _e3076 = (_e2895 + _e3036);
                                h[_e950] = bitcast<u32>(_e3076);
                                let _e3080 = (_e3055 + _e3034);
                                h[_e952] = bitcast<u32>(_e3080);
                                let _e3085 = (_e3032 + 0f);
                                let _e3086 = (_e3057 + _e3030);
                                h[_e956] = bitcast<u32>(_e3086);
                                let _e3090 = (_e3055 + _e3028);
                                h[_e958] = bitcast<u32>(_e3090);
                                let _e3094 = (_e3057 + _e3026);
                                h[_e960] = bitcast<u32>(_e3094);
                                let _e3099 = (_e3024 + 0f);
                                unnamed_33 = _e3099;
                                unnamed_34 = _e3085;
                                unnamed_35 = _e3071;
                                unnamed_36 = _e3099;
                                _17_u002e_2_u002e_2_u002e_1_ = _e3094;
                                _17_u002e_1_u002e_2_u002e_1_ = _e3090;
                                _17_u002e_265_u002e_1_ = _e3086;
                                unnamed_37 = _e3085;
                                _17_u002e_2_u002e_1_u002e_1_ = _e3080;
                                _17_u002e_1_u002e_1_u002e_1_ = _e3076;
                                _17_u002e_161_u002e_1_ = _e3072;
                                unnamed_38 = _e3071;
                                _17_u002e_2_u002e_1_8 = _e3066;
                                _17_u002e_1_u002e_1_8 = _e3062;
                                _17_u002e_1_8 = _e3058;
                            } else {
                                unnamed_33 = _e3018;
                                unnamed_34 = _e3020;
                                unnamed_35 = _e3022;
                                unnamed_36 = _e3024;
                                _17_u002e_2_u002e_2_u002e_1_ = _e3026;
                                _17_u002e_1_u002e_2_u002e_1_ = _e3028;
                                _17_u002e_265_u002e_1_ = _e3030;
                                unnamed_37 = _e3032;
                                _17_u002e_2_u002e_1_u002e_1_ = _e3034;
                                _17_u002e_1_u002e_1_u002e_1_ = _e3036;
                                _17_u002e_161_u002e_1_ = _e3038;
                                unnamed_38 = _e3040;
                                _17_u002e_2_u002e_1_8 = _e3042;
                                _17_u002e_1_u002e_1_8 = _e3044;
                                _17_u002e_1_8 = _e3046;
                            }
                            let _e3131 = unnamed_33;
                            let _e3133 = unnamed_34;
                            let _e3135 = unnamed_35;
                            let _e3137 = unnamed_36;
                            let _e3139 = _17_u002e_2_u002e_2_u002e_1_;
                            let _e3141 = _17_u002e_1_u002e_2_u002e_1_;
                            let _e3143 = _17_u002e_265_u002e_1_;
                            let _e3145 = unnamed_37;
                            let _e3147 = _17_u002e_2_u002e_1_u002e_1_;
                            let _e3149 = _17_u002e_1_u002e_1_u002e_1_;
                            let _e3151 = _17_u002e_161_u002e_1_;
                            let _e3153 = unnamed_38;
                            let _e3155 = _17_u002e_2_u002e_1_8;
                            let _e3157 = _17_u002e_1_u002e_1_8;
                            let _e3159 = _17_u002e_1_8;
                            if !((((_e2897 <= _e2897) && (0f <= 0f)) && (_e2897 == 0f))) {
                                let _e3168 = (_e2897 * 0f);
                                let _e3170 = (_e3168 * 0f);
                                h[_e940] = bitcast<u32>((_e3170 + _e3159));
                                h[_e942] = bitcast<u32>((_e3170 + _e3157));
                                h[_e944] = bitcast<u32>((_e3168 + _e3155));
                                let _e3184 = (_e3153 + 0f);
                                h[_e948] = bitcast<u32>((_e3170 + _e3151));
                                h[_e950] = bitcast<u32>((_e3170 + _e3149));
                                h[_e952] = bitcast<u32>((_e3168 + _e3147));
                                let _e3198 = (_e3145 + 0f);
                                h[_e956] = bitcast<u32>((_e3168 + _e3143));
                                h[_e958] = bitcast<u32>((_e3168 + _e3141));
                                h[_e960] = bitcast<u32>((_e2897 + _e3139));
                                let _e3212 = (_e3137 + 0f);
                                unnamed = _e3212;
                                unnamed_1 = _e3198;
                                unnamed_2 = _e3184;
                                u002e_promoted416428_ = _e3212;
                                u002e_promoted406423_ = _e3198;
                                u002e_promoted396418_ = _e3184;
                            } else {
                                unnamed = _e3131;
                                unnamed_1 = _e3133;
                                unnamed_2 = _e3135;
                                u002e_promoted416428_ = _e3137;
                                u002e_promoted406423_ = _e3145;
                                u002e_promoted396418_ = _e3153;
                            }
                        } else {
                            unnamed = _e2823;
                            unnamed_1 = _e2825;
                            unnamed_2 = _e2827;
                            u002e_promoted416428_ = _e2829;
                            u002e_promoted406423_ = _e2831;
                            u002e_promoted396418_ = _e2833;
                        }
                    } else {
                        if (_e1024 == global_invocation_id.x) {
                            r_u002e_sroa_u002e_0_u002e_0_ = -(_e1652);
                            r_u002e_sroa_u002e_6_u002e_0_ = -(_e1658);
                            r_u002e_sroa_u002e_8_u002e_0_ = -(_e1664);
                            let _e3235 = r_u002e_sroa_u002e_0_u002e_0_;
                            let _e3237 = r_u002e_sroa_u002e_6_u002e_0_;
                            let _e3239 = r_u002e_sroa_u002e_8_u002e_0_;
                            let _e3242 = (_e3237 + 0f);
                            let _e3244 = (_e3239 + 0f);
                            let _e3253 = (0f - (_e2784 * _e3235));
                            let _e3258 = (_e3235 + 0f);
                            let _e3260 = (_e2792 * _e3237);
                            let _e3272 = (_e2799 * _e3239);
                            let _e3286 = length(vec3<f32>(((((_e2784 * (_e3235 - _e3235)) + 0f) - _e3260) - _e3272), (_e2801 + (_e2794 + ((_e2784 * _e3242) + 0f))), (_e2801 + (_e2794 + ((_e2784 * _e3244) + 0f)))));
                            let _e3288 = length(vec3<f32>((_e2801 + (_e2788 + (_e2792 * _e3258))), ((_e3253 + (_e2792 * (_e3237 - _e3237))) - _e3272), (_e2801 + (_e2788 + (_e2792 * _e3244)))));
                            let _e3290 = length(vec3<f32>((_e2795 + (_e2799 * _e3258)), (_e2795 + (_e2799 * _e3242)), ((_e3253 - _e3260) + (_e2799 * (_e3239 - _e3239)))));
                            let _e3293 = h[_e940];
                            let _e3294 = bitcast<f32>(_e3293);
                            let _e3297 = h[_e942];
                            let _e3298 = bitcast<f32>(_e3297);
                            let _e3301 = h[_e944];
                            let _e3302 = bitcast<f32>(_e3301);
                            let _e3305 = h[_e948];
                            let _e3306 = bitcast<f32>(_e3305);
                            let _e3309 = h[_e950];
                            let _e3310 = bitcast<f32>(_e3309);
                            let _e3313 = h[_e952];
                            let _e3314 = bitcast<f32>(_e3313);
                            let _e3317 = h[_e956];
                            let _e3318 = bitcast<f32>(_e3317);
                            let _e3321 = h[_e958];
                            let _e3322 = bitcast<f32>(_e3321);
                            let _e3325 = h[_e960];
                            let _e3326 = bitcast<f32>(_e3325);
                            if !((((_e3286 <= _e3286) && (0f <= 0f)) && (_e3286 == 0f))) {
                                let _e3334 = (_e3286 + _e3294);
                                h[_e940] = bitcast<u32>(_e3334);
                                let _e3339 = (_e3286 * 0f);
                                let _e3340 = (_e3339 + _e3298);
                                h[_e942] = bitcast<u32>(_e3340);
                                let _e3344 = (_e3339 + _e3302);
                                h[_e944] = bitcast<u32>(_e3344);
                                let _e3349 = (_e2833 + 0f);
                                let _e3350 = (_e3339 + _e3306);
                                h[_e948] = bitcast<u32>(_e3350);
                                let _e3355 = (_e3339 * 0f);
                                let _e3356 = (_e3355 + _e3310);
                                h[_e950] = bitcast<u32>(_e3356);
                                let _e3360 = (_e3355 + _e3314);
                                h[_e952] = bitcast<u32>(_e3360);
                                let _e3365 = (_e2831 + 0f);
                                let _e3366 = (_e3339 + _e3318);
                                h[_e956] = bitcast<u32>(_e3366);
                                let _e3370 = (_e3355 + _e3322);
                                h[_e958] = bitcast<u32>(_e3370);
                                let _e3374 = (_e3355 + _e3326);
                                h[_e960] = bitcast<u32>(_e3374);
                                let _e3379 = (_e2829 + 0f);
                                unnamed_39 = _e3379;
                                unnamed_40 = _e3365;
                                unnamed_41 = _e3349;
                                unnamed_42 = _e3379;
                                _17_u002e_2_u002e_2_8 = _e3374;
                                _17_u002e_1_u002e_2_8 = _e3370;
                                _17_u002e_265_ = _e3366;
                                unnamed_43 = _e3365;
                                _17_u002e_2_u002e_1_9 = _e3360;
                                _17_u002e_1_u002e_1_9 = _e3356;
                                _17_u002e_161_ = _e3350;
                                unnamed_44 = _e3349;
                                _17_u002e_2_8 = _e3344;
                                _17_u002e_1_9 = _e3340;
                                _17_24 = _e3334;
                            } else {
                                unnamed_39 = _e2823;
                                unnamed_40 = _e2825;
                                unnamed_41 = _e2827;
                                unnamed_42 = _e2829;
                                _17_u002e_2_u002e_2_8 = _e3326;
                                _17_u002e_1_u002e_2_8 = _e3322;
                                _17_u002e_265_ = _e3318;
                                unnamed_43 = _e2831;
                                _17_u002e_2_u002e_1_9 = _e3314;
                                _17_u002e_1_u002e_1_9 = _e3310;
                                _17_u002e_161_ = _e3306;
                                unnamed_44 = _e2833;
                                _17_u002e_2_8 = _e3302;
                                _17_u002e_1_9 = _e3298;
                                _17_24 = _e3294;
                            }
                            let _e3411 = unnamed_39;
                            let _e3413 = unnamed_40;
                            let _e3415 = unnamed_41;
                            let _e3417 = unnamed_42;
                            let _e3419 = _17_u002e_2_u002e_2_8;
                            let _e3421 = _17_u002e_1_u002e_2_8;
                            let _e3423 = _17_u002e_265_;
                            let _e3425 = unnamed_43;
                            let _e3427 = _17_u002e_2_u002e_1_9;
                            let _e3429 = _17_u002e_1_u002e_1_9;
                            let _e3431 = _17_u002e_161_;
                            let _e3433 = unnamed_44;
                            let _e3435 = _17_u002e_2_8;
                            let _e3437 = _17_u002e_1_9;
                            let _e3439 = _17_24;
                            if !((((_e3288 <= _e3288) && (0f <= 0f)) && (_e3288 == 0f))) {
                                let _e3448 = (_e3288 * 0f);
                                let _e3450 = (_e3448 * 0f);
                                let _e3451 = (_e3450 + _e3439);
                                h[_e940] = bitcast<u32>(_e3451);
                                let _e3455 = (_e3448 + _e3437);
                                h[_e942] = bitcast<u32>(_e3455);
                                let _e3459 = (_e3450 + _e3435);
                                h[_e944] = bitcast<u32>(_e3459);
                                let _e3464 = (_e3433 + 0f);
                                let _e3465 = (_e3448 + _e3431);
                                h[_e948] = bitcast<u32>(_e3465);
                                let _e3469 = (_e3288 + _e3429);
                                h[_e950] = bitcast<u32>(_e3469);
                                let _e3473 = (_e3448 + _e3427);
                                h[_e952] = bitcast<u32>(_e3473);
                                let _e3478 = (_e3425 + 0f);
                                let _e3479 = (_e3450 + _e3423);
                                h[_e956] = bitcast<u32>(_e3479);
                                let _e3483 = (_e3448 + _e3421);
                                h[_e958] = bitcast<u32>(_e3483);
                                let _e3487 = (_e3450 + _e3419);
                                h[_e960] = bitcast<u32>(_e3487);
                                let _e3492 = (_e3417 + 0f);
                                unnamed_33 = _e3492;
                                unnamed_34 = _e3478;
                                unnamed_35 = _e3464;
                                unnamed_36 = _e3492;
                                _17_u002e_2_u002e_2_u002e_1_ = _e3487;
                                _17_u002e_1_u002e_2_u002e_1_ = _e3483;
                                _17_u002e_265_u002e_1_ = _e3479;
                                unnamed_37 = _e3478;
                                _17_u002e_2_u002e_1_u002e_1_ = _e3473;
                                _17_u002e_1_u002e_1_u002e_1_ = _e3469;
                                _17_u002e_161_u002e_1_ = _e3465;
                                unnamed_38 = _e3464;
                                _17_u002e_2_u002e_1_8 = _e3459;
                                _17_u002e_1_u002e_1_8 = _e3455;
                                _17_u002e_1_8 = _e3451;
                            } else {
                                unnamed_33 = _e3411;
                                unnamed_34 = _e3413;
                                unnamed_35 = _e3415;
                                unnamed_36 = _e3417;
                                _17_u002e_2_u002e_2_u002e_1_ = _e3419;
                                _17_u002e_1_u002e_2_u002e_1_ = _e3421;
                                _17_u002e_265_u002e_1_ = _e3423;
                                unnamed_37 = _e3425;
                                _17_u002e_2_u002e_1_u002e_1_ = _e3427;
                                _17_u002e_1_u002e_1_u002e_1_ = _e3429;
                                _17_u002e_161_u002e_1_ = _e3431;
                                unnamed_38 = _e3433;
                                _17_u002e_2_u002e_1_8 = _e3435;
                                _17_u002e_1_u002e_1_8 = _e3437;
                                _17_u002e_1_8 = _e3439;
                            }
                            let _e3524 = unnamed_33;
                            let _e3526 = unnamed_34;
                            let _e3528 = unnamed_35;
                            let _e3530 = unnamed_36;
                            let _e3532 = _17_u002e_2_u002e_2_u002e_1_;
                            let _e3534 = _17_u002e_1_u002e_2_u002e_1_;
                            let _e3536 = _17_u002e_265_u002e_1_;
                            let _e3538 = unnamed_37;
                            let _e3540 = _17_u002e_2_u002e_1_u002e_1_;
                            let _e3542 = _17_u002e_1_u002e_1_u002e_1_;
                            let _e3544 = _17_u002e_161_u002e_1_;
                            let _e3546 = unnamed_38;
                            let _e3548 = _17_u002e_2_u002e_1_8;
                            let _e3550 = _17_u002e_1_u002e_1_8;
                            let _e3552 = _17_u002e_1_8;
                            if !((((_e3290 <= _e3290) && (0f <= 0f)) && (_e3290 == 0f))) {
                                let _e3561 = (_e3290 * 0f);
                                let _e3563 = (_e3561 * 0f);
                                h[_e940] = bitcast<u32>((_e3563 + _e3552));
                                h[_e942] = bitcast<u32>((_e3563 + _e3550));
                                h[_e944] = bitcast<u32>((_e3561 + _e3548));
                                let _e3577 = (_e3546 + 0f);
                                h[_e948] = bitcast<u32>((_e3563 + _e3544));
                                h[_e950] = bitcast<u32>((_e3563 + _e3542));
                                h[_e952] = bitcast<u32>((_e3561 + _e3540));
                                let _e3591 = (_e3538 + 0f);
                                h[_e956] = bitcast<u32>((_e3561 + _e3536));
                                h[_e958] = bitcast<u32>((_e3561 + _e3534));
                                h[_e960] = bitcast<u32>((_e3290 + _e3532));
                                let _e3605 = (_e3530 + 0f);
                                unnamed = _e3605;
                                unnamed_1 = _e3591;
                                unnamed_2 = _e3577;
                                u002e_promoted416428_ = _e3605;
                                u002e_promoted406423_ = _e3591;
                                u002e_promoted396418_ = _e3577;
                            } else {
                                unnamed = _e3524;
                                unnamed_1 = _e3526;
                                unnamed_2 = _e3528;
                                u002e_promoted416428_ = _e3530;
                                u002e_promoted406423_ = _e3538;
                                u002e_promoted396418_ = _e3546;
                            }
                        } else {
                            unnamed = _e2823;
                            unnamed_1 = _e2825;
                            unnamed_2 = _e2827;
                            u002e_promoted416428_ = _e2829;
                            u002e_promoted406423_ = _e2831;
                            u002e_promoted396418_ = _e2833;
                        }
                    }
                    let _e3625 = unnamed;
                    out_u002e_482_ = _e3625;
                    let _e3628 = unnamed_1;
                    out_u002e_483_ = _e3628;
                    let _e3631 = unnamed_2;
                    out_u002e_484_ = _e3631;
                    let _e3634 = u002e_promoted416428_;
                    let _e3636 = u002e_promoted406423_;
                    let _e3638 = u002e_promoted396418_;
                    if _e2837 {
                        unnamed_15 = _e3625;
                        unnamed_16 = _e3628;
                        unnamed_17 = _e3631;
                        u002e_promoted416431_ = _e3634;
                        u002e_promoted406426_ = _e3636;
                        u002e_promoted396421_ = _e3638;
                        owner_u002e_sroa_u002e_0_u002e_051_ = (_e2835 + 1u);
                        continue;
                    } else {
                        break;
                    }
                }
                let _e3655 = out_u002e_484_;
                let _e3657 = out_u002e_483_;
                let _e3659 = out_u002e_482_;
                b[_e946] = bitcast<u32>(_e3655);
                b[_e954] = bitcast<u32>(_e3657);
                b[_e962] = bitcast<u32>(_e3659);
                if _e1798 {
                    let _e3675 = ((_e1071 * _e1204) + (((_e1076 * _e1199) - (_e1061 * _e1214)) - (_e1066 * _e1209)));
                    let _e3682 = ((((_e1076 * _e1204) + (_e1061 * _e1209)) - (_e1066 * _e1214)) - (_e1071 * _e1199));
                    let _e3689 = (((_e1066 * _e1199) + ((_e1076 * _e1209) - (_e1061 * _e1204))) - (_e1071 * _e1214));
                    let _e3696 = ((_e1071 * _e1209) + ((_e1066 * _e1204) + ((_e1061 * _e1199) + (_e1076 * _e1214))));
                    let _e3703 = ((_e1091 * _e1224) + (((_e1096 * _e1219) - (_e1081 * _e1234)) - (_e1086 * _e1229)));
                    let _e3710 = ((((_e1096 * _e1224) + (_e1081 * _e1229)) - (_e1086 * _e1234)) - (_e1091 * _e1219));
                    let _e3717 = (((_e1086 * _e1219) + ((_e1096 * _e1229) - (_e1081 * _e1224))) - (_e1091 * _e1234));
                    let _e3724 = ((_e1091 * _e1229) + ((_e1086 * _e1224) + ((_e1081 * _e1219) + (_e1096 * _e1234))));
                    let _e3725 = -(_e1355);
                    let _e3732 = ((_e3689 * _e1355) + (((_e3675 * _e1365) - (_e3696 * _e1350)) - (_e3682 * _e1360)));
                    let _e3739 = ((((_e3675 * _e1360) - (_e3696 * _e1355)) + (_e3682 * _e1365)) - (_e3689 * _e1350));
                    let _e3746 = ((_e3689 * _e1365) + ((_e3682 * _e1350) + ((_e3675 * _e3725) - (_e3696 * _e1360))));
                    let _e3753 = ((_e3689 * _e1360) + ((_e3682 * _e1355) + ((_e3675 * _e1350) + (_e3696 * _e1365))));
                    let _e3755 = (_e3753 < 0f);
                    let _e3759 = select(_e3746, -(_e3746), _e3755);
                    let _e3760 = select(_e3739, -(_e3739), _e3755);
                    let _e3761 = select(_e3732, -(_e3732), _e3755);
                    let _e3763 = length(vec3<f32>(_e3761, _e3760, _e3759));
                    if (_e3763 < 0.000000001f) {
                        diff[0u] = 0u;
                        diff[(0u + 1u)] = 0u;
                        diff[(0u + 2u)] = 0u;
                    } else {
                        let _e3780 = (atan2(_e3763, abs(_e3753)) * 2f);
                        diff[0u] = bitcast<u32>(((_e3761 * _e3780) / _e3763));
                        diff[(0u + 1u)] = bitcast<u32>(((_e3760 * _e3780) / _e3763));
                        diff[(0u + 2u)] = bitcast<u32>(((_e3759 * _e3780) / _e3763));
                    }
                    let _e3802 = ((_e3717 * _e1355) + (((_e3703 * _e1365) - (_e3724 * _e1350)) - (_e3710 * _e1360)));
                    let _e3809 = ((((_e3703 * _e1360) - (_e3724 * _e1355)) + (_e3710 * _e1365)) - (_e3717 * _e1350));
                    let _e3816 = ((_e3717 * _e1365) + ((_e3710 * _e1350) + ((_e3703 * _e3725) - (_e3724 * _e1360))));
                    let _e3823 = ((_e3717 * _e1360) + ((_e3710 * _e1355) + ((_e3703 * _e1350) + (_e3724 * _e1365))));
                    let _e3825 = (_e3823 < 0f);
                    let _e3829 = select(_e3816, -(_e3816), _e3825);
                    let _e3830 = select(_e3809, -(_e3809), _e3825);
                    let _e3831 = select(_e3802, -(_e3802), _e3825);
                    let _e3833 = length(vec3<f32>(_e3831, _e3830, _e3829));
                    if (_e3833 < 0.000000001f) {
                        diff0_[0u] = 0u;
                        diff0_[(0u + 1u)] = 0u;
                        diff0_[(0u + 2u)] = 0u;
                    } else {
                        let _e3850 = (atan2(_e3833, abs(_e3823)) * 2f);
                        diff0_[0u] = bitcast<u32>(((_e3831 * _e3850) / _e3833));
                        diff0_[(0u + 1u)] = bitcast<u32>(((_e3830 * _e3850) / _e3833));
                        diff0_[(0u + 2u)] = bitcast<u32>(((_e3829 * _e3850) / _e3833));
                    }
                    let _e3867 = (_e1066 * 0f);
                    let _e3869 = (_e1071 * 0f);
                    let _e3871 = (_e1076 + (_e3867 - _e3869));
                    let _e3873 = (_e1061 * 0f);
                    let _e3876 = (_e1076 * 0f);
                    let _e3877 = ((_e1071 - _e3873) + _e3876);
                    let _e3879 = ((_e3873 - _e1066) + _e3876);
                    let _e3902 = ((_e3867 - _e1071) + _e3876);
                    let _e3904 = (_e1076 + (_e3869 - _e3873));
                    let _e3906 = ((_e1061 - _e3867) + _e3876);
                    let _e3929 = ((_e1066 - _e3869) + _e3876);
                    let _e3931 = ((_e3869 - _e1061) + _e3876);
                    let _e3933 = ((_e3873 - _e3867) + _e1076);
                    let _e3959 = storage_0_7_[(_e1014 + 23u)];
                    let _e3964 = storage_0_7_[(_e1014 + 24u)];
                    let _e3969 = storage_0_7_[(_e1014 + 25u)];
                    lam_1[0u] = bitcast<u32>(_e3959);
                    lam_1[(0u + 1u)] = bitcast<u32>(_e3964);
                    lam_1[(0u + 2u)] = bitcast<u32>(_e3969);
                    let _e3983 = storage_0_7_[(_e1014 + 26u)];
                    let _e3988 = storage_0_7_[(_e1014 + 27u)];
                    let _e3993 = storage_0_7_[(_e1014 + 28u)];
                    pen_1[0u] = bitcast<u32>(_e3983);
                    pen_1[(0u + 1u)] = bitcast<u32>(_e3988);
                    pen_1[(0u + 2u)] = bitcast<u32>(_e3993);
                    let _e4005 = h[_e940];
                    let _e4009 = h[_e942];
                    let _e4013 = h[_e944];
                    let _e4017 = b[_e946];
                    let _e4021 = h[_e948];
                    let _e4025 = h[_e950];
                    let _e4029 = h[_e952];
                    let _e4033 = b[_e954];
                    let _e4037 = h[_e956];
                    let _e4041 = h[_e958];
                    let _e4045 = h[_e960];
                    let _e4049 = b[_e962];
                    let _e4053 = h[_e940];
                    let _e4057 = h[_e942];
                    let _e4061 = h[_e944];
                    let _e4065 = b[_e946];
                    let _e4069 = h[_e948];
                    let _e4073 = h[_e950];
                    let _e4077 = h[_e952];
                    let _e4081 = b[_e954];
                    let _e4085 = h[_e956];
                    let _e4089 = h[_e958];
                    let _e4093 = h[_e960];
                    let _e4097 = b[_e962];
                    unnamed_9 = bitcast<f32>(_e4097);
                    _17_u002e_2_u002e_2_2 = bitcast<f32>(_e4093);
                    _17_u002e_1_u002e_2_2 = bitcast<f32>(_e4089);
                    _17_6 = bitcast<f32>(_e4085);
                    unnamed_10 = bitcast<f32>(_e4081);
                    _17_u002e_2_u002e_1_2 = bitcast<f32>(_e4077);
                    _17_u002e_1_u002e_1_2 = bitcast<f32>(_e4073);
                    _17_7 = bitcast<f32>(_e4069);
                    unnamed_11 = bitcast<f32>(_e4065);
                    _17_u002e_2_2 = bitcast<f32>(_e4061);
                    _17_u002e_1_2 = bitcast<f32>(_e4057);
                    _17_8 = bitcast<f32>(_e4053);
                    unnamed_12 = bitcast<f32>(_e4049);
                    _17_u002e_2_u002e_2_3 = bitcast<f32>(_e4045);
                    _17_u002e_1_u002e_2_3 = bitcast<f32>(_e4041);
                    _17_9 = bitcast<f32>(_e4037);
                    unnamed_13 = bitcast<f32>(_e4033);
                    _17_u002e_2_u002e_1_3 = bitcast<f32>(_e4029);
                    _17_u002e_1_u002e_1_3 = bitcast<f32>(_e4025);
                    _17_10 = bitcast<f32>(_e4021);
                    unnamed_14 = bitcast<f32>(_e4017);
                    _17_u002e_2_3 = bitcast<f32>(_e4013);
                    _17_u002e_1_3 = bitcast<f32>(_e4009);
                    _17_11 = bitcast<f32>(_e4005);
                    lane_u002e_sroa_u002e_0_1 = 0u;
                    loop {
                        let _e4126 = unnamed_9;
                        let _e4128 = _17_u002e_2_u002e_2_2;
                        let _e4130 = _17_u002e_1_u002e_2_2;
                        let _e4132 = _17_6;
                        let _e4134 = unnamed_10;
                        let _e4136 = _17_u002e_2_u002e_1_2;
                        let _e4138 = _17_u002e_1_u002e_1_2;
                        let _e4140 = _17_7;
                        let _e4142 = unnamed_11;
                        let _e4144 = _17_u002e_2_2;
                        let _e4146 = _17_u002e_1_2;
                        let _e4148 = _17_8;
                        let _e4150 = unnamed_12;
                        let _e4152 = _17_u002e_2_u002e_2_3;
                        let _e4154 = _17_u002e_1_u002e_2_3;
                        let _e4156 = _17_9;
                        let _e4158 = unnamed_13;
                        let _e4160 = _17_u002e_2_u002e_1_3;
                        let _e4162 = _17_u002e_1_u002e_1_3;
                        let _e4164 = _17_10;
                        let _e4166 = unnamed_14;
                        let _e4168 = _17_u002e_2_3;
                        let _e4170 = _17_u002e_1_3;
                        let _e4172 = _17_11;
                        let _e4174 = lane_u002e_sroa_u002e_0_1;
                        let _e4178 = diff[(0u + _e4174)];
                        let _e4183 = diff0_[(0u + _e4174)];
                        let _e4187 = (bitcast<f32>(_e4178) - (bitcast<f32>(_e4183) * 0.99f));
                        let _e4191 = pen_1[(0u + _e4174)];
                        let _e4192 = bitcast<f32>(_e4191);
                        let _e4197 = lam_1[(0u + _e4174)];
                        let _e4199 = (bitcast<f32>(_e4197) + (_e4192 * _e4187));
                        if ((abs(_e4187) >= 0.0000001f) | !((((_e4199 <= _e4199) && (0f <= 0f)) && (_e4199 == 0f)))) {
                            switch _e4174 {
                                case 0u: {
                                    dir_u002e_sroa_u002e_18_u002e_0_ = ((((_e1061 * _e3877) - (_e1066 * _e3871)) * 2f) + 0f);
                                    dir_u002e_sroa_u002e_9_u002e_0_ = ((((_e1071 * _e3871) - (_e1061 * _e3879)) * 2f) + 0f);
                                    dir_u002e_sroa_u002e_0_u002e_0_ = ((((_e1066 * _e3879) - (_e1071 * _e3877)) * 2f) + 1f);
                                }
                                case 1u: {
                                    dir_u002e_sroa_u002e_18_u002e_0_ = ((((_e1061 * _e3904) - (_e1066 * _e3902)) * 2f) + 0f);
                                    dir_u002e_sroa_u002e_9_u002e_0_ = ((((_e1071 * _e3902) - (_e1061 * _e3906)) * 2f) + 1f);
                                    dir_u002e_sroa_u002e_0_u002e_0_ = ((((_e1066 * _e3906) - (_e1071 * _e3904)) * 2f) + 0f);
                                }
                                default: {
                                    dir_u002e_sroa_u002e_18_u002e_0_ = ((((_e1061 * _e3931) - (_e1066 * _e3929)) * 2f) + 1f);
                                    dir_u002e_sroa_u002e_9_u002e_0_ = ((((_e1071 * _e3929) - (_e1061 * _e3933)) * 2f) + 0f);
                                    dir_u002e_sroa_u002e_0_u002e_0_ = ((((_e1066 * _e3933) - (_e1071 * _e3931)) * 2f) + 0f);
                                }
                            }
                            let _e4221 = dir_u002e_sroa_u002e_18_u002e_0_;
                            let _e4223 = dir_u002e_sroa_u002e_9_u002e_0_;
                            let _e4225 = dir_u002e_sroa_u002e_0_u002e_0_;
                            let _e4229 = select(_e4221, -(_e4221), _e2768);
                            let _e4230 = select(_e4223, -(_e4223), _e2768);
                            let _e4231 = select(_e4225, -(_e4225), _e2768);
                            let _e4232 = (_e4192 * _e4231);
                            let _e4234 = (_e4172 + (_e4231 * _e4232));
                            let _e4236 = (_e4170 + (_e4230 * _e4232));
                            let _e4238 = (_e4168 + (_e4229 * _e4232));
                            let _e4240 = (_e4166 + (_e4199 * _e4231));
                            let _e4241 = (_e4192 * _e4230);
                            let _e4243 = (_e4164 + (_e4241 * _e4231));
                            let _e4245 = (_e4162 + (_e4230 * _e4241));
                            let _e4247 = (_e4160 + (_e4229 * _e4241));
                            let _e4249 = (_e4158 + (_e4199 * _e4230));
                            let _e4250 = (_e4192 * _e4229);
                            let _e4252 = (_e4156 + (_e4250 * _e4231));
                            let _e4254 = (_e4154 + (_e4250 * _e4230));
                            let _e4256 = (_e4152 + (_e4229 * _e4250));
                            let _e4258 = (_e4150 + (_e4199 * _e4229));
                            unnamed_27 = _e4258;
                            _17_u002e_2_u002e_2_6 = _e4256;
                            _17_u002e_1_u002e_2_6 = _e4254;
                            _17_18 = _e4252;
                            unnamed_28 = _e4249;
                            _17_u002e_2_u002e_1_6 = _e4247;
                            _17_u002e_1_u002e_1_6 = _e4245;
                            _17_19 = _e4243;
                            unnamed_29 = _e4240;
                            _17_u002e_2_6 = _e4238;
                            _17_u002e_1_6 = _e4236;
                            _17_20 = _e4234;
                            unnamed_30 = _e4258;
                            _17_u002e_2_u002e_2_7 = _e4256;
                            _17_u002e_1_u002e_2_7 = _e4254;
                            _17_21 = _e4252;
                            unnamed_31 = _e4249;
                            _17_u002e_2_u002e_1_7 = _e4247;
                            _17_u002e_1_u002e_1_7 = _e4245;
                            _17_22 = _e4243;
                            unnamed_32 = _e4240;
                            _17_u002e_2_7 = _e4238;
                            _17_u002e_1_7 = _e4236;
                            _17_23 = _e4234;
                        } else {
                            unnamed_27 = _e4126;
                            _17_u002e_2_u002e_2_6 = _e4128;
                            _17_u002e_1_u002e_2_6 = _e4130;
                            _17_18 = _e4132;
                            unnamed_28 = _e4134;
                            _17_u002e_2_u002e_1_6 = _e4136;
                            _17_u002e_1_u002e_1_6 = _e4138;
                            _17_19 = _e4140;
                            unnamed_29 = _e4142;
                            _17_u002e_2_6 = _e4144;
                            _17_u002e_1_6 = _e4146;
                            _17_20 = _e4148;
                            unnamed_30 = _e4150;
                            _17_u002e_2_u002e_2_7 = _e4152;
                            _17_u002e_1_u002e_2_7 = _e4154;
                            _17_21 = _e4156;
                            unnamed_31 = _e4158;
                            _17_u002e_2_u002e_1_7 = _e4160;
                            _17_u002e_1_u002e_1_7 = _e4162;
                            _17_22 = _e4164;
                            unnamed_32 = _e4166;
                            _17_u002e_2_7 = _e4168;
                            _17_u002e_1_7 = _e4170;
                            _17_23 = _e4172;
                        }
                        let _e4308 = unnamed_27;
                        out_u002e_563_ = _e4308;
                        let _e4311 = _17_u002e_2_u002e_2_6;
                        out_u002e_17_u002e_2_u002e_2_ = _e4311;
                        let _e4314 = _17_u002e_1_u002e_2_6;
                        out_u002e_17_u002e_1_u002e_2_ = _e4314;
                        let _e4317 = _17_18;
                        out_u002e_17_2 = _e4317;
                        let _e4320 = unnamed_28;
                        out_u002e_564_ = _e4320;
                        let _e4323 = _17_u002e_2_u002e_1_6;
                        out_u002e_17_u002e_2_u002e_1_ = _e4323;
                        let _e4326 = _17_u002e_1_u002e_1_6;
                        out_u002e_17_u002e_1_u002e_1_ = _e4326;
                        let _e4329 = _17_19;
                        out_u002e_17_1 = _e4329;
                        let _e4332 = unnamed_29;
                        out_u002e_565_ = _e4332;
                        let _e4335 = _17_u002e_2_6;
                        out_u002e_17_u002e_2_ = _e4335;
                        let _e4338 = _17_u002e_1_6;
                        out_u002e_17_u002e_1_ = _e4338;
                        let _e4341 = _17_20;
                        out_u002e_17_ = _e4341;
                        let _e4344 = unnamed_30;
                        let _e4346 = _17_u002e_2_u002e_2_7;
                        let _e4348 = _17_u002e_1_u002e_2_7;
                        let _e4350 = _17_21;
                        let _e4352 = unnamed_31;
                        let _e4354 = _17_u002e_2_u002e_1_7;
                        let _e4356 = _17_u002e_1_u002e_1_7;
                        let _e4358 = _17_22;
                        let _e4360 = unnamed_32;
                        let _e4362 = _17_u002e_2_7;
                        let _e4364 = _17_u002e_1_7;
                        let _e4366 = _17_23;
                        let _e4368 = (_e4174 + 1u);
                        if (_e4368 == 3u) {
                            break;
                        } else {
                            unnamed_9 = _e4308;
                            _17_u002e_2_u002e_2_2 = _e4311;
                            _17_u002e_1_u002e_2_2 = _e4314;
                            _17_6 = _e4317;
                            unnamed_10 = _e4320;
                            _17_u002e_2_u002e_1_2 = _e4323;
                            _17_u002e_1_u002e_1_2 = _e4326;
                            _17_7 = _e4329;
                            unnamed_11 = _e4332;
                            _17_u002e_2_2 = _e4335;
                            _17_u002e_1_2 = _e4338;
                            _17_8 = _e4341;
                            unnamed_12 = _e4344;
                            _17_u002e_2_u002e_2_3 = _e4346;
                            _17_u002e_1_u002e_2_3 = _e4348;
                            _17_9 = _e4350;
                            unnamed_13 = _e4352;
                            _17_u002e_2_u002e_1_3 = _e4354;
                            _17_u002e_1_u002e_1_3 = _e4356;
                            _17_10 = _e4358;
                            unnamed_14 = _e4360;
                            _17_u002e_2_3 = _e4362;
                            _17_u002e_1_3 = _e4364;
                            _17_11 = _e4366;
                            lane_u002e_sroa_u002e_0_1 = _e4368;
                            continue;
                        }
                    }
                    let _e4397 = out_u002e_17_;
                    let _e4399 = out_u002e_17_u002e_1_;
                    let _e4401 = out_u002e_17_u002e_2_;
                    let _e4403 = out_u002e_565_;
                    let _e4405 = out_u002e_17_1;
                    let _e4407 = out_u002e_17_u002e_1_u002e_1_;
                    let _e4409 = out_u002e_17_u002e_2_u002e_1_;
                    let _e4411 = out_u002e_564_;
                    let _e4413 = out_u002e_17_2;
                    let _e4415 = out_u002e_17_u002e_1_u002e_2_;
                    let _e4417 = out_u002e_17_u002e_2_u002e_2_;
                    let _e4419 = out_u002e_563_;
                    h[_e940] = bitcast<u32>(_e4397);
                    h[_e942] = bitcast<u32>(_e4399);
                    h[_e944] = bitcast<u32>(_e4401);
                    b[_e946] = bitcast<u32>(_e4403);
                    h[_e948] = bitcast<u32>(_e4405);
                    h[_e950] = bitcast<u32>(_e4407);
                    h[_e952] = bitcast<u32>(_e4409);
                    b[_e954] = bitcast<u32>(_e4411);
                    h[_e956] = bitcast<u32>(_e4413);
                    h[_e958] = bitcast<u32>(_e4415);
                    h[_e960] = bitcast<u32>(_e4417);
                    b[_e962] = bitcast<u32>(_e4419);
                }
                if ((_e1371 & 4294967294u) == 2u) {
                    let _e4464 = ((_e1076 * _e1376) + ((_e1066 * _e1386) - (_e1071 * _e1381)));
                    let _e4469 = ((_e1076 * _e1381) + ((_e1071 * _e1376) - (_e1061 * _e1386)));
                    let _e4474 = (((_e1061 * _e1381) - (_e1066 * _e1376)) + (_e1076 * _e1386));
                    let _e4480 = (_e1376 + (((_e1066 * _e4474) - (_e1071 * _e4469)) * 2f));
                    let _e4486 = (_e1381 + (((_e1071 * _e4464) - (_e1061 * _e4474)) * 2f));
                    let _e4492 = (_e1386 + (((_e1061 * _e4469) - (_e1066 * _e4464)) * 2f));
                    let _e4497 = ((_e1214 * _e1391) + ((_e1204 * _e1401) - (_e1209 * _e1396)));
                    let _e4502 = ((_e1214 * _e1396) + ((_e1209 * _e1391) - (_e1199 * _e1401)));
                    let _e4507 = (((_e1199 * _e1396) - (_e1204 * _e1391)) + (_e1214 * _e1401));
                    let _e4513 = (_e1391 + (((_e1204 * _e4507) - (_e1209 * _e4502)) * 2f));
                    let _e4519 = (_e1396 + (((_e1209 * _e4497) - (_e1199 * _e4507)) * 2f));
                    let _e4525 = (_e1401 + (((_e1199 * _e4502) - (_e1204 * _e4497)) * 2f));
                    let _e4530 = ((_e1096 * _e1376) + ((_e1086 * _e1386) - (_e1091 * _e1381)));
                    let _e4535 = ((_e1096 * _e1381) + ((_e1091 * _e1376) - (_e1081 * _e1386)));
                    let _e4540 = (((_e1081 * _e1381) - (_e1086 * _e1376)) + (_e1096 * _e1386));
                    let _e4546 = (_e1376 + (((_e1086 * _e4540) - (_e1091 * _e4535)) * 2f));
                    let _e4552 = (_e1381 + (((_e1091 * _e4530) - (_e1081 * _e4540)) * 2f));
                    let _e4558 = (_e1386 + (((_e1081 * _e4535) - (_e1086 * _e4530)) * 2f));
                    let _e4563 = ((_e1234 * _e1391) + ((_e1224 * _e1401) - (_e1229 * _e1396)));
                    let _e4568 = ((_e1234 * _e1396) + ((_e1229 * _e1391) - (_e1219 * _e1401)));
                    let _e4573 = (((_e1219 * _e1396) - (_e1224 * _e1391)) + (_e1234 * _e1401));
                    let _e4594 = (abs(_e4546) < 0.9f);
                    let _e4597 = select(0f, 1f, _e4594);
                    let _e4600 = select(1f, 0f, _e4594);
                    let _e4604 = ((_e4552 * 0f) - (_e4558 * _e4600));
                    let _e4608 = ((_e4558 * _e4597) - (_e4546 * 0f));
                    let _e4611 = ((_e4546 * _e4600) - (_e4552 * _e4597));
                    let _e4613 = length(vec3<f32>(_e4604, _e4608, _e4611));
                    if (_e4613 > 0.000000001f) {
                        t1_u002e_sroa_u002e_0_u002e_0_1 = (_e4604 / _e4613);
                        t1_u002e_sroa_u002e_6_u002e_0_1 = (_e4608 / _e4613);
                        t1_u002e_sroa_u002e_9_u002e_0_1 = (_e4611 / _e4613);
                    } else {
                        t1_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                        t1_u002e_sroa_u002e_6_u002e_0_1 = 0f;
                        t1_u002e_sroa_u002e_9_u002e_0_1 = 1f;
                    }
                    let _e4629 = t1_u002e_sroa_u002e_0_u002e_0_1;
                    let _e4631 = t1_u002e_sroa_u002e_6_u002e_0_1;
                    let _e4633 = t1_u002e_sroa_u002e_9_u002e_0_1;
                    let _e4647 = storage_0_7_[(_e1014 + 23u)];
                    let _e4652 = storage_0_7_[(_e1014 + 24u)];
                    let _e4657 = storage_0_7_[(_e1014 + 25u)];
                    lam[0u] = bitcast<u32>(_e4647);
                    lam[(0u + 1u)] = bitcast<u32>(_e4652);
                    lam[(0u + 2u)] = bitcast<u32>(_e4657);
                    let _e4671 = storage_0_7_[(_e1014 + 26u)];
                    let _e4676 = storage_0_7_[(_e1014 + 27u)];
                    let _e4681 = storage_0_7_[(_e1014 + 28u)];
                    pen[0u] = bitcast<u32>(_e4671);
                    pen[(0u + 1u)] = bitcast<u32>(_e4676);
                    pen[(0u + 2u)] = bitcast<u32>(_e4681);
                    let _e4699 = h[_e940];
                    let _e4703 = h[_e942];
                    let _e4707 = h[_e944];
                    let _e4711 = b[_e946];
                    let _e4715 = h[_e948];
                    let _e4719 = h[_e950];
                    let _e4723 = h[_e952];
                    let _e4727 = b[_e954];
                    let _e4731 = h[_e956];
                    let _e4735 = h[_e958];
                    let _e4739 = h[_e960];
                    let _e4743 = b[_e962];
                    let _e4747 = h[_e940];
                    let _e4751 = h[_e942];
                    let _e4755 = h[_e944];
                    let _e4759 = b[_e946];
                    let _e4763 = h[_e948];
                    let _e4767 = h[_e950];
                    let _e4771 = h[_e952];
                    let _e4775 = b[_e954];
                    let _e4779 = h[_e956];
                    let _e4783 = h[_e958];
                    let _e4787 = h[_e960];
                    let _e4791 = b[_e962];
                    unnamed_3 = bitcast<f32>(_e4791);
                    _17_u002e_2_u002e_2_ = bitcast<f32>(_e4787);
                    _17_u002e_1_u002e_2_ = bitcast<f32>(_e4783);
                    _17_ = bitcast<f32>(_e4779);
                    unnamed_4 = bitcast<f32>(_e4775);
                    _17_u002e_2_u002e_1_ = bitcast<f32>(_e4771);
                    _17_u002e_1_u002e_1_ = bitcast<f32>(_e4767);
                    _17_1 = bitcast<f32>(_e4763);
                    unnamed_5 = bitcast<f32>(_e4759);
                    _17_u002e_2_ = bitcast<f32>(_e4755);
                    _17_u002e_1_ = bitcast<f32>(_e4751);
                    _17_2 = bitcast<f32>(_e4747);
                    unnamed_6 = bitcast<f32>(_e4743);
                    _17_u002e_2_u002e_2_1 = bitcast<f32>(_e4739);
                    _17_u002e_1_u002e_2_1 = bitcast<f32>(_e4735);
                    _17_3 = bitcast<f32>(_e4731);
                    unnamed_7 = bitcast<f32>(_e4727);
                    _17_u002e_2_u002e_1_1 = bitcast<f32>(_e4723);
                    _17_u002e_1_u002e_1_1 = bitcast<f32>(_e4719);
                    _17_4 = bitcast<f32>(_e4715);
                    unnamed_8 = bitcast<f32>(_e4711);
                    _17_u002e_2_1 = bitcast<f32>(_e4707);
                    _17_u002e_1_1 = bitcast<f32>(_e4703);
                    _17_5 = bitcast<f32>(_e4699);
                    lane_u002e_sroa_u002e_0_ = 0u;
                    loop {
                        let _e4820 = unnamed_3;
                        let _e4822 = _17_u002e_2_u002e_2_;
                        let _e4824 = _17_u002e_1_u002e_2_;
                        let _e4826 = _17_;
                        let _e4828 = unnamed_4;
                        let _e4830 = _17_u002e_2_u002e_1_;
                        let _e4832 = _17_u002e_1_u002e_1_;
                        let _e4834 = _17_1;
                        let _e4836 = unnamed_5;
                        let _e4838 = _17_u002e_2_;
                        let _e4840 = _17_u002e_1_;
                        let _e4842 = _17_2;
                        let _e4844 = unnamed_6;
                        let _e4846 = _17_u002e_2_u002e_2_1;
                        let _e4848 = _17_u002e_1_u002e_2_1;
                        let _e4850 = _17_3;
                        let _e4852 = unnamed_7;
                        let _e4854 = _17_u002e_2_u002e_1_1;
                        let _e4856 = _17_u002e_1_u002e_1_1;
                        let _e4858 = _17_4;
                        let _e4860 = unnamed_8;
                        let _e4862 = _17_u002e_2_1;
                        let _e4864 = _17_u002e_1_1;
                        let _e4866 = _17_5;
                        let _e4868 = lane_u002e_sroa_u002e_0_;
                        let _e4870 = (_e4868 == 0u);
                        let _e4871 = select(((_e4558 * _e4631) - (_e4552 * _e4633)), _e4629, _e4870);
                        let _e4872 = select(((_e4546 * _e4633) - (_e4558 * _e4629)), _e4631, _e4870);
                        let _e4873 = select(((_e4552 * _e4629) - (_e4546 * _e4631)), _e4633, _e4870);
                        let _e4882 = (dot(vec3<f32>(_e4871, _e4872, _e4873), vec3<f32>((_e4480 - _e4513), (_e4486 - _e4519), (_e4492 - _e4525))) - (dot(vec3<f32>(_e4871, _e4872, _e4873), vec3<f32>((_e4546 - (_e1391 + (((_e1224 * _e4573) - (_e1229 * _e4568)) * 2f))), (_e4552 - (_e1396 + (((_e1229 * _e4563) - (_e1219 * _e4573)) * 2f))), (_e4558 - (_e1401 + (((_e1219 * _e4568) - (_e1224 * _e4563)) * 2f))))) * 0.99f));
                        let _e4886 = pen[(0u + _e4868)];
                        let _e4887 = bitcast<f32>(_e4886);
                        let _e4892 = lam[(0u + _e4868)];
                        let _e4894 = (bitcast<f32>(_e4892) + (_e4887 * _e4882));
                        if ((abs(_e4882) >= 0.0000001f) | !((((_e4894 <= _e4894) && (0f <= 0f)) && (_e4894 == 0f)))) {
                            if _e2768 {
                                g_u002e_sroa_u002e_14_u002e_0_ = ((_e4480 * _e4872) - (_e4486 * _e4871));
                                g_u002e_sroa_u002e_7_u002e_0_ = ((_e4492 * _e4871) - (_e4480 * _e4873));
                                g_u002e_sroa_u002e_0_u002e_0_ = ((_e4486 * _e4873) - (_e4492 * _e4872));
                            } else {
                                g_u002e_sroa_u002e_14_u002e_0_ = -(((_e4513 * _e4872) - (_e4519 * _e4871)));
                                g_u002e_sroa_u002e_7_u002e_0_ = -(((_e4525 * _e4871) - (_e4513 * _e4873)));
                                g_u002e_sroa_u002e_0_u002e_0_ = -(((_e4519 * _e4873) - (_e4525 * _e4872)));
                            }
                            let _e4934 = g_u002e_sroa_u002e_14_u002e_0_;
                            let _e4936 = g_u002e_sroa_u002e_7_u002e_0_;
                            let _e4938 = g_u002e_sroa_u002e_0_u002e_0_;
                            let _e4939 = (_e4887 * _e4938);
                            let _e4941 = (_e4866 + (_e4938 * _e4939));
                            let _e4943 = (_e4864 + (_e4936 * _e4939));
                            let _e4945 = (_e4862 + (_e4934 * _e4939));
                            let _e4947 = (_e4860 + (_e4894 * _e4938));
                            let _e4948 = (_e4887 * _e4936);
                            let _e4950 = (_e4858 + (_e4948 * _e4938));
                            let _e4952 = (_e4856 + (_e4936 * _e4948));
                            let _e4954 = (_e4854 + (_e4934 * _e4948));
                            let _e4956 = (_e4852 + (_e4894 * _e4936));
                            let _e4957 = (_e4887 * _e4934);
                            let _e4959 = (_e4850 + (_e4957 * _e4938));
                            let _e4961 = (_e4848 + (_e4957 * _e4936));
                            let _e4963 = (_e4846 + (_e4934 * _e4957));
                            let _e4965 = (_e4844 + (_e4894 * _e4934));
                            unnamed_21 = _e4965;
                            _17_u002e_2_u002e_2_4 = _e4963;
                            _17_u002e_1_u002e_2_4 = _e4961;
                            _17_12 = _e4959;
                            unnamed_22 = _e4956;
                            _17_u002e_2_u002e_1_4 = _e4954;
                            _17_u002e_1_u002e_1_4 = _e4952;
                            _17_13 = _e4950;
                            unnamed_23 = _e4947;
                            _17_u002e_2_4 = _e4945;
                            _17_u002e_1_4 = _e4943;
                            _17_14 = _e4941;
                            unnamed_24 = _e4965;
                            _17_u002e_2_u002e_2_5 = _e4963;
                            _17_u002e_1_u002e_2_5 = _e4961;
                            _17_15 = _e4959;
                            unnamed_25 = _e4956;
                            _17_u002e_2_u002e_1_5 = _e4954;
                            _17_u002e_1_u002e_1_5 = _e4952;
                            _17_16 = _e4950;
                            unnamed_26 = _e4947;
                            _17_u002e_2_5 = _e4945;
                            _17_u002e_1_5 = _e4943;
                            _17_17 = _e4941;
                        } else {
                            unnamed_21 = _e4820;
                            _17_u002e_2_u002e_2_4 = _e4822;
                            _17_u002e_1_u002e_2_4 = _e4824;
                            _17_12 = _e4826;
                            unnamed_22 = _e4828;
                            _17_u002e_2_u002e_1_4 = _e4830;
                            _17_u002e_1_u002e_1_4 = _e4832;
                            _17_13 = _e4834;
                            unnamed_23 = _e4836;
                            _17_u002e_2_4 = _e4838;
                            _17_u002e_1_4 = _e4840;
                            _17_14 = _e4842;
                            unnamed_24 = _e4844;
                            _17_u002e_2_u002e_2_5 = _e4846;
                            _17_u002e_1_u002e_2_5 = _e4848;
                            _17_15 = _e4850;
                            unnamed_25 = _e4852;
                            _17_u002e_2_u002e_1_5 = _e4854;
                            _17_u002e_1_u002e_1_5 = _e4856;
                            _17_16 = _e4858;
                            unnamed_26 = _e4860;
                            _17_u002e_2_5 = _e4862;
                            _17_u002e_1_5 = _e4864;
                            _17_17 = _e4866;
                        }
                        let _e5015 = unnamed_21;
                        out_u002e_584_ = _e5015;
                        let _e5018 = _17_u002e_2_u002e_2_4;
                        out_u002e_17_u002e_2_u002e_2_1 = _e5018;
                        let _e5021 = _17_u002e_1_u002e_2_4;
                        out_u002e_17_u002e_1_u002e_2_1 = _e5021;
                        let _e5024 = _17_12;
                        out_u002e_17_5 = _e5024;
                        let _e5027 = unnamed_22;
                        out_u002e_585_ = _e5027;
                        let _e5030 = _17_u002e_2_u002e_1_4;
                        out_u002e_17_u002e_2_u002e_1_1 = _e5030;
                        let _e5033 = _17_u002e_1_u002e_1_4;
                        out_u002e_17_u002e_1_u002e_1_1 = _e5033;
                        let _e5036 = _17_13;
                        out_u002e_17_4 = _e5036;
                        let _e5039 = unnamed_23;
                        out_u002e_586_ = _e5039;
                        let _e5042 = _17_u002e_2_4;
                        out_u002e_17_u002e_2_1 = _e5042;
                        let _e5045 = _17_u002e_1_4;
                        out_u002e_17_u002e_1_1 = _e5045;
                        let _e5048 = _17_14;
                        out_u002e_17_3 = _e5048;
                        let _e5051 = unnamed_24;
                        let _e5053 = _17_u002e_2_u002e_2_5;
                        let _e5055 = _17_u002e_1_u002e_2_5;
                        let _e5057 = _17_15;
                        let _e5059 = unnamed_25;
                        let _e5061 = _17_u002e_2_u002e_1_5;
                        let _e5063 = _17_u002e_1_u002e_1_5;
                        let _e5065 = _17_16;
                        let _e5067 = unnamed_26;
                        let _e5069 = _17_u002e_2_5;
                        let _e5071 = _17_u002e_1_5;
                        let _e5073 = _17_17;
                        if _e4870 {
                            unnamed_3 = _e5015;
                            _17_u002e_2_u002e_2_ = _e5018;
                            _17_u002e_1_u002e_2_ = _e5021;
                            _17_ = _e5024;
                            unnamed_4 = _e5027;
                            _17_u002e_2_u002e_1_ = _e5030;
                            _17_u002e_1_u002e_1_ = _e5033;
                            _17_1 = _e5036;
                            unnamed_5 = _e5039;
                            _17_u002e_2_ = _e5042;
                            _17_u002e_1_ = _e5045;
                            _17_2 = _e5048;
                            unnamed_6 = _e5051;
                            _17_u002e_2_u002e_2_1 = _e5053;
                            _17_u002e_1_u002e_2_1 = _e5055;
                            _17_3 = _e5057;
                            unnamed_7 = _e5059;
                            _17_u002e_2_u002e_1_1 = _e5061;
                            _17_u002e_1_u002e_1_1 = _e5063;
                            _17_4 = _e5065;
                            unnamed_8 = _e5067;
                            _17_u002e_2_1 = _e5069;
                            _17_u002e_1_1 = _e5071;
                            _17_5 = _e5073;
                            lane_u002e_sroa_u002e_0_ = (_e4868 + 1u);
                            continue;
                        } else {
                            break;
                        }
                    }
                    let _e5126 = out_u002e_17_3;
                    let _e5128 = out_u002e_17_u002e_1_1;
                    let _e5130 = out_u002e_17_u002e_2_1;
                    let _e5132 = out_u002e_586_;
                    let _e5134 = out_u002e_17_4;
                    let _e5136 = out_u002e_17_u002e_1_u002e_1_1;
                    let _e5138 = out_u002e_17_u002e_2_u002e_1_1;
                    let _e5140 = out_u002e_585_;
                    let _e5142 = out_u002e_17_5;
                    let _e5144 = out_u002e_17_u002e_1_u002e_2_1;
                    let _e5146 = out_u002e_17_u002e_2_u002e_2_1;
                    let _e5148 = out_u002e_584_;
                    h[_e940] = bitcast<u32>(_e5126);
                    h[_e942] = bitcast<u32>(_e5128);
                    h[_e944] = bitcast<u32>(_e5130);
                    b[_e946] = bitcast<u32>(_e5132);
                    h[_e948] = bitcast<u32>(_e5134);
                    h[_e950] = bitcast<u32>(_e5136);
                    h[_e952] = bitcast<u32>(_e5138);
                    b[_e954] = bitcast<u32>(_e5140);
                    h[_e956] = bitcast<u32>(_e5142);
                    h[_e958] = bitcast<u32>(_e5144);
                    h[_e960] = bitcast<u32>(_e5146);
                    b[_e962] = bitcast<u32>(_e5148);
                }
                if !((_e1411 <= _e1416)) {
                } else {
                    switch _e1371 {
                        case 2u: {
                            let _e5191 = ((_e1076 * _e1376) + ((_e1066 * _e1386) - (_e1071 * _e1381)));
                            let _e5196 = ((_e1076 * _e1381) + ((_e1071 * _e1376) - (_e1061 * _e1386)));
                            let _e5201 = (((_e1061 * _e1381) - (_e1066 * _e1376)) + (_e1076 * _e1386));
                            let _e5207 = (_e1376 + (((_e1066 * _e5201) - (_e1071 * _e5196)) * 2f));
                            let _e5213 = (_e1381 + (((_e1071 * _e5191) - (_e1061 * _e5201)) * 2f));
                            let _e5219 = (_e1386 + (((_e1061 * _e5196) - (_e1066 * _e5191)) * 2f));
                            let _e5221 = length(vec3<f32>(_e5207, _e5213, _e5219));
                            if (_e5221 > 0.000000001f) {
                                wa_u002e_sroa_u002e_16_u002e_1_ = (_e5219 / _e5221);
                                wa_u002e_sroa_u002e_8_u002e_1_ = (_e5213 / _e5221);
                                wa_u002e_sroa_u002e_0_u002e_1_ = (_e5207 / _e5221);
                            } else {
                                wa_u002e_sroa_u002e_16_u002e_1_ = 1f;
                                wa_u002e_sroa_u002e_8_u002e_1_ = 0f;
                                wa_u002e_sroa_u002e_0_u002e_1_ = 0f;
                            }
                            let _e5237 = wa_u002e_sroa_u002e_16_u002e_1_;
                            let _e5239 = wa_u002e_sroa_u002e_8_u002e_1_;
                            let _e5241 = wa_u002e_sroa_u002e_0_u002e_1_;
                            let _e5275 = (atan2(dot(vec3<f32>(((_e1071 * _e1204) + (((_e1076 * _e1199) - (_e1061 * _e1214)) - (_e1066 * _e1209))), ((((_e1076 * _e1204) + (_e1061 * _e1209)) - (_e1066 * _e1214)) - (_e1071 * _e1199)), (((_e1066 * _e1199) + ((_e1076 * _e1209) - (_e1061 * _e1204))) - (_e1071 * _e1214))), vec3<f32>(_e1376, _e1381, _e1386)), ((_e1071 * _e1209) + ((_e1066 * _e1204) + ((_e1061 * _e1199) + (_e1076 * _e1214))))) * 2f);
                            let _e5284 = ((_e5275 - (floor(((_e5275 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e1406);
                            let _e5292 = (_e5284 - (floor(((_e5284 + 3.1415927f) / 6.2831855f)) * 6.2831855f));
                            let _e5296 = !((_e5292 <= (_e1411 + 0.005f)));
                            let _e5300 = !((_e5292 >= (_e1416 + -0.005f)));
                            if (_e5296 & _e5300) {
                                if (_e1421 < 0f) {
                                    state_u002e_sroa_u002e_0_u002e_0_1 = 1u;
                                } else {
                                    state_u002e_sroa_u002e_0_u002e_0_1 = select(0u, 2u, (_e1421 > 0f));
                                }
                            } else {
                                state_u002e_sroa_u002e_0_u002e_0_1 = select(1u, select(2u, 0u, _e5300), _e5296);
                            }
                            let _e5319 = state_u002e_sroa_u002e_0_u002e_0_1;
                            if (_e5319 == 0u) {
                            } else {
                                let _e5357 = (atan2(dot(vec3<f32>(((_e1091 * _e1224) + (((_e1096 * _e1219) - (_e1081 * _e1234)) - (_e1086 * _e1229))), ((((_e1096 * _e1224) + (_e1081 * _e1229)) - (_e1086 * _e1234)) - (_e1091 * _e1219)), (((_e1086 * _e1219) + ((_e1096 * _e1229) - (_e1081 * _e1224))) - (_e1091 * _e1234))), vec3<f32>(_e1376, _e1381, _e1386)), ((_e1091 * _e1229) + ((_e1086 * _e1224) + ((_e1081 * _e1219) + (_e1096 * _e1234))))) * 2f);
                                let _e5366 = ((_e5357 - (floor(((_e5357 + 3.1415927f) / 6.2831855f)) * 6.2831855f)) - _e1406);
                                let _e5374 = (_e5366 - (floor(((_e5366 + 3.1415927f) / 6.2831855f)) * 6.2831855f));
                                let _e5379 = storage_0_7_[(_e1014 + 28u)];
                                if (_e5319 == 1u) {
                                    let _e5386 = ((_e5292 - _e1411) - (min((_e5374 - _e1411), 0f) * 0.99f));
                                    f_u002e_sroa_u002e_0_u002e_0_ = min((_e1421 + (_e5386 * _e5379)), 0f);
                                    c_u002e_sroa_u002e_0_u002e_0_ = _e5386;
                                } else {
                                    let _e5399 = ((_e5292 - _e1416) - (max((_e5374 - _e1416), 0f) * 0.99f));
                                    f_u002e_sroa_u002e_0_u002e_0_ = max((_e1421 + (_e5399 * _e5379)), 0f);
                                    c_u002e_sroa_u002e_0_u002e_0_ = _e5399;
                                }
                                let _e5407 = f_u002e_sroa_u002e_0_u002e_0_;
                                let _e5409 = c_u002e_sroa_u002e_0_u002e_0_;
                                if (!((((_e5407 <= _e5407) && (0f <= 0f)) && (_e5407 == 0f))) | (abs(_e5409) >= 0.0000001f)) {
                                    let _e5424 = select(_e5237, -(_e5237), _e2768);
                                    let _e5425 = select(_e5239, -(_e5239), _e2768);
                                    let _e5426 = select(_e5241, -(_e5241), _e2768);
                                    let _e5427 = (_e5426 * _e5379);
                                    let _e5430 = h[_e940];
                                    h[_e940] = bitcast<u32>(((_e5426 * _e5427) + bitcast<f32>(_e5430)));
                                    let _e5439 = h[_e942];
                                    h[_e942] = bitcast<u32>(((_e5425 * _e5427) + bitcast<f32>(_e5439)));
                                    let _e5448 = h[_e944];
                                    h[_e944] = bitcast<u32>(((_e5424 * _e5427) + bitcast<f32>(_e5448)));
                                    let _e5458 = b[_e946];
                                    b[_e946] = bitcast<u32>(((_e5426 * _e5407) + bitcast<f32>(_e5458)));
                                    let _e5464 = (_e5425 * _e5379);
                                    let _e5467 = h[_e948];
                                    h[_e948] = bitcast<u32>(((_e5426 * _e5464) + bitcast<f32>(_e5467)));
                                    let _e5476 = h[_e950];
                                    h[_e950] = bitcast<u32>(((_e5425 * _e5464) + bitcast<f32>(_e5476)));
                                    let _e5485 = h[_e952];
                                    h[_e952] = bitcast<u32>(((_e5424 * _e5464) + bitcast<f32>(_e5485)));
                                    let _e5495 = b[_e954];
                                    b[_e954] = bitcast<u32>(((_e5425 * _e5407) + bitcast<f32>(_e5495)));
                                    let _e5501 = (_e5424 * _e5379);
                                    let _e5504 = h[_e956];
                                    h[_e956] = bitcast<u32>(((_e5426 * _e5501) + bitcast<f32>(_e5504)));
                                    let _e5513 = h[_e958];
                                    h[_e958] = bitcast<u32>(((_e5425 * _e5501) + bitcast<f32>(_e5513)));
                                    let _e5522 = h[_e960];
                                    h[_e960] = bitcast<u32>(((_e5424 * _e5501) + bitcast<f32>(_e5522)));
                                    let _e5532 = b[_e962];
                                    b[_e962] = bitcast<u32>(((_e5424 * _e5407) + bitcast<f32>(_e5532)));
                                }
                            }
                        }
                        case 3u: {
                            let _e5542 = ((_e1076 * _e1376) + ((_e1066 * _e1386) - (_e1071 * _e1381)));
                            let _e5547 = ((_e1076 * _e1381) + ((_e1071 * _e1376) - (_e1061 * _e1386)));
                            let _e5552 = (((_e1061 * _e1381) - (_e1066 * _e1376)) + (_e1076 * _e1386));
                            let _e5558 = (_e1376 + (((_e1066 * _e5552) - (_e1071 * _e5547)) * 2f));
                            let _e5564 = (_e1381 + (((_e1071 * _e5542) - (_e1061 * _e5552)) * 2f));
                            let _e5570 = (_e1386 + (((_e1061 * _e5547) - (_e1066 * _e5542)) * 2f));
                            let _e5572 = length(vec3<f32>(_e5558, _e5564, _e5570));
                            if (_e5572 > 0.000000001f) {
                                wa1_u002e_sroa_u002e_0_u002e_0_ = (_e5558 / _e5572);
                                wa1_u002e_sroa_u002e_7_u002e_0_ = (_e5564 / _e5572);
                                wa1_u002e_sroa_u002e_10_u002e_0_ = (_e5570 / _e5572);
                            } else {
                                wa1_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                wa1_u002e_sroa_u002e_7_u002e_0_ = 0f;
                                wa1_u002e_sroa_u002e_10_u002e_0_ = 1f;
                            }
                            let _e5588 = wa1_u002e_sroa_u002e_0_u002e_0_;
                            let _e5590 = wa1_u002e_sroa_u002e_7_u002e_0_;
                            let _e5592 = wa1_u002e_sroa_u002e_10_u002e_0_;
                            let _e5605 = (dot(vec3<f32>(_e5588, _e5590, _e5592), vec3<f32>((((_e1169 + _e1652) - _e1031) - _e1619), (((_e1174 + _e1658) - _e1036) - _e1625), (((_e1179 + _e1664) - _e1041) - _e1631))) - _e1406);
                            let _e5609 = !((_e5605 <= (_e1411 + 0.002f)));
                            let _e5613 = !((_e5605 >= (_e1416 + -0.002f)));
                            if (_e5609 & _e5613) {
                                if (_e1421 < 0f) {
                                    state_u002e_sroa_u002e_0_u002e_0_ = 1u;
                                } else {
                                    state_u002e_sroa_u002e_0_u002e_0_ = select(0u, 2u, (_e1421 > 0f));
                                }
                            } else {
                                state_u002e_sroa_u002e_0_u002e_0_ = select(1u, select(2u, 0u, _e5613), _e5609);
                            }
                            let _e5632 = state_u002e_sroa_u002e_0_u002e_0_;
                            if (_e5632 == 0u) {
                            } else {
                                let _e5641 = ((_e1096 * _e1376) + ((_e1086 * _e1386) - (_e1091 * _e1381)));
                                let _e5646 = ((_e1096 * _e1381) + ((_e1091 * _e1376) - (_e1081 * _e1386)));
                                let _e5651 = (((_e1081 * _e1381) - (_e1086 * _e1376)) + (_e1096 * _e1386));
                                let _e5657 = (_e1376 + (((_e1086 * _e5651) - (_e1091 * _e5646)) * 2f));
                                let _e5663 = (_e1381 + (((_e1091 * _e5641) - (_e1081 * _e5651)) * 2f));
                                let _e5669 = (_e1386 + (((_e1081 * _e5646) - (_e1086 * _e5641)) * 2f));
                                let _e5671 = length(vec3<f32>(_e5657, _e5663, _e5669));
                                if (_e5671 > 0.000000001f) {
                                    axis0_u002e_sroa_u002e_0_u002e_0_ = (_e5657 / _e5671);
                                    axis0_u002e_sroa_u002e_5_u002e_0_ = (_e5663 / _e5671);
                                    axis0_u002e_sroa_u002e_7_u002e_0_ = (_e5669 / _e5671);
                                } else {
                                    axis0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                    axis0_u002e_sroa_u002e_5_u002e_0_ = 0f;
                                    axis0_u002e_sroa_u002e_7_u002e_0_ = 1f;
                                }
                                let _e5687 = axis0_u002e_sroa_u002e_0_u002e_0_;
                                let _e5689 = axis0_u002e_sroa_u002e_5_u002e_0_;
                                let _e5691 = axis0_u002e_sroa_u002e_7_u002e_0_;
                                let _e5704 = (dot(vec3<f32>(_e5687, _e5689, _e5691), vec3<f32>((((_e1184 + _e1718) - _e1046) - _e1685), (((_e1189 + _e1724) - _e1051) - _e1691), (((_e1194 + _e1730) - _e1056) - _e1697))) - _e1406);
                                let _e5707 = storage_0_7_[_e1918];
                                if (_e5632 == 1u) {
                                    let _e5714 = ((_e5605 - _e1411) - (min((_e5704 - _e1411), 0f) * 0.99f));
                                    f6_u002e_sroa_u002e_0_u002e_0_ = min((_e1421 + (_e5714 * _e5707)), 0f);
                                    c3_u002e_sroa_u002e_0_u002e_0_ = _e5714;
                                } else {
                                    let _e5727 = ((_e5605 - _e1416) - (max((_e5704 - _e1416), 0f) * 0.99f));
                                    f6_u002e_sroa_u002e_0_u002e_0_ = max((_e1421 + (_e5727 * _e5707)), 0f);
                                    c3_u002e_sroa_u002e_0_u002e_0_ = _e5727;
                                }
                                let _e5735 = f6_u002e_sroa_u002e_0_u002e_0_;
                                let _e5737 = c3_u002e_sroa_u002e_0_u002e_0_;
                                if (!((((_e5735 <= _e5735) && (0f <= 0f)) && (_e5735 == 0f))) | (abs(_e5737) >= 0.0000001f)) {
                                    let _e5749 = select(_e1652, _e1619, _e2768);
                                    let _e5750 = select(_e1658, _e1625, _e2768);
                                    let _e5751 = select(_e1664, _e1631, _e2768);
                                    let _e5754 = select(1f, -1f, _e2768);
                                    let _e5755 = (_e5754 * _e5588);
                                    let _e5756 = (_e5754 * _e5590);
                                    let _e5757 = (_e5754 * _e5592);
                                    na[0u] = bitcast<u32>(_e5755);
                                    na[(0u + 1u)] = bitcast<u32>(_e5756);
                                    na[(0u + 2u)] = bitcast<u32>(_e5757);
                                    let _e5769 = ((_e5750 * _e5757) - (_e5751 * _e5756));
                                    let _e5772 = ((_e5751 * _e5755) - (_e5749 * _e5757));
                                    let _e5775 = ((_e5749 * _e5756) - (_e5750 * _e5755));
                                    ta[0u] = bitcast<u32>(_e5769);
                                    ta[(0u + 1u)] = bitcast<u32>(_e5772);
                                    ta[(0u + 2u)] = bitcast<u32>(_e5775);
                                    x_u002e_sroa_u002e_0_u002e_0_5 = 0u;
                                    loop {
                                        let _e5788 = x_u002e_sroa_u002e_0_u002e_0_5;
                                        let _e5792 = ta[(0u + _e5788)];
                                        let _e5793 = bitcast<f32>(_e5792);
                                        let _e5794 = (_e5707 * _e5793);
                                        let _e5799 = (0u + ((_e5788 * 24u) / 4u));
                                        let _e5801 = (_e5799 + 18u);
                                        let _e5805 = na[(0u + _e5788)];
                                        let _e5806 = bitcast<f32>(_e5805);
                                        let _e5807 = (_e5707 * _e5806);
                                        let _e5810 = h[_e5799];
                                        h[_e5799] = bitcast<u32>((bitcast<f32>(_e5810) + (_e5755 * _e5807)));
                                        let _e5818 = (_e5799 + 21u);
                                        let _e5821 = h[_e5818];
                                        h[_e5818] = bitcast<u32>(((_e5769 * _e5794) + bitcast<f32>(_e5821)));
                                        let _e5829 = (_e5799 + 3u);
                                        let _e5832 = h[_e5829];
                                        h[_e5829] = bitcast<u32>(((_e5769 * _e5807) + bitcast<f32>(_e5832)));
                                        let _e5841 = h[_e5801];
                                        h[_e5801] = bitcast<u32>(((_e5755 * _e5794) + bitcast<f32>(_e5841)));
                                        let _e5849 = (_e5799 + 1u);
                                        let _e5852 = h[_e5849];
                                        h[_e5849] = bitcast<u32>(((_e5756 * _e5807) + bitcast<f32>(_e5852)));
                                        let _e5860 = (_e5799 + 22u);
                                        let _e5863 = h[_e5860];
                                        h[_e5860] = bitcast<u32>(((_e5772 * _e5794) + bitcast<f32>(_e5863)));
                                        let _e5871 = (_e5799 + 4u);
                                        let _e5874 = h[_e5871];
                                        h[_e5871] = bitcast<u32>(((_e5772 * _e5807) + bitcast<f32>(_e5874)));
                                        let _e5882 = (_e5799 + 19u);
                                        let _e5885 = h[_e5882];
                                        h[_e5882] = bitcast<u32>(((_e5756 * _e5794) + bitcast<f32>(_e5885)));
                                        let _e5893 = (_e5799 + 2u);
                                        let _e5896 = h[_e5893];
                                        h[_e5893] = bitcast<u32>(((_e5757 * _e5807) + bitcast<f32>(_e5896)));
                                        let _e5904 = (_e5799 + 23u);
                                        let _e5907 = h[_e5904];
                                        h[_e5904] = bitcast<u32>(((_e5775 * _e5794) + bitcast<f32>(_e5907)));
                                        let _e5915 = (_e5799 + 5u);
                                        let _e5918 = h[_e5915];
                                        h[_e5915] = bitcast<u32>(((_e5775 * _e5807) + bitcast<f32>(_e5918)));
                                        let _e5926 = (_e5799 + 20u);
                                        let _e5929 = h[_e5926];
                                        h[_e5926] = bitcast<u32>(((_e5757 * _e5794) + bitcast<f32>(_e5929)));
                                        let _e5937 = (0u + _e5788);
                                        let _e5940 = b[_e5937];
                                        b[_e5937] = bitcast<u32>(((_e5735 * _e5806) + bitcast<f32>(_e5940)));
                                        let _e5948 = (_e5937 + 3u);
                                        let _e5951 = b[_e5948];
                                        b[_e5948] = bitcast<u32>(((_e5735 * _e5793) + bitcast<f32>(_e5951)));
                                        let _e5958 = (_e5788 + 1u);
                                        if (_e5958 == 3u) {
                                            break;
                                        } else {
                                            x_u002e_sroa_u002e_0_u002e_0_5 = _e5958;
                                            continue;
                                        }
                                    }
                                }
                            }
                        }
                        default: {
                        }
                    }
                }
                let _e6011 = (_e1006 + 1u);
                if (_e6011 == _e743) {
                    break;
                } else {
                    entry_u002e_sroa_u002e_0_ = _e6011;
                    continue;
                }
            }
        }
        let _e6018 = storage_0_0_[(_e40 + 12u)];
        let _e6024 = storage_0_0_[(_e40 + 13u)];
        let _e6025 = u32(_e6024);
        let _e6028 = uniform_struct_0_4_.f2_;
        let _e6033 = storage_0_0_[(_e40 + 32u)];
        let _e6039 = storage_0_0_[(_e40 + 33u)];
        let _e6040 = u32(_e6039);
        let _e6045 = storage_0_0_[(_e40 + 14u)];
        let _e6047 = (_e6045 > 0.5f);
        let _e6052 = storage_0_0_[(_e40 + 15u)];
        let _e6057 = storage_0_0_[(_e40 + 24u)];
        let _e6062 = storage_0_0_[(_e40 + 25u)];
        let _e6067 = storage_0_0_[(_e40 + 26u)];
        let _e6072 = storage_0_0_[(_e40 + 28u)];
        let _e6077 = storage_0_0_[(_e40 + 29u)];
        let _e6082 = storage_0_0_[(_e40 + 30u)];
        let _e6087 = storage_0_0_[(_e40 + 31u)];
        let _e6092 = storage_0_0_[(_e40 | 4u)];
        let _e6097 = storage_0_0_[(_e40 | 5u)];
        let _e6102 = storage_0_0_[(_e40 | 6u)];
        let _e6107 = storage_0_0_[(_e40 | 3u)];
        if (_e6040 == 0u) {
        } else {
            let _e6143 = (0u + 21u);
            let _e6145 = (0u + 22u);
            let _e6147 = (0u + 23u);
            let _e6149 = (0u + 3u);
            let _e6151 = (0u + 27u);
            let _e6153 = (0u + 28u);
            let _e6155 = (0u + 29u);
            let _e6157 = (0u + 4u);
            let _e6159 = (0u + 33u);
            let _e6161 = (0u + 34u);
            let _e6163 = (0u + 35u);
            let _e6165 = (0u + 5u);
            let _e6167 = (0u + 21u);
            let _e6169 = (0u + 22u);
            let _e6171 = (0u + 23u);
            let _e6173 = (0u + 3u);
            let _e6175 = (0u + 27u);
            let _e6177 = (0u + 28u);
            let _e6179 = (0u + 29u);
            let _e6181 = (0u + 4u);
            let _e6183 = (0u + 33u);
            let _e6185 = (0u + 34u);
            let _e6187 = (0u + 35u);
            let _e6189 = (0u + 5u);
            let _e6191 = (0u + 21u);
            let _e6193 = (0u + 22u);
            let _e6195 = (0u + 23u);
            let _e6197 = (0u + 3u);
            let _e6199 = (0u + 27u);
            let _e6201 = (0u + 28u);
            let _e6203 = (0u + 29u);
            let _e6205 = (0u + 4u);
            let _e6207 = (0u + 33u);
            let _e6209 = (0u + 34u);
            let _e6211 = (0u + 35u);
            let _e6213 = (0u + 5u);
            pair_index_u002e_sroa_u002e_0_u002e_0_ = 0u;
            loop {
                let _e6217 = pair_index_u002e_sroa_u002e_0_u002e_0_;
                let _e6220 = ((_e6217 + u32(_e6033)) << 4u);
                let _e6223 = storage_0_7_[_e6220];
                let _e6224 = u32(_e6223);
                let _e6229 = storage_0_7_[(_e6220 | 1u)];
                let _e6230 = u32(_e6229);
                let _e6231 = (_e6224 == global_invocation_id.x);
                if (_e6231 | (_e6230 == global_invocation_id.x)) {
                    let _e6236 = select(-1f, 1f, _e6231);
                    let _e6241 = storage_0_7_[(_e6220 | 2u)];
                    let _e6246 = storage_0_7_[(_e6220 | 3u)];
                    let _e6251 = storage_0_7_[(_e6220 | 4u)];
                    let _e6256 = storage_0_7_[(_e6220 | 5u)];
                    let _e6261 = storage_0_7_[(_e6220 | 6u)];
                    let _e6266 = storage_0_7_[(_e6220 | 14u)];
                    let _e6271 = storage_0_7_[(_e6220 | 15u)];
                    let _e6276 = storage_0_7_[(_e6220 | 7u)];
                    let _e6281 = storage_0_7_[(_e6220 | 8u)];
                    let _e6287 = storage_0_7_[(_e6220 | 9u)];
                    let _e6288 = u32(_e6287);
                    let _e6289 = select(_e6224, _e6230, _e6231);
                    let _e6291 = (_e6289 * 40u);
                    let _e6293 = (_e6289 << 3u);
                    let _e6296 = storage_0_6_[_e6293];
                    let _e6301 = storage_0_6_[(_e6293 | 1u)];
                    let _e6306 = storage_0_6_[(_e6293 | 2u)];
                    let _e6311 = storage_0_6_[(_e6293 | 4u)];
                    let _e6316 = storage_0_6_[(_e6293 | 5u)];
                    let _e6321 = storage_0_6_[(_e6293 | 6u)];
                    let _e6326 = storage_0_6_[(_e6293 | 7u)];
                    let _e6331 = storage_0_0_[(_e6291 + 24u)];
                    let _e6336 = storage_0_0_[(_e6291 + 25u)];
                    let _e6341 = storage_0_0_[(_e6291 + 26u)];
                    let _e6346 = storage_0_0_[(_e6291 + 28u)];
                    let _e6351 = storage_0_0_[(_e6291 + 29u)];
                    let _e6356 = storage_0_0_[(_e6291 + 30u)];
                    let _e6361 = storage_0_0_[(_e6291 + 31u)];
                    let _e6362 = select(_e493, _e6306, _e6231);
                    let _e6363 = select(_e488, _e6301, _e6231);
                    let _e6364 = select(_e483, _e6296, _e6231);
                    let _e6365 = select(_e6296, _e483, _e6231);
                    let _e6366 = select(_e6301, _e488, _e6231);
                    let _e6367 = select(_e6306, _e493, _e6231);
                    if _e6231 {
                        _0_u002e_0_ = _e6067;
                        _0_u002e_0_1 = _e6062;
                        _0_u002e_0_2 = _e6057;
                        _0_u002e_0_3 = _e6331;
                        _0_u002e_0_4 = _e6336;
                        _0_u002e_0_5 = _e6341;
                        q_a_u002e_sroa_u002e_0_u002e_0_ = _e78;
                        q_a_u002e_sroa_u002e_5_u002e_0_ = _e83;
                        q_a_u002e_sroa_u002e_8_u002e_0_ = _e88;
                        q_a_u002e_sroa_u002e_11_u002e_0_ = _e93;
                        q_b_u002e_sroa_u002e_0_u002e_0_ = _e6311;
                        q_b_u002e_sroa_u002e_5_u002e_0_ = _e6316;
                        q_b_u002e_sroa_u002e_8_u002e_0_ = _e6321;
                        q_b_u002e_sroa_u002e_11_u002e_0_ = _e6326;
                    } else {
                        _0_u002e_0_ = _e6341;
                        _0_u002e_0_1 = _e6336;
                        _0_u002e_0_2 = _e6331;
                        _0_u002e_0_3 = _e6057;
                        _0_u002e_0_4 = _e6062;
                        _0_u002e_0_5 = _e6067;
                        q_a_u002e_sroa_u002e_0_u002e_0_ = _e6311;
                        q_a_u002e_sroa_u002e_5_u002e_0_ = _e6316;
                        q_a_u002e_sroa_u002e_8_u002e_0_ = _e6321;
                        q_a_u002e_sroa_u002e_11_u002e_0_ = _e6326;
                        q_b_u002e_sroa_u002e_0_u002e_0_ = _e78;
                        q_b_u002e_sroa_u002e_5_u002e_0_ = _e83;
                        q_b_u002e_sroa_u002e_8_u002e_0_ = _e88;
                        q_b_u002e_sroa_u002e_11_u002e_0_ = _e93;
                    }
                    let _e6397 = _0_u002e_0_;
                    let _e6399 = _0_u002e_0_1;
                    let _e6401 = _0_u002e_0_2;
                    let _e6403 = _0_u002e_0_3;
                    let _e6405 = _0_u002e_0_4;
                    let _e6407 = _0_u002e_0_5;
                    let _e6409 = q_a_u002e_sroa_u002e_0_u002e_0_;
                    let _e6411 = q_a_u002e_sroa_u002e_5_u002e_0_;
                    let _e6413 = q_a_u002e_sroa_u002e_8_u002e_0_;
                    let _e6415 = q_a_u002e_sroa_u002e_11_u002e_0_;
                    let _e6417 = q_b_u002e_sroa_u002e_0_u002e_0_;
                    let _e6419 = q_b_u002e_sroa_u002e_5_u002e_0_;
                    let _e6421 = q_b_u002e_sroa_u002e_8_u002e_0_;
                    let _e6423 = q_b_u002e_sroa_u002e_11_u002e_0_;
                    if _e6231 {
                        other_q0_u002e_sroa_u002e_11_u002e_0_ = _e6361;
                        other_q0_u002e_sroa_u002e_9_u002e_0_ = _e6356;
                        other_q0_u002e_sroa_u002e_7_u002e_0_ = _e6351;
                        other_q0_u002e_sroa_u002e_0_u002e_0_ = _e6346;
                        q0_a_u002e_sroa_u002e_0_u002e_0_ = _e6072;
                        q0_a_u002e_sroa_u002e_6_u002e_0_ = _e6077;
                        q0_a_u002e_sroa_u002e_8_u002e_0_ = _e6082;
                        q0_a_u002e_sroa_u002e_10_u002e_0_ = _e6087;
                    } else {
                        other_q0_u002e_sroa_u002e_11_u002e_0_ = _e6087;
                        other_q0_u002e_sroa_u002e_9_u002e_0_ = _e6082;
                        other_q0_u002e_sroa_u002e_7_u002e_0_ = _e6077;
                        other_q0_u002e_sroa_u002e_0_u002e_0_ = _e6072;
                        q0_a_u002e_sroa_u002e_0_u002e_0_ = _e6346;
                        q0_a_u002e_sroa_u002e_6_u002e_0_ = _e6351;
                        q0_a_u002e_sroa_u002e_8_u002e_0_ = _e6356;
                        q0_a_u002e_sroa_u002e_10_u002e_0_ = _e6361;
                    }
                    let _e6441 = other_q0_u002e_sroa_u002e_11_u002e_0_;
                    let _e6443 = other_q0_u002e_sroa_u002e_9_u002e_0_;
                    let _e6445 = other_q0_u002e_sroa_u002e_7_u002e_0_;
                    let _e6447 = other_q0_u002e_sroa_u002e_0_u002e_0_;
                    let _e6449 = q0_a_u002e_sroa_u002e_0_u002e_0_;
                    let _e6451 = q0_a_u002e_sroa_u002e_6_u002e_0_;
                    let _e6453 = q0_a_u002e_sroa_u002e_8_u002e_0_;
                    let _e6455 = q0_a_u002e_sroa_u002e_10_u002e_0_;
                    let _e6463 = ((_e6413 * _e6451) + (((_e6409 * _e6455) - (_e6415 * _e6449)) - (_e6411 * _e6453)));
                    let _e6470 = ((((_e6409 * _e6453) - (_e6415 * _e6451)) + (_e6411 * _e6455)) - (_e6413 * _e6449));
                    let _e6477 = ((_e6413 * _e6455) + ((_e6411 * _e6449) + ((_e6409 * -(_e6451)) - (_e6415 * _e6453))));
                    let _e6484 = ((_e6413 * _e6453) + ((_e6411 * _e6451) + ((_e6409 * _e6449) + (_e6415 * _e6455))));
                    let _e6486 = (_e6484 < 0f);
                    let _e6490 = select(_e6477, -(_e6477), _e6486);
                    let _e6491 = select(_e6470, -(_e6470), _e6486);
                    let _e6492 = select(_e6463, -(_e6463), _e6486);
                    let _e6494 = length(vec3<f32>(_e6492, _e6491, _e6490));
                    if (_e6494 < 0.000000001f) {
                        spin_u002e_sroa_u002e_7_u002e_2_1 = 0f;
                        spin_u002e_sroa_u002e_5_u002e_2_1 = 0f;
                        spin_u002e_sroa_u002e_0_u002e_2_1 = 0f;
                    } else {
                        let _e6506 = (atan2(_e6494, abs(_e6484)) * 2f);
                        spin_u002e_sroa_u002e_7_u002e_2_1 = ((_e6490 * _e6506) / _e6494);
                        spin_u002e_sroa_u002e_5_u002e_2_1 = ((_e6491 * _e6506) / _e6494);
                        spin_u002e_sroa_u002e_0_u002e_2_1 = ((_e6492 * _e6506) / _e6494);
                    }
                    let _e6517 = spin_u002e_sroa_u002e_7_u002e_2_1;
                    let _e6519 = spin_u002e_sroa_u002e_5_u002e_2_1;
                    let _e6521 = spin_u002e_sroa_u002e_0_u002e_2_1;
                    let _e6529 = ((_e6421 * _e6445) + (((_e6417 * _e6441) - (_e6423 * _e6447)) - (_e6419 * _e6443)));
                    let _e6536 = (((_e6419 * _e6441) + ((_e6417 * _e6443) - (_e6423 * _e6445))) - (_e6421 * _e6447));
                    let _e6543 = ((_e6421 * _e6441) + (((_e6417 * -(_e6445)) - (_e6423 * _e6443)) + (_e6419 * _e6447)));
                    let _e6550 = ((_e6421 * _e6443) + ((_e6419 * _e6445) + ((_e6423 * _e6441) + (_e6417 * _e6447))));
                    let _e6552 = (_e6550 < 0f);
                    let _e6556 = select(_e6543, -(_e6543), _e6552);
                    let _e6557 = select(_e6536, -(_e6536), _e6552);
                    let _e6558 = select(_e6529, -(_e6529), _e6552);
                    let _e6560 = length(vec3<f32>(_e6558, _e6557, _e6556));
                    if (_e6560 < 0.000000001f) {
                        spin_u002e_sroa_u002e_7_u002e_2_ = 0f;
                        spin_u002e_sroa_u002e_5_u002e_2_ = 0f;
                        spin_u002e_sroa_u002e_0_u002e_2_ = 0f;
                    } else {
                        let _e6572 = (atan2(_e6560, abs(_e6550)) * 2f);
                        spin_u002e_sroa_u002e_7_u002e_2_ = ((_e6556 * _e6572) / _e6560);
                        spin_u002e_sroa_u002e_5_u002e_2_ = ((_e6557 * _e6572) / _e6560);
                        spin_u002e_sroa_u002e_0_u002e_2_ = ((_e6558 * _e6572) / _e6560);
                    }
                    let _e6583 = spin_u002e_sroa_u002e_7_u002e_2_;
                    let _e6585 = spin_u002e_sroa_u002e_5_u002e_2_;
                    let _e6587 = spin_u002e_sroa_u002e_0_u002e_2_;
                    let _e6595 = storage_0_0_[(_e6291 + 14u)];
                    let _e6597 = (_e6595 > 0.5f);
                    let _e6602 = storage_0_0_[(_e6291 + 15u)];
                    let _e6607 = storage_0_0_[(_e6291 | 4u)];
                    let _e6612 = storage_0_0_[(_e6291 | 5u)];
                    let _e6617 = storage_0_0_[(_e6291 | 6u)];
                    let _e6622 = storage_0_0_[(_e6291 | 3u)];
                    let _e6627 = storage_0_7_[(_e6220 | 11u)];
                    let _e6632 = storage_0_7_[(_e6220 | 12u)];
                    let _e6637 = storage_0_7_[(_e6220 | 13u)];
                    let _e6640 = ((_e6251 * _e6632) - (_e6246 * _e6637));
                    let _e6643 = ((_e6241 * _e6637) - (_e6251 * _e6627));
                    let _e6646 = ((_e6246 * _e6627) - (_e6241 * _e6632));
                    if (_e6288 == 0u) {
                    } else {
                        let _e6649 = (_e6107 + _e6622);
                        let _e6656 = (_e6289 == _e6224);
                        let _e6665 = select(1f, -1f, _e6231);
                        let _e6685 = (_e6365 - _e6401);
                        let _e6686 = (_e6366 - _e6399);
                        let _e6687 = (_e6367 - _e6397);
                        let _e6688 = (_e6364 - _e6403);
                        let _e6689 = (_e6363 - _e6405);
                        let _e6690 = (_e6362 - _e6407);
                        let _e6691 = (_e6236 * _e6241);
                        let _e6692 = (_e6236 * _e6246);
                        let _e6693 = (_e6236 * _e6251);
                        let _e6694 = (_e6236 * _e6627);
                        let _e6695 = (_e6236 * _e6632);
                        let _e6696 = (_e6236 * _e6637);
                        let _e6697 = (_e6236 * _e6640);
                        let _e6698 = (_e6236 * _e6643);
                        let _e6699 = (_e6236 * _e6646);
                        let _e6705 = (_e6521 - _e6587);
                        let _e6706 = (_e6519 - _e6585);
                        let _e6707 = (_e6517 - _e6583);
                        let _e6711 = (_e6236 * _e6627);
                        let _e6712 = (_e6236 * _e6632);
                        let _e6713 = (_e6236 * _e6637);
                        let _e6714 = (_e6236 * _e6640);
                        let _e6715 = (_e6236 * _e6643);
                        let _e6716 = (_e6236 * _e6646);
                        let _e6720 = (_e6236 * _e6241);
                        let _e6721 = (_e6236 * _e6246);
                        let _e6722 = (_e6236 * _e6251);
                        let _e6735 = ((((1f / _e6649) * 2f) / _e637) / f32(_e6288));
                        let _e6739 = select(_e6735, 10000000000f, (_e6735 > 10000000000f));
                        let _e6740 = (_e6236 * _e6241);
                        let _e6741 = (_e6236 * _e6246);
                        let _e6742 = (_e6236 * _e6251);
                        let _e6744 = (_e6711 * 100f);
                        let _e6749 = (_e6712 * 100f);
                        let _e6754 = (_e6713 * 100f);
                        let _e6759 = (_e6714 * 100f);
                        let _e6764 = (_e6715 * 100f);
                        let _e6769 = (_e6716 * 100f);
                        let _e6774 = (_e6720 * 100f);
                        let _e6779 = (_e6721 * 100f);
                        let _e6784 = (_e6722 * 100f);
                        point_index_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        loop {
                            let _e6797 = point_index_u002e_sroa_u002e_0_u002e_0_;
                            let _e6801 = (((_e6797 + u32(_e6281)) << 4u) + _e6028);
                            let _e6804 = storage_0_7_[_e6801];
                            let _e6809 = storage_0_7_[(_e6801 + 1u)];
                            let _e6814 = storage_0_7_[(_e6801 + 2u)];
                            let _e6819 = storage_0_7_[(_e6801 + 3u)];
                            let _e6824 = storage_0_7_[(_e6801 + 4u)];
                            let _e6829 = storage_0_7_[(_e6801 + 5u)];
                            let _e6834 = storage_0_7_[(_e6801 + 6u)];
                            let _e6839 = storage_0_7_[(_e6801 + 7u)];
                            let _e6844 = storage_0_7_[(_e6801 + 8u)];
                            let _e6849 = storage_0_7_[(_e6801 + 9u)];
                            let _e6854 = storage_0_7_[(_e6801 + 10u)];
                            let _e6859 = storage_0_7_[(_e6801 + 11u)];
                            let _e6860 = select(_e6819, _e6804, _e6231);
                            let _e6861 = select(_e6824, _e6809, _e6231);
                            let _e6862 = select(_e6829, _e6814, _e6231);
                            if _e6597 {
                                other_world_u002e_sroa_u002e_0_u002e_1_ = (_e6236 * (_e6241 * _e6602));
                                other_world_u002e_sroa_u002e_14_u002e_1_ = (_e6236 * (_e6246 * _e6602));
                                other_world_u002e_sroa_u002e_20_u002e_1_ = (_e6236 * (_e6251 * _e6602));
                            } else {
                                let _e6866 = select(_e6829, _e6814, _e6656);
                                let _e6867 = select(_e6824, _e6809, _e6656);
                                let _e6868 = select(_e6819, _e6804, _e6656);
                                let _e6873 = ((_e6326 * _e6868) + ((_e6316 * _e6866) - (_e6321 * _e6867)));
                                let _e6878 = ((_e6326 * _e6867) + ((_e6321 * _e6868) - (_e6311 * _e6866)));
                                let _e6883 = (((_e6311 * _e6867) - (_e6316 * _e6868)) + (_e6326 * _e6866));
                                other_world_u002e_sroa_u002e_0_u002e_1_ = (_e6868 + (((_e6316 * _e6883) - (_e6321 * _e6878)) * 2f));
                                other_world_u002e_sroa_u002e_14_u002e_1_ = (_e6867 + (((_e6321 * _e6873) - (_e6311 * _e6883)) * 2f));
                                other_world_u002e_sroa_u002e_20_u002e_1_ = (_e6866 + (((_e6311 * _e6878) - (_e6316 * _e6873)) * 2f));
                            }
                            let _e6906 = other_world_u002e_sroa_u002e_0_u002e_1_;
                            let _e6908 = other_world_u002e_sroa_u002e_14_u002e_1_;
                            let _e6910 = other_world_u002e_sroa_u002e_20_u002e_1_;
                            if _e6047 {
                                my_world_u002e_sroa_u002e_0_u002e_0_ = (_e6665 * (_e6052 * _e6241));
                                my_world_u002e_sroa_u002e_6_u002e_0_ = (_e6665 * (_e6052 * _e6246));
                                my_world_u002e_sroa_u002e_9_u002e_0_ = (_e6665 * (_e6052 * _e6251));
                            } else {
                                let _e6918 = ((_e93 * _e6860) + ((_e83 * _e6862) - (_e88 * _e6861)));
                                let _e6923 = ((_e93 * _e6861) + ((_e88 * _e6860) - (_e78 * _e6862)));
                                let _e6928 = (((_e78 * _e6861) - (_e83 * _e6860)) + (_e93 * _e6862));
                                my_world_u002e_sroa_u002e_0_u002e_0_ = (_e6860 + (((_e83 * _e6928) - (_e88 * _e6923)) * 2f));
                                my_world_u002e_sroa_u002e_6_u002e_0_ = (_e6861 + (((_e88 * _e6918) - (_e78 * _e6928)) * 2f));
                                my_world_u002e_sroa_u002e_9_u002e_0_ = (_e6862 + (((_e78 * _e6923) - (_e83 * _e6918)) * 2f));
                            }
                            let _e6951 = my_world_u002e_sroa_u002e_0_u002e_0_;
                            let _e6953 = my_world_u002e_sroa_u002e_6_u002e_0_;
                            let _e6955 = my_world_u002e_sroa_u002e_9_u002e_0_;
                            let _e6956 = select(_e6951, _e6906, _e6231);
                            let _e6957 = select(_e6953, _e6908, _e6231);
                            let _e6958 = select(_e6955, _e6910, _e6231);
                            let _e6959 = select(_e6906, _e6951, _e6231);
                            let _e6960 = select(_e6908, _e6953, _e6231);
                            let _e6961 = select(_e6910, _e6955, _e6231);
                            if !((_e6276 <= 0f)) {
                                let _e6982 = dot(vec3<f32>(((_e6251 * _e6960) - (_e6246 * _e6961)), ((_e6241 * _e6961) - (_e6251 * _e6959)), ((_e6246 * _e6959) - (_e6241 * _e6960))), vec3<f32>(_e6521, _e6519, _e6517));
                                let _e6985 = dot(vec3<f32>(((_e6251 * _e6957) - (_e6246 * _e6958)), ((_e6241 * _e6958) - (_e6251 * _e6956)), ((_e6246 * _e6956) - (_e6241 * _e6957))), vec3<f32>(_e6587, _e6585, _e6583));
                                let _e7005 = (dot(vec3<f32>(_e6241, _e6246, _e6251), vec3<f32>((((_e6365 - _e6401) + (_e6241 * _e6982)) - ((_e6364 - _e6403) + (_e6241 * _e6985))), (((_e6366 - _e6399) + (_e6246 * _e6982)) - ((_e6363 - _e6405) + (_e6246 * _e6985))), (((_e6367 - _e6397) + (_e6251 * _e6982)) - ((_e6362 - _e6407) + (_e6251 * _e6985))))) + 0f);
                                let _e7008 = dot(vec3<f32>((select(_e6092, _e6607, _e6231) - select(_e6607, _e6092, _e6231)), (select(_e6097, _e6612, _e6231) - select(_e6612, _e6097, _e6231)), (select(_e6102, _e6617, _e6231) - select(_e6617, _e6102, _e6231))), vec3<f32>(_e6241, _e6246, _e6251));
                                if (_e6276 > (_e51 * select(0f, _e7008, (_e7008 > 0f)))) {
                                } else {
                                    if (!((_e6649 <= 0.000000001f)) & !((abs(_e7005) < 0.0000001f))) {
                                        let _e7020 = (_e6739 * _e7005);
                                        let _e7024 = select(_e7020, 0f, (_e7020 > 0f));
                                        na_6[0u] = bitcast<u32>(_e6740);
                                        na_6[(0u + 1u)] = bitcast<u32>(_e6741);
                                        na_6[(0u + 2u)] = bitcast<u32>(_e6742);
                                        let _e7036 = ((_e6742 * _e6953) - (_e6741 * _e6955));
                                        let _e7039 = ((_e6740 * _e6955) - (_e6742 * _e6951));
                                        let _e7042 = ((_e6741 * _e6951) - (_e6740 * _e6953));
                                        ta_6[0u] = bitcast<u32>(_e7036);
                                        ta_6[(0u + 1u)] = bitcast<u32>(_e7039);
                                        ta_6[(0u + 2u)] = bitcast<u32>(_e7042);
                                        x_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                                        loop {
                                            let _e7055 = x_u002e_sroa_u002e_0_u002e_0_3;
                                            let _e7059 = ta_6[(0u + _e7055)];
                                            let _e7061 = (_e6739 * bitcast<f32>(_e7059));
                                            let _e7066 = (0u + ((_e7055 * 24u) / 4u));
                                            let _e7068 = (_e7066 + 18u);
                                            let _e7072 = na_6[(0u + _e7055)];
                                            let _e7074 = (_e6739 * bitcast<f32>(_e7072));
                                            let _e7079 = (0u + ((_e7055 * 24u) / 4u));
                                            let _e7082 = h[_e7079];
                                            h[_e7079] = bitcast<u32>(((_e7074 * _e6740) + bitcast<f32>(_e7082)));
                                            let _e7090 = (_e7066 + 21u);
                                            let _e7093 = h[_e7090];
                                            h[_e7090] = bitcast<u32>(((_e7061 * _e7036) + bitcast<f32>(_e7093)));
                                            let _e7101 = (_e7079 + 3u);
                                            let _e7104 = h[_e7101];
                                            h[_e7101] = bitcast<u32>(((_e7074 * _e7036) + bitcast<f32>(_e7104)));
                                            let _e7113 = h[_e7068];
                                            h[_e7068] = bitcast<u32>(((_e6740 * _e7061) + bitcast<f32>(_e7113)));
                                            let _e7121 = (_e7079 + 1u);
                                            let _e7124 = h[_e7121];
                                            h[_e7121] = bitcast<u32>(((_e7074 * _e6741) + bitcast<f32>(_e7124)));
                                            let _e7132 = (_e7066 + 22u);
                                            let _e7135 = h[_e7132];
                                            h[_e7132] = bitcast<u32>(((_e7061 * _e7039) + bitcast<f32>(_e7135)));
                                            let _e7143 = (_e7079 + 4u);
                                            let _e7146 = h[_e7143];
                                            h[_e7143] = bitcast<u32>(((_e7074 * _e7039) + bitcast<f32>(_e7146)));
                                            let _e7154 = (_e7066 + 19u);
                                            let _e7157 = h[_e7154];
                                            h[_e7154] = bitcast<u32>(((_e6741 * _e7061) + bitcast<f32>(_e7157)));
                                            let _e7165 = (_e7079 + 2u);
                                            let _e7168 = h[_e7165];
                                            h[_e7165] = bitcast<u32>(((_e7074 * _e6742) + bitcast<f32>(_e7168)));
                                            let _e7176 = (_e7066 + 23u);
                                            let _e7179 = h[_e7176];
                                            h[_e7176] = bitcast<u32>(((_e7061 * _e7042) + bitcast<f32>(_e7179)));
                                            let _e7187 = (_e7079 + 5u);
                                            let _e7190 = h[_e7187];
                                            h[_e7187] = bitcast<u32>(((_e7074 * _e7042) + bitcast<f32>(_e7190)));
                                            let _e7198 = (_e7066 + 20u);
                                            let _e7201 = h[_e7198];
                                            h[_e7198] = bitcast<u32>(((_e6742 * _e7061) + bitcast<f32>(_e7201)));
                                            let _e7211 = na_6[(0u + _e7055)];
                                            let _e7214 = (0u + _e7055);
                                            let _e7217 = b[_e7214];
                                            b[_e7214] = bitcast<u32>((bitcast<f32>(_e7217) + (_e7024 * bitcast<f32>(_e7211))));
                                            let _e7226 = ta_6[(0u + _e7055)];
                                            let _e7230 = (_e7214 + 3u);
                                            let _e7233 = b[_e7230];
                                            b[_e7230] = bitcast<u32>((bitcast<f32>(_e7233) + (_e7024 * bitcast<f32>(_e7226))));
                                            let _e7240 = (_e7055 + 1u);
                                            if (_e7240 == 3u) {
                                                break;
                                            } else {
                                                x_u002e_sroa_u002e_0_u002e_0_3 = _e7240;
                                                continue;
                                            }
                                        }
                                    }
                                }
                            } else {
                                if (_e6047 | _e6597) {
                                    c0_u002e_sroa_u002e_0_u002e_0_u002e_in = _e6276;
                                } else {
                                    let _e7309 = ((_e6455 * _e6804) + ((_e6451 * _e6814) - (_e6453 * _e6809)));
                                    let _e7314 = ((_e6455 * _e6809) + ((_e6453 * _e6804) - (_e6449 * _e6814)));
                                    let _e7319 = (((_e6449 * _e6809) - (_e6451 * _e6804)) + (_e6455 * _e6814));
                                    let _e7342 = ((_e6441 * _e6819) + ((_e6445 * _e6829) - (_e6443 * _e6824)));
                                    let _e7347 = ((_e6441 * _e6824) + ((_e6443 * _e6819) - (_e6447 * _e6829)));
                                    let _e7352 = (((_e6447 * _e6824) - (_e6445 * _e6819)) + (_e6441 * _e6829));
                                    c0_u002e_sroa_u002e_0_u002e_0_u002e_in = dot(vec3<f32>(_e6241, _e6246, _e6251), vec3<f32>((((_e6401 + (_e6804 + (((_e6451 * _e7319) - (_e6453 * _e7314)) * 2f))) - _e6403) - (_e6819 + (((_e6445 * _e7352) - (_e6443 * _e7347)) * 2f))), (((_e6399 + (_e6809 + (((_e6453 * _e7309) - (_e6449 * _e7319)) * 2f))) - _e6405) - (_e6824 + (((_e6443 * _e7342) - (_e6447 * _e7352)) * 2f))), (((_e6397 + (_e6814 + (((_e6449 * _e7314) - (_e6451 * _e7309)) * 2f))) - _e6407) - (_e6829 + (((_e6447 * _e7347) - (_e6445 * _e7342)) * 2f)))));
                                }
                                let _e7385 = c0_u002e_sroa_u002e_0_u002e_0_u002e_in;
                                let _e7408 = dot(vec3<f32>(((_e6251 * _e6960) - (_e6246 * _e6961)), ((_e6241 * _e6961) - (_e6251 * _e6959)), ((_e6246 * _e6959) - (_e6241 * _e6960))), vec3<f32>(_e6521, _e6519, _e6517));
                                let _e7411 = dot(vec3<f32>(((_e6251 * _e6957) - (_e6246 * _e6958)), ((_e6241 * _e6958) - (_e6251 * _e6956)), ((_e6246 * _e6956) - (_e6241 * _e6957))), vec3<f32>(_e6587, _e6585, _e6583));
                                let _e7412 = (_e6241 * _e7408);
                                let _e7413 = (_e6246 * _e7408);
                                let _e7414 = (_e6251 * _e7408);
                                let _e7415 = (_e6241 * _e7411);
                                let _e7416 = (_e6246 * _e7411);
                                let _e7417 = (_e6251 * _e7411);
                                let _e7422 = ((_e6365 + _e6959) - (_e6364 + _e6956));
                                let _e7425 = ((_e6366 + _e6960) - (_e6363 + _e6957));
                                let _e7428 = ((_e6367 + _e6961) - (_e6362 + _e6958));
                                if _e6231 {
                                    let _e7445 = (dot(vec3<f32>(_e7422, _e7425, _e7428), vec3<f32>(_e6241, _e6246, _e6251)) * 0.5f);
                                    let _e7446 = (_e6241 * _e7445);
                                    let _e7447 = (_e6959 - _e7446);
                                    let _e7448 = (_e6246 * _e7445);
                                    let _e7449 = (_e6960 - _e7448);
                                    let _e7450 = (_e6251 * _e7445);
                                    let _e7451 = (_e6961 - _e7450);
                                    r_side_u002e_sroa_u002e_0_u002e_0_1 = _e6959;
                                    r_side_u002e_sroa_u002e_8_u002e_0_ = _e6960;
                                    r_side_u002e_sroa_u002e_12_u002e_0_ = _e6961;
                                    ra_f_u002e_sroa_u002e_0_u002e_0_ = _e7447;
                                    ra_f_u002e_sroa_u002e_8_u002e_0_ = _e7449;
                                    ra_f_u002e_sroa_u002e_11_u002e_0_ = _e7451;
                                    rb_f_u002e_sroa_u002e_0_u002e_0_ = (_e6956 + _e7446);
                                    rb_f_u002e_sroa_u002e_8_u002e_0_ = (_e6957 + _e7448);
                                    rb_f_u002e_sroa_u002e_11_u002e_0_ = (_e6958 + _e7450);
                                    r_side_f_u002e_sroa_u002e_0_u002e_0_ = _e7447;
                                    r_side_f_u002e_sroa_u002e_6_u002e_0_ = _e7449;
                                    r_side_f_u002e_sroa_u002e_9_u002e_0_ = _e7451;
                                    _0_u002e_pn = dot(vec3<f32>(_e6241, _e6246, _e6251), vec3<f32>((((_e6365 - _e6401) + _e7412) - ((_e6364 - _e6403) + _e7415)), (((_e6366 - _e6399) + _e7413) - ((_e6363 - _e6405) + _e7416)), (((_e6367 - _e6397) + _e7414) - ((_e6362 - _e6407) + _e7417))));
                                } else {
                                    let _e7484 = (dot(vec3<f32>(_e7422, _e7425, _e7428), vec3<f32>(_e6241, _e6246, _e6251)) * 0.5f);
                                    let _e7485 = (_e6241 * _e7484);
                                    let _e7487 = (_e6246 * _e7484);
                                    let _e7489 = (_e6251 * _e7484);
                                    let _e7491 = (_e6956 + _e7485);
                                    let _e7492 = (_e6957 + _e7487);
                                    let _e7493 = (_e6958 + _e7489);
                                    r_side_u002e_sroa_u002e_0_u002e_0_1 = _e6956;
                                    r_side_u002e_sroa_u002e_8_u002e_0_ = _e6957;
                                    r_side_u002e_sroa_u002e_12_u002e_0_ = _e6958;
                                    ra_f_u002e_sroa_u002e_0_u002e_0_ = (_e6959 - _e7485);
                                    ra_f_u002e_sroa_u002e_8_u002e_0_ = (_e6960 - _e7487);
                                    ra_f_u002e_sroa_u002e_11_u002e_0_ = (_e6961 - _e7489);
                                    rb_f_u002e_sroa_u002e_0_u002e_0_ = _e7491;
                                    rb_f_u002e_sroa_u002e_8_u002e_0_ = _e7492;
                                    rb_f_u002e_sroa_u002e_11_u002e_0_ = _e7493;
                                    r_side_f_u002e_sroa_u002e_0_u002e_0_ = _e7491;
                                    r_side_f_u002e_sroa_u002e_6_u002e_0_ = _e7492;
                                    r_side_f_u002e_sroa_u002e_9_u002e_0_ = _e7493;
                                    _0_u002e_pn = dot(vec3<f32>(_e6241, _e6246, _e6251), vec3<f32>((((_e6365 - _e6401) + _e7412) - ((_e6364 - _e6403) + _e7415)), (((_e6366 - _e6399) + _e7413) - ((_e6363 - _e6405) + _e7416)), (((_e6367 - _e6397) + _e7414) - ((_e6362 - _e6407) + _e7417))));
                                }
                                let _e7508 = r_side_u002e_sroa_u002e_0_u002e_0_1;
                                let _e7510 = r_side_u002e_sroa_u002e_8_u002e_0_;
                                let _e7512 = r_side_u002e_sroa_u002e_12_u002e_0_;
                                let _e7514 = ra_f_u002e_sroa_u002e_0_u002e_0_;
                                let _e7516 = ra_f_u002e_sroa_u002e_8_u002e_0_;
                                let _e7518 = ra_f_u002e_sroa_u002e_11_u002e_0_;
                                let _e7520 = rb_f_u002e_sroa_u002e_0_u002e_0_;
                                let _e7522 = rb_f_u002e_sroa_u002e_8_u002e_0_;
                                let _e7524 = rb_f_u002e_sroa_u002e_11_u002e_0_;
                                let _e7526 = r_side_f_u002e_sroa_u002e_0_u002e_0_;
                                let _e7528 = r_side_f_u002e_sroa_u002e_6_u002e_0_;
                                let _e7530 = r_side_f_u002e_sroa_u002e_9_u002e_0_;
                                let _e7532 = _0_u002e_pn;
                                let _e7533 = (((_e7385 + 0.01f) * 0.00999999f) + _e7532);
                                let _e7554 = dot(vec3<f32>(((_e6637 * _e7516) - (_e6632 * _e7518)), ((_e6627 * _e7518) - (_e6637 * _e7514)), ((_e6632 * _e7514) - (_e6627 * _e7516))), vec3<f32>(_e6521, _e6519, _e6517));
                                let _e7557 = dot(vec3<f32>(((_e6637 * _e7522) - (_e6632 * _e7524)), ((_e6627 * _e7524) - (_e6637 * _e7520)), ((_e6632 * _e7520) - (_e6627 * _e7522))), vec3<f32>(_e6587, _e6585, _e6583));
                                let _e7577 = (dot(vec3<f32>(_e6627, _e6632, _e6637), vec3<f32>(((_e6685 + (_e6627 * _e7554)) - (_e6688 + (_e6627 * _e7557))), ((_e6686 + (_e6632 * _e7554)) - (_e6689 + (_e6632 * _e7557))), ((_e6687 + (_e6637 * _e7554)) - (_e6690 + (_e6637 * _e7557))))) + 0f);
                                let _e7598 = dot(vec3<f32>(((_e6646 * _e7516) - (_e6643 * _e7518)), ((_e6640 * _e7518) - (_e6646 * _e7514)), ((_e6643 * _e7514) - (_e6640 * _e7516))), vec3<f32>(_e6521, _e6519, _e6517));
                                let _e7601 = dot(vec3<f32>(((_e6646 * _e7522) - (_e6643 * _e7524)), ((_e6640 * _e7524) - (_e6646 * _e7520)), ((_e6643 * _e7520) - (_e6640 * _e7522))), vec3<f32>(_e6587, _e6585, _e6583));
                                let _e7621 = (dot(vec3<f32>(_e6640, _e6643, _e6646), vec3<f32>(((_e6685 + (_e6640 * _e7598)) - (_e6688 + (_e6640 * _e7601))), ((_e6686 + (_e6643 * _e7598)) - (_e6689 + (_e6643 * _e7601))), ((_e6687 + (_e6646 * _e7598)) - (_e6690 + (_e6646 * _e7601))))) + 0f);
                                let _e7623 = (_e6834 + (_e6849 * _e7533));
                                let _e7627 = select(_e7623, 0f, (_e7623 > 0f));
                                let _e7629 = (_e6839 + (_e6854 * _e7577));
                                let _e7631 = (_e6844 + (_e6859 * _e7621));
                                let _e7633 = (_e6256 * abs(_e7627));
                                let _e7635 = (_e6261 * abs(_e7627));
                                if ((_e7633 <= 0f) | (_e7635 <= 0f)) {
                                    if (_e7633 > 0f) {
                                        t1_u002e_sroa_u002e_0_u002e_0_2 = min(max(_e7629, -(_e7633)), _e7633);
                                    } else {
                                        t1_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                                    }
                                    let _e7650 = t1_u002e_sroa_u002e_0_u002e_0_2;
                                    if (_e7635 > 0f) {
                                        f_u002e_sroa_u002e_5_u002e_0_ = _e7650;
                                        f_u002e_sroa_u002e_8_u002e_0_ = min(max(_e7631, -(_e7635)), _e7635);
                                    } else {
                                        f_u002e_sroa_u002e_5_u002e_0_ = _e7650;
                                        f_u002e_sroa_u002e_8_u002e_0_ = 0f;
                                    }
                                } else {
                                    let _e7661 = (_e7629 / _e7633);
                                    let _e7662 = (_e7631 / _e7635);
                                    let _e7665 = ((_e7661 * _e7661) + (_e7662 * _e7662));
                                    if (_e7665 > 1f) {
                                        k_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e7665));
                                    } else {
                                        k_u002e_sroa_u002e_0_u002e_0_ = 1f;
                                    }
                                    let _e7675 = k_u002e_sroa_u002e_0_u002e_0_;
                                    f_u002e_sroa_u002e_5_u002e_0_ = (_e7629 * _e7675);
                                    f_u002e_sroa_u002e_8_u002e_0_ = (_e7631 * _e7675);
                                }
                                let _e7681 = f_u002e_sroa_u002e_5_u002e_0_;
                                let _e7683 = f_u002e_sroa_u002e_8_u002e_0_;
                                if (!((((_e7627 <= _e7627) && (0f <= 0f)) && (_e7627 == 0f))) | (abs(_e7533) >= 0.0000001f)) {
                                    na_5[0u] = bitcast<u32>(_e6691);
                                    na_5[(0u + 1u)] = bitcast<u32>(_e6692);
                                    na_5[(0u + 2u)] = bitcast<u32>(_e6693);
                                    let _e7706 = ((_e6693 * _e7510) - (_e6692 * _e7512));
                                    let _e7709 = ((_e6691 * _e7512) - (_e6693 * _e7508));
                                    let _e7712 = ((_e6692 * _e7508) - (_e6691 * _e7510));
                                    ta_5[0u] = bitcast<u32>(_e7706);
                                    ta_5[(0u + 1u)] = bitcast<u32>(_e7709);
                                    ta_5[(0u + 2u)] = bitcast<u32>(_e7712);
                                    x_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                                    loop {
                                        let _e7725 = x_u002e_sroa_u002e_0_u002e_0_2;
                                        let _e7729 = ta_5[(0u + _e7725)];
                                        let _e7731 = (_e6849 * bitcast<f32>(_e7729));
                                        let _e7736 = (0u + ((_e7725 * 24u) / 4u));
                                        let _e7738 = (_e7736 + 18u);
                                        let _e7742 = na_5[(0u + _e7725)];
                                        let _e7744 = (_e6849 * bitcast<f32>(_e7742));
                                        let _e7749 = (0u + ((_e7725 * 24u) / 4u));
                                        let _e7752 = h[_e7749];
                                        h[_e7749] = bitcast<u32>(((_e7744 * _e6691) + bitcast<f32>(_e7752)));
                                        let _e7760 = (_e7736 + 21u);
                                        let _e7763 = h[_e7760];
                                        h[_e7760] = bitcast<u32>(((_e7731 * _e7706) + bitcast<f32>(_e7763)));
                                        let _e7771 = (_e7749 + 3u);
                                        let _e7774 = h[_e7771];
                                        h[_e7771] = bitcast<u32>(((_e7744 * _e7706) + bitcast<f32>(_e7774)));
                                        let _e7783 = h[_e7738];
                                        h[_e7738] = bitcast<u32>(((_e6691 * _e7731) + bitcast<f32>(_e7783)));
                                        let _e7791 = (_e7749 + 1u);
                                        let _e7794 = h[_e7791];
                                        h[_e7791] = bitcast<u32>(((_e7744 * _e6692) + bitcast<f32>(_e7794)));
                                        let _e7802 = (_e7736 + 22u);
                                        let _e7805 = h[_e7802];
                                        h[_e7802] = bitcast<u32>(((_e7731 * _e7709) + bitcast<f32>(_e7805)));
                                        let _e7813 = (_e7749 + 4u);
                                        let _e7816 = h[_e7813];
                                        h[_e7813] = bitcast<u32>(((_e7744 * _e7709) + bitcast<f32>(_e7816)));
                                        let _e7824 = (_e7736 + 19u);
                                        let _e7827 = h[_e7824];
                                        h[_e7824] = bitcast<u32>(((_e6692 * _e7731) + bitcast<f32>(_e7827)));
                                        let _e7835 = (_e7749 + 2u);
                                        let _e7838 = h[_e7835];
                                        h[_e7835] = bitcast<u32>(((_e7744 * _e6693) + bitcast<f32>(_e7838)));
                                        let _e7846 = (_e7736 + 23u);
                                        let _e7849 = h[_e7846];
                                        h[_e7846] = bitcast<u32>(((_e7731 * _e7712) + bitcast<f32>(_e7849)));
                                        let _e7857 = (_e7749 + 5u);
                                        let _e7860 = h[_e7857];
                                        h[_e7857] = bitcast<u32>(((_e7744 * _e7712) + bitcast<f32>(_e7860)));
                                        let _e7868 = (_e7736 + 20u);
                                        let _e7871 = h[_e7868];
                                        h[_e7868] = bitcast<u32>(((_e6693 * _e7731) + bitcast<f32>(_e7871)));
                                        let _e7881 = na_5[(0u + _e7725)];
                                        let _e7884 = (0u + _e7725);
                                        let _e7887 = b[_e7884];
                                        b[_e7884] = bitcast<u32>((bitcast<f32>(_e7887) + (_e7627 * bitcast<f32>(_e7881))));
                                        let _e7896 = ta_5[(0u + _e7725)];
                                        let _e7900 = (_e7884 + 3u);
                                        let _e7903 = b[_e7900];
                                        b[_e7900] = bitcast<u32>((bitcast<f32>(_e7903) + (_e7627 * bitcast<f32>(_e7896))));
                                        let _e7910 = (_e7725 + 1u);
                                        if (_e7910 == 3u) {
                                            break;
                                        } else {
                                            x_u002e_sroa_u002e_0_u002e_0_2 = _e7910;
                                            continue;
                                        }
                                    }
                                }
                                if (!((((_e7681 <= _e7681) && (0f <= 0f)) && (_e7681 == 0f))) | (abs(_e7577) >= 0.0000001f)) {
                                    na_4[0u] = bitcast<u32>(_e6694);
                                    na_4[(0u + 1u)] = bitcast<u32>(_e6695);
                                    na_4[(0u + 2u)] = bitcast<u32>(_e6696);
                                    let _e7996 = ((_e6696 * _e7528) - (_e6695 * _e7530));
                                    let _e7999 = ((_e6694 * _e7530) - (_e6696 * _e7526));
                                    let _e8002 = ((_e6695 * _e7526) - (_e6694 * _e7528));
                                    ta_4[0u] = bitcast<u32>(_e7996);
                                    ta_4[(0u + 1u)] = bitcast<u32>(_e7999);
                                    ta_4[(0u + 2u)] = bitcast<u32>(_e8002);
                                    x_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    loop {
                                        let _e8015 = x_u002e_sroa_u002e_0_u002e_0_1;
                                        let _e8019 = ta_4[(0u + _e8015)];
                                        let _e8021 = (_e6854 * bitcast<f32>(_e8019));
                                        let _e8026 = (0u + ((_e8015 * 24u) / 4u));
                                        let _e8028 = (_e8026 + 18u);
                                        let _e8032 = na_4[(0u + _e8015)];
                                        let _e8034 = (_e6854 * bitcast<f32>(_e8032));
                                        let _e8039 = (0u + ((_e8015 * 24u) / 4u));
                                        let _e8042 = h[_e8039];
                                        h[_e8039] = bitcast<u32>(((_e8034 * _e6694) + bitcast<f32>(_e8042)));
                                        let _e8050 = (_e8026 + 21u);
                                        let _e8053 = h[_e8050];
                                        h[_e8050] = bitcast<u32>(((_e8021 * _e7996) + bitcast<f32>(_e8053)));
                                        let _e8061 = (_e8039 + 3u);
                                        let _e8064 = h[_e8061];
                                        h[_e8061] = bitcast<u32>(((_e8034 * _e7996) + bitcast<f32>(_e8064)));
                                        let _e8073 = h[_e8028];
                                        h[_e8028] = bitcast<u32>(((_e6694 * _e8021) + bitcast<f32>(_e8073)));
                                        let _e8081 = (_e8039 + 1u);
                                        let _e8084 = h[_e8081];
                                        h[_e8081] = bitcast<u32>(((_e8034 * _e6695) + bitcast<f32>(_e8084)));
                                        let _e8092 = (_e8026 + 22u);
                                        let _e8095 = h[_e8092];
                                        h[_e8092] = bitcast<u32>(((_e8021 * _e7999) + bitcast<f32>(_e8095)));
                                        let _e8103 = (_e8039 + 4u);
                                        let _e8106 = h[_e8103];
                                        h[_e8103] = bitcast<u32>(((_e8034 * _e7999) + bitcast<f32>(_e8106)));
                                        let _e8114 = (_e8026 + 19u);
                                        let _e8117 = h[_e8114];
                                        h[_e8114] = bitcast<u32>(((_e6695 * _e8021) + bitcast<f32>(_e8117)));
                                        let _e8125 = (_e8039 + 2u);
                                        let _e8128 = h[_e8125];
                                        h[_e8125] = bitcast<u32>(((_e8034 * _e6696) + bitcast<f32>(_e8128)));
                                        let _e8136 = (_e8026 + 23u);
                                        let _e8139 = h[_e8136];
                                        h[_e8136] = bitcast<u32>(((_e8021 * _e8002) + bitcast<f32>(_e8139)));
                                        let _e8147 = (_e8039 + 5u);
                                        let _e8150 = h[_e8147];
                                        h[_e8147] = bitcast<u32>(((_e8034 * _e8002) + bitcast<f32>(_e8150)));
                                        let _e8158 = (_e8026 + 20u);
                                        let _e8161 = h[_e8158];
                                        h[_e8158] = bitcast<u32>(((_e6696 * _e8021) + bitcast<f32>(_e8161)));
                                        let _e8171 = na_4[(0u + _e8015)];
                                        let _e8174 = (0u + _e8015);
                                        let _e8177 = b[_e8174];
                                        b[_e8174] = bitcast<u32>((bitcast<f32>(_e8177) + (_e7681 * bitcast<f32>(_e8171))));
                                        let _e8186 = ta_4[(0u + _e8015)];
                                        let _e8190 = (_e8174 + 3u);
                                        let _e8193 = b[_e8190];
                                        b[_e8190] = bitcast<u32>((bitcast<f32>(_e8193) + (_e7681 * bitcast<f32>(_e8186))));
                                        let _e8200 = (_e8015 + 1u);
                                        if (_e8200 == 3u) {
                                            break;
                                        } else {
                                            x_u002e_sroa_u002e_0_u002e_0_1 = _e8200;
                                            continue;
                                        }
                                    }
                                }
                                if (!((((_e7683 <= _e7683) && (0f <= 0f)) && (_e7683 == 0f))) | (abs(_e7621) >= 0.0000001f)) {
                                    na_3[0u] = bitcast<u32>(_e6697);
                                    na_3[(0u + 1u)] = bitcast<u32>(_e6698);
                                    na_3[(0u + 2u)] = bitcast<u32>(_e6699);
                                    let _e8286 = ((_e6699 * _e7528) - (_e6698 * _e7530));
                                    let _e8289 = ((_e6697 * _e7530) - (_e6699 * _e7526));
                                    let _e8292 = ((_e6698 * _e7526) - (_e6697 * _e7528));
                                    ta_3[0u] = bitcast<u32>(_e8286);
                                    ta_3[(0u + 1u)] = bitcast<u32>(_e8289);
                                    ta_3[(0u + 2u)] = bitcast<u32>(_e8292);
                                    x_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                    loop {
                                        let _e8305 = x_u002e_sroa_u002e_0_u002e_0_;
                                        let _e8309 = ta_3[(0u + _e8305)];
                                        let _e8311 = (_e6859 * bitcast<f32>(_e8309));
                                        let _e8316 = (0u + ((_e8305 * 24u) / 4u));
                                        let _e8318 = (_e8316 + 18u);
                                        let _e8322 = na_3[(0u + _e8305)];
                                        let _e8324 = (_e6859 * bitcast<f32>(_e8322));
                                        let _e8329 = (0u + ((_e8305 * 24u) / 4u));
                                        let _e8332 = h[_e8329];
                                        h[_e8329] = bitcast<u32>(((_e8324 * _e6697) + bitcast<f32>(_e8332)));
                                        let _e8340 = (_e8316 + 21u);
                                        let _e8343 = h[_e8340];
                                        h[_e8340] = bitcast<u32>(((_e8311 * _e8286) + bitcast<f32>(_e8343)));
                                        let _e8351 = (_e8329 + 3u);
                                        let _e8354 = h[_e8351];
                                        h[_e8351] = bitcast<u32>(((_e8324 * _e8286) + bitcast<f32>(_e8354)));
                                        let _e8363 = h[_e8318];
                                        h[_e8318] = bitcast<u32>(((_e6697 * _e8311) + bitcast<f32>(_e8363)));
                                        let _e8371 = (_e8329 + 1u);
                                        let _e8374 = h[_e8371];
                                        h[_e8371] = bitcast<u32>(((_e8324 * _e6698) + bitcast<f32>(_e8374)));
                                        let _e8382 = (_e8316 + 22u);
                                        let _e8385 = h[_e8382];
                                        h[_e8382] = bitcast<u32>(((_e8311 * _e8289) + bitcast<f32>(_e8385)));
                                        let _e8393 = (_e8329 + 4u);
                                        let _e8396 = h[_e8393];
                                        h[_e8393] = bitcast<u32>(((_e8324 * _e8289) + bitcast<f32>(_e8396)));
                                        let _e8404 = (_e8316 + 19u);
                                        let _e8407 = h[_e8404];
                                        h[_e8404] = bitcast<u32>(((_e6698 * _e8311) + bitcast<f32>(_e8407)));
                                        let _e8415 = (_e8329 + 2u);
                                        let _e8418 = h[_e8415];
                                        h[_e8415] = bitcast<u32>(((_e8324 * _e6699) + bitcast<f32>(_e8418)));
                                        let _e8426 = (_e8316 + 23u);
                                        let _e8429 = h[_e8426];
                                        h[_e8426] = bitcast<u32>(((_e8311 * _e8292) + bitcast<f32>(_e8429)));
                                        let _e8437 = (_e8329 + 5u);
                                        let _e8440 = h[_e8437];
                                        h[_e8437] = bitcast<u32>(((_e8324 * _e8292) + bitcast<f32>(_e8440)));
                                        let _e8448 = (_e8316 + 20u);
                                        let _e8451 = h[_e8448];
                                        h[_e8448] = bitcast<u32>(((_e6699 * _e8311) + bitcast<f32>(_e8451)));
                                        let _e8461 = na_3[(0u + _e8305)];
                                        let _e8464 = (0u + _e8305);
                                        let _e8467 = b[_e8464];
                                        b[_e8464] = bitcast<u32>((bitcast<f32>(_e8467) + (_e7683 * bitcast<f32>(_e8461))));
                                        let _e8476 = ta_3[(0u + _e8305)];
                                        let _e8480 = (_e8464 + 3u);
                                        let _e8483 = b[_e8480];
                                        b[_e8480] = bitcast<u32>((bitcast<f32>(_e8483) + (_e7683 * bitcast<f32>(_e8476))));
                                        let _e8490 = (_e8305 + 1u);
                                        if (_e8490 == 3u) {
                                            break;
                                        } else {
                                            x_u002e_sroa_u002e_0_u002e_0_ = _e8490;
                                            continue;
                                        }
                                    }
                                }
                                if ((_e6266 > 0f) | (_e6271 > 0f)) {
                                    let _e8558 = storage_0_7_[(_e6801 + 13u)];
                                    let _e8563 = storage_0_7_[(_e6801 + 14u)];
                                    let _e8568 = storage_0_7_[(_e6801 + 15u)];
                                    if !((_e6266 <= 0f)) {
                                        let _e8573 = (_e6266 * abs(_e7627));
                                        let _e8579 = min(max((_e8558 + (dot(vec3<f32>(_e6705, _e6706, _e6707), vec3<f32>(_e6627, _e6632, _e6637)) * 100f)), -(_e8573)), _e8573);
                                        let _e8582 = h[_e6143];
                                        h[_e6143] = bitcast<u32>((bitcast<f32>(_e8582) + (_e6744 * _e6711)));
                                        let _e8590 = h[_e6145];
                                        h[_e6145] = bitcast<u32>((bitcast<f32>(_e8590) + (_e6744 * _e6712)));
                                        let _e8598 = h[_e6147];
                                        h[_e6147] = bitcast<u32>((bitcast<f32>(_e8598) + (_e6744 * _e6713)));
                                        let _e8607 = b[_e6149];
                                        b[_e6149] = bitcast<u32>((bitcast<f32>(_e8607) + (_e8579 * _e6711)));
                                        let _e8615 = h[_e6151];
                                        h[_e6151] = bitcast<u32>((bitcast<f32>(_e8615) + (_e6749 * _e6711)));
                                        let _e8623 = h[_e6153];
                                        h[_e6153] = bitcast<u32>((bitcast<f32>(_e8623) + (_e6749 * _e6712)));
                                        let _e8631 = h[_e6155];
                                        h[_e6155] = bitcast<u32>((bitcast<f32>(_e8631) + (_e6749 * _e6713)));
                                        let _e8640 = b[_e6157];
                                        b[_e6157] = bitcast<u32>((bitcast<f32>(_e8640) + (_e8579 * _e6712)));
                                        let _e8648 = h[_e6159];
                                        h[_e6159] = bitcast<u32>((bitcast<f32>(_e8648) + (_e6754 * _e6711)));
                                        let _e8656 = h[_e6161];
                                        h[_e6161] = bitcast<u32>((bitcast<f32>(_e8656) + (_e6754 * _e6712)));
                                        let _e8664 = h[_e6163];
                                        h[_e6163] = bitcast<u32>((bitcast<f32>(_e8664) + (_e6754 * _e6713)));
                                        let _e8673 = b[_e6165];
                                        b[_e6165] = bitcast<u32>((bitcast<f32>(_e8673) + (_e8579 * _e6713)));
                                        let _e8683 = (_e6266 * abs(_e7627));
                                        let _e8689 = min(max((_e8563 + (dot(vec3<f32>(_e6705, _e6706, _e6707), vec3<f32>(_e6640, _e6643, _e6646)) * 100f)), -(_e8683)), _e8683);
                                        let _e8692 = h[_e6167];
                                        h[_e6167] = bitcast<u32>((bitcast<f32>(_e8692) + (_e6759 * _e6714)));
                                        let _e8700 = h[_e6169];
                                        h[_e6169] = bitcast<u32>((bitcast<f32>(_e8700) + (_e6759 * _e6715)));
                                        let _e8708 = h[_e6171];
                                        h[_e6171] = bitcast<u32>((bitcast<f32>(_e8708) + (_e6759 * _e6716)));
                                        let _e8717 = b[_e6173];
                                        b[_e6173] = bitcast<u32>((bitcast<f32>(_e8717) + (_e8689 * _e6714)));
                                        let _e8725 = h[_e6175];
                                        h[_e6175] = bitcast<u32>((bitcast<f32>(_e8725) + (_e6764 * _e6714)));
                                        let _e8733 = h[_e6177];
                                        h[_e6177] = bitcast<u32>((bitcast<f32>(_e8733) + (_e6764 * _e6715)));
                                        let _e8741 = h[_e6179];
                                        h[_e6179] = bitcast<u32>((bitcast<f32>(_e8741) + (_e6764 * _e6716)));
                                        let _e8750 = b[_e6181];
                                        b[_e6181] = bitcast<u32>((bitcast<f32>(_e8750) + (_e8689 * _e6715)));
                                        let _e8758 = h[_e6183];
                                        h[_e6183] = bitcast<u32>((bitcast<f32>(_e8758) + (_e6769 * _e6714)));
                                        let _e8766 = h[_e6185];
                                        h[_e6185] = bitcast<u32>((bitcast<f32>(_e8766) + (_e6769 * _e6715)));
                                        let _e8774 = h[_e6187];
                                        h[_e6187] = bitcast<u32>((bitcast<f32>(_e8774) + (_e6769 * _e6716)));
                                        let _e8783 = b[_e6189];
                                        b[_e6189] = bitcast<u32>((bitcast<f32>(_e8783) + (_e8689 * _e6716)));
                                    }
                                    if !((_e6271 <= 0f)) {
                                        let _e8793 = (_e6271 * abs(_e7627));
                                        let _e8799 = min(max((_e8568 + (dot(vec3<f32>(_e6705, _e6706, _e6707), vec3<f32>(_e6241, _e6246, _e6251)) * 100f)), -(_e8793)), _e8793);
                                        let _e8802 = h[_e6191];
                                        h[_e6191] = bitcast<u32>((bitcast<f32>(_e8802) + (_e6774 * _e6720)));
                                        let _e8810 = h[_e6193];
                                        h[_e6193] = bitcast<u32>((bitcast<f32>(_e8810) + (_e6774 * _e6721)));
                                        let _e8818 = h[_e6195];
                                        h[_e6195] = bitcast<u32>((bitcast<f32>(_e8818) + (_e6774 * _e6722)));
                                        let _e8827 = b[_e6197];
                                        b[_e6197] = bitcast<u32>((bitcast<f32>(_e8827) + (_e8799 * _e6720)));
                                        let _e8835 = h[_e6199];
                                        h[_e6199] = bitcast<u32>((bitcast<f32>(_e8835) + (_e6779 * _e6720)));
                                        let _e8843 = h[_e6201];
                                        h[_e6201] = bitcast<u32>((bitcast<f32>(_e8843) + (_e6779 * _e6721)));
                                        let _e8851 = h[_e6203];
                                        h[_e6203] = bitcast<u32>((bitcast<f32>(_e8851) + (_e6779 * _e6722)));
                                        let _e8860 = b[_e6205];
                                        b[_e6205] = bitcast<u32>((bitcast<f32>(_e8860) + (_e8799 * _e6721)));
                                        let _e8868 = h[_e6207];
                                        h[_e6207] = bitcast<u32>((bitcast<f32>(_e8868) + (_e6784 * _e6720)));
                                        let _e8876 = h[_e6209];
                                        h[_e6209] = bitcast<u32>((bitcast<f32>(_e8876) + (_e6784 * _e6721)));
                                        let _e8884 = h[_e6211];
                                        h[_e6211] = bitcast<u32>((bitcast<f32>(_e8884) + (_e6784 * _e6722)));
                                        let _e8893 = b[_e6213];
                                        b[_e6213] = bitcast<u32>((bitcast<f32>(_e8893) + (_e8799 * _e6722)));
                                    }
                                }
                            }
                            let _e8900 = (_e6797 + 1u);
                            if (_e8900 == _e6288) {
                                break;
                            } else {
                                point_index_u002e_sroa_u002e_0_u002e_0_ = _e8900;
                                continue;
                            }
                        }
                    }
                }
                let _e8964 = (_e6217 + 1u);
                if (_e8964 == _e6040) {
                    break;
                } else {
                    pair_index_u002e_sroa_u002e_0_u002e_0_ = _e8964;
                    continue;
                }
            }
        }
        if ((_e729 == 0u) & (_e6025 != 0u)) {
            let _e9041 = (0u + 21u);
            let _e9043 = (0u + 22u);
            let _e9045 = (0u + 23u);
            let _e9047 = (0u + 3u);
            let _e9049 = (0u + 27u);
            let _e9051 = (0u + 28u);
            let _e9053 = (0u + 29u);
            let _e9055 = (0u + 4u);
            let _e9057 = (0u + 33u);
            let _e9059 = (0u + 34u);
            let _e9061 = (0u + 35u);
            let _e9063 = (0u + 5u);
            row_index_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e9067 = row_index_u002e_sroa_u002e_0_;
                let _e9070 = ((_e9067 + u32(_e6018)) * 12u);
                let _e9075 = storage_0_1_[(_e9070 + 8u)];
                let _e9078 = storage_0_1_[_e9070];
                let _e9079 = (_e9075 * _e9078);
                let _e9084 = storage_0_1_[(_e9070 | 1u)];
                let _e9085 = (_e9075 * _e9084);
                let _e9090 = storage_0_1_[(_e9070 | 2u)];
                let _e9091 = (_e9075 * _e9090);
                na_7[0u] = bitcast<u32>(_e9079);
                na_7[(0u + 1u)] = bitcast<u32>(_e9085);
                na_7[(0u + 2u)] = bitcast<u32>(_e9091);
                let _e9105 = storage_0_1_[(_e9070 + 4u)];
                let _e9110 = storage_0_1_[(_e9070 + 5u)];
                let _e9115 = storage_0_1_[(_e9070 + 6u)];
                let _e9118 = ((_e9091 * _e9110) - (_e9085 * _e9115));
                let _e9121 = ((_e9079 * _e9115) - (_e9091 * _e9105));
                let _e9124 = ((_e9085 * _e9105) - (_e9079 * _e9110));
                ta_7[0u] = bitcast<u32>(_e9118);
                ta_7[(0u + 1u)] = bitcast<u32>(_e9121);
                ta_7[(0u + 2u)] = bitcast<u32>(_e9124);
                let _e9138 = storage_0_1_[(_e9070 | 3u)];
                let _e9143 = storage_0_1_[(_e9070 + 7u)];
                let _e9148 = storage_0_1_[(_e9070 + 9u)];
                if (_e9148 > 0.5f) {
                    let _e9151 = (_e9138 * _e9079);
                    let _e9154 = h[_e9041];
                    h[_e9041] = bitcast<u32>((bitcast<f32>(_e9154) + (_e9151 * _e9079)));
                    let _e9163 = h[_e9043];
                    h[_e9043] = bitcast<u32>((bitcast<f32>(_e9163) + (_e9151 * _e9085)));
                    let _e9172 = h[_e9045];
                    h[_e9045] = bitcast<u32>((bitcast<f32>(_e9172) + (_e9151 * _e9091)));
                    let _e9182 = b[_e9047];
                    b[_e9047] = bitcast<u32>((bitcast<f32>(_e9182) + (_e9143 * _e9079)));
                    let _e9188 = (_e9138 * _e9085);
                    let _e9191 = h[_e9049];
                    h[_e9049] = bitcast<u32>((bitcast<f32>(_e9191) + (_e9188 * _e9079)));
                    let _e9200 = h[_e9051];
                    h[_e9051] = bitcast<u32>((bitcast<f32>(_e9200) + (_e9188 * _e9085)));
                    let _e9209 = h[_e9053];
                    h[_e9053] = bitcast<u32>((bitcast<f32>(_e9209) + (_e9188 * _e9091)));
                    let _e9219 = b[_e9055];
                    b[_e9055] = bitcast<u32>((bitcast<f32>(_e9219) + (_e9143 * _e9085)));
                    let _e9225 = (_e9138 * _e9091);
                    let _e9228 = h[_e9057];
                    h[_e9057] = bitcast<u32>((bitcast<f32>(_e9228) + (_e9225 * _e9079)));
                    let _e9237 = h[_e9059];
                    h[_e9059] = bitcast<u32>((bitcast<f32>(_e9237) + (_e9225 * _e9085)));
                    let _e9246 = h[_e9061];
                    h[_e9061] = bitcast<u32>((bitcast<f32>(_e9246) + (_e9225 * _e9091)));
                    let _e9256 = b[_e9063];
                    b[_e9063] = bitcast<u32>((bitcast<f32>(_e9256) + (_e9143 * _e9091)));
                } else {
                    x_u002e_sroa_u002e_0_u002e_0_4 = 0u;
                    loop {
                        let _e9265 = x_u002e_sroa_u002e_0_u002e_0_4;
                        let _e9269 = ta_7[(0u + _e9265)];
                        let _e9271 = (_e9138 * bitcast<f32>(_e9269));
                        let _e9276 = (0u + ((_e9265 * 24u) / 4u));
                        let _e9278 = (_e9276 + 18u);
                        let _e9282 = na_7[(0u + _e9265)];
                        let _e9284 = (_e9138 * bitcast<f32>(_e9282));
                        let _e9289 = (0u + ((_e9265 * 24u) / 4u));
                        let _e9292 = h[_e9289];
                        h[_e9289] = bitcast<u32>(((_e9284 * _e9079) + bitcast<f32>(_e9292)));
                        let _e9300 = (_e9276 + 21u);
                        let _e9303 = h[_e9300];
                        h[_e9300] = bitcast<u32>(((_e9271 * _e9118) + bitcast<f32>(_e9303)));
                        let _e9311 = (_e9289 + 3u);
                        let _e9314 = h[_e9311];
                        h[_e9311] = bitcast<u32>(((_e9284 * _e9118) + bitcast<f32>(_e9314)));
                        let _e9323 = h[_e9278];
                        h[_e9278] = bitcast<u32>(((_e9079 * _e9271) + bitcast<f32>(_e9323)));
                        let _e9331 = (_e9289 + 1u);
                        let _e9334 = h[_e9331];
                        h[_e9331] = bitcast<u32>(((_e9284 * _e9085) + bitcast<f32>(_e9334)));
                        let _e9342 = (_e9276 + 22u);
                        let _e9345 = h[_e9342];
                        h[_e9342] = bitcast<u32>(((_e9271 * _e9121) + bitcast<f32>(_e9345)));
                        let _e9353 = (_e9289 + 4u);
                        let _e9356 = h[_e9353];
                        h[_e9353] = bitcast<u32>(((_e9284 * _e9121) + bitcast<f32>(_e9356)));
                        let _e9364 = (_e9276 + 19u);
                        let _e9367 = h[_e9364];
                        h[_e9364] = bitcast<u32>(((_e9085 * _e9271) + bitcast<f32>(_e9367)));
                        let _e9375 = (_e9289 + 2u);
                        let _e9378 = h[_e9375];
                        h[_e9375] = bitcast<u32>(((_e9284 * _e9091) + bitcast<f32>(_e9378)));
                        let _e9386 = (_e9276 + 23u);
                        let _e9389 = h[_e9386];
                        h[_e9386] = bitcast<u32>(((_e9271 * _e9124) + bitcast<f32>(_e9389)));
                        let _e9397 = (_e9289 + 5u);
                        let _e9400 = h[_e9397];
                        h[_e9397] = bitcast<u32>(((_e9284 * _e9124) + bitcast<f32>(_e9400)));
                        let _e9408 = (_e9276 + 20u);
                        let _e9411 = h[_e9408];
                        h[_e9408] = bitcast<u32>(((_e9091 * _e9271) + bitcast<f32>(_e9411)));
                        let _e9421 = na_7[(0u + _e9265)];
                        let _e9424 = (0u + _e9265);
                        let _e9427 = b[_e9424];
                        b[_e9424] = bitcast<u32>((bitcast<f32>(_e9427) + (_e9143 * bitcast<f32>(_e9421))));
                        let _e9436 = ta_7[(0u + _e9265)];
                        let _e9440 = (_e9424 + 3u);
                        let _e9443 = b[_e9440];
                        b[_e9440] = bitcast<u32>((bitcast<f32>(_e9443) + (_e9143 * bitcast<f32>(_e9436))));
                        let _e9450 = (_e9265 + 1u);
                        if (_e9450 == 3u) {
                            break;
                        } else {
                            x_u002e_sroa_u002e_0_u002e_0_4 = _e9450;
                            continue;
                        }
                    }
                }
                let _e9515 = (_e9067 + 1u);
                if (_e9515 == _e6025) {
                    break;
                } else {
                    row_index_u002e_sroa_u002e_0_ = _e9515;
                    continue;
                }
            }
        }
        let _e9580 = b[0u];
        let _e9581 = bitcast<f32>(_e9580);
        let _e9587 = b[(0u + 1u)];
        let _e9593 = b[(0u + 2u)];
        let _e9599 = b[(0u + 3u)];
        let _e9605 = b[(0u + 4u)];
        let _e9611 = b[(0u + 5u)];
        l[0u] = 0u;
        l[(0u + 1u)] = 0u;
        l[(0u + 2u)] = 0u;
        l[(0u + 3u)] = 0u;
        l[(0u + 4u)] = 0u;
        l[(0u + 5u)] = 0u;
        l[(0u + 6u)] = 0u;
        l[(0u + 7u)] = 0u;
        l[(0u + 8u)] = 0u;
        l[(0u + 9u)] = 0u;
        l[(0u + 10u)] = 0u;
        l[(0u + 11u)] = 0u;
        l[(0u + 12u)] = 0u;
        l[(0u + 13u)] = 0u;
        l[(0u + 14u)] = 0u;
        l[(0u + 15u)] = 0u;
        l[(0u + 16u)] = 0u;
        l[(0u + 17u)] = 0u;
        l[(0u + 18u)] = 0u;
        l[(0u + 19u)] = 0u;
        l[(0u + 20u)] = 0u;
        l[(0u + 21u)] = 0u;
        l[(0u + 22u)] = 0u;
        l[(0u + 23u)] = 0u;
        l[(0u + 24u)] = 0u;
        l[(0u + 25u)] = 0u;
        l[(0u + 26u)] = 0u;
        l[(0u + 27u)] = 0u;
        l[(0u + 28u)] = 0u;
        l[(0u + 29u)] = 0u;
        l[(0u + 30u)] = 0u;
        l[(0u + 31u)] = 0u;
        l[(0u + 32u)] = 0u;
        l[(0u + 33u)] = 0u;
        l[(0u + 34u)] = 0u;
        l[(0u + 35u)] = 0u;
        d[0u] = 0u;
        d[(0u + 1u)] = 0u;
        d[(0u + 2u)] = 0u;
        d[(0u + 3u)] = 0u;
        d[(0u + 4u)] = 0u;
        d[(0u + 5u)] = 0u;
        ok_u002e_sroa_u002e_0_u002e_0_ = 1f;
        sroa_u002e_0_u002e_0_ = 0u;
        loop {
            let _e9844 = ok_u002e_sroa_u002e_0_u002e_0_;
            let _e9846 = sroa_u002e_0_u002e_0_;
            let _e9849 = (_e9846 * 24u);
            let _e9852 = (0u + (_e9849 / 4u));
            let _e9855 = (0u + (_e9849 / 4u));
            let _e9856 = (0u + _e9846);
            let _e9859 = ((0u + _e9846) + (_e9849 / 4u));
            let _e9862 = (0u + (_e9849 / 4u));
            let _e9865 = h[_e9852];
            let _e9866 = bitcast<f32>(_e9865);
            let _e9868 = (_e9846 == 0u);
            if _e9868 {
                d[_e9856] = bitcast<u32>(_e9866);
                l[_e9859] = bitcast<u32>(1f);
                ok_u002e_sroa_u002e_0_u002e_3_ = select(0f, _e9844, !((_e9866 <= 0.000000000001f)));
            } else {
                ok_u002e_sroa_u002e_0_u002e_3_ = _e9844;
            }
            let _e9884 = ok_u002e_sroa_u002e_0_u002e_3_;
            if _e9868 {
            } else {
                let _e9887 = d[0u];
                l[_e9862] = bitcast<u32>((_e9866 / bitcast<f32>(_e9887)));
            }
            if (_e9846 == 0u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e9884;
            } else {
                let _e9900 = h[(_e9852 + 1u)];
                let _e9904 = l[_e9855];
                let _e9908 = d[0u];
                let _e9913 = l[(0u + 6u)];
                let _e9916 = (bitcast<f32>(_e9900) - ((bitcast<f32>(_e9904) * bitcast<f32>(_e9908)) * bitcast<f32>(_e9913)));
                let _e9918 = (_e9846 == 1u);
                if _e9918 {
                    d[_e9856] = bitcast<u32>(_e9916);
                    l[_e9859] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_1_ = select(0f, _e9884, !((_e9916 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_1_ = _e9884;
                }
                let _e9934 = ok_u002e_sroa_u002e_0_u002e_3_u002e_1_;
                if _e9918 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e9934;
                } else {
                    let _e9938 = d[(0u + 1u)];
                    l[(_e9862 + 1u)] = bitcast<u32>((_e9916 / bitcast<f32>(_e9938)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_1_ = _e9934;
                }
            }
            let _e9948 = ok_u002e_sroa_u002e_0_u002e_2_u002e_1_;
            if (_e9846 < 2u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e9948;
            } else {
                let _e9956 = h[(_e9852 + 2u)];
                let _e9960 = l[_e9855];
                let _e9964 = d[0u];
                let _e9969 = l[(0u + 12u)];
                let _e9977 = l[(_e9855 + 1u)];
                let _e9981 = d[(0u + 1u)];
                let _e9986 = l[(0u + 13u)];
                let _e9989 = ((bitcast<f32>(_e9956) - ((bitcast<f32>(_e9960) * bitcast<f32>(_e9964)) * bitcast<f32>(_e9969))) - ((bitcast<f32>(_e9977) * bitcast<f32>(_e9981)) * bitcast<f32>(_e9986)));
                let _e9991 = (_e9846 == 2u);
                if _e9991 {
                    d[_e9856] = bitcast<u32>(_e9989);
                    l[_e9859] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_2_ = select(0f, _e9948, !((_e9989 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_2_ = _e9948;
                }
                let _e10007 = ok_u002e_sroa_u002e_0_u002e_3_u002e_2_;
                if _e9991 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e10007;
                } else {
                    let _e10011 = d[(0u + 2u)];
                    l[(_e9862 + 2u)] = bitcast<u32>((_e9989 / bitcast<f32>(_e10011)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_2_ = _e10007;
                }
            }
            let _e10021 = ok_u002e_sroa_u002e_0_u002e_2_u002e_2_;
            if (_e9846 < 3u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e10021;
            } else {
                let _e10029 = h[(_e9852 + 3u)];
                let _e10033 = l[_e9855];
                let _e10037 = d[0u];
                let _e10042 = l[(0u + 18u)];
                let _e10050 = l[(_e9855 + 1u)];
                let _e10054 = d[(0u + 1u)];
                let _e10059 = l[(0u + 19u)];
                let _e10067 = l[(_e9855 + 2u)];
                let _e10071 = d[(0u + 2u)];
                let _e10076 = l[(0u + 20u)];
                let _e10079 = (((bitcast<f32>(_e10029) - ((bitcast<f32>(_e10033) * bitcast<f32>(_e10037)) * bitcast<f32>(_e10042))) - ((bitcast<f32>(_e10050) * bitcast<f32>(_e10054)) * bitcast<f32>(_e10059))) - ((bitcast<f32>(_e10067) * bitcast<f32>(_e10071)) * bitcast<f32>(_e10076)));
                let _e10081 = (_e9846 == 3u);
                if _e10081 {
                    d[_e9856] = bitcast<u32>(_e10079);
                    l[_e9859] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_3_ = select(0f, _e10021, !((_e10079 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_3_ = _e10021;
                }
                let _e10097 = ok_u002e_sroa_u002e_0_u002e_3_u002e_3_;
                if _e10081 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e10097;
                } else {
                    let _e10101 = d[(0u + 3u)];
                    l[(_e9862 + 3u)] = bitcast<u32>((_e10079 / bitcast<f32>(_e10101)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_3_ = _e10097;
                }
            }
            let _e10111 = ok_u002e_sroa_u002e_0_u002e_2_u002e_3_;
            if (_e9846 < 4u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e10111;
            } else {
                let _e10119 = h[(_e9852 + 4u)];
                let _e10123 = l[_e9855];
                let _e10127 = d[0u];
                let _e10132 = l[(0u + 24u)];
                let _e10140 = l[(_e9855 + 1u)];
                let _e10144 = d[(0u + 1u)];
                let _e10149 = l[(0u + 25u)];
                let _e10157 = l[(_e9855 + 2u)];
                let _e10161 = d[(0u + 2u)];
                let _e10166 = l[(0u + 26u)];
                let _e10174 = l[(_e9855 + 3u)];
                let _e10178 = d[(0u + 3u)];
                let _e10183 = l[(0u + 27u)];
                let _e10186 = ((((bitcast<f32>(_e10119) - ((bitcast<f32>(_e10123) * bitcast<f32>(_e10127)) * bitcast<f32>(_e10132))) - ((bitcast<f32>(_e10140) * bitcast<f32>(_e10144)) * bitcast<f32>(_e10149))) - ((bitcast<f32>(_e10157) * bitcast<f32>(_e10161)) * bitcast<f32>(_e10166))) - ((bitcast<f32>(_e10174) * bitcast<f32>(_e10178)) * bitcast<f32>(_e10183)));
                let _e10188 = (_e9846 == 4u);
                if _e10188 {
                    d[_e9856] = bitcast<u32>(_e10186);
                    l[_e9859] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_4_ = select(0f, _e10111, !((_e10186 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_4_ = _e10111;
                }
                let _e10204 = ok_u002e_sroa_u002e_0_u002e_3_u002e_4_;
                if _e10188 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e10204;
                } else {
                    let _e10208 = d[(0u + 4u)];
                    l[(_e9862 + 4u)] = bitcast<u32>((_e10186 / bitcast<f32>(_e10208)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_4_ = _e10204;
                }
            }
            let _e10218 = ok_u002e_sroa_u002e_0_u002e_2_u002e_4_;
            if (_e9846 < 5u) {
                ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e10218;
            } else {
                let _e10226 = h[(_e9852 + 5u)];
                let _e10230 = l[_e9855];
                let _e10234 = d[0u];
                let _e10239 = l[(0u + 30u)];
                let _e10247 = l[(_e9855 + 1u)];
                let _e10251 = d[(0u + 1u)];
                let _e10256 = l[(0u + 31u)];
                let _e10264 = l[(_e9855 + 2u)];
                let _e10268 = d[(0u + 2u)];
                let _e10273 = l[(0u + 32u)];
                let _e10281 = l[(_e9855 + 3u)];
                let _e10285 = d[(0u + 3u)];
                let _e10290 = l[(0u + 33u)];
                let _e10298 = l[(_e9855 + 4u)];
                let _e10302 = d[(0u + 4u)];
                let _e10307 = l[(0u + 34u)];
                let _e10310 = (((((bitcast<f32>(_e10226) - ((bitcast<f32>(_e10230) * bitcast<f32>(_e10234)) * bitcast<f32>(_e10239))) - ((bitcast<f32>(_e10247) * bitcast<f32>(_e10251)) * bitcast<f32>(_e10256))) - ((bitcast<f32>(_e10264) * bitcast<f32>(_e10268)) * bitcast<f32>(_e10273))) - ((bitcast<f32>(_e10281) * bitcast<f32>(_e10285)) * bitcast<f32>(_e10290))) - ((bitcast<f32>(_e10298) * bitcast<f32>(_e10302)) * bitcast<f32>(_e10307)));
                let _e10312 = (_e9846 == 5u);
                if _e10312 {
                    d[_e9856] = bitcast<u32>(_e10310);
                    l[_e9859] = bitcast<u32>(1f);
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_5_ = select(0f, _e10218, !((_e10310 <= 0.000000000001f)));
                } else {
                    ok_u002e_sroa_u002e_0_u002e_3_u002e_5_ = _e10218;
                }
                let _e10328 = ok_u002e_sroa_u002e_0_u002e_3_u002e_5_;
                if _e10312 {
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e10328;
                } else {
                    let _e10332 = d[(0u + 5u)];
                    l[(_e9862 + 5u)] = bitcast<u32>((_e10310 / bitcast<f32>(_e10332)));
                    ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e10328;
                }
            }
            let _e10342 = ok_u002e_sroa_u002e_0_u002e_2_u002e_5_;
            out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_ = _e10342;
            let _e10345 = (_e9846 + 1u);
            if (_e10345 == 6u) {
                break;
            } else {
                ok_u002e_sroa_u002e_0_u002e_0_ = _e10342;
                sroa_u002e_0_u002e_0_ = _e10345;
                continue;
            }
        }
        let _e10411 = out_u002e_ok_u002e_sroa_u002e_0_u002e_2_u002e_5_;
        let _e10414 = d[0u];
        let _e10420 = l[(0u + 6u)];
        let _e10423 = ((_e9581 * bitcast<f32>(_e10420)) - bitcast<f32>(_e9587));
        let _e10428 = d[(0u + 1u)];
        let _e10434 = l[(0u + 12u)];
        let _e10442 = l[(0u + 13u)];
        let _e10445 = (((_e9581 * bitcast<f32>(_e10434)) - bitcast<f32>(_e9593)) - (bitcast<f32>(_e10442) * _e10423));
        let _e10450 = d[(0u + 2u)];
        let _e10456 = l[(0u + 18u)];
        let _e10464 = l[(0u + 19u)];
        let _e10472 = l[(0u + 20u)];
        let _e10475 = ((((_e9581 * bitcast<f32>(_e10456)) - bitcast<f32>(_e9599)) - (bitcast<f32>(_e10464) * _e10423)) - (bitcast<f32>(_e10472) * _e10445));
        let _e10480 = d[(0u + 3u)];
        let _e10487 = l[(0u + 24u)];
        let _e10495 = l[(0u + 25u)];
        let _e10503 = l[(0u + 26u)];
        let _e10511 = l[(0u + 27u)];
        let _e10514 = (((((_e9581 * bitcast<f32>(_e10487)) - bitcast<f32>(_e9605)) - (bitcast<f32>(_e10495) * _e10423)) - (bitcast<f32>(_e10503) * _e10445)) - (bitcast<f32>(_e10511) * _e10475));
        let _e10519 = d[(0u + 4u)];
        let _e10526 = l[(0u + 30u)];
        let _e10534 = l[(0u + 31u)];
        let _e10542 = l[(0u + 32u)];
        let _e10550 = l[(0u + 33u)];
        let _e10558 = l[(0u + 34u)];
        let _e10566 = d[(0u + 5u)];
        let _e10568 = (((((((_e9581 * bitcast<f32>(_e10526)) - bitcast<f32>(_e9611)) - (bitcast<f32>(_e10534) * _e10423)) - (bitcast<f32>(_e10542) * _e10445)) - (bitcast<f32>(_e10550) * _e10475)) - (bitcast<f32>(_e10558) * _e10514)) / bitcast<f32>(_e10566));
        let _e10573 = l[(0u + 34u)];
        let _e10576 = ((_e10514 / bitcast<f32>(_e10519)) - (bitcast<f32>(_e10573) * _e10568));
        let _e10581 = l[(0u + 27u)];
        let _e10589 = l[(0u + 33u)];
        let _e10592 = (((_e10475 / bitcast<f32>(_e10480)) - (bitcast<f32>(_e10581) * _e10576)) - (bitcast<f32>(_e10589) * _e10568));
        let _e10597 = l[(0u + 20u)];
        let _e10603 = l[(0u + 26u)];
        let _e10609 = l[(0u + 32u)];
        let _e10615 = l[(0u + 13u)];
        let _e10621 = l[(0u + 19u)];
        let _e10627 = l[(0u + 25u)];
        let _e10633 = l[(0u + 31u)];
        let _e10639 = l[(0u + 6u)];
        let _e10645 = l[(0u + 12u)];
        let _e10651 = l[(0u + 18u)];
        let _e10657 = l[(0u + 24u)];
        let _e10663 = l[(0u + 30u)];
        if (_e10411 > 0.5f) {
            let _e10675 = ((((_e10445 / bitcast<f32>(_e10450)) - (bitcast<f32>(_e10597) * _e10592)) - (bitcast<f32>(_e10603) * _e10576)) - (bitcast<f32>(_e10609) * _e10568));
            let _e10683 = (((((_e10423 / bitcast<f32>(_e10428)) - (bitcast<f32>(_e10615) * _e10675)) - (bitcast<f32>(_e10621) * _e10592)) - (bitcast<f32>(_e10627) * _e10576)) - (bitcast<f32>(_e10633) * _e10568));
            let _e10693 = ((((((-(_e9581) / bitcast<f32>(_e10414)) - (bitcast<f32>(_e10639) * _e10683)) - (bitcast<f32>(_e10645) * _e10675)) - (bitcast<f32>(_e10651) * _e10592)) - (bitcast<f32>(_e10657) * _e10576)) - (bitcast<f32>(_e10663) * _e10568));
            storage_0_2_[_e73] = _e10693;
            let _e10697 = (_e73 | 1u);
            storage_0_2_[_e10697] = _e10683;
            let _e10701 = (_e73 | 2u);
            storage_0_2_[_e10701] = _e10675;
            storage_0_2_[_e75] = _e10592;
            storage_0_2_[(_e73 | 5u)] = _e10576;
            storage_0_2_[(_e73 | 6u)] = _e10568;
            storage_0_3_[global_invocation_id.x] = 1f;
            let _e10719 = storage_0_6_[_e73];
            storage_0_6_[_e73] = (_e10693 + _e10719);
            let _e10725 = storage_0_6_[_e10697];
            storage_0_6_[_e10697] = (_e10683 + _e10725);
            let _e10731 = storage_0_6_[_e10701];
            storage_0_6_[_e10701] = (_e10675 + _e10731);
            let _e10737 = storage_0_6_[_e75];
            let _e10742 = storage_0_6_[(_e73 | 5u)];
            let _e10747 = storage_0_6_[(_e73 | 6u)];
            let _e10752 = storage_0_6_[(_e73 | 7u)];
            let _e10754 = length(vec3<f32>(_e10592, _e10576, _e10568));
            if (_e10754 < 0.000000001f) {
                q3_u002e_sroa_u002e_0_u002e_0_ = _e10737;
                q3_u002e_sroa_u002e_6_u002e_0_ = _e10742;
                q3_u002e_sroa_u002e_8_u002e_0_ = _e10747;
                q3_u002e_sroa_u002e_10_u002e_0_ = _e10752;
            } else {
                let _e10762 = (_e10754 * 0.5f);
                let _e10764 = (sin(_e10762) / _e10754);
                let _e10765 = cos(_e10762);
                let _e10766 = (_e10592 * _e10764);
                let _e10767 = (_e10576 * _e10764);
                let _e10768 = (_e10568 * _e10764);
                let _e10775 = ((((_e10765 * _e10737) + (_e10766 * _e10752)) + (_e10767 * _e10747)) - (_e10768 * _e10742));
                let _e10782 = ((_e10768 * _e10737) + ((_e10767 * _e10752) + ((_e10765 * _e10742) - (_e10766 * _e10747))));
                let _e10789 = ((_e10768 * _e10752) + (((_e10765 * _e10747) + (_e10766 * _e10742)) - (_e10767 * _e10737)));
                let _e10796 = ((((_e10765 * _e10752) - (_e10766 * _e10737)) - (_e10767 * _e10742)) - (_e10768 * _e10747));
                let _e10804 = sqrt((dot(vec2<f32>(_e10775, _e10782), vec2<f32>(_e10775, _e10782)) + dot(vec2<f32>(_e10789, _e10796), vec2<f32>(_e10789, _e10796))));
                if (_e10804 > 0.000000001f) {
                    q3_u002e_sroa_u002e_0_u002e_0_ = (_e10775 / _e10804);
                    q3_u002e_sroa_u002e_6_u002e_0_ = (_e10782 / _e10804);
                    q3_u002e_sroa_u002e_8_u002e_0_ = (_e10789 / _e10804);
                    q3_u002e_sroa_u002e_10_u002e_0_ = (_e10796 / _e10804);
                } else {
                    q3_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    q3_u002e_sroa_u002e_6_u002e_0_ = 0f;
                    q3_u002e_sroa_u002e_8_u002e_0_ = 0f;
                    q3_u002e_sroa_u002e_10_u002e_0_ = 1f;
                }
            }
            let _e10824 = q3_u002e_sroa_u002e_0_u002e_0_;
            let _e10826 = q3_u002e_sroa_u002e_6_u002e_0_;
            let _e10828 = q3_u002e_sroa_u002e_8_u002e_0_;
            let _e10830 = q3_u002e_sroa_u002e_10_u002e_0_;
            storage_0_6_[_e75] = _e10824;
            storage_0_6_[(_e73 | 5u)] = _e10826;
            storage_0_6_[(_e73 | 6u)] = _e10828;
            storage_0_6_[(_e73 | 7u)] = _e10830;
        }
        if !((_e10411 <= 0.5f)) {
        } else {
            storage_0_2_[_e73] = 0f;
            storage_0_2_[(_e73 | 1u)] = 0f;
            storage_0_2_[(_e73 | 2u)] = 0f;
            storage_0_2_[_e75] = 0f;
            storage_0_2_[(_e73 | 5u)] = 0f;
            storage_0_2_[(_e73 | 6u)] = 0f;
            storage_0_3_[global_invocation_id.x] = 0f;
        }
    } else {
        let _e10878 = (global_invocation_id.x << 3u);
        storage_0_2_[_e10878] = 0f;
        storage_0_2_[(_e10878 | 1u)] = 0f;
        storage_0_2_[(_e10878 | 2u)] = 0f;
        storage_0_2_[(_e10878 | 4u)] = 0f;
        storage_0_2_[(_e10878 | 5u)] = 0f;
        storage_0_2_[(_e10878 | 6u)] = 0f;
        storage_0_3_[global_invocation_id.x] = -1f;
    }
    return;
}
