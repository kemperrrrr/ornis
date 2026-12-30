struct UniformStruct3_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
    f4_: u32,
    f5_: u32,
    f6_: u32,
    f7_: u32,
    f8_: u32,
    f9_: u32,
    f10_: u32,
    f11_: u32,
    f12_: u32,
    f13_: u32,
    f14_: u32,
    f15_: u32,
}

@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct3_;
@group(0) @binding(1)
var<storage, read_write> storage_0_1_: array<u32>;
@group(0) @binding(7)
var<storage, read_write> storage_0_7_: array<u32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_bp_clear(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    let _e4 = uniform_struct_0_0_.f6_;
    if (global_invocation_id.x < 16u) {
        storage_0_1_[global_invocation_id.x] = 0u;
    } else {
        let _e11 = (global_invocation_id.x + 4294967280u);
        if (_e11 < _e4) {
        } else {
            return;
        }
        storage_0_7_[_e11] = 0u;
    }
    return;
}
