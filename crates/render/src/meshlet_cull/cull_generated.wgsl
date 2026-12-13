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
    if (global_invocation_id.y < _e16) {
    } else {
        return;
    }
    let _e40 = storage_0_3_[_e7];
    if ((global_invocation_id.x >= _e10) | (global_invocation_id.x >= _e40)) {
        return;
    }
    let _e47 = storage_0_2_[(_e4 + global_invocation_id.x)];
    let _e48 = (global_invocation_id.y + _e13);
    let _e50 = (_e47 * 52u);
    let _e53 = storage_0_1_[_e50];
    let _e58 = storage_0_1_[(_e50 | 1u)];
    let _e63 = storage_0_1_[(_e50 | 2u)];
    let _e68 = storage_0_1_[(_e50 + 4u)];
    let _e73 = storage_0_1_[(_e50 + 5u)];
    let _e78 = storage_0_1_[(_e50 + 6u)];
    let _e83 = storage_0_1_[(_e50 + 8u)];
    let _e88 = storage_0_1_[(_e50 + 9u)];
    let _e93 = storage_0_1_[(_e50 + 10u)];
    let _e98 = storage_0_1_[(_e50 + 12u)];
    let _e103 = storage_0_1_[(_e50 + 13u)];
    let _e108 = storage_0_1_[(_e50 + 14u)];
    let _e110 = (_e48 << 3u);
    let _e113 = storage_0_5_[_e110];
    let _e118 = storage_0_5_[(_e110 | 1u)];
    let _e123 = storage_0_5_[(_e110 | 2u)];
    let _e128 = storage_0_5_[(_e110 | 3u)];
    let _e133 = storage_0_5_[(_e110 | 4u)];
    let _e138 = storage_0_5_[(_e110 | 5u)];
    let _e143 = storage_0_5_[(_e110 | 6u)];
    let _e148 = storage_0_5_[(_e110 | 7u)];
    let _e149 = (_e53 * _e113);
    let _e150 = (_e68 * _e118);
    let _e151 = (_e83 * _e123);
    let _e154 = (_e98 + ((_e149 + _e150) + _e151));
    let _e162 = (_e58 * _e113);
    let _e163 = (_e73 * _e118);
    let _e164 = (_e88 * _e123);
    let _e167 = (_e103 + ((_e162 + _e163) + _e164));
    let _e175 = (_e63 * _e113);
    let _e176 = (_e78 * _e118);
    let _e177 = (_e93 * _e123);
    let _e180 = (_e108 + ((_e175 + _e176) + _e177));
    let _e192 = (((_e53 * _e53) + (_e58 * _e58)) + (_e63 * _e63));
    let _e197 = (((_e68 * _e68) + (_e73 * _e73)) + (_e78 * _e78));
    let _e199 = select(_e192, _e197, (_e197 > _e192));
    let _e204 = (((_e83 * _e83) + (_e88 * _e88)) + (_e93 * _e93));
    let _e208 = (_e128 * sqrt(select(_e199, _e204, (_e204 > _e199))));
    let _e216 = (((((((abs(_e149) + abs(_e150)) + abs(_e151)) + abs(_e98)) + (((abs(_e162) + abs(_e163)) + abs(_e164)) + abs(_e103))) + (((abs(_e175) + abs(_e176)) + abs(_e177)) + abs(_e108))) * 0.0000009536743f) + (_e208 + (_e208 * 0.00390625f)));
    let _e219 = uniform_struct_0_0_.f0_;
    let _e226 = uniform_struct_0_0_.f0_.w;
    let _e231 = ((abs(_e226) * 0.0000009536743f) + (dot(vec4<f32>(_e154, _e167, _e180, 1f), _e219) + _e216));
    let _e234 = uniform_struct_0_0_.f1_;
    let _e241 = uniform_struct_0_0_.f1_.w;
    let _e246 = ((dot(vec4<f32>(_e154, _e167, _e180, 1f), _e234) + _e216) + (abs(_e241) * 0.0000009536743f));
    let _e249 = uniform_struct_0_0_.f2_;
    let _e256 = uniform_struct_0_0_.f2_.w;
    let _e261 = ((_e216 + dot(vec4<f32>(_e154, _e167, _e180, 1f), _e249)) + (abs(_e256) * 0.0000009536743f));
    let _e264 = uniform_struct_0_0_.f3_;
    let _e271 = uniform_struct_0_0_.f3_.w;
    let _e276 = ((_e216 + dot(vec4<f32>(_e154, _e167, _e180, 1f), _e264)) + (abs(_e271) * 0.0000009536743f));
    let _e279 = uniform_struct_0_0_.f4_;
    let _e286 = uniform_struct_0_0_.f4_.w;
    let _e291 = ((_e216 + dot(vec4<f32>(_e154, _e167, _e180, 1f), _e279)) + (abs(_e286) * 0.0000009536743f));
    let _e294 = uniform_struct_0_0_.f5_;
    let _e301 = uniform_struct_0_0_.f5_.w;
    let _e306 = ((_e216 + dot(vec4<f32>(_e154, _e167, _e180, 1f), _e294)) + (abs(_e301) * 0.0000009536743f));
    let _e308 = select(_e231, _e246, (_e246 < _e231));
    let _e310 = select(_e261, _e276, (_e276 < _e261));
    let _e312 = select(_e308, _e310, (_e310 < _e308));
    let _e314 = select(_e291, _e306, (_e306 < _e291));
    if (select(_e312, _e314, (_e314 < _e312)) < 0f) {
        return;
    }
    let _e319 = (_e27 - _e98);
    let _e320 = (_e31 - _e103);
    let _e321 = (_e35 - _e108);
    let _e324 = ((_e73 * _e93) - (_e78 * _e88));
    let _e327 = ((_e78 * _e83) - (_e68 * _e93));
    let _e330 = ((_e68 * _e88) - (_e73 * _e83));
    let _e353 = ((_e63 * _e330) + ((_e53 * _e324) + (_e58 * _e327)));
    let _e358 = select(0f, 1f, (_e353 > 0f));
    let _e363 = (_e358 / select(_e353, 0.000000000000000000000000000000000000011754944f, (_e353 < 0.000000000000000000000000000000000000011754944f)));
    let _e370 = (_e113 - ((((_e324 * _e319) + (_e327 * _e320)) + (_e330 * _e321)) * _e363));
    let _e377 = (_e118 - ((((((_e63 * _e88) - (_e58 * _e93)) * _e319) + (((_e53 * _e93) - (_e63 * _e83)) * _e320)) + (((_e58 * _e83) - (_e53 * _e88)) * _e321)) * _e363));
    let _e384 = (_e123 - ((((((_e58 * _e78) - (_e63 * _e73)) * _e319) + (((_e63 * _e68) - (_e53 * _e78)) * _e320)) + (((_e53 * _e73) - (_e58 * _e68)) * _e321)) * _e363));
    let _e390 = sqrt(((_e384 * _e384) + ((_e370 * _e370) + (_e377 * _e377))));
    let _e402 = ((((_e384 * _e143) + ((_e133 * _e370) + (_e138 * _e377))) - (_e128 + (_e148 * _e390))) - ((_e128 + _e390) * 0.0078125f));
    let _e403 = (_e358 * _e402);
    if ((select(_e403, _e402, (_e402 < _e403)) * f32(_e22)) > 0f) {
        return;
    }
    let _e416 = atomicAdd((&atomic_storage_0_6_[((_e48 * 5u) + 1u)]), 1u);
    storage_0_7_[(_e416 + (_e48 * _e19))] = _e47;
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
    if (global_invocation_id_2.y < _e22) {
    } else {
        return;
    }
    let _e46 = storage_0_3_[_e13];
    if ((global_invocation_id_2.x >= _e16) | (global_invocation_id_2.x >= _e46)) {
        return;
    }
    let _e53 = storage_0_2_[(_e10 + global_invocation_id_2.x)];
    let _e54 = (global_invocation_id_2.y + _e19);
    let _e56 = (_e53 * 52u);
    let _e59 = storage_0_1_[_e56];
    let _e64 = storage_0_1_[(_e56 | 1u)];
    let _e69 = storage_0_1_[(_e56 | 2u)];
    let _e74 = storage_0_1_[(_e56 + 4u)];
    let _e79 = storage_0_1_[(_e56 + 5u)];
    let _e84 = storage_0_1_[(_e56 + 6u)];
    let _e89 = storage_0_1_[(_e56 + 8u)];
    let _e94 = storage_0_1_[(_e56 + 9u)];
    let _e99 = storage_0_1_[(_e56 + 10u)];
    let _e104 = storage_0_1_[(_e56 + 12u)];
    let _e109 = storage_0_1_[(_e56 + 13u)];
    let _e114 = storage_0_1_[(_e56 + 14u)];
    let _e116 = (_e54 << 3u);
    let _e119 = storage_0_5_[_e116];
    let _e124 = storage_0_5_[(_e116 | 1u)];
    let _e129 = storage_0_5_[(_e116 | 2u)];
    let _e134 = storage_0_5_[(_e116 | 3u)];
    let _e139 = storage_0_5_[(_e116 | 4u)];
    let _e144 = storage_0_5_[(_e116 | 5u)];
    let _e149 = storage_0_5_[(_e116 | 6u)];
    let _e154 = storage_0_5_[(_e116 | 7u)];
    let _e155 = (_e59 * _e119);
    let _e156 = (_e74 * _e124);
    let _e157 = (_e89 * _e129);
    let _e160 = (_e104 + ((_e155 + _e156) + _e157));
    let _e168 = (_e64 * _e119);
    let _e169 = (_e79 * _e124);
    let _e170 = (_e94 * _e129);
    let _e173 = (_e109 + ((_e168 + _e169) + _e170));
    let _e181 = (_e69 * _e119);
    let _e182 = (_e84 * _e124);
    let _e183 = (_e99 * _e129);
    let _e186 = (_e114 + ((_e181 + _e182) + _e183));
    let _e198 = (((_e59 * _e59) + (_e64 * _e64)) + (_e69 * _e69));
    let _e203 = (((_e74 * _e74) + (_e79 * _e79)) + (_e84 * _e84));
    let _e205 = select(_e198, _e203, (_e203 > _e198));
    let _e210 = (((_e89 * _e89) + (_e94 * _e94)) + (_e99 * _e99));
    let _e212 = select(_e205, _e210, (_e210 > _e205));
    let _e214 = (_e134 * sqrt(_e212));
    let _e222 = (((((((abs(_e155) + abs(_e156)) + abs(_e157)) + abs(_e104)) + (((abs(_e168) + abs(_e169)) + abs(_e170)) + abs(_e109))) + (((abs(_e181) + abs(_e182)) + abs(_e183)) + abs(_e114))) * 0.0000009536743f) + (_e214 + (_e214 * 0.00390625f)));
    let _e225 = uniform_struct_0_0_.f0_;
    let _e232 = uniform_struct_0_0_.f0_.w;
    let _e237 = ((abs(_e232) * 0.0000009536743f) + (dot(vec4<f32>(_e160, _e173, _e186, 1f), _e225) + _e222));
    let _e240 = uniform_struct_0_0_.f1_;
    let _e247 = uniform_struct_0_0_.f1_.w;
    let _e252 = ((dot(vec4<f32>(_e160, _e173, _e186, 1f), _e240) + _e222) + (abs(_e247) * 0.0000009536743f));
    let _e255 = uniform_struct_0_0_.f2_;
    let _e262 = uniform_struct_0_0_.f2_.w;
    let _e267 = ((_e222 + dot(vec4<f32>(_e160, _e173, _e186, 1f), _e255)) + (abs(_e262) * 0.0000009536743f));
    let _e270 = uniform_struct_0_0_.f3_;
    let _e277 = uniform_struct_0_0_.f3_.w;
    let _e282 = ((_e222 + dot(vec4<f32>(_e160, _e173, _e186, 1f), _e270)) + (abs(_e277) * 0.0000009536743f));
    let _e285 = uniform_struct_0_0_.f4_;
    let _e292 = uniform_struct_0_0_.f4_.w;
    let _e297 = ((_e222 + dot(vec4<f32>(_e160, _e173, _e186, 1f), _e285)) + (abs(_e292) * 0.0000009536743f));
    let _e300 = uniform_struct_0_0_.f5_;
    let _e307 = uniform_struct_0_0_.f5_.w;
    let _e312 = ((_e222 + dot(vec4<f32>(_e160, _e173, _e186, 1f), _e300)) + (abs(_e307) * 0.0000009536743f));
    let _e314 = select(_e237, _e252, (_e252 < _e237));
    let _e316 = select(_e267, _e282, (_e282 < _e267));
    let _e318 = select(_e314, _e316, (_e316 < _e314));
    let _e320 = select(_e297, _e312, (_e312 < _e297));
    if (select(_e318, _e320, (_e320 < _e318)) < 0f) {
        return;
    }
    let _e325 = (_e33 - _e104);
    let _e326 = (_e37 - _e109);
    let _e327 = (_e41 - _e114);
    let _e330 = ((_e79 * _e99) - (_e84 * _e94));
    let _e333 = ((_e84 * _e89) - (_e74 * _e99));
    let _e336 = ((_e74 * _e94) - (_e79 * _e89));
    let _e359 = ((_e69 * _e336) + ((_e59 * _e330) + (_e64 * _e333)));
    let _e364 = select(0f, 1f, (_e359 > 0f));
    let _e369 = (_e364 / select(_e359, 0.000000000000000000000000000000000000011754944f, (_e359 < 0.000000000000000000000000000000000000011754944f)));
    let _e376 = (_e119 - ((((_e330 * _e325) + (_e333 * _e326)) + (_e336 * _e327)) * _e369));
    let _e383 = (_e124 - ((((((_e69 * _e94) - (_e64 * _e99)) * _e325) + (((_e59 * _e99) - (_e69 * _e89)) * _e326)) + (((_e64 * _e89) - (_e59 * _e94)) * _e327)) * _e369));
    let _e390 = (_e129 - ((((((_e64 * _e84) - (_e69 * _e79)) * _e325) + (((_e69 * _e74) - (_e59 * _e84)) * _e326)) + (((_e59 * _e79) - (_e64 * _e74)) * _e327)) * _e369));
    let _e396 = sqrt(((_e390 * _e390) + ((_e376 * _e376) + (_e383 * _e383))));
    let _e408 = ((((_e390 * _e149) + ((_e139 * _e376) + (_e144 * _e383))) - (_e134 + (_e154 * _e396))) - ((_e134 + _e396) * 0.0078125f));
    let _e409 = (_e364 * _e408);
    if ((select(_e409, _e408, (_e408 < _e409)) * f32(_e28)) > 0f) {
        return;
    }
    let _e437 = (_e134 * sqrt(_e212));
    let _e445 = (((((((abs(_e155) + abs(_e156)) + abs(_e157)) + abs(_e104)) + (((abs(_e168) + abs(_e169)) + abs(_e170)) + abs(_e109))) + (((abs(_e181) + abs(_e182)) + abs(_e183)) + abs(_e114))) * 0.0000009536743f) + (_e437 + (_e437 * 0.00390625f)));
    if !((_e445 >= 0f)) {
        let _e456 = atomicAdd((&atomic_storage_0_6_[((_e54 * 5u) + 1u)]), 1u);
        storage_0_7_[(_e456 + (_e54 * _e25))] = _e53;
    } else {
        let _e463 = uniform_struct_0_4_.f6_;
        if (_e463 == 0u) {
            let _e473 = atomicAdd((&atomic_storage_0_6_[((_e54 * 5u) + 1u)]), 1u);
            storage_0_7_[(_e473 + (_e54 * _e25))] = _e53;
        } else {
            let _e478 = (_e160 - _e445);
            let _e479 = (_e160 + _e445);
            let _e480 = (_e173 - _e445);
            let _e481 = (_e173 + _e445);
            let _e482 = (_e186 - _e445);
            let _e483 = (_e186 + _e445);
            let _e487 = uniform_struct_0_4_.f0_.w;
            let _e492 = uniform_struct_0_4_.f1_.w;
            let _e498 = uniform_struct_0_4_.f2_.w;
            let _e504 = uniform_struct_0_4_.f3_.w;
            let _e505 = (_e504 + (((_e478 * _e487) + (_e480 * _e492)) + (_e482 * _e498)));
            if (_e505 > 0.000001f) {
                let _e511 = uniform_struct_0_4_.f0_.x;
                let _e515 = uniform_struct_0_4_.f1_.x;
                let _e519 = uniform_struct_0_4_.f2_.x;
                let _e523 = uniform_struct_0_4_.f3_.x;
                let _e527 = uniform_struct_0_4_.f0_.y;
                let _e531 = uniform_struct_0_4_.f1_.y;
                let _e535 = uniform_struct_0_4_.f2_.y;
                let _e539 = uniform_struct_0_4_.f3_.y;
                let _e543 = uniform_struct_0_4_.f0_.z;
                let _e547 = uniform_struct_0_4_.f1_.z;
                let _e551 = uniform_struct_0_4_.f2_.z;
                let _e555 = uniform_struct_0_4_.f3_.z;
                let _e559 = uniform_struct_0_4_.f0_.w;
                let _e564 = uniform_struct_0_4_.f1_.w;
                let _e570 = uniform_struct_0_4_.f2_.w;
                let _e576 = uniform_struct_0_4_.f3_.w;
                let _e577 = (_e576 + (((_e479 * _e559) + (_e480 * _e564)) + (_e482 * _e570)));
                if (_e577 > 0.000001f) {
                    let _e583 = uniform_struct_0_4_.f0_.x;
                    let _e587 = uniform_struct_0_4_.f1_.x;
                    let _e591 = uniform_struct_0_4_.f2_.x;
                    let _e595 = uniform_struct_0_4_.f3_.x;
                    let _e599 = uniform_struct_0_4_.f0_.y;
                    let _e603 = uniform_struct_0_4_.f1_.y;
                    let _e607 = uniform_struct_0_4_.f2_.y;
                    let _e611 = uniform_struct_0_4_.f3_.y;
                    let _e615 = uniform_struct_0_4_.f0_.z;
                    let _e619 = uniform_struct_0_4_.f1_.z;
                    let _e623 = uniform_struct_0_4_.f2_.z;
                    let _e627 = uniform_struct_0_4_.f3_.z;
                    let _e631 = uniform_struct_0_4_.f0_.w;
                    let _e636 = uniform_struct_0_4_.f1_.w;
                    let _e642 = uniform_struct_0_4_.f2_.w;
                    let _e648 = uniform_struct_0_4_.f3_.w;
                    let _e649 = (_e648 + (((_e478 * _e631) + (_e481 * _e636)) + (_e482 * _e642)));
                    if (_e649 > 0.000001f) {
                        let _e655 = uniform_struct_0_4_.f0_.x;
                        let _e659 = uniform_struct_0_4_.f1_.x;
                        let _e663 = uniform_struct_0_4_.f2_.x;
                        let _e667 = uniform_struct_0_4_.f3_.x;
                        let _e671 = uniform_struct_0_4_.f0_.y;
                        let _e675 = uniform_struct_0_4_.f1_.y;
                        let _e679 = uniform_struct_0_4_.f2_.y;
                        let _e683 = uniform_struct_0_4_.f3_.y;
                        let _e687 = uniform_struct_0_4_.f0_.z;
                        let _e691 = uniform_struct_0_4_.f1_.z;
                        let _e695 = uniform_struct_0_4_.f2_.z;
                        let _e699 = uniform_struct_0_4_.f3_.z;
                        let _e703 = uniform_struct_0_4_.f0_.w;
                        let _e708 = uniform_struct_0_4_.f1_.w;
                        let _e714 = uniform_struct_0_4_.f2_.w;
                        let _e720 = uniform_struct_0_4_.f3_.w;
                        let _e721 = (_e720 + (((_e479 * _e703) + (_e481 * _e708)) + (_e482 * _e714)));
                        if (_e721 > 0.000001f) {
                            let _e727 = uniform_struct_0_4_.f0_.x;
                            let _e731 = uniform_struct_0_4_.f1_.x;
                            let _e735 = uniform_struct_0_4_.f2_.x;
                            let _e739 = uniform_struct_0_4_.f3_.x;
                            let _e743 = uniform_struct_0_4_.f0_.y;
                            let _e747 = uniform_struct_0_4_.f1_.y;
                            let _e751 = uniform_struct_0_4_.f2_.y;
                            let _e755 = uniform_struct_0_4_.f3_.y;
                            let _e759 = uniform_struct_0_4_.f0_.z;
                            let _e763 = uniform_struct_0_4_.f1_.z;
                            let _e767 = uniform_struct_0_4_.f2_.z;
                            let _e771 = uniform_struct_0_4_.f3_.z;
                            let _e775 = uniform_struct_0_4_.f0_.w;
                            let _e780 = uniform_struct_0_4_.f1_.w;
                            let _e786 = uniform_struct_0_4_.f2_.w;
                            let _e792 = uniform_struct_0_4_.f3_.w;
                            let _e793 = (_e792 + (((_e478 * _e775) + (_e480 * _e780)) + (_e483 * _e786)));
                            if (_e793 > 0.000001f) {
                                let _e799 = uniform_struct_0_4_.f0_.x;
                                let _e803 = uniform_struct_0_4_.f1_.x;
                                let _e807 = uniform_struct_0_4_.f2_.x;
                                let _e811 = uniform_struct_0_4_.f3_.x;
                                let _e815 = uniform_struct_0_4_.f0_.y;
                                let _e819 = uniform_struct_0_4_.f1_.y;
                                let _e823 = uniform_struct_0_4_.f2_.y;
                                let _e827 = uniform_struct_0_4_.f3_.y;
                                let _e831 = uniform_struct_0_4_.f0_.z;
                                let _e835 = uniform_struct_0_4_.f1_.z;
                                let _e839 = uniform_struct_0_4_.f2_.z;
                                let _e843 = uniform_struct_0_4_.f3_.z;
                                let _e847 = uniform_struct_0_4_.f0_.w;
                                let _e852 = uniform_struct_0_4_.f1_.w;
                                let _e858 = uniform_struct_0_4_.f2_.w;
                                let _e864 = uniform_struct_0_4_.f3_.w;
                                let _e865 = (_e864 + (((_e479 * _e847) + (_e480 * _e852)) + (_e483 * _e858)));
                                if (_e865 > 0.000001f) {
                                    let _e871 = uniform_struct_0_4_.f0_.x;
                                    let _e875 = uniform_struct_0_4_.f1_.x;
                                    let _e879 = uniform_struct_0_4_.f2_.x;
                                    let _e883 = uniform_struct_0_4_.f3_.x;
                                    let _e887 = uniform_struct_0_4_.f0_.y;
                                    let _e891 = uniform_struct_0_4_.f1_.y;
                                    let _e895 = uniform_struct_0_4_.f2_.y;
                                    let _e899 = uniform_struct_0_4_.f3_.y;
                                    let _e903 = uniform_struct_0_4_.f0_.z;
                                    let _e907 = uniform_struct_0_4_.f1_.z;
                                    let _e911 = uniform_struct_0_4_.f2_.z;
                                    let _e915 = uniform_struct_0_4_.f3_.z;
                                    let _e919 = uniform_struct_0_4_.f0_.w;
                                    let _e924 = uniform_struct_0_4_.f1_.w;
                                    let _e930 = uniform_struct_0_4_.f2_.w;
                                    let _e936 = uniform_struct_0_4_.f3_.w;
                                    let _e937 = (_e936 + (((_e478 * _e919) + (_e481 * _e924)) + (_e483 * _e930)));
                                    if (_e937 > 0.000001f) {
                                        let _e943 = uniform_struct_0_4_.f0_.x;
                                        let _e947 = uniform_struct_0_4_.f1_.x;
                                        let _e951 = uniform_struct_0_4_.f2_.x;
                                        let _e955 = uniform_struct_0_4_.f3_.x;
                                        let _e959 = uniform_struct_0_4_.f0_.y;
                                        let _e963 = uniform_struct_0_4_.f1_.y;
                                        let _e967 = uniform_struct_0_4_.f2_.y;
                                        let _e971 = uniform_struct_0_4_.f3_.y;
                                        let _e975 = uniform_struct_0_4_.f0_.z;
                                        let _e979 = uniform_struct_0_4_.f1_.z;
                                        let _e983 = uniform_struct_0_4_.f2_.z;
                                        let _e987 = uniform_struct_0_4_.f3_.z;
                                        let _e991 = uniform_struct_0_4_.f0_.w;
                                        let _e996 = uniform_struct_0_4_.f1_.w;
                                        let _e1002 = uniform_struct_0_4_.f2_.w;
                                        let _e1008 = uniform_struct_0_4_.f3_.w;
                                        let _e1009 = (_e1008 + (((_e479 * _e991) + (_e481 * _e996)) + (_e483 * _e1002)));
                                        if (_e1009 > 0.000001f) {
                                            let _e1018 = ((_e987 + (((_e478 * _e975) + (_e481 * _e979)) + (_e483 * _e983))) / _e937);
                                            let _e1025 = ((_e915 + (((_e479 * _e903) + (_e480 * _e907)) + (_e483 * _e911))) / _e865);
                                            let _e1032 = ((_e843 + (((_e478 * _e831) + (_e480 * _e835)) + (_e483 * _e839))) / _e793);
                                            let _e1039 = ((_e771 + (((_e479 * _e759) + (_e481 * _e763)) + (_e482 * _e767))) / _e721);
                                            let _e1046 = ((_e699 + (((_e478 * _e687) + (_e481 * _e691)) + (_e482 * _e695))) / _e649);
                                            let _e1053 = ((_e627 + (((_e479 * _e615) + (_e480 * _e619)) + (_e482 * _e623))) / _e577);
                                            let _e1060 = ((_e555 + (((_e478 * _e543) + (_e480 * _e547)) + (_e482 * _e551))) / _e505);
                                            let _e1064 = select(300000000000000000000000000000000000000f, _e1060, (_e1060 < 300000000000000000000000000000000000000f));
                                            let _e1066 = select(_e1064, _e1053, (_e1053 < _e1064));
                                            let _e1068 = select(_e1066, _e1046, (_e1046 < _e1066));
                                            let _e1070 = select(_e1068, _e1039, (_e1039 < _e1068));
                                            let _e1072 = select(_e1070, _e1032, (_e1032 < _e1070));
                                            let _e1074 = select(_e1072, _e1025, (_e1025 < _e1072));
                                            let _e1076 = select(_e1074, _e1018, (_e1018 < _e1074));
                                            let _e1083 = ((_e971 + (((_e478 * _e959) + (_e481 * _e963)) + (_e483 * _e967))) / _e937);
                                            let _e1090 = ((_e899 + (((_e479 * _e887) + (_e480 * _e891)) + (_e483 * _e895))) / _e865);
                                            let _e1097 = ((_e827 + (((_e478 * _e815) + (_e480 * _e819)) + (_e483 * _e823))) / _e793);
                                            let _e1104 = ((_e755 + (((_e479 * _e743) + (_e481 * _e747)) + (_e482 * _e751))) / _e721);
                                            let _e1111 = ((_e683 + (((_e478 * _e671) + (_e481 * _e675)) + (_e482 * _e679))) / _e649);
                                            let _e1118 = ((_e611 + (((_e479 * _e599) + (_e480 * _e603)) + (_e482 * _e607))) / _e577);
                                            let _e1125 = ((_e539 + (((_e478 * _e527) + (_e480 * _e531)) + (_e482 * _e535))) / _e505);
                                            let _e1129 = select(-300000000000000000000000000000000000000f, _e1125, (_e1125 > -300000000000000000000000000000000000000f));
                                            let _e1131 = select(_e1129, _e1118, (_e1118 > _e1129));
                                            let _e1133 = select(_e1131, _e1111, (_e1111 > _e1131));
                                            let _e1135 = select(_e1133, _e1104, (_e1104 > _e1133));
                                            let _e1137 = select(_e1135, _e1097, (_e1097 > _e1135));
                                            let _e1139 = select(_e1137, _e1090, (_e1090 > _e1137));
                                            let _e1141 = select(_e1139, _e1083, (_e1083 > _e1139));
                                            let _e1145 = select(300000000000000000000000000000000000000f, _e1125, (_e1125 < 300000000000000000000000000000000000000f));
                                            let _e1147 = select(_e1145, _e1118, (_e1118 < _e1145));
                                            let _e1149 = select(_e1147, _e1111, (_e1111 < _e1147));
                                            let _e1151 = select(_e1149, _e1104, (_e1104 < _e1149));
                                            let _e1153 = select(_e1151, _e1097, (_e1097 < _e1151));
                                            let _e1155 = select(_e1153, _e1090, (_e1090 < _e1153));
                                            let _e1157 = select(_e1155, _e1083, (_e1083 < _e1155));
                                            let _e1164 = ((_e955 + (((_e478 * _e943) + (_e481 * _e947)) + (_e483 * _e951))) / _e937);
                                            let _e1171 = ((_e883 + (((_e479 * _e871) + (_e480 * _e875)) + (_e483 * _e879))) / _e865);
                                            let _e1178 = ((_e811 + (((_e478 * _e799) + (_e480 * _e803)) + (_e483 * _e807))) / _e793);
                                            let _e1185 = ((_e739 + (((_e479 * _e727) + (_e481 * _e731)) + (_e482 * _e735))) / _e721);
                                            let _e1192 = ((_e667 + (((_e478 * _e655) + (_e481 * _e659)) + (_e482 * _e663))) / _e649);
                                            let _e1199 = ((_e595 + (((_e479 * _e583) + (_e480 * _e587)) + (_e482 * _e591))) / _e577);
                                            let _e1206 = ((_e523 + (((_e478 * _e511) + (_e480 * _e515)) + (_e482 * _e519))) / _e505);
                                            let _e1210 = select(-300000000000000000000000000000000000000f, _e1206, (_e1206 > -300000000000000000000000000000000000000f));
                                            let _e1212 = select(_e1210, _e1199, (_e1199 > _e1210));
                                            let _e1214 = select(_e1212, _e1192, (_e1192 > _e1212));
                                            let _e1216 = select(_e1214, _e1185, (_e1185 > _e1214));
                                            let _e1218 = select(_e1216, _e1178, (_e1178 > _e1216));
                                            let _e1220 = select(_e1218, _e1171, (_e1171 > _e1218));
                                            let _e1222 = select(_e1220, _e1164, (_e1164 > _e1220));
                                            let _e1226 = select(300000000000000000000000000000000000000f, _e1206, (_e1206 < 300000000000000000000000000000000000000f));
                                            let _e1228 = select(_e1226, _e1199, (_e1199 < _e1226));
                                            let _e1230 = select(_e1228, _e1192, (_e1192 < _e1228));
                                            let _e1232 = select(_e1230, _e1185, (_e1185 < _e1230));
                                            let _e1234 = select(_e1232, _e1178, (_e1178 < _e1232));
                                            let _e1236 = select(_e1234, _e1171, (_e1171 < _e1234));
                                            let _e1238 = select(_e1236, _e1164, (_e1164 < _e1236));
                                            let _e1242 = uniform_struct_0_4_.f0_.x;
                                            let _e1247 = uniform_struct_0_4_.f1_.x;
                                            let _e1253 = uniform_struct_0_4_.f2_.x;
                                            let _e1259 = uniform_struct_0_4_.f3_.x;
                                            let _e1261 = ((_e1259 + (((_e479 * _e1242) + (_e481 * _e1247)) + (_e483 * _e1253))) / _e1009);
                                            let _e1265 = uniform_struct_0_4_.f0_.y;
                                            let _e1270 = uniform_struct_0_4_.f1_.y;
                                            let _e1276 = uniform_struct_0_4_.f2_.y;
                                            let _e1282 = uniform_struct_0_4_.f3_.y;
                                            let _e1284 = ((_e1282 + (((_e479 * _e1265) + (_e481 * _e1270)) + (_e483 * _e1276))) / _e1009);
                                            let _e1288 = uniform_struct_0_4_.f0_.z;
                                            let _e1293 = uniform_struct_0_4_.f1_.z;
                                            let _e1299 = uniform_struct_0_4_.f2_.z;
                                            let _e1305 = uniform_struct_0_4_.f3_.z;
                                            let _e1307 = ((_e1305 + (((_e479 * _e1288) + (_e481 * _e1293)) + (_e483 * _e1299))) / _e1009);
                                            let _e1309 = select(_e1238, _e1261, (_e1261 < _e1238));
                                            let _e1311 = select(_e1222, _e1261, (_e1261 > _e1222));
                                            let _e1313 = select(_e1157, _e1284, (_e1284 < _e1157));
                                            let _e1315 = select(_e1141, _e1284, (_e1284 > _e1141));
                                            let _e1317 = select(_e1076, _e1307, (_e1307 < _e1076));
                                            if select((_e1313 > _e1315), true, select((_e1309 > _e1311), true, (_e1317 < 0f))) {
                                                let _e1333 = atomicAdd((&atomic_storage_0_6_[((_e54 * 5u) + 1u)]), 1u);
                                                storage_0_7_[(_e1333 + (_e54 * _e25))] = _e53;
                                            } else {
                                                let _e1340 = uniform_struct_0_4_.f4_;
                                                let _e1341 = f32(_e1340);
                                                let _e1344 = uniform_struct_0_4_.f5_;
                                                let _e1345 = f32(_e1344);
                                                let _e1355 = (_e1341 + -1f);
                                                let _e1379 = (_e1345 + -1f);
                                                let _e1396 = uniform_struct_0_4_.f6_;
                                                let _e1399 = uniform_struct_0_4_.f4_;
                                                let _e1405 = uniform_struct_0_4_.f5_;
                                                offset_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                                level_u002e_sroa_u002e_0_u002e_0_ = 1u;
                                                first_x_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor((((_e1309 * 0.5f) + 0.5f) * _e1341)) + -1f), 0f, _e1355)) >> 1u);
                                                last_x_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor((((_e1311 * 0.5f) + 0.5f) * _e1341)) + 1f), 0f, _e1355)) >> 1u);
                                                first_y_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor(((0.5f - (_e1315 * 0.5f)) * _e1345)) + -1f), 0f, _e1379)) >> 1u);
                                                last_y_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor(((0.5f - (_e1313 * 0.5f)) * _e1345)) + 1f), 0f, _e1379)) >> 1u);
                                                step_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                                width_u002e_sroa_u002e_0_u002e_1_ = (_e1399 - (_e1399 >> 1u));
                                                height_u002e_sroa_u002e_0_u002e_1_ = (_e1405 - (_e1405 >> 1u));
                                                loop {
                                                    let _e1430 = offset_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1432 = level_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1434 = first_x_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1436 = last_x_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1438 = first_y_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1440 = last_y_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1442 = step_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1444 = width_u002e_sroa_u002e_0_u002e_1_;
                                                    let _e1446 = height_u002e_sroa_u002e_0_u002e_1_;
                                                    if select(false, (_e1432 < _e1396), (max((_e1440 - _e1438), (_e1436 - _e1434)) > 3u)) {
                                                        height_u002e_sroa_u002e_0_u002e_2_ = ((_e1446 >> 1u) + (_e1446 & 1u));
                                                        width_u002e_sroa_u002e_0_u002e_2_ = ((_e1444 >> 1u) + (_e1444 & 1u));
                                                        last_y_u002e_sroa_u002e_0_u002e_1_ = (_e1440 >> 1u);
                                                        first_y_u002e_sroa_u002e_0_u002e_2_ = (_e1438 >> 1u);
                                                        last_x_u002e_sroa_u002e_0_u002e_1_ = (_e1436 >> 1u);
                                                        first_x_u002e_sroa_u002e_0_u002e_1_ = (_e1434 >> 1u);
                                                        level_u002e_sroa_u002e_0_u002e_1_ = (_e1432 + 1u);
                                                        offset_u002e_sroa_u002e_0_u002e_1_ = (_e1430 + (_e1444 * _e1446));
                                                    } else {
                                                        height_u002e_sroa_u002e_0_u002e_2_ = _e1446;
                                                        width_u002e_sroa_u002e_0_u002e_2_ = _e1444;
                                                        last_y_u002e_sroa_u002e_0_u002e_1_ = _e1440;
                                                        first_y_u002e_sroa_u002e_0_u002e_2_ = _e1438;
                                                        last_x_u002e_sroa_u002e_0_u002e_1_ = _e1436;
                                                        first_x_u002e_sroa_u002e_0_u002e_1_ = _e1434;
                                                        level_u002e_sroa_u002e_0_u002e_1_ = _e1432;
                                                        offset_u002e_sroa_u002e_0_u002e_1_ = _e1430;
                                                    }
                                                    let _e1494 = height_u002e_sroa_u002e_0_u002e_2_;
                                                    let _e1496 = width_u002e_sroa_u002e_0_u002e_2_;
                                                    out_u002e_width_u002e_sroa_u002e_0_u002e_2_ = _e1496;
                                                    let _e1499 = last_y_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_ = _e1499;
                                                    let _e1502 = first_y_u002e_sroa_u002e_0_u002e_2_;
                                                    out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_ = _e1502;
                                                    let _e1505 = last_x_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_ = _e1505;
                                                    let _e1508 = first_x_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_ = _e1508;
                                                    let _e1511 = level_u002e_sroa_u002e_0_u002e_1_;
                                                    let _e1513 = offset_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_offset_u002e_sroa_u002e_0_u002e_1_ = _e1513;
                                                    let _e1516 = (_e1442 + 1u);
                                                    if (_e1516 == 16u) {
                                                        break;
                                                    } else {
                                                        offset_u002e_sroa_u002e_0_u002e_0_ = _e1513;
                                                        level_u002e_sroa_u002e_0_u002e_0_ = _e1511;
                                                        first_x_u002e_sroa_u002e_0_u002e_0_ = _e1508;
                                                        last_x_u002e_sroa_u002e_0_u002e_0_ = _e1505;
                                                        first_y_u002e_sroa_u002e_0_u002e_0_ = _e1502;
                                                        last_y_u002e_sroa_u002e_0_u002e_0_ = _e1499;
                                                        step_u002e_sroa_u002e_0_u002e_0_ = _e1516;
                                                        width_u002e_sroa_u002e_0_u002e_1_ = _e1496;
                                                        height_u002e_sroa_u002e_0_u002e_1_ = _e1494;
                                                        continue;
                                                    }
                                                }
                                                let _e1529 = out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_;
                                                let _e1531 = out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_;
                                                let _e1533 = out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_;
                                                let _e1535 = out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_;
                                                let _e1537 = out_u002e_width_u002e_sroa_u002e_0_u002e_2_;
                                                let _e1539 = out_u002e_offset_u002e_sroa_u002e_0_u002e_1_;
                                                if (_e1529 > _e1531) {
                                                    far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                                                } else {
                                                    far_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    first_y_u002e_sroa_u002e_0_u002e_1_ = _e1529;
                                                    loop {
                                                        let _e1550 = far_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e1552 = first_y_u002e_sroa_u002e_0_u002e_1_;
                                                        if (_e1533 > _e1535) {
                                                            far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e1550;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_1_ = _e1550;
                                                            tx_u002e_sroa_u002e_0_u002e_0_ = _e1533;
                                                            loop {
                                                                let _e1559 = far_u002e_sroa_u002e_0_u002e_1_;
                                                                let _e1561 = tx_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1562 = (((_e1552 * _e1537) + _e1539) + _e1561);
                                                                if (_e1562 < arrayLength((&storage_0_10_))) {
                                                                    let _e1566 = storage_0_10_[_e1562];
                                                                    depth_u002e_sroa_u002e_0_u002e_0_ = _e1566;
                                                                } else {
                                                                    depth_u002e_sroa_u002e_0_u002e_0_ = 300000000000000000000000000000000000000f;
                                                                }
                                                                let _e1571 = depth_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1573 = select(_e1559, _e1571, (_e1571 > _e1559));
                                                                out_u002e_depth_u002e_sroa_u002e_0_u002e_1_ = _e1573;
                                                                if (_e1561 == _e1535) {
                                                                    far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e1573;
                                                                    break;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_1_ = _e1573;
                                                                    tx_u002e_sroa_u002e_0_u002e_0_ = (_e1561 + 1u);
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                        let _e1586 = far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa;
                                                        out_u002e_far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e1586;
                                                        if (_e1552 == _e1531) {
                                                            far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1586;
                                                            break;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_0_ = _e1586;
                                                            first_y_u002e_sroa_u002e_0_u002e_1_ = (_e1552 + 1u);
                                                            continue;
                                                        }
                                                    }
                                                }
                                                let _e1597 = far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                                                if (_e1317 > _e1597) {
                                                    let _e1602 = atomicAdd((&atomic_storage_0_6_[_e7]), 1u);
                                                    if (_e1602 < _e4) {
                                                        let _e1605 = (_e1602 << 1u);
                                                        storage_0_9_[_e1605] = _e53;
                                                        storage_0_9_[(_e1605 | 1u)] = _e54;
                                                    } else {
                                                        let _e1619 = atomicAdd((&atomic_storage_0_6_[((_e54 * 5u) + 1u)]), 1u);
                                                        storage_0_7_[(_e1619 + (_e54 * _e25))] = _e53;
                                                    }
                                                } else {
                                                    let _e1631 = atomicAdd((&atomic_storage_0_6_[((_e54 * 5u) + 1u)]), 1u);
                                                    storage_0_7_[(_e1631 + (_e54 * _e25))] = _e53;
                                                }
                                            }
                                        } else {
                                            let _e1643 = atomicAdd((&atomic_storage_0_6_[((_e54 * 5u) + 1u)]), 1u);
                                            storage_0_7_[(_e1643 + (_e54 * _e25))] = _e53;
                                        }
                                    } else {
                                        let _e1655 = atomicAdd((&atomic_storage_0_6_[((_e54 * 5u) + 1u)]), 1u);
                                        storage_0_7_[(_e1655 + (_e54 * _e25))] = _e53;
                                    }
                                } else {
                                    let _e1667 = atomicAdd((&atomic_storage_0_6_[((_e54 * 5u) + 1u)]), 1u);
                                    storage_0_7_[(_e1667 + (_e54 * _e25))] = _e53;
                                }
                            } else {
                                let _e1679 = atomicAdd((&atomic_storage_0_6_[((_e54 * 5u) + 1u)]), 1u);
                                storage_0_7_[(_e1679 + (_e54 * _e25))] = _e53;
                            }
                        } else {
                            let _e1691 = atomicAdd((&atomic_storage_0_6_[((_e54 * 5u) + 1u)]), 1u);
                            storage_0_7_[(_e1691 + (_e54 * _e25))] = _e53;
                        }
                    } else {
                        let _e1703 = atomicAdd((&atomic_storage_0_6_[((_e54 * 5u) + 1u)]), 1u);
                        storage_0_7_[(_e1703 + (_e54 * _e25))] = _e53;
                    }
                } else {
                    let _e1715 = atomicAdd((&atomic_storage_0_6_[((_e54 * 5u) + 1u)]), 1u);
                    storage_0_7_[(_e1715 + (_e54 * _e25))] = _e53;
                }
            } else {
                let _e1727 = atomicAdd((&atomic_storage_0_6_[((_e54 * 5u) + 1u)]), 1u);
                storage_0_7_[(_e1727 + (_e54 * _e25))] = _e53;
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
