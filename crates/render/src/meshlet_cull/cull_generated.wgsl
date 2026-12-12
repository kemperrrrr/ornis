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
@group(0) @binding(4)
var<storage> storage_0_4_: array<u32>;
@group(0) @binding(7)
var<storage, read_write> storage_0_7_: array<u32>;
@group(0) @binding(8)
var<storage, read_write> storage_0_8_: array<u32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var triangle_u002e_sroa_u002e_0_u002e_0_: u32;

    let _e4 = uniform_struct_0_0_.f7_;
    let _e7 = uniform_struct_0_0_.f8_;
    let _e10 = uniform_struct_0_0_.f9_;
    let _e13 = uniform_struct_0_0_.f10_;
    let _e16 = uniform_struct_0_0_.f11_;
    let _e19 = uniform_struct_0_0_.f12_;
    let _e22 = uniform_struct_0_0_.f13_;
    let _e26 = uniform_struct_0_0_.f14_;
    let _e30 = uniform_struct_0_0_.f6_.x;
    let _e34 = uniform_struct_0_0_.f6_.y;
    let _e38 = uniform_struct_0_0_.f6_.z;
    if (global_invocation_id.y < _e16) {
    } else {
        return;
    }
    let _e43 = storage_0_3_[_e7];
    if ((global_invocation_id.x >= _e10) | (global_invocation_id.x >= _e43)) {
        return;
    }
    let _e50 = storage_0_2_[(_e4 + global_invocation_id.x)];
    let _e51 = (global_invocation_id.y + _e13);
    let _e53 = (_e50 * 52u);
    let _e56 = storage_0_1_[_e53];
    let _e61 = storage_0_1_[(_e53 | 1u)];
    let _e66 = storage_0_1_[(_e53 | 2u)];
    let _e71 = storage_0_1_[(_e53 + 4u)];
    let _e76 = storage_0_1_[(_e53 + 5u)];
    let _e81 = storage_0_1_[(_e53 + 6u)];
    let _e86 = storage_0_1_[(_e53 + 8u)];
    let _e91 = storage_0_1_[(_e53 + 9u)];
    let _e96 = storage_0_1_[(_e53 + 10u)];
    let _e101 = storage_0_1_[(_e53 + 12u)];
    let _e106 = storage_0_1_[(_e53 + 13u)];
    let _e111 = storage_0_1_[(_e53 + 14u)];
    let _e113 = (_e51 << 3u);
    let _e116 = storage_0_5_[_e113];
    let _e121 = storage_0_5_[(_e113 | 1u)];
    let _e126 = storage_0_5_[(_e113 | 2u)];
    let _e131 = storage_0_5_[(_e113 | 3u)];
    let _e136 = storage_0_5_[(_e113 | 4u)];
    let _e141 = storage_0_5_[(_e113 | 5u)];
    let _e146 = storage_0_5_[(_e113 | 6u)];
    let _e151 = storage_0_5_[(_e113 | 7u)];
    let _e152 = (_e56 * _e116);
    let _e153 = (_e71 * _e121);
    let _e154 = (_e86 * _e126);
    let _e157 = (_e101 + ((_e152 + _e153) + _e154));
    let _e165 = (_e61 * _e116);
    let _e166 = (_e76 * _e121);
    let _e167 = (_e91 * _e126);
    let _e170 = (_e106 + ((_e165 + _e166) + _e167));
    let _e178 = (_e66 * _e116);
    let _e179 = (_e81 * _e121);
    let _e180 = (_e96 * _e126);
    let _e183 = (_e111 + ((_e178 + _e179) + _e180));
    let _e195 = (((_e56 * _e56) + (_e61 * _e61)) + (_e66 * _e66));
    let _e200 = (((_e71 * _e71) + (_e76 * _e76)) + (_e81 * _e81));
    let _e202 = select(_e195, _e200, (_e200 > _e195));
    let _e207 = (((_e86 * _e86) + (_e91 * _e91)) + (_e96 * _e96));
    let _e211 = (_e131 * sqrt(select(_e202, _e207, (_e207 > _e202))));
    let _e219 = (((((((abs(_e152) + abs(_e153)) + abs(_e154)) + abs(_e101)) + (((abs(_e165) + abs(_e166)) + abs(_e167)) + abs(_e106))) + (((abs(_e178) + abs(_e179)) + abs(_e180)) + abs(_e111))) * 0.0000009536743f) + (_e211 + (_e211 * 0.00390625f)));
    let _e222 = uniform_struct_0_0_.f0_;
    let _e229 = uniform_struct_0_0_.f0_.w;
    let _e234 = ((abs(_e229) * 0.0000009536743f) + (dot(vec4<f32>(_e157, _e170, _e183, 1f), _e222) + _e219));
    let _e237 = uniform_struct_0_0_.f1_;
    let _e244 = uniform_struct_0_0_.f1_.w;
    let _e249 = ((dot(vec4<f32>(_e157, _e170, _e183, 1f), _e237) + _e219) + (abs(_e244) * 0.0000009536743f));
    let _e252 = uniform_struct_0_0_.f2_;
    let _e259 = uniform_struct_0_0_.f2_.w;
    let _e264 = ((_e219 + dot(vec4<f32>(_e157, _e170, _e183, 1f), _e252)) + (abs(_e259) * 0.0000009536743f));
    let _e267 = uniform_struct_0_0_.f3_;
    let _e274 = uniform_struct_0_0_.f3_.w;
    let _e279 = ((_e219 + dot(vec4<f32>(_e157, _e170, _e183, 1f), _e267)) + (abs(_e274) * 0.0000009536743f));
    let _e282 = uniform_struct_0_0_.f4_;
    let _e289 = uniform_struct_0_0_.f4_.w;
    let _e294 = ((_e219 + dot(vec4<f32>(_e157, _e170, _e183, 1f), _e282)) + (abs(_e289) * 0.0000009536743f));
    let _e297 = uniform_struct_0_0_.f5_;
    let _e304 = uniform_struct_0_0_.f5_.w;
    let _e309 = ((_e219 + dot(vec4<f32>(_e157, _e170, _e183, 1f), _e297)) + (abs(_e304) * 0.0000009536743f));
    let _e311 = select(_e234, _e249, (_e249 < _e234));
    let _e313 = select(_e264, _e279, (_e279 < _e264));
    let _e315 = select(_e311, _e313, (_e313 < _e311));
    let _e317 = select(_e294, _e309, (_e309 < _e294));
    if (select(_e315, _e317, (_e317 < _e315)) < 0f) {
        return;
    }
    let _e322 = (_e30 - _e101);
    let _e323 = (_e34 - _e106);
    let _e324 = (_e38 - _e111);
    let _e327 = ((_e76 * _e96) - (_e81 * _e91));
    let _e330 = ((_e81 * _e86) - (_e71 * _e96));
    let _e333 = ((_e71 * _e91) - (_e76 * _e86));
    let _e356 = ((_e66 * _e333) + ((_e56 * _e327) + (_e61 * _e330)));
    let _e361 = select(0f, 1f, (_e356 > 0f));
    let _e366 = (_e361 / select(_e356, 0.000000000000000000000000000000000000011754944f, (_e356 < 0.000000000000000000000000000000000000011754944f)));
    let _e373 = (_e116 - ((((_e327 * _e322) + (_e330 * _e323)) + (_e333 * _e324)) * _e366));
    let _e380 = (_e121 - ((((((_e66 * _e91) - (_e61 * _e96)) * _e322) + (((_e56 * _e96) - (_e66 * _e86)) * _e323)) + (((_e61 * _e86) - (_e56 * _e91)) * _e324)) * _e366));
    let _e387 = (_e126 - ((((((_e61 * _e81) - (_e66 * _e76)) * _e322) + (((_e66 * _e71) - (_e56 * _e81)) * _e323)) + (((_e56 * _e76) - (_e61 * _e71)) * _e324)) * _e366));
    let _e393 = sqrt(((_e387 * _e387) + ((_e373 * _e373) + (_e380 * _e380))));
    let _e405 = ((((_e387 * _e146) + ((_e136 * _e373) + (_e141 * _e380))) - (_e131 + (_e151 * _e393))) - ((_e131 + _e393) * 0.0078125f));
    let _e406 = (_e361 * _e405);
    if ((select(_e406, _e405, (_e405 < _e406)) * f32(_e22)) > 0f) {
        return;
    }
    let _e416 = atomicAdd((&atomic_storage_0_6_[5u]), 1u);
    if (_e416 < _e19) {
    } else {
        return;
    }
    let _e419 = (_e51 << 2u);
    let _e424 = storage_0_4_[(_e419 | 2u)];
    let _e429 = storage_0_4_[(_e419 | 3u)];
    let _e435 = atomicAdd((&atomic_storage_0_6_[0u]), (_e429 * 3u));
    let _e437 = (_e416 << 1u);
    storage_0_7_[_e437] = _e50;
    storage_0_7_[(_e437 | 1u)] = _e51;
    let _e446 = (_e416 << 6u);
    if (_e429 == 0u) {
        return;
    } else {
        triangle_u002e_sroa_u002e_0_u002e_0_ = 0u;
    }
    loop {
        let _e452 = triangle_u002e_sroa_u002e_0_u002e_0_;
        let _e456 = storage_0_4_[(_e452 + _e424)];
        let _e459 = ((_e435 + _e26) + (_e452 * 3u));
        storage_0_7_[_e459] = ((_e456 & 255u) + _e446);
        storage_0_7_[(_e459 + 1u)] = (((_e456 >> 8u) & 255u) + _e446);
        storage_0_7_[(_e459 + 2u)] = (((_e456 >> 16u) & 255u) + _e446);
        let _e484 = (_e452 + 1u);
        if (_e484 == _e429) {
            break;
        } else {
            triangle_u002e_sroa_u002e_0_u002e_0_ = _e484;
            continue;
        }
    }
    return;
}

@compute @workgroup_size(1, 1, 1)
fn cs_main_meshlet_args(@builtin(global_invocation_id) global_invocation_id_1: vec3<u32>) {
    let _e4 = uniform_struct_0_0_.f8_;
    let _e7 = uniform_struct_0_0_.f9_;
    let _e10 = uniform_struct_0_0_.f11_;
    let _e13 = uniform_struct_0_0_.f15_;
    let _e16 = uniform_struct_0_0_.f16_;
    let _e19 = storage_0_3_[_e4];
    let _e20 = min(_e19, _e7);
    let _e33 = (_e13 * 3u);
    storage_0_8_[_e33] = min(((_e20 >> 6u) + select(0u, 1u, ((_e20 & 63u) != 0u))), _e16);
    storage_0_8_[(_e33 + 1u)] = _e10;
    storage_0_8_[(_e33 + 2u)] = 1u;
    return;
}
