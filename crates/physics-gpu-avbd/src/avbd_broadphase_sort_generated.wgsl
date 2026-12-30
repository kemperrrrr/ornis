struct UniformStruct3_ {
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
var<uniform> uniform_struct_0_0_: UniformStruct3_;
@group(0) @binding(4)
var<storage, read_write> storage_0_4_: array<u32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_bp_sort(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    let _e4 = uniform_struct_0_0_.f6_;
    let _e7 = uniform_struct_0_0_.f7_;
    let _e9 = (_e7 >> 8u);
    let _e15 = (_e9 & 31u);
    let _e17 = (1u << _e15);
    if (global_invocation_id.x < (_e4 >> 1u)) {
    } else {
        return;
    }
    let _e30 = (((_e17 + 4294967295u) & global_invocation_id.x) | ((global_invocation_id.x >> _e15) << ((_e9 + 1u) & 31u)));
    if (_e30 < _e4) {
    } else {
        return;
    }
    let _e34 = (_e30 << 1u);
    let _e36 = ((_e30 ^ _e17) << 1u);
    let _e39 = storage_0_4_[_e34];
    let _e42 = storage_0_4_[_e36];
    if select((_e39 < _e42), (_e39 > _e42), ((_e30 & (1u << (_e7 & 31u))) == 0u)) {
    } else {
        return;
    }
    let _e50 = (_e34 | 1u);
    let _e53 = storage_0_4_[_e50];
    let _e55 = (_e36 | 1u);
    let _e58 = storage_0_4_[_e55];
    storage_0_4_[_e34] = _e42;
    storage_0_4_[_e50] = _e58;
    storage_0_4_[_e36] = _e39;
    storage_0_4_[_e55] = _e53;
    return;
}
