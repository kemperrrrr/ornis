struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: vec4<f32>,
    f5_: vec4<f32>,
    f6_: u32,
    f7_: vec4<f32>,
    f8_: vec4<f32>,
}

var<workgroup> workgroup_atomics: array<atomic<u32>, 256>;
@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
var<workgroup> workgroup_scratch: array<u32, 256>;
@group(0) @binding(3)
var<storage, read_write> atomic_storage_0_3_: array<atomic<u32>>;
@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<u32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main(@builtin(global_invocation_id) global_invocation_id: vec3<u32>, @builtin(local_invocation_index) local_invocation_index: u32) {
    var kept_u002e_sroa_u002e_0_u002e_0_: u32;
    var rank_u002e_sroa_u002e_0_u002e_0_: u32;

    let _e4 = (local_invocation_index == 0u);
    if _e4 {
        atomicStore((&workgroup_atomics[0u]), 0u);
    }
    workgroupBarrier();
    let _e11 = uniform_struct_0_0_.f6_;
    let _e18 = ((global_invocation_id.x < _e11) & (global_invocation_id.x < (arrayLength((&storage_0_1_)) >> 2u)));
    let _e21 = select(0u, 1u, _e18);
    let _e25 = select(0u, (global_invocation_id.x << 2u), _e18);
    let _e28 = storage_0_1_[_e25];
    let _e33 = storage_0_1_[(_e25 | 1u)];
    let _e38 = storage_0_1_[(_e25 | 2u)];
    let _e43 = storage_0_1_[(_e25 | 3u)];
    let _e46 = uniform_struct_0_0_.f0_;
    let _e52 = uniform_struct_0_0_.f1_;
    let _e58 = uniform_struct_0_0_.f2_;
    let _e64 = uniform_struct_0_0_.f3_;
    let _e70 = uniform_struct_0_0_.f4_;
    let _e76 = uniform_struct_0_0_.f5_;
    let _e83 = uniform_struct_0_0_.f7_.x;
    let _e87 = uniform_struct_0_0_.f7_.y;
    let _e91 = uniform_struct_0_0_.f7_.z;
    let _e95 = uniform_struct_0_0_.f8_.x;
    let _e99 = uniform_struct_0_0_.f8_.y;
    if !((_e43 >= 0f)) {
        kept_u002e_sroa_u002e_0_u002e_0_ = _e21;
    } else {
        let _e104 = (_e43 * _e99);
        let _e105 = (_e43 + _e95);
        let _e106 = (_e28 - _e83);
        let _e108 = (_e33 - _e87);
        let _e111 = (_e38 - _e91);
        let _e113 = (((_e106 * _e106) + (_e108 * _e108)) + (_e111 * _e111));
        let _e114 = -(_e43);
        kept_u002e_sroa_u002e_0_u002e_0_ = select(_e21, 0u, ((((((dot(vec4<f32>(_e28, _e33, _e38, 1f), _e46) < _e114) | (dot(vec4<f32>(_e28, _e33, _e38, 1f), _e52) < _e114)) | (dot(vec4<f32>(_e28, _e33, _e38, 1f), _e58) < _e114)) | (((dot(vec4<f32>(_e28, _e33, _e38, 1f), _e64) < _e114) | (dot(vec4<f32>(_e28, _e33, _e38, 1f), _e70) < _e114)) | (dot(vec4<f32>(_e28, _e33, _e38, 1f), _e76) < _e114))) | ((_e95 > 0f) & (_e113 > (_e105 * _e105)))) | ((_e99 > 0f) & (_e113 > (_e104 * _e104)))));
    }
    let _e142 = kept_u002e_sroa_u002e_0_u002e_0_;
    if (_e142 == 0u) {
        rank_u002e_sroa_u002e_0_u002e_0_ = 4294967295u;
    } else {
        let _e151 = atomicAdd((&workgroup_atomics[0u]), 1u);
        rank_u002e_sroa_u002e_0_u002e_0_ = _e151;
    }
    let _e154 = rank_u002e_sroa_u002e_0_u002e_0_;
    let _e156 = (local_invocation_index + 1u);
    workgroup_scratch[_e156] = _e154;
    workgroupBarrier();
    if _e4 {
        let _e162 = atomicLoad((&workgroup_atomics[0u]));
        let _e166 = atomicAdd((&atomic_storage_0_3_[1u]), _e162);
        workgroup_scratch[0u] = _e166;
    }
    workgroupBarrier();
    let _e172 = workgroup_scratch[_e156];
    if (_e172 == 4294967295u) {
        return;
    }
    let _e178 = workgroup_scratch[0u];
    let _e179 = (_e178 + _e172);
    if (_e179 < arrayLength((&storage_0_2_))) {
    } else {
        return;
    }
    storage_0_2_[_e179] = global_invocation_id.x;
    return;
}
