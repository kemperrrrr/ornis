@group(0) @binding(0)
var<storage> storage_0_0_: array<u32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<u32>;
@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<u32>;
var<private> opaque_zero: u32 = 0u;
@group(0) @binding(3)
var<storage, read_write> storage_0_3_: array<u32>;
@group(0) @binding(4)
var<storage, read_write> storage_0_4_: array<u32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var _29_u002e_sroa_u002e_0_u002e_0_: u32;
    var _29_u002e_sroa_u002e_0_u002e_0_1: u32;
    var _29_u002e_sroa_u002e_0_u002e_0_10: u32;
    var _29_u002e_sroa_u002e_0_u002e_0_11: u32;
    var _29_u002e_sroa_u002e_0_u002e_0_2: u32;
    var _29_u002e_sroa_u002e_0_u002e_0_3: u32;
    var _29_u002e_sroa_u002e_0_u002e_0_4: u32;
    var _29_u002e_sroa_u002e_0_u002e_0_5: u32;
    var _29_u002e_sroa_u002e_0_u002e_0_6: u32;
    var _29_u002e_sroa_u002e_0_u002e_0_7: u32;
    var _29_u002e_sroa_u002e_0_u002e_0_8: u32;
    var _29_u002e_sroa_u002e_0_u002e_0_9: u32;
    var _29_u002e_sroa_u002e_12_u002e_0_: f32;
    var _29_u002e_sroa_u002e_12_u002e_0_1: f32;
    var _29_u002e_sroa_u002e_12_u002e_0_10: f32;
    var _29_u002e_sroa_u002e_12_u002e_0_11: f32;
    var _29_u002e_sroa_u002e_12_u002e_0_2: f32;
    var _29_u002e_sroa_u002e_12_u002e_0_3: f32;
    var _29_u002e_sroa_u002e_12_u002e_0_4: f32;
    var _29_u002e_sroa_u002e_12_u002e_0_5: f32;
    var _29_u002e_sroa_u002e_12_u002e_0_6: f32;
    var _29_u002e_sroa_u002e_12_u002e_0_7: f32;
    var _29_u002e_sroa_u002e_12_u002e_0_8: f32;
    var _29_u002e_sroa_u002e_12_u002e_0_9: f32;
    var _29_u002e_sroa_u002e_7_u002e_0_: u32;
    var _29_u002e_sroa_u002e_7_u002e_0_1: u32;
    var _29_u002e_sroa_u002e_7_u002e_0_10: u32;
    var _29_u002e_sroa_u002e_7_u002e_0_11: u32;
    var _29_u002e_sroa_u002e_7_u002e_0_2: u32;
    var _29_u002e_sroa_u002e_7_u002e_0_3: u32;
    var _29_u002e_sroa_u002e_7_u002e_0_4: u32;
    var _29_u002e_sroa_u002e_7_u002e_0_5: u32;
    var _29_u002e_sroa_u002e_7_u002e_0_6: u32;
    var _29_u002e_sroa_u002e_7_u002e_0_7: u32;
    var _29_u002e_sroa_u002e_7_u002e_0_8: u32;
    var _29_u002e_sroa_u002e_7_u002e_0_9: u32;
    var _6_u002e_lcssa: bool;
    var _6_u002e_lcssa_1: bool;
    var _6_u002e_lcssa_10: bool;
    var _6_u002e_lcssa_11: bool;
    var _6_u002e_lcssa_2: bool;
    var _6_u002e_lcssa_3: bool;
    var _6_u002e_lcssa_4: bool;
    var _6_u002e_lcssa_5: bool;
    var _6_u002e_lcssa_6: bool;
    var _6_u002e_lcssa_7: bool;
    var _6_u002e_lcssa_8: bool;
    var _6_u002e_lcssa_9: bool;
    var after_time_u002e_sroa_u002e_0_u002e_0_: f32;
    var after_time_u002e_sroa_u002e_0_u002e_0_1: f32;
    var after_time_u002e_sroa_u002e_0_u002e_0_10: f32;
    var after_time_u002e_sroa_u002e_0_u002e_0_11: f32;
    var after_time_u002e_sroa_u002e_0_u002e_0_2: f32;
    var after_time_u002e_sroa_u002e_0_u002e_0_3: f32;
    var after_time_u002e_sroa_u002e_0_u002e_0_4: f32;
    var after_time_u002e_sroa_u002e_0_u002e_0_5: f32;
    var after_time_u002e_sroa_u002e_0_u002e_0_6: f32;
    var after_time_u002e_sroa_u002e_0_u002e_0_7: f32;
    var after_time_u002e_sroa_u002e_0_u002e_0_8: f32;
    var after_time_u002e_sroa_u002e_0_u002e_0_9: f32;
    var alpha_u002e_sroa_u002e_0_u002e_0_: f32;
    var alpha_u002e_sroa_u002e_0_u002e_0_1: f32;
    var alpha_u002e_sroa_u002e_0_u002e_0_10: f32;
    var alpha_u002e_sroa_u002e_0_u002e_0_11: f32;
    var alpha_u002e_sroa_u002e_0_u002e_0_2: f32;
    var alpha_u002e_sroa_u002e_0_u002e_0_3: f32;
    var alpha_u002e_sroa_u002e_0_u002e_0_4: f32;
    var alpha_u002e_sroa_u002e_0_u002e_0_5: f32;
    var alpha_u002e_sroa_u002e_0_u002e_0_6: f32;
    var alpha_u002e_sroa_u002e_0_u002e_0_7: f32;
    var alpha_u002e_sroa_u002e_0_u002e_0_8: f32;
    var alpha_u002e_sroa_u002e_0_u002e_0_9: f32;
    var before_time_u002e_sroa_u002e_0_u002e_0_: f32;
    var before_time_u002e_sroa_u002e_0_u002e_0_1: f32;
    var before_time_u002e_sroa_u002e_0_u002e_0_10: f32;
    var before_time_u002e_sroa_u002e_0_u002e_0_11: f32;
    var before_time_u002e_sroa_u002e_0_u002e_0_2: f32;
    var before_time_u002e_sroa_u002e_0_u002e_0_3: f32;
    var before_time_u002e_sroa_u002e_0_u002e_0_4: f32;
    var before_time_u002e_sroa_u002e_0_u002e_0_5: f32;
    var before_time_u002e_sroa_u002e_0_u002e_0_6: f32;
    var before_time_u002e_sroa_u002e_0_u002e_0_7: f32;
    var before_time_u002e_sroa_u002e_0_u002e_0_8: f32;
    var before_time_u002e_sroa_u002e_0_u002e_0_9: f32;
    var child_u002e_sroa_u002e_0_u002e_0_: u32;
    var dot_u002e_sroa_u002e_0_u002e_0_: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_1: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_10: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_11: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_12: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_13: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_14: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_15: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_16: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_17: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_18: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_19: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_2: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_20: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_3: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_4: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_5: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_6: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_7: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_8: f32;
    var dot_u002e_sroa_u002e_0_u002e_0_9: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_1: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_10: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_11: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_12: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_13: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_14: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_15: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_16: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_17: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_18: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_19: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_2: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_20: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_3: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_4: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_5: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_6: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_7: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_8: f32;
    var ew_u002e_sroa_u002e_0_u002e_0_9: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_1: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_10: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_11: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_12: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_13: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_14: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_15: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_16: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_17: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_18: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_19: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_2: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_20: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_3: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_4: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_5: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_6: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_7: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_8: f32;
    var ex_u002e_sroa_u002e_0_u002e_0_9: f32;
    var exit_id: u32;
    var ey_u002e_sroa_u002e_0_u002e_0_: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_1: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_10: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_11: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_12: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_13: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_14: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_15: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_16: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_17: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_18: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_19: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_2: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_20: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_3: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_4: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_5: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_6: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_7: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_8: f32;
    var ey_u002e_sroa_u002e_0_u002e_0_9: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_1: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_10: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_11: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_12: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_13: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_14: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_15: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_16: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_17: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_18: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_19: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_2: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_20: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_3: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_4: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_5: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_6: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_7: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_8: f32;
    var ez_u002e_sroa_u002e_0_u002e_0_9: f32;
    var joint_u002e_sroa_u002e_0_: u32;
    var joint_u002e_sroa_u002e_0_u002e_0_: u32;
    var joint_u002e_sroa_u002e_0_u002e_0_1: u32;
    var joint_u002e_sroa_u002e_0_u002e_0_10: u32;
    var joint_u002e_sroa_u002e_0_u002e_0_11: u32;
    var joint_u002e_sroa_u002e_0_u002e_0_12: u32;
    var joint_u002e_sroa_u002e_0_u002e_0_13: u32;
    var joint_u002e_sroa_u002e_0_u002e_0_14: u32;
    var joint_u002e_sroa_u002e_0_u002e_0_2: u32;
    var joint_u002e_sroa_u002e_0_u002e_0_3: u32;
    var joint_u002e_sroa_u002e_0_u002e_0_4: u32;
    var joint_u002e_sroa_u002e_0_u002e_0_5: u32;
    var joint_u002e_sroa_u002e_0_u002e_0_6: u32;
    var joint_u002e_sroa_u002e_0_u002e_0_7: u32;
    var joint_u002e_sroa_u002e_0_u002e_0_8: u32;
    var joint_u002e_sroa_u002e_0_u002e_0_9: u32;
    var layer_u002e_sroa_u002e_0_u002e_0_: u32;
    var node_u002e_sroa_u002e_0_u002e_0_: u32;
    var out_u002e_8_: bool;
    var out_u002e_8_1: bool;
    var out_u002e_8_10: bool;
    var out_u002e_8_11: bool;
    var out_u002e_8_2: bool;
    var out_u002e_8_3: bool;
    var out_u002e_8_4: bool;
    var out_u002e_8_5: bool;
    var out_u002e_8_6: bool;
    var out_u002e_8_7: bool;
    var out_u002e_8_8: bool;
    var out_u002e_8_9: bool;
    var out_u002e_record: u32;
    var out_u002e_record_1: u32;
    var out_u002e_record_2: u32;
    var out_u002e_record_3: u32;
    var out_u002e_upper_u002e_sroa_u002e_0_u002e_0_: u32;
    var out_u002e_upper_u002e_sroa_u002e_0_u002e_0_1: u32;
    var out_u002e_upper_u002e_sroa_u002e_0_u002e_0_10: u32;
    var out_u002e_upper_u002e_sroa_u002e_0_u002e_0_11: u32;
    var out_u002e_upper_u002e_sroa_u002e_0_u002e_0_2: u32;
    var out_u002e_upper_u002e_sroa_u002e_0_u002e_0_3: u32;
    var out_u002e_upper_u002e_sroa_u002e_0_u002e_0_4: u32;
    var out_u002e_upper_u002e_sroa_u002e_0_u002e_0_5: u32;
    var out_u002e_upper_u002e_sroa_u002e_0_u002e_0_6: u32;
    var out_u002e_upper_u002e_sroa_u002e_0_u002e_0_7: u32;
    var out_u002e_upper_u002e_sroa_u002e_0_u002e_0_8: u32;
    var out_u002e_upper_u002e_sroa_u002e_0_u002e_0_9: u32;
    var painted_joint_u002e_sroa_u002e_0_u002e_0_: u32;
    var painted_joint_u002e_sroa_u002e_0_u002e_0_1: u32;
    var painted_joint_u002e_sroa_u002e_0_u002e_0_2: u32;
    var painted_joint_u002e_sroa_u002e_0_u002e_0_3: u32;
    var pose_u002e_sroa_u002e_0_u002e_0_: f32;
    var pose_u002e_sroa_u002e_0_u002e_0_1: f32;
    var pose_u002e_sroa_u002e_0_u002e_0_2: f32;
    var pose_u002e_sroa_u002e_0_u002e_0_3: f32;
    var pose_u002e_sroa_u002e_12_u002e_0_: f32;
    var pose_u002e_sroa_u002e_12_u002e_0_1: f32;
    var pose_u002e_sroa_u002e_12_u002e_0_2: f32;
    var pose_u002e_sroa_u002e_12_u002e_0_3: f32;
    var pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_: f32;
    var pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_1: f32;
    var pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_2: f32;
    var pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_3: f32;
    var pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_: f32;
    var pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_1: f32;
    var pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_2: f32;
    var pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_3: f32;
    var pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_: f32;
    var pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_1: f32;
    var pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_2: f32;
    var pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_3: f32;
    var pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_: f32;
    var pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_1: f32;
    var pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_2: f32;
    var pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_3: f32;
    var pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_: f32;
    var pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_1: f32;
    var pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_2: f32;
    var pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_3: f32;
    var pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_: f32;
    var pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_1: f32;
    var pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_2: f32;
    var pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_3: f32;
    var pose_u002e_sroa_u002e_6_u002e_0_: f32;
    var pose_u002e_sroa_u002e_6_u002e_0_1: f32;
    var pose_u002e_sroa_u002e_6_u002e_0_2: f32;
    var pose_u002e_sroa_u002e_6_u002e_0_3: f32;
    var pose_u002e_sroa_u002e_9_u002e_0_: f32;
    var pose_u002e_sroa_u002e_9_u002e_0_1: f32;
    var pose_u002e_sroa_u002e_9_u002e_0_2: f32;
    var pose_u002e_sroa_u002e_9_u002e_0_3: f32;
    var total_u002e_sroa_u002e_0_u002e_0_: f32;
    var total_u002e_sroa_u002e_0_u002e_1_: f32;
    var track_u002e_sroa_u002e_0_u002e_0_: u32;
    var track_u002e_sroa_u002e_0_u002e_0_1: u32;
    var track_u002e_sroa_u002e_0_u002e_0_2: u32;
    var track_u002e_sroa_u002e_0_u002e_0_3: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_1: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_10: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_11: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_2: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_3: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_4: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_5: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_6: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_7: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_8: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_9: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_10: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_11: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_2: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_3: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_4: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_5: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_6: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_7: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_8: u32;
    var upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_9: u32;
    var w_u002e_sroa_u002e_0_u002e_0_: f32;
    var w_u002e_sroa_u002e_0_u002e_0_1: f32;
    var w_u002e_sroa_u002e_0_u002e_0_2: f32;
    var w_u002e_sroa_u002e_0_u002e_0_3: f32;
    var w_u002e_sroa_u002e_0_u002e_0_4: f32;
    var w_u002e_sroa_u002e_0_u002e_0_5: f32;
    var w_u002e_sroa_u002e_0_u002e_0_6: f32;
    var w_u002e_sroa_u002e_0_u002e_0_7: f32;
    var w_u002e_sroa_u002e_0_u002e_0_8: f32;
    var x_u002e_sroa_u002e_0_u002e_0_: f32;
    var x_u002e_sroa_u002e_0_u002e_0_1: f32;
    var x_u002e_sroa_u002e_0_u002e_0_2: f32;
    var x_u002e_sroa_u002e_0_u002e_0_3: f32;
    var x_u002e_sroa_u002e_0_u002e_0_4: f32;
    var x_u002e_sroa_u002e_0_u002e_0_5: f32;
    var x_u002e_sroa_u002e_0_u002e_0_6: f32;
    var x_u002e_sroa_u002e_0_u002e_0_7: f32;
    var x_u002e_sroa_u002e_0_u002e_0_8: f32;
    var y_u002e_sroa_u002e_0_u002e_0_: f32;
    var y_u002e_sroa_u002e_0_u002e_0_1: f32;
    var y_u002e_sroa_u002e_0_u002e_0_2: f32;
    var y_u002e_sroa_u002e_0_u002e_0_3: f32;
    var y_u002e_sroa_u002e_0_u002e_0_4: f32;
    var y_u002e_sroa_u002e_0_u002e_0_5: f32;
    var y_u002e_sroa_u002e_0_u002e_0_6: f32;
    var y_u002e_sroa_u002e_0_u002e_0_7: f32;
    var y_u002e_sroa_u002e_0_u002e_0_8: f32;
    var z_u002e_sroa_u002e_0_u002e_0_: f32;
    var z_u002e_sroa_u002e_0_u002e_0_1: f32;
    var z_u002e_sroa_u002e_0_u002e_0_2: f32;
    var z_u002e_sroa_u002e_0_u002e_0_3: f32;
    var z_u002e_sroa_u002e_0_u002e_0_4: f32;
    var z_u002e_sroa_u002e_0_u002e_0_5: f32;
    var z_u002e_sroa_u002e_0_u002e_0_6: f32;
    var z_u002e_sroa_u002e_0_u002e_0_7: f32;
    var z_u002e_sroa_u002e_0_u002e_0_8: f32;

    if (global_invocation_id.x < (arrayLength((&storage_0_0_)) >> 5u)) {
    } else {
        return;
    }
    let _e8 = (global_invocation_id.x << 5u);
    let _e11 = storage_0_0_[_e8];
    if (_e11 == 0u) {
        return;
    }
    let _e18 = storage_0_0_[(_e8 | 1u)];
    let _e23 = storage_0_0_[(_e8 | 18u)];
    let _e28 = storage_0_0_[(_e8 | 5u)];
    if ((_e28 & 8u) == 0u) {
        let _e37 = storage_0_0_[(_e8 | 2u)];
        let _e42 = storage_0_0_[(_e8 | 3u)];
        let _e47 = storage_0_0_[(_e8 | 4u)];
        let _e51 = storage_0_1_[0u];
        let _e55 = storage_0_1_[1u];
        let _e59 = storage_0_1_[2u];
        let _e63 = storage_0_1_[3u];
        let _e67 = storage_0_1_[4u];
        let _e70 = (_e51 + (_e37 << 2u));
        let _e75 = storage_0_1_[(_e70 + 1u)];
        let _e80 = storage_0_1_[(_e70 + 2u)];
        joint_u002e_sroa_u002e_0_u002e_0_14 = 0u;
        loop {
            let _e84 = joint_u002e_sroa_u002e_0_u002e_0_14;
            let _e88 = (((_e84 + _e18) * 12u) + _e67);
            let _e91 = storage_0_1_[_e88];
            let _e96 = storage_0_1_[(_e88 + 1u)];
            let _e101 = storage_0_1_[(_e88 + 2u)];
            let _e106 = storage_0_1_[(_e88 + 4u)];
            let _e111 = storage_0_1_[(_e88 + 5u)];
            let _e116 = storage_0_1_[(_e88 + 6u)];
            let _e121 = storage_0_1_[(_e88 + 7u)];
            let _e126 = storage_0_1_[(_e88 + 8u)];
            let _e131 = storage_0_1_[(_e88 + 9u)];
            let _e136 = storage_0_1_[(_e88 + 10u)];
            let _e139 = ((_e84 + _e23) * 12u);
            storage_0_2_[_e139] = _e91;
            storage_0_2_[(_e139 | 1u)] = _e96;
            storage_0_2_[(_e139 | 2u)] = _e101;
            storage_0_2_[(_e139 | 3u)] = 0u;
            storage_0_2_[(_e139 + 4u)] = _e106;
            storage_0_2_[(_e139 + 5u)] = _e111;
            storage_0_2_[(_e139 + 6u)] = _e116;
            storage_0_2_[(_e139 + 7u)] = _e121;
            storage_0_2_[(_e139 + 8u)] = _e126;
            storage_0_2_[(_e139 + 9u)] = _e131;
            storage_0_2_[(_e139 + 10u)] = _e136;
            storage_0_2_[(_e139 + 11u)] = 0u;
            let _e189 = (_e84 + 1u);
            if (_e189 == _e11) {
                break;
            } else {
                joint_u002e_sroa_u002e_0_u002e_0_14 = _e189;
                continue;
            }
        }
        let _e192 = bitcast<f32>(_e42);
        let _e193 = bitcast<f32>(_e47);
        let _e199 = (1f - _e193);
        painted_joint_u002e_sroa_u002e_0_u002e_0_3 = 0u;
        loop {
            let _e203 = painted_joint_u002e_sroa_u002e_0_u002e_0_3;
            if (_e75 == 0u) {
            } else {
                track_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                loop {
                    let _e207 = track_u002e_sroa_u002e_0_u002e_0_3;
                    let _e211 = (((_e207 + _e80) * 12u) + _e55);
                    out_u002e_record = _e211;
                    let _e215 = storage_0_1_[_e211];
                    if (_e215 == _e203) {
                        exit_id = 1u;
                        break;
                    } else {
                        let _e218 = (_e207 + 1u);
                        if (_e218 == _e75) {
                            exit_id = 2u;
                            break;
                        } else {
                            track_u002e_sroa_u002e_0_u002e_0_3 = _e218;
                            continue;
                        }
                    }
                }
                let _e226 = out_u002e_record;
                let _e228 = exit_id;
                if (_e228 == 1u) {
                    let _e234 = (((_e203 + _e18) * 12u) + _e67);
                    let _e237 = storage_0_1_[_e234];
                    let _e238 = bitcast<f32>(_e237);
                    let _e243 = storage_0_1_[(_e234 + 1u)];
                    let _e244 = bitcast<f32>(_e243);
                    let _e249 = storage_0_1_[(_e234 + 2u)];
                    let _e250 = bitcast<f32>(_e249);
                    let _e255 = storage_0_1_[(_e234 + 4u)];
                    let _e256 = bitcast<f32>(_e255);
                    let _e261 = storage_0_1_[(_e234 + 5u)];
                    let _e262 = bitcast<f32>(_e261);
                    let _e267 = storage_0_1_[(_e234 + 6u)];
                    let _e268 = bitcast<f32>(_e267);
                    let _e273 = storage_0_1_[(_e234 + 7u)];
                    let _e274 = bitcast<f32>(_e273);
                    let _e279 = storage_0_1_[(_e234 + 8u)];
                    let _e280 = bitcast<f32>(_e279);
                    let _e285 = storage_0_1_[(_e234 + 9u)];
                    let _e286 = bitcast<f32>(_e285);
                    let _e291 = storage_0_1_[(_e234 + 10u)];
                    let _e292 = bitcast<f32>(_e291);
                    let _e297 = storage_0_1_[(_e226 + 10u)];
                    if (_e297 == 0u) {
                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_3 = _e250;
                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_3 = _e244;
                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_3 = _e238;
                    } else {
                        let _e307 = storage_0_1_[(_e226 + 4u)];
                        let _e312 = storage_0_1_[(_e226 + 5u)];
                        let _e317 = storage_0_1_[(_e226 + 1u)];
                        if (_e312 == 0u) {
                            upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_6 = 0u;
                            _6_u002e_lcssa_6 = false;
                        } else {
                            upper_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                            loop {
                                let _e327 = upper_u002e_sroa_u002e_0_u002e_0_3;
                                out_u002e_upper_u002e_sroa_u002e_0_u002e_0_ = _e327;
                                let _e335 = storage_0_1_[(((_e327 + _e307) * 12u) + _e59)];
                                let _e338 = !((bitcast<f32>(_e335) <= _e192));
                                out_u002e_8_ = _e338;
                                if _e338 {
                                    upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_6 = _e327;
                                    _6_u002e_lcssa_6 = _e338;
                                    break;
                                } else {
                                    let _e341 = (_e327 + 1u);
                                    if (_e341 == _e312) {
                                        upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_6 = _e312;
                                        _6_u002e_lcssa_6 = _e338;
                                        break;
                                    } else {
                                        upper_u002e_sroa_u002e_0_u002e_0_3 = _e341;
                                        continue;
                                    }
                                }
                            }
                        }
                        let _e353 = upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_6;
                        let _e355 = _6_u002e_lcssa_6;
                        if (_e312 == 0u) {
                            after_time_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                            before_time_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                        } else {
                            let _e368 = (_e312 + 4294967295u);
                            let _e376 = storage_0_1_[(((min(select((_e353 - 1u), 0u, (_e353 < 1u)), _e368) + _e307) * 12u) + _e59)];
                            let _e385 = storage_0_1_[(((min(_e353, _e368) + _e307) * 12u) + _e59)];
                            after_time_u002e_sroa_u002e_0_u002e_0_2 = bitcast<f32>(_e385);
                            before_time_u002e_sroa_u002e_0_u002e_0_2 = bitcast<f32>(_e376);
                        }
                        let _e390 = after_time_u002e_sroa_u002e_0_u002e_0_2;
                        let _e392 = before_time_u002e_sroa_u002e_0_u002e_0_2;
                        if ((_e312 < 2u) | (_e353 == 0u)) {
                            _29_u002e_sroa_u002e_0_u002e_0_5 = 0u;
                            _29_u002e_sroa_u002e_7_u002e_0_5 = 0u;
                            _29_u002e_sroa_u002e_12_u002e_0_5 = 0f;
                        } else {
                            if _e355 {
                                let _e404 = (_e390 - _e392);
                                if (_e404 > 0.000001f) {
                                    alpha_u002e_sroa_u002e_0_u002e_0_5 = clamp(((_e192 - _e392) / _e404), 0f, 1f);
                                } else {
                                    alpha_u002e_sroa_u002e_0_u002e_0_5 = 0f;
                                }
                                let _e416 = alpha_u002e_sroa_u002e_0_u002e_0_5;
                                _29_u002e_sroa_u002e_0_u002e_0_5 = (_e353 + 4294967295u);
                                _29_u002e_sroa_u002e_7_u002e_0_5 = _e353;
                                _29_u002e_sroa_u002e_12_u002e_0_5 = _e416;
                            } else {
                                let _e423 = (_e312 + 4294967295u);
                                _29_u002e_sroa_u002e_0_u002e_0_5 = _e423;
                                _29_u002e_sroa_u002e_7_u002e_0_5 = _e423;
                                _29_u002e_sroa_u002e_12_u002e_0_5 = 0f;
                            }
                        }
                        let _e429 = _29_u002e_sroa_u002e_0_u002e_0_5;
                        let _e431 = _29_u002e_sroa_u002e_7_u002e_0_5;
                        let _e433 = _29_u002e_sroa_u002e_12_u002e_0_5;
                        let _e437 = (((_e429 + _e307) * 12u) + _e59);
                        let _e442 = storage_0_1_[(_e437 + 1u)];
                        let _e443 = bitcast<f32>(_e442);
                        let _e448 = storage_0_1_[(_e437 + 2u)];
                        let _e449 = bitcast<f32>(_e448);
                        let _e454 = storage_0_1_[(_e437 + 3u)];
                        let _e455 = bitcast<f32>(_e454);
                        if ((_e317 == 1u) | (_e429 == _e431)) {
                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_3 = _e455;
                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_3 = _e449;
                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_3 = _e443;
                        } else {
                            let _e466 = (((_e431 + _e307) * 12u) + _e59);
                            let _e471 = storage_0_1_[(_e466 + 1u)];
                            let _e472 = bitcast<f32>(_e471);
                            let _e477 = storage_0_1_[(_e466 + 2u)];
                            let _e478 = bitcast<f32>(_e477);
                            let _e483 = storage_0_1_[(_e466 + 3u)];
                            let _e484 = bitcast<f32>(_e483);
                            switch _e317 {
                                case 2u: {
                                    let _e487 = storage_0_1_[_e466];
                                    let _e491 = storage_0_1_[_e437];
                                    let _e493 = (bitcast<f32>(_e487) - bitcast<f32>(_e491));
                                    if !((_e493 <= 0.000001f)) {
                                        let _e501 = storage_0_1_[(_e437 + 8u)];
                                        let _e507 = storage_0_1_[(_e466 + 4u)];
                                        let _e509 = (_e433 * _e433);
                                        let _e510 = (_e433 * _e509);
                                        let _e514 = (_e509 * 3f);
                                        let _e517 = (((_e510 * 2f) - _e514) + 1f);
                                        let _e522 = (_e433 + (_e510 - (_e509 * 2f)));
                                        let _e528 = (_e514 - (_e510 * 2f));
                                        let _e531 = (_e510 - _e509);
                                        let _e539 = storage_0_1_[(_e437 + 9u)];
                                        let _e545 = storage_0_1_[(_e466 + 5u)];
                                        let _e560 = storage_0_1_[(_e437 + 10u)];
                                        let _e566 = storage_0_1_[(_e466 + 6u)];
                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_3 = ((_e493 * (_e531 * bitcast<f32>(_e566))) + ((_e528 * _e484) + ((_e517 * _e455) + (_e493 * (_e522 * bitcast<f32>(_e560))))));
                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_3 = ((_e493 * (_e531 * bitcast<f32>(_e545))) + ((_e528 * _e478) + ((_e517 * _e449) + (_e493 * (_e522 * bitcast<f32>(_e539))))));
                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_3 = ((_e493 * (_e531 * bitcast<f32>(_e507))) + ((_e528 * _e472) + ((_e517 * _e443) + (_e493 * (_e522 * bitcast<f32>(_e501))))));
                                    } else {
                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_3 = _e455;
                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_3 = _e449;
                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_3 = _e443;
                                    }
                                }
                                case 0u: {
                                    pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_3 = ((_e433 * (_e484 - _e455)) + _e455);
                                    pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_3 = ((_e433 * (_e478 - _e449)) + _e449);
                                    pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_3 = ((_e433 * (_e472 - _e443)) + _e443);
                                }
                                default: {
                                    pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_3 = ((_e433 * (_e484 - _e455)) + _e455);
                                    pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_3 = ((_e433 * (_e478 - _e449)) + _e449);
                                    pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_3 = ((_e433 * (_e472 - _e443)) + _e443);
                                }
                            }
                        }
                    }
                    let _e608 = pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_3;
                    let _e610 = pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_3;
                    let _e612 = pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_3;
                    let _e617 = storage_0_1_[(_e226 + 11u)];
                    if ((_e617 & 1u) == 0u) {
                        pose_u002e_sroa_u002e_12_u002e_0_3 = _e274;
                        pose_u002e_sroa_u002e_9_u002e_0_3 = _e268;
                        pose_u002e_sroa_u002e_6_u002e_0_3 = _e262;
                        pose_u002e_sroa_u002e_0_u002e_0_3 = _e256;
                    } else {
                        let _e630 = storage_0_1_[(_e226 + 6u)];
                        let _e635 = storage_0_1_[(_e226 + 7u)];
                        let _e640 = storage_0_1_[(_e226 + 2u)];
                        if (_e635 == 0u) {
                            upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_2 = 0u;
                            _6_u002e_lcssa_2 = false;
                        } else {
                            upper_u002e_sroa_u002e_0_u002e_0_8 = 0u;
                            loop {
                                let _e650 = upper_u002e_sroa_u002e_0_u002e_0_8;
                                out_u002e_upper_u002e_sroa_u002e_0_u002e_0_1 = _e650;
                                let _e658 = storage_0_1_[(((_e650 + _e630) << 4u) + _e63)];
                                let _e661 = !((bitcast<f32>(_e658) <= _e192));
                                out_u002e_8_1 = _e661;
                                if _e661 {
                                    upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_2 = _e650;
                                    _6_u002e_lcssa_2 = _e661;
                                    break;
                                } else {
                                    let _e664 = (_e650 + 1u);
                                    if (_e664 == _e635) {
                                        upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_2 = _e635;
                                        _6_u002e_lcssa_2 = _e661;
                                        break;
                                    } else {
                                        upper_u002e_sroa_u002e_0_u002e_0_8 = _e664;
                                        continue;
                                    }
                                }
                            }
                        }
                        let _e680 = upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_2;
                        let _e682 = _6_u002e_lcssa_2;
                        if (_e635 == 0u) {
                            after_time_u002e_sroa_u002e_0_u002e_0_7 = 0f;
                            before_time_u002e_sroa_u002e_0_u002e_0_7 = 0f;
                        } else {
                            let _e695 = (_e635 + 4294967295u);
                            let _e703 = storage_0_1_[(((min(select((_e680 - 1u), 0u, (_e680 < 1u)), _e695) + _e630) << 4u) + _e63)];
                            let _e712 = storage_0_1_[(((min(_e680, _e695) + _e630) << 4u) + _e63)];
                            after_time_u002e_sroa_u002e_0_u002e_0_7 = bitcast<f32>(_e712);
                            before_time_u002e_sroa_u002e_0_u002e_0_7 = bitcast<f32>(_e703);
                        }
                        let _e717 = after_time_u002e_sroa_u002e_0_u002e_0_7;
                        let _e719 = before_time_u002e_sroa_u002e_0_u002e_0_7;
                        if ((_e635 < 2u) | (_e680 == 0u)) {
                            _29_u002e_sroa_u002e_0_u002e_0_10 = 0u;
                            _29_u002e_sroa_u002e_7_u002e_0_10 = 0u;
                            _29_u002e_sroa_u002e_12_u002e_0_10 = 0f;
                        } else {
                            if _e682 {
                                let _e731 = (_e717 - _e719);
                                if (_e731 > 0.000001f) {
                                    alpha_u002e_sroa_u002e_0_u002e_0_10 = clamp(((_e192 - _e719) / _e731), 0f, 1f);
                                } else {
                                    alpha_u002e_sroa_u002e_0_u002e_0_10 = 0f;
                                }
                                let _e743 = alpha_u002e_sroa_u002e_0_u002e_0_10;
                                _29_u002e_sroa_u002e_0_u002e_0_10 = (_e680 + 4294967295u);
                                _29_u002e_sroa_u002e_7_u002e_0_10 = _e680;
                                _29_u002e_sroa_u002e_12_u002e_0_10 = _e743;
                            } else {
                                let _e750 = (_e635 + 4294967295u);
                                _29_u002e_sroa_u002e_0_u002e_0_10 = _e750;
                                _29_u002e_sroa_u002e_7_u002e_0_10 = _e750;
                                _29_u002e_sroa_u002e_12_u002e_0_10 = 0f;
                            }
                        }
                        let _e756 = _29_u002e_sroa_u002e_0_u002e_0_10;
                        let _e758 = _29_u002e_sroa_u002e_7_u002e_0_10;
                        let _e760 = _29_u002e_sroa_u002e_12_u002e_0_10;
                        let _e764 = (((_e756 + _e630) << 4u) + _e63);
                        let _e769 = storage_0_1_[(_e764 + 1u)];
                        let _e770 = bitcast<f32>(_e769);
                        let _e775 = storage_0_1_[(_e764 + 2u)];
                        let _e776 = bitcast<f32>(_e775);
                        let _e781 = storage_0_1_[(_e764 + 3u)];
                        let _e782 = bitcast<f32>(_e781);
                        let _e787 = storage_0_1_[(_e764 + 4u)];
                        let _e788 = bitcast<f32>(_e787);
                        if ((_e640 == 1u) | (_e756 == _e758)) {
                            pose_u002e_sroa_u002e_12_u002e_0_3 = _e788;
                            pose_u002e_sroa_u002e_9_u002e_0_3 = _e782;
                            pose_u002e_sroa_u002e_6_u002e_0_3 = _e776;
                            pose_u002e_sroa_u002e_0_u002e_0_3 = _e770;
                        } else {
                            let _e800 = (((_e758 + _e630) << 4u) + _e63);
                            let _e805 = storage_0_1_[(_e800 + 1u)];
                            let _e806 = bitcast<f32>(_e805);
                            let _e811 = storage_0_1_[(_e800 + 2u)];
                            let _e812 = bitcast<f32>(_e811);
                            let _e817 = storage_0_1_[(_e800 + 3u)];
                            let _e818 = bitcast<f32>(_e817);
                            let _e823 = storage_0_1_[(_e800 + 4u)];
                            let _e824 = bitcast<f32>(_e823);
                            switch _e640 {
                                case 2u: {
                                    let _e827 = storage_0_1_[_e800];
                                    let _e831 = storage_0_1_[_e764];
                                    let _e833 = (bitcast<f32>(_e827) - bitcast<f32>(_e831));
                                    if !((_e833 <= 0.000001f)) {
                                        let _e841 = storage_0_1_[(_e764 + 9u)];
                                        let _e847 = storage_0_1_[(_e764 + 10u)];
                                        let _e853 = storage_0_1_[(_e764 + 11u)];
                                        let _e859 = storage_0_1_[(_e764 + 12u)];
                                        let _e865 = storage_0_1_[(_e800 + 5u)];
                                        let _e871 = storage_0_1_[(_e800 + 6u)];
                                        let _e877 = storage_0_1_[(_e800 + 7u)];
                                        let _e883 = storage_0_1_[(_e800 + 8u)];
                                        let _e885 = (_e760 * _e760);
                                        let _e886 = (_e760 * _e885);
                                        let _e890 = (_e885 * 3f);
                                        let _e893 = (((_e886 * 2f) - _e890) + 1f);
                                        let _e898 = (_e760 + (_e886 - (_e885 * 2f)));
                                        let _e904 = (_e890 - (_e886 * 2f));
                                        let _e907 = (_e886 - _e885);
                                        let _e910 = (((_e904 * _e806) + ((_e893 * _e770) + (_e833 * (_e898 * bitcast<f32>(_e841))))) + (_e833 * (_e907 * bitcast<f32>(_e865))));
                                        let _e919 = (((_e904 * _e812) + ((_e893 * _e776) + (_e833 * (_e898 * bitcast<f32>(_e847))))) + (_e833 * (_e907 * bitcast<f32>(_e871))));
                                        let _e928 = (((_e904 * _e818) + ((_e893 * _e782) + (_e833 * (_e898 * bitcast<f32>(_e853))))) + (_e833 * (_e907 * bitcast<f32>(_e877))));
                                        let _e937 = (((_e904 * _e824) + ((_e893 * _e788) + (_e833 * (_e898 * bitcast<f32>(_e859))))) + (_e833 * (_e907 * bitcast<f32>(_e883))));
                                        let _e944 = ((((_e910 * _e910) + (_e919 * _e919)) + (_e928 * _e928)) + (_e937 * _e937));
                                        let _e945 = abs(_e944);
                                        let _e947 = opaque_zero;
                                        let _e950 = bitcast<f32>((_e947 ^ 2139095040u));
                                        if ((_e944 > 0.000000000001f) & ((_e945 < _e950) | (_e945 > _e950))) {
                                            let _e959 = (1f / sqrt(_e944));
                                            pose_u002e_sroa_u002e_12_u002e_0_3 = (_e937 * _e959);
                                            pose_u002e_sroa_u002e_9_u002e_0_3 = (_e928 * _e959);
                                            pose_u002e_sroa_u002e_6_u002e_0_3 = (_e919 * _e959);
                                            pose_u002e_sroa_u002e_0_u002e_0_3 = (_e910 * _e959);
                                        } else {
                                            let _e974 = ((((_e770 * _e806) + (_e776 * _e812)) + (_e782 * _e818)) + (_e788 * _e824));
                                            if (_e974 < 0f) {
                                                ew_u002e_sroa_u002e_0_u002e_0_3 = -(_e824);
                                                ez_u002e_sroa_u002e_0_u002e_0_3 = -(_e818);
                                                ey_u002e_sroa_u002e_0_u002e_0_3 = -(_e812);
                                                ex_u002e_sroa_u002e_0_u002e_0_3 = -(_e806);
                                                dot_u002e_sroa_u002e_0_u002e_0_3 = -(_e974);
                                            } else {
                                                ew_u002e_sroa_u002e_0_u002e_0_3 = _e824;
                                                ez_u002e_sroa_u002e_0_u002e_0_3 = _e818;
                                                ey_u002e_sroa_u002e_0_u002e_0_3 = _e812;
                                                ex_u002e_sroa_u002e_0_u002e_0_3 = _e806;
                                                dot_u002e_sroa_u002e_0_u002e_0_3 = _e974;
                                            }
                                            let _e993 = ew_u002e_sroa_u002e_0_u002e_0_3;
                                            let _e995 = ez_u002e_sroa_u002e_0_u002e_0_3;
                                            let _e997 = ey_u002e_sroa_u002e_0_u002e_0_3;
                                            let _e999 = ex_u002e_sroa_u002e_0_u002e_0_3;
                                            let _e1001 = dot_u002e_sroa_u002e_0_u002e_0_3;
                                            if (_e1001 > 0.9999999f) {
                                                let _e1005 = (1f - _e760);
                                                let _e1008 = ((_e1005 * _e770) + (_e760 * _e999));
                                                let _e1011 = ((_e1005 * _e776) + (_e760 * _e997));
                                                let _e1014 = ((_e1005 * _e782) + (_e760 * _e995));
                                                let _e1017 = ((_e1005 * _e788) + (_e760 * _e993));
                                                let _e1027 = (1f / sqrt(((_e1017 * _e1017) + ((_e1014 * _e1014) + ((_e1011 * _e1011) + (_e1008 * _e1008))))));
                                                pose_u002e_sroa_u002e_12_u002e_0_3 = (_e1017 * _e1027);
                                                pose_u002e_sroa_u002e_9_u002e_0_3 = (_e1014 * _e1027);
                                                pose_u002e_sroa_u002e_6_u002e_0_3 = (_e1011 * _e1027);
                                                pose_u002e_sroa_u002e_0_u002e_0_3 = (_e1008 * _e1027);
                                            } else {
                                                let _e1039 = abs(_e1001);
                                                let _e1041 = (1f - _e1039);
                                                let _e1069 = (sqrt(select(_e1041, 0f, (_e1041 < 0f))) * ((_e1039 * ((_e1039 * ((_e1039 * ((_e1039 * ((_e1039 * ((_e1039 * (0.00667009f - (_e1039 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                                                let _e1072 = select(_e1069, (3.1415927f - _e1069), !((_e1001 >= 0f)));
                                                let _e1076 = sin(((1f - _e760) * _e1072));
                                                let _e1078 = sin((_e760 * _e1072));
                                                let _e1081 = (1f / sin(_e1072));
                                                pose_u002e_sroa_u002e_12_u002e_0_3 = (((_e1076 * _e788) + (_e993 * _e1078)) * _e1081);
                                                pose_u002e_sroa_u002e_9_u002e_0_3 = (((_e1076 * _e782) + (_e995 * _e1078)) * _e1081);
                                                pose_u002e_sroa_u002e_6_u002e_0_3 = (((_e1076 * _e776) + (_e997 * _e1078)) * _e1081);
                                                pose_u002e_sroa_u002e_0_u002e_0_3 = (((_e1076 * _e770) + (_e999 * _e1078)) * _e1081);
                                            }
                                        }
                                    } else {
                                        pose_u002e_sroa_u002e_12_u002e_0_3 = _e788;
                                        pose_u002e_sroa_u002e_9_u002e_0_3 = _e782;
                                        pose_u002e_sroa_u002e_6_u002e_0_3 = _e776;
                                        pose_u002e_sroa_u002e_0_u002e_0_3 = _e770;
                                    }
                                }
                                case 0u: {
                                    let _e1112 = ((((_e770 * _e806) + (_e776 * _e812)) + (_e782 * _e818)) + (_e788 * _e824));
                                    if (_e1112 < 0f) {
                                        ew_u002e_sroa_u002e_0_u002e_0_18 = -(_e824);
                                        ez_u002e_sroa_u002e_0_u002e_0_18 = -(_e818);
                                        ey_u002e_sroa_u002e_0_u002e_0_18 = -(_e812);
                                        ex_u002e_sroa_u002e_0_u002e_0_18 = -(_e806);
                                        dot_u002e_sroa_u002e_0_u002e_0_18 = -(_e1112);
                                    } else {
                                        ew_u002e_sroa_u002e_0_u002e_0_18 = _e824;
                                        ez_u002e_sroa_u002e_0_u002e_0_18 = _e818;
                                        ey_u002e_sroa_u002e_0_u002e_0_18 = _e812;
                                        ex_u002e_sroa_u002e_0_u002e_0_18 = _e806;
                                        dot_u002e_sroa_u002e_0_u002e_0_18 = _e1112;
                                    }
                                    let _e1131 = ew_u002e_sroa_u002e_0_u002e_0_18;
                                    let _e1133 = ez_u002e_sroa_u002e_0_u002e_0_18;
                                    let _e1135 = ey_u002e_sroa_u002e_0_u002e_0_18;
                                    let _e1137 = ex_u002e_sroa_u002e_0_u002e_0_18;
                                    let _e1139 = dot_u002e_sroa_u002e_0_u002e_0_18;
                                    if (_e1139 > 0.9999999f) {
                                        let _e1143 = (1f - _e760);
                                        let _e1146 = ((_e1143 * _e770) + (_e760 * _e1137));
                                        let _e1149 = ((_e1143 * _e776) + (_e760 * _e1135));
                                        let _e1152 = ((_e1143 * _e782) + (_e760 * _e1133));
                                        let _e1155 = ((_e1143 * _e788) + (_e760 * _e1131));
                                        let _e1165 = (1f / sqrt(((_e1155 * _e1155) + ((_e1152 * _e1152) + ((_e1149 * _e1149) + (_e1146 * _e1146))))));
                                        pose_u002e_sroa_u002e_12_u002e_0_3 = (_e1155 * _e1165);
                                        pose_u002e_sroa_u002e_9_u002e_0_3 = (_e1152 * _e1165);
                                        pose_u002e_sroa_u002e_6_u002e_0_3 = (_e1149 * _e1165);
                                        pose_u002e_sroa_u002e_0_u002e_0_3 = (_e1146 * _e1165);
                                    } else {
                                        let _e1177 = abs(_e1139);
                                        let _e1179 = (1f - _e1177);
                                        let _e1207 = (sqrt(select(_e1179, 0f, (_e1179 < 0f))) * ((_e1177 * ((_e1177 * ((_e1177 * ((_e1177 * ((_e1177 * ((_e1177 * (0.00667009f - (_e1177 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                                        let _e1210 = select(_e1207, (3.1415927f - _e1207), !((_e1139 >= 0f)));
                                        let _e1214 = sin(((1f - _e760) * _e1210));
                                        let _e1216 = sin((_e760 * _e1210));
                                        let _e1219 = (1f / sin(_e1210));
                                        pose_u002e_sroa_u002e_12_u002e_0_3 = (((_e1214 * _e788) + (_e1131 * _e1216)) * _e1219);
                                        pose_u002e_sroa_u002e_9_u002e_0_3 = (((_e1214 * _e782) + (_e1133 * _e1216)) * _e1219);
                                        pose_u002e_sroa_u002e_6_u002e_0_3 = (((_e1214 * _e776) + (_e1135 * _e1216)) * _e1219);
                                        pose_u002e_sroa_u002e_0_u002e_0_3 = (((_e1214 * _e770) + (_e1137 * _e1216)) * _e1219);
                                    }
                                }
                                default: {
                                    let _e1246 = ((((_e770 * _e806) + (_e776 * _e812)) + (_e782 * _e818)) + (_e788 * _e824));
                                    if (_e1246 < 0f) {
                                        ew_u002e_sroa_u002e_0_u002e_0_17 = -(_e824);
                                        ez_u002e_sroa_u002e_0_u002e_0_17 = -(_e818);
                                        ey_u002e_sroa_u002e_0_u002e_0_17 = -(_e812);
                                        ex_u002e_sroa_u002e_0_u002e_0_17 = -(_e806);
                                        dot_u002e_sroa_u002e_0_u002e_0_17 = -(_e1246);
                                    } else {
                                        ew_u002e_sroa_u002e_0_u002e_0_17 = _e824;
                                        ez_u002e_sroa_u002e_0_u002e_0_17 = _e818;
                                        ey_u002e_sroa_u002e_0_u002e_0_17 = _e812;
                                        ex_u002e_sroa_u002e_0_u002e_0_17 = _e806;
                                        dot_u002e_sroa_u002e_0_u002e_0_17 = _e1246;
                                    }
                                    let _e1265 = ew_u002e_sroa_u002e_0_u002e_0_17;
                                    let _e1267 = ez_u002e_sroa_u002e_0_u002e_0_17;
                                    let _e1269 = ey_u002e_sroa_u002e_0_u002e_0_17;
                                    let _e1271 = ex_u002e_sroa_u002e_0_u002e_0_17;
                                    let _e1273 = dot_u002e_sroa_u002e_0_u002e_0_17;
                                    if (_e1273 > 0.9999999f) {
                                        let _e1277 = (1f - _e760);
                                        let _e1280 = ((_e1277 * _e770) + (_e760 * _e1271));
                                        let _e1283 = ((_e1277 * _e776) + (_e760 * _e1269));
                                        let _e1286 = ((_e1277 * _e782) + (_e760 * _e1267));
                                        let _e1289 = ((_e1277 * _e788) + (_e760 * _e1265));
                                        let _e1299 = (1f / sqrt(((_e1289 * _e1289) + ((_e1286 * _e1286) + ((_e1283 * _e1283) + (_e1280 * _e1280))))));
                                        pose_u002e_sroa_u002e_12_u002e_0_3 = (_e1289 * _e1299);
                                        pose_u002e_sroa_u002e_9_u002e_0_3 = (_e1286 * _e1299);
                                        pose_u002e_sroa_u002e_6_u002e_0_3 = (_e1283 * _e1299);
                                        pose_u002e_sroa_u002e_0_u002e_0_3 = (_e1280 * _e1299);
                                    } else {
                                        let _e1311 = abs(_e1273);
                                        let _e1313 = (1f - _e1311);
                                        let _e1341 = (sqrt(select(_e1313, 0f, (_e1313 < 0f))) * ((_e1311 * ((_e1311 * ((_e1311 * ((_e1311 * ((_e1311 * ((_e1311 * (0.00667009f - (_e1311 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                                        let _e1344 = select(_e1341, (3.1415927f - _e1341), !((_e1273 >= 0f)));
                                        let _e1348 = sin(((1f - _e760) * _e1344));
                                        let _e1350 = sin((_e760 * _e1344));
                                        let _e1353 = (1f / sin(_e1344));
                                        pose_u002e_sroa_u002e_12_u002e_0_3 = (((_e1348 * _e788) + (_e1265 * _e1350)) * _e1353);
                                        pose_u002e_sroa_u002e_9_u002e_0_3 = (((_e1348 * _e782) + (_e1267 * _e1350)) * _e1353);
                                        pose_u002e_sroa_u002e_6_u002e_0_3 = (((_e1348 * _e776) + (_e1269 * _e1350)) * _e1353);
                                        pose_u002e_sroa_u002e_0_u002e_0_3 = (((_e1348 * _e770) + (_e1271 * _e1350)) * _e1353);
                                    }
                                }
                            }
                        }
                    }
                    let _e1375 = pose_u002e_sroa_u002e_12_u002e_0_3;
                    let _e1377 = pose_u002e_sroa_u002e_9_u002e_0_3;
                    let _e1379 = pose_u002e_sroa_u002e_6_u002e_0_3;
                    let _e1381 = pose_u002e_sroa_u002e_0_u002e_0_3;
                    if ((_e617 & 2u) == 0u) {
                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_3 = _e280;
                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_3 = _e286;
                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_3 = _e292;
                    } else {
                        let _e1393 = storage_0_1_[(_e226 + 8u)];
                        let _e1398 = storage_0_1_[(_e226 + 9u)];
                        let _e1403 = storage_0_1_[(_e226 + 3u)];
                        if (_e1398 == 0u) {
                            upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_11 = 0u;
                            _6_u002e_lcssa_11 = false;
                        } else {
                            upper_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                            loop {
                                let _e1413 = upper_u002e_sroa_u002e_0_u002e_0_2;
                                out_u002e_upper_u002e_sroa_u002e_0_u002e_0_2 = _e1413;
                                let _e1421 = storage_0_1_[(((_e1413 + _e1393) * 12u) + _e59)];
                                let _e1424 = !((bitcast<f32>(_e1421) <= _e192));
                                out_u002e_8_2 = _e1424;
                                if _e1424 {
                                    upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_11 = _e1413;
                                    _6_u002e_lcssa_11 = _e1424;
                                    break;
                                } else {
                                    let _e1427 = (_e1413 + 1u);
                                    if (_e1427 == _e1398) {
                                        upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_11 = _e1398;
                                        _6_u002e_lcssa_11 = _e1424;
                                        break;
                                    } else {
                                        upper_u002e_sroa_u002e_0_u002e_0_2 = _e1427;
                                        continue;
                                    }
                                }
                            }
                        }
                        let _e1447 = upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_11;
                        let _e1449 = _6_u002e_lcssa_11;
                        if (_e1398 == 0u) {
                            after_time_u002e_sroa_u002e_0_u002e_0_11 = 0f;
                            before_time_u002e_sroa_u002e_0_u002e_0_11 = 0f;
                        } else {
                            let _e1462 = (_e1398 + 4294967295u);
                            let _e1470 = storage_0_1_[(((min(select((_e1447 - 1u), 0u, (_e1447 < 1u)), _e1462) + _e1393) * 12u) + _e59)];
                            let _e1479 = storage_0_1_[(((min(_e1447, _e1462) + _e1393) * 12u) + _e59)];
                            after_time_u002e_sroa_u002e_0_u002e_0_11 = bitcast<f32>(_e1479);
                            before_time_u002e_sroa_u002e_0_u002e_0_11 = bitcast<f32>(_e1470);
                        }
                        let _e1484 = after_time_u002e_sroa_u002e_0_u002e_0_11;
                        let _e1486 = before_time_u002e_sroa_u002e_0_u002e_0_11;
                        if ((_e1398 < 2u) | (_e1447 == 0u)) {
                            _29_u002e_sroa_u002e_0_u002e_0_6 = 0u;
                            _29_u002e_sroa_u002e_7_u002e_0_6 = 0u;
                            _29_u002e_sroa_u002e_12_u002e_0_6 = 0f;
                        } else {
                            if _e1449 {
                                let _e1498 = (_e1484 - _e1486);
                                if (_e1498 > 0.000001f) {
                                    alpha_u002e_sroa_u002e_0_u002e_0_6 = clamp(((_e192 - _e1486) / _e1498), 0f, 1f);
                                } else {
                                    alpha_u002e_sroa_u002e_0_u002e_0_6 = 0f;
                                }
                                let _e1510 = alpha_u002e_sroa_u002e_0_u002e_0_6;
                                _29_u002e_sroa_u002e_0_u002e_0_6 = (_e1447 + 4294967295u);
                                _29_u002e_sroa_u002e_7_u002e_0_6 = _e1447;
                                _29_u002e_sroa_u002e_12_u002e_0_6 = _e1510;
                            } else {
                                let _e1517 = (_e1398 + 4294967295u);
                                _29_u002e_sroa_u002e_0_u002e_0_6 = _e1517;
                                _29_u002e_sroa_u002e_7_u002e_0_6 = _e1517;
                                _29_u002e_sroa_u002e_12_u002e_0_6 = 0f;
                            }
                        }
                        let _e1523 = _29_u002e_sroa_u002e_0_u002e_0_6;
                        let _e1525 = _29_u002e_sroa_u002e_7_u002e_0_6;
                        let _e1527 = _29_u002e_sroa_u002e_12_u002e_0_6;
                        let _e1531 = (((_e1523 + _e1393) * 12u) + _e59);
                        let _e1536 = storage_0_1_[(_e1531 + 1u)];
                        let _e1537 = bitcast<f32>(_e1536);
                        let _e1542 = storage_0_1_[(_e1531 + 2u)];
                        let _e1543 = bitcast<f32>(_e1542);
                        let _e1548 = storage_0_1_[(_e1531 + 3u)];
                        let _e1549 = bitcast<f32>(_e1548);
                        if ((_e1403 == 1u) | (_e1523 == _e1525)) {
                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_3 = _e1537;
                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_3 = _e1543;
                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_3 = _e1549;
                        } else {
                            let _e1560 = (((_e1525 + _e1393) * 12u) + _e59);
                            let _e1565 = storage_0_1_[(_e1560 + 1u)];
                            let _e1566 = bitcast<f32>(_e1565);
                            let _e1571 = storage_0_1_[(_e1560 + 2u)];
                            let _e1572 = bitcast<f32>(_e1571);
                            let _e1577 = storage_0_1_[(_e1560 + 3u)];
                            let _e1578 = bitcast<f32>(_e1577);
                            switch _e1403 {
                                case 2u: {
                                    let _e1581 = storage_0_1_[_e1560];
                                    let _e1585 = storage_0_1_[_e1531];
                                    let _e1587 = (bitcast<f32>(_e1581) - bitcast<f32>(_e1585));
                                    if !((_e1587 <= 0.000001f)) {
                                        let _e1595 = storage_0_1_[(_e1531 + 8u)];
                                        let _e1601 = storage_0_1_[(_e1560 + 4u)];
                                        let _e1603 = (_e1527 * _e1527);
                                        let _e1604 = (_e1527 * _e1603);
                                        let _e1608 = (_e1603 * 3f);
                                        let _e1611 = (((_e1604 * 2f) - _e1608) + 1f);
                                        let _e1616 = (_e1527 + (_e1604 - (_e1603 * 2f)));
                                        let _e1622 = (_e1608 - (_e1604 * 2f));
                                        let _e1625 = (_e1604 - _e1603);
                                        let _e1633 = storage_0_1_[(_e1531 + 9u)];
                                        let _e1639 = storage_0_1_[(_e1560 + 5u)];
                                        let _e1654 = storage_0_1_[(_e1531 + 10u)];
                                        let _e1660 = storage_0_1_[(_e1560 + 6u)];
                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_3 = ((_e1587 * (_e1625 * bitcast<f32>(_e1601))) + ((_e1622 * _e1566) + ((_e1611 * _e1537) + (_e1587 * (_e1616 * bitcast<f32>(_e1595))))));
                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_3 = ((_e1587 * (_e1625 * bitcast<f32>(_e1639))) + ((_e1622 * _e1572) + ((_e1611 * _e1543) + (_e1587 * (_e1616 * bitcast<f32>(_e1633))))));
                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_3 = ((_e1587 * (_e1625 * bitcast<f32>(_e1660))) + ((_e1622 * _e1578) + ((_e1611 * _e1549) + (_e1587 * (_e1616 * bitcast<f32>(_e1654))))));
                                    } else {
                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_3 = _e1537;
                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_3 = _e1543;
                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_3 = _e1549;
                                    }
                                }
                                case 0u: {
                                    pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_3 = ((_e1527 * (_e1566 - _e1537)) + _e1537);
                                    pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_3 = ((_e1527 * (_e1572 - _e1543)) + _e1543);
                                    pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_3 = ((_e1527 * (_e1578 - _e1549)) + _e1549);
                                }
                                default: {
                                    pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_3 = ((_e1527 * (_e1566 - _e1537)) + _e1537);
                                    pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_3 = ((_e1527 * (_e1572 - _e1543)) + _e1543);
                                    pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_3 = ((_e1527 * (_e1578 - _e1549)) + _e1549);
                                }
                            }
                        }
                    }
                    let _e1702 = pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_3;
                    let _e1704 = pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_3;
                    let _e1706 = pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_3;
                    let _e1709 = ((_e203 + _e23) * 12u);
                    let _e1725 = ((_e1375 * _e274) + ((_e1377 * _e268) + ((_e1379 * _e262) + (_e1381 * _e256))));
                    if (_e1725 < 0f) {
                        ew_u002e_sroa_u002e_0_u002e_0_8 = -(_e1375);
                        ez_u002e_sroa_u002e_0_u002e_0_8 = -(_e1377);
                        ey_u002e_sroa_u002e_0_u002e_0_8 = -(_e1379);
                        ex_u002e_sroa_u002e_0_u002e_0_8 = -(_e1381);
                        dot_u002e_sroa_u002e_0_u002e_0_8 = -(_e1725);
                    } else {
                        ew_u002e_sroa_u002e_0_u002e_0_8 = _e1375;
                        ez_u002e_sroa_u002e_0_u002e_0_8 = _e1377;
                        ey_u002e_sroa_u002e_0_u002e_0_8 = _e1379;
                        ex_u002e_sroa_u002e_0_u002e_0_8 = _e1381;
                        dot_u002e_sroa_u002e_0_u002e_0_8 = _e1725;
                    }
                    let _e1744 = ew_u002e_sroa_u002e_0_u002e_0_8;
                    let _e1746 = ez_u002e_sroa_u002e_0_u002e_0_8;
                    let _e1748 = ey_u002e_sroa_u002e_0_u002e_0_8;
                    let _e1750 = ex_u002e_sroa_u002e_0_u002e_0_8;
                    let _e1752 = dot_u002e_sroa_u002e_0_u002e_0_8;
                    if (_e1752 > 0.9999999f) {
                        let _e1757 = ((_e199 * _e256) + (_e1750 * _e193));
                        let _e1760 = ((_e199 * _e262) + (_e1748 * _e193));
                        let _e1763 = ((_e199 * _e268) + (_e1746 * _e193));
                        let _e1766 = ((_e199 * _e274) + (_e1744 * _e193));
                        let _e1776 = (1f / sqrt(((_e1766 * _e1766) + ((_e1763 * _e1763) + ((_e1760 * _e1760) + (_e1757 * _e1757))))));
                        w_u002e_sroa_u002e_0_u002e_0_4 = (_e1766 * _e1776);
                        z_u002e_sroa_u002e_0_u002e_0_4 = (_e1763 * _e1776);
                        y_u002e_sroa_u002e_0_u002e_0_4 = (_e1760 * _e1776);
                        x_u002e_sroa_u002e_0_u002e_0_4 = (_e1757 * _e1776);
                    } else {
                        let _e1788 = abs(_e1752);
                        let _e1790 = (1f - _e1788);
                        let _e1818 = (sqrt(select(_e1790, 0f, (_e1790 < 0f))) * ((_e1788 * ((_e1788 * ((_e1788 * ((_e1788 * ((_e1788 * ((_e1788 * (0.00667009f - (_e1788 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                        let _e1821 = select(_e1818, (3.1415927f - _e1818), !((_e1752 >= 0f)));
                        let _e1823 = sin(((1f - _e193) * _e1821));
                        let _e1825 = sin((_e1821 * _e193));
                        let _e1828 = (1f / sin(_e1821));
                        w_u002e_sroa_u002e_0_u002e_0_4 = (((_e1823 * _e274) + (_e1744 * _e1825)) * _e1828);
                        z_u002e_sroa_u002e_0_u002e_0_4 = (((_e1823 * _e268) + (_e1746 * _e1825)) * _e1828);
                        y_u002e_sroa_u002e_0_u002e_0_4 = (((_e1823 * _e262) + (_e1748 * _e1825)) * _e1828);
                        x_u002e_sroa_u002e_0_u002e_0_4 = (((_e1823 * _e256) + (_e1750 * _e1825)) * _e1828);
                    }
                    let _e1850 = w_u002e_sroa_u002e_0_u002e_0_4;
                    let _e1852 = z_u002e_sroa_u002e_0_u002e_0_4;
                    let _e1854 = y_u002e_sroa_u002e_0_u002e_0_4;
                    let _e1856 = x_u002e_sroa_u002e_0_u002e_0_4;
                    storage_0_2_[_e1709] = bitcast<u32>((((_e612 - _e238) * _e193) + _e238));
                    storage_0_2_[(_e1709 | 1u)] = bitcast<u32>((((_e610 - _e244) * _e193) + _e244));
                    storage_0_2_[(_e1709 | 2u)] = bitcast<u32>((((_e608 - _e250) * _e193) + _e250));
                    storage_0_2_[(_e1709 | 3u)] = 0u;
                    storage_0_2_[(_e1709 + 4u)] = bitcast<u32>(_e1856);
                    storage_0_2_[(_e1709 + 5u)] = bitcast<u32>(_e1854);
                    storage_0_2_[(_e1709 + 6u)] = bitcast<u32>(_e1852);
                    storage_0_2_[(_e1709 + 7u)] = bitcast<u32>(_e1850);
                    storage_0_2_[(_e1709 + 8u)] = bitcast<u32>((((_e1702 - _e280) * _e193) + _e280));
                    storage_0_2_[(_e1709 + 9u)] = bitcast<u32>((((_e1704 - _e286) * _e193) + _e286));
                    storage_0_2_[(_e1709 + 10u)] = bitcast<u32>((((_e1706 - _e292) * _e193) + _e292));
                    storage_0_2_[(_e1709 + 11u)] = 0u;
                }
                let _e1925 = exit_id;
                if (_e1925 == 2u) {
                }
            }
            let _e1929 = (_e203 + 1u);
            if (_e1929 == _e11) {
                break;
            } else {
                painted_joint_u002e_sroa_u002e_0_u002e_0_3 = _e1929;
                continue;
            }
        }
        if ((_e28 & 1u) == 0u) {
        } else {
            let _e1940 = storage_0_0_[(_e8 | 6u)];
            let _e1945 = storage_0_0_[(_e8 | 7u)];
            let _e1950 = storage_0_0_[(_e8 | 8u)];
            let _e1954 = storage_0_1_[0u];
            let _e1958 = storage_0_1_[1u];
            let _e1962 = storage_0_1_[2u];
            let _e1966 = storage_0_1_[3u];
            let _e1970 = storage_0_1_[4u];
            let _e1973 = (_e1954 + (_e1940 << 2u));
            let _e1978 = storage_0_1_[(_e1973 + 1u)];
            let _e1983 = storage_0_1_[(_e1973 + 2u)];
            joint_u002e_sroa_u002e_0_u002e_0_11 = 0u;
            loop {
                let _e1988 = joint_u002e_sroa_u002e_0_u002e_0_11;
                let _e1992 = (((_e1988 + _e18) * 12u) + _e1970);
                let _e1995 = storage_0_1_[_e1992];
                let _e2000 = storage_0_1_[(_e1992 + 1u)];
                let _e2005 = storage_0_1_[(_e1992 + 2u)];
                let _e2010 = storage_0_1_[(_e1992 + 4u)];
                let _e2015 = storage_0_1_[(_e1992 + 5u)];
                let _e2020 = storage_0_1_[(_e1992 + 6u)];
                let _e2025 = storage_0_1_[(_e1992 + 7u)];
                let _e2030 = storage_0_1_[(_e1992 + 8u)];
                let _e2035 = storage_0_1_[(_e1992 + 9u)];
                let _e2040 = storage_0_1_[(_e1992 + 10u)];
                let _e2043 = (((_e23 + _e11) + _e1988) * 12u);
                storage_0_2_[_e2043] = _e1995;
                storage_0_2_[(_e2043 | 1u)] = _e2000;
                storage_0_2_[(_e2043 | 2u)] = _e2005;
                storage_0_2_[(_e2043 | 3u)] = 0u;
                storage_0_2_[(_e2043 + 4u)] = _e2010;
                storage_0_2_[(_e2043 + 5u)] = _e2015;
                storage_0_2_[(_e2043 + 6u)] = _e2020;
                storage_0_2_[(_e2043 + 7u)] = _e2025;
                storage_0_2_[(_e2043 + 8u)] = _e2030;
                storage_0_2_[(_e2043 + 9u)] = _e2035;
                storage_0_2_[(_e2043 + 10u)] = _e2040;
                storage_0_2_[(_e2043 + 11u)] = 0u;
                let _e2093 = (_e1988 + 1u);
                if (_e2093 == _e11) {
                    break;
                } else {
                    joint_u002e_sroa_u002e_0_u002e_0_11 = _e2093;
                    continue;
                }
            }
            let _e2110 = bitcast<f32>(_e1945);
            let _e2111 = bitcast<f32>(_e1950);
            let _e2118 = (1f - _e2111);
            painted_joint_u002e_sroa_u002e_0_u002e_0_2 = 0u;
            loop {
                let _e2122 = painted_joint_u002e_sroa_u002e_0_u002e_0_2;
                if (_e1978 == 0u) {
                } else {
                    track_u002e_sroa_u002e_0_u002e_0_ = 0u;
                    loop {
                        let _e2126 = track_u002e_sroa_u002e_0_u002e_0_;
                        let _e2130 = (((_e2126 + _e1983) * 12u) + _e1958);
                        out_u002e_record_1 = _e2130;
                        let _e2134 = storage_0_1_[_e2130];
                        if (_e2134 == _e2122) {
                            exit_id = 3u;
                            break;
                        } else {
                            let _e2137 = (_e2126 + 1u);
                            if (_e2137 == _e1978) {
                                exit_id = 4u;
                                break;
                            } else {
                                track_u002e_sroa_u002e_0_u002e_0_ = _e2137;
                                continue;
                            }
                        }
                    }
                    let _e2145 = out_u002e_record_1;
                    let _e2147 = exit_id;
                    if (_e2147 == 3u) {
                        let _e2153 = (((_e2122 + _e18) * 12u) + _e1970);
                        let _e2156 = storage_0_1_[_e2153];
                        let _e2157 = bitcast<f32>(_e2156);
                        let _e2162 = storage_0_1_[(_e2153 + 1u)];
                        let _e2163 = bitcast<f32>(_e2162);
                        let _e2168 = storage_0_1_[(_e2153 + 2u)];
                        let _e2169 = bitcast<f32>(_e2168);
                        let _e2174 = storage_0_1_[(_e2153 + 4u)];
                        let _e2175 = bitcast<f32>(_e2174);
                        let _e2180 = storage_0_1_[(_e2153 + 5u)];
                        let _e2181 = bitcast<f32>(_e2180);
                        let _e2186 = storage_0_1_[(_e2153 + 6u)];
                        let _e2187 = bitcast<f32>(_e2186);
                        let _e2192 = storage_0_1_[(_e2153 + 7u)];
                        let _e2193 = bitcast<f32>(_e2192);
                        let _e2198 = storage_0_1_[(_e2153 + 8u)];
                        let _e2199 = bitcast<f32>(_e2198);
                        let _e2204 = storage_0_1_[(_e2153 + 9u)];
                        let _e2205 = bitcast<f32>(_e2204);
                        let _e2210 = storage_0_1_[(_e2153 + 10u)];
                        let _e2211 = bitcast<f32>(_e2210);
                        let _e2216 = storage_0_1_[(_e2145 + 10u)];
                        if (_e2216 == 0u) {
                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_ = _e2169;
                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_ = _e2163;
                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_ = _e2157;
                        } else {
                            let _e2226 = storage_0_1_[(_e2145 + 4u)];
                            let _e2231 = storage_0_1_[(_e2145 + 5u)];
                            let _e2236 = storage_0_1_[(_e2145 + 1u)];
                            if (_e2231 == 0u) {
                                upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_8 = 0u;
                                _6_u002e_lcssa_8 = false;
                            } else {
                                upper_u002e_sroa_u002e_0_u002e_0_5 = 0u;
                                loop {
                                    let _e2246 = upper_u002e_sroa_u002e_0_u002e_0_5;
                                    out_u002e_upper_u002e_sroa_u002e_0_u002e_0_3 = _e2246;
                                    let _e2254 = storage_0_1_[(((_e2246 + _e2226) * 12u) + _e1962)];
                                    let _e2257 = !((bitcast<f32>(_e2254) <= _e2110));
                                    out_u002e_8_3 = _e2257;
                                    if _e2257 {
                                        upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_8 = _e2246;
                                        _6_u002e_lcssa_8 = _e2257;
                                        break;
                                    } else {
                                        let _e2260 = (_e2246 + 1u);
                                        if (_e2260 == _e2231) {
                                            upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_8 = _e2231;
                                            _6_u002e_lcssa_8 = _e2257;
                                            break;
                                        } else {
                                            upper_u002e_sroa_u002e_0_u002e_0_5 = _e2260;
                                            continue;
                                        }
                                    }
                                }
                            }
                            let _e2272 = upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_8;
                            let _e2274 = _6_u002e_lcssa_8;
                            if (_e2231 == 0u) {
                                after_time_u002e_sroa_u002e_0_u002e_0_4 = 0f;
                                before_time_u002e_sroa_u002e_0_u002e_0_4 = 0f;
                            } else {
                                let _e2287 = (_e2231 + 4294967295u);
                                let _e2295 = storage_0_1_[(((min(select((_e2272 - 1u), 0u, (_e2272 < 1u)), _e2287) + _e2226) * 12u) + _e1962)];
                                let _e2304 = storage_0_1_[(((min(_e2272, _e2287) + _e2226) * 12u) + _e1962)];
                                after_time_u002e_sroa_u002e_0_u002e_0_4 = bitcast<f32>(_e2304);
                                before_time_u002e_sroa_u002e_0_u002e_0_4 = bitcast<f32>(_e2295);
                            }
                            let _e2309 = after_time_u002e_sroa_u002e_0_u002e_0_4;
                            let _e2311 = before_time_u002e_sroa_u002e_0_u002e_0_4;
                            if ((_e2231 < 2u) | (_e2272 == 0u)) {
                                _29_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                                _29_u002e_sroa_u002e_7_u002e_0_3 = 0u;
                                _29_u002e_sroa_u002e_12_u002e_0_3 = 0f;
                            } else {
                                if _e2274 {
                                    let _e2323 = (_e2309 - _e2311);
                                    if (_e2323 > 0.000001f) {
                                        alpha_u002e_sroa_u002e_0_u002e_0_3 = clamp(((_e2110 - _e2311) / _e2323), 0f, 1f);
                                    } else {
                                        alpha_u002e_sroa_u002e_0_u002e_0_3 = 0f;
                                    }
                                    let _e2335 = alpha_u002e_sroa_u002e_0_u002e_0_3;
                                    _29_u002e_sroa_u002e_0_u002e_0_3 = (_e2272 + 4294967295u);
                                    _29_u002e_sroa_u002e_7_u002e_0_3 = _e2272;
                                    _29_u002e_sroa_u002e_12_u002e_0_3 = _e2335;
                                } else {
                                    let _e2342 = (_e2231 + 4294967295u);
                                    _29_u002e_sroa_u002e_0_u002e_0_3 = _e2342;
                                    _29_u002e_sroa_u002e_7_u002e_0_3 = _e2342;
                                    _29_u002e_sroa_u002e_12_u002e_0_3 = 0f;
                                }
                            }
                            let _e2348 = _29_u002e_sroa_u002e_0_u002e_0_3;
                            let _e2350 = _29_u002e_sroa_u002e_7_u002e_0_3;
                            let _e2352 = _29_u002e_sroa_u002e_12_u002e_0_3;
                            let _e2356 = (((_e2348 + _e2226) * 12u) + _e1962);
                            let _e2361 = storage_0_1_[(_e2356 + 1u)];
                            let _e2362 = bitcast<f32>(_e2361);
                            let _e2367 = storage_0_1_[(_e2356 + 2u)];
                            let _e2368 = bitcast<f32>(_e2367);
                            let _e2373 = storage_0_1_[(_e2356 + 3u)];
                            let _e2374 = bitcast<f32>(_e2373);
                            if ((_e2236 == 1u) | (_e2348 == _e2350)) {
                                pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_ = _e2374;
                                pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_ = _e2368;
                                pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_ = _e2362;
                            } else {
                                let _e2385 = (((_e2350 + _e2226) * 12u) + _e1962);
                                let _e2390 = storage_0_1_[(_e2385 + 1u)];
                                let _e2391 = bitcast<f32>(_e2390);
                                let _e2396 = storage_0_1_[(_e2385 + 2u)];
                                let _e2397 = bitcast<f32>(_e2396);
                                let _e2402 = storage_0_1_[(_e2385 + 3u)];
                                let _e2403 = bitcast<f32>(_e2402);
                                switch _e2236 {
                                    case 2u: {
                                        let _e2406 = storage_0_1_[_e2385];
                                        let _e2410 = storage_0_1_[_e2356];
                                        let _e2412 = (bitcast<f32>(_e2406) - bitcast<f32>(_e2410));
                                        if !((_e2412 <= 0.000001f)) {
                                            let _e2420 = storage_0_1_[(_e2356 + 8u)];
                                            let _e2426 = storage_0_1_[(_e2385 + 4u)];
                                            let _e2428 = (_e2352 * _e2352);
                                            let _e2429 = (_e2352 * _e2428);
                                            let _e2433 = (_e2428 * 3f);
                                            let _e2436 = (((_e2429 * 2f) - _e2433) + 1f);
                                            let _e2441 = (_e2352 + (_e2429 - (_e2428 * 2f)));
                                            let _e2447 = (_e2433 - (_e2429 * 2f));
                                            let _e2450 = (_e2429 - _e2428);
                                            let _e2458 = storage_0_1_[(_e2356 + 9u)];
                                            let _e2464 = storage_0_1_[(_e2385 + 5u)];
                                            let _e2479 = storage_0_1_[(_e2356 + 10u)];
                                            let _e2485 = storage_0_1_[(_e2385 + 6u)];
                                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_ = ((_e2412 * (_e2450 * bitcast<f32>(_e2485))) + ((_e2447 * _e2403) + ((_e2436 * _e2374) + (_e2412 * (_e2441 * bitcast<f32>(_e2479))))));
                                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_ = ((_e2412 * (_e2450 * bitcast<f32>(_e2464))) + ((_e2447 * _e2397) + ((_e2436 * _e2368) + (_e2412 * (_e2441 * bitcast<f32>(_e2458))))));
                                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_ = ((_e2412 * (_e2450 * bitcast<f32>(_e2426))) + ((_e2447 * _e2391) + ((_e2436 * _e2362) + (_e2412 * (_e2441 * bitcast<f32>(_e2420))))));
                                        } else {
                                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_ = _e2374;
                                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_ = _e2368;
                                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_ = _e2362;
                                        }
                                    }
                                    case 0u: {
                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_ = ((_e2352 * (_e2403 - _e2374)) + _e2374);
                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_ = ((_e2352 * (_e2397 - _e2368)) + _e2368);
                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_ = ((_e2352 * (_e2391 - _e2362)) + _e2362);
                                    }
                                    default: {
                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_ = ((_e2352 * (_e2403 - _e2374)) + _e2374);
                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_ = ((_e2352 * (_e2397 - _e2368)) + _e2368);
                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_ = ((_e2352 * (_e2391 - _e2362)) + _e2362);
                                    }
                                }
                            }
                        }
                        let _e2527 = pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_;
                        let _e2529 = pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_;
                        let _e2531 = pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_;
                        let _e2536 = storage_0_1_[(_e2145 + 11u)];
                        if ((_e2536 & 1u) == 0u) {
                            pose_u002e_sroa_u002e_12_u002e_0_ = _e2193;
                            pose_u002e_sroa_u002e_9_u002e_0_ = _e2187;
                            pose_u002e_sroa_u002e_6_u002e_0_ = _e2181;
                            pose_u002e_sroa_u002e_0_u002e_0_ = _e2175;
                        } else {
                            let _e2549 = storage_0_1_[(_e2145 + 6u)];
                            let _e2554 = storage_0_1_[(_e2145 + 7u)];
                            let _e2559 = storage_0_1_[(_e2145 + 2u)];
                            if (_e2554 == 0u) {
                                upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_3 = 0u;
                                _6_u002e_lcssa_3 = false;
                            } else {
                                upper_u002e_sroa_u002e_0_u002e_0_9 = 0u;
                                loop {
                                    let _e2569 = upper_u002e_sroa_u002e_0_u002e_0_9;
                                    out_u002e_upper_u002e_sroa_u002e_0_u002e_0_4 = _e2569;
                                    let _e2577 = storage_0_1_[(((_e2569 + _e2549) << 4u) + _e1966)];
                                    let _e2580 = !((bitcast<f32>(_e2577) <= _e2110));
                                    out_u002e_8_4 = _e2580;
                                    if _e2580 {
                                        upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_3 = _e2569;
                                        _6_u002e_lcssa_3 = _e2580;
                                        break;
                                    } else {
                                        let _e2583 = (_e2569 + 1u);
                                        if (_e2583 == _e2554) {
                                            upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_3 = _e2554;
                                            _6_u002e_lcssa_3 = _e2580;
                                            break;
                                        } else {
                                            upper_u002e_sroa_u002e_0_u002e_0_9 = _e2583;
                                            continue;
                                        }
                                    }
                                }
                            }
                            let _e2599 = upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_3;
                            let _e2601 = _6_u002e_lcssa_3;
                            if (_e2554 == 0u) {
                                after_time_u002e_sroa_u002e_0_u002e_0_8 = 0f;
                                before_time_u002e_sroa_u002e_0_u002e_0_8 = 0f;
                            } else {
                                let _e2614 = (_e2554 + 4294967295u);
                                let _e2622 = storage_0_1_[(((min(select((_e2599 - 1u), 0u, (_e2599 < 1u)), _e2614) + _e2549) << 4u) + _e1966)];
                                let _e2631 = storage_0_1_[(((min(_e2599, _e2614) + _e2549) << 4u) + _e1966)];
                                after_time_u002e_sroa_u002e_0_u002e_0_8 = bitcast<f32>(_e2631);
                                before_time_u002e_sroa_u002e_0_u002e_0_8 = bitcast<f32>(_e2622);
                            }
                            let _e2636 = after_time_u002e_sroa_u002e_0_u002e_0_8;
                            let _e2638 = before_time_u002e_sroa_u002e_0_u002e_0_8;
                            if ((_e2554 < 2u) | (_e2599 == 0u)) {
                                _29_u002e_sroa_u002e_0_u002e_0_9 = 0u;
                                _29_u002e_sroa_u002e_7_u002e_0_9 = 0u;
                                _29_u002e_sroa_u002e_12_u002e_0_9 = 0f;
                            } else {
                                if _e2601 {
                                    let _e2650 = (_e2636 - _e2638);
                                    if (_e2650 > 0.000001f) {
                                        alpha_u002e_sroa_u002e_0_u002e_0_9 = clamp(((_e2110 - _e2638) / _e2650), 0f, 1f);
                                    } else {
                                        alpha_u002e_sroa_u002e_0_u002e_0_9 = 0f;
                                    }
                                    let _e2662 = alpha_u002e_sroa_u002e_0_u002e_0_9;
                                    _29_u002e_sroa_u002e_0_u002e_0_9 = (_e2599 + 4294967295u);
                                    _29_u002e_sroa_u002e_7_u002e_0_9 = _e2599;
                                    _29_u002e_sroa_u002e_12_u002e_0_9 = _e2662;
                                } else {
                                    let _e2669 = (_e2554 + 4294967295u);
                                    _29_u002e_sroa_u002e_0_u002e_0_9 = _e2669;
                                    _29_u002e_sroa_u002e_7_u002e_0_9 = _e2669;
                                    _29_u002e_sroa_u002e_12_u002e_0_9 = 0f;
                                }
                            }
                            let _e2675 = _29_u002e_sroa_u002e_0_u002e_0_9;
                            let _e2677 = _29_u002e_sroa_u002e_7_u002e_0_9;
                            let _e2679 = _29_u002e_sroa_u002e_12_u002e_0_9;
                            let _e2683 = (((_e2675 + _e2549) << 4u) + _e1966);
                            let _e2688 = storage_0_1_[(_e2683 + 1u)];
                            let _e2689 = bitcast<f32>(_e2688);
                            let _e2694 = storage_0_1_[(_e2683 + 2u)];
                            let _e2695 = bitcast<f32>(_e2694);
                            let _e2700 = storage_0_1_[(_e2683 + 3u)];
                            let _e2701 = bitcast<f32>(_e2700);
                            let _e2706 = storage_0_1_[(_e2683 + 4u)];
                            let _e2707 = bitcast<f32>(_e2706);
                            if ((_e2559 == 1u) | (_e2675 == _e2677)) {
                                pose_u002e_sroa_u002e_12_u002e_0_ = _e2707;
                                pose_u002e_sroa_u002e_9_u002e_0_ = _e2701;
                                pose_u002e_sroa_u002e_6_u002e_0_ = _e2695;
                                pose_u002e_sroa_u002e_0_u002e_0_ = _e2689;
                            } else {
                                let _e2719 = (((_e2677 + _e2549) << 4u) + _e1966);
                                let _e2724 = storage_0_1_[(_e2719 + 1u)];
                                let _e2725 = bitcast<f32>(_e2724);
                                let _e2730 = storage_0_1_[(_e2719 + 2u)];
                                let _e2731 = bitcast<f32>(_e2730);
                                let _e2736 = storage_0_1_[(_e2719 + 3u)];
                                let _e2737 = bitcast<f32>(_e2736);
                                let _e2742 = storage_0_1_[(_e2719 + 4u)];
                                let _e2743 = bitcast<f32>(_e2742);
                                switch _e2559 {
                                    case 2u: {
                                        let _e2746 = storage_0_1_[_e2719];
                                        let _e2750 = storage_0_1_[_e2683];
                                        let _e2752 = (bitcast<f32>(_e2746) - bitcast<f32>(_e2750));
                                        if !((_e2752 <= 0.000001f)) {
                                            let _e2760 = storage_0_1_[(_e2683 + 9u)];
                                            let _e2766 = storage_0_1_[(_e2683 + 10u)];
                                            let _e2772 = storage_0_1_[(_e2683 + 11u)];
                                            let _e2778 = storage_0_1_[(_e2683 + 12u)];
                                            let _e2784 = storage_0_1_[(_e2719 + 5u)];
                                            let _e2790 = storage_0_1_[(_e2719 + 6u)];
                                            let _e2796 = storage_0_1_[(_e2719 + 7u)];
                                            let _e2802 = storage_0_1_[(_e2719 + 8u)];
                                            let _e2804 = (_e2679 * _e2679);
                                            let _e2805 = (_e2679 * _e2804);
                                            let _e2809 = (_e2804 * 3f);
                                            let _e2812 = (((_e2805 * 2f) - _e2809) + 1f);
                                            let _e2817 = (_e2679 + (_e2805 - (_e2804 * 2f)));
                                            let _e2823 = (_e2809 - (_e2805 * 2f));
                                            let _e2826 = (_e2805 - _e2804);
                                            let _e2829 = (((_e2823 * _e2725) + ((_e2812 * _e2689) + (_e2752 * (_e2817 * bitcast<f32>(_e2760))))) + (_e2752 * (_e2826 * bitcast<f32>(_e2784))));
                                            let _e2838 = (((_e2823 * _e2731) + ((_e2812 * _e2695) + (_e2752 * (_e2817 * bitcast<f32>(_e2766))))) + (_e2752 * (_e2826 * bitcast<f32>(_e2790))));
                                            let _e2847 = (((_e2823 * _e2737) + ((_e2812 * _e2701) + (_e2752 * (_e2817 * bitcast<f32>(_e2772))))) + (_e2752 * (_e2826 * bitcast<f32>(_e2796))));
                                            let _e2856 = (((_e2823 * _e2743) + ((_e2812 * _e2707) + (_e2752 * (_e2817 * bitcast<f32>(_e2778))))) + (_e2752 * (_e2826 * bitcast<f32>(_e2802))));
                                            let _e2863 = ((((_e2829 * _e2829) + (_e2838 * _e2838)) + (_e2847 * _e2847)) + (_e2856 * _e2856));
                                            let _e2864 = abs(_e2863);
                                            let _e2866 = opaque_zero;
                                            let _e2869 = bitcast<f32>((_e2866 ^ 2139095040u));
                                            if ((_e2863 > 0.000000000001f) & ((_e2864 < _e2869) | (_e2864 > _e2869))) {
                                                let _e2878 = (1f / sqrt(_e2863));
                                                pose_u002e_sroa_u002e_12_u002e_0_ = (_e2856 * _e2878);
                                                pose_u002e_sroa_u002e_9_u002e_0_ = (_e2847 * _e2878);
                                                pose_u002e_sroa_u002e_6_u002e_0_ = (_e2838 * _e2878);
                                                pose_u002e_sroa_u002e_0_u002e_0_ = (_e2829 * _e2878);
                                            } else {
                                                let _e2893 = ((((_e2689 * _e2725) + (_e2695 * _e2731)) + (_e2701 * _e2737)) + (_e2707 * _e2743));
                                                if (_e2893 < 0f) {
                                                    ew_u002e_sroa_u002e_0_u002e_0_2 = -(_e2743);
                                                    ez_u002e_sroa_u002e_0_u002e_0_2 = -(_e2737);
                                                    ey_u002e_sroa_u002e_0_u002e_0_2 = -(_e2731);
                                                    ex_u002e_sroa_u002e_0_u002e_0_2 = -(_e2725);
                                                    dot_u002e_sroa_u002e_0_u002e_0_2 = -(_e2893);
                                                } else {
                                                    ew_u002e_sroa_u002e_0_u002e_0_2 = _e2743;
                                                    ez_u002e_sroa_u002e_0_u002e_0_2 = _e2737;
                                                    ey_u002e_sroa_u002e_0_u002e_0_2 = _e2731;
                                                    ex_u002e_sroa_u002e_0_u002e_0_2 = _e2725;
                                                    dot_u002e_sroa_u002e_0_u002e_0_2 = _e2893;
                                                }
                                                let _e2912 = ew_u002e_sroa_u002e_0_u002e_0_2;
                                                let _e2914 = ez_u002e_sroa_u002e_0_u002e_0_2;
                                                let _e2916 = ey_u002e_sroa_u002e_0_u002e_0_2;
                                                let _e2918 = ex_u002e_sroa_u002e_0_u002e_0_2;
                                                let _e2920 = dot_u002e_sroa_u002e_0_u002e_0_2;
                                                if (_e2920 > 0.9999999f) {
                                                    let _e2924 = (1f - _e2679);
                                                    let _e2927 = ((_e2924 * _e2689) + (_e2679 * _e2918));
                                                    let _e2930 = ((_e2924 * _e2695) + (_e2679 * _e2916));
                                                    let _e2933 = ((_e2924 * _e2701) + (_e2679 * _e2914));
                                                    let _e2936 = ((_e2924 * _e2707) + (_e2679 * _e2912));
                                                    let _e2946 = (1f / sqrt(((_e2936 * _e2936) + ((_e2933 * _e2933) + ((_e2930 * _e2930) + (_e2927 * _e2927))))));
                                                    pose_u002e_sroa_u002e_12_u002e_0_ = (_e2936 * _e2946);
                                                    pose_u002e_sroa_u002e_9_u002e_0_ = (_e2933 * _e2946);
                                                    pose_u002e_sroa_u002e_6_u002e_0_ = (_e2930 * _e2946);
                                                    pose_u002e_sroa_u002e_0_u002e_0_ = (_e2927 * _e2946);
                                                } else {
                                                    let _e2958 = abs(_e2920);
                                                    let _e2960 = (1f - _e2958);
                                                    let _e2988 = (sqrt(select(_e2960, 0f, (_e2960 < 0f))) * ((_e2958 * ((_e2958 * ((_e2958 * ((_e2958 * ((_e2958 * ((_e2958 * (0.00667009f - (_e2958 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                                                    let _e2991 = select(_e2988, (3.1415927f - _e2988), !((_e2920 >= 0f)));
                                                    let _e2995 = sin(((1f - _e2679) * _e2991));
                                                    let _e2997 = sin((_e2679 * _e2991));
                                                    let _e3000 = (1f / sin(_e2991));
                                                    pose_u002e_sroa_u002e_12_u002e_0_ = (((_e2995 * _e2707) + (_e2912 * _e2997)) * _e3000);
                                                    pose_u002e_sroa_u002e_9_u002e_0_ = (((_e2995 * _e2701) + (_e2914 * _e2997)) * _e3000);
                                                    pose_u002e_sroa_u002e_6_u002e_0_ = (((_e2995 * _e2695) + (_e2916 * _e2997)) * _e3000);
                                                    pose_u002e_sroa_u002e_0_u002e_0_ = (((_e2995 * _e2689) + (_e2918 * _e2997)) * _e3000);
                                                }
                                            }
                                        } else {
                                            pose_u002e_sroa_u002e_12_u002e_0_ = _e2707;
                                            pose_u002e_sroa_u002e_9_u002e_0_ = _e2701;
                                            pose_u002e_sroa_u002e_6_u002e_0_ = _e2695;
                                            pose_u002e_sroa_u002e_0_u002e_0_ = _e2689;
                                        }
                                    }
                                    case 0u: {
                                        let _e3031 = ((((_e2689 * _e2725) + (_e2695 * _e2731)) + (_e2701 * _e2737)) + (_e2707 * _e2743));
                                        if (_e3031 < 0f) {
                                            ew_u002e_sroa_u002e_0_u002e_0_16 = -(_e2743);
                                            ez_u002e_sroa_u002e_0_u002e_0_16 = -(_e2737);
                                            ey_u002e_sroa_u002e_0_u002e_0_16 = -(_e2731);
                                            ex_u002e_sroa_u002e_0_u002e_0_16 = -(_e2725);
                                            dot_u002e_sroa_u002e_0_u002e_0_16 = -(_e3031);
                                        } else {
                                            ew_u002e_sroa_u002e_0_u002e_0_16 = _e2743;
                                            ez_u002e_sroa_u002e_0_u002e_0_16 = _e2737;
                                            ey_u002e_sroa_u002e_0_u002e_0_16 = _e2731;
                                            ex_u002e_sroa_u002e_0_u002e_0_16 = _e2725;
                                            dot_u002e_sroa_u002e_0_u002e_0_16 = _e3031;
                                        }
                                        let _e3050 = ew_u002e_sroa_u002e_0_u002e_0_16;
                                        let _e3052 = ez_u002e_sroa_u002e_0_u002e_0_16;
                                        let _e3054 = ey_u002e_sroa_u002e_0_u002e_0_16;
                                        let _e3056 = ex_u002e_sroa_u002e_0_u002e_0_16;
                                        let _e3058 = dot_u002e_sroa_u002e_0_u002e_0_16;
                                        if (_e3058 > 0.9999999f) {
                                            let _e3062 = (1f - _e2679);
                                            let _e3065 = ((_e3062 * _e2689) + (_e2679 * _e3056));
                                            let _e3068 = ((_e3062 * _e2695) + (_e2679 * _e3054));
                                            let _e3071 = ((_e3062 * _e2701) + (_e2679 * _e3052));
                                            let _e3074 = ((_e3062 * _e2707) + (_e2679 * _e3050));
                                            let _e3084 = (1f / sqrt(((_e3074 * _e3074) + ((_e3071 * _e3071) + ((_e3068 * _e3068) + (_e3065 * _e3065))))));
                                            pose_u002e_sroa_u002e_12_u002e_0_ = (_e3074 * _e3084);
                                            pose_u002e_sroa_u002e_9_u002e_0_ = (_e3071 * _e3084);
                                            pose_u002e_sroa_u002e_6_u002e_0_ = (_e3068 * _e3084);
                                            pose_u002e_sroa_u002e_0_u002e_0_ = (_e3065 * _e3084);
                                        } else {
                                            let _e3096 = abs(_e3058);
                                            let _e3098 = (1f - _e3096);
                                            let _e3126 = (sqrt(select(_e3098, 0f, (_e3098 < 0f))) * ((_e3096 * ((_e3096 * ((_e3096 * ((_e3096 * ((_e3096 * ((_e3096 * (0.00667009f - (_e3096 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                                            let _e3129 = select(_e3126, (3.1415927f - _e3126), !((_e3058 >= 0f)));
                                            let _e3133 = sin(((1f - _e2679) * _e3129));
                                            let _e3135 = sin((_e2679 * _e3129));
                                            let _e3138 = (1f / sin(_e3129));
                                            pose_u002e_sroa_u002e_12_u002e_0_ = (((_e3133 * _e2707) + (_e3050 * _e3135)) * _e3138);
                                            pose_u002e_sroa_u002e_9_u002e_0_ = (((_e3133 * _e2701) + (_e3052 * _e3135)) * _e3138);
                                            pose_u002e_sroa_u002e_6_u002e_0_ = (((_e3133 * _e2695) + (_e3054 * _e3135)) * _e3138);
                                            pose_u002e_sroa_u002e_0_u002e_0_ = (((_e3133 * _e2689) + (_e3056 * _e3135)) * _e3138);
                                        }
                                    }
                                    default: {
                                        let _e3165 = ((((_e2689 * _e2725) + (_e2695 * _e2731)) + (_e2701 * _e2737)) + (_e2707 * _e2743));
                                        if (_e3165 < 0f) {
                                            ew_u002e_sroa_u002e_0_u002e_0_15 = -(_e2743);
                                            ez_u002e_sroa_u002e_0_u002e_0_15 = -(_e2737);
                                            ey_u002e_sroa_u002e_0_u002e_0_15 = -(_e2731);
                                            ex_u002e_sroa_u002e_0_u002e_0_15 = -(_e2725);
                                            dot_u002e_sroa_u002e_0_u002e_0_15 = -(_e3165);
                                        } else {
                                            ew_u002e_sroa_u002e_0_u002e_0_15 = _e2743;
                                            ez_u002e_sroa_u002e_0_u002e_0_15 = _e2737;
                                            ey_u002e_sroa_u002e_0_u002e_0_15 = _e2731;
                                            ex_u002e_sroa_u002e_0_u002e_0_15 = _e2725;
                                            dot_u002e_sroa_u002e_0_u002e_0_15 = _e3165;
                                        }
                                        let _e3184 = ew_u002e_sroa_u002e_0_u002e_0_15;
                                        let _e3186 = ez_u002e_sroa_u002e_0_u002e_0_15;
                                        let _e3188 = ey_u002e_sroa_u002e_0_u002e_0_15;
                                        let _e3190 = ex_u002e_sroa_u002e_0_u002e_0_15;
                                        let _e3192 = dot_u002e_sroa_u002e_0_u002e_0_15;
                                        if (_e3192 > 0.9999999f) {
                                            let _e3196 = (1f - _e2679);
                                            let _e3199 = ((_e3196 * _e2689) + (_e2679 * _e3190));
                                            let _e3202 = ((_e3196 * _e2695) + (_e2679 * _e3188));
                                            let _e3205 = ((_e3196 * _e2701) + (_e2679 * _e3186));
                                            let _e3208 = ((_e3196 * _e2707) + (_e2679 * _e3184));
                                            let _e3218 = (1f / sqrt(((_e3208 * _e3208) + ((_e3205 * _e3205) + ((_e3202 * _e3202) + (_e3199 * _e3199))))));
                                            pose_u002e_sroa_u002e_12_u002e_0_ = (_e3208 * _e3218);
                                            pose_u002e_sroa_u002e_9_u002e_0_ = (_e3205 * _e3218);
                                            pose_u002e_sroa_u002e_6_u002e_0_ = (_e3202 * _e3218);
                                            pose_u002e_sroa_u002e_0_u002e_0_ = (_e3199 * _e3218);
                                        } else {
                                            let _e3230 = abs(_e3192);
                                            let _e3232 = (1f - _e3230);
                                            let _e3260 = (sqrt(select(_e3232, 0f, (_e3232 < 0f))) * ((_e3230 * ((_e3230 * ((_e3230 * ((_e3230 * ((_e3230 * ((_e3230 * (0.00667009f - (_e3230 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                                            let _e3263 = select(_e3260, (3.1415927f - _e3260), !((_e3192 >= 0f)));
                                            let _e3267 = sin(((1f - _e2679) * _e3263));
                                            let _e3269 = sin((_e2679 * _e3263));
                                            let _e3272 = (1f / sin(_e3263));
                                            pose_u002e_sroa_u002e_12_u002e_0_ = (((_e3267 * _e2707) + (_e3184 * _e3269)) * _e3272);
                                            pose_u002e_sroa_u002e_9_u002e_0_ = (((_e3267 * _e2701) + (_e3186 * _e3269)) * _e3272);
                                            pose_u002e_sroa_u002e_6_u002e_0_ = (((_e3267 * _e2695) + (_e3188 * _e3269)) * _e3272);
                                            pose_u002e_sroa_u002e_0_u002e_0_ = (((_e3267 * _e2689) + (_e3190 * _e3269)) * _e3272);
                                        }
                                    }
                                }
                            }
                        }
                        let _e3294 = pose_u002e_sroa_u002e_12_u002e_0_;
                        let _e3296 = pose_u002e_sroa_u002e_9_u002e_0_;
                        let _e3298 = pose_u002e_sroa_u002e_6_u002e_0_;
                        let _e3300 = pose_u002e_sroa_u002e_0_u002e_0_;
                        if ((_e2536 & 2u) == 0u) {
                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_ = _e2211;
                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_ = _e2205;
                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_ = _e2199;
                        } else {
                            let _e3312 = storage_0_1_[(_e2145 + 8u)];
                            let _e3317 = storage_0_1_[(_e2145 + 9u)];
                            let _e3322 = storage_0_1_[(_e2145 + 3u)];
                            if (_e3317 == 0u) {
                                upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_7 = 0u;
                                _6_u002e_lcssa_7 = false;
                            } else {
                                upper_u002e_sroa_u002e_0_u002e_0_4 = 0u;
                                loop {
                                    let _e3332 = upper_u002e_sroa_u002e_0_u002e_0_4;
                                    out_u002e_upper_u002e_sroa_u002e_0_u002e_0_5 = _e3332;
                                    let _e3340 = storage_0_1_[(((_e3332 + _e3312) * 12u) + _e1962)];
                                    let _e3343 = !((bitcast<f32>(_e3340) <= _e2110));
                                    out_u002e_8_5 = _e3343;
                                    if _e3343 {
                                        upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_7 = _e3332;
                                        _6_u002e_lcssa_7 = _e3343;
                                        break;
                                    } else {
                                        let _e3346 = (_e3332 + 1u);
                                        if (_e3346 == _e3317) {
                                            upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_7 = _e3317;
                                            _6_u002e_lcssa_7 = _e3343;
                                            break;
                                        } else {
                                            upper_u002e_sroa_u002e_0_u002e_0_4 = _e3346;
                                            continue;
                                        }
                                    }
                                }
                            }
                            let _e3366 = upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_7;
                            let _e3368 = _6_u002e_lcssa_7;
                            if (_e3317 == 0u) {
                                after_time_u002e_sroa_u002e_0_u002e_0_3 = 0f;
                                before_time_u002e_sroa_u002e_0_u002e_0_3 = 0f;
                            } else {
                                let _e3381 = (_e3317 + 4294967295u);
                                let _e3389 = storage_0_1_[(((min(select((_e3366 - 1u), 0u, (_e3366 < 1u)), _e3381) + _e3312) * 12u) + _e1962)];
                                let _e3398 = storage_0_1_[(((min(_e3366, _e3381) + _e3312) * 12u) + _e1962)];
                                after_time_u002e_sroa_u002e_0_u002e_0_3 = bitcast<f32>(_e3398);
                                before_time_u002e_sroa_u002e_0_u002e_0_3 = bitcast<f32>(_e3389);
                            }
                            let _e3403 = after_time_u002e_sroa_u002e_0_u002e_0_3;
                            let _e3405 = before_time_u002e_sroa_u002e_0_u002e_0_3;
                            if ((_e3317 < 2u) | (_e3366 == 0u)) {
                                _29_u002e_sroa_u002e_0_u002e_0_4 = 0u;
                                _29_u002e_sroa_u002e_7_u002e_0_4 = 0u;
                                _29_u002e_sroa_u002e_12_u002e_0_4 = 0f;
                            } else {
                                if _e3368 {
                                    let _e3417 = (_e3403 - _e3405);
                                    if (_e3417 > 0.000001f) {
                                        alpha_u002e_sroa_u002e_0_u002e_0_4 = clamp(((_e2110 - _e3405) / _e3417), 0f, 1f);
                                    } else {
                                        alpha_u002e_sroa_u002e_0_u002e_0_4 = 0f;
                                    }
                                    let _e3429 = alpha_u002e_sroa_u002e_0_u002e_0_4;
                                    _29_u002e_sroa_u002e_0_u002e_0_4 = (_e3366 + 4294967295u);
                                    _29_u002e_sroa_u002e_7_u002e_0_4 = _e3366;
                                    _29_u002e_sroa_u002e_12_u002e_0_4 = _e3429;
                                } else {
                                    let _e3436 = (_e3317 + 4294967295u);
                                    _29_u002e_sroa_u002e_0_u002e_0_4 = _e3436;
                                    _29_u002e_sroa_u002e_7_u002e_0_4 = _e3436;
                                    _29_u002e_sroa_u002e_12_u002e_0_4 = 0f;
                                }
                            }
                            let _e3442 = _29_u002e_sroa_u002e_0_u002e_0_4;
                            let _e3444 = _29_u002e_sroa_u002e_7_u002e_0_4;
                            let _e3446 = _29_u002e_sroa_u002e_12_u002e_0_4;
                            let _e3450 = (((_e3442 + _e3312) * 12u) + _e1962);
                            let _e3455 = storage_0_1_[(_e3450 + 1u)];
                            let _e3456 = bitcast<f32>(_e3455);
                            let _e3461 = storage_0_1_[(_e3450 + 2u)];
                            let _e3462 = bitcast<f32>(_e3461);
                            let _e3467 = storage_0_1_[(_e3450 + 3u)];
                            let _e3468 = bitcast<f32>(_e3467);
                            if ((_e3322 == 1u) | (_e3442 == _e3444)) {
                                pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_ = _e3468;
                                pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_ = _e3462;
                                pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_ = _e3456;
                            } else {
                                let _e3479 = (((_e3444 + _e3312) * 12u) + _e1962);
                                let _e3484 = storage_0_1_[(_e3479 + 1u)];
                                let _e3485 = bitcast<f32>(_e3484);
                                let _e3490 = storage_0_1_[(_e3479 + 2u)];
                                let _e3491 = bitcast<f32>(_e3490);
                                let _e3496 = storage_0_1_[(_e3479 + 3u)];
                                let _e3497 = bitcast<f32>(_e3496);
                                switch _e3322 {
                                    case 2u: {
                                        let _e3500 = storage_0_1_[_e3479];
                                        let _e3504 = storage_0_1_[_e3450];
                                        let _e3506 = (bitcast<f32>(_e3500) - bitcast<f32>(_e3504));
                                        if !((_e3506 <= 0.000001f)) {
                                            let _e3514 = storage_0_1_[(_e3450 + 8u)];
                                            let _e3520 = storage_0_1_[(_e3479 + 4u)];
                                            let _e3522 = (_e3446 * _e3446);
                                            let _e3523 = (_e3446 * _e3522);
                                            let _e3527 = (_e3522 * 3f);
                                            let _e3530 = (((_e3523 * 2f) - _e3527) + 1f);
                                            let _e3535 = (_e3446 + (_e3523 - (_e3522 * 2f)));
                                            let _e3541 = (_e3527 - (_e3523 * 2f));
                                            let _e3544 = (_e3523 - _e3522);
                                            let _e3552 = storage_0_1_[(_e3450 + 9u)];
                                            let _e3558 = storage_0_1_[(_e3479 + 5u)];
                                            let _e3573 = storage_0_1_[(_e3450 + 10u)];
                                            let _e3579 = storage_0_1_[(_e3479 + 6u)];
                                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_ = ((_e3506 * (_e3544 * bitcast<f32>(_e3579))) + ((_e3541 * _e3497) + ((_e3530 * _e3468) + (_e3506 * (_e3535 * bitcast<f32>(_e3573))))));
                                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_ = ((_e3506 * (_e3544 * bitcast<f32>(_e3558))) + ((_e3541 * _e3491) + ((_e3530 * _e3462) + (_e3506 * (_e3535 * bitcast<f32>(_e3552))))));
                                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_ = ((_e3506 * (_e3544 * bitcast<f32>(_e3520))) + ((_e3541 * _e3485) + ((_e3530 * _e3456) + (_e3506 * (_e3535 * bitcast<f32>(_e3514))))));
                                        } else {
                                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_ = _e3468;
                                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_ = _e3462;
                                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_ = _e3456;
                                        }
                                    }
                                    case 0u: {
                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_ = ((_e3446 * (_e3497 - _e3468)) + _e3468);
                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_ = ((_e3446 * (_e3491 - _e3462)) + _e3462);
                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_ = ((_e3446 * (_e3485 - _e3456)) + _e3456);
                                    }
                                    default: {
                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_ = ((_e3446 * (_e3497 - _e3468)) + _e3468);
                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_ = ((_e3446 * (_e3491 - _e3462)) + _e3462);
                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_ = ((_e3446 * (_e3485 - _e3456)) + _e3456);
                                    }
                                }
                            }
                        }
                        let _e3621 = pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_;
                        let _e3623 = pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_;
                        let _e3625 = pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_;
                        let _e3628 = (((_e23 + _e11) + _e2122) * 12u);
                        let _e3644 = ((_e3294 * _e2193) + ((_e3296 * _e2187) + ((_e3298 * _e2181) + (_e3300 * _e2175))));
                        if (_e3644 < 0f) {
                            ew_u002e_sroa_u002e_0_u002e_0_ = -(_e3294);
                            ez_u002e_sroa_u002e_0_u002e_0_ = -(_e3296);
                            ey_u002e_sroa_u002e_0_u002e_0_ = -(_e3298);
                            ex_u002e_sroa_u002e_0_u002e_0_ = -(_e3300);
                            dot_u002e_sroa_u002e_0_u002e_0_ = -(_e3644);
                        } else {
                            ew_u002e_sroa_u002e_0_u002e_0_ = _e3294;
                            ez_u002e_sroa_u002e_0_u002e_0_ = _e3296;
                            ey_u002e_sroa_u002e_0_u002e_0_ = _e3298;
                            ex_u002e_sroa_u002e_0_u002e_0_ = _e3300;
                            dot_u002e_sroa_u002e_0_u002e_0_ = _e3644;
                        }
                        let _e3663 = ew_u002e_sroa_u002e_0_u002e_0_;
                        let _e3665 = ez_u002e_sroa_u002e_0_u002e_0_;
                        let _e3667 = ey_u002e_sroa_u002e_0_u002e_0_;
                        let _e3669 = ex_u002e_sroa_u002e_0_u002e_0_;
                        let _e3671 = dot_u002e_sroa_u002e_0_u002e_0_;
                        if (_e3671 > 0.9999999f) {
                            let _e3676 = ((_e2118 * _e2175) + (_e3669 * _e2111));
                            let _e3679 = ((_e2118 * _e2181) + (_e3667 * _e2111));
                            let _e3682 = ((_e2118 * _e2187) + (_e3665 * _e2111));
                            let _e3685 = ((_e2118 * _e2193) + (_e3663 * _e2111));
                            let _e3695 = (1f / sqrt(((_e3685 * _e3685) + ((_e3682 * _e3682) + ((_e3679 * _e3679) + (_e3676 * _e3676))))));
                            w_u002e_sroa_u002e_0_u002e_0_ = (_e3685 * _e3695);
                            z_u002e_sroa_u002e_0_u002e_0_ = (_e3682 * _e3695);
                            y_u002e_sroa_u002e_0_u002e_0_ = (_e3679 * _e3695);
                            x_u002e_sroa_u002e_0_u002e_0_ = (_e3676 * _e3695);
                        } else {
                            let _e3707 = abs(_e3671);
                            let _e3709 = (1f - _e3707);
                            let _e3737 = (sqrt(select(_e3709, 0f, (_e3709 < 0f))) * ((_e3707 * ((_e3707 * ((_e3707 * ((_e3707 * ((_e3707 * ((_e3707 * (0.00667009f - (_e3707 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                            let _e3740 = select(_e3737, (3.1415927f - _e3737), !((_e3671 >= 0f)));
                            let _e3742 = sin(((1f - _e2111) * _e3740));
                            let _e3744 = sin((_e3740 * _e2111));
                            let _e3747 = (1f / sin(_e3740));
                            w_u002e_sroa_u002e_0_u002e_0_ = (((_e3742 * _e2193) + (_e3663 * _e3744)) * _e3747);
                            z_u002e_sroa_u002e_0_u002e_0_ = (((_e3742 * _e2187) + (_e3665 * _e3744)) * _e3747);
                            y_u002e_sroa_u002e_0_u002e_0_ = (((_e3742 * _e2181) + (_e3667 * _e3744)) * _e3747);
                            x_u002e_sroa_u002e_0_u002e_0_ = (((_e3742 * _e2175) + (_e3669 * _e3744)) * _e3747);
                        }
                        let _e3769 = w_u002e_sroa_u002e_0_u002e_0_;
                        let _e3771 = z_u002e_sroa_u002e_0_u002e_0_;
                        let _e3773 = y_u002e_sroa_u002e_0_u002e_0_;
                        let _e3775 = x_u002e_sroa_u002e_0_u002e_0_;
                        storage_0_2_[_e3628] = bitcast<u32>((((_e2531 - _e2157) * _e2111) + _e2157));
                        storage_0_2_[(_e3628 | 1u)] = bitcast<u32>((((_e2529 - _e2163) * _e2111) + _e2163));
                        storage_0_2_[(_e3628 | 2u)] = bitcast<u32>((((_e2527 - _e2169) * _e2111) + _e2169));
                        storage_0_2_[(_e3628 | 3u)] = 0u;
                        storage_0_2_[(_e3628 + 4u)] = bitcast<u32>(_e3775);
                        storage_0_2_[(_e3628 + 5u)] = bitcast<u32>(_e3773);
                        storage_0_2_[(_e3628 + 6u)] = bitcast<u32>(_e3771);
                        storage_0_2_[(_e3628 + 7u)] = bitcast<u32>(_e3769);
                        storage_0_2_[(_e3628 + 8u)] = bitcast<u32>((((_e3625 - _e2199) * _e2111) + _e2199));
                        storage_0_2_[(_e3628 + 9u)] = bitcast<u32>((((_e3623 - _e2205) * _e2111) + _e2205));
                        storage_0_2_[(_e3628 + 10u)] = bitcast<u32>((((_e3621 - _e2211) * _e2111) + _e2211));
                        storage_0_2_[(_e3628 + 11u)] = 0u;
                    }
                    let _e3844 = exit_id;
                    if (_e3844 == 4u) {
                    }
                }
                let _e3848 = (_e2122 + 1u);
                if (_e3848 == _e11) {
                    break;
                } else {
                    painted_joint_u002e_sroa_u002e_0_u002e_0_2 = _e3848;
                    continue;
                }
            }
            let _e3855 = storage_0_0_[(_e8 | 9u)];
            let _e3856 = bitcast<f32>(_e3855);
            let _e3861 = (1f - _e3856);
            joint_u002e_sroa_u002e_0_u002e_0_8 = 0u;
            loop {
                let _e3865 = joint_u002e_sroa_u002e_0_u002e_0_8;
                let _e3868 = (((_e23 + _e11) + _e3865) * 12u);
                let _e3871 = storage_0_2_[_e3868];
                let _e3872 = bitcast<f32>(_e3871);
                let _e3874 = (_e3868 | 1u);
                let _e3877 = storage_0_2_[_e3874];
                let _e3878 = bitcast<f32>(_e3877);
                let _e3880 = (_e3868 | 2u);
                let _e3883 = storage_0_2_[_e3880];
                let _e3884 = bitcast<f32>(_e3883);
                let _e3886 = (_e3868 + 4u);
                let _e3889 = storage_0_2_[_e3886];
                let _e3890 = bitcast<f32>(_e3889);
                let _e3892 = (_e3868 + 5u);
                let _e3895 = storage_0_2_[_e3892];
                let _e3896 = bitcast<f32>(_e3895);
                let _e3898 = (_e3868 + 6u);
                let _e3901 = storage_0_2_[_e3898];
                let _e3902 = bitcast<f32>(_e3901);
                let _e3904 = (_e3868 + 7u);
                let _e3907 = storage_0_2_[_e3904];
                let _e3908 = bitcast<f32>(_e3907);
                let _e3910 = (_e3868 + 8u);
                let _e3913 = storage_0_2_[_e3910];
                let _e3914 = bitcast<f32>(_e3913);
                let _e3916 = (_e3868 + 9u);
                let _e3919 = storage_0_2_[_e3916];
                let _e3920 = bitcast<f32>(_e3919);
                let _e3922 = (_e3868 + 10u);
                let _e3925 = storage_0_2_[_e3922];
                let _e3926 = bitcast<f32>(_e3925);
                let _e3929 = ((_e3865 + _e23) * 12u);
                let _e3932 = storage_0_2_[_e3929];
                let _e3938 = storage_0_2_[(_e3929 | 1u)];
                let _e3944 = storage_0_2_[(_e3929 | 2u)];
                let _e3950 = storage_0_2_[(_e3929 + 4u)];
                let _e3951 = bitcast<f32>(_e3950);
                let _e3956 = storage_0_2_[(_e3929 + 5u)];
                let _e3957 = bitcast<f32>(_e3956);
                let _e3962 = storage_0_2_[(_e3929 + 6u)];
                let _e3963 = bitcast<f32>(_e3962);
                let _e3968 = storage_0_2_[(_e3929 + 7u)];
                let _e3969 = bitcast<f32>(_e3968);
                let _e3974 = storage_0_2_[(_e3929 + 8u)];
                let _e3980 = storage_0_2_[(_e3929 + 9u)];
                let _e3986 = storage_0_2_[(_e3929 + 10u)];
                let _e4003 = ((((_e3890 * _e3951) + (_e3896 * _e3957)) + (_e3902 * _e3963)) + (_e3908 * _e3969));
                if (_e4003 < 0f) {
                    ew_u002e_sroa_u002e_0_u002e_0_7 = -(_e3969);
                    ez_u002e_sroa_u002e_0_u002e_0_7 = -(_e3963);
                    ey_u002e_sroa_u002e_0_u002e_0_7 = -(_e3957);
                    ex_u002e_sroa_u002e_0_u002e_0_7 = -(_e3951);
                    dot_u002e_sroa_u002e_0_u002e_0_7 = -(_e4003);
                } else {
                    ew_u002e_sroa_u002e_0_u002e_0_7 = _e3969;
                    ez_u002e_sroa_u002e_0_u002e_0_7 = _e3963;
                    ey_u002e_sroa_u002e_0_u002e_0_7 = _e3957;
                    ex_u002e_sroa_u002e_0_u002e_0_7 = _e3951;
                    dot_u002e_sroa_u002e_0_u002e_0_7 = _e4003;
                }
                let _e4022 = ew_u002e_sroa_u002e_0_u002e_0_7;
                let _e4024 = ez_u002e_sroa_u002e_0_u002e_0_7;
                let _e4026 = ey_u002e_sroa_u002e_0_u002e_0_7;
                let _e4028 = ex_u002e_sroa_u002e_0_u002e_0_7;
                let _e4030 = dot_u002e_sroa_u002e_0_u002e_0_7;
                if (_e4030 > 0.9999999f) {
                    let _e4035 = ((_e3861 * _e3890) + (_e4028 * _e3856));
                    let _e4038 = ((_e3861 * _e3896) + (_e4026 * _e3856));
                    let _e4041 = ((_e3861 * _e3902) + (_e4024 * _e3856));
                    let _e4044 = ((_e3861 * _e3908) + (_e4022 * _e3856));
                    let _e4054 = (1f / sqrt(((_e4044 * _e4044) + ((_e4041 * _e4041) + ((_e4038 * _e4038) + (_e4035 * _e4035))))));
                    w_u002e_sroa_u002e_0_u002e_0_3 = (_e4044 * _e4054);
                    z_u002e_sroa_u002e_0_u002e_0_3 = (_e4041 * _e4054);
                    y_u002e_sroa_u002e_0_u002e_0_3 = (_e4038 * _e4054);
                    x_u002e_sroa_u002e_0_u002e_0_3 = (_e4035 * _e4054);
                } else {
                    let _e4066 = abs(_e4030);
                    let _e4068 = (1f - _e4066);
                    let _e4096 = (sqrt(select(_e4068, 0f, (_e4068 < 0f))) * ((_e4066 * ((_e4066 * ((_e4066 * ((_e4066 * ((_e4066 * ((_e4066 * (0.00667009f - (_e4066 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                    let _e4099 = select(_e4096, (3.1415927f - _e4096), !((_e4030 >= 0f)));
                    let _e4101 = sin(((1f - _e3856) * _e4099));
                    let _e4103 = sin((_e4099 * _e3856));
                    let _e4106 = (1f / sin(_e4099));
                    w_u002e_sroa_u002e_0_u002e_0_3 = (((_e4101 * _e3908) + (_e4022 * _e4103)) * _e4106);
                    z_u002e_sroa_u002e_0_u002e_0_3 = (((_e4101 * _e3902) + (_e4024 * _e4103)) * _e4106);
                    y_u002e_sroa_u002e_0_u002e_0_3 = (((_e4101 * _e3896) + (_e4026 * _e4103)) * _e4106);
                    x_u002e_sroa_u002e_0_u002e_0_3 = (((_e4101 * _e3890) + (_e4028 * _e4103)) * _e4106);
                }
                let _e4128 = w_u002e_sroa_u002e_0_u002e_0_3;
                let _e4130 = z_u002e_sroa_u002e_0_u002e_0_3;
                let _e4132 = y_u002e_sroa_u002e_0_u002e_0_3;
                let _e4134 = x_u002e_sroa_u002e_0_u002e_0_3;
                storage_0_2_[_e3868] = bitcast<u32>((((bitcast<f32>(_e3932) - _e3872) * _e3856) + _e3872));
                storage_0_2_[_e3874] = bitcast<u32>((((bitcast<f32>(_e3938) - _e3878) * _e3856) + _e3878));
                storage_0_2_[_e3880] = bitcast<u32>((((bitcast<f32>(_e3944) - _e3884) * _e3856) + _e3884));
                storage_0_2_[(_e3868 | 3u)] = 0u;
                storage_0_2_[_e3886] = bitcast<u32>(_e4134);
                storage_0_2_[_e3892] = bitcast<u32>(_e4132);
                storage_0_2_[_e3898] = bitcast<u32>(_e4130);
                storage_0_2_[_e3904] = bitcast<u32>(_e4128);
                storage_0_2_[_e3910] = bitcast<u32>((((bitcast<f32>(_e3974) - _e3914) * _e3856) + _e3914));
                storage_0_2_[_e3916] = bitcast<u32>((((bitcast<f32>(_e3980) - _e3920) * _e3856) + _e3920));
                storage_0_2_[_e3922] = bitcast<u32>((((bitcast<f32>(_e3986) - _e3926) * _e3856) + _e3926));
                storage_0_2_[(_e3868 + 11u)] = 0u;
                let _e4185 = (_e3865 + 1u);
                if (_e4185 == _e11) {
                    break;
                } else {
                    joint_u002e_sroa_u002e_0_u002e_0_8 = _e4185;
                    continue;
                }
            }
            joint_u002e_sroa_u002e_0_u002e_0_5 = 0u;
            loop {
                let _e4206 = joint_u002e_sroa_u002e_0_u002e_0_5;
                let _e4209 = (((_e23 + _e11) + _e4206) * 12u);
                let _e4212 = storage_0_2_[_e4209];
                let _e4217 = storage_0_2_[(_e4209 | 1u)];
                let _e4222 = storage_0_2_[(_e4209 | 2u)];
                let _e4227 = storage_0_2_[(_e4209 + 4u)];
                let _e4232 = storage_0_2_[(_e4209 + 5u)];
                let _e4237 = storage_0_2_[(_e4209 + 6u)];
                let _e4242 = storage_0_2_[(_e4209 + 7u)];
                let _e4247 = storage_0_2_[(_e4209 + 8u)];
                let _e4252 = storage_0_2_[(_e4209 + 9u)];
                let _e4257 = storage_0_2_[(_e4209 + 10u)];
                let _e4260 = ((_e4206 + _e23) * 12u);
                storage_0_2_[_e4260] = _e4212;
                storage_0_2_[(_e4260 | 1u)] = _e4217;
                storage_0_2_[(_e4260 | 2u)] = _e4222;
                storage_0_2_[(_e4260 | 3u)] = 0u;
                storage_0_2_[(_e4260 + 4u)] = _e4227;
                storage_0_2_[(_e4260 + 5u)] = _e4232;
                storage_0_2_[(_e4260 + 6u)] = _e4237;
                storage_0_2_[(_e4260 + 7u)] = _e4242;
                storage_0_2_[(_e4260 + 8u)] = _e4247;
                storage_0_2_[(_e4260 + 9u)] = _e4252;
                storage_0_2_[(_e4260 + 10u)] = _e4257;
                storage_0_2_[(_e4260 + 11u)] = 0u;
                let _e4310 = (_e4206 + 1u);
                if (_e4310 == _e11) {
                    break;
                } else {
                    joint_u002e_sroa_u002e_0_u002e_0_5 = _e4310;
                    continue;
                }
            }
        }
        let _e4317 = storage_0_0_[(_e8 | 5u)];
        if ((_e4317 & 2u) == 0u) {
        } else {
            let _e4326 = storage_0_0_[(_e8 | 10u)];
            let _e4327 = bitcast<f32>(_e4326);
            let _e4331 = storage_0_1_[10u];
            let _e4336 = storage_0_0_[(_e8 | 11u)];
            let _e4340 = (1f - _e4327);
            let _e4342 = (_e4340 * 0f);
            joint_u002e_sroa_u002e_0_u002e_0_10 = 0u;
            loop {
                let _e4348 = joint_u002e_sroa_u002e_0_u002e_0_10;
                let _e4351 = ((_e4348 + _e23) * 12u);
                let _e4354 = storage_0_2_[_e4351];
                let _e4357 = (_e4351 | 1u);
                let _e4360 = storage_0_2_[_e4357];
                let _e4363 = (_e4351 | 2u);
                let _e4366 = storage_0_2_[_e4363];
                let _e4369 = (_e4351 + 4u);
                let _e4372 = storage_0_2_[_e4369];
                let _e4373 = bitcast<f32>(_e4372);
                let _e4375 = (_e4351 + 5u);
                let _e4378 = storage_0_2_[_e4375];
                let _e4379 = bitcast<f32>(_e4378);
                let _e4381 = (_e4351 + 6u);
                let _e4384 = storage_0_2_[_e4381];
                let _e4385 = bitcast<f32>(_e4384);
                let _e4387 = (_e4351 + 7u);
                let _e4390 = storage_0_2_[_e4387];
                let _e4391 = bitcast<f32>(_e4390);
                let _e4393 = (_e4351 + 8u);
                let _e4396 = storage_0_2_[_e4393];
                let _e4399 = (_e4351 + 9u);
                let _e4402 = storage_0_2_[_e4399];
                let _e4405 = (_e4351 + 10u);
                let _e4408 = storage_0_2_[_e4405];
                let _e4413 = (((_e4348 + _e4336) * 12u) + _e4331);
                let _e4416 = storage_0_1_[_e4413];
                let _e4422 = storage_0_1_[(_e4413 + 1u)];
                let _e4428 = storage_0_1_[(_e4413 + 2u)];
                let _e4434 = storage_0_1_[(_e4413 + 4u)];
                let _e4435 = bitcast<f32>(_e4434);
                let _e4440 = storage_0_1_[(_e4413 + 5u)];
                let _e4441 = bitcast<f32>(_e4440);
                let _e4446 = storage_0_1_[(_e4413 + 6u)];
                let _e4447 = bitcast<f32>(_e4446);
                let _e4452 = storage_0_1_[(_e4413 + 7u)];
                let _e4453 = bitcast<f32>(_e4452);
                let _e4458 = storage_0_1_[(_e4413 + 8u)];
                let _e4464 = storage_0_1_[(_e4413 + 9u)];
                let _e4470 = storage_0_1_[(_e4413 + 10u)];
                let _e4492 = ((((_e4435 * 0f) + (_e4441 * 0f)) + (_e4447 * 0f)) + _e4453);
                if (_e4492 < 0f) {
                    ew_u002e_sroa_u002e_0_u002e_0_14 = -(_e4453);
                    ez_u002e_sroa_u002e_0_u002e_0_14 = -(_e4447);
                    ey_u002e_sroa_u002e_0_u002e_0_14 = -(_e4441);
                    ex_u002e_sroa_u002e_0_u002e_0_14 = -(_e4435);
                    dot_u002e_sroa_u002e_0_u002e_0_14 = -(_e4492);
                } else {
                    ew_u002e_sroa_u002e_0_u002e_0_14 = _e4453;
                    ez_u002e_sroa_u002e_0_u002e_0_14 = _e4447;
                    ey_u002e_sroa_u002e_0_u002e_0_14 = _e4441;
                    ex_u002e_sroa_u002e_0_u002e_0_14 = _e4435;
                    dot_u002e_sroa_u002e_0_u002e_0_14 = _e4492;
                }
                let _e4511 = ew_u002e_sroa_u002e_0_u002e_0_14;
                let _e4513 = ez_u002e_sroa_u002e_0_u002e_0_14;
                let _e4515 = ey_u002e_sroa_u002e_0_u002e_0_14;
                let _e4517 = ex_u002e_sroa_u002e_0_u002e_0_14;
                let _e4519 = dot_u002e_sroa_u002e_0_u002e_0_14;
                if (_e4519 > 0.9999999f) {
                    let _e4523 = (_e4342 + (_e4517 * _e4327));
                    let _e4525 = (_e4342 + (_e4515 * _e4327));
                    let _e4527 = (_e4342 + (_e4513 * _e4327));
                    let _e4529 = (_e4340 + (_e4511 * _e4327));
                    let _e4539 = (1f / sqrt(((_e4529 * _e4529) + ((_e4527 * _e4527) + ((_e4525 * _e4525) + (_e4523 * _e4523))))));
                    w_u002e_sroa_u002e_0_u002e_0_8 = (_e4529 * _e4539);
                    z_u002e_sroa_u002e_0_u002e_0_8 = (_e4527 * _e4539);
                    y_u002e_sroa_u002e_0_u002e_0_8 = (_e4525 * _e4539);
                    x_u002e_sroa_u002e_0_u002e_0_8 = (_e4523 * _e4539);
                } else {
                    let _e4551 = abs(_e4519);
                    let _e4553 = (1f - _e4551);
                    let _e4581 = (sqrt(select(_e4553, 0f, (_e4553 < 0f))) * ((_e4551 * ((_e4551 * ((_e4551 * ((_e4551 * ((_e4551 * ((_e4551 * (0.00667009f - (_e4551 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                    let _e4584 = select(_e4581, (3.1415927f - _e4581), !((_e4519 >= 0f)));
                    let _e4586 = sin(((1f - _e4327) * _e4584));
                    let _e4588 = sin((_e4584 * _e4327));
                    let _e4591 = (1f / sin(_e4584));
                    let _e4593 = (_e4586 * 0f);
                    w_u002e_sroa_u002e_0_u002e_0_8 = ((_e4586 + (_e4511 * _e4588)) * _e4591);
                    z_u002e_sroa_u002e_0_u002e_0_8 = ((_e4593 + (_e4513 * _e4588)) * _e4591);
                    y_u002e_sroa_u002e_0_u002e_0_8 = ((_e4593 + (_e4515 * _e4588)) * _e4591);
                    x_u002e_sroa_u002e_0_u002e_0_8 = ((_e4593 + (_e4517 * _e4588)) * _e4591);
                }
                let _e4611 = w_u002e_sroa_u002e_0_u002e_0_8;
                let _e4613 = z_u002e_sroa_u002e_0_u002e_0_8;
                let _e4615 = y_u002e_sroa_u002e_0_u002e_0_8;
                let _e4617 = x_u002e_sroa_u002e_0_u002e_0_8;
                storage_0_2_[_e4351] = bitcast<u32>(((_e4327 * bitcast<f32>(_e4416)) + bitcast<f32>(_e4354)));
                storage_0_2_[_e4357] = bitcast<u32>(((_e4327 * bitcast<f32>(_e4422)) + bitcast<f32>(_e4360)));
                storage_0_2_[_e4363] = bitcast<u32>(((_e4327 * bitcast<f32>(_e4428)) + bitcast<f32>(_e4366)));
                storage_0_2_[(_e4351 | 3u)] = 0u;
                storage_0_2_[_e4369] = bitcast<u32>((((_e4615 * _e4385) + ((_e4611 * _e4373) + (_e4617 * _e4391))) - (_e4613 * _e4379)));
                storage_0_2_[_e4375] = bitcast<u32>(((_e4613 * _e4373) + ((_e4615 * _e4391) + ((_e4611 * _e4379) - (_e4617 * _e4385)))));
                storage_0_2_[_e4381] = bitcast<u32>(((_e4613 * _e4391) + (((_e4611 * _e4385) + (_e4617 * _e4379)) - (_e4615 * _e4373))));
                storage_0_2_[_e4387] = bitcast<u32>(((((_e4611 * _e4391) - (_e4617 * _e4373)) - (_e4615 * _e4379)) - (_e4613 * _e4385)));
                storage_0_2_[_e4393] = bitcast<u32>(((_e4327 * bitcast<f32>(_e4458)) + bitcast<f32>(_e4396)));
                storage_0_2_[_e4399] = bitcast<u32>(((_e4327 * bitcast<f32>(_e4464)) + bitcast<f32>(_e4402)));
                storage_0_2_[_e4405] = bitcast<u32>(((_e4327 * bitcast<f32>(_e4470)) + bitcast<f32>(_e4408)));
                storage_0_2_[(_e4351 + 11u)] = 0u;
                let _e4687 = (_e4348 + 1u);
                if (_e4687 == max(_e11, 1u)) {
                    break;
                } else {
                    joint_u002e_sroa_u002e_0_u002e_0_10 = _e4687;
                    continue;
                }
            }
        }
    } else {
        let _e4721 = storage_0_1_[7u];
        let _e4725 = storage_0_1_[8u];
        let _e4730 = storage_0_0_[(_e8 | 1u)];
        let _e4735 = storage_0_0_[(_e8 | 14u)];
        let _e4740 = storage_0_0_[(_e8 | 15u)];
        if (_e4740 == 0u) {
        } else {
            node_u002e_sroa_u002e_0_u002e_0_ = 0u;
            loop {
                let _e4749 = node_u002e_sroa_u002e_0_u002e_0_;
                let _e4753 = (((_e4749 + _e4735) << 4u) + _e4721);
                let _e4756 = storage_0_1_[_e4753];
                let _e4758 = (_e4749 + 2u);
                switch _e4756 {
                    case 0u: {
                        let _e4763 = storage_0_1_[(_e4753 + 1u)];
                        let _e4768 = storage_0_1_[(_e4753 + 5u)];
                        let _e4773 = storage_0_1_[(_e4753 + 6u)];
                        let _e4777 = storage_0_1_[0u];
                        let _e4781 = storage_0_1_[1u];
                        let _e4785 = storage_0_1_[2u];
                        let _e4789 = storage_0_1_[3u];
                        let _e4793 = storage_0_1_[4u];
                        let _e4796 = (_e4777 + (_e4763 << 2u));
                        let _e4801 = storage_0_1_[(_e4796 + 1u)];
                        let _e4806 = storage_0_1_[(_e4796 + 2u)];
                        joint_u002e_sroa_u002e_0_u002e_0_12 = 0u;
                        loop {
                            let _e4812 = joint_u002e_sroa_u002e_0_u002e_0_12;
                            let _e4816 = (((_e4812 + _e4730) * 12u) + _e4793);
                            let _e4819 = storage_0_1_[_e4816];
                            let _e4824 = storage_0_1_[(_e4816 + 1u)];
                            let _e4829 = storage_0_1_[(_e4816 + 2u)];
                            let _e4834 = storage_0_1_[(_e4816 + 4u)];
                            let _e4839 = storage_0_1_[(_e4816 + 5u)];
                            let _e4844 = storage_0_1_[(_e4816 + 6u)];
                            let _e4849 = storage_0_1_[(_e4816 + 7u)];
                            let _e4854 = storage_0_1_[(_e4816 + 8u)];
                            let _e4859 = storage_0_1_[(_e4816 + 9u)];
                            let _e4864 = storage_0_1_[(_e4816 + 10u)];
                            let _e4867 = ((((_e4758 * _e11) + _e23) + _e4812) * 12u);
                            storage_0_2_[_e4867] = _e4819;
                            storage_0_2_[(_e4867 | 1u)] = _e4824;
                            storage_0_2_[(_e4867 | 2u)] = _e4829;
                            storage_0_2_[(_e4867 | 3u)] = 0u;
                            storage_0_2_[(_e4867 + 4u)] = _e4834;
                            storage_0_2_[(_e4867 + 5u)] = _e4839;
                            storage_0_2_[(_e4867 + 6u)] = _e4844;
                            storage_0_2_[(_e4867 + 7u)] = _e4849;
                            storage_0_2_[(_e4867 + 8u)] = _e4854;
                            storage_0_2_[(_e4867 + 9u)] = _e4859;
                            storage_0_2_[(_e4867 + 10u)] = _e4864;
                            storage_0_2_[(_e4867 + 11u)] = 0u;
                            let _e4917 = (_e4812 + 1u);
                            if (_e4917 == _e11) {
                                break;
                            } else {
                                joint_u002e_sroa_u002e_0_u002e_0_12 = _e4917;
                                continue;
                            }
                        }
                        let _e4948 = bitcast<f32>(_e4768);
                        let _e4949 = bitcast<f32>(_e4773);
                        let _e4957 = (1f - _e4949);
                        painted_joint_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        loop {
                            let _e4961 = painted_joint_u002e_sroa_u002e_0_u002e_0_;
                            if (_e4801 == 0u) {
                            } else {
                                track_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                loop {
                                    let _e4965 = track_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e4969 = (((_e4965 + _e4806) * 12u) + _e4781);
                                    out_u002e_record_2 = _e4969;
                                    let _e4973 = storage_0_1_[_e4969];
                                    if (_e4973 == _e4961) {
                                        exit_id = 5u;
                                        break;
                                    } else {
                                        let _e4976 = (_e4965 + 1u);
                                        if (_e4976 == _e4801) {
                                            exit_id = 6u;
                                            break;
                                        } else {
                                            track_u002e_sroa_u002e_0_u002e_0_1 = _e4976;
                                            continue;
                                        }
                                    }
                                }
                                let _e4984 = out_u002e_record_2;
                                let _e4986 = exit_id;
                                if (_e4986 == 5u) {
                                    let _e4992 = (((_e4961 + _e4730) * 12u) + _e4793);
                                    let _e4995 = storage_0_1_[_e4992];
                                    let _e4996 = bitcast<f32>(_e4995);
                                    let _e5001 = storage_0_1_[(_e4992 + 1u)];
                                    let _e5002 = bitcast<f32>(_e5001);
                                    let _e5007 = storage_0_1_[(_e4992 + 2u)];
                                    let _e5008 = bitcast<f32>(_e5007);
                                    let _e5013 = storage_0_1_[(_e4992 + 4u)];
                                    let _e5014 = bitcast<f32>(_e5013);
                                    let _e5019 = storage_0_1_[(_e4992 + 5u)];
                                    let _e5020 = bitcast<f32>(_e5019);
                                    let _e5025 = storage_0_1_[(_e4992 + 6u)];
                                    let _e5026 = bitcast<f32>(_e5025);
                                    let _e5031 = storage_0_1_[(_e4992 + 7u)];
                                    let _e5032 = bitcast<f32>(_e5031);
                                    let _e5037 = storage_0_1_[(_e4992 + 8u)];
                                    let _e5038 = bitcast<f32>(_e5037);
                                    let _e5043 = storage_0_1_[(_e4992 + 9u)];
                                    let _e5044 = bitcast<f32>(_e5043);
                                    let _e5049 = storage_0_1_[(_e4992 + 10u)];
                                    let _e5050 = bitcast<f32>(_e5049);
                                    let _e5055 = storage_0_1_[(_e4984 + 10u)];
                                    if (_e5055 == 0u) {
                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_1 = _e4996;
                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_1 = _e5002;
                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_1 = _e5008;
                                    } else {
                                        let _e5065 = storage_0_1_[(_e4984 + 4u)];
                                        let _e5070 = storage_0_1_[(_e4984 + 5u)];
                                        let _e5075 = storage_0_1_[(_e4984 + 1u)];
                                        if (_e5070 == 0u) {
                                            upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_10 = 0u;
                                            _6_u002e_lcssa_10 = false;
                                        } else {
                                            upper_u002e_sroa_u002e_0_u002e_0_11 = 0u;
                                            loop {
                                                let _e5085 = upper_u002e_sroa_u002e_0_u002e_0_11;
                                                out_u002e_upper_u002e_sroa_u002e_0_u002e_0_6 = _e5085;
                                                let _e5093 = storage_0_1_[(((_e5085 + _e5065) * 12u) + _e4785)];
                                                let _e5096 = !((bitcast<f32>(_e5093) <= _e4948));
                                                out_u002e_8_6 = _e5096;
                                                if _e5096 {
                                                    upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_10 = _e5085;
                                                    _6_u002e_lcssa_10 = _e5096;
                                                    break;
                                                } else {
                                                    let _e5099 = (_e5085 + 1u);
                                                    if (_e5099 == _e5070) {
                                                        upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_10 = _e5070;
                                                        _6_u002e_lcssa_10 = _e5096;
                                                        break;
                                                    } else {
                                                        upper_u002e_sroa_u002e_0_u002e_0_11 = _e5099;
                                                        continue;
                                                    }
                                                }
                                            }
                                        }
                                        let _e5111 = upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_10;
                                        let _e5113 = _6_u002e_lcssa_10;
                                        if (_e5070 == 0u) {
                                            after_time_u002e_sroa_u002e_0_u002e_0_10 = 0f;
                                            before_time_u002e_sroa_u002e_0_u002e_0_10 = 0f;
                                        } else {
                                            let _e5126 = (_e5070 + 4294967295u);
                                            let _e5134 = storage_0_1_[(((min(select((_e5111 - 1u), 0u, (_e5111 < 1u)), _e5126) + _e5065) * 12u) + _e4785)];
                                            let _e5143 = storage_0_1_[(((min(_e5111, _e5126) + _e5065) * 12u) + _e4785)];
                                            after_time_u002e_sroa_u002e_0_u002e_0_10 = bitcast<f32>(_e5143);
                                            before_time_u002e_sroa_u002e_0_u002e_0_10 = bitcast<f32>(_e5134);
                                        }
                                        let _e5148 = after_time_u002e_sroa_u002e_0_u002e_0_10;
                                        let _e5150 = before_time_u002e_sroa_u002e_0_u002e_0_10;
                                        if ((_e5070 < 2u) | (_e5111 == 0u)) {
                                            _29_u002e_sroa_u002e_0_u002e_0_7 = 0u;
                                            _29_u002e_sroa_u002e_7_u002e_0_7 = 0u;
                                            _29_u002e_sroa_u002e_12_u002e_0_7 = 0f;
                                        } else {
                                            if _e5113 {
                                                let _e5162 = (_e5148 - _e5150);
                                                if (_e5162 > 0.000001f) {
                                                    alpha_u002e_sroa_u002e_0_u002e_0_7 = clamp(((_e4948 - _e5150) / _e5162), 0f, 1f);
                                                } else {
                                                    alpha_u002e_sroa_u002e_0_u002e_0_7 = 0f;
                                                }
                                                let _e5174 = alpha_u002e_sroa_u002e_0_u002e_0_7;
                                                _29_u002e_sroa_u002e_0_u002e_0_7 = (_e5111 + 4294967295u);
                                                _29_u002e_sroa_u002e_7_u002e_0_7 = _e5111;
                                                _29_u002e_sroa_u002e_12_u002e_0_7 = _e5174;
                                            } else {
                                                let _e5181 = (_e5070 + 4294967295u);
                                                _29_u002e_sroa_u002e_0_u002e_0_7 = _e5181;
                                                _29_u002e_sroa_u002e_7_u002e_0_7 = _e5181;
                                                _29_u002e_sroa_u002e_12_u002e_0_7 = 0f;
                                            }
                                        }
                                        let _e5187 = _29_u002e_sroa_u002e_0_u002e_0_7;
                                        let _e5189 = _29_u002e_sroa_u002e_7_u002e_0_7;
                                        let _e5191 = _29_u002e_sroa_u002e_12_u002e_0_7;
                                        let _e5195 = (((_e5187 + _e5065) * 12u) + _e4785);
                                        let _e5200 = storage_0_1_[(_e5195 + 1u)];
                                        let _e5201 = bitcast<f32>(_e5200);
                                        let _e5206 = storage_0_1_[(_e5195 + 2u)];
                                        let _e5207 = bitcast<f32>(_e5206);
                                        let _e5212 = storage_0_1_[(_e5195 + 3u)];
                                        let _e5213 = bitcast<f32>(_e5212);
                                        if ((_e5075 == 1u) | (_e5187 == _e5189)) {
                                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_1 = _e5201;
                                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_1 = _e5207;
                                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_1 = _e5213;
                                        } else {
                                            let _e5224 = (((_e5189 + _e5065) * 12u) + _e4785);
                                            let _e5229 = storage_0_1_[(_e5224 + 1u)];
                                            let _e5230 = bitcast<f32>(_e5229);
                                            let _e5235 = storage_0_1_[(_e5224 + 2u)];
                                            let _e5236 = bitcast<f32>(_e5235);
                                            let _e5241 = storage_0_1_[(_e5224 + 3u)];
                                            let _e5242 = bitcast<f32>(_e5241);
                                            switch _e5075 {
                                                case 2u: {
                                                    let _e5245 = storage_0_1_[_e5224];
                                                    let _e5249 = storage_0_1_[_e5195];
                                                    let _e5251 = (bitcast<f32>(_e5245) - bitcast<f32>(_e5249));
                                                    if !((_e5251 <= 0.000001f)) {
                                                        let _e5259 = storage_0_1_[(_e5195 + 8u)];
                                                        let _e5265 = storage_0_1_[(_e5224 + 4u)];
                                                        let _e5267 = (_e5191 * _e5191);
                                                        let _e5268 = (_e5191 * _e5267);
                                                        let _e5272 = (_e5267 * 3f);
                                                        let _e5275 = (((_e5268 * 2f) - _e5272) + 1f);
                                                        let _e5280 = (_e5191 + (_e5268 - (_e5267 * 2f)));
                                                        let _e5286 = (_e5272 - (_e5268 * 2f));
                                                        let _e5289 = (_e5268 - _e5267);
                                                        let _e5297 = storage_0_1_[(_e5195 + 9u)];
                                                        let _e5303 = storage_0_1_[(_e5224 + 5u)];
                                                        let _e5318 = storage_0_1_[(_e5195 + 10u)];
                                                        let _e5324 = storage_0_1_[(_e5224 + 6u)];
                                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_1 = ((_e5251 * (_e5289 * bitcast<f32>(_e5265))) + ((_e5286 * _e5230) + ((_e5275 * _e5201) + (_e5251 * (_e5280 * bitcast<f32>(_e5259))))));
                                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_1 = ((_e5251 * (_e5289 * bitcast<f32>(_e5303))) + ((_e5286 * _e5236) + ((_e5275 * _e5207) + (_e5251 * (_e5280 * bitcast<f32>(_e5297))))));
                                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_1 = ((_e5251 * (_e5289 * bitcast<f32>(_e5324))) + ((_e5286 * _e5242) + ((_e5275 * _e5213) + (_e5251 * (_e5280 * bitcast<f32>(_e5318))))));
                                                    } else {
                                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_1 = _e5201;
                                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_1 = _e5207;
                                                        pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_1 = _e5213;
                                                    }
                                                }
                                                case 0u: {
                                                    pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_1 = ((_e5191 * (_e5230 - _e5201)) + _e5201);
                                                    pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_1 = ((_e5191 * (_e5236 - _e5207)) + _e5207);
                                                    pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_1 = ((_e5191 * (_e5242 - _e5213)) + _e5213);
                                                }
                                                default: {
                                                    pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_1 = ((_e5191 * (_e5230 - _e5201)) + _e5201);
                                                    pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_1 = ((_e5191 * (_e5236 - _e5207)) + _e5207);
                                                    pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_1 = ((_e5191 * (_e5242 - _e5213)) + _e5213);
                                                }
                                            }
                                        }
                                    }
                                    let _e5366 = pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e5368 = pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_1;
                                    let _e5370 = pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_1;
                                    let _e5375 = storage_0_1_[(_e4984 + 11u)];
                                    if ((_e5375 & 1u) == 0u) {
                                        pose_u002e_sroa_u002e_0_u002e_0_1 = _e5014;
                                        pose_u002e_sroa_u002e_6_u002e_0_1 = _e5020;
                                        pose_u002e_sroa_u002e_9_u002e_0_1 = _e5026;
                                        pose_u002e_sroa_u002e_12_u002e_0_1 = _e5032;
                                    } else {
                                        let _e5388 = storage_0_1_[(_e4984 + 6u)];
                                        let _e5393 = storage_0_1_[(_e4984 + 7u)];
                                        let _e5398 = storage_0_1_[(_e4984 + 2u)];
                                        if (_e5393 == 0u) {
                                            upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0u;
                                            _6_u002e_lcssa = false;
                                        } else {
                                            upper_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                            loop {
                                                let _e5408 = upper_u002e_sroa_u002e_0_u002e_0_;
                                                out_u002e_upper_u002e_sroa_u002e_0_u002e_0_7 = _e5408;
                                                let _e5416 = storage_0_1_[(((_e5408 + _e5388) << 4u) + _e4789)];
                                                let _e5419 = !((bitcast<f32>(_e5416) <= _e4948));
                                                out_u002e_8_7 = _e5419;
                                                if _e5419 {
                                                    upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e5408;
                                                    _6_u002e_lcssa = _e5419;
                                                    break;
                                                } else {
                                                    let _e5422 = (_e5408 + 1u);
                                                    if (_e5422 == _e5393) {
                                                        upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e5393;
                                                        _6_u002e_lcssa = _e5419;
                                                        break;
                                                    } else {
                                                        upper_u002e_sroa_u002e_0_u002e_0_ = _e5422;
                                                        continue;
                                                    }
                                                }
                                            }
                                        }
                                        let _e5438 = upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                                        let _e5440 = _6_u002e_lcssa;
                                        if (_e5393 == 0u) {
                                            after_time_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                            before_time_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                        } else {
                                            let _e5453 = (_e5393 + 4294967295u);
                                            let _e5461 = storage_0_1_[(((min(select((_e5438 - 1u), 0u, (_e5438 < 1u)), _e5453) + _e5388) << 4u) + _e4789)];
                                            let _e5470 = storage_0_1_[(((min(_e5438, _e5453) + _e5388) << 4u) + _e4789)];
                                            after_time_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5470);
                                            before_time_u002e_sroa_u002e_0_u002e_0_ = bitcast<f32>(_e5461);
                                        }
                                        let _e5475 = after_time_u002e_sroa_u002e_0_u002e_0_;
                                        let _e5477 = before_time_u002e_sroa_u002e_0_u002e_0_;
                                        if ((_e5393 < 2u) | (_e5438 == 0u)) {
                                            _29_u002e_sroa_u002e_0_u002e_0_11 = 0u;
                                            _29_u002e_sroa_u002e_7_u002e_0_11 = 0u;
                                            _29_u002e_sroa_u002e_12_u002e_0_11 = 0f;
                                        } else {
                                            if _e5440 {
                                                let _e5489 = (_e5475 - _e5477);
                                                if (_e5489 > 0.000001f) {
                                                    alpha_u002e_sroa_u002e_0_u002e_0_11 = clamp(((_e4948 - _e5477) / _e5489), 0f, 1f);
                                                } else {
                                                    alpha_u002e_sroa_u002e_0_u002e_0_11 = 0f;
                                                }
                                                let _e5501 = alpha_u002e_sroa_u002e_0_u002e_0_11;
                                                _29_u002e_sroa_u002e_0_u002e_0_11 = (_e5438 + 4294967295u);
                                                _29_u002e_sroa_u002e_7_u002e_0_11 = _e5438;
                                                _29_u002e_sroa_u002e_12_u002e_0_11 = _e5501;
                                            } else {
                                                let _e5508 = (_e5393 + 4294967295u);
                                                _29_u002e_sroa_u002e_0_u002e_0_11 = _e5508;
                                                _29_u002e_sroa_u002e_7_u002e_0_11 = _e5508;
                                                _29_u002e_sroa_u002e_12_u002e_0_11 = 0f;
                                            }
                                        }
                                        let _e5514 = _29_u002e_sroa_u002e_0_u002e_0_11;
                                        let _e5516 = _29_u002e_sroa_u002e_7_u002e_0_11;
                                        let _e5518 = _29_u002e_sroa_u002e_12_u002e_0_11;
                                        let _e5522 = (((_e5514 + _e5388) << 4u) + _e4789);
                                        let _e5527 = storage_0_1_[(_e5522 + 1u)];
                                        let _e5528 = bitcast<f32>(_e5527);
                                        let _e5533 = storage_0_1_[(_e5522 + 2u)];
                                        let _e5534 = bitcast<f32>(_e5533);
                                        let _e5539 = storage_0_1_[(_e5522 + 3u)];
                                        let _e5540 = bitcast<f32>(_e5539);
                                        let _e5545 = storage_0_1_[(_e5522 + 4u)];
                                        let _e5546 = bitcast<f32>(_e5545);
                                        if ((_e5398 == 1u) | (_e5514 == _e5516)) {
                                            pose_u002e_sroa_u002e_0_u002e_0_1 = _e5528;
                                            pose_u002e_sroa_u002e_6_u002e_0_1 = _e5534;
                                            pose_u002e_sroa_u002e_9_u002e_0_1 = _e5540;
                                            pose_u002e_sroa_u002e_12_u002e_0_1 = _e5546;
                                        } else {
                                            let _e5558 = (((_e5516 + _e5388) << 4u) + _e4789);
                                            let _e5563 = storage_0_1_[(_e5558 + 1u)];
                                            let _e5564 = bitcast<f32>(_e5563);
                                            let _e5569 = storage_0_1_[(_e5558 + 2u)];
                                            let _e5570 = bitcast<f32>(_e5569);
                                            let _e5575 = storage_0_1_[(_e5558 + 3u)];
                                            let _e5576 = bitcast<f32>(_e5575);
                                            let _e5581 = storage_0_1_[(_e5558 + 4u)];
                                            let _e5582 = bitcast<f32>(_e5581);
                                            switch _e5398 {
                                                case 2u: {
                                                    let _e5585 = storage_0_1_[_e5558];
                                                    let _e5589 = storage_0_1_[_e5522];
                                                    let _e5591 = (bitcast<f32>(_e5585) - bitcast<f32>(_e5589));
                                                    if !((_e5591 <= 0.000001f)) {
                                                        let _e5599 = storage_0_1_[(_e5522 + 9u)];
                                                        let _e5605 = storage_0_1_[(_e5522 + 10u)];
                                                        let _e5611 = storage_0_1_[(_e5522 + 11u)];
                                                        let _e5617 = storage_0_1_[(_e5522 + 12u)];
                                                        let _e5623 = storage_0_1_[(_e5558 + 5u)];
                                                        let _e5629 = storage_0_1_[(_e5558 + 6u)];
                                                        let _e5635 = storage_0_1_[(_e5558 + 7u)];
                                                        let _e5641 = storage_0_1_[(_e5558 + 8u)];
                                                        let _e5643 = (_e5518 * _e5518);
                                                        let _e5644 = (_e5518 * _e5643);
                                                        let _e5648 = (_e5643 * 3f);
                                                        let _e5651 = (((_e5644 * 2f) - _e5648) + 1f);
                                                        let _e5656 = (_e5518 + (_e5644 - (_e5643 * 2f)));
                                                        let _e5662 = (_e5648 - (_e5644 * 2f));
                                                        let _e5665 = (_e5644 - _e5643);
                                                        let _e5668 = (((_e5662 * _e5564) + ((_e5651 * _e5528) + (_e5591 * (_e5656 * bitcast<f32>(_e5599))))) + (_e5591 * (_e5665 * bitcast<f32>(_e5623))));
                                                        let _e5677 = (((_e5662 * _e5570) + ((_e5651 * _e5534) + (_e5591 * (_e5656 * bitcast<f32>(_e5605))))) + (_e5591 * (_e5665 * bitcast<f32>(_e5629))));
                                                        let _e5686 = (((_e5662 * _e5576) + ((_e5651 * _e5540) + (_e5591 * (_e5656 * bitcast<f32>(_e5611))))) + (_e5591 * (_e5665 * bitcast<f32>(_e5635))));
                                                        let _e5695 = (((_e5662 * _e5582) + ((_e5651 * _e5546) + (_e5591 * (_e5656 * bitcast<f32>(_e5617))))) + (_e5591 * (_e5665 * bitcast<f32>(_e5641))));
                                                        let _e5702 = ((((_e5668 * _e5668) + (_e5677 * _e5677)) + (_e5686 * _e5686)) + (_e5695 * _e5695));
                                                        let _e5703 = abs(_e5702);
                                                        let _e5705 = opaque_zero;
                                                        let _e5708 = bitcast<f32>((_e5705 ^ 2139095040u));
                                                        if ((_e5702 > 0.000000000001f) & ((_e5703 < _e5708) | (_e5703 > _e5708))) {
                                                            let _e5717 = (1f / sqrt(_e5702));
                                                            pose_u002e_sroa_u002e_0_u002e_0_1 = (_e5668 * _e5717);
                                                            pose_u002e_sroa_u002e_6_u002e_0_1 = (_e5677 * _e5717);
                                                            pose_u002e_sroa_u002e_9_u002e_0_1 = (_e5686 * _e5717);
                                                            pose_u002e_sroa_u002e_12_u002e_0_1 = (_e5695 * _e5717);
                                                        } else {
                                                            let _e5732 = ((((_e5528 * _e5564) + (_e5534 * _e5570)) + (_e5540 * _e5576)) + (_e5546 * _e5582));
                                                            if (_e5732 < 0f) {
                                                                ew_u002e_sroa_u002e_0_u002e_0_4 = -(_e5582);
                                                                ez_u002e_sroa_u002e_0_u002e_0_4 = -(_e5576);
                                                                ey_u002e_sroa_u002e_0_u002e_0_4 = -(_e5570);
                                                                ex_u002e_sroa_u002e_0_u002e_0_4 = -(_e5564);
                                                                dot_u002e_sroa_u002e_0_u002e_0_4 = -(_e5732);
                                                            } else {
                                                                ew_u002e_sroa_u002e_0_u002e_0_4 = _e5582;
                                                                ez_u002e_sroa_u002e_0_u002e_0_4 = _e5576;
                                                                ey_u002e_sroa_u002e_0_u002e_0_4 = _e5570;
                                                                ex_u002e_sroa_u002e_0_u002e_0_4 = _e5564;
                                                                dot_u002e_sroa_u002e_0_u002e_0_4 = _e5732;
                                                            }
                                                            let _e5751 = ew_u002e_sroa_u002e_0_u002e_0_4;
                                                            let _e5753 = ez_u002e_sroa_u002e_0_u002e_0_4;
                                                            let _e5755 = ey_u002e_sroa_u002e_0_u002e_0_4;
                                                            let _e5757 = ex_u002e_sroa_u002e_0_u002e_0_4;
                                                            let _e5759 = dot_u002e_sroa_u002e_0_u002e_0_4;
                                                            if (_e5759 > 0.9999999f) {
                                                                let _e5763 = (1f - _e5518);
                                                                let _e5766 = ((_e5763 * _e5528) + (_e5518 * _e5757));
                                                                let _e5769 = ((_e5763 * _e5534) + (_e5518 * _e5755));
                                                                let _e5772 = ((_e5763 * _e5540) + (_e5518 * _e5753));
                                                                let _e5775 = ((_e5763 * _e5546) + (_e5518 * _e5751));
                                                                let _e5785 = (1f / sqrt(((_e5775 * _e5775) + ((_e5772 * _e5772) + ((_e5769 * _e5769) + (_e5766 * _e5766))))));
                                                                pose_u002e_sroa_u002e_0_u002e_0_1 = (_e5766 * _e5785);
                                                                pose_u002e_sroa_u002e_6_u002e_0_1 = (_e5769 * _e5785);
                                                                pose_u002e_sroa_u002e_9_u002e_0_1 = (_e5772 * _e5785);
                                                                pose_u002e_sroa_u002e_12_u002e_0_1 = (_e5775 * _e5785);
                                                            } else {
                                                                let _e5797 = abs(_e5759);
                                                                let _e5799 = (1f - _e5797);
                                                                let _e5827 = (sqrt(select(_e5799, 0f, (_e5799 < 0f))) * ((_e5797 * ((_e5797 * ((_e5797 * ((_e5797 * ((_e5797 * ((_e5797 * (0.00667009f - (_e5797 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                                                                let _e5830 = select(_e5827, (3.1415927f - _e5827), !((_e5759 >= 0f)));
                                                                let _e5834 = sin(((1f - _e5518) * _e5830));
                                                                let _e5836 = sin((_e5518 * _e5830));
                                                                let _e5839 = (1f / sin(_e5830));
                                                                pose_u002e_sroa_u002e_0_u002e_0_1 = (((_e5834 * _e5528) + (_e5757 * _e5836)) * _e5839);
                                                                pose_u002e_sroa_u002e_6_u002e_0_1 = (((_e5834 * _e5534) + (_e5755 * _e5836)) * _e5839);
                                                                pose_u002e_sroa_u002e_9_u002e_0_1 = (((_e5834 * _e5540) + (_e5753 * _e5836)) * _e5839);
                                                                pose_u002e_sroa_u002e_12_u002e_0_1 = (((_e5834 * _e5546) + (_e5751 * _e5836)) * _e5839);
                                                            }
                                                        }
                                                    } else {
                                                        pose_u002e_sroa_u002e_0_u002e_0_1 = _e5528;
                                                        pose_u002e_sroa_u002e_6_u002e_0_1 = _e5534;
                                                        pose_u002e_sroa_u002e_9_u002e_0_1 = _e5540;
                                                        pose_u002e_sroa_u002e_12_u002e_0_1 = _e5546;
                                                    }
                                                }
                                                case 0u: {
                                                    let _e5870 = ((((_e5528 * _e5564) + (_e5534 * _e5570)) + (_e5540 * _e5576)) + (_e5546 * _e5582));
                                                    if (_e5870 < 0f) {
                                                        ew_u002e_sroa_u002e_0_u002e_0_20 = -(_e5582);
                                                        ez_u002e_sroa_u002e_0_u002e_0_20 = -(_e5576);
                                                        ey_u002e_sroa_u002e_0_u002e_0_20 = -(_e5570);
                                                        ex_u002e_sroa_u002e_0_u002e_0_20 = -(_e5564);
                                                        dot_u002e_sroa_u002e_0_u002e_0_20 = -(_e5870);
                                                    } else {
                                                        ew_u002e_sroa_u002e_0_u002e_0_20 = _e5582;
                                                        ez_u002e_sroa_u002e_0_u002e_0_20 = _e5576;
                                                        ey_u002e_sroa_u002e_0_u002e_0_20 = _e5570;
                                                        ex_u002e_sroa_u002e_0_u002e_0_20 = _e5564;
                                                        dot_u002e_sroa_u002e_0_u002e_0_20 = _e5870;
                                                    }
                                                    let _e5889 = ew_u002e_sroa_u002e_0_u002e_0_20;
                                                    let _e5891 = ez_u002e_sroa_u002e_0_u002e_0_20;
                                                    let _e5893 = ey_u002e_sroa_u002e_0_u002e_0_20;
                                                    let _e5895 = ex_u002e_sroa_u002e_0_u002e_0_20;
                                                    let _e5897 = dot_u002e_sroa_u002e_0_u002e_0_20;
                                                    if (_e5897 > 0.9999999f) {
                                                        let _e5901 = (1f - _e5518);
                                                        let _e5904 = ((_e5901 * _e5528) + (_e5518 * _e5895));
                                                        let _e5907 = ((_e5901 * _e5534) + (_e5518 * _e5893));
                                                        let _e5910 = ((_e5901 * _e5540) + (_e5518 * _e5891));
                                                        let _e5913 = ((_e5901 * _e5546) + (_e5518 * _e5889));
                                                        let _e5923 = (1f / sqrt(((_e5913 * _e5913) + ((_e5910 * _e5910) + ((_e5907 * _e5907) + (_e5904 * _e5904))))));
                                                        pose_u002e_sroa_u002e_0_u002e_0_1 = (_e5904 * _e5923);
                                                        pose_u002e_sroa_u002e_6_u002e_0_1 = (_e5907 * _e5923);
                                                        pose_u002e_sroa_u002e_9_u002e_0_1 = (_e5910 * _e5923);
                                                        pose_u002e_sroa_u002e_12_u002e_0_1 = (_e5913 * _e5923);
                                                    } else {
                                                        let _e5935 = abs(_e5897);
                                                        let _e5937 = (1f - _e5935);
                                                        let _e5965 = (sqrt(select(_e5937, 0f, (_e5937 < 0f))) * ((_e5935 * ((_e5935 * ((_e5935 * ((_e5935 * ((_e5935 * ((_e5935 * (0.00667009f - (_e5935 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                                                        let _e5968 = select(_e5965, (3.1415927f - _e5965), !((_e5897 >= 0f)));
                                                        let _e5972 = sin(((1f - _e5518) * _e5968));
                                                        let _e5974 = sin((_e5518 * _e5968));
                                                        let _e5977 = (1f / sin(_e5968));
                                                        pose_u002e_sroa_u002e_0_u002e_0_1 = (((_e5972 * _e5528) + (_e5895 * _e5974)) * _e5977);
                                                        pose_u002e_sroa_u002e_6_u002e_0_1 = (((_e5972 * _e5534) + (_e5893 * _e5974)) * _e5977);
                                                        pose_u002e_sroa_u002e_9_u002e_0_1 = (((_e5972 * _e5540) + (_e5891 * _e5974)) * _e5977);
                                                        pose_u002e_sroa_u002e_12_u002e_0_1 = (((_e5972 * _e5546) + (_e5889 * _e5974)) * _e5977);
                                                    }
                                                }
                                                default: {
                                                    let _e6004 = ((((_e5528 * _e5564) + (_e5534 * _e5570)) + (_e5540 * _e5576)) + (_e5546 * _e5582));
                                                    if (_e6004 < 0f) {
                                                        ew_u002e_sroa_u002e_0_u002e_0_19 = -(_e5582);
                                                        ez_u002e_sroa_u002e_0_u002e_0_19 = -(_e5576);
                                                        ey_u002e_sroa_u002e_0_u002e_0_19 = -(_e5570);
                                                        ex_u002e_sroa_u002e_0_u002e_0_19 = -(_e5564);
                                                        dot_u002e_sroa_u002e_0_u002e_0_19 = -(_e6004);
                                                    } else {
                                                        ew_u002e_sroa_u002e_0_u002e_0_19 = _e5582;
                                                        ez_u002e_sroa_u002e_0_u002e_0_19 = _e5576;
                                                        ey_u002e_sroa_u002e_0_u002e_0_19 = _e5570;
                                                        ex_u002e_sroa_u002e_0_u002e_0_19 = _e5564;
                                                        dot_u002e_sroa_u002e_0_u002e_0_19 = _e6004;
                                                    }
                                                    let _e6023 = ew_u002e_sroa_u002e_0_u002e_0_19;
                                                    let _e6025 = ez_u002e_sroa_u002e_0_u002e_0_19;
                                                    let _e6027 = ey_u002e_sroa_u002e_0_u002e_0_19;
                                                    let _e6029 = ex_u002e_sroa_u002e_0_u002e_0_19;
                                                    let _e6031 = dot_u002e_sroa_u002e_0_u002e_0_19;
                                                    if (_e6031 > 0.9999999f) {
                                                        let _e6035 = (1f - _e5518);
                                                        let _e6038 = ((_e6035 * _e5528) + (_e5518 * _e6029));
                                                        let _e6041 = ((_e6035 * _e5534) + (_e5518 * _e6027));
                                                        let _e6044 = ((_e6035 * _e5540) + (_e5518 * _e6025));
                                                        let _e6047 = ((_e6035 * _e5546) + (_e5518 * _e6023));
                                                        let _e6057 = (1f / sqrt(((_e6047 * _e6047) + ((_e6044 * _e6044) + ((_e6041 * _e6041) + (_e6038 * _e6038))))));
                                                        pose_u002e_sroa_u002e_0_u002e_0_1 = (_e6038 * _e6057);
                                                        pose_u002e_sroa_u002e_6_u002e_0_1 = (_e6041 * _e6057);
                                                        pose_u002e_sroa_u002e_9_u002e_0_1 = (_e6044 * _e6057);
                                                        pose_u002e_sroa_u002e_12_u002e_0_1 = (_e6047 * _e6057);
                                                    } else {
                                                        let _e6069 = abs(_e6031);
                                                        let _e6071 = (1f - _e6069);
                                                        let _e6099 = (sqrt(select(_e6071, 0f, (_e6071 < 0f))) * ((_e6069 * ((_e6069 * ((_e6069 * ((_e6069 * ((_e6069 * ((_e6069 * (0.00667009f - (_e6069 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                                                        let _e6102 = select(_e6099, (3.1415927f - _e6099), !((_e6031 >= 0f)));
                                                        let _e6106 = sin(((1f - _e5518) * _e6102));
                                                        let _e6108 = sin((_e5518 * _e6102));
                                                        let _e6111 = (1f / sin(_e6102));
                                                        pose_u002e_sroa_u002e_0_u002e_0_1 = (((_e6106 * _e5528) + (_e6029 * _e6108)) * _e6111);
                                                        pose_u002e_sroa_u002e_6_u002e_0_1 = (((_e6106 * _e5534) + (_e6027 * _e6108)) * _e6111);
                                                        pose_u002e_sroa_u002e_9_u002e_0_1 = (((_e6106 * _e5540) + (_e6025 * _e6108)) * _e6111);
                                                        pose_u002e_sroa_u002e_12_u002e_0_1 = (((_e6106 * _e5546) + (_e6023 * _e6108)) * _e6111);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    let _e6133 = pose_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e6135 = pose_u002e_sroa_u002e_6_u002e_0_1;
                                    let _e6137 = pose_u002e_sroa_u002e_9_u002e_0_1;
                                    let _e6139 = pose_u002e_sroa_u002e_12_u002e_0_1;
                                    if ((_e5375 & 2u) == 0u) {
                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_1 = _e5038;
                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_1 = _e5044;
                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_1 = _e5050;
                                    } else {
                                        let _e6151 = storage_0_1_[(_e4984 + 8u)];
                                        let _e6156 = storage_0_1_[(_e4984 + 9u)];
                                        let _e6161 = storage_0_1_[(_e4984 + 3u)];
                                        if (_e6156 == 0u) {
                                            upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_4 = 0u;
                                            _6_u002e_lcssa_4 = false;
                                        } else {
                                            upper_u002e_sroa_u002e_0_u002e_0_10 = 0u;
                                            loop {
                                                let _e6171 = upper_u002e_sroa_u002e_0_u002e_0_10;
                                                out_u002e_upper_u002e_sroa_u002e_0_u002e_0_8 = _e6171;
                                                let _e6179 = storage_0_1_[(((_e6171 + _e6151) * 12u) + _e4785)];
                                                let _e6182 = !((bitcast<f32>(_e6179) <= _e4948));
                                                out_u002e_8_8 = _e6182;
                                                if _e6182 {
                                                    upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_4 = _e6171;
                                                    _6_u002e_lcssa_4 = _e6182;
                                                    break;
                                                } else {
                                                    let _e6185 = (_e6171 + 1u);
                                                    if (_e6185 == _e6156) {
                                                        upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_4 = _e6156;
                                                        _6_u002e_lcssa_4 = _e6182;
                                                        break;
                                                    } else {
                                                        upper_u002e_sroa_u002e_0_u002e_0_10 = _e6185;
                                                        continue;
                                                    }
                                                }
                                            }
                                        }
                                        let _e6205 = upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_4;
                                        let _e6207 = _6_u002e_lcssa_4;
                                        if (_e6156 == 0u) {
                                            after_time_u002e_sroa_u002e_0_u002e_0_9 = 0f;
                                            before_time_u002e_sroa_u002e_0_u002e_0_9 = 0f;
                                        } else {
                                            let _e6220 = (_e6156 + 4294967295u);
                                            let _e6228 = storage_0_1_[(((min(select((_e6205 - 1u), 0u, (_e6205 < 1u)), _e6220) + _e6151) * 12u) + _e4785)];
                                            let _e6237 = storage_0_1_[(((min(_e6205, _e6220) + _e6151) * 12u) + _e4785)];
                                            after_time_u002e_sroa_u002e_0_u002e_0_9 = bitcast<f32>(_e6237);
                                            before_time_u002e_sroa_u002e_0_u002e_0_9 = bitcast<f32>(_e6228);
                                        }
                                        let _e6242 = after_time_u002e_sroa_u002e_0_u002e_0_9;
                                        let _e6244 = before_time_u002e_sroa_u002e_0_u002e_0_9;
                                        if ((_e6156 < 2u) | (_e6205 == 0u)) {
                                            _29_u002e_sroa_u002e_0_u002e_0_8 = 0u;
                                            _29_u002e_sroa_u002e_7_u002e_0_8 = 0u;
                                            _29_u002e_sroa_u002e_12_u002e_0_8 = 0f;
                                        } else {
                                            if _e6207 {
                                                let _e6256 = (_e6242 - _e6244);
                                                if (_e6256 > 0.000001f) {
                                                    alpha_u002e_sroa_u002e_0_u002e_0_8 = clamp(((_e4948 - _e6244) / _e6256), 0f, 1f);
                                                } else {
                                                    alpha_u002e_sroa_u002e_0_u002e_0_8 = 0f;
                                                }
                                                let _e6268 = alpha_u002e_sroa_u002e_0_u002e_0_8;
                                                _29_u002e_sroa_u002e_0_u002e_0_8 = (_e6205 + 4294967295u);
                                                _29_u002e_sroa_u002e_7_u002e_0_8 = _e6205;
                                                _29_u002e_sroa_u002e_12_u002e_0_8 = _e6268;
                                            } else {
                                                let _e6275 = (_e6156 + 4294967295u);
                                                _29_u002e_sroa_u002e_0_u002e_0_8 = _e6275;
                                                _29_u002e_sroa_u002e_7_u002e_0_8 = _e6275;
                                                _29_u002e_sroa_u002e_12_u002e_0_8 = 0f;
                                            }
                                        }
                                        let _e6281 = _29_u002e_sroa_u002e_0_u002e_0_8;
                                        let _e6283 = _29_u002e_sroa_u002e_7_u002e_0_8;
                                        let _e6285 = _29_u002e_sroa_u002e_12_u002e_0_8;
                                        let _e6289 = (((_e6281 + _e6151) * 12u) + _e4785);
                                        let _e6294 = storage_0_1_[(_e6289 + 1u)];
                                        let _e6295 = bitcast<f32>(_e6294);
                                        let _e6300 = storage_0_1_[(_e6289 + 2u)];
                                        let _e6301 = bitcast<f32>(_e6300);
                                        let _e6306 = storage_0_1_[(_e6289 + 3u)];
                                        let _e6307 = bitcast<f32>(_e6306);
                                        if ((_e6161 == 1u) | (_e6281 == _e6283)) {
                                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_1 = _e6295;
                                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_1 = _e6301;
                                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_1 = _e6307;
                                        } else {
                                            let _e6318 = (((_e6283 + _e6151) * 12u) + _e4785);
                                            let _e6323 = storage_0_1_[(_e6318 + 1u)];
                                            let _e6324 = bitcast<f32>(_e6323);
                                            let _e6329 = storage_0_1_[(_e6318 + 2u)];
                                            let _e6330 = bitcast<f32>(_e6329);
                                            let _e6335 = storage_0_1_[(_e6318 + 3u)];
                                            let _e6336 = bitcast<f32>(_e6335);
                                            switch _e6161 {
                                                case 2u: {
                                                    let _e6339 = storage_0_1_[_e6318];
                                                    let _e6343 = storage_0_1_[_e6289];
                                                    let _e6345 = (bitcast<f32>(_e6339) - bitcast<f32>(_e6343));
                                                    if !((_e6345 <= 0.000001f)) {
                                                        let _e6353 = storage_0_1_[(_e6289 + 8u)];
                                                        let _e6359 = storage_0_1_[(_e6318 + 4u)];
                                                        let _e6361 = (_e6285 * _e6285);
                                                        let _e6362 = (_e6285 * _e6361);
                                                        let _e6366 = (_e6361 * 3f);
                                                        let _e6369 = (((_e6362 * 2f) - _e6366) + 1f);
                                                        let _e6374 = (_e6285 + (_e6362 - (_e6361 * 2f)));
                                                        let _e6380 = (_e6366 - (_e6362 * 2f));
                                                        let _e6383 = (_e6362 - _e6361);
                                                        let _e6391 = storage_0_1_[(_e6289 + 9u)];
                                                        let _e6397 = storage_0_1_[(_e6318 + 5u)];
                                                        let _e6412 = storage_0_1_[(_e6289 + 10u)];
                                                        let _e6418 = storage_0_1_[(_e6318 + 6u)];
                                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_1 = ((_e6345 * (_e6383 * bitcast<f32>(_e6359))) + ((_e6380 * _e6324) + ((_e6369 * _e6295) + (_e6345 * (_e6374 * bitcast<f32>(_e6353))))));
                                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_1 = ((_e6345 * (_e6383 * bitcast<f32>(_e6397))) + ((_e6380 * _e6330) + ((_e6369 * _e6301) + (_e6345 * (_e6374 * bitcast<f32>(_e6391))))));
                                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_1 = ((_e6345 * (_e6383 * bitcast<f32>(_e6418))) + ((_e6380 * _e6336) + ((_e6369 * _e6307) + (_e6345 * (_e6374 * bitcast<f32>(_e6412))))));
                                                    } else {
                                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_1 = _e6295;
                                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_1 = _e6301;
                                                        pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_1 = _e6307;
                                                    }
                                                }
                                                case 0u: {
                                                    pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_1 = ((_e6285 * (_e6324 - _e6295)) + _e6295);
                                                    pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_1 = ((_e6285 * (_e6330 - _e6301)) + _e6301);
                                                    pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_1 = ((_e6285 * (_e6336 - _e6307)) + _e6307);
                                                }
                                                default: {
                                                    pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_1 = ((_e6285 * (_e6324 - _e6295)) + _e6295);
                                                    pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_1 = ((_e6285 * (_e6330 - _e6301)) + _e6301);
                                                    pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_1 = ((_e6285 * (_e6336 - _e6307)) + _e6307);
                                                }
                                            }
                                        }
                                    }
                                    let _e6460 = pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_1;
                                    let _e6462 = pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_1;
                                    let _e6464 = pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_1;
                                    let _e6467 = ((((_e4758 * _e11) + _e23) + _e4961) * 12u);
                                    let _e6483 = ((((_e6133 * _e5014) + (_e6135 * _e5020)) + (_e6137 * _e5026)) + (_e6139 * _e5032));
                                    if (_e6483 < 0f) {
                                        ew_u002e_sroa_u002e_0_u002e_0_9 = -(_e6139);
                                        ez_u002e_sroa_u002e_0_u002e_0_9 = -(_e6137);
                                        ey_u002e_sroa_u002e_0_u002e_0_9 = -(_e6135);
                                        ex_u002e_sroa_u002e_0_u002e_0_9 = -(_e6133);
                                        dot_u002e_sroa_u002e_0_u002e_0_9 = -(_e6483);
                                    } else {
                                        ew_u002e_sroa_u002e_0_u002e_0_9 = _e6139;
                                        ez_u002e_sroa_u002e_0_u002e_0_9 = _e6137;
                                        ey_u002e_sroa_u002e_0_u002e_0_9 = _e6135;
                                        ex_u002e_sroa_u002e_0_u002e_0_9 = _e6133;
                                        dot_u002e_sroa_u002e_0_u002e_0_9 = _e6483;
                                    }
                                    let _e6502 = ew_u002e_sroa_u002e_0_u002e_0_9;
                                    let _e6504 = ez_u002e_sroa_u002e_0_u002e_0_9;
                                    let _e6506 = ey_u002e_sroa_u002e_0_u002e_0_9;
                                    let _e6508 = ex_u002e_sroa_u002e_0_u002e_0_9;
                                    let _e6510 = dot_u002e_sroa_u002e_0_u002e_0_9;
                                    if (_e6510 > 0.9999999f) {
                                        let _e6515 = ((_e4957 * _e5014) + (_e6508 * _e4949));
                                        let _e6518 = ((_e4957 * _e5020) + (_e6506 * _e4949));
                                        let _e6521 = ((_e4957 * _e5026) + (_e6504 * _e4949));
                                        let _e6524 = ((_e4957 * _e5032) + (_e6502 * _e4949));
                                        let _e6534 = (1f / sqrt(((_e6524 * _e6524) + ((_e6521 * _e6521) + ((_e6518 * _e6518) + (_e6515 * _e6515))))));
                                        w_u002e_sroa_u002e_0_u002e_0_5 = (_e6524 * _e6534);
                                        z_u002e_sroa_u002e_0_u002e_0_5 = (_e6521 * _e6534);
                                        y_u002e_sroa_u002e_0_u002e_0_5 = (_e6518 * _e6534);
                                        x_u002e_sroa_u002e_0_u002e_0_5 = (_e6515 * _e6534);
                                    } else {
                                        let _e6546 = abs(_e6510);
                                        let _e6548 = (1f - _e6546);
                                        let _e6576 = (sqrt(select(_e6548, 0f, (_e6548 < 0f))) * ((_e6546 * ((_e6546 * ((_e6546 * ((_e6546 * ((_e6546 * ((_e6546 * (0.00667009f - (_e6546 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                                        let _e6579 = select(_e6576, (3.1415927f - _e6576), !((_e6510 >= 0f)));
                                        let _e6581 = sin(((1f - _e4949) * _e6579));
                                        let _e6583 = sin((_e6579 * _e4949));
                                        let _e6586 = (1f / sin(_e6579));
                                        w_u002e_sroa_u002e_0_u002e_0_5 = (((_e6581 * _e5032) + (_e6502 * _e6583)) * _e6586);
                                        z_u002e_sroa_u002e_0_u002e_0_5 = (((_e6581 * _e5026) + (_e6504 * _e6583)) * _e6586);
                                        y_u002e_sroa_u002e_0_u002e_0_5 = (((_e6581 * _e5020) + (_e6506 * _e6583)) * _e6586);
                                        x_u002e_sroa_u002e_0_u002e_0_5 = (((_e6581 * _e5014) + (_e6508 * _e6583)) * _e6586);
                                    }
                                    let _e6608 = w_u002e_sroa_u002e_0_u002e_0_5;
                                    let _e6610 = z_u002e_sroa_u002e_0_u002e_0_5;
                                    let _e6612 = y_u002e_sroa_u002e_0_u002e_0_5;
                                    let _e6614 = x_u002e_sroa_u002e_0_u002e_0_5;
                                    storage_0_2_[_e6467] = bitcast<u32>((((_e5366 - _e4996) * _e4949) + _e4996));
                                    storage_0_2_[(_e6467 | 1u)] = bitcast<u32>((((_e5368 - _e5002) * _e4949) + _e5002));
                                    storage_0_2_[(_e6467 | 2u)] = bitcast<u32>((((_e5370 - _e5008) * _e4949) + _e5008));
                                    storage_0_2_[(_e6467 | 3u)] = 0u;
                                    storage_0_2_[(_e6467 + 4u)] = bitcast<u32>(_e6614);
                                    storage_0_2_[(_e6467 + 5u)] = bitcast<u32>(_e6612);
                                    storage_0_2_[(_e6467 + 6u)] = bitcast<u32>(_e6610);
                                    storage_0_2_[(_e6467 + 7u)] = bitcast<u32>(_e6608);
                                    storage_0_2_[(_e6467 + 8u)] = bitcast<u32>((((_e6460 - _e5038) * _e4949) + _e5038));
                                    storage_0_2_[(_e6467 + 9u)] = bitcast<u32>((((_e6462 - _e5044) * _e4949) + _e5044));
                                    storage_0_2_[(_e6467 + 10u)] = bitcast<u32>((((_e6464 - _e5050) * _e4949) + _e5050));
                                    storage_0_2_[(_e6467 + 11u)] = 0u;
                                }
                                let _e6683 = exit_id;
                                if (_e6683 == 6u) {
                                }
                            }
                            let _e6687 = (_e4961 + 1u);
                            if (_e6687 == _e11) {
                                break;
                            } else {
                                painted_joint_u002e_sroa_u002e_0_u002e_0_ = _e6687;
                                continue;
                            }
                        }
                    }
                    case 1u, 2u, 3u: {
                        let _e6693 = storage_0_1_[4u];
                        joint_u002e_sroa_u002e_0_u002e_0_9 = 0u;
                        loop {
                            let _e6699 = joint_u002e_sroa_u002e_0_u002e_0_9;
                            let _e6703 = (((_e6699 + _e4730) * 12u) + _e6693);
                            let _e6706 = storage_0_1_[_e6703];
                            let _e6711 = storage_0_1_[(_e6703 + 1u)];
                            let _e6716 = storage_0_1_[(_e6703 + 2u)];
                            let _e6721 = storage_0_1_[(_e6703 + 4u)];
                            let _e6726 = storage_0_1_[(_e6703 + 5u)];
                            let _e6731 = storage_0_1_[(_e6703 + 6u)];
                            let _e6736 = storage_0_1_[(_e6703 + 7u)];
                            let _e6741 = storage_0_1_[(_e6703 + 8u)];
                            let _e6746 = storage_0_1_[(_e6703 + 9u)];
                            let _e6751 = storage_0_1_[(_e6703 + 10u)];
                            let _e6754 = ((((_e4758 * _e11) + _e23) + _e6699) * 12u);
                            storage_0_2_[_e6754] = _e6706;
                            storage_0_2_[(_e6754 | 1u)] = _e6711;
                            storage_0_2_[(_e6754 | 2u)] = _e6716;
                            storage_0_2_[(_e6754 | 3u)] = 0u;
                            storage_0_2_[(_e6754 + 4u)] = _e6721;
                            storage_0_2_[(_e6754 + 5u)] = _e6726;
                            storage_0_2_[(_e6754 + 6u)] = _e6731;
                            storage_0_2_[(_e6754 + 7u)] = _e6736;
                            storage_0_2_[(_e6754 + 8u)] = _e6741;
                            storage_0_2_[(_e6754 + 9u)] = _e6746;
                            storage_0_2_[(_e6754 + 10u)] = _e6751;
                            storage_0_2_[(_e6754 + 11u)] = 0u;
                            let _e6804 = (_e6699 + 1u);
                            if (_e6804 == _e11) {
                                break;
                            } else {
                                joint_u002e_sroa_u002e_0_u002e_0_9 = _e6804;
                                continue;
                            }
                        }
                        let _e6853 = storage_0_1_[(_e4753 + 3u)];
                        let _e6858 = storage_0_1_[(_e4753 + 4u)];
                        if (_e6858 == 0u) {
                        } else {
                            total_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            child_u002e_sroa_u002e_0_u002e_0_ = 0u;
                            loop {
                                let _e6868 = total_u002e_sroa_u002e_0_u002e_0_;
                                let _e6870 = child_u002e_sroa_u002e_0_u002e_0_;
                                let _e6874 = (((_e6870 + _e6853) << 2u) + _e4725);
                                let _e6877 = storage_0_1_[_e6874];
                                let _e6882 = storage_0_1_[(_e6874 + 1u)];
                                let _e6883 = bitcast<f32>(_e6882);
                                if (_e6883 > 0f) {
                                    let _e6886 = (_e6868 + _e6883);
                                    let _e6887 = (_e6883 / _e6886);
                                    let _e6895 = (1f - _e6887);
                                    joint_u002e_sroa_u002e_0_u002e_0_6 = 0u;
                                    loop {
                                        let _e6899 = joint_u002e_sroa_u002e_0_u002e_0_6;
                                        let _e6902 = ((((_e4758 * _e11) + _e23) + _e6899) * 12u);
                                        let _e6905 = storage_0_2_[_e6902];
                                        let _e6906 = bitcast<f32>(_e6905);
                                        let _e6908 = (_e6902 | 1u);
                                        let _e6911 = storage_0_2_[_e6908];
                                        let _e6912 = bitcast<f32>(_e6911);
                                        let _e6914 = (_e6902 | 2u);
                                        let _e6917 = storage_0_2_[_e6914];
                                        let _e6918 = bitcast<f32>(_e6917);
                                        let _e6920 = (_e6902 + 4u);
                                        let _e6923 = storage_0_2_[_e6920];
                                        let _e6924 = bitcast<f32>(_e6923);
                                        let _e6926 = (_e6902 + 5u);
                                        let _e6929 = storage_0_2_[_e6926];
                                        let _e6930 = bitcast<f32>(_e6929);
                                        let _e6932 = (_e6902 + 6u);
                                        let _e6935 = storage_0_2_[_e6932];
                                        let _e6936 = bitcast<f32>(_e6935);
                                        let _e6938 = (_e6902 + 7u);
                                        let _e6941 = storage_0_2_[_e6938];
                                        let _e6942 = bitcast<f32>(_e6941);
                                        let _e6944 = (_e6902 + 8u);
                                        let _e6947 = storage_0_2_[_e6944];
                                        let _e6948 = bitcast<f32>(_e6947);
                                        let _e6950 = (_e6902 + 9u);
                                        let _e6953 = storage_0_2_[_e6950];
                                        let _e6954 = bitcast<f32>(_e6953);
                                        let _e6956 = (_e6902 + 10u);
                                        let _e6959 = storage_0_2_[_e6956];
                                        let _e6960 = bitcast<f32>(_e6959);
                                        let _e6963 = (((((_e6877 + 2u) * _e11) + _e23) + _e6899) * 12u);
                                        let _e6966 = storage_0_2_[_e6963];
                                        let _e6972 = storage_0_2_[(_e6963 | 1u)];
                                        let _e6978 = storage_0_2_[(_e6963 | 2u)];
                                        let _e6984 = storage_0_2_[(_e6963 + 4u)];
                                        let _e6985 = bitcast<f32>(_e6984);
                                        let _e6990 = storage_0_2_[(_e6963 + 5u)];
                                        let _e6991 = bitcast<f32>(_e6990);
                                        let _e6996 = storage_0_2_[(_e6963 + 6u)];
                                        let _e6997 = bitcast<f32>(_e6996);
                                        let _e7002 = storage_0_2_[(_e6963 + 7u)];
                                        let _e7003 = bitcast<f32>(_e7002);
                                        let _e7008 = storage_0_2_[(_e6963 + 8u)];
                                        let _e7014 = storage_0_2_[(_e6963 + 9u)];
                                        let _e7020 = storage_0_2_[(_e6963 + 10u)];
                                        let _e7037 = ((((_e6924 * _e6985) + (_e6930 * _e6991)) + (_e6936 * _e6997)) + (_e6942 * _e7003));
                                        if (_e7037 < 0f) {
                                            ew_u002e_sroa_u002e_0_u002e_0_5 = -(_e7003);
                                            ez_u002e_sroa_u002e_0_u002e_0_5 = -(_e6997);
                                            ey_u002e_sroa_u002e_0_u002e_0_5 = -(_e6991);
                                            ex_u002e_sroa_u002e_0_u002e_0_5 = -(_e6985);
                                            dot_u002e_sroa_u002e_0_u002e_0_5 = -(_e7037);
                                        } else {
                                            ew_u002e_sroa_u002e_0_u002e_0_5 = _e7003;
                                            ez_u002e_sroa_u002e_0_u002e_0_5 = _e6997;
                                            ey_u002e_sroa_u002e_0_u002e_0_5 = _e6991;
                                            ex_u002e_sroa_u002e_0_u002e_0_5 = _e6985;
                                            dot_u002e_sroa_u002e_0_u002e_0_5 = _e7037;
                                        }
                                        let _e7056 = ew_u002e_sroa_u002e_0_u002e_0_5;
                                        let _e7058 = ez_u002e_sroa_u002e_0_u002e_0_5;
                                        let _e7060 = ey_u002e_sroa_u002e_0_u002e_0_5;
                                        let _e7062 = ex_u002e_sroa_u002e_0_u002e_0_5;
                                        let _e7064 = dot_u002e_sroa_u002e_0_u002e_0_5;
                                        if (_e7064 > 0.9999999f) {
                                            let _e7069 = ((_e6895 * _e6924) + (_e6887 * _e7062));
                                            let _e7072 = ((_e6895 * _e6930) + (_e6887 * _e7060));
                                            let _e7075 = ((_e6895 * _e6936) + (_e6887 * _e7058));
                                            let _e7078 = ((_e6895 * _e6942) + (_e6887 * _e7056));
                                            let _e7088 = (1f / sqrt(((_e7078 * _e7078) + ((_e7075 * _e7075) + ((_e7072 * _e7072) + (_e7069 * _e7069))))));
                                            w_u002e_sroa_u002e_0_u002e_0_1 = (_e7078 * _e7088);
                                            z_u002e_sroa_u002e_0_u002e_0_1 = (_e7075 * _e7088);
                                            y_u002e_sroa_u002e_0_u002e_0_1 = (_e7072 * _e7088);
                                            x_u002e_sroa_u002e_0_u002e_0_1 = (_e7069 * _e7088);
                                        } else {
                                            let _e7100 = abs(_e7064);
                                            let _e7102 = (1f - _e7100);
                                            let _e7130 = (sqrt(select(_e7102, 0f, (_e7102 < 0f))) * ((_e7100 * ((_e7100 * ((_e7100 * ((_e7100 * ((_e7100 * ((_e7100 * (0.00667009f - (_e7100 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                                            let _e7133 = select(_e7130, (3.1415927f - _e7130), !((_e7064 >= 0f)));
                                            let _e7135 = sin(((1f - _e6887) * _e7133));
                                            let _e7137 = sin((_e6887 * _e7133));
                                            let _e7140 = (1f / sin(_e7133));
                                            w_u002e_sroa_u002e_0_u002e_0_1 = (((_e7135 * _e6942) + (_e7056 * _e7137)) * _e7140);
                                            z_u002e_sroa_u002e_0_u002e_0_1 = (((_e7135 * _e6936) + (_e7058 * _e7137)) * _e7140);
                                            y_u002e_sroa_u002e_0_u002e_0_1 = (((_e7135 * _e6930) + (_e7060 * _e7137)) * _e7140);
                                            x_u002e_sroa_u002e_0_u002e_0_1 = (((_e7135 * _e6924) + (_e7062 * _e7137)) * _e7140);
                                        }
                                        let _e7162 = w_u002e_sroa_u002e_0_u002e_0_1;
                                        let _e7164 = z_u002e_sroa_u002e_0_u002e_0_1;
                                        let _e7166 = y_u002e_sroa_u002e_0_u002e_0_1;
                                        let _e7168 = x_u002e_sroa_u002e_0_u002e_0_1;
                                        storage_0_2_[_e6902] = bitcast<u32>(((_e6887 * (bitcast<f32>(_e6966) - _e6906)) + _e6906));
                                        storage_0_2_[_e6908] = bitcast<u32>(((_e6887 * (bitcast<f32>(_e6972) - _e6912)) + _e6912));
                                        storage_0_2_[_e6914] = bitcast<u32>(((_e6887 * (bitcast<f32>(_e6978) - _e6918)) + _e6918));
                                        storage_0_2_[(_e6902 | 3u)] = 0u;
                                        storage_0_2_[_e6920] = bitcast<u32>(_e7168);
                                        storage_0_2_[_e6926] = bitcast<u32>(_e7166);
                                        storage_0_2_[_e6932] = bitcast<u32>(_e7164);
                                        storage_0_2_[_e6938] = bitcast<u32>(_e7162);
                                        storage_0_2_[_e6944] = bitcast<u32>(((_e6887 * (bitcast<f32>(_e7008) - _e6948)) + _e6948));
                                        storage_0_2_[_e6950] = bitcast<u32>(((_e6887 * (bitcast<f32>(_e7014) - _e6954)) + _e6954));
                                        storage_0_2_[_e6956] = bitcast<u32>(((_e6887 * (bitcast<f32>(_e7020) - _e6960)) + _e6960));
                                        storage_0_2_[(_e6902 + 11u)] = 0u;
                                        let _e7219 = (_e6899 + 1u);
                                        if (_e7219 == _e11) {
                                            total_u002e_sroa_u002e_0_u002e_1_ = _e6886;
                                            break;
                                        } else {
                                            joint_u002e_sroa_u002e_0_u002e_0_6 = _e7219;
                                            continue;
                                        }
                                    }
                                } else {
                                    total_u002e_sroa_u002e_0_u002e_1_ = _e6868;
                                }
                                let _e7225 = total_u002e_sroa_u002e_0_u002e_1_;
                                let _e7227 = (_e6870 + 1u);
                                if (_e7227 == _e6858) {
                                    break;
                                } else {
                                    total_u002e_sroa_u002e_0_u002e_0_ = _e7225;
                                    child_u002e_sroa_u002e_0_u002e_0_ = _e7227;
                                    continue;
                                }
                            }
                        }
                    }
                    case 4u, 5u: {
                        let _e7235 = storage_0_1_[(_e4753 + 1u)];
                        let _e7240 = storage_0_1_[(_e4753 + 2u)];
                        joint_u002e_sroa_u002e_0_u002e_0_3 = 0u;
                        loop {
                            let _e7250 = joint_u002e_sroa_u002e_0_u002e_0_3;
                            let _e7253 = (((((_e7235 + 2u) * _e11) + _e23) + _e7250) * 12u);
                            let _e7256 = storage_0_2_[_e7253];
                            let _e7261 = storage_0_2_[(_e7253 | 1u)];
                            let _e7266 = storage_0_2_[(_e7253 | 2u)];
                            let _e7271 = storage_0_2_[(_e7253 + 4u)];
                            let _e7276 = storage_0_2_[(_e7253 + 5u)];
                            let _e7281 = storage_0_2_[(_e7253 + 6u)];
                            let _e7286 = storage_0_2_[(_e7253 + 7u)];
                            let _e7291 = storage_0_2_[(_e7253 + 8u)];
                            let _e7296 = storage_0_2_[(_e7253 + 9u)];
                            let _e7301 = storage_0_2_[(_e7253 + 10u)];
                            let _e7304 = ((((_e4758 * _e11) + _e23) + _e7250) * 12u);
                            storage_0_2_[_e7304] = _e7256;
                            storage_0_2_[(_e7304 | 1u)] = _e7261;
                            storage_0_2_[(_e7304 | 2u)] = _e7266;
                            storage_0_2_[(_e7304 | 3u)] = 0u;
                            storage_0_2_[(_e7304 + 4u)] = _e7271;
                            storage_0_2_[(_e7304 + 5u)] = _e7276;
                            storage_0_2_[(_e7304 + 6u)] = _e7281;
                            storage_0_2_[(_e7304 + 7u)] = _e7286;
                            storage_0_2_[(_e7304 + 8u)] = _e7291;
                            storage_0_2_[(_e7304 + 9u)] = _e7296;
                            storage_0_2_[(_e7304 + 10u)] = _e7301;
                            storage_0_2_[(_e7304 + 11u)] = 0u;
                            let _e7354 = (_e7250 + 1u);
                            if (_e7354 == _e11) {
                                break;
                            } else {
                                joint_u002e_sroa_u002e_0_u002e_0_3 = _e7354;
                                continue;
                            }
                        }
                        if (_e7240 == 4294967295u) {
                        } else {
                            joint_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                            loop {
                                let _e7408 = joint_u002e_sroa_u002e_0_u002e_0_2;
                                let _e7411 = (((((_e7240 + 2u) * _e11) + _e23) + _e7408) * 12u);
                                let _e7414 = storage_0_2_[_e7411];
                                let _e7419 = storage_0_2_[(_e7411 | 1u)];
                                let _e7424 = storage_0_2_[(_e7411 | 2u)];
                                let _e7429 = storage_0_2_[(_e7411 + 4u)];
                                let _e7434 = storage_0_2_[(_e7411 + 5u)];
                                let _e7439 = storage_0_2_[(_e7411 + 6u)];
                                let _e7444 = storage_0_2_[(_e7411 + 7u)];
                                let _e7449 = storage_0_2_[(_e7411 + 8u)];
                                let _e7454 = storage_0_2_[(_e7411 + 9u)];
                                let _e7459 = storage_0_2_[(_e7411 + 10u)];
                                let _e7462 = (((_e23 + _e11) + _e7408) * 12u);
                                storage_0_2_[_e7462] = _e7414;
                                storage_0_2_[(_e7462 | 1u)] = _e7419;
                                storage_0_2_[(_e7462 | 2u)] = _e7424;
                                storage_0_2_[(_e7462 | 3u)] = 0u;
                                storage_0_2_[(_e7462 + 4u)] = _e7429;
                                storage_0_2_[(_e7462 + 5u)] = _e7434;
                                storage_0_2_[(_e7462 + 6u)] = _e7439;
                                storage_0_2_[(_e7462 + 7u)] = _e7444;
                                storage_0_2_[(_e7462 + 8u)] = _e7449;
                                storage_0_2_[(_e7462 + 9u)] = _e7454;
                                storage_0_2_[(_e7462 + 10u)] = _e7459;
                                storage_0_2_[(_e7462 + 11u)] = 0u;
                                let _e7512 = (_e7408 + 1u);
                                if (_e7512 == _e11) {
                                    break;
                                } else {
                                    joint_u002e_sroa_u002e_0_u002e_0_2 = _e7512;
                                    continue;
                                }
                            }
                            let _e7519 = storage_0_1_[(_e4753 + 5u)];
                            let _e7520 = bitcast<f32>(_e7519);
                            let _e7526 = (1f - _e7520);
                            joint_u002e_sroa_u002e_0_u002e_0_7 = 0u;
                            loop {
                                let _e7530 = joint_u002e_sroa_u002e_0_u002e_0_7;
                                let _e7533 = (((_e23 + _e11) + _e7530) * 12u);
                                let _e7536 = storage_0_2_[_e7533];
                                let _e7537 = bitcast<f32>(_e7536);
                                let _e7539 = (_e7533 | 1u);
                                let _e7542 = storage_0_2_[_e7539];
                                let _e7543 = bitcast<f32>(_e7542);
                                let _e7545 = (_e7533 | 2u);
                                let _e7548 = storage_0_2_[_e7545];
                                let _e7549 = bitcast<f32>(_e7548);
                                let _e7551 = (_e7533 + 4u);
                                let _e7554 = storage_0_2_[_e7551];
                                let _e7555 = bitcast<f32>(_e7554);
                                let _e7557 = (_e7533 + 5u);
                                let _e7560 = storage_0_2_[_e7557];
                                let _e7561 = bitcast<f32>(_e7560);
                                let _e7563 = (_e7533 + 6u);
                                let _e7566 = storage_0_2_[_e7563];
                                let _e7567 = bitcast<f32>(_e7566);
                                let _e7569 = (_e7533 + 7u);
                                let _e7572 = storage_0_2_[_e7569];
                                let _e7573 = bitcast<f32>(_e7572);
                                let _e7575 = (_e7533 + 8u);
                                let _e7578 = storage_0_2_[_e7575];
                                let _e7579 = bitcast<f32>(_e7578);
                                let _e7581 = (_e7533 + 9u);
                                let _e7584 = storage_0_2_[_e7581];
                                let _e7585 = bitcast<f32>(_e7584);
                                let _e7587 = (_e7533 + 10u);
                                let _e7590 = storage_0_2_[_e7587];
                                let _e7591 = bitcast<f32>(_e7590);
                                let _e7594 = ((((_e4758 * _e11) + _e23) + _e7530) * 12u);
                                let _e7597 = storage_0_2_[_e7594];
                                let _e7603 = storage_0_2_[(_e7594 | 1u)];
                                let _e7609 = storage_0_2_[(_e7594 | 2u)];
                                let _e7615 = storage_0_2_[(_e7594 + 4u)];
                                let _e7616 = bitcast<f32>(_e7615);
                                let _e7621 = storage_0_2_[(_e7594 + 5u)];
                                let _e7622 = bitcast<f32>(_e7621);
                                let _e7627 = storage_0_2_[(_e7594 + 6u)];
                                let _e7628 = bitcast<f32>(_e7627);
                                let _e7633 = storage_0_2_[(_e7594 + 7u)];
                                let _e7634 = bitcast<f32>(_e7633);
                                let _e7639 = storage_0_2_[(_e7594 + 8u)];
                                let _e7645 = storage_0_2_[(_e7594 + 9u)];
                                let _e7651 = storage_0_2_[(_e7594 + 10u)];
                                let _e7668 = ((((_e7555 * _e7616) + (_e7561 * _e7622)) + (_e7567 * _e7628)) + (_e7573 * _e7634));
                                if (_e7668 < 0f) {
                                    ew_u002e_sroa_u002e_0_u002e_0_6 = -(_e7634);
                                    ez_u002e_sroa_u002e_0_u002e_0_6 = -(_e7628);
                                    ey_u002e_sroa_u002e_0_u002e_0_6 = -(_e7622);
                                    ex_u002e_sroa_u002e_0_u002e_0_6 = -(_e7616);
                                    dot_u002e_sroa_u002e_0_u002e_0_6 = -(_e7668);
                                } else {
                                    ew_u002e_sroa_u002e_0_u002e_0_6 = _e7634;
                                    ez_u002e_sroa_u002e_0_u002e_0_6 = _e7628;
                                    ey_u002e_sroa_u002e_0_u002e_0_6 = _e7622;
                                    ex_u002e_sroa_u002e_0_u002e_0_6 = _e7616;
                                    dot_u002e_sroa_u002e_0_u002e_0_6 = _e7668;
                                }
                                let _e7687 = ew_u002e_sroa_u002e_0_u002e_0_6;
                                let _e7689 = ez_u002e_sroa_u002e_0_u002e_0_6;
                                let _e7691 = ey_u002e_sroa_u002e_0_u002e_0_6;
                                let _e7693 = ex_u002e_sroa_u002e_0_u002e_0_6;
                                let _e7695 = dot_u002e_sroa_u002e_0_u002e_0_6;
                                if (_e7695 > 0.9999999f) {
                                    let _e7700 = ((_e7526 * _e7555) + (_e7693 * _e7520));
                                    let _e7703 = ((_e7526 * _e7561) + (_e7691 * _e7520));
                                    let _e7706 = ((_e7526 * _e7567) + (_e7689 * _e7520));
                                    let _e7709 = ((_e7526 * _e7573) + (_e7687 * _e7520));
                                    let _e7719 = (1f / sqrt(((_e7709 * _e7709) + ((_e7706 * _e7706) + ((_e7703 * _e7703) + (_e7700 * _e7700))))));
                                    w_u002e_sroa_u002e_0_u002e_0_2 = (_e7709 * _e7719);
                                    z_u002e_sroa_u002e_0_u002e_0_2 = (_e7706 * _e7719);
                                    y_u002e_sroa_u002e_0_u002e_0_2 = (_e7703 * _e7719);
                                    x_u002e_sroa_u002e_0_u002e_0_2 = (_e7700 * _e7719);
                                } else {
                                    let _e7731 = abs(_e7695);
                                    let _e7733 = (1f - _e7731);
                                    let _e7761 = (sqrt(select(_e7733, 0f, (_e7733 < 0f))) * ((_e7731 * ((_e7731 * ((_e7731 * ((_e7731 * ((_e7731 * ((_e7731 * (0.00667009f - (_e7731 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                                    let _e7764 = select(_e7761, (3.1415927f - _e7761), !((_e7695 >= 0f)));
                                    let _e7766 = sin(((1f - _e7520) * _e7764));
                                    let _e7768 = sin((_e7764 * _e7520));
                                    let _e7771 = (1f / sin(_e7764));
                                    w_u002e_sroa_u002e_0_u002e_0_2 = (((_e7766 * _e7573) + (_e7687 * _e7768)) * _e7771);
                                    z_u002e_sroa_u002e_0_u002e_0_2 = (((_e7766 * _e7567) + (_e7689 * _e7768)) * _e7771);
                                    y_u002e_sroa_u002e_0_u002e_0_2 = (((_e7766 * _e7561) + (_e7691 * _e7768)) * _e7771);
                                    x_u002e_sroa_u002e_0_u002e_0_2 = (((_e7766 * _e7555) + (_e7693 * _e7768)) * _e7771);
                                }
                                let _e7793 = w_u002e_sroa_u002e_0_u002e_0_2;
                                let _e7795 = z_u002e_sroa_u002e_0_u002e_0_2;
                                let _e7797 = y_u002e_sroa_u002e_0_u002e_0_2;
                                let _e7799 = x_u002e_sroa_u002e_0_u002e_0_2;
                                storage_0_2_[_e7533] = bitcast<u32>((((bitcast<f32>(_e7597) - _e7537) * _e7520) + _e7537));
                                storage_0_2_[_e7539] = bitcast<u32>((((bitcast<f32>(_e7603) - _e7543) * _e7520) + _e7543));
                                storage_0_2_[_e7545] = bitcast<u32>((((bitcast<f32>(_e7609) - _e7549) * _e7520) + _e7549));
                                storage_0_2_[(_e7533 | 3u)] = 0u;
                                storage_0_2_[_e7551] = bitcast<u32>(_e7799);
                                storage_0_2_[_e7557] = bitcast<u32>(_e7797);
                                storage_0_2_[_e7563] = bitcast<u32>(_e7795);
                                storage_0_2_[_e7569] = bitcast<u32>(_e7793);
                                storage_0_2_[_e7575] = bitcast<u32>((((bitcast<f32>(_e7639) - _e7579) * _e7520) + _e7579));
                                storage_0_2_[_e7581] = bitcast<u32>((((bitcast<f32>(_e7645) - _e7585) * _e7520) + _e7585));
                                storage_0_2_[_e7587] = bitcast<u32>((((bitcast<f32>(_e7651) - _e7591) * _e7520) + _e7591));
                                storage_0_2_[(_e7533 + 11u)] = 0u;
                                let _e7850 = (_e7530 + 1u);
                                if (_e7850 == _e11) {
                                    break;
                                } else {
                                    joint_u002e_sroa_u002e_0_u002e_0_7 = _e7850;
                                    continue;
                                }
                            }
                            joint_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                            loop {
                                let _e7858 = joint_u002e_sroa_u002e_0_u002e_0_1;
                                let _e7861 = (((_e23 + _e11) + _e7858) * 12u);
                                let _e7864 = storage_0_2_[_e7861];
                                let _e7869 = storage_0_2_[(_e7861 | 1u)];
                                let _e7874 = storage_0_2_[(_e7861 | 2u)];
                                let _e7879 = storage_0_2_[(_e7861 + 4u)];
                                let _e7884 = storage_0_2_[(_e7861 + 5u)];
                                let _e7889 = storage_0_2_[(_e7861 + 6u)];
                                let _e7894 = storage_0_2_[(_e7861 + 7u)];
                                let _e7899 = storage_0_2_[(_e7861 + 8u)];
                                let _e7904 = storage_0_2_[(_e7861 + 9u)];
                                let _e7909 = storage_0_2_[(_e7861 + 10u)];
                                let _e7912 = ((((_e4758 * _e11) + _e23) + _e7858) * 12u);
                                storage_0_2_[_e7912] = _e7864;
                                storage_0_2_[(_e7912 | 1u)] = _e7869;
                                storage_0_2_[(_e7912 | 2u)] = _e7874;
                                storage_0_2_[(_e7912 | 3u)] = 0u;
                                storage_0_2_[(_e7912 + 4u)] = _e7879;
                                storage_0_2_[(_e7912 + 5u)] = _e7884;
                                storage_0_2_[(_e7912 + 6u)] = _e7889;
                                storage_0_2_[(_e7912 + 7u)] = _e7894;
                                storage_0_2_[(_e7912 + 8u)] = _e7899;
                                storage_0_2_[(_e7912 + 9u)] = _e7904;
                                storage_0_2_[(_e7912 + 10u)] = _e7909;
                                storage_0_2_[(_e7912 + 11u)] = 0u;
                                let _e7962 = (_e7858 + 1u);
                                if (_e7962 == _e11) {
                                    break;
                                } else {
                                    joint_u002e_sroa_u002e_0_u002e_0_1 = _e7962;
                                    continue;
                                }
                            }
                        }
                    }
                    default: {
                    }
                }
                let _e7966 = (_e4749 + 1u);
                if (_e7966 == _e4740) {
                    break;
                } else {
                    node_u002e_sroa_u002e_0_u002e_0_ = _e7966;
                    continue;
                }
            }
            joint_u002e_sroa_u002e_0_u002e_0_4 = 0u;
            loop {
                let _e8006 = joint_u002e_sroa_u002e_0_u002e_0_4;
                let _e8009 = (((((_e4740 + 1u) * _e11) + _e23) + _e8006) * 12u);
                let _e8012 = storage_0_2_[_e8009];
                let _e8017 = storage_0_2_[(_e8009 | 1u)];
                let _e8022 = storage_0_2_[(_e8009 | 2u)];
                let _e8027 = storage_0_2_[(_e8009 + 4u)];
                let _e8032 = storage_0_2_[(_e8009 + 5u)];
                let _e8037 = storage_0_2_[(_e8009 + 6u)];
                let _e8042 = storage_0_2_[(_e8009 + 7u)];
                let _e8047 = storage_0_2_[(_e8009 + 8u)];
                let _e8052 = storage_0_2_[(_e8009 + 9u)];
                let _e8057 = storage_0_2_[(_e8009 + 10u)];
                let _e8060 = ((_e8006 + _e23) * 12u);
                storage_0_2_[_e8060] = _e8012;
                storage_0_2_[(_e8060 | 1u)] = _e8017;
                storage_0_2_[(_e8060 | 2u)] = _e8022;
                storage_0_2_[(_e8060 | 3u)] = 0u;
                storage_0_2_[(_e8060 + 4u)] = _e8027;
                storage_0_2_[(_e8060 + 5u)] = _e8032;
                storage_0_2_[(_e8060 + 6u)] = _e8037;
                storage_0_2_[(_e8060 + 7u)] = _e8042;
                storage_0_2_[(_e8060 + 8u)] = _e8047;
                storage_0_2_[(_e8060 + 9u)] = _e8052;
                storage_0_2_[(_e8060 + 10u)] = _e8057;
                storage_0_2_[(_e8060 + 11u)] = 0u;
                let _e8110 = (_e8006 + 1u);
                if (_e8110 == max(_e11, 1u)) {
                    break;
                } else {
                    joint_u002e_sroa_u002e_0_u002e_0_4 = _e8110;
                    continue;
                }
            }
        }
    }
    let _e8131 = storage_0_0_[(_e8 | 5u)];
    if ((_e8131 & 4u) == 0u) {
    } else {
        let _e8139 = storage_0_1_[5u];
        let _e8143 = storage_0_1_[6u];
        let _e8148 = storage_0_0_[(_e8 | 1u)];
        let _e8153 = storage_0_0_[(_e8 | 12u)];
        let _e8158 = storage_0_0_[(_e8 | 13u)];
        if (_e8158 == 0u) {
        } else {
            let _e8165 = max(_e11, 1u);
            layer_u002e_sroa_u002e_0_u002e_0_ = 0u;
            loop {
                let _e8169 = layer_u002e_sroa_u002e_0_u002e_0_;
                let _e8173 = (((_e8169 + _e8153) << 3u) + _e8139);
                let _e8176 = storage_0_1_[_e8173];
                let _e8181 = storage_0_1_[(_e8173 + 1u)];
                let _e8186 = storage_0_1_[(_e8173 + 2u)];
                let _e8191 = storage_0_1_[(_e8173 + 3u)];
                let _e8195 = storage_0_1_[0u];
                let _e8199 = storage_0_1_[1u];
                let _e8203 = storage_0_1_[2u];
                let _e8207 = storage_0_1_[3u];
                let _e8211 = storage_0_1_[4u];
                let _e8214 = (_e8195 + (_e8176 << 2u));
                let _e8219 = storage_0_1_[(_e8214 + 1u)];
                let _e8224 = storage_0_1_[(_e8214 + 2u)];
                joint_u002e_sroa_u002e_0_u002e_0_13 = 0u;
                loop {
                    let _e8228 = joint_u002e_sroa_u002e_0_u002e_0_13;
                    let _e8232 = (((_e8228 + _e8148) * 12u) + _e8211);
                    let _e8235 = storage_0_1_[_e8232];
                    let _e8240 = storage_0_1_[(_e8232 + 1u)];
                    let _e8245 = storage_0_1_[(_e8232 + 2u)];
                    let _e8250 = storage_0_1_[(_e8232 + 4u)];
                    let _e8255 = storage_0_1_[(_e8232 + 5u)];
                    let _e8260 = storage_0_1_[(_e8232 + 6u)];
                    let _e8265 = storage_0_1_[(_e8232 + 7u)];
                    let _e8270 = storage_0_1_[(_e8232 + 8u)];
                    let _e8275 = storage_0_1_[(_e8232 + 9u)];
                    let _e8280 = storage_0_1_[(_e8232 + 10u)];
                    let _e8283 = (((_e23 + _e11) + _e8228) * 12u);
                    storage_0_2_[_e8283] = _e8235;
                    storage_0_2_[(_e8283 | 1u)] = _e8240;
                    storage_0_2_[(_e8283 | 2u)] = _e8245;
                    storage_0_2_[(_e8283 | 3u)] = 0u;
                    storage_0_2_[(_e8283 + 4u)] = _e8250;
                    storage_0_2_[(_e8283 + 5u)] = _e8255;
                    storage_0_2_[(_e8283 + 6u)] = _e8260;
                    storage_0_2_[(_e8283 + 7u)] = _e8265;
                    storage_0_2_[(_e8283 + 8u)] = _e8270;
                    storage_0_2_[(_e8283 + 9u)] = _e8275;
                    storage_0_2_[(_e8283 + 10u)] = _e8280;
                    storage_0_2_[(_e8283 + 11u)] = 0u;
                    let _e8333 = (_e8228 + 1u);
                    if (_e8333 == _e8165) {
                        break;
                    } else {
                        joint_u002e_sroa_u002e_0_u002e_0_13 = _e8333;
                        continue;
                    }
                }
                let _e8378 = bitcast<f32>(_e8181);
                painted_joint_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                loop {
                    let _e8384 = painted_joint_u002e_sroa_u002e_0_u002e_0_1;
                    if (_e8219 == 0u) {
                    } else {
                        track_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                        loop {
                            let _e8388 = track_u002e_sroa_u002e_0_u002e_0_2;
                            let _e8392 = (((_e8388 + _e8224) * 12u) + _e8199);
                            out_u002e_record_3 = _e8392;
                            let _e8396 = storage_0_1_[_e8392];
                            if (_e8396 == _e8384) {
                                exit_id = 7u;
                                break;
                            } else {
                                let _e8399 = (_e8388 + 1u);
                                if (_e8399 == _e8219) {
                                    exit_id = 8u;
                                    break;
                                } else {
                                    track_u002e_sroa_u002e_0_u002e_0_2 = _e8399;
                                    continue;
                                }
                            }
                        }
                        let _e8407 = out_u002e_record_3;
                        let _e8409 = exit_id;
                        if (_e8409 == 7u) {
                            let _e8415 = (((_e8384 + _e8148) * 12u) + _e8211);
                            let _e8418 = storage_0_1_[_e8415];
                            let _e8419 = bitcast<f32>(_e8418);
                            let _e8424 = storage_0_1_[(_e8415 + 1u)];
                            let _e8425 = bitcast<f32>(_e8424);
                            let _e8430 = storage_0_1_[(_e8415 + 2u)];
                            let _e8431 = bitcast<f32>(_e8430);
                            let _e8436 = storage_0_1_[(_e8415 + 4u)];
                            let _e8437 = bitcast<f32>(_e8436);
                            let _e8442 = storage_0_1_[(_e8415 + 5u)];
                            let _e8443 = bitcast<f32>(_e8442);
                            let _e8448 = storage_0_1_[(_e8415 + 6u)];
                            let _e8449 = bitcast<f32>(_e8448);
                            let _e8454 = storage_0_1_[(_e8415 + 7u)];
                            let _e8455 = bitcast<f32>(_e8454);
                            let _e8460 = storage_0_1_[(_e8415 + 8u)];
                            let _e8461 = bitcast<f32>(_e8460);
                            let _e8466 = storage_0_1_[(_e8415 + 9u)];
                            let _e8467 = bitcast<f32>(_e8466);
                            let _e8472 = storage_0_1_[(_e8415 + 10u)];
                            let _e8473 = bitcast<f32>(_e8472);
                            let _e8478 = storage_0_1_[(_e8407 + 10u)];
                            if (_e8478 == 0u) {
                                pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_2 = _e8419;
                                pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_2 = _e8425;
                                pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_2 = _e8431;
                            } else {
                                let _e8488 = storage_0_1_[(_e8407 + 4u)];
                                let _e8493 = storage_0_1_[(_e8407 + 5u)];
                                let _e8498 = storage_0_1_[(_e8407 + 1u)];
                                if (_e8493 == 0u) {
                                    upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_9 = 0u;
                                    _6_u002e_lcssa_9 = false;
                                } else {
                                    upper_u002e_sroa_u002e_0_u002e_0_7 = 0u;
                                    loop {
                                        let _e8508 = upper_u002e_sroa_u002e_0_u002e_0_7;
                                        out_u002e_upper_u002e_sroa_u002e_0_u002e_0_9 = _e8508;
                                        let _e8516 = storage_0_1_[(((_e8508 + _e8488) * 12u) + _e8203)];
                                        let _e8519 = !((bitcast<f32>(_e8516) <= _e8378));
                                        out_u002e_8_9 = _e8519;
                                        if _e8519 {
                                            upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_9 = _e8508;
                                            _6_u002e_lcssa_9 = _e8519;
                                            break;
                                        } else {
                                            let _e8522 = (_e8508 + 1u);
                                            if (_e8522 == _e8493) {
                                                upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_9 = _e8493;
                                                _6_u002e_lcssa_9 = _e8519;
                                                break;
                                            } else {
                                                upper_u002e_sroa_u002e_0_u002e_0_7 = _e8522;
                                                continue;
                                            }
                                        }
                                    }
                                }
                                let _e8534 = upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_9;
                                let _e8536 = _6_u002e_lcssa_9;
                                if (_e8493 == 0u) {
                                    after_time_u002e_sroa_u002e_0_u002e_0_6 = 0f;
                                    before_time_u002e_sroa_u002e_0_u002e_0_6 = 0f;
                                } else {
                                    let _e8549 = (_e8493 + 4294967295u);
                                    let _e8557 = storage_0_1_[(((min(select((_e8534 - 1u), 0u, (_e8534 < 1u)), _e8549) + _e8488) * 12u) + _e8203)];
                                    let _e8566 = storage_0_1_[(((min(_e8534, _e8549) + _e8488) * 12u) + _e8203)];
                                    after_time_u002e_sroa_u002e_0_u002e_0_6 = bitcast<f32>(_e8566);
                                    before_time_u002e_sroa_u002e_0_u002e_0_6 = bitcast<f32>(_e8557);
                                }
                                let _e8571 = after_time_u002e_sroa_u002e_0_u002e_0_6;
                                let _e8573 = before_time_u002e_sroa_u002e_0_u002e_0_6;
                                if ((_e8493 < 2u) | (_e8534 == 0u)) {
                                    _29_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                                    _29_u002e_sroa_u002e_7_u002e_0_2 = 0u;
                                    _29_u002e_sroa_u002e_12_u002e_0_2 = 0f;
                                } else {
                                    if _e8536 {
                                        let _e8585 = (_e8571 - _e8573);
                                        if (_e8585 > 0.000001f) {
                                            alpha_u002e_sroa_u002e_0_u002e_0_2 = clamp(((_e8378 - _e8573) / _e8585), 0f, 1f);
                                        } else {
                                            alpha_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                                        }
                                        let _e8597 = alpha_u002e_sroa_u002e_0_u002e_0_2;
                                        _29_u002e_sroa_u002e_0_u002e_0_2 = (_e8534 + 4294967295u);
                                        _29_u002e_sroa_u002e_7_u002e_0_2 = _e8534;
                                        _29_u002e_sroa_u002e_12_u002e_0_2 = _e8597;
                                    } else {
                                        let _e8604 = (_e8493 + 4294967295u);
                                        _29_u002e_sroa_u002e_0_u002e_0_2 = _e8604;
                                        _29_u002e_sroa_u002e_7_u002e_0_2 = _e8604;
                                        _29_u002e_sroa_u002e_12_u002e_0_2 = 0f;
                                    }
                                }
                                let _e8610 = _29_u002e_sroa_u002e_0_u002e_0_2;
                                let _e8612 = _29_u002e_sroa_u002e_7_u002e_0_2;
                                let _e8614 = _29_u002e_sroa_u002e_12_u002e_0_2;
                                let _e8618 = (((_e8610 + _e8488) * 12u) + _e8203);
                                let _e8623 = storage_0_1_[(_e8618 + 1u)];
                                let _e8624 = bitcast<f32>(_e8623);
                                let _e8629 = storage_0_1_[(_e8618 + 2u)];
                                let _e8630 = bitcast<f32>(_e8629);
                                let _e8635 = storage_0_1_[(_e8618 + 3u)];
                                let _e8636 = bitcast<f32>(_e8635);
                                if ((_e8498 == 1u) | (_e8610 == _e8612)) {
                                    pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_2 = _e8624;
                                    pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_2 = _e8630;
                                    pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_2 = _e8636;
                                } else {
                                    let _e8647 = (((_e8612 + _e8488) * 12u) + _e8203);
                                    let _e8652 = storage_0_1_[(_e8647 + 1u)];
                                    let _e8653 = bitcast<f32>(_e8652);
                                    let _e8658 = storage_0_1_[(_e8647 + 2u)];
                                    let _e8659 = bitcast<f32>(_e8658);
                                    let _e8664 = storage_0_1_[(_e8647 + 3u)];
                                    let _e8665 = bitcast<f32>(_e8664);
                                    switch _e8498 {
                                        case 2u: {
                                            let _e8668 = storage_0_1_[_e8647];
                                            let _e8672 = storage_0_1_[_e8618];
                                            let _e8674 = (bitcast<f32>(_e8668) - bitcast<f32>(_e8672));
                                            if !((_e8674 <= 0.000001f)) {
                                                let _e8682 = storage_0_1_[(_e8618 + 8u)];
                                                let _e8688 = storage_0_1_[(_e8647 + 4u)];
                                                let _e8690 = (_e8614 * _e8614);
                                                let _e8691 = (_e8614 * _e8690);
                                                let _e8695 = (_e8690 * 3f);
                                                let _e8698 = (((_e8691 * 2f) - _e8695) + 1f);
                                                let _e8703 = (_e8614 + (_e8691 - (_e8690 * 2f)));
                                                let _e8709 = (_e8695 - (_e8691 * 2f));
                                                let _e8712 = (_e8691 - _e8690);
                                                let _e8720 = storage_0_1_[(_e8618 + 9u)];
                                                let _e8726 = storage_0_1_[(_e8647 + 5u)];
                                                let _e8741 = storage_0_1_[(_e8618 + 10u)];
                                                let _e8747 = storage_0_1_[(_e8647 + 6u)];
                                                pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_2 = ((_e8674 * (_e8712 * bitcast<f32>(_e8688))) + ((_e8709 * _e8653) + ((_e8698 * _e8624) + (_e8674 * (_e8703 * bitcast<f32>(_e8682))))));
                                                pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_2 = ((_e8674 * (_e8712 * bitcast<f32>(_e8726))) + ((_e8709 * _e8659) + ((_e8698 * _e8630) + (_e8674 * (_e8703 * bitcast<f32>(_e8720))))));
                                                pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_2 = ((_e8674 * (_e8712 * bitcast<f32>(_e8747))) + ((_e8709 * _e8665) + ((_e8698 * _e8636) + (_e8674 * (_e8703 * bitcast<f32>(_e8741))))));
                                            } else {
                                                pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_2 = _e8624;
                                                pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_2 = _e8630;
                                                pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_2 = _e8636;
                                            }
                                        }
                                        case 0u: {
                                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_2 = ((_e8614 * (_e8653 - _e8624)) + _e8624);
                                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_2 = ((_e8614 * (_e8659 - _e8630)) + _e8630);
                                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_2 = ((_e8614 * (_e8665 - _e8636)) + _e8636);
                                        }
                                        default: {
                                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_2 = ((_e8614 * (_e8653 - _e8624)) + _e8624);
                                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_2 = ((_e8614 * (_e8659 - _e8630)) + _e8630);
                                            pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_2 = ((_e8614 * (_e8665 - _e8636)) + _e8636);
                                        }
                                    }
                                }
                            }
                            let _e8789 = pose_u002e_sroa_u002e_15_u002e_sroa_u002e_0_u002e_0_2;
                            let _e8791 = pose_u002e_sroa_u002e_15_u002e_sroa_u002e_5_u002e_0_2;
                            let _e8793 = pose_u002e_sroa_u002e_15_u002e_sroa_u002e_6_u002e_0_2;
                            let _e8798 = storage_0_1_[(_e8407 + 11u)];
                            if ((_e8798 & 1u) == 0u) {
                                pose_u002e_sroa_u002e_0_u002e_0_2 = _e8437;
                                pose_u002e_sroa_u002e_6_u002e_0_2 = _e8443;
                                pose_u002e_sroa_u002e_9_u002e_0_2 = _e8449;
                                pose_u002e_sroa_u002e_12_u002e_0_2 = _e8455;
                            } else {
                                let _e8811 = storage_0_1_[(_e8407 + 6u)];
                                let _e8816 = storage_0_1_[(_e8407 + 7u)];
                                let _e8821 = storage_0_1_[(_e8407 + 2u)];
                                if (_e8816 == 0u) {
                                    upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = 0u;
                                    _6_u002e_lcssa_1 = false;
                                } else {
                                    upper_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    loop {
                                        let _e8831 = upper_u002e_sroa_u002e_0_u002e_0_1;
                                        out_u002e_upper_u002e_sroa_u002e_0_u002e_0_10 = _e8831;
                                        let _e8839 = storage_0_1_[(((_e8831 + _e8811) << 4u) + _e8207)];
                                        let _e8842 = !((bitcast<f32>(_e8839) <= _e8378));
                                        out_u002e_8_10 = _e8842;
                                        if _e8842 {
                                            upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e8831;
                                            _6_u002e_lcssa_1 = _e8842;
                                            break;
                                        } else {
                                            let _e8845 = (_e8831 + 1u);
                                            if (_e8845 == _e8816) {
                                                upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e8816;
                                                _6_u002e_lcssa_1 = _e8842;
                                                break;
                                            } else {
                                                upper_u002e_sroa_u002e_0_u002e_0_1 = _e8845;
                                                continue;
                                            }
                                        }
                                    }
                                }
                                let _e8861 = upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1;
                                let _e8863 = _6_u002e_lcssa_1;
                                if (_e8816 == 0u) {
                                    after_time_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                    before_time_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                } else {
                                    let _e8876 = (_e8816 + 4294967295u);
                                    let _e8884 = storage_0_1_[(((min(select((_e8861 - 1u), 0u, (_e8861 < 1u)), _e8876) + _e8811) << 4u) + _e8207)];
                                    let _e8893 = storage_0_1_[(((min(_e8861, _e8876) + _e8811) << 4u) + _e8207)];
                                    after_time_u002e_sroa_u002e_0_u002e_0_1 = bitcast<f32>(_e8893);
                                    before_time_u002e_sroa_u002e_0_u002e_0_1 = bitcast<f32>(_e8884);
                                }
                                let _e8898 = after_time_u002e_sroa_u002e_0_u002e_0_1;
                                let _e8900 = before_time_u002e_sroa_u002e_0_u002e_0_1;
                                if ((_e8816 < 2u) | (_e8861 == 0u)) {
                                    _29_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                    _29_u002e_sroa_u002e_7_u002e_0_1 = 0u;
                                    _29_u002e_sroa_u002e_12_u002e_0_1 = 0f;
                                } else {
                                    if _e8863 {
                                        let _e8912 = (_e8898 - _e8900);
                                        if (_e8912 > 0.000001f) {
                                            alpha_u002e_sroa_u002e_0_u002e_0_1 = clamp(((_e8378 - _e8900) / _e8912), 0f, 1f);
                                        } else {
                                            alpha_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                        }
                                        let _e8924 = alpha_u002e_sroa_u002e_0_u002e_0_1;
                                        _29_u002e_sroa_u002e_0_u002e_0_1 = (_e8861 + 4294967295u);
                                        _29_u002e_sroa_u002e_7_u002e_0_1 = _e8861;
                                        _29_u002e_sroa_u002e_12_u002e_0_1 = _e8924;
                                    } else {
                                        let _e8931 = (_e8816 + 4294967295u);
                                        _29_u002e_sroa_u002e_0_u002e_0_1 = _e8931;
                                        _29_u002e_sroa_u002e_7_u002e_0_1 = _e8931;
                                        _29_u002e_sroa_u002e_12_u002e_0_1 = 0f;
                                    }
                                }
                                let _e8937 = _29_u002e_sroa_u002e_0_u002e_0_1;
                                let _e8939 = _29_u002e_sroa_u002e_7_u002e_0_1;
                                let _e8941 = _29_u002e_sroa_u002e_12_u002e_0_1;
                                let _e8945 = (((_e8937 + _e8811) << 4u) + _e8207);
                                let _e8950 = storage_0_1_[(_e8945 + 1u)];
                                let _e8951 = bitcast<f32>(_e8950);
                                let _e8956 = storage_0_1_[(_e8945 + 2u)];
                                let _e8957 = bitcast<f32>(_e8956);
                                let _e8962 = storage_0_1_[(_e8945 + 3u)];
                                let _e8963 = bitcast<f32>(_e8962);
                                let _e8968 = storage_0_1_[(_e8945 + 4u)];
                                let _e8969 = bitcast<f32>(_e8968);
                                if ((_e8821 == 1u) | (_e8937 == _e8939)) {
                                    pose_u002e_sroa_u002e_0_u002e_0_2 = _e8951;
                                    pose_u002e_sroa_u002e_6_u002e_0_2 = _e8957;
                                    pose_u002e_sroa_u002e_9_u002e_0_2 = _e8963;
                                    pose_u002e_sroa_u002e_12_u002e_0_2 = _e8969;
                                } else {
                                    let _e8981 = (((_e8939 + _e8811) << 4u) + _e8207);
                                    let _e8986 = storage_0_1_[(_e8981 + 1u)];
                                    let _e8987 = bitcast<f32>(_e8986);
                                    let _e8992 = storage_0_1_[(_e8981 + 2u)];
                                    let _e8993 = bitcast<f32>(_e8992);
                                    let _e8998 = storage_0_1_[(_e8981 + 3u)];
                                    let _e8999 = bitcast<f32>(_e8998);
                                    let _e9004 = storage_0_1_[(_e8981 + 4u)];
                                    let _e9005 = bitcast<f32>(_e9004);
                                    switch _e8821 {
                                        case 2u: {
                                            let _e9008 = storage_0_1_[_e8981];
                                            let _e9012 = storage_0_1_[_e8945];
                                            let _e9014 = (bitcast<f32>(_e9008) - bitcast<f32>(_e9012));
                                            if !((_e9014 <= 0.000001f)) {
                                                let _e9022 = storage_0_1_[(_e8945 + 9u)];
                                                let _e9028 = storage_0_1_[(_e8945 + 10u)];
                                                let _e9034 = storage_0_1_[(_e8945 + 11u)];
                                                let _e9040 = storage_0_1_[(_e8945 + 12u)];
                                                let _e9046 = storage_0_1_[(_e8981 + 5u)];
                                                let _e9052 = storage_0_1_[(_e8981 + 6u)];
                                                let _e9058 = storage_0_1_[(_e8981 + 7u)];
                                                let _e9064 = storage_0_1_[(_e8981 + 8u)];
                                                let _e9066 = (_e8941 * _e8941);
                                                let _e9067 = (_e8941 * _e9066);
                                                let _e9071 = (_e9066 * 3f);
                                                let _e9074 = (((_e9067 * 2f) - _e9071) + 1f);
                                                let _e9079 = (_e8941 + (_e9067 - (_e9066 * 2f)));
                                                let _e9085 = (_e9071 - (_e9067 * 2f));
                                                let _e9088 = (_e9067 - _e9066);
                                                let _e9091 = (((_e9085 * _e8987) + ((_e9074 * _e8951) + (_e9014 * (_e9079 * bitcast<f32>(_e9022))))) + (_e9014 * (_e9088 * bitcast<f32>(_e9046))));
                                                let _e9100 = (((_e9085 * _e8993) + ((_e9074 * _e8957) + (_e9014 * (_e9079 * bitcast<f32>(_e9028))))) + (_e9014 * (_e9088 * bitcast<f32>(_e9052))));
                                                let _e9109 = (((_e9085 * _e8999) + ((_e9074 * _e8963) + (_e9014 * (_e9079 * bitcast<f32>(_e9034))))) + (_e9014 * (_e9088 * bitcast<f32>(_e9058))));
                                                let _e9118 = (((_e9085 * _e9005) + ((_e9074 * _e8969) + (_e9014 * (_e9079 * bitcast<f32>(_e9040))))) + (_e9014 * (_e9088 * bitcast<f32>(_e9064))));
                                                let _e9125 = ((((_e9091 * _e9091) + (_e9100 * _e9100)) + (_e9109 * _e9109)) + (_e9118 * _e9118));
                                                let _e9126 = abs(_e9125);
                                                let _e9128 = opaque_zero;
                                                let _e9131 = bitcast<f32>((_e9128 ^ 2139095040u));
                                                if ((_e9125 > 0.000000000001f) & ((_e9126 < _e9131) | (_e9126 > _e9131))) {
                                                    let _e9140 = (1f / sqrt(_e9125));
                                                    pose_u002e_sroa_u002e_0_u002e_0_2 = (_e9091 * _e9140);
                                                    pose_u002e_sroa_u002e_6_u002e_0_2 = (_e9100 * _e9140);
                                                    pose_u002e_sroa_u002e_9_u002e_0_2 = (_e9109 * _e9140);
                                                    pose_u002e_sroa_u002e_12_u002e_0_2 = (_e9118 * _e9140);
                                                } else {
                                                    let _e9155 = ((((_e8951 * _e8987) + (_e8957 * _e8993)) + (_e8963 * _e8999)) + (_e8969 * _e9005));
                                                    if (_e9155 < 0f) {
                                                        ew_u002e_sroa_u002e_0_u002e_0_1 = -(_e9005);
                                                        ez_u002e_sroa_u002e_0_u002e_0_1 = -(_e8999);
                                                        ey_u002e_sroa_u002e_0_u002e_0_1 = -(_e8993);
                                                        ex_u002e_sroa_u002e_0_u002e_0_1 = -(_e8987);
                                                        dot_u002e_sroa_u002e_0_u002e_0_1 = -(_e9155);
                                                    } else {
                                                        ew_u002e_sroa_u002e_0_u002e_0_1 = _e9005;
                                                        ez_u002e_sroa_u002e_0_u002e_0_1 = _e8999;
                                                        ey_u002e_sroa_u002e_0_u002e_0_1 = _e8993;
                                                        ex_u002e_sroa_u002e_0_u002e_0_1 = _e8987;
                                                        dot_u002e_sroa_u002e_0_u002e_0_1 = _e9155;
                                                    }
                                                    let _e9174 = ew_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e9176 = ez_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e9178 = ey_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e9180 = ex_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e9182 = dot_u002e_sroa_u002e_0_u002e_0_1;
                                                    if (_e9182 > 0.9999999f) {
                                                        let _e9186 = (1f - _e8941);
                                                        let _e9189 = ((_e9186 * _e8951) + (_e8941 * _e9180));
                                                        let _e9192 = ((_e9186 * _e8957) + (_e8941 * _e9178));
                                                        let _e9195 = ((_e9186 * _e8963) + (_e8941 * _e9176));
                                                        let _e9198 = ((_e9186 * _e8969) + (_e8941 * _e9174));
                                                        let _e9208 = (1f / sqrt(((_e9198 * _e9198) + ((_e9195 * _e9195) + ((_e9192 * _e9192) + (_e9189 * _e9189))))));
                                                        pose_u002e_sroa_u002e_0_u002e_0_2 = (_e9189 * _e9208);
                                                        pose_u002e_sroa_u002e_6_u002e_0_2 = (_e9192 * _e9208);
                                                        pose_u002e_sroa_u002e_9_u002e_0_2 = (_e9195 * _e9208);
                                                        pose_u002e_sroa_u002e_12_u002e_0_2 = (_e9198 * _e9208);
                                                    } else {
                                                        let _e9220 = abs(_e9182);
                                                        let _e9222 = (1f - _e9220);
                                                        let _e9250 = (sqrt(select(_e9222, 0f, (_e9222 < 0f))) * ((_e9220 * ((_e9220 * ((_e9220 * ((_e9220 * ((_e9220 * ((_e9220 * (0.00667009f - (_e9220 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                                                        let _e9253 = select(_e9250, (3.1415927f - _e9250), !((_e9182 >= 0f)));
                                                        let _e9257 = sin(((1f - _e8941) * _e9253));
                                                        let _e9259 = sin((_e8941 * _e9253));
                                                        let _e9262 = (1f / sin(_e9253));
                                                        pose_u002e_sroa_u002e_0_u002e_0_2 = (((_e9257 * _e8951) + (_e9180 * _e9259)) * _e9262);
                                                        pose_u002e_sroa_u002e_6_u002e_0_2 = (((_e9257 * _e8957) + (_e9178 * _e9259)) * _e9262);
                                                        pose_u002e_sroa_u002e_9_u002e_0_2 = (((_e9257 * _e8963) + (_e9176 * _e9259)) * _e9262);
                                                        pose_u002e_sroa_u002e_12_u002e_0_2 = (((_e9257 * _e8969) + (_e9174 * _e9259)) * _e9262);
                                                    }
                                                }
                                            } else {
                                                pose_u002e_sroa_u002e_0_u002e_0_2 = _e8951;
                                                pose_u002e_sroa_u002e_6_u002e_0_2 = _e8957;
                                                pose_u002e_sroa_u002e_9_u002e_0_2 = _e8963;
                                                pose_u002e_sroa_u002e_12_u002e_0_2 = _e8969;
                                            }
                                        }
                                        case 0u: {
                                            let _e9293 = ((((_e8951 * _e8987) + (_e8957 * _e8993)) + (_e8963 * _e8999)) + (_e8969 * _e9005));
                                            if (_e9293 < 0f) {
                                                ew_u002e_sroa_u002e_0_u002e_0_13 = -(_e9005);
                                                ez_u002e_sroa_u002e_0_u002e_0_13 = -(_e8999);
                                                ey_u002e_sroa_u002e_0_u002e_0_13 = -(_e8993);
                                                ex_u002e_sroa_u002e_0_u002e_0_13 = -(_e8987);
                                                dot_u002e_sroa_u002e_0_u002e_0_13 = -(_e9293);
                                            } else {
                                                ew_u002e_sroa_u002e_0_u002e_0_13 = _e9005;
                                                ez_u002e_sroa_u002e_0_u002e_0_13 = _e8999;
                                                ey_u002e_sroa_u002e_0_u002e_0_13 = _e8993;
                                                ex_u002e_sroa_u002e_0_u002e_0_13 = _e8987;
                                                dot_u002e_sroa_u002e_0_u002e_0_13 = _e9293;
                                            }
                                            let _e9312 = ew_u002e_sroa_u002e_0_u002e_0_13;
                                            let _e9314 = ez_u002e_sroa_u002e_0_u002e_0_13;
                                            let _e9316 = ey_u002e_sroa_u002e_0_u002e_0_13;
                                            let _e9318 = ex_u002e_sroa_u002e_0_u002e_0_13;
                                            let _e9320 = dot_u002e_sroa_u002e_0_u002e_0_13;
                                            if (_e9320 > 0.9999999f) {
                                                let _e9324 = (1f - _e8941);
                                                let _e9327 = ((_e9324 * _e8951) + (_e8941 * _e9318));
                                                let _e9330 = ((_e9324 * _e8957) + (_e8941 * _e9316));
                                                let _e9333 = ((_e9324 * _e8963) + (_e8941 * _e9314));
                                                let _e9336 = ((_e9324 * _e8969) + (_e8941 * _e9312));
                                                let _e9346 = (1f / sqrt(((_e9336 * _e9336) + ((_e9333 * _e9333) + ((_e9330 * _e9330) + (_e9327 * _e9327))))));
                                                pose_u002e_sroa_u002e_0_u002e_0_2 = (_e9327 * _e9346);
                                                pose_u002e_sroa_u002e_6_u002e_0_2 = (_e9330 * _e9346);
                                                pose_u002e_sroa_u002e_9_u002e_0_2 = (_e9333 * _e9346);
                                                pose_u002e_sroa_u002e_12_u002e_0_2 = (_e9336 * _e9346);
                                            } else {
                                                let _e9358 = abs(_e9320);
                                                let _e9360 = (1f - _e9358);
                                                let _e9388 = (sqrt(select(_e9360, 0f, (_e9360 < 0f))) * ((_e9358 * ((_e9358 * ((_e9358 * ((_e9358 * ((_e9358 * ((_e9358 * (0.00667009f - (_e9358 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                                                let _e9391 = select(_e9388, (3.1415927f - _e9388), !((_e9320 >= 0f)));
                                                let _e9395 = sin(((1f - _e8941) * _e9391));
                                                let _e9397 = sin((_e8941 * _e9391));
                                                let _e9400 = (1f / sin(_e9391));
                                                pose_u002e_sroa_u002e_0_u002e_0_2 = (((_e9395 * _e8951) + (_e9318 * _e9397)) * _e9400);
                                                pose_u002e_sroa_u002e_6_u002e_0_2 = (((_e9395 * _e8957) + (_e9316 * _e9397)) * _e9400);
                                                pose_u002e_sroa_u002e_9_u002e_0_2 = (((_e9395 * _e8963) + (_e9314 * _e9397)) * _e9400);
                                                pose_u002e_sroa_u002e_12_u002e_0_2 = (((_e9395 * _e8969) + (_e9312 * _e9397)) * _e9400);
                                            }
                                        }
                                        default: {
                                            let _e9427 = ((((_e8951 * _e8987) + (_e8957 * _e8993)) + (_e8963 * _e8999)) + (_e8969 * _e9005));
                                            if (_e9427 < 0f) {
                                                ew_u002e_sroa_u002e_0_u002e_0_12 = -(_e9005);
                                                ez_u002e_sroa_u002e_0_u002e_0_12 = -(_e8999);
                                                ey_u002e_sroa_u002e_0_u002e_0_12 = -(_e8993);
                                                ex_u002e_sroa_u002e_0_u002e_0_12 = -(_e8987);
                                                dot_u002e_sroa_u002e_0_u002e_0_12 = -(_e9427);
                                            } else {
                                                ew_u002e_sroa_u002e_0_u002e_0_12 = _e9005;
                                                ez_u002e_sroa_u002e_0_u002e_0_12 = _e8999;
                                                ey_u002e_sroa_u002e_0_u002e_0_12 = _e8993;
                                                ex_u002e_sroa_u002e_0_u002e_0_12 = _e8987;
                                                dot_u002e_sroa_u002e_0_u002e_0_12 = _e9427;
                                            }
                                            let _e9446 = ew_u002e_sroa_u002e_0_u002e_0_12;
                                            let _e9448 = ez_u002e_sroa_u002e_0_u002e_0_12;
                                            let _e9450 = ey_u002e_sroa_u002e_0_u002e_0_12;
                                            let _e9452 = ex_u002e_sroa_u002e_0_u002e_0_12;
                                            let _e9454 = dot_u002e_sroa_u002e_0_u002e_0_12;
                                            if (_e9454 > 0.9999999f) {
                                                let _e9458 = (1f - _e8941);
                                                let _e9461 = ((_e9458 * _e8951) + (_e8941 * _e9452));
                                                let _e9464 = ((_e9458 * _e8957) + (_e8941 * _e9450));
                                                let _e9467 = ((_e9458 * _e8963) + (_e8941 * _e9448));
                                                let _e9470 = ((_e9458 * _e8969) + (_e8941 * _e9446));
                                                let _e9480 = (1f / sqrt(((_e9470 * _e9470) + ((_e9467 * _e9467) + ((_e9464 * _e9464) + (_e9461 * _e9461))))));
                                                pose_u002e_sroa_u002e_0_u002e_0_2 = (_e9461 * _e9480);
                                                pose_u002e_sroa_u002e_6_u002e_0_2 = (_e9464 * _e9480);
                                                pose_u002e_sroa_u002e_9_u002e_0_2 = (_e9467 * _e9480);
                                                pose_u002e_sroa_u002e_12_u002e_0_2 = (_e9470 * _e9480);
                                            } else {
                                                let _e9492 = abs(_e9454);
                                                let _e9494 = (1f - _e9492);
                                                let _e9522 = (sqrt(select(_e9494, 0f, (_e9494 < 0f))) * ((_e9492 * ((_e9492 * ((_e9492 * ((_e9492 * ((_e9492 * ((_e9492 * (0.00667009f - (_e9492 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                                                let _e9525 = select(_e9522, (3.1415927f - _e9522), !((_e9454 >= 0f)));
                                                let _e9529 = sin(((1f - _e8941) * _e9525));
                                                let _e9531 = sin((_e8941 * _e9525));
                                                let _e9534 = (1f / sin(_e9525));
                                                pose_u002e_sroa_u002e_0_u002e_0_2 = (((_e9529 * _e8951) + (_e9452 * _e9531)) * _e9534);
                                                pose_u002e_sroa_u002e_6_u002e_0_2 = (((_e9529 * _e8957) + (_e9450 * _e9531)) * _e9534);
                                                pose_u002e_sroa_u002e_9_u002e_0_2 = (((_e9529 * _e8963) + (_e9448 * _e9531)) * _e9534);
                                                pose_u002e_sroa_u002e_12_u002e_0_2 = (((_e9529 * _e8969) + (_e9446 * _e9531)) * _e9534);
                                            }
                                        }
                                    }
                                }
                            }
                            let _e9556 = pose_u002e_sroa_u002e_0_u002e_0_2;
                            let _e9558 = pose_u002e_sroa_u002e_6_u002e_0_2;
                            let _e9560 = pose_u002e_sroa_u002e_9_u002e_0_2;
                            let _e9562 = pose_u002e_sroa_u002e_12_u002e_0_2;
                            if ((_e8798 & 2u) == 0u) {
                                pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_2 = _e8461;
                                pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_2 = _e8467;
                                pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_2 = _e8473;
                            } else {
                                let _e9574 = storage_0_1_[(_e8407 + 8u)];
                                let _e9579 = storage_0_1_[(_e8407 + 9u)];
                                let _e9584 = storage_0_1_[(_e8407 + 3u)];
                                if (_e9579 == 0u) {
                                    upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_5 = 0u;
                                    _6_u002e_lcssa_5 = false;
                                } else {
                                    upper_u002e_sroa_u002e_0_u002e_0_6 = 0u;
                                    loop {
                                        let _e9594 = upper_u002e_sroa_u002e_0_u002e_0_6;
                                        out_u002e_upper_u002e_sroa_u002e_0_u002e_0_11 = _e9594;
                                        let _e9602 = storage_0_1_[(((_e9594 + _e9574) * 12u) + _e8203)];
                                        let _e9605 = !((bitcast<f32>(_e9602) <= _e8378));
                                        out_u002e_8_11 = _e9605;
                                        if _e9605 {
                                            upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_5 = _e9594;
                                            _6_u002e_lcssa_5 = _e9605;
                                            break;
                                        } else {
                                            let _e9608 = (_e9594 + 1u);
                                            if (_e9608 == _e9579) {
                                                upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_5 = _e9579;
                                                _6_u002e_lcssa_5 = _e9605;
                                                break;
                                            } else {
                                                upper_u002e_sroa_u002e_0_u002e_0_6 = _e9608;
                                                continue;
                                            }
                                        }
                                    }
                                }
                                let _e9628 = upper_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_5;
                                let _e9630 = _6_u002e_lcssa_5;
                                if (_e9579 == 0u) {
                                    after_time_u002e_sroa_u002e_0_u002e_0_5 = 0f;
                                    before_time_u002e_sroa_u002e_0_u002e_0_5 = 0f;
                                } else {
                                    let _e9643 = (_e9579 + 4294967295u);
                                    let _e9651 = storage_0_1_[(((min(select((_e9628 - 1u), 0u, (_e9628 < 1u)), _e9643) + _e9574) * 12u) + _e8203)];
                                    let _e9660 = storage_0_1_[(((min(_e9628, _e9643) + _e9574) * 12u) + _e8203)];
                                    after_time_u002e_sroa_u002e_0_u002e_0_5 = bitcast<f32>(_e9660);
                                    before_time_u002e_sroa_u002e_0_u002e_0_5 = bitcast<f32>(_e9651);
                                }
                                let _e9665 = after_time_u002e_sroa_u002e_0_u002e_0_5;
                                let _e9667 = before_time_u002e_sroa_u002e_0_u002e_0_5;
                                if ((_e9579 < 2u) | (_e9628 == 0u)) {
                                    _29_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                    _29_u002e_sroa_u002e_7_u002e_0_ = 0u;
                                    _29_u002e_sroa_u002e_12_u002e_0_ = 0f;
                                } else {
                                    if _e9630 {
                                        let _e9679 = (_e9665 - _e9667);
                                        if (_e9679 > 0.000001f) {
                                            alpha_u002e_sroa_u002e_0_u002e_0_ = clamp(((_e8378 - _e9667) / _e9679), 0f, 1f);
                                        } else {
                                            alpha_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                        }
                                        let _e9691 = alpha_u002e_sroa_u002e_0_u002e_0_;
                                        _29_u002e_sroa_u002e_0_u002e_0_ = (_e9628 + 4294967295u);
                                        _29_u002e_sroa_u002e_7_u002e_0_ = _e9628;
                                        _29_u002e_sroa_u002e_12_u002e_0_ = _e9691;
                                    } else {
                                        let _e9698 = (_e9579 + 4294967295u);
                                        _29_u002e_sroa_u002e_0_u002e_0_ = _e9698;
                                        _29_u002e_sroa_u002e_7_u002e_0_ = _e9698;
                                        _29_u002e_sroa_u002e_12_u002e_0_ = 0f;
                                    }
                                }
                                let _e9704 = _29_u002e_sroa_u002e_0_u002e_0_;
                                let _e9706 = _29_u002e_sroa_u002e_7_u002e_0_;
                                let _e9708 = _29_u002e_sroa_u002e_12_u002e_0_;
                                let _e9712 = (((_e9704 + _e9574) * 12u) + _e8203);
                                let _e9717 = storage_0_1_[(_e9712 + 1u)];
                                let _e9718 = bitcast<f32>(_e9717);
                                let _e9723 = storage_0_1_[(_e9712 + 2u)];
                                let _e9724 = bitcast<f32>(_e9723);
                                let _e9729 = storage_0_1_[(_e9712 + 3u)];
                                let _e9730 = bitcast<f32>(_e9729);
                                if ((_e9584 == 1u) | (_e9704 == _e9706)) {
                                    pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_2 = _e9718;
                                    pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_2 = _e9724;
                                    pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_2 = _e9730;
                                } else {
                                    let _e9741 = (((_e9706 + _e9574) * 12u) + _e8203);
                                    let _e9746 = storage_0_1_[(_e9741 + 1u)];
                                    let _e9747 = bitcast<f32>(_e9746);
                                    let _e9752 = storage_0_1_[(_e9741 + 2u)];
                                    let _e9753 = bitcast<f32>(_e9752);
                                    let _e9758 = storage_0_1_[(_e9741 + 3u)];
                                    let _e9759 = bitcast<f32>(_e9758);
                                    switch _e9584 {
                                        case 2u: {
                                            let _e9762 = storage_0_1_[_e9741];
                                            let _e9766 = storage_0_1_[_e9712];
                                            let _e9768 = (bitcast<f32>(_e9762) - bitcast<f32>(_e9766));
                                            if !((_e9768 <= 0.000001f)) {
                                                let _e9776 = storage_0_1_[(_e9712 + 8u)];
                                                let _e9782 = storage_0_1_[(_e9741 + 4u)];
                                                let _e9784 = (_e9708 * _e9708);
                                                let _e9785 = (_e9708 * _e9784);
                                                let _e9789 = (_e9784 * 3f);
                                                let _e9792 = (((_e9785 * 2f) - _e9789) + 1f);
                                                let _e9797 = (_e9708 + (_e9785 - (_e9784 * 2f)));
                                                let _e9803 = (_e9789 - (_e9785 * 2f));
                                                let _e9806 = (_e9785 - _e9784);
                                                let _e9814 = storage_0_1_[(_e9712 + 9u)];
                                                let _e9820 = storage_0_1_[(_e9741 + 5u)];
                                                let _e9835 = storage_0_1_[(_e9712 + 10u)];
                                                let _e9841 = storage_0_1_[(_e9741 + 6u)];
                                                pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_2 = ((_e9768 * (_e9806 * bitcast<f32>(_e9782))) + ((_e9803 * _e9747) + ((_e9792 * _e9718) + (_e9768 * (_e9797 * bitcast<f32>(_e9776))))));
                                                pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_2 = ((_e9768 * (_e9806 * bitcast<f32>(_e9820))) + ((_e9803 * _e9753) + ((_e9792 * _e9724) + (_e9768 * (_e9797 * bitcast<f32>(_e9814))))));
                                                pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_2 = ((_e9768 * (_e9806 * bitcast<f32>(_e9841))) + ((_e9803 * _e9759) + ((_e9792 * _e9730) + (_e9768 * (_e9797 * bitcast<f32>(_e9835))))));
                                            } else {
                                                pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_2 = _e9718;
                                                pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_2 = _e9724;
                                                pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_2 = _e9730;
                                            }
                                        }
                                        case 0u: {
                                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_2 = ((_e9708 * (_e9747 - _e9718)) + _e9718);
                                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_2 = ((_e9708 * (_e9753 - _e9724)) + _e9724);
                                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_2 = ((_e9708 * (_e9759 - _e9730)) + _e9730);
                                        }
                                        default: {
                                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_2 = ((_e9708 * (_e9747 - _e9718)) + _e9718);
                                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_2 = ((_e9708 * (_e9753 - _e9724)) + _e9724);
                                            pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_2 = ((_e9708 * (_e9759 - _e9730)) + _e9730);
                                        }
                                    }
                                }
                            }
                            let _e9883 = pose_u002e_sroa_u002e_18_u002e_sroa_u002e_0_u002e_0_2;
                            let _e9885 = pose_u002e_sroa_u002e_18_u002e_sroa_u002e_5_u002e_0_2;
                            let _e9887 = pose_u002e_sroa_u002e_18_u002e_sroa_u002e_6_u002e_0_2;
                            let _e9890 = (((_e23 + _e11) + _e8384) * 12u);
                            let _e9903 = ((((_e9556 * _e8437) + (_e9558 * _e8443)) + (_e9560 * _e8449)) + (_e9562 * _e8455));
                            if (_e9903 < 0f) {
                                ew_u002e_sroa_u002e_0_u002e_0_11 = -(_e9562);
                                ez_u002e_sroa_u002e_0_u002e_0_11 = -(_e9560);
                                ey_u002e_sroa_u002e_0_u002e_0_11 = -(_e9558);
                                ex_u002e_sroa_u002e_0_u002e_0_11 = -(_e9556);
                                dot_u002e_sroa_u002e_0_u002e_0_11 = -(_e9903);
                            } else {
                                ew_u002e_sroa_u002e_0_u002e_0_11 = _e9562;
                                ez_u002e_sroa_u002e_0_u002e_0_11 = _e9560;
                                ey_u002e_sroa_u002e_0_u002e_0_11 = _e9558;
                                ex_u002e_sroa_u002e_0_u002e_0_11 = _e9556;
                                dot_u002e_sroa_u002e_0_u002e_0_11 = _e9903;
                            }
                            let _e9922 = ew_u002e_sroa_u002e_0_u002e_0_11;
                            let _e9924 = ez_u002e_sroa_u002e_0_u002e_0_11;
                            let _e9926 = ey_u002e_sroa_u002e_0_u002e_0_11;
                            let _e9928 = ex_u002e_sroa_u002e_0_u002e_0_11;
                            let _e9930 = dot_u002e_sroa_u002e_0_u002e_0_11;
                            if (_e9930 > 0.9999999f) {
                                let _e9935 = ((_e8437 * 0f) + _e9928);
                                let _e9938 = ((_e8443 * 0f) + _e9926);
                                let _e9941 = ((_e8449 * 0f) + _e9924);
                                let _e9944 = ((_e8455 * 0f) + _e9922);
                                let _e9954 = (1f / sqrt(((_e9944 * _e9944) + ((_e9941 * _e9941) + ((_e9938 * _e9938) + (_e9935 * _e9935))))));
                                w_u002e_sroa_u002e_0_u002e_0_7 = (_e9944 * _e9954);
                                z_u002e_sroa_u002e_0_u002e_0_7 = (_e9941 * _e9954);
                                y_u002e_sroa_u002e_0_u002e_0_7 = (_e9938 * _e9954);
                                x_u002e_sroa_u002e_0_u002e_0_7 = (_e9935 * _e9954);
                            } else {
                                let _e9966 = abs(_e9930);
                                let _e9968 = (1f - _e9966);
                                let _e9996 = (sqrt(select(_e9968, 0f, (_e9968 < 0f))) * ((_e9966 * ((_e9966 * ((_e9966 * ((_e9966 * ((_e9966 * ((_e9966 * (0.00667009f - (_e9966 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                                let _e9999 = select(_e9996, (3.1415927f - _e9996), !((_e9930 >= 0f)));
                                let _e10002 = sin((_e9999 * 0f));
                                let _e10003 = sin(_e9999);
                                let _e10006 = (1f / sin(_e9999));
                                w_u002e_sroa_u002e_0_u002e_0_7 = (((_e10002 * _e8455) + (_e9922 * _e10003)) * _e10006);
                                z_u002e_sroa_u002e_0_u002e_0_7 = (((_e10002 * _e8449) + (_e9924 * _e10003)) * _e10006);
                                y_u002e_sroa_u002e_0_u002e_0_7 = (((_e10002 * _e8443) + (_e9926 * _e10003)) * _e10006);
                                x_u002e_sroa_u002e_0_u002e_0_7 = (((_e10002 * _e8437) + (_e9928 * _e10003)) * _e10006);
                            }
                            let _e10028 = w_u002e_sroa_u002e_0_u002e_0_7;
                            let _e10030 = z_u002e_sroa_u002e_0_u002e_0_7;
                            let _e10032 = y_u002e_sroa_u002e_0_u002e_0_7;
                            let _e10034 = x_u002e_sroa_u002e_0_u002e_0_7;
                            storage_0_2_[_e9890] = bitcast<u32>(((_e8789 - _e8419) + _e8419));
                            storage_0_2_[(_e9890 | 1u)] = bitcast<u32>(((_e8791 - _e8425) + _e8425));
                            storage_0_2_[(_e9890 | 2u)] = bitcast<u32>(((_e8793 - _e8431) + _e8431));
                            storage_0_2_[(_e9890 | 3u)] = 0u;
                            storage_0_2_[(_e9890 + 4u)] = bitcast<u32>(_e10034);
                            storage_0_2_[(_e9890 + 5u)] = bitcast<u32>(_e10032);
                            storage_0_2_[(_e9890 + 6u)] = bitcast<u32>(_e10030);
                            storage_0_2_[(_e9890 + 7u)] = bitcast<u32>(_e10028);
                            storage_0_2_[(_e9890 + 8u)] = bitcast<u32>(((_e9883 - _e8461) + _e8461));
                            storage_0_2_[(_e9890 + 9u)] = bitcast<u32>(((_e9885 - _e8467) + _e8467));
                            storage_0_2_[(_e9890 + 10u)] = bitcast<u32>(((_e9887 - _e8473) + _e8473));
                            storage_0_2_[(_e9890 + 11u)] = 0u;
                        }
                        let _e10100 = exit_id;
                        if (_e10100 == 8u) {
                        }
                    }
                    let _e10104 = (_e8384 + 1u);
                    if (_e10104 == _e8165) {
                        break;
                    } else {
                        painted_joint_u002e_sroa_u002e_0_u002e_0_1 = _e10104;
                        continue;
                    }
                }
                joint_u002e_sroa_u002e_0_u002e_0_ = 0u;
                loop {
                    let _e10112 = joint_u002e_sroa_u002e_0_u002e_0_;
                    let _e10116 = storage_0_1_[((_e8191 + _e8143) + _e10112)];
                    let _e10118 = (bitcast<f32>(_e8186) * bitcast<f32>(_e10116));
                    if (_e10118 > 0f) {
                        let _e10123 = ((_e10112 + _e23) * 12u);
                        let _e10126 = storage_0_2_[_e10123];
                        let _e10127 = bitcast<f32>(_e10126);
                        let _e10129 = (_e10123 | 1u);
                        let _e10132 = storage_0_2_[_e10129];
                        let _e10133 = bitcast<f32>(_e10132);
                        let _e10135 = (_e10123 | 2u);
                        let _e10138 = storage_0_2_[_e10135];
                        let _e10139 = bitcast<f32>(_e10138);
                        let _e10141 = (_e10123 + 4u);
                        let _e10144 = storage_0_2_[_e10141];
                        let _e10145 = bitcast<f32>(_e10144);
                        let _e10147 = (_e10123 + 5u);
                        let _e10150 = storage_0_2_[_e10147];
                        let _e10151 = bitcast<f32>(_e10150);
                        let _e10153 = (_e10123 + 6u);
                        let _e10156 = storage_0_2_[_e10153];
                        let _e10157 = bitcast<f32>(_e10156);
                        let _e10159 = (_e10123 + 7u);
                        let _e10162 = storage_0_2_[_e10159];
                        let _e10163 = bitcast<f32>(_e10162);
                        let _e10165 = (_e10123 + 8u);
                        let _e10168 = storage_0_2_[_e10165];
                        let _e10169 = bitcast<f32>(_e10168);
                        let _e10171 = (_e10123 + 9u);
                        let _e10174 = storage_0_2_[_e10171];
                        let _e10175 = bitcast<f32>(_e10174);
                        let _e10177 = (_e10123 + 10u);
                        let _e10180 = storage_0_2_[_e10177];
                        let _e10181 = bitcast<f32>(_e10180);
                        let _e10184 = (((_e23 + _e11) + _e10112) * 12u);
                        let _e10187 = storage_0_2_[_e10184];
                        let _e10193 = storage_0_2_[(_e10184 | 1u)];
                        let _e10199 = storage_0_2_[(_e10184 | 2u)];
                        let _e10205 = storage_0_2_[(_e10184 + 4u)];
                        let _e10206 = bitcast<f32>(_e10205);
                        let _e10211 = storage_0_2_[(_e10184 + 5u)];
                        let _e10212 = bitcast<f32>(_e10211);
                        let _e10217 = storage_0_2_[(_e10184 + 6u)];
                        let _e10218 = bitcast<f32>(_e10217);
                        let _e10223 = storage_0_2_[(_e10184 + 7u)];
                        let _e10224 = bitcast<f32>(_e10223);
                        let _e10229 = storage_0_2_[(_e10184 + 8u)];
                        let _e10235 = storage_0_2_[(_e10184 + 9u)];
                        let _e10241 = storage_0_2_[(_e10184 + 10u)];
                        let _e10258 = ((((_e10145 * _e10206) + (_e10151 * _e10212)) + (_e10157 * _e10218)) + (_e10163 * _e10224));
                        if (_e10258 < 0f) {
                            ew_u002e_sroa_u002e_0_u002e_0_10 = -(_e10224);
                            ez_u002e_sroa_u002e_0_u002e_0_10 = -(_e10218);
                            ey_u002e_sroa_u002e_0_u002e_0_10 = -(_e10212);
                            ex_u002e_sroa_u002e_0_u002e_0_10 = -(_e10206);
                            dot_u002e_sroa_u002e_0_u002e_0_10 = -(_e10258);
                        } else {
                            ew_u002e_sroa_u002e_0_u002e_0_10 = _e10224;
                            ez_u002e_sroa_u002e_0_u002e_0_10 = _e10218;
                            ey_u002e_sroa_u002e_0_u002e_0_10 = _e10212;
                            ex_u002e_sroa_u002e_0_u002e_0_10 = _e10206;
                            dot_u002e_sroa_u002e_0_u002e_0_10 = _e10258;
                        }
                        let _e10277 = ew_u002e_sroa_u002e_0_u002e_0_10;
                        let _e10279 = ez_u002e_sroa_u002e_0_u002e_0_10;
                        let _e10281 = ey_u002e_sroa_u002e_0_u002e_0_10;
                        let _e10283 = ex_u002e_sroa_u002e_0_u002e_0_10;
                        let _e10285 = dot_u002e_sroa_u002e_0_u002e_0_10;
                        if (_e10285 > 0.9999999f) {
                            let _e10289 = (1f - _e10118);
                            let _e10292 = ((_e10289 * _e10145) + (_e10118 * _e10283));
                            let _e10295 = ((_e10289 * _e10151) + (_e10118 * _e10281));
                            let _e10298 = ((_e10289 * _e10157) + (_e10118 * _e10279));
                            let _e10301 = ((_e10289 * _e10163) + (_e10118 * _e10277));
                            let _e10311 = (1f / sqrt(((_e10301 * _e10301) + ((_e10298 * _e10298) + ((_e10295 * _e10295) + (_e10292 * _e10292))))));
                            w_u002e_sroa_u002e_0_u002e_0_6 = (_e10301 * _e10311);
                            z_u002e_sroa_u002e_0_u002e_0_6 = (_e10298 * _e10311);
                            y_u002e_sroa_u002e_0_u002e_0_6 = (_e10295 * _e10311);
                            x_u002e_sroa_u002e_0_u002e_0_6 = (_e10292 * _e10311);
                        } else {
                            let _e10323 = abs(_e10285);
                            let _e10325 = (1f - _e10323);
                            let _e10353 = (sqrt(select(_e10325, 0f, (_e10325 < 0f))) * ((_e10323 * ((_e10323 * ((_e10323 * ((_e10323 * ((_e10323 * ((_e10323 * (0.00667009f - (_e10323 * 0.0012624911f))) + -0.017088126f)) + 0.03089188f)) + -0.050174303f)) + 0.08897899f)) + -0.2145988f)) + 1.5707963f));
                            let _e10356 = select(_e10353, (3.1415927f - _e10353), !((_e10285 >= 0f)));
                            let _e10360 = sin(((1f - _e10118) * _e10356));
                            let _e10362 = sin((_e10118 * _e10356));
                            let _e10365 = (1f / sin(_e10356));
                            w_u002e_sroa_u002e_0_u002e_0_6 = (((_e10360 * _e10163) + (_e10277 * _e10362)) * _e10365);
                            z_u002e_sroa_u002e_0_u002e_0_6 = (((_e10360 * _e10157) + (_e10279 * _e10362)) * _e10365);
                            y_u002e_sroa_u002e_0_u002e_0_6 = (((_e10360 * _e10151) + (_e10281 * _e10362)) * _e10365);
                            x_u002e_sroa_u002e_0_u002e_0_6 = (((_e10360 * _e10145) + (_e10283 * _e10362)) * _e10365);
                        }
                        let _e10387 = w_u002e_sroa_u002e_0_u002e_0_6;
                        let _e10389 = z_u002e_sroa_u002e_0_u002e_0_6;
                        let _e10391 = y_u002e_sroa_u002e_0_u002e_0_6;
                        let _e10393 = x_u002e_sroa_u002e_0_u002e_0_6;
                        storage_0_2_[_e10123] = bitcast<u32>(((_e10118 * (bitcast<f32>(_e10187) - _e10127)) + _e10127));
                        storage_0_2_[_e10129] = bitcast<u32>(((_e10118 * (bitcast<f32>(_e10193) - _e10133)) + _e10133));
                        storage_0_2_[_e10135] = bitcast<u32>(((_e10118 * (bitcast<f32>(_e10199) - _e10139)) + _e10139));
                        storage_0_2_[(_e10123 | 3u)] = 0u;
                        storage_0_2_[_e10141] = bitcast<u32>(_e10393);
                        storage_0_2_[_e10147] = bitcast<u32>(_e10391);
                        storage_0_2_[_e10153] = bitcast<u32>(_e10389);
                        storage_0_2_[_e10159] = bitcast<u32>(_e10387);
                        storage_0_2_[_e10165] = bitcast<u32>(((_e10118 * (bitcast<f32>(_e10229) - _e10169)) + _e10169));
                        storage_0_2_[_e10171] = bitcast<u32>(((_e10118 * (bitcast<f32>(_e10235) - _e10175)) + _e10175));
                        storage_0_2_[_e10177] = bitcast<u32>(((_e10118 * (bitcast<f32>(_e10241) - _e10181)) + _e10181));
                        storage_0_2_[(_e10123 + 11u)] = 0u;
                    }
                    let _e10444 = (_e10112 + 1u);
                    if (_e10444 == _e8165) {
                        break;
                    } else {
                        joint_u002e_sroa_u002e_0_u002e_0_ = _e10444;
                        continue;
                    }
                }
                let _e10462 = (_e8169 + 1u);
                if (_e10462 == _e8158) {
                    break;
                } else {
                    layer_u002e_sroa_u002e_0_u002e_0_ = _e10462;
                    continue;
                }
            }
        }
    }
    let _e10511 = storage_0_0_[(_e8 | 16u)];
    let _e10516 = storage_0_0_[(_e8 | 17u)];
    joint_u002e_sroa_u002e_0_ = 0u;
    loop {
        let _e10522 = joint_u002e_sroa_u002e_0_;
        let _e10525 = ((_e10522 + _e23) * 12u);
        let _e10528 = storage_0_2_[_e10525];
        let _e10533 = storage_0_2_[(_e10525 | 1u)];
        let _e10538 = storage_0_2_[(_e10525 | 2u)];
        let _e10543 = storage_0_2_[(_e10525 + 4u)];
        let _e10548 = storage_0_2_[(_e10525 + 5u)];
        let _e10553 = storage_0_2_[(_e10525 + 6u)];
        let _e10558 = storage_0_2_[(_e10525 + 7u)];
        let _e10563 = storage_0_2_[(_e10525 + 8u)];
        let _e10568 = storage_0_2_[(_e10525 + 9u)];
        let _e10573 = storage_0_2_[(_e10525 + 10u)];
        let _e10576 = ((_e10522 + _e10511) * 12u);
        storage_0_3_[_e10576] = _e10528;
        storage_0_3_[(_e10576 | 1u)] = _e10533;
        storage_0_3_[(_e10576 | 2u)] = _e10538;
        storage_0_3_[(_e10576 | 3u)] = 0u;
        storage_0_3_[(_e10576 + 4u)] = _e10543;
        storage_0_3_[(_e10576 + 5u)] = _e10548;
        storage_0_3_[(_e10576 + 6u)] = _e10553;
        storage_0_3_[(_e10576 + 7u)] = _e10558;
        storage_0_3_[(_e10576 + 8u)] = _e10563;
        storage_0_3_[(_e10576 + 9u)] = _e10568;
        storage_0_3_[(_e10576 + 10u)] = _e10573;
        storage_0_3_[(_e10576 + 11u)] = 0u;
        let _e10627 = ((_e10522 + _e10516) << 2u);
        storage_0_4_[_e10627] = _e10543;
        storage_0_4_[(_e10627 | 1u)] = _e10548;
        storage_0_4_[(_e10627 | 2u)] = _e10553;
        storage_0_4_[(_e10627 | 3u)] = _e10558;
        let _e10643 = (_e10522 + 1u);
        if (_e10643 == max(_e11, 1u)) {
            break;
        } else {
            joint_u002e_sroa_u002e_0_ = _e10643;
            continue;
        }
    }
    return;
}
