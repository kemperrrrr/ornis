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
