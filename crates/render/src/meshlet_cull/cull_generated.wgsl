struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: vec4<f32>,
    f5_: vec4<f32>,
    f6_: vec4<f32>,
    f7_: u32,
    f8_: u32,
    f9_: u32,
    f10_: u32,
    f11_: u32,
    f12_: u32,
    f13_: u32,
    f14_: u32,
    f15_: u32,
    f16_: u32,
    f17_: u32,
    f18_: u32,
    f19_: vec4<f32>,
    f20_: vec4<f32>,
    f21_: vec4<f32>,
    f22_: vec4<f32>,
}

struct UniformStruct1_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: u32,
    f5_: u32,
    f6_: u32,
    f7_: u32,
    f8_: u32,
    f9_: u32,
    f10_: u32,
    f11_: u32,
}

struct UniformStruct2_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
    f4_: u32,
    f5_: u32,
    f6_: u32,
    f7_: u32,
}

@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(3)
var<storage> storage_0_3_: array<u32>;
@group(0) @binding(2)
var<storage> storage_0_2_: array<u32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(5)
var<storage> storage_0_5_: array<f32>;
@group(0) @binding(6)
var<storage, read_write> atomic_storage_0_6_: array<atomic<u32>>;
@group(0) @binding(7)
var<storage, read_write> storage_0_7_: array<u32>;
@group(0) @binding(8)
var<storage, read_write> storage_0_8_: array<u32>;
@group(0) @binding(4)
var<uniform> uniform_struct_0_4_: UniformStruct1_;
@group(0) @binding(10)
var<storage> storage_0_10_: array<f32>;
@group(0) @binding(9)
var<storage, read_write> storage_0_9_: array<u32>;
@group(0) @binding(4)
var<uniform> uniform_struct_0_4_1: UniformStruct2_;
@group(0) @binding(11)
var<storage, read_write> storage_0_11_: array<u32>;
@group(0) @binding(12)
var<storage> storage_0_12_: array<u32>;
@group(0) @binding(14)
var<storage, read_write> storage_0_14_: array<u32>;
@group(0) @binding(13)
var<storage> storage_0_13_: array<f32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    let _e4 = uniform_struct_0_0_.f7_;
    let _e7 = uniform_struct_0_0_.f8_;
    let _e10 = uniform_struct_0_0_.f9_;
    let _e13 = uniform_struct_0_0_.f10_;
    let _e16 = uniform_struct_0_0_.f11_;
    let _e19 = uniform_struct_0_0_.f12_;
    let _e22 = uniform_struct_0_0_.f13_;
    let _e27 = uniform_struct_0_0_.f6_.x;
    let _e31 = uniform_struct_0_0_.f6_.y;
    let _e35 = uniform_struct_0_0_.f6_.z;
    let _e38 = uniform_struct_0_0_.f17_;
    let _e41 = uniform_struct_0_0_.f18_;
    let _e45 = uniform_struct_0_0_.f19_.x;
    let _e49 = uniform_struct_0_0_.f20_.x;
    let _e53 = uniform_struct_0_0_.f21_.x;
    let _e57 = uniform_struct_0_0_.f22_.x;
    let _e61 = uniform_struct_0_0_.f19_.y;
    let _e65 = uniform_struct_0_0_.f20_.y;
    let _e69 = uniform_struct_0_0_.f21_.y;
    let _e73 = uniform_struct_0_0_.f22_.y;
    let _e77 = uniform_struct_0_0_.f19_.w;
    let _e81 = uniform_struct_0_0_.f20_.w;
    let _e85 = uniform_struct_0_0_.f21_.w;
    let _e89 = uniform_struct_0_0_.f22_.w;
    let _e97 = (f32(_e41) * 0.5f);
    let _e100 = (f32(_e38) * 0.5f);
    if (global_invocation_id.y < _e16) {
    } else {
        return;
    }
    let _e105 = storage_0_3_[_e7];
    if ((global_invocation_id.x >= _e10) | (global_invocation_id.x >= _e105)) {
        return;
    }
    let _e112 = storage_0_2_[(_e4 + global_invocation_id.x)];
    let _e113 = (global_invocation_id.y + _e13);
    let _e115 = (_e112 * 52u);
    let _e118 = storage_0_1_[_e115];
    let _e123 = storage_0_1_[(_e115 | 1u)];
    let _e128 = storage_0_1_[(_e115 | 2u)];
    let _e133 = storage_0_1_[(_e115 + 4u)];
    let _e138 = storage_0_1_[(_e115 + 5u)];
    let _e143 = storage_0_1_[(_e115 + 6u)];
    let _e148 = storage_0_1_[(_e115 + 8u)];
    let _e153 = storage_0_1_[(_e115 + 9u)];
    let _e158 = storage_0_1_[(_e115 + 10u)];
    let _e163 = storage_0_1_[(_e115 + 12u)];
    let _e168 = storage_0_1_[(_e115 + 13u)];
    let _e173 = storage_0_1_[(_e115 + 14u)];
    let _e175 = (_e113 << 3u);
    let _e178 = storage_0_5_[_e175];
    let _e183 = storage_0_5_[(_e175 | 1u)];
    let _e188 = storage_0_5_[(_e175 | 2u)];
    let _e193 = storage_0_5_[(_e175 | 3u)];
    let _e198 = storage_0_5_[(_e175 | 4u)];
    let _e203 = storage_0_5_[(_e175 | 5u)];
    let _e208 = storage_0_5_[(_e175 | 6u)];
    let _e213 = storage_0_5_[(_e175 | 7u)];
    let _e214 = (_e118 * _e178);
    let _e215 = (_e133 * _e183);
    let _e216 = (_e148 * _e188);
    let _e219 = (_e163 + ((_e214 + _e215) + _e216));
    let _e227 = (_e123 * _e178);
    let _e228 = (_e138 * _e183);
    let _e229 = (_e153 * _e188);
    let _e232 = (_e168 + ((_e227 + _e228) + _e229));
    let _e240 = (_e128 * _e178);
    let _e241 = (_e143 * _e183);
    let _e242 = (_e158 * _e188);
    let _e245 = (_e173 + ((_e240 + _e241) + _e242));
    let _e257 = (((_e118 * _e118) + (_e123 * _e123)) + (_e128 * _e128));
    let _e262 = (((_e133 * _e133) + (_e138 * _e138)) + (_e143 * _e143));
    let _e264 = select(_e257, _e262, (_e262 > _e257));
    let _e269 = (((_e148 * _e148) + (_e153 * _e153)) + (_e158 * _e158));
    let _e271 = select(_e264, _e269, (_e269 > _e264));
    let _e273 = (_e193 * sqrt(_e271));
    let _e281 = (((((((abs(_e214) + abs(_e215)) + abs(_e216)) + abs(_e163)) + (((abs(_e227) + abs(_e228)) + abs(_e229)) + abs(_e168))) + (((abs(_e240) + abs(_e241)) + abs(_e242)) + abs(_e173))) * 0.0000009536743f) + (_e273 + (_e273 * 0.00390625f)));
    let _e284 = uniform_struct_0_0_.f0_;
    let _e291 = uniform_struct_0_0_.f0_.w;
    let _e296 = ((abs(_e291) * 0.0000009536743f) + (dot(vec4<f32>(_e219, _e232, _e245, 1f), _e284) + _e281));
    let _e299 = uniform_struct_0_0_.f1_;
    let _e306 = uniform_struct_0_0_.f1_.w;
    let _e311 = ((dot(vec4<f32>(_e219, _e232, _e245, 1f), _e299) + _e281) + (abs(_e306) * 0.0000009536743f));
    let _e314 = uniform_struct_0_0_.f2_;
    let _e321 = uniform_struct_0_0_.f2_.w;
    let _e326 = ((_e281 + dot(vec4<f32>(_e219, _e232, _e245, 1f), _e314)) + (abs(_e321) * 0.0000009536743f));
    let _e329 = uniform_struct_0_0_.f3_;
    let _e336 = uniform_struct_0_0_.f3_.w;
    let _e341 = ((_e281 + dot(vec4<f32>(_e219, _e232, _e245, 1f), _e329)) + (abs(_e336) * 0.0000009536743f));
    let _e344 = uniform_struct_0_0_.f4_;
    let _e351 = uniform_struct_0_0_.f4_.w;
    let _e356 = ((_e281 + dot(vec4<f32>(_e219, _e232, _e245, 1f), _e344)) + (abs(_e351) * 0.0000009536743f));
    let _e359 = uniform_struct_0_0_.f5_;
    let _e366 = uniform_struct_0_0_.f5_.w;
    let _e371 = ((_e281 + dot(vec4<f32>(_e219, _e232, _e245, 1f), _e359)) + (abs(_e366) * 0.0000009536743f));
    let _e373 = select(_e296, _e311, (_e311 < _e296));
    let _e375 = select(_e326, _e341, (_e341 < _e326));
    let _e377 = select(_e373, _e375, (_e375 < _e373));
    let _e379 = select(_e356, _e371, (_e371 < _e356));
    if (select(_e377, _e379, (_e379 < _e377)) < 0f) {
        return;
    }
    let _e384 = (_e27 - _e163);
    let _e385 = (_e31 - _e168);
    let _e386 = (_e35 - _e173);
    let _e389 = ((_e138 * _e158) - (_e143 * _e153));
    let _e392 = ((_e143 * _e148) - (_e133 * _e158));
    let _e395 = ((_e133 * _e153) - (_e138 * _e148));
    let _e418 = ((_e128 * _e395) + ((_e118 * _e389) + (_e123 * _e392)));
    let _e423 = select(0f, 1f, (_e418 > 0f));
    let _e428 = (_e423 / select(_e418, 0.000000000000000000000000000000000000011754944f, (_e418 < 0.000000000000000000000000000000000000011754944f)));
    let _e435 = (_e178 - ((((_e389 * _e384) + (_e392 * _e385)) + (_e395 * _e386)) * _e428));
    let _e442 = (_e183 - ((((((_e128 * _e153) - (_e123 * _e158)) * _e384) + (((_e118 * _e158) - (_e128 * _e148)) * _e385)) + (((_e123 * _e148) - (_e118 * _e153)) * _e386)) * _e428));
    let _e449 = (_e188 - ((((((_e123 * _e143) - (_e128 * _e138)) * _e384) + (((_e128 * _e133) - (_e118 * _e143)) * _e385)) + (((_e118 * _e138) - (_e123 * _e133)) * _e386)) * _e428));
    let _e455 = sqrt(((_e449 * _e449) + ((_e435 * _e435) + (_e442 * _e442))));
    let _e467 = ((((_e449 * _e208) + ((_e198 * _e435) + (_e203 * _e442))) - (_e193 + (_e213 * _e455))) - ((_e193 + _e455) * 0.0078125f));
    let _e468 = (_e423 * _e467);
    if ((select(_e468, _e467, (_e467 < _e468)) * f32(_e22)) > 0f) {
        return;
    }
    let _e480 = (((abs(_e214) + abs(_e215)) + abs(_e216)) + abs(_e163));
    let _e487 = (((abs(_e227) + abs(_e228)) + abs(_e229)) + abs(_e168));
    let _e494 = (((abs(_e240) + abs(_e241)) + abs(_e242)) + abs(_e173));
    let _e496 = (_e193 * sqrt(_e271));
    let _e504 = ((((_e480 + _e487) + _e494) * 0.0000009536743f) + (_e496 + (_e496 * 0.00390625f)));
    let _e510 = (_e57 + ((_e53 * _e245) + ((_e45 * _e219) + (_e49 * _e232))));
    let _e519 = (_e504 * 3f);
    let _e521 = (_e480 + _e519);
    let _e524 = (_e487 + _e519);
    let _e528 = (_e494 + _e519);
    let _e538 = (_e73 + ((_e69 * _e245) + ((_e61 * _e219) + (_e65 * _e232))));
    let _e561 = (_e89 + ((_e85 * _e245) + ((_e77 * _e219) + (_e81 * _e232))));
    let _e584 = ((((abs(_e57) + ((abs(_e53) * _e528) + ((abs(_e45) * _e521) + (abs(_e49) * _e524)))) + (abs(_e73) + (((_e521 * abs(_e61)) + (_e524 * abs(_e65))) + (_e528 * abs(_e69))))) + ((abs(_e89) + (((_e521 * abs(_e77)) + (_e524 * abs(_e81))) + (_e528 * abs(_e85)))) * 2f)) * 0.0000009536743f);
    let _e585 = ((sqrt((((_e45 * _e45) + (_e49 * _e49)) + (_e53 * _e53))) * _e504) + _e584);
    let _e586 = ((_e504 * sqrt((((_e61 * _e61) + (_e65 * _e65)) + (_e69 * _e69)))) + _e584);
    let _e587 = ((_e504 * sqrt((((_e77 * _e77) + (_e81 * _e81)) + (_e85 * _e85)))) + _e584);
    let _e588 = (_e561 - _e587);
    let _e589 = (_e561 + _e587);
    let _e590 = (_e510 - _e585);
    let _e591 = (_e510 + _e585);
    let _e601 = (_e100 + (_e100 * (_e590 / select(_e589, _e588, (_e590 < 0f)))));
    let _e603 = (_e100 + (_e100 * (_e591 / select(_e589, _e588, (_e591 > 0f)))));
    let _e610 = (((abs(_e601) + abs(_e603)) * 0.0000009536743f) + 0.0625f);
    let _e619 = (ceil(((_e601 - _e610) + -0.5f)) - floor(((_e610 + _e603) + -0.5f)));
    let _e620 = (_e538 - _e586);
    let _e621 = (_e538 + _e586);
    let _e631 = (_e97 + (_e97 * (_e620 / select(_e589, _e588, (_e620 < 0f)))));
    let _e633 = (_e97 + (_e97 * (_e621 / select(_e589, _e588, (_e621 > 0f)))));
    let _e640 = (((abs(_e631) + abs(_e633)) * 0.0000009536743f) + 0.0625f);
    let _e649 = (ceil(((_e631 - _e640) + -0.5f)) - floor(((_e640 + _e633) + -0.5f)));
    if ((select(1f, 0f, (_e38 == 0u)) * select(0f, select(_e619, _e649, (_e649 > _e619)), (_e588 > 0.000001f))) > 0f) {
        return;
    }
    let _e666 = atomicAdd((&atomic_storage_0_6_[((_e113 * 5u) + 1u)]), 1u);
    storage_0_7_[(_e666 + (_e113 * _e19))] = _e112;
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_args(@builtin(global_invocation_id) global_invocation_id_1: vec3<u32>) {
    let _e4 = uniform_struct_0_0_.f8_;
    let _e7 = uniform_struct_0_0_.f9_;
    let _e10 = uniform_struct_0_0_.f10_;
    let _e13 = uniform_struct_0_0_.f11_;
    let _e16 = uniform_struct_0_0_.f14_;
    let _e19 = uniform_struct_0_0_.f15_;
    let _e22 = uniform_struct_0_0_.f16_;
    if (global_invocation_id_1.x < _e13) {
        let _e24 = (_e10 + global_invocation_id_1.x);
        let _e26 = (_e24 * 5u);
        let _e28 = (_e26 + 1u);
        let _e30 = (_e26 + 4u);
        let _e34 = atomicAdd((&atomic_storage_0_6_[_e28]), 0u);
        let _e39 = atomicAdd((&atomic_storage_0_6_[_e28]), (0u - _e34));
        let _e43 = atomicAdd((&atomic_storage_0_6_[_e30]), 0u);
        let _e48 = atomicAdd((&atomic_storage_0_6_[_e30]), ((_e22 * _e24) - _e43));
    }
    if (global_invocation_id_1.x == 0u) {
    } else {
        return;
    }
    let _e53 = storage_0_3_[_e4];
    let _e54 = min(_e53, _e7);
    let _e67 = (_e16 * 3u);
    storage_0_8_[_e67] = min(((_e54 >> 6u) + select(0u, 1u, ((_e54 & 63u) != 0u))), _e19);
    storage_0_8_[(_e67 + 1u)] = _e13;
    storage_0_8_[(_e67 + 2u)] = 1u;
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_early(@builtin(global_invocation_id) global_invocation_id_2: vec3<u32>) {
    var depth_u002e_sroa_u002e_0_u002e_0_: f32;
    var far_u002e_sroa_u002e_0_u002e_0_: f32;
    var far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var far_u002e_sroa_u002e_0_u002e_1_: f32;
    var far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa: f32;
    var first_x_u002e_sroa_u002e_0_u002e_0_: u32;
    var first_x_u002e_sroa_u002e_0_u002e_1_: u32;
    var first_y_u002e_sroa_u002e_0_u002e_0_: u32;
    var first_y_u002e_sroa_u002e_0_u002e_1_: u32;
    var first_y_u002e_sroa_u002e_0_u002e_2_: u32;
    var height_u002e_sroa_u002e_0_u002e_1_: u32;
    var height_u002e_sroa_u002e_0_u002e_2_: u32;
    var last_x_u002e_sroa_u002e_0_u002e_0_: u32;
    var last_x_u002e_sroa_u002e_0_u002e_1_: u32;
    var last_y_u002e_sroa_u002e_0_u002e_0_: u32;
    var last_y_u002e_sroa_u002e_0_u002e_1_: u32;
    var level_u002e_sroa_u002e_0_u002e_0_: u32;
    var level_u002e_sroa_u002e_0_u002e_1_: u32;
    var offset_u002e_sroa_u002e_0_u002e_0_: u32;
    var offset_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_depth_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa: f32;
    var out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_: u32;
    var out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_offset_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_width_u002e_sroa_u002e_0_u002e_2_: u32;
    var step_u002e_sroa_u002e_0_u002e_0_: u32;
    var tx_u002e_sroa_u002e_0_u002e_0_: u32;
    var width_u002e_sroa_u002e_0_u002e_1_: u32;
    var width_u002e_sroa_u002e_0_u002e_2_: u32;

    let _e4 = uniform_struct_0_4_.f7_;
    let _e7 = uniform_struct_0_4_.f8_;
    let _e10 = uniform_struct_0_0_.f7_;
    let _e13 = uniform_struct_0_0_.f8_;
    let _e16 = uniform_struct_0_0_.f9_;
    let _e19 = uniform_struct_0_0_.f10_;
    let _e22 = uniform_struct_0_0_.f11_;
    let _e25 = uniform_struct_0_0_.f12_;
    let _e28 = uniform_struct_0_0_.f13_;
    let _e33 = uniform_struct_0_0_.f6_.x;
    let _e37 = uniform_struct_0_0_.f6_.y;
    let _e41 = uniform_struct_0_0_.f6_.z;
    let _e44 = uniform_struct_0_0_.f17_;
    let _e47 = uniform_struct_0_0_.f18_;
    let _e51 = uniform_struct_0_0_.f19_.x;
    let _e55 = uniform_struct_0_0_.f20_.x;
    let _e59 = uniform_struct_0_0_.f21_.x;
    let _e63 = uniform_struct_0_0_.f22_.x;
    let _e67 = uniform_struct_0_0_.f19_.y;
    let _e71 = uniform_struct_0_0_.f20_.y;
    let _e75 = uniform_struct_0_0_.f21_.y;
    let _e79 = uniform_struct_0_0_.f22_.y;
    let _e83 = uniform_struct_0_0_.f19_.w;
    let _e87 = uniform_struct_0_0_.f20_.w;
    let _e91 = uniform_struct_0_0_.f21_.w;
    let _e95 = uniform_struct_0_0_.f22_.w;
    let _e103 = (f32(_e47) * 0.5f);
    let _e106 = (f32(_e44) * 0.5f);
    if (global_invocation_id_2.y < _e22) {
    } else {
        return;
    }
    let _e111 = storage_0_3_[_e13];
    if ((global_invocation_id_2.x >= _e16) | (global_invocation_id_2.x >= _e111)) {
        return;
    }
    let _e118 = storage_0_2_[(_e10 + global_invocation_id_2.x)];
    let _e119 = (global_invocation_id_2.y + _e19);
    let _e121 = (_e118 * 52u);
    let _e124 = storage_0_1_[_e121];
    let _e129 = storage_0_1_[(_e121 | 1u)];
    let _e134 = storage_0_1_[(_e121 | 2u)];
    let _e139 = storage_0_1_[(_e121 + 4u)];
    let _e144 = storage_0_1_[(_e121 + 5u)];
    let _e149 = storage_0_1_[(_e121 + 6u)];
    let _e154 = storage_0_1_[(_e121 + 8u)];
    let _e159 = storage_0_1_[(_e121 + 9u)];
    let _e164 = storage_0_1_[(_e121 + 10u)];
    let _e169 = storage_0_1_[(_e121 + 12u)];
    let _e174 = storage_0_1_[(_e121 + 13u)];
    let _e179 = storage_0_1_[(_e121 + 14u)];
    let _e181 = (_e119 << 3u);
    let _e184 = storage_0_5_[_e181];
    let _e189 = storage_0_5_[(_e181 | 1u)];
    let _e194 = storage_0_5_[(_e181 | 2u)];
    let _e199 = storage_0_5_[(_e181 | 3u)];
    let _e204 = storage_0_5_[(_e181 | 4u)];
    let _e209 = storage_0_5_[(_e181 | 5u)];
    let _e214 = storage_0_5_[(_e181 | 6u)];
    let _e219 = storage_0_5_[(_e181 | 7u)];
    let _e220 = (_e124 * _e184);
    let _e221 = (_e139 * _e189);
    let _e222 = (_e154 * _e194);
    let _e225 = (_e169 + ((_e220 + _e221) + _e222));
    let _e233 = (_e129 * _e184);
    let _e234 = (_e144 * _e189);
    let _e235 = (_e159 * _e194);
    let _e238 = (_e174 + ((_e233 + _e234) + _e235));
    let _e246 = (_e134 * _e184);
    let _e247 = (_e149 * _e189);
    let _e248 = (_e164 * _e194);
    let _e251 = (_e179 + ((_e246 + _e247) + _e248));
    let _e263 = (((_e124 * _e124) + (_e129 * _e129)) + (_e134 * _e134));
    let _e268 = (((_e139 * _e139) + (_e144 * _e144)) + (_e149 * _e149));
    let _e270 = select(_e263, _e268, (_e268 > _e263));
    let _e275 = (((_e154 * _e154) + (_e159 * _e159)) + (_e164 * _e164));
    let _e277 = select(_e270, _e275, (_e275 > _e270));
    let _e279 = (_e199 * sqrt(_e277));
    let _e287 = (((((((abs(_e220) + abs(_e221)) + abs(_e222)) + abs(_e169)) + (((abs(_e233) + abs(_e234)) + abs(_e235)) + abs(_e174))) + (((abs(_e246) + abs(_e247)) + abs(_e248)) + abs(_e179))) * 0.0000009536743f) + (_e279 + (_e279 * 0.00390625f)));
    let _e290 = uniform_struct_0_0_.f0_;
    let _e297 = uniform_struct_0_0_.f0_.w;
    let _e302 = ((abs(_e297) * 0.0000009536743f) + (dot(vec4<f32>(_e225, _e238, _e251, 1f), _e290) + _e287));
    let _e305 = uniform_struct_0_0_.f1_;
    let _e312 = uniform_struct_0_0_.f1_.w;
    let _e317 = ((dot(vec4<f32>(_e225, _e238, _e251, 1f), _e305) + _e287) + (abs(_e312) * 0.0000009536743f));
    let _e320 = uniform_struct_0_0_.f2_;
    let _e327 = uniform_struct_0_0_.f2_.w;
    let _e332 = ((_e287 + dot(vec4<f32>(_e225, _e238, _e251, 1f), _e320)) + (abs(_e327) * 0.0000009536743f));
    let _e335 = uniform_struct_0_0_.f3_;
    let _e342 = uniform_struct_0_0_.f3_.w;
    let _e347 = ((_e287 + dot(vec4<f32>(_e225, _e238, _e251, 1f), _e335)) + (abs(_e342) * 0.0000009536743f));
    let _e350 = uniform_struct_0_0_.f4_;
    let _e357 = uniform_struct_0_0_.f4_.w;
    let _e362 = ((_e287 + dot(vec4<f32>(_e225, _e238, _e251, 1f), _e350)) + (abs(_e357) * 0.0000009536743f));
    let _e365 = uniform_struct_0_0_.f5_;
    let _e372 = uniform_struct_0_0_.f5_.w;
    let _e377 = ((_e287 + dot(vec4<f32>(_e225, _e238, _e251, 1f), _e365)) + (abs(_e372) * 0.0000009536743f));
    let _e379 = select(_e302, _e317, (_e317 < _e302));
    let _e381 = select(_e332, _e347, (_e347 < _e332));
    let _e383 = select(_e379, _e381, (_e381 < _e379));
    let _e385 = select(_e362, _e377, (_e377 < _e362));
    if (select(_e383, _e385, (_e385 < _e383)) < 0f) {
        return;
    }
    let _e390 = (_e33 - _e169);
    let _e391 = (_e37 - _e174);
    let _e392 = (_e41 - _e179);
    let _e395 = ((_e144 * _e164) - (_e149 * _e159));
    let _e398 = ((_e149 * _e154) - (_e139 * _e164));
    let _e401 = ((_e139 * _e159) - (_e144 * _e154));
    let _e424 = ((_e134 * _e401) + ((_e124 * _e395) + (_e129 * _e398)));
    let _e429 = select(0f, 1f, (_e424 > 0f));
    let _e434 = (_e429 / select(_e424, 0.000000000000000000000000000000000000011754944f, (_e424 < 0.000000000000000000000000000000000000011754944f)));
    let _e441 = (_e184 - ((((_e395 * _e390) + (_e398 * _e391)) + (_e401 * _e392)) * _e434));
    let _e448 = (_e189 - ((((((_e134 * _e159) - (_e129 * _e164)) * _e390) + (((_e124 * _e164) - (_e134 * _e154)) * _e391)) + (((_e129 * _e154) - (_e124 * _e159)) * _e392)) * _e434));
    let _e455 = (_e194 - ((((((_e129 * _e149) - (_e134 * _e144)) * _e390) + (((_e134 * _e139) - (_e124 * _e149)) * _e391)) + (((_e124 * _e144) - (_e129 * _e139)) * _e392)) * _e434));
    let _e461 = sqrt(((_e455 * _e455) + ((_e441 * _e441) + (_e448 * _e448))));
    let _e473 = ((((_e455 * _e214) + ((_e204 * _e441) + (_e209 * _e448))) - (_e199 + (_e219 * _e461))) - ((_e199 + _e461) * 0.0078125f));
    let _e474 = (_e429 * _e473);
    if ((select(_e474, _e473, (_e473 < _e474)) * f32(_e28)) > 0f) {
        return;
    }
    let _e486 = (((abs(_e220) + abs(_e221)) + abs(_e222)) + abs(_e169));
    let _e493 = (((abs(_e233) + abs(_e234)) + abs(_e235)) + abs(_e174));
    let _e500 = (((abs(_e246) + abs(_e247)) + abs(_e248)) + abs(_e179));
    let _e502 = (_e199 * sqrt(_e277));
    let _e510 = ((((_e486 + _e493) + _e500) * 0.0000009536743f) + (_e502 + (_e502 * 0.00390625f)));
    let _e516 = (_e63 + ((_e59 * _e251) + ((_e51 * _e225) + (_e55 * _e238))));
    let _e525 = (_e510 * 3f);
    let _e527 = (_e486 + _e525);
    let _e530 = (_e493 + _e525);
    let _e534 = (_e500 + _e525);
    let _e544 = (_e79 + ((_e75 * _e251) + ((_e67 * _e225) + (_e71 * _e238))));
    let _e567 = (_e95 + ((_e91 * _e251) + ((_e83 * _e225) + (_e87 * _e238))));
    let _e590 = ((((abs(_e63) + ((abs(_e59) * _e534) + ((abs(_e51) * _e527) + (abs(_e55) * _e530)))) + (abs(_e79) + (((_e527 * abs(_e67)) + (_e530 * abs(_e71))) + (_e534 * abs(_e75))))) + ((abs(_e95) + (((_e527 * abs(_e83)) + (_e530 * abs(_e87))) + (_e534 * abs(_e91)))) * 2f)) * 0.0000009536743f);
    let _e591 = ((sqrt((((_e51 * _e51) + (_e55 * _e55)) + (_e59 * _e59))) * _e510) + _e590);
    let _e592 = ((_e510 * sqrt((((_e67 * _e67) + (_e71 * _e71)) + (_e75 * _e75)))) + _e590);
    let _e593 = ((_e510 * sqrt((((_e83 * _e83) + (_e87 * _e87)) + (_e91 * _e91)))) + _e590);
    let _e594 = (_e567 - _e593);
    let _e595 = (_e567 + _e593);
    let _e596 = (_e516 - _e591);
    let _e597 = (_e516 + _e591);
    let _e607 = (_e106 + (_e106 * (_e596 / select(_e595, _e594, (_e596 < 0f)))));
    let _e609 = (_e106 + (_e106 * (_e597 / select(_e595, _e594, (_e597 > 0f)))));
    let _e616 = (((abs(_e607) + abs(_e609)) * 0.0000009536743f) + 0.0625f);
    let _e625 = (ceil(((_e607 - _e616) + -0.5f)) - floor(((_e616 + _e609) + -0.5f)));
    let _e626 = (_e544 - _e592);
    let _e627 = (_e544 + _e592);
    let _e637 = (_e103 + (_e103 * (_e626 / select(_e595, _e594, (_e626 < 0f)))));
    let _e639 = (_e103 + (_e103 * (_e627 / select(_e595, _e594, (_e627 > 0f)))));
    let _e646 = (((abs(_e637) + abs(_e639)) * 0.0000009536743f) + 0.0625f);
    let _e655 = (ceil(((_e637 - _e646) + -0.5f)) - floor(((_e646 + _e639) + -0.5f)));
    if ((select(1f, 0f, (_e44 == 0u)) * select(0f, select(_e625, _e655, (_e655 > _e625)), (_e594 > 0.000001f))) > 0f) {
        return;
    }
    let _e687 = (_e199 * sqrt(_e277));
    let _e695 = (((((((abs(_e220) + abs(_e221)) + abs(_e222)) + abs(_e169)) + (((abs(_e233) + abs(_e234)) + abs(_e235)) + abs(_e174))) + (((abs(_e246) + abs(_e247)) + abs(_e248)) + abs(_e179))) * 0.0000009536743f) + (_e687 + (_e687 * 0.00390625f)));
    if !((_e695 >= 0f)) {
        let _e706 = atomicAdd((&atomic_storage_0_6_[((_e119 * 5u) + 1u)]), 1u);
        storage_0_7_[(_e706 + (_e119 * _e25))] = _e118;
    } else {
        let _e713 = uniform_struct_0_4_.f6_;
        if (_e713 == 0u) {
            let _e723 = atomicAdd((&atomic_storage_0_6_[((_e119 * 5u) + 1u)]), 1u);
            storage_0_7_[(_e723 + (_e119 * _e25))] = _e118;
        } else {
            let _e728 = (_e225 - _e695);
            let _e729 = (_e225 + _e695);
            let _e730 = (_e238 - _e695);
            let _e731 = (_e238 + _e695);
            let _e732 = (_e251 - _e695);
            let _e733 = (_e251 + _e695);
            let _e737 = uniform_struct_0_4_.f0_.w;
            let _e742 = uniform_struct_0_4_.f1_.w;
            let _e748 = uniform_struct_0_4_.f2_.w;
            let _e754 = uniform_struct_0_4_.f3_.w;
            let _e755 = (_e754 + (((_e728 * _e737) + (_e730 * _e742)) + (_e732 * _e748)));
            if (_e755 > 0.000001f) {
                let _e761 = uniform_struct_0_4_.f0_.x;
                let _e765 = uniform_struct_0_4_.f1_.x;
                let _e769 = uniform_struct_0_4_.f2_.x;
                let _e773 = uniform_struct_0_4_.f3_.x;
                let _e777 = uniform_struct_0_4_.f0_.y;
                let _e781 = uniform_struct_0_4_.f1_.y;
                let _e785 = uniform_struct_0_4_.f2_.y;
                let _e789 = uniform_struct_0_4_.f3_.y;
                let _e793 = uniform_struct_0_4_.f0_.z;
                let _e797 = uniform_struct_0_4_.f1_.z;
                let _e801 = uniform_struct_0_4_.f2_.z;
                let _e805 = uniform_struct_0_4_.f3_.z;
                let _e809 = uniform_struct_0_4_.f0_.w;
                let _e814 = uniform_struct_0_4_.f1_.w;
                let _e820 = uniform_struct_0_4_.f2_.w;
                let _e826 = uniform_struct_0_4_.f3_.w;
                let _e827 = (_e826 + (((_e729 * _e809) + (_e730 * _e814)) + (_e732 * _e820)));
                if (_e827 > 0.000001f) {
                    let _e833 = uniform_struct_0_4_.f0_.x;
                    let _e837 = uniform_struct_0_4_.f1_.x;
                    let _e841 = uniform_struct_0_4_.f2_.x;
                    let _e845 = uniform_struct_0_4_.f3_.x;
                    let _e849 = uniform_struct_0_4_.f0_.y;
                    let _e853 = uniform_struct_0_4_.f1_.y;
                    let _e857 = uniform_struct_0_4_.f2_.y;
                    let _e861 = uniform_struct_0_4_.f3_.y;
                    let _e865 = uniform_struct_0_4_.f0_.z;
                    let _e869 = uniform_struct_0_4_.f1_.z;
                    let _e873 = uniform_struct_0_4_.f2_.z;
                    let _e877 = uniform_struct_0_4_.f3_.z;
                    let _e881 = uniform_struct_0_4_.f0_.w;
                    let _e886 = uniform_struct_0_4_.f1_.w;
                    let _e892 = uniform_struct_0_4_.f2_.w;
                    let _e898 = uniform_struct_0_4_.f3_.w;
                    let _e899 = (_e898 + (((_e728 * _e881) + (_e731 * _e886)) + (_e732 * _e892)));
                    if (_e899 > 0.000001f) {
                        let _e905 = uniform_struct_0_4_.f0_.x;
                        let _e909 = uniform_struct_0_4_.f1_.x;
                        let _e913 = uniform_struct_0_4_.f2_.x;
                        let _e917 = uniform_struct_0_4_.f3_.x;
                        let _e921 = uniform_struct_0_4_.f0_.y;
                        let _e925 = uniform_struct_0_4_.f1_.y;
                        let _e929 = uniform_struct_0_4_.f2_.y;
                        let _e933 = uniform_struct_0_4_.f3_.y;
                        let _e937 = uniform_struct_0_4_.f0_.z;
                        let _e941 = uniform_struct_0_4_.f1_.z;
                        let _e945 = uniform_struct_0_4_.f2_.z;
                        let _e949 = uniform_struct_0_4_.f3_.z;
                        let _e953 = uniform_struct_0_4_.f0_.w;
                        let _e958 = uniform_struct_0_4_.f1_.w;
                        let _e964 = uniform_struct_0_4_.f2_.w;
                        let _e970 = uniform_struct_0_4_.f3_.w;
                        let _e971 = (_e970 + (((_e729 * _e953) + (_e731 * _e958)) + (_e732 * _e964)));
                        if (_e971 > 0.000001f) {
                            let _e977 = uniform_struct_0_4_.f0_.x;
                            let _e981 = uniform_struct_0_4_.f1_.x;
                            let _e985 = uniform_struct_0_4_.f2_.x;
                            let _e989 = uniform_struct_0_4_.f3_.x;
                            let _e993 = uniform_struct_0_4_.f0_.y;
                            let _e997 = uniform_struct_0_4_.f1_.y;
                            let _e1001 = uniform_struct_0_4_.f2_.y;
                            let _e1005 = uniform_struct_0_4_.f3_.y;
                            let _e1009 = uniform_struct_0_4_.f0_.z;
                            let _e1013 = uniform_struct_0_4_.f1_.z;
                            let _e1017 = uniform_struct_0_4_.f2_.z;
                            let _e1021 = uniform_struct_0_4_.f3_.z;
                            let _e1025 = uniform_struct_0_4_.f0_.w;
                            let _e1030 = uniform_struct_0_4_.f1_.w;
                            let _e1036 = uniform_struct_0_4_.f2_.w;
                            let _e1042 = uniform_struct_0_4_.f3_.w;
                            let _e1043 = (_e1042 + (((_e728 * _e1025) + (_e730 * _e1030)) + (_e733 * _e1036)));
                            if (_e1043 > 0.000001f) {
                                let _e1049 = uniform_struct_0_4_.f0_.x;
                                let _e1053 = uniform_struct_0_4_.f1_.x;
                                let _e1057 = uniform_struct_0_4_.f2_.x;
                                let _e1061 = uniform_struct_0_4_.f3_.x;
                                let _e1065 = uniform_struct_0_4_.f0_.y;
                                let _e1069 = uniform_struct_0_4_.f1_.y;
                                let _e1073 = uniform_struct_0_4_.f2_.y;
                                let _e1077 = uniform_struct_0_4_.f3_.y;
                                let _e1081 = uniform_struct_0_4_.f0_.z;
                                let _e1085 = uniform_struct_0_4_.f1_.z;
                                let _e1089 = uniform_struct_0_4_.f2_.z;
                                let _e1093 = uniform_struct_0_4_.f3_.z;
                                let _e1097 = uniform_struct_0_4_.f0_.w;
                                let _e1102 = uniform_struct_0_4_.f1_.w;
                                let _e1108 = uniform_struct_0_4_.f2_.w;
                                let _e1114 = uniform_struct_0_4_.f3_.w;
                                let _e1115 = (_e1114 + (((_e729 * _e1097) + (_e730 * _e1102)) + (_e733 * _e1108)));
                                if (_e1115 > 0.000001f) {
                                    let _e1121 = uniform_struct_0_4_.f0_.x;
                                    let _e1125 = uniform_struct_0_4_.f1_.x;
                                    let _e1129 = uniform_struct_0_4_.f2_.x;
                                    let _e1133 = uniform_struct_0_4_.f3_.x;
                                    let _e1137 = uniform_struct_0_4_.f0_.y;
                                    let _e1141 = uniform_struct_0_4_.f1_.y;
                                    let _e1145 = uniform_struct_0_4_.f2_.y;
                                    let _e1149 = uniform_struct_0_4_.f3_.y;
                                    let _e1153 = uniform_struct_0_4_.f0_.z;
                                    let _e1157 = uniform_struct_0_4_.f1_.z;
                                    let _e1161 = uniform_struct_0_4_.f2_.z;
                                    let _e1165 = uniform_struct_0_4_.f3_.z;
                                    let _e1169 = uniform_struct_0_4_.f0_.w;
                                    let _e1174 = uniform_struct_0_4_.f1_.w;
                                    let _e1180 = uniform_struct_0_4_.f2_.w;
                                    let _e1186 = uniform_struct_0_4_.f3_.w;
                                    let _e1187 = (_e1186 + (((_e728 * _e1169) + (_e731 * _e1174)) + (_e733 * _e1180)));
                                    if (_e1187 > 0.000001f) {
                                        let _e1193 = uniform_struct_0_4_.f0_.x;
                                        let _e1197 = uniform_struct_0_4_.f1_.x;
                                        let _e1201 = uniform_struct_0_4_.f2_.x;
                                        let _e1205 = uniform_struct_0_4_.f3_.x;
                                        let _e1209 = uniform_struct_0_4_.f0_.y;
                                        let _e1213 = uniform_struct_0_4_.f1_.y;
                                        let _e1217 = uniform_struct_0_4_.f2_.y;
                                        let _e1221 = uniform_struct_0_4_.f3_.y;
                                        let _e1225 = uniform_struct_0_4_.f0_.z;
                                        let _e1229 = uniform_struct_0_4_.f1_.z;
                                        let _e1233 = uniform_struct_0_4_.f2_.z;
                                        let _e1237 = uniform_struct_0_4_.f3_.z;
                                        let _e1241 = uniform_struct_0_4_.f0_.w;
                                        let _e1246 = uniform_struct_0_4_.f1_.w;
                                        let _e1252 = uniform_struct_0_4_.f2_.w;
                                        let _e1258 = uniform_struct_0_4_.f3_.w;
                                        let _e1259 = (_e1258 + (((_e729 * _e1241) + (_e731 * _e1246)) + (_e733 * _e1252)));
                                        if (_e1259 > 0.000001f) {
                                            let _e1268 = ((_e1237 + (((_e728 * _e1225) + (_e731 * _e1229)) + (_e733 * _e1233))) / _e1187);
                                            let _e1275 = ((_e1165 + (((_e729 * _e1153) + (_e730 * _e1157)) + (_e733 * _e1161))) / _e1115);
                                            let _e1282 = ((_e1093 + (((_e728 * _e1081) + (_e730 * _e1085)) + (_e733 * _e1089))) / _e1043);
                                            let _e1289 = ((_e1021 + (((_e729 * _e1009) + (_e731 * _e1013)) + (_e732 * _e1017))) / _e971);
                                            let _e1296 = ((_e949 + (((_e728 * _e937) + (_e731 * _e941)) + (_e732 * _e945))) / _e899);
                                            let _e1303 = ((_e877 + (((_e729 * _e865) + (_e730 * _e869)) + (_e732 * _e873))) / _e827);
                                            let _e1310 = ((_e805 + (((_e728 * _e793) + (_e730 * _e797)) + (_e732 * _e801))) / _e755);
                                            let _e1314 = select(300000000000000000000000000000000000000f, _e1310, (_e1310 < 300000000000000000000000000000000000000f));
                                            let _e1316 = select(_e1314, _e1303, (_e1303 < _e1314));
                                            let _e1318 = select(_e1316, _e1296, (_e1296 < _e1316));
                                            let _e1320 = select(_e1318, _e1289, (_e1289 < _e1318));
                                            let _e1322 = select(_e1320, _e1282, (_e1282 < _e1320));
                                            let _e1324 = select(_e1322, _e1275, (_e1275 < _e1322));
                                            let _e1326 = select(_e1324, _e1268, (_e1268 < _e1324));
                                            let _e1333 = ((_e1221 + (((_e728 * _e1209) + (_e731 * _e1213)) + (_e733 * _e1217))) / _e1187);
                                            let _e1340 = ((_e1149 + (((_e729 * _e1137) + (_e730 * _e1141)) + (_e733 * _e1145))) / _e1115);
                                            let _e1347 = ((_e1077 + (((_e728 * _e1065) + (_e730 * _e1069)) + (_e733 * _e1073))) / _e1043);
                                            let _e1354 = ((_e1005 + (((_e729 * _e993) + (_e731 * _e997)) + (_e732 * _e1001))) / _e971);
                                            let _e1361 = ((_e933 + (((_e728 * _e921) + (_e731 * _e925)) + (_e732 * _e929))) / _e899);
                                            let _e1368 = ((_e861 + (((_e729 * _e849) + (_e730 * _e853)) + (_e732 * _e857))) / _e827);
                                            let _e1375 = ((_e789 + (((_e728 * _e777) + (_e730 * _e781)) + (_e732 * _e785))) / _e755);
                                            let _e1379 = select(-300000000000000000000000000000000000000f, _e1375, (_e1375 > -300000000000000000000000000000000000000f));
                                            let _e1381 = select(_e1379, _e1368, (_e1368 > _e1379));
                                            let _e1383 = select(_e1381, _e1361, (_e1361 > _e1381));
                                            let _e1385 = select(_e1383, _e1354, (_e1354 > _e1383));
                                            let _e1387 = select(_e1385, _e1347, (_e1347 > _e1385));
                                            let _e1389 = select(_e1387, _e1340, (_e1340 > _e1387));
                                            let _e1391 = select(_e1389, _e1333, (_e1333 > _e1389));
                                            let _e1395 = select(300000000000000000000000000000000000000f, _e1375, (_e1375 < 300000000000000000000000000000000000000f));
                                            let _e1397 = select(_e1395, _e1368, (_e1368 < _e1395));
                                            let _e1399 = select(_e1397, _e1361, (_e1361 < _e1397));
                                            let _e1401 = select(_e1399, _e1354, (_e1354 < _e1399));
                                            let _e1403 = select(_e1401, _e1347, (_e1347 < _e1401));
                                            let _e1405 = select(_e1403, _e1340, (_e1340 < _e1403));
                                            let _e1407 = select(_e1405, _e1333, (_e1333 < _e1405));
                                            let _e1414 = ((_e1205 + (((_e728 * _e1193) + (_e731 * _e1197)) + (_e733 * _e1201))) / _e1187);
                                            let _e1421 = ((_e1133 + (((_e729 * _e1121) + (_e730 * _e1125)) + (_e733 * _e1129))) / _e1115);
                                            let _e1428 = ((_e1061 + (((_e728 * _e1049) + (_e730 * _e1053)) + (_e733 * _e1057))) / _e1043);
                                            let _e1435 = ((_e989 + (((_e729 * _e977) + (_e731 * _e981)) + (_e732 * _e985))) / _e971);
                                            let _e1442 = ((_e917 + (((_e728 * _e905) + (_e731 * _e909)) + (_e732 * _e913))) / _e899);
                                            let _e1449 = ((_e845 + (((_e729 * _e833) + (_e730 * _e837)) + (_e732 * _e841))) / _e827);
                                            let _e1456 = ((_e773 + (((_e728 * _e761) + (_e730 * _e765)) + (_e732 * _e769))) / _e755);
                                            let _e1460 = select(-300000000000000000000000000000000000000f, _e1456, (_e1456 > -300000000000000000000000000000000000000f));
                                            let _e1462 = select(_e1460, _e1449, (_e1449 > _e1460));
                                            let _e1464 = select(_e1462, _e1442, (_e1442 > _e1462));
                                            let _e1466 = select(_e1464, _e1435, (_e1435 > _e1464));
                                            let _e1468 = select(_e1466, _e1428, (_e1428 > _e1466));
                                            let _e1470 = select(_e1468, _e1421, (_e1421 > _e1468));
                                            let _e1472 = select(_e1470, _e1414, (_e1414 > _e1470));
                                            let _e1476 = select(300000000000000000000000000000000000000f, _e1456, (_e1456 < 300000000000000000000000000000000000000f));
                                            let _e1478 = select(_e1476, _e1449, (_e1449 < _e1476));
                                            let _e1480 = select(_e1478, _e1442, (_e1442 < _e1478));
                                            let _e1482 = select(_e1480, _e1435, (_e1435 < _e1480));
                                            let _e1484 = select(_e1482, _e1428, (_e1428 < _e1482));
                                            let _e1486 = select(_e1484, _e1421, (_e1421 < _e1484));
                                            let _e1488 = select(_e1486, _e1414, (_e1414 < _e1486));
                                            let _e1492 = uniform_struct_0_4_.f0_.x;
                                            let _e1497 = uniform_struct_0_4_.f1_.x;
                                            let _e1503 = uniform_struct_0_4_.f2_.x;
                                            let _e1509 = uniform_struct_0_4_.f3_.x;
                                            let _e1511 = ((_e1509 + (((_e729 * _e1492) + (_e731 * _e1497)) + (_e733 * _e1503))) / _e1259);
                                            let _e1515 = uniform_struct_0_4_.f0_.y;
                                            let _e1520 = uniform_struct_0_4_.f1_.y;
                                            let _e1526 = uniform_struct_0_4_.f2_.y;
                                            let _e1532 = uniform_struct_0_4_.f3_.y;
                                            let _e1534 = ((_e1532 + (((_e729 * _e1515) + (_e731 * _e1520)) + (_e733 * _e1526))) / _e1259);
                                            let _e1538 = uniform_struct_0_4_.f0_.z;
                                            let _e1543 = uniform_struct_0_4_.f1_.z;
                                            let _e1549 = uniform_struct_0_4_.f2_.z;
                                            let _e1555 = uniform_struct_0_4_.f3_.z;
                                            let _e1557 = ((_e1555 + (((_e729 * _e1538) + (_e731 * _e1543)) + (_e733 * _e1549))) / _e1259);
                                            let _e1559 = select(_e1488, _e1511, (_e1511 < _e1488));
                                            let _e1561 = select(_e1472, _e1511, (_e1511 > _e1472));
                                            let _e1563 = select(_e1407, _e1534, (_e1534 < _e1407));
                                            let _e1565 = select(_e1391, _e1534, (_e1534 > _e1391));
                                            let _e1567 = select(_e1326, _e1557, (_e1557 < _e1326));
                                            if select((_e1563 > _e1565), true, select((_e1559 > _e1561), true, (_e1567 < 0f))) {
                                                let _e1583 = atomicAdd((&atomic_storage_0_6_[((_e119 * 5u) + 1u)]), 1u);
                                                storage_0_7_[(_e1583 + (_e119 * _e25))] = _e118;
                                            } else {
                                                let _e1590 = uniform_struct_0_4_.f4_;
                                                let _e1591 = f32(_e1590);
                                                let _e1594 = uniform_struct_0_4_.f5_;
                                                let _e1595 = f32(_e1594);
                                                let _e1605 = (_e1591 + -1f);
                                                let _e1629 = (_e1595 + -1f);
                                                let _e1646 = uniform_struct_0_4_.f6_;
                                                let _e1649 = uniform_struct_0_4_.f4_;
                                                let _e1655 = uniform_struct_0_4_.f5_;
                                                offset_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                                level_u002e_sroa_u002e_0_u002e_0_ = 1u;
                                                first_x_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor((((_e1559 * 0.5f) + 0.5f) * _e1591)) + -1f), 0f, _e1605)) >> 1u);
                                                last_x_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor((((_e1561 * 0.5f) + 0.5f) * _e1591)) + 1f), 0f, _e1605)) >> 1u);
                                                first_y_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor(((0.5f - (_e1565 * 0.5f)) * _e1595)) + -1f), 0f, _e1629)) >> 1u);
                                                last_y_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor(((0.5f - (_e1563 * 0.5f)) * _e1595)) + 1f), 0f, _e1629)) >> 1u);
                                                step_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                                width_u002e_sroa_u002e_0_u002e_1_ = (_e1649 - (_e1649 >> 1u));
                                                height_u002e_sroa_u002e_0_u002e_1_ = (_e1655 - (_e1655 >> 1u));
                                                loop {
                                                    let _e1680 = offset_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1682 = level_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1684 = first_x_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1686 = last_x_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1688 = first_y_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1690 = last_y_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1692 = step_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1694 = width_u002e_sroa_u002e_0_u002e_1_;
                                                    let _e1696 = height_u002e_sroa_u002e_0_u002e_1_;
                                                    if select(false, (_e1682 < _e1646), (max((_e1690 - _e1688), (_e1686 - _e1684)) > 3u)) {
                                                        height_u002e_sroa_u002e_0_u002e_2_ = ((_e1696 >> 1u) + (_e1696 & 1u));
                                                        width_u002e_sroa_u002e_0_u002e_2_ = ((_e1694 >> 1u) + (_e1694 & 1u));
                                                        last_y_u002e_sroa_u002e_0_u002e_1_ = (_e1690 >> 1u);
                                                        first_y_u002e_sroa_u002e_0_u002e_2_ = (_e1688 >> 1u);
                                                        last_x_u002e_sroa_u002e_0_u002e_1_ = (_e1686 >> 1u);
                                                        first_x_u002e_sroa_u002e_0_u002e_1_ = (_e1684 >> 1u);
                                                        level_u002e_sroa_u002e_0_u002e_1_ = (_e1682 + 1u);
                                                        offset_u002e_sroa_u002e_0_u002e_1_ = (_e1680 + (_e1694 * _e1696));
                                                    } else {
                                                        height_u002e_sroa_u002e_0_u002e_2_ = _e1696;
                                                        width_u002e_sroa_u002e_0_u002e_2_ = _e1694;
                                                        last_y_u002e_sroa_u002e_0_u002e_1_ = _e1690;
                                                        first_y_u002e_sroa_u002e_0_u002e_2_ = _e1688;
                                                        last_x_u002e_sroa_u002e_0_u002e_1_ = _e1686;
                                                        first_x_u002e_sroa_u002e_0_u002e_1_ = _e1684;
                                                        level_u002e_sroa_u002e_0_u002e_1_ = _e1682;
                                                        offset_u002e_sroa_u002e_0_u002e_1_ = _e1680;
                                                    }
                                                    let _e1744 = height_u002e_sroa_u002e_0_u002e_2_;
                                                    let _e1746 = width_u002e_sroa_u002e_0_u002e_2_;
                                                    out_u002e_width_u002e_sroa_u002e_0_u002e_2_ = _e1746;
                                                    let _e1749 = last_y_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_ = _e1749;
                                                    let _e1752 = first_y_u002e_sroa_u002e_0_u002e_2_;
                                                    out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_ = _e1752;
                                                    let _e1755 = last_x_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_ = _e1755;
                                                    let _e1758 = first_x_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_ = _e1758;
                                                    let _e1761 = level_u002e_sroa_u002e_0_u002e_1_;
                                                    let _e1763 = offset_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_offset_u002e_sroa_u002e_0_u002e_1_ = _e1763;
                                                    let _e1766 = (_e1692 + 1u);
                                                    if (_e1766 == 16u) {
                                                        break;
                                                    } else {
                                                        offset_u002e_sroa_u002e_0_u002e_0_ = _e1763;
                                                        level_u002e_sroa_u002e_0_u002e_0_ = _e1761;
                                                        first_x_u002e_sroa_u002e_0_u002e_0_ = _e1758;
                                                        last_x_u002e_sroa_u002e_0_u002e_0_ = _e1755;
                                                        first_y_u002e_sroa_u002e_0_u002e_0_ = _e1752;
                                                        last_y_u002e_sroa_u002e_0_u002e_0_ = _e1749;
                                                        step_u002e_sroa_u002e_0_u002e_0_ = _e1766;
                                                        width_u002e_sroa_u002e_0_u002e_1_ = _e1746;
                                                        height_u002e_sroa_u002e_0_u002e_1_ = _e1744;
                                                        continue;
                                                    }
                                                }
                                                let _e1779 = out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_;
                                                let _e1781 = out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_;
                                                let _e1783 = out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_;
                                                let _e1785 = out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_;
                                                let _e1787 = out_u002e_width_u002e_sroa_u002e_0_u002e_2_;
                                                let _e1789 = out_u002e_offset_u002e_sroa_u002e_0_u002e_1_;
                                                if (_e1779 > _e1781) {
                                                    far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                                                } else {
                                                    far_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    first_y_u002e_sroa_u002e_0_u002e_1_ = _e1779;
                                                    loop {
                                                        let _e1800 = far_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e1802 = first_y_u002e_sroa_u002e_0_u002e_1_;
                                                        if (_e1783 > _e1785) {
                                                            far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e1800;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_1_ = _e1800;
                                                            tx_u002e_sroa_u002e_0_u002e_0_ = _e1783;
                                                            loop {
                                                                let _e1809 = far_u002e_sroa_u002e_0_u002e_1_;
                                                                let _e1811 = tx_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1812 = (((_e1802 * _e1787) + _e1789) + _e1811);
                                                                if (_e1812 < arrayLength((&storage_0_10_))) {
                                                                    let _e1816 = storage_0_10_[_e1812];
                                                                    depth_u002e_sroa_u002e_0_u002e_0_ = _e1816;
                                                                } else {
                                                                    depth_u002e_sroa_u002e_0_u002e_0_ = 300000000000000000000000000000000000000f;
                                                                }
                                                                let _e1821 = depth_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1823 = select(_e1809, _e1821, (_e1821 > _e1809));
                                                                out_u002e_depth_u002e_sroa_u002e_0_u002e_1_ = _e1823;
                                                                if (_e1811 == _e1785) {
                                                                    far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e1823;
                                                                    break;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_1_ = _e1823;
                                                                    tx_u002e_sroa_u002e_0_u002e_0_ = (_e1811 + 1u);
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                        let _e1836 = far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa;
                                                        out_u002e_far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e1836;
                                                        if (_e1802 == _e1781) {
                                                            far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1836;
                                                            break;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_0_ = _e1836;
                                                            first_y_u002e_sroa_u002e_0_u002e_1_ = (_e1802 + 1u);
                                                            continue;
                                                        }
                                                    }
                                                }
                                                let _e1847 = far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                                                if (_e1567 > _e1847) {
                                                    let _e1852 = atomicAdd((&atomic_storage_0_6_[_e7]), 1u);
                                                    if (_e1852 < _e4) {
                                                        let _e1855 = (_e1852 << 1u);
                                                        storage_0_9_[_e1855] = _e118;
                                                        storage_0_9_[(_e1855 | 1u)] = _e119;
                                                    } else {
                                                        let _e1869 = atomicAdd((&atomic_storage_0_6_[((_e119 * 5u) + 1u)]), 1u);
                                                        storage_0_7_[(_e1869 + (_e119 * _e25))] = _e118;
                                                    }
                                                } else {
                                                    let _e1881 = atomicAdd((&atomic_storage_0_6_[((_e119 * 5u) + 1u)]), 1u);
                                                    storage_0_7_[(_e1881 + (_e119 * _e25))] = _e118;
                                                }
                                            }
                                        } else {
                                            let _e1893 = atomicAdd((&atomic_storage_0_6_[((_e119 * 5u) + 1u)]), 1u);
                                            storage_0_7_[(_e1893 + (_e119 * _e25))] = _e118;
                                        }
                                    } else {
                                        let _e1905 = atomicAdd((&atomic_storage_0_6_[((_e119 * 5u) + 1u)]), 1u);
                                        storage_0_7_[(_e1905 + (_e119 * _e25))] = _e118;
                                    }
                                } else {
                                    let _e1917 = atomicAdd((&atomic_storage_0_6_[((_e119 * 5u) + 1u)]), 1u);
                                    storage_0_7_[(_e1917 + (_e119 * _e25))] = _e118;
                                }
                            } else {
                                let _e1929 = atomicAdd((&atomic_storage_0_6_[((_e119 * 5u) + 1u)]), 1u);
                                storage_0_7_[(_e1929 + (_e119 * _e25))] = _e118;
                            }
                        } else {
                            let _e1941 = atomicAdd((&atomic_storage_0_6_[((_e119 * 5u) + 1u)]), 1u);
                            storage_0_7_[(_e1941 + (_e119 * _e25))] = _e118;
                        }
                    } else {
                        let _e1953 = atomicAdd((&atomic_storage_0_6_[((_e119 * 5u) + 1u)]), 1u);
                        storage_0_7_[(_e1953 + (_e119 * _e25))] = _e118;
                    }
                } else {
                    let _e1965 = atomicAdd((&atomic_storage_0_6_[((_e119 * 5u) + 1u)]), 1u);
                    storage_0_7_[(_e1965 + (_e119 * _e25))] = _e118;
                }
            } else {
                let _e1977 = atomicAdd((&atomic_storage_0_6_[((_e119 * 5u) + 1u)]), 1u);
                storage_0_7_[(_e1977 + (_e119 * _e25))] = _e118;
            }
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_late(@builtin(global_invocation_id) global_invocation_id_3: vec3<u32>) {
    var depth_u002e_sroa_u002e_0_u002e_0_1: f32;
    var far_u002e_sroa_u002e_0_u002e_0_1: f32;
    var far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1: f32;
    var far_u002e_sroa_u002e_0_u002e_1_1: f32;
    var far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1: f32;
    var first_x_u002e_sroa_u002e_0_u002e_0_1: u32;
    var first_x_u002e_sroa_u002e_0_u002e_1_1: u32;
    var first_y_u002e_sroa_u002e_0_u002e_0_1: u32;
    var first_y_u002e_sroa_u002e_0_u002e_1_1: u32;
    var first_y_u002e_sroa_u002e_0_u002e_2_1: u32;
    var height_u002e_sroa_u002e_0_u002e_1_1: u32;
    var height_u002e_sroa_u002e_0_u002e_2_1: u32;
    var last_x_u002e_sroa_u002e_0_u002e_0_1: u32;
    var last_x_u002e_sroa_u002e_0_u002e_1_1: u32;
    var last_y_u002e_sroa_u002e_0_u002e_0_1: u32;
    var last_y_u002e_sroa_u002e_0_u002e_1_1: u32;
    var level_u002e_sroa_u002e_0_u002e_0_1: u32;
    var level_u002e_sroa_u002e_0_u002e_1_1: u32;
    var offset_u002e_sroa_u002e_0_u002e_0_1: u32;
    var offset_u002e_sroa_u002e_0_u002e_1_1: u32;
    var out_u002e_depth_u002e_sroa_u002e_0_u002e_1_1: f32;
    var out_u002e_far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1: f32;
    var out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_1: u32;
    var out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_1: u32;
    var out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_1: u32;
    var out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_1: u32;
    var out_u002e_offset_u002e_sroa_u002e_0_u002e_1_1: u32;
    var out_u002e_width_u002e_sroa_u002e_0_u002e_2_1: u32;
    var step_u002e_sroa_u002e_0_u002e_0_1: u32;
    var tx_u002e_sroa_u002e_0_u002e_0_1: u32;
    var width_u002e_sroa_u002e_0_u002e_1_1: u32;
    var width_u002e_sroa_u002e_0_u002e_2_1: u32;

    let _e4 = uniform_struct_0_4_.f7_;
    let _e7 = uniform_struct_0_4_.f9_;
    if (global_invocation_id_3.x < _e4) {
    } else {
        return;
    }
    let _e13 = storage_0_9_[(_e4 << 1u)];
    if (global_invocation_id_3.x < _e13) {
    } else {
        return;
    }
    let _e16 = (global_invocation_id_3.x << 1u);
    let _e19 = storage_0_9_[_e16];
    let _e24 = storage_0_9_[(_e16 | 1u)];
    let _e26 = (_e19 * 52u);
    let _e29 = storage_0_1_[_e26];
    let _e34 = storage_0_1_[(_e26 | 1u)];
    let _e39 = storage_0_1_[(_e26 | 2u)];
    let _e44 = storage_0_1_[(_e26 + 4u)];
    let _e49 = storage_0_1_[(_e26 + 5u)];
    let _e54 = storage_0_1_[(_e26 + 6u)];
    let _e59 = storage_0_1_[(_e26 + 8u)];
    let _e64 = storage_0_1_[(_e26 + 9u)];
    let _e69 = storage_0_1_[(_e26 + 10u)];
    let _e74 = storage_0_1_[(_e26 + 12u)];
    let _e79 = storage_0_1_[(_e26 + 13u)];
    let _e84 = storage_0_1_[(_e26 + 14u)];
    let _e86 = (_e24 << 3u);
    let _e89 = storage_0_5_[_e86];
    let _e94 = storage_0_5_[(_e86 | 1u)];
    let _e99 = storage_0_5_[(_e86 | 2u)];
    let _e104 = storage_0_5_[(_e86 | 3u)];
    let _e125 = (_e29 * _e89);
    let _e126 = (_e44 * _e94);
    let _e127 = (_e59 * _e99);
    let _e130 = (_e74 + ((_e125 + _e126) + _e127));
    let _e138 = (_e34 * _e89);
    let _e139 = (_e49 * _e94);
    let _e140 = (_e64 * _e99);
    let _e143 = (_e79 + ((_e138 + _e139) + _e140));
    let _e151 = (_e39 * _e89);
    let _e152 = (_e54 * _e94);
    let _e153 = (_e69 * _e99);
    let _e156 = (_e84 + ((_e151 + _e152) + _e153));
    let _e168 = (((_e29 * _e29) + (_e34 * _e34)) + (_e39 * _e39));
    let _e173 = (((_e44 * _e44) + (_e49 * _e49)) + (_e54 * _e54));
    let _e175 = select(_e168, _e173, (_e173 > _e168));
    let _e180 = (((_e59 * _e59) + (_e64 * _e64)) + (_e69 * _e69));
    let _e184 = (_e104 * sqrt(select(_e175, _e180, (_e180 > _e175))));
    let _e192 = (((((((abs(_e125) + abs(_e126)) + abs(_e127)) + abs(_e74)) + (((abs(_e138) + abs(_e139)) + abs(_e140)) + abs(_e79))) + (((abs(_e151) + abs(_e152)) + abs(_e153)) + abs(_e84))) * 0.0000009536743f) + (_e184 + (_e184 * 0.00390625f)));
    if !((_e192 >= 0f)) {
        let _e203 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
        storage_0_7_[(_e203 + (_e24 * _e7))] = _e19;
    } else {
        let _e210 = uniform_struct_0_4_.f6_;
        if (_e210 == 0u) {
            let _e220 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
            storage_0_7_[(_e220 + (_e24 * _e7))] = _e19;
        } else {
            let _e225 = (_e130 - _e192);
            let _e226 = (_e130 + _e192);
            let _e227 = (_e143 - _e192);
            let _e228 = (_e143 + _e192);
            let _e229 = (_e156 - _e192);
            let _e230 = (_e156 + _e192);
            let _e234 = uniform_struct_0_4_.f0_.w;
            let _e239 = uniform_struct_0_4_.f1_.w;
            let _e245 = uniform_struct_0_4_.f2_.w;
            let _e251 = uniform_struct_0_4_.f3_.w;
            let _e252 = (_e251 + (((_e225 * _e234) + (_e227 * _e239)) + (_e229 * _e245)));
            if (_e252 > 0.000001f) {
                let _e258 = uniform_struct_0_4_.f0_.x;
                let _e262 = uniform_struct_0_4_.f1_.x;
                let _e266 = uniform_struct_0_4_.f2_.x;
                let _e270 = uniform_struct_0_4_.f3_.x;
                let _e274 = uniform_struct_0_4_.f0_.y;
                let _e278 = uniform_struct_0_4_.f1_.y;
                let _e282 = uniform_struct_0_4_.f2_.y;
                let _e286 = uniform_struct_0_4_.f3_.y;
                let _e290 = uniform_struct_0_4_.f0_.z;
                let _e294 = uniform_struct_0_4_.f1_.z;
                let _e298 = uniform_struct_0_4_.f2_.z;
                let _e302 = uniform_struct_0_4_.f3_.z;
                let _e306 = uniform_struct_0_4_.f0_.w;
                let _e311 = uniform_struct_0_4_.f1_.w;
                let _e317 = uniform_struct_0_4_.f2_.w;
                let _e323 = uniform_struct_0_4_.f3_.w;
                let _e324 = (_e323 + (((_e226 * _e306) + (_e227 * _e311)) + (_e229 * _e317)));
                if (_e324 > 0.000001f) {
                    let _e330 = uniform_struct_0_4_.f0_.x;
                    let _e334 = uniform_struct_0_4_.f1_.x;
                    let _e338 = uniform_struct_0_4_.f2_.x;
                    let _e342 = uniform_struct_0_4_.f3_.x;
                    let _e346 = uniform_struct_0_4_.f0_.y;
                    let _e350 = uniform_struct_0_4_.f1_.y;
                    let _e354 = uniform_struct_0_4_.f2_.y;
                    let _e358 = uniform_struct_0_4_.f3_.y;
                    let _e362 = uniform_struct_0_4_.f0_.z;
                    let _e366 = uniform_struct_0_4_.f1_.z;
                    let _e370 = uniform_struct_0_4_.f2_.z;
                    let _e374 = uniform_struct_0_4_.f3_.z;
                    let _e378 = uniform_struct_0_4_.f0_.w;
                    let _e383 = uniform_struct_0_4_.f1_.w;
                    let _e389 = uniform_struct_0_4_.f2_.w;
                    let _e395 = uniform_struct_0_4_.f3_.w;
                    let _e396 = (_e395 + (((_e225 * _e378) + (_e228 * _e383)) + (_e229 * _e389)));
                    if (_e396 > 0.000001f) {
                        let _e402 = uniform_struct_0_4_.f0_.x;
                        let _e406 = uniform_struct_0_4_.f1_.x;
                        let _e410 = uniform_struct_0_4_.f2_.x;
                        let _e414 = uniform_struct_0_4_.f3_.x;
                        let _e418 = uniform_struct_0_4_.f0_.y;
                        let _e422 = uniform_struct_0_4_.f1_.y;
                        let _e426 = uniform_struct_0_4_.f2_.y;
                        let _e430 = uniform_struct_0_4_.f3_.y;
                        let _e434 = uniform_struct_0_4_.f0_.z;
                        let _e438 = uniform_struct_0_4_.f1_.z;
                        let _e442 = uniform_struct_0_4_.f2_.z;
                        let _e446 = uniform_struct_0_4_.f3_.z;
                        let _e450 = uniform_struct_0_4_.f0_.w;
                        let _e455 = uniform_struct_0_4_.f1_.w;
                        let _e461 = uniform_struct_0_4_.f2_.w;
                        let _e467 = uniform_struct_0_4_.f3_.w;
                        let _e468 = (_e467 + (((_e226 * _e450) + (_e228 * _e455)) + (_e229 * _e461)));
                        if (_e468 > 0.000001f) {
                            let _e474 = uniform_struct_0_4_.f0_.x;
                            let _e478 = uniform_struct_0_4_.f1_.x;
                            let _e482 = uniform_struct_0_4_.f2_.x;
                            let _e486 = uniform_struct_0_4_.f3_.x;
                            let _e490 = uniform_struct_0_4_.f0_.y;
                            let _e494 = uniform_struct_0_4_.f1_.y;
                            let _e498 = uniform_struct_0_4_.f2_.y;
                            let _e502 = uniform_struct_0_4_.f3_.y;
                            let _e506 = uniform_struct_0_4_.f0_.z;
                            let _e510 = uniform_struct_0_4_.f1_.z;
                            let _e514 = uniform_struct_0_4_.f2_.z;
                            let _e518 = uniform_struct_0_4_.f3_.z;
                            let _e522 = uniform_struct_0_4_.f0_.w;
                            let _e527 = uniform_struct_0_4_.f1_.w;
                            let _e533 = uniform_struct_0_4_.f2_.w;
                            let _e539 = uniform_struct_0_4_.f3_.w;
                            let _e540 = (_e539 + (((_e225 * _e522) + (_e227 * _e527)) + (_e230 * _e533)));
                            if (_e540 > 0.000001f) {
                                let _e546 = uniform_struct_0_4_.f0_.x;
                                let _e550 = uniform_struct_0_4_.f1_.x;
                                let _e554 = uniform_struct_0_4_.f2_.x;
                                let _e558 = uniform_struct_0_4_.f3_.x;
                                let _e562 = uniform_struct_0_4_.f0_.y;
                                let _e566 = uniform_struct_0_4_.f1_.y;
                                let _e570 = uniform_struct_0_4_.f2_.y;
                                let _e574 = uniform_struct_0_4_.f3_.y;
                                let _e578 = uniform_struct_0_4_.f0_.z;
                                let _e582 = uniform_struct_0_4_.f1_.z;
                                let _e586 = uniform_struct_0_4_.f2_.z;
                                let _e590 = uniform_struct_0_4_.f3_.z;
                                let _e594 = uniform_struct_0_4_.f0_.w;
                                let _e599 = uniform_struct_0_4_.f1_.w;
                                let _e605 = uniform_struct_0_4_.f2_.w;
                                let _e611 = uniform_struct_0_4_.f3_.w;
                                let _e612 = (_e611 + (((_e226 * _e594) + (_e227 * _e599)) + (_e230 * _e605)));
                                if (_e612 > 0.000001f) {
                                    let _e618 = uniform_struct_0_4_.f0_.x;
                                    let _e622 = uniform_struct_0_4_.f1_.x;
                                    let _e626 = uniform_struct_0_4_.f2_.x;
                                    let _e630 = uniform_struct_0_4_.f3_.x;
                                    let _e634 = uniform_struct_0_4_.f0_.y;
                                    let _e638 = uniform_struct_0_4_.f1_.y;
                                    let _e642 = uniform_struct_0_4_.f2_.y;
                                    let _e646 = uniform_struct_0_4_.f3_.y;
                                    let _e650 = uniform_struct_0_4_.f0_.z;
                                    let _e654 = uniform_struct_0_4_.f1_.z;
                                    let _e658 = uniform_struct_0_4_.f2_.z;
                                    let _e662 = uniform_struct_0_4_.f3_.z;
                                    let _e666 = uniform_struct_0_4_.f0_.w;
                                    let _e671 = uniform_struct_0_4_.f1_.w;
                                    let _e677 = uniform_struct_0_4_.f2_.w;
                                    let _e683 = uniform_struct_0_4_.f3_.w;
                                    let _e684 = (_e683 + (((_e225 * _e666) + (_e228 * _e671)) + (_e230 * _e677)));
                                    if (_e684 > 0.000001f) {
                                        let _e690 = uniform_struct_0_4_.f0_.x;
                                        let _e694 = uniform_struct_0_4_.f1_.x;
                                        let _e698 = uniform_struct_0_4_.f2_.x;
                                        let _e702 = uniform_struct_0_4_.f3_.x;
                                        let _e706 = uniform_struct_0_4_.f0_.y;
                                        let _e710 = uniform_struct_0_4_.f1_.y;
                                        let _e714 = uniform_struct_0_4_.f2_.y;
                                        let _e718 = uniform_struct_0_4_.f3_.y;
                                        let _e722 = uniform_struct_0_4_.f0_.z;
                                        let _e726 = uniform_struct_0_4_.f1_.z;
                                        let _e730 = uniform_struct_0_4_.f2_.z;
                                        let _e734 = uniform_struct_0_4_.f3_.z;
                                        let _e738 = uniform_struct_0_4_.f0_.w;
                                        let _e743 = uniform_struct_0_4_.f1_.w;
                                        let _e749 = uniform_struct_0_4_.f2_.w;
                                        let _e755 = uniform_struct_0_4_.f3_.w;
                                        let _e756 = (_e755 + (((_e226 * _e738) + (_e228 * _e743)) + (_e230 * _e749)));
                                        if (_e756 > 0.000001f) {
                                            let _e765 = ((_e734 + (((_e225 * _e722) + (_e228 * _e726)) + (_e230 * _e730))) / _e684);
                                            let _e772 = ((_e662 + (((_e226 * _e650) + (_e227 * _e654)) + (_e230 * _e658))) / _e612);
                                            let _e779 = ((_e590 + (((_e225 * _e578) + (_e227 * _e582)) + (_e230 * _e586))) / _e540);
                                            let _e786 = ((_e518 + (((_e226 * _e506) + (_e228 * _e510)) + (_e229 * _e514))) / _e468);
                                            let _e793 = ((_e446 + (((_e225 * _e434) + (_e228 * _e438)) + (_e229 * _e442))) / _e396);
                                            let _e800 = ((_e374 + (((_e226 * _e362) + (_e227 * _e366)) + (_e229 * _e370))) / _e324);
                                            let _e807 = ((_e302 + (((_e225 * _e290) + (_e227 * _e294)) + (_e229 * _e298))) / _e252);
                                            let _e811 = select(300000000000000000000000000000000000000f, _e807, (_e807 < 300000000000000000000000000000000000000f));
                                            let _e813 = select(_e811, _e800, (_e800 < _e811));
                                            let _e815 = select(_e813, _e793, (_e793 < _e813));
                                            let _e817 = select(_e815, _e786, (_e786 < _e815));
                                            let _e819 = select(_e817, _e779, (_e779 < _e817));
                                            let _e821 = select(_e819, _e772, (_e772 < _e819));
                                            let _e823 = select(_e821, _e765, (_e765 < _e821));
                                            let _e830 = ((_e718 + (((_e225 * _e706) + (_e228 * _e710)) + (_e230 * _e714))) / _e684);
                                            let _e837 = ((_e646 + (((_e226 * _e634) + (_e227 * _e638)) + (_e230 * _e642))) / _e612);
                                            let _e844 = ((_e574 + (((_e225 * _e562) + (_e227 * _e566)) + (_e230 * _e570))) / _e540);
                                            let _e851 = ((_e502 + (((_e226 * _e490) + (_e228 * _e494)) + (_e229 * _e498))) / _e468);
                                            let _e858 = ((_e430 + (((_e225 * _e418) + (_e228 * _e422)) + (_e229 * _e426))) / _e396);
                                            let _e865 = ((_e358 + (((_e226 * _e346) + (_e227 * _e350)) + (_e229 * _e354))) / _e324);
                                            let _e872 = ((_e286 + (((_e225 * _e274) + (_e227 * _e278)) + (_e229 * _e282))) / _e252);
                                            let _e876 = select(-300000000000000000000000000000000000000f, _e872, (_e872 > -300000000000000000000000000000000000000f));
                                            let _e878 = select(_e876, _e865, (_e865 > _e876));
                                            let _e880 = select(_e878, _e858, (_e858 > _e878));
                                            let _e882 = select(_e880, _e851, (_e851 > _e880));
                                            let _e884 = select(_e882, _e844, (_e844 > _e882));
                                            let _e886 = select(_e884, _e837, (_e837 > _e884));
                                            let _e888 = select(_e886, _e830, (_e830 > _e886));
                                            let _e892 = select(300000000000000000000000000000000000000f, _e872, (_e872 < 300000000000000000000000000000000000000f));
                                            let _e894 = select(_e892, _e865, (_e865 < _e892));
                                            let _e896 = select(_e894, _e858, (_e858 < _e894));
                                            let _e898 = select(_e896, _e851, (_e851 < _e896));
                                            let _e900 = select(_e898, _e844, (_e844 < _e898));
                                            let _e902 = select(_e900, _e837, (_e837 < _e900));
                                            let _e904 = select(_e902, _e830, (_e830 < _e902));
                                            let _e911 = ((_e702 + (((_e225 * _e690) + (_e228 * _e694)) + (_e230 * _e698))) / _e684);
                                            let _e918 = ((_e630 + (((_e226 * _e618) + (_e227 * _e622)) + (_e230 * _e626))) / _e612);
                                            let _e925 = ((_e558 + (((_e225 * _e546) + (_e227 * _e550)) + (_e230 * _e554))) / _e540);
                                            let _e932 = ((_e486 + (((_e226 * _e474) + (_e228 * _e478)) + (_e229 * _e482))) / _e468);
                                            let _e939 = ((_e414 + (((_e225 * _e402) + (_e228 * _e406)) + (_e229 * _e410))) / _e396);
                                            let _e946 = ((_e342 + (((_e226 * _e330) + (_e227 * _e334)) + (_e229 * _e338))) / _e324);
                                            let _e953 = ((_e270 + (((_e225 * _e258) + (_e227 * _e262)) + (_e229 * _e266))) / _e252);
                                            let _e957 = select(-300000000000000000000000000000000000000f, _e953, (_e953 > -300000000000000000000000000000000000000f));
                                            let _e959 = select(_e957, _e946, (_e946 > _e957));
                                            let _e961 = select(_e959, _e939, (_e939 > _e959));
                                            let _e963 = select(_e961, _e932, (_e932 > _e961));
                                            let _e965 = select(_e963, _e925, (_e925 > _e963));
                                            let _e967 = select(_e965, _e918, (_e918 > _e965));
                                            let _e969 = select(_e967, _e911, (_e911 > _e967));
                                            let _e973 = select(300000000000000000000000000000000000000f, _e953, (_e953 < 300000000000000000000000000000000000000f));
                                            let _e975 = select(_e973, _e946, (_e946 < _e973));
                                            let _e977 = select(_e975, _e939, (_e939 < _e975));
                                            let _e979 = select(_e977, _e932, (_e932 < _e977));
                                            let _e981 = select(_e979, _e925, (_e925 < _e979));
                                            let _e983 = select(_e981, _e918, (_e918 < _e981));
                                            let _e985 = select(_e983, _e911, (_e911 < _e983));
                                            let _e989 = uniform_struct_0_4_.f0_.x;
                                            let _e994 = uniform_struct_0_4_.f1_.x;
                                            let _e1000 = uniform_struct_0_4_.f2_.x;
                                            let _e1006 = uniform_struct_0_4_.f3_.x;
                                            let _e1008 = ((_e1006 + (((_e226 * _e989) + (_e228 * _e994)) + (_e230 * _e1000))) / _e756);
                                            let _e1012 = uniform_struct_0_4_.f0_.y;
                                            let _e1017 = uniform_struct_0_4_.f1_.y;
                                            let _e1023 = uniform_struct_0_4_.f2_.y;
                                            let _e1029 = uniform_struct_0_4_.f3_.y;
                                            let _e1031 = ((_e1029 + (((_e226 * _e1012) + (_e228 * _e1017)) + (_e230 * _e1023))) / _e756);
                                            let _e1035 = uniform_struct_0_4_.f0_.z;
                                            let _e1040 = uniform_struct_0_4_.f1_.z;
                                            let _e1046 = uniform_struct_0_4_.f2_.z;
                                            let _e1052 = uniform_struct_0_4_.f3_.z;
                                            let _e1054 = ((_e1052 + (((_e226 * _e1035) + (_e228 * _e1040)) + (_e230 * _e1046))) / _e756);
                                            let _e1056 = select(_e985, _e1008, (_e1008 < _e985));
                                            let _e1058 = select(_e969, _e1008, (_e1008 > _e969));
                                            let _e1060 = select(_e904, _e1031, (_e1031 < _e904));
                                            let _e1062 = select(_e888, _e1031, (_e1031 > _e888));
                                            let _e1064 = select(_e823, _e1054, (_e1054 < _e823));
                                            if select((_e1060 > _e1062), true, select((_e1056 > _e1058), true, (_e1064 < 0f))) {
                                                let _e1080 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                                storage_0_7_[(_e1080 + (_e24 * _e7))] = _e19;
                                            } else {
                                                let _e1087 = uniform_struct_0_4_.f4_;
                                                let _e1088 = f32(_e1087);
                                                let _e1091 = uniform_struct_0_4_.f5_;
                                                let _e1092 = f32(_e1091);
                                                let _e1102 = (_e1088 + -1f);
                                                let _e1126 = (_e1092 + -1f);
                                                let _e1143 = uniform_struct_0_4_.f6_;
                                                let _e1146 = uniform_struct_0_4_.f4_;
                                                let _e1152 = uniform_struct_0_4_.f5_;
                                                offset_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                                level_u002e_sroa_u002e_0_u002e_0_1 = 1u;
                                                first_x_u002e_sroa_u002e_0_u002e_0_1 = (u32(clamp((floor((((_e1056 * 0.5f) + 0.5f) * _e1088)) + -1f), 0f, _e1102)) >> 1u);
                                                last_x_u002e_sroa_u002e_0_u002e_0_1 = (u32(clamp((floor((((_e1058 * 0.5f) + 0.5f) * _e1088)) + 1f), 0f, _e1102)) >> 1u);
                                                first_y_u002e_sroa_u002e_0_u002e_0_1 = (u32(clamp((floor(((0.5f - (_e1062 * 0.5f)) * _e1092)) + -1f), 0f, _e1126)) >> 1u);
                                                last_y_u002e_sroa_u002e_0_u002e_0_1 = (u32(clamp((floor(((0.5f - (_e1060 * 0.5f)) * _e1092)) + 1f), 0f, _e1126)) >> 1u);
                                                step_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                                width_u002e_sroa_u002e_0_u002e_1_1 = (_e1146 - (_e1146 >> 1u));
                                                height_u002e_sroa_u002e_0_u002e_1_1 = (_e1152 - (_e1152 >> 1u));
                                                loop {
                                                    let _e1177 = offset_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1179 = level_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1181 = first_x_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1183 = last_x_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1185 = first_y_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1187 = last_y_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1189 = step_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1191 = width_u002e_sroa_u002e_0_u002e_1_1;
                                                    let _e1193 = height_u002e_sroa_u002e_0_u002e_1_1;
                                                    if select(false, (_e1179 < _e1143), (max((_e1187 - _e1185), (_e1183 - _e1181)) > 3u)) {
                                                        height_u002e_sroa_u002e_0_u002e_2_1 = ((_e1193 >> 1u) + (_e1193 & 1u));
                                                        width_u002e_sroa_u002e_0_u002e_2_1 = ((_e1191 >> 1u) + (_e1191 & 1u));
                                                        last_y_u002e_sroa_u002e_0_u002e_1_1 = (_e1187 >> 1u);
                                                        first_y_u002e_sroa_u002e_0_u002e_2_1 = (_e1185 >> 1u);
                                                        last_x_u002e_sroa_u002e_0_u002e_1_1 = (_e1183 >> 1u);
                                                        first_x_u002e_sroa_u002e_0_u002e_1_1 = (_e1181 >> 1u);
                                                        level_u002e_sroa_u002e_0_u002e_1_1 = (_e1179 + 1u);
                                                        offset_u002e_sroa_u002e_0_u002e_1_1 = (_e1177 + (_e1191 * _e1193));
                                                    } else {
                                                        height_u002e_sroa_u002e_0_u002e_2_1 = _e1193;
                                                        width_u002e_sroa_u002e_0_u002e_2_1 = _e1191;
                                                        last_y_u002e_sroa_u002e_0_u002e_1_1 = _e1187;
                                                        first_y_u002e_sroa_u002e_0_u002e_2_1 = _e1185;
                                                        last_x_u002e_sroa_u002e_0_u002e_1_1 = _e1183;
                                                        first_x_u002e_sroa_u002e_0_u002e_1_1 = _e1181;
                                                        level_u002e_sroa_u002e_0_u002e_1_1 = _e1179;
                                                        offset_u002e_sroa_u002e_0_u002e_1_1 = _e1177;
                                                    }
                                                    let _e1241 = height_u002e_sroa_u002e_0_u002e_2_1;
                                                    let _e1243 = width_u002e_sroa_u002e_0_u002e_2_1;
                                                    out_u002e_width_u002e_sroa_u002e_0_u002e_2_1 = _e1243;
                                                    let _e1246 = last_y_u002e_sroa_u002e_0_u002e_1_1;
                                                    out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_1 = _e1246;
                                                    let _e1249 = first_y_u002e_sroa_u002e_0_u002e_2_1;
                                                    out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_1 = _e1249;
                                                    let _e1252 = last_x_u002e_sroa_u002e_0_u002e_1_1;
                                                    out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_1 = _e1252;
                                                    let _e1255 = first_x_u002e_sroa_u002e_0_u002e_1_1;
                                                    out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_1 = _e1255;
                                                    let _e1258 = level_u002e_sroa_u002e_0_u002e_1_1;
                                                    let _e1260 = offset_u002e_sroa_u002e_0_u002e_1_1;
                                                    out_u002e_offset_u002e_sroa_u002e_0_u002e_1_1 = _e1260;
                                                    let _e1263 = (_e1189 + 1u);
                                                    if (_e1263 == 16u) {
                                                        break;
                                                    } else {
                                                        offset_u002e_sroa_u002e_0_u002e_0_1 = _e1260;
                                                        level_u002e_sroa_u002e_0_u002e_0_1 = _e1258;
                                                        first_x_u002e_sroa_u002e_0_u002e_0_1 = _e1255;
                                                        last_x_u002e_sroa_u002e_0_u002e_0_1 = _e1252;
                                                        first_y_u002e_sroa_u002e_0_u002e_0_1 = _e1249;
                                                        last_y_u002e_sroa_u002e_0_u002e_0_1 = _e1246;
                                                        step_u002e_sroa_u002e_0_u002e_0_1 = _e1263;
                                                        width_u002e_sroa_u002e_0_u002e_1_1 = _e1243;
                                                        height_u002e_sroa_u002e_0_u002e_1_1 = _e1241;
                                                        continue;
                                                    }
                                                }
                                                let _e1276 = out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_1;
                                                let _e1278 = out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_1;
                                                let _e1280 = out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_1;
                                                let _e1282 = out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_1;
                                                let _e1284 = out_u002e_width_u002e_sroa_u002e_0_u002e_2_1;
                                                let _e1286 = out_u002e_offset_u002e_sroa_u002e_0_u002e_1_1;
                                                if (_e1276 > _e1278) {
                                                    far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = 0f;
                                                } else {
                                                    far_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                    first_y_u002e_sroa_u002e_0_u002e_1_1 = _e1276;
                                                    loop {
                                                        let _e1297 = far_u002e_sroa_u002e_0_u002e_0_1;
                                                        let _e1299 = first_y_u002e_sroa_u002e_0_u002e_1_1;
                                                        if (_e1280 > _e1282) {
                                                            far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1 = _e1297;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_1_1 = _e1297;
                                                            tx_u002e_sroa_u002e_0_u002e_0_1 = _e1280;
                                                            loop {
                                                                let _e1306 = far_u002e_sroa_u002e_0_u002e_1_1;
                                                                let _e1308 = tx_u002e_sroa_u002e_0_u002e_0_1;
                                                                let _e1309 = (((_e1299 * _e1284) + _e1286) + _e1308);
                                                                if (_e1309 < arrayLength((&storage_0_10_))) {
                                                                    let _e1313 = storage_0_10_[_e1309];
                                                                    depth_u002e_sroa_u002e_0_u002e_0_1 = _e1313;
                                                                } else {
                                                                    depth_u002e_sroa_u002e_0_u002e_0_1 = 300000000000000000000000000000000000000f;
                                                                }
                                                                let _e1318 = depth_u002e_sroa_u002e_0_u002e_0_1;
                                                                let _e1320 = select(_e1306, _e1318, (_e1318 > _e1306));
                                                                out_u002e_depth_u002e_sroa_u002e_0_u002e_1_1 = _e1320;
                                                                if (_e1308 == _e1282) {
                                                                    far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1 = _e1320;
                                                                    break;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_1_1 = _e1320;
                                                                    tx_u002e_sroa_u002e_0_u002e_0_1 = (_e1308 + 1u);
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                        let _e1333 = far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1;
                                                        out_u002e_far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1 = _e1333;
                                                        if (_e1299 == _e1278) {
                                                            far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e1333;
                                                            break;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_0_1 = _e1333;
                                                            first_y_u002e_sroa_u002e_0_u002e_1_1 = (_e1299 + 1u);
                                                            continue;
                                                        }
                                                    }
                                                }
                                                let _e1344 = far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1;
                                                if (_e1064 > _e1344) {
                                                    return;
                                                }
                                                let _e1353 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                                storage_0_7_[(_e1353 + (_e24 * _e7))] = _e19;
                                            }
                                        } else {
                                            let _e1365 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                            storage_0_7_[(_e1365 + (_e24 * _e7))] = _e19;
                                        }
                                    } else {
                                        let _e1377 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                        storage_0_7_[(_e1377 + (_e24 * _e7))] = _e19;
                                    }
                                } else {
                                    let _e1389 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                    storage_0_7_[(_e1389 + (_e24 * _e7))] = _e19;
                                }
                            } else {
                                let _e1401 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                storage_0_7_[(_e1401 + (_e24 * _e7))] = _e19;
                            }
                        } else {
                            let _e1413 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                            storage_0_7_[(_e1413 + (_e24 * _e7))] = _e19;
                        }
                    } else {
                        let _e1425 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                        storage_0_7_[(_e1425 + (_e24 * _e7))] = _e19;
                    }
                } else {
                    let _e1437 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                    storage_0_7_[(_e1437 + (_e24 * _e7))] = _e19;
                }
            } else {
                let _e1449 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                storage_0_7_[(_e1449 + (_e24 * _e7))] = _e19;
            }
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_late_args(@builtin(global_invocation_id) global_invocation_id_4: vec3<u32>) {
    let _e4 = uniform_struct_0_4_.f7_;
    let _e7 = uniform_struct_0_4_.f8_;
    let _e10 = uniform_struct_0_4_.f10_;
    let _e13 = uniform_struct_0_4_.f11_;
    if (global_invocation_id_4.x == 0u) {
    } else {
        return;
    }
    let _e19 = atomicAdd((&atomic_storage_0_6_[_e7]), 0u);
    storage_0_9_[(_e4 << 1u)] = min(_e19, _e4);
    let _e26 = (_e10 * 3u);
    let _e27 = min(_e19, _e4);
    storage_0_8_[_e26] = min(((_e27 >> 6u) + select(0u, 1u, ((_e27 & 63u) != 0u))), _e13);
    storage_0_8_[(_e26 + 1u)] = 1u;
    storage_0_8_[(_e26 + 2u)] = 1u;
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_stream(@builtin(global_invocation_id) global_invocation_id_5: vec3<u32>) {
    let _e4 = uniform_struct_0_4_1.f0_;
    let _e7 = uniform_struct_0_4_1.f1_;
    let _e10 = uniform_struct_0_0_.f7_;
    let _e13 = uniform_struct_0_0_.f8_;
    let _e16 = uniform_struct_0_0_.f9_;
    let _e19 = uniform_struct_0_0_.f10_;
    let _e22 = uniform_struct_0_0_.f11_;
    let _e25 = uniform_struct_0_0_.f12_;
    let _e28 = uniform_struct_0_0_.f13_;
    let _e33 = uniform_struct_0_0_.f6_.x;
    let _e37 = uniform_struct_0_0_.f6_.y;
    let _e41 = uniform_struct_0_0_.f6_.z;
    let _e44 = uniform_struct_0_0_.f17_;
    let _e47 = uniform_struct_0_0_.f18_;
    let _e51 = uniform_struct_0_0_.f19_.x;
    let _e55 = uniform_struct_0_0_.f20_.x;
    let _e59 = uniform_struct_0_0_.f21_.x;
    let _e63 = uniform_struct_0_0_.f22_.x;
    let _e67 = uniform_struct_0_0_.f19_.y;
    let _e71 = uniform_struct_0_0_.f20_.y;
    let _e75 = uniform_struct_0_0_.f21_.y;
    let _e79 = uniform_struct_0_0_.f22_.y;
    let _e83 = uniform_struct_0_0_.f19_.w;
    let _e87 = uniform_struct_0_0_.f20_.w;
    let _e91 = uniform_struct_0_0_.f21_.w;
    let _e95 = uniform_struct_0_0_.f22_.w;
    let _e103 = (f32(_e47) * 0.5f);
    let _e106 = (f32(_e44) * 0.5f);
    if (global_invocation_id_5.y < _e22) {
    } else {
        return;
    }
    let _e111 = storage_0_3_[_e13];
    if ((global_invocation_id_5.x >= _e16) | (global_invocation_id_5.x >= _e111)) {
        return;
    }
    let _e118 = storage_0_2_[(_e10 + global_invocation_id_5.x)];
    let _e119 = (global_invocation_id_5.y + _e19);
    let _e121 = (_e118 * 52u);
    let _e124 = storage_0_1_[_e121];
    let _e129 = storage_0_1_[(_e121 | 1u)];
    let _e134 = storage_0_1_[(_e121 | 2u)];
    let _e139 = storage_0_1_[(_e121 + 4u)];
    let _e144 = storage_0_1_[(_e121 + 5u)];
    let _e149 = storage_0_1_[(_e121 + 6u)];
    let _e154 = storage_0_1_[(_e121 + 8u)];
    let _e159 = storage_0_1_[(_e121 + 9u)];
    let _e164 = storage_0_1_[(_e121 + 10u)];
    let _e169 = storage_0_1_[(_e121 + 12u)];
    let _e174 = storage_0_1_[(_e121 + 13u)];
    let _e179 = storage_0_1_[(_e121 + 14u)];
    let _e181 = (_e119 << 3u);
    let _e184 = storage_0_5_[_e181];
    let _e189 = storage_0_5_[(_e181 | 1u)];
    let _e194 = storage_0_5_[(_e181 | 2u)];
    let _e199 = storage_0_5_[(_e181 | 3u)];
    let _e204 = storage_0_5_[(_e181 | 4u)];
    let _e209 = storage_0_5_[(_e181 | 5u)];
    let _e214 = storage_0_5_[(_e181 | 6u)];
    let _e219 = storage_0_5_[(_e181 | 7u)];
    let _e220 = (_e124 * _e184);
    let _e221 = (_e139 * _e189);
    let _e222 = (_e154 * _e194);
    let _e225 = (_e169 + ((_e220 + _e221) + _e222));
    let _e233 = (_e129 * _e184);
    let _e234 = (_e144 * _e189);
    let _e235 = (_e159 * _e194);
    let _e238 = (_e174 + ((_e233 + _e234) + _e235));
    let _e246 = (_e134 * _e184);
    let _e247 = (_e149 * _e189);
    let _e248 = (_e164 * _e194);
    let _e251 = (_e179 + ((_e246 + _e247) + _e248));
    let _e263 = (((_e124 * _e124) + (_e129 * _e129)) + (_e134 * _e134));
    let _e268 = (((_e139 * _e139) + (_e144 * _e144)) + (_e149 * _e149));
    let _e270 = select(_e263, _e268, (_e268 > _e263));
    let _e275 = (((_e154 * _e154) + (_e159 * _e159)) + (_e164 * _e164));
    let _e277 = select(_e270, _e275, (_e275 > _e270));
    let _e279 = (_e199 * sqrt(_e277));
    let _e287 = (((((((abs(_e220) + abs(_e221)) + abs(_e222)) + abs(_e169)) + (((abs(_e233) + abs(_e234)) + abs(_e235)) + abs(_e174))) + (((abs(_e246) + abs(_e247)) + abs(_e248)) + abs(_e179))) * 0.0000009536743f) + (_e279 + (_e279 * 0.00390625f)));
    let _e290 = uniform_struct_0_0_.f0_;
    let _e297 = uniform_struct_0_0_.f0_.w;
    let _e302 = ((abs(_e297) * 0.0000009536743f) + (dot(vec4<f32>(_e225, _e238, _e251, 1f), _e290) + _e287));
    let _e305 = uniform_struct_0_0_.f1_;
    let _e312 = uniform_struct_0_0_.f1_.w;
    let _e317 = ((dot(vec4<f32>(_e225, _e238, _e251, 1f), _e305) + _e287) + (abs(_e312) * 0.0000009536743f));
    let _e320 = uniform_struct_0_0_.f2_;
    let _e327 = uniform_struct_0_0_.f2_.w;
    let _e332 = ((_e287 + dot(vec4<f32>(_e225, _e238, _e251, 1f), _e320)) + (abs(_e327) * 0.0000009536743f));
    let _e335 = uniform_struct_0_0_.f3_;
    let _e342 = uniform_struct_0_0_.f3_.w;
    let _e347 = ((_e287 + dot(vec4<f32>(_e225, _e238, _e251, 1f), _e335)) + (abs(_e342) * 0.0000009536743f));
    let _e350 = uniform_struct_0_0_.f4_;
    let _e357 = uniform_struct_0_0_.f4_.w;
    let _e362 = ((_e287 + dot(vec4<f32>(_e225, _e238, _e251, 1f), _e350)) + (abs(_e357) * 0.0000009536743f));
    let _e365 = uniform_struct_0_0_.f5_;
    let _e372 = uniform_struct_0_0_.f5_.w;
    let _e377 = ((_e287 + dot(vec4<f32>(_e225, _e238, _e251, 1f), _e365)) + (abs(_e372) * 0.0000009536743f));
    let _e379 = select(_e302, _e317, (_e317 < _e302));
    let _e381 = select(_e332, _e347, (_e347 < _e332));
    let _e383 = select(_e379, _e381, (_e381 < _e379));
    let _e385 = select(_e362, _e377, (_e377 < _e362));
    if (select(_e383, _e385, (_e385 < _e383)) < 0f) {
        return;
    }
    let _e390 = (_e33 - _e169);
    let _e391 = (_e37 - _e174);
    let _e392 = (_e41 - _e179);
    let _e395 = ((_e144 * _e164) - (_e149 * _e159));
    let _e398 = ((_e149 * _e154) - (_e139 * _e164));
    let _e401 = ((_e139 * _e159) - (_e144 * _e154));
    let _e424 = ((_e134 * _e401) + ((_e124 * _e395) + (_e129 * _e398)));
    let _e429 = select(0f, 1f, (_e424 > 0f));
    let _e434 = (_e429 / select(_e424, 0.000000000000000000000000000000000000011754944f, (_e424 < 0.000000000000000000000000000000000000011754944f)));
    let _e441 = (_e184 - ((((_e395 * _e390) + (_e398 * _e391)) + (_e401 * _e392)) * _e434));
    let _e448 = (_e189 - ((((((_e134 * _e159) - (_e129 * _e164)) * _e390) + (((_e124 * _e164) - (_e134 * _e154)) * _e391)) + (((_e129 * _e154) - (_e124 * _e159)) * _e392)) * _e434));
    let _e455 = (_e194 - ((((((_e129 * _e149) - (_e134 * _e144)) * _e390) + (((_e134 * _e139) - (_e124 * _e149)) * _e391)) + (((_e124 * _e144) - (_e129 * _e139)) * _e392)) * _e434));
    let _e461 = sqrt(((_e455 * _e455) + ((_e441 * _e441) + (_e448 * _e448))));
    let _e473 = ((((_e455 * _e214) + ((_e204 * _e441) + (_e209 * _e448))) - (_e199 + (_e219 * _e461))) - ((_e199 + _e461) * 0.0078125f));
    let _e474 = (_e429 * _e473);
    if ((select(_e474, _e473, (_e473 < _e474)) * f32(_e28)) > 0f) {
        return;
    }
    let _e486 = (((abs(_e220) + abs(_e221)) + abs(_e222)) + abs(_e169));
    let _e493 = (((abs(_e233) + abs(_e234)) + abs(_e235)) + abs(_e174));
    let _e500 = (((abs(_e246) + abs(_e247)) + abs(_e248)) + abs(_e179));
    let _e502 = (_e199 * sqrt(_e277));
    let _e510 = ((((_e486 + _e493) + _e500) * 0.0000009536743f) + (_e502 + (_e502 * 0.00390625f)));
    let _e516 = (_e63 + ((_e59 * _e251) + ((_e51 * _e225) + (_e55 * _e238))));
    let _e525 = (_e510 * 3f);
    let _e527 = (_e486 + _e525);
    let _e530 = (_e493 + _e525);
    let _e534 = (_e500 + _e525);
    let _e544 = (_e79 + ((_e75 * _e251) + ((_e67 * _e225) + (_e71 * _e238))));
    let _e567 = (_e95 + ((_e91 * _e251) + ((_e83 * _e225) + (_e87 * _e238))));
    let _e590 = ((((abs(_e63) + ((abs(_e59) * _e534) + ((abs(_e51) * _e527) + (abs(_e55) * _e530)))) + (abs(_e79) + (((_e527 * abs(_e67)) + (_e530 * abs(_e71))) + (_e534 * abs(_e75))))) + ((abs(_e95) + (((_e527 * abs(_e83)) + (_e530 * abs(_e87))) + (_e534 * abs(_e91)))) * 2f)) * 0.0000009536743f);
    let _e591 = ((sqrt((((_e51 * _e51) + (_e55 * _e55)) + (_e59 * _e59))) * _e510) + _e590);
    let _e592 = ((_e510 * sqrt((((_e67 * _e67) + (_e71 * _e71)) + (_e75 * _e75)))) + _e590);
    let _e593 = ((_e510 * sqrt((((_e83 * _e83) + (_e87 * _e87)) + (_e91 * _e91)))) + _e590);
    let _e594 = (_e567 - _e593);
    let _e595 = (_e567 + _e593);
    let _e596 = (_e516 - _e591);
    let _e597 = (_e516 + _e591);
    let _e607 = (_e106 + (_e106 * (_e596 / select(_e595, _e594, (_e596 < 0f)))));
    let _e609 = (_e106 + (_e106 * (_e597 / select(_e595, _e594, (_e597 > 0f)))));
    let _e616 = (((abs(_e607) + abs(_e609)) * 0.0000009536743f) + 0.0625f);
    let _e625 = (ceil(((_e607 - _e616) + -0.5f)) - floor(((_e616 + _e609) + -0.5f)));
    let _e626 = (_e544 - _e592);
    let _e627 = (_e544 + _e592);
    let _e637 = (_e103 + (_e103 * (_e626 / select(_e595, _e594, (_e626 < 0f)))));
    let _e639 = (_e103 + (_e103 * (_e627 / select(_e595, _e594, (_e627 > 0f)))));
    let _e646 = (((abs(_e637) + abs(_e639)) * 0.0000009536743f) + 0.0625f);
    let _e655 = (ceil(((_e637 - _e646) + -0.5f)) - floor(((_e646 + _e639) + -0.5f)));
    if ((select(1f, 0f, (_e44 == 0u)) * select(0f, select(_e625, _e655, (_e655 > _e625)), (_e594 > 0.000001f))) > 0f) {
        return;
    }
    let _e668 = atomicAdd((&atomic_storage_0_6_[_e7]), 1u);
    if (_e668 < _e4) {
        let _e671 = (_e668 << 1u);
        storage_0_11_[_e671] = _e118;
        storage_0_11_[(_e671 | 1u)] = _e119;
    } else {
        let _e685 = atomicAdd((&atomic_storage_0_6_[((_e119 * 5u) + 1u)]), 1u);
        storage_0_7_[(_e685 + (_e119 * _e25))] = _e118;
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_stream_args(@builtin(global_invocation_id) global_invocation_id_6: vec3<u32>) {
    let _e4 = uniform_struct_0_4_1.f0_;
    let _e7 = uniform_struct_0_4_1.f1_;
    let _e10 = uniform_struct_0_4_1.f2_;
    let _e13 = uniform_struct_0_4_1.f3_;
    let _e16 = uniform_struct_0_4_1.f7_;
    if (global_invocation_id_6.x == 0u) {
    } else {
        return;
    }
    let _e22 = atomicAdd((&atomic_storage_0_6_[_e7]), 0u);
    let _e27 = atomicAdd((&atomic_storage_0_6_[_e7]), (0u - _e22));
    let _e28 = min(_e22, _e4);
    storage_0_11_[(_e4 << 1u)] = _e28;
    let _e36 = atomicAdd((&atomic_storage_0_6_[_e10]), 0u);
    let _e41 = atomicAdd((&atomic_storage_0_6_[_e10]), (0u - _e36));
    let _e43 = (_e10 + 1u);
    let _e47 = atomicAdd((&atomic_storage_0_6_[_e43]), 0u);
    let _e52 = atomicAdd((&atomic_storage_0_6_[_e43]), (1u - _e47));
    let _e54 = (_e10 + 2u);
    let _e58 = atomicAdd((&atomic_storage_0_6_[_e54]), 0u);
    let _e63 = atomicAdd((&atomic_storage_0_6_[_e54]), (0u - _e58));
    let _e65 = (_e10 + 3u);
    let _e69 = atomicAdd((&atomic_storage_0_6_[_e65]), 0u);
    let _e74 = atomicAdd((&atomic_storage_0_6_[_e65]), (0u - _e69));
    let _e76 = (_e10 + 4u);
    let _e80 = atomicAdd((&atomic_storage_0_6_[_e76]), 0u);
    let _e85 = atomicAdd((&atomic_storage_0_6_[_e76]), (0u - _e80));
    let _e87 = max(_e16, 1u);
    let _e89 = (_e28 / _e87);
    let _e99 = (_e13 * 3u);
    storage_0_8_[_e99] = min(_e28, _e87);
    storage_0_8_[(_e99 + 1u)] = (_e89 + select(0u, 1u, ((_e28 - (_e89 * _e87)) != 0u)));
    storage_0_8_[(_e99 + 2u)] = 1u;
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_triangles(@builtin(global_invocation_id) global_invocation_id_7: vec3<u32>) {
    let _e4 = uniform_struct_0_4_1.f0_;
    let _e7 = uniform_struct_0_4_1.f2_;
    let _e10 = uniform_struct_0_4_1.f4_;
    let _e13 = uniform_struct_0_4_1.f5_;
    let _e16 = uniform_struct_0_4_1.f6_;
    let _e19 = uniform_struct_0_4_1.f7_;
    let _e22 = uniform_struct_0_0_.f13_;
    let _e26 = uniform_struct_0_0_.f17_;
    let _e29 = uniform_struct_0_0_.f18_;
    let _e30 = f32(_e26);
    let _e31 = f32(_e29);
    let _e36 = ((global_invocation_id_7.y * _e19) + (global_invocation_id_7.x >> 6u));
    let _e38 = (global_invocation_id_7.x & 63u);
    let _e43 = storage_0_11_[(_e4 << 1u)];
    if (_e36 < _e43) {
    } else {
        return;
    }
    let _e46 = (_e36 << 1u);
    let _e51 = storage_0_11_[(_e46 | 1u)];
    let _e53 = (_e51 * 3u);
    let _e58 = storage_0_12_[(_e53 + 2u)];
    if (_e38 < _e58) {
    } else {
        return;
    }
    let _e64 = storage_0_12_[(_e53 + 1u)];
    let _e69 = storage_0_12_[((_e10 + _e38) + _e64)];
    let _e71 = (_e69 & 255u);
    let _e75 = ((_e69 >> 8u) & 255u);
    if (_e71 == _e75) {
        return;
    }
    let _e80 = ((_e69 >> 16u) & 255u);
    if ((_e75 == _e80) | (_e71 == _e80)) {
        return;
    }
    if (_e26 == 0u) {
        let _e89 = atomicAdd((&atomic_storage_0_6_[_e7]), 3u);
        let _e91 = (_e36 << 6u);
        storage_0_14_[_e89] = (_e71 + _e91);
        storage_0_14_[(_e89 + 1u)] = (_e75 + _e91);
        storage_0_14_[(_e89 + 2u)] = (_e80 + _e91);
    } else {
        let _e107 = storage_0_12_[_e53];
        let _e108 = (_e107 + _e13);
        let _e111 = storage_0_11_[_e46];
        let _e113 = (_e111 * 52u);
        let _e117 = storage_0_12_[(_e108 + _e71)];
        let _e118 = (_e117 * _e16);
        let _e121 = storage_0_13_[_e118];
        let _e126 = storage_0_13_[(_e118 + 1u)];
        let _e131 = storage_0_13_[(_e118 + 2u)];
        let _e132 = abs(_e121);
        let _e133 = abs(_e126);
        let _e134 = abs(_e131);
        let _e137 = storage_0_1_[_e113];
        let _e139 = (_e113 + 4u);
        let _e142 = storage_0_1_[_e139];
        let _e144 = (_e113 + 8u);
        let _e147 = storage_0_1_[_e144];
        let _e149 = (_e113 + 12u);
        let _e152 = storage_0_1_[_e149];
        let _e162 = (abs(_e152) + (((_e132 * abs(_e137)) + (_e133 * abs(_e142))) + (_e134 * abs(_e147))));
        let _e168 = (_e152 + (((_e121 * _e137) + (_e126 * _e142)) + (_e131 * _e147)));
        let _e170 = (_e113 | 1u);
        let _e173 = storage_0_1_[_e170];
        let _e175 = (_e113 + 5u);
        let _e178 = storage_0_1_[_e175];
        let _e180 = (_e113 + 9u);
        let _e183 = storage_0_1_[_e180];
        let _e185 = (_e113 + 13u);
        let _e188 = storage_0_1_[_e185];
        let _e198 = (abs(_e188) + (((_e132 * abs(_e173)) + (_e133 * abs(_e178))) + (_e134 * abs(_e183))));
        let _e204 = (_e188 + (((_e121 * _e173) + (_e126 * _e178)) + (_e131 * _e183)));
        let _e206 = (_e113 | 2u);
        let _e209 = storage_0_1_[_e206];
        let _e211 = (_e113 + 6u);
        let _e214 = storage_0_1_[_e211];
        let _e216 = (_e113 + 10u);
        let _e219 = storage_0_1_[_e216];
        let _e221 = (_e113 + 14u);
        let _e224 = storage_0_1_[_e221];
        let _e234 = (abs(_e224) + (((_e132 * abs(_e209)) + (_e133 * abs(_e214))) + (_e134 * abs(_e219))));
        let _e240 = (_e224 + (((_e121 * _e209) + (_e126 * _e214)) + (_e131 * _e219)));
        let _e244 = uniform_struct_0_0_.f19_.x;
        let _e248 = uniform_struct_0_0_.f20_.x;
        let _e252 = uniform_struct_0_0_.f21_.x;
        let _e256 = uniform_struct_0_0_.f22_.x;
        let _e272 = (_e256 + (((_e168 * _e244) + (_e204 * _e248)) + (_e240 * _e252)));
        let _e276 = uniform_struct_0_0_.f19_.y;
        let _e280 = uniform_struct_0_0_.f20_.y;
        let _e284 = uniform_struct_0_0_.f21_.y;
        let _e288 = uniform_struct_0_0_.f22_.y;
        let _e304 = (_e288 + (((_e168 * _e276) + (_e204 * _e280)) + (_e240 * _e284)));
        let _e308 = uniform_struct_0_0_.f19_.z;
        let _e312 = uniform_struct_0_0_.f20_.z;
        let _e316 = uniform_struct_0_0_.f21_.z;
        let _e320 = uniform_struct_0_0_.f22_.z;
        let _e340 = uniform_struct_0_0_.f19_.w;
        let _e344 = uniform_struct_0_0_.f20_.w;
        let _e348 = uniform_struct_0_0_.f21_.w;
        let _e352 = uniform_struct_0_0_.f22_.w;
        let _e368 = (_e352 + (((_e168 * _e340) + (_e204 * _e344)) + (_e240 * _e348)));
        let _e375 = (((((abs(_e256) + (((_e162 * abs(_e244)) + (_e198 * abs(_e248))) + (_e234 * abs(_e252)))) + (abs(_e288) + (((_e162 * abs(_e276)) + (_e198 * abs(_e280))) + (_e234 * abs(_e284))))) + (abs(_e320) + (((_e162 * abs(_e308)) + (_e198 * abs(_e312))) + (_e234 * abs(_e316))))) + ((abs(_e352) + (((_e162 * abs(_e340)) + (_e198 * abs(_e344))) + (_e234 * abs(_e348)))) * 2f)) * 0.0000009536743f);
        let _e379 = storage_0_12_[(_e108 + _e75)];
        let _e380 = (_e379 * _e16);
        let _e383 = storage_0_13_[_e380];
        let _e388 = storage_0_13_[(_e380 + 1u)];
        let _e393 = storage_0_13_[(_e380 + 2u)];
        let _e394 = abs(_e383);
        let _e395 = abs(_e388);
        let _e396 = abs(_e393);
        let _e399 = storage_0_1_[_e113];
        let _e402 = storage_0_1_[_e139];
        let _e405 = storage_0_1_[_e144];
        let _e408 = storage_0_1_[_e149];
        let _e418 = (abs(_e408) + (((_e394 * abs(_e399)) + (_e395 * abs(_e402))) + (_e396 * abs(_e405))));
        let _e424 = (_e408 + (((_e383 * _e399) + (_e388 * _e402)) + (_e393 * _e405)));
        let _e427 = storage_0_1_[_e170];
        let _e430 = storage_0_1_[_e175];
        let _e433 = storage_0_1_[_e180];
        let _e436 = storage_0_1_[_e185];
        let _e446 = (abs(_e436) + (((_e394 * abs(_e427)) + (_e395 * abs(_e430))) + (_e396 * abs(_e433))));
        let _e452 = (_e436 + (((_e383 * _e427) + (_e388 * _e430)) + (_e393 * _e433)));
        let _e455 = storage_0_1_[_e206];
        let _e458 = storage_0_1_[_e211];
        let _e461 = storage_0_1_[_e216];
        let _e464 = storage_0_1_[_e221];
        let _e474 = (abs(_e464) + (((_e394 * abs(_e455)) + (_e395 * abs(_e458))) + (_e396 * abs(_e461))));
        let _e480 = (_e464 + (((_e383 * _e455) + (_e388 * _e458)) + (_e393 * _e461)));
        let _e484 = uniform_struct_0_0_.f19_.x;
        let _e488 = uniform_struct_0_0_.f20_.x;
        let _e492 = uniform_struct_0_0_.f21_.x;
        let _e496 = uniform_struct_0_0_.f22_.x;
        let _e512 = (_e496 + (((_e424 * _e484) + (_e452 * _e488)) + (_e480 * _e492)));
        let _e516 = uniform_struct_0_0_.f19_.y;
        let _e520 = uniform_struct_0_0_.f20_.y;
        let _e524 = uniform_struct_0_0_.f21_.y;
        let _e528 = uniform_struct_0_0_.f22_.y;
        let _e544 = (_e528 + (((_e424 * _e516) + (_e452 * _e520)) + (_e480 * _e524)));
        let _e548 = uniform_struct_0_0_.f19_.z;
        let _e552 = uniform_struct_0_0_.f20_.z;
        let _e556 = uniform_struct_0_0_.f21_.z;
        let _e560 = uniform_struct_0_0_.f22_.z;
        let _e580 = uniform_struct_0_0_.f19_.w;
        let _e584 = uniform_struct_0_0_.f20_.w;
        let _e588 = uniform_struct_0_0_.f21_.w;
        let _e592 = uniform_struct_0_0_.f22_.w;
        let _e608 = (_e592 + (((_e424 * _e580) + (_e452 * _e584)) + (_e480 * _e588)));
        let _e615 = (((((abs(_e496) + (((_e418 * abs(_e484)) + (_e446 * abs(_e488))) + (_e474 * abs(_e492)))) + (abs(_e528) + (((_e418 * abs(_e516)) + (_e446 * abs(_e520))) + (_e474 * abs(_e524))))) + (abs(_e560) + (((_e418 * abs(_e548)) + (_e446 * abs(_e552))) + (_e474 * abs(_e556))))) + ((abs(_e592) + (((_e418 * abs(_e580)) + (_e446 * abs(_e584))) + (_e474 * abs(_e588)))) * 2f)) * 0.0000009536743f);
        let _e619 = storage_0_12_[(_e108 + _e80)];
        let _e620 = (_e619 * _e16);
        let _e623 = storage_0_13_[_e620];
        let _e628 = storage_0_13_[(_e620 + 1u)];
        let _e633 = storage_0_13_[(_e620 + 2u)];
        let _e634 = abs(_e623);
        let _e635 = abs(_e628);
        let _e636 = abs(_e633);
        let _e639 = storage_0_1_[_e113];
        let _e642 = storage_0_1_[_e139];
        let _e645 = storage_0_1_[_e144];
        let _e648 = storage_0_1_[_e149];
        let _e658 = (abs(_e648) + (((_e634 * abs(_e639)) + (_e635 * abs(_e642))) + (_e636 * abs(_e645))));
        let _e664 = (_e648 + (((_e623 * _e639) + (_e628 * _e642)) + (_e633 * _e645)));
        let _e667 = storage_0_1_[_e170];
        let _e670 = storage_0_1_[_e175];
        let _e673 = storage_0_1_[_e180];
        let _e676 = storage_0_1_[_e185];
        let _e686 = (abs(_e676) + (((_e634 * abs(_e667)) + (_e635 * abs(_e670))) + (_e636 * abs(_e673))));
        let _e692 = (_e676 + (((_e623 * _e667) + (_e628 * _e670)) + (_e633 * _e673)));
        let _e695 = storage_0_1_[_e206];
        let _e698 = storage_0_1_[_e211];
        let _e701 = storage_0_1_[_e216];
        let _e704 = storage_0_1_[_e221];
        let _e714 = (abs(_e704) + (((_e634 * abs(_e695)) + (_e635 * abs(_e698))) + (_e636 * abs(_e701))));
        let _e720 = (_e704 + (((_e623 * _e695) + (_e628 * _e698)) + (_e633 * _e701)));
        let _e724 = uniform_struct_0_0_.f19_.x;
        let _e728 = uniform_struct_0_0_.f20_.x;
        let _e732 = uniform_struct_0_0_.f21_.x;
        let _e736 = uniform_struct_0_0_.f22_.x;
        let _e752 = (_e736 + (((_e664 * _e724) + (_e692 * _e728)) + (_e720 * _e732)));
        let _e756 = uniform_struct_0_0_.f19_.y;
        let _e760 = uniform_struct_0_0_.f20_.y;
        let _e764 = uniform_struct_0_0_.f21_.y;
        let _e768 = uniform_struct_0_0_.f22_.y;
        let _e784 = (_e768 + (((_e664 * _e756) + (_e692 * _e760)) + (_e720 * _e764)));
        let _e788 = uniform_struct_0_0_.f19_.z;
        let _e792 = uniform_struct_0_0_.f20_.z;
        let _e796 = uniform_struct_0_0_.f21_.z;
        let _e800 = uniform_struct_0_0_.f22_.z;
        let _e820 = uniform_struct_0_0_.f19_.w;
        let _e824 = uniform_struct_0_0_.f20_.w;
        let _e828 = uniform_struct_0_0_.f21_.w;
        let _e832 = uniform_struct_0_0_.f22_.w;
        let _e848 = (_e832 + (((_e664 * _e820) + (_e692 * _e824)) + (_e720 * _e828)));
        let _e855 = (((((abs(_e736) + (((_e658 * abs(_e724)) + (_e686 * abs(_e728))) + (_e714 * abs(_e732)))) + (abs(_e768) + (((_e658 * abs(_e756)) + (_e686 * abs(_e760))) + (_e714 * abs(_e764))))) + (abs(_e800) + (((_e658 * abs(_e788)) + (_e686 * abs(_e792))) + (_e714 * abs(_e796))))) + ((abs(_e832) + (((_e658 * abs(_e820)) + (_e686 * abs(_e824))) + (_e714 * abs(_e828)))) * 2f)) * 0.0000009536743f);
        let _e859 = ((0.125f / _e30) + 1f);
        let _e863 = ((0.125f / _e31) + 1f);
        let _e864 = (_e859 * _e368);
        let _e866 = ((_e272 + _e864) + _e375);
        let _e867 = (_e859 * _e608);
        let _e869 = ((_e512 + _e867) + _e615);
        let _e871 = select(_e866, _e869, (_e869 > _e866));
        let _e872 = (_e859 * _e848);
        let _e874 = ((_e752 + _e872) + _e855);
        let _e876 = select(_e871, _e874, (_e874 > _e871));
        let _e878 = ((_e864 - _e272) + _e375);
        let _e880 = ((_e867 - _e512) + _e615);
        let _e882 = select(_e878, _e880, (_e880 > _e878));
        let _e884 = ((_e872 - _e752) + _e855);
        let _e886 = select(_e882, _e884, (_e884 > _e882));
        let _e887 = (_e863 * _e368);
        let _e889 = ((_e304 + _e887) + _e375);
        let _e890 = (_e863 * _e608);
        let _e892 = ((_e544 + _e890) + _e615);
        let _e894 = select(_e889, _e892, (_e892 > _e889));
        let _e895 = (_e863 * _e848);
        let _e897 = ((_e784 + _e895) + _e855);
        let _e899 = select(_e894, _e897, (_e897 > _e894));
        let _e901 = ((_e887 - _e304) + _e375);
        let _e903 = ((_e890 - _e544) + _e615);
        let _e905 = select(_e901, _e903, (_e903 > _e901));
        let _e907 = ((_e895 - _e784) + _e855);
        let _e909 = select(_e905, _e907, (_e907 > _e905));
        let _e914 = (_e375 + ((_e320 + (((_e168 * _e308) + (_e204 * _e312)) + (_e240 * _e316))) + (abs(_e368) * 0.0009765625f)));
        let _e919 = (_e615 + ((_e560 + (((_e424 * _e548) + (_e452 * _e552)) + (_e480 * _e556))) + (abs(_e608) * 0.0009765625f)));
        let _e921 = select(_e914, _e919, (_e919 > _e914));
        let _e926 = (((_e800 + (((_e664 * _e788) + (_e692 * _e792)) + (_e720 * _e796))) + (abs(_e848) * 0.0009765625f)) + _e855);
        let _e928 = select(_e921, _e926, (_e926 > _e921));
        let _e930 = select(_e876, _e886, (_e886 < _e876));
        let _e932 = select(_e899, _e909, (_e909 < _e899));
        let _e934 = select(_e932, _e928, (_e928 < _e932));
        if (select(_e930, _e934, (_e934 < _e930)) < 0f) {
            return;
        }
        let _e939 = (_e368 - _e375);
        let _e940 = (_e608 - _e615);
        let _e942 = select(_e939, _e940, (_e940 < _e939));
        let _e943 = (_e848 - _e855);
        if (select(_e942, _e943, (_e943 < _e942)) > 0.000001f) {
            let _e949 = (_e30 * 0.5f);
            let _e951 = (_e31 * 0.5f);
            let _e952 = (_e272 / _e368);
            let _e953 = (_e304 / _e368);
            let _e954 = (_e375 / _e939);
            let _e956 = (_e949 + (_e949 * _e952));
            let _e958 = (_e951 + (_e951 * _e953));
            let _e963 = (_e949 * (_e954 * (abs(_e952) + 1f)));
            let _e968 = (_e951 * (_e954 * (abs(_e953) + 1f)));
            let _e969 = (_e512 / _e608);
            let _e970 = (_e544 / _e608);
            let _e971 = (_e615 / _e940);
            let _e973 = (_e949 + (_e949 * _e969));
            let _e975 = (_e951 + (_e951 * _e970));
            let _e980 = (_e949 * (_e971 * (abs(_e969) + 1f)));
            let _e985 = (_e951 * (_e971 * (abs(_e970) + 1f)));
            let _e986 = (_e752 / _e848);
            let _e987 = (_e784 / _e848);
            let _e988 = (_e855 / _e943);
            let _e990 = (_e949 + (_e949 * _e986));
            let _e992 = (_e951 + (_e951 * _e987));
            let _e997 = (_e949 * (_e988 * (abs(_e986) + 1f)));
            let _e1002 = (_e951 * (_e988 * (abs(_e987) + 1f)));
            let _e1004 = select(_e963, _e980, (_e980 > _e963));
            let _e1008 = select(_e968, _e985, (_e985 > _e968));
            let _e1012 = (select(_e1004, _e997, (_e997 > _e1004)) + 0.0625f);
            let _e1014 = (select(_e1008, _e1002, (_e1002 > _e1008)) + 0.0625f);
            let _e1015 = (_e973 - _e956);
            let _e1016 = (_e975 - _e958);
            let _e1017 = (_e990 - _e956);
            let _e1018 = (_e992 - _e958);
            if (((((_e1012 * 8f) * _e1014) + (((_e1015 * _e1018) - (_e1016 * _e1017)) + (((abs(_e1016) + abs(_e1018)) * (_e1012 * 2f)) + ((abs(_e1015) + abs(_e1017)) * (_e1014 * 2f))))) * f32(_e22)) < 0f) {
                return;
            }
            let _e1044 = select(_e956, _e973, (_e973 < _e956));
            let _e1048 = select(_e956, _e973, (_e973 > _e956));
            if (ceil(((select(_e1044, _e990, (_e990 < _e1044)) - _e1012) + -0.5f)) > floor(((select(_e1048, _e990, (_e990 > _e1048)) + _e1012) + -0.5f))) {
                return;
            }
            let _e1061 = select(_e958, _e975, (_e975 < _e958));
            let _e1065 = select(_e958, _e975, (_e975 > _e958));
            if (ceil(((select(_e1061, _e992, (_e992 < _e1061)) - _e1014) + -0.5f)) > floor(((select(_e1065, _e992, (_e992 > _e1065)) + _e1014) + -0.5f))) {
                return;
            }
            let _e1080 = atomicAdd((&atomic_storage_0_6_[_e7]), 3u);
            let _e1082 = (_e36 << 6u);
            storage_0_14_[_e1080] = (_e71 + _e1082);
            storage_0_14_[(_e1080 + 1u)] = (_e75 + _e1082);
            storage_0_14_[(_e1080 + 2u)] = (_e80 + _e1082);
        } else {
            let _e1099 = atomicAdd((&atomic_storage_0_6_[_e7]), 3u);
            let _e1101 = (_e36 << 6u);
            storage_0_14_[_e1099] = (_e71 + _e1101);
            storage_0_14_[(_e1099 + 1u)] = (_e75 + _e1101);
            storage_0_14_[(_e1099 + 2u)] = (_e80 + _e1101);
        }
    }
    return;
}
