struct UniformStruct0_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
    f4_: u32,
    f5_: u32,
    f6_: u32,
    f7_: u32,
}

struct UniformStruct2_ {
    f0_: f32,
    f1_: f32,
    f2_: f32,
    f3_: f32,
}

@group(0) @binding(4)
var<uniform> uniform_struct_0_4_: UniformStruct0_;
@group(0) @binding(5)
var<uniform> uniform_struct_0_5_: UniformStruct2_;
@group(0) @binding(0)
var<storage> storage_0_0_: array<f32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<f32>;
@group(0) @binding(3)
var<storage, read_write> storage_0_3_: array<f32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_dual(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var _45_u002e_sink: f32;
    var next_pen_u002e_sroa_u002e_0_u002e_1_u002e_sink: f32;
    var u002e_sink: f32;

    let _e5 = uniform_struct_0_4_.f0_;
    if (global_invocation_id.x < _e5) {
    } else {
        return;
    }
    let _e9 = uniform_struct_0_5_.f0_;
    let _e12 = uniform_struct_0_5_.f1_;
    let _e15 = uniform_struct_0_5_.f2_;
    let _e18 = uniform_struct_0_5_.f3_;
    let _e20 = (global_invocation_id.x << 1u);
    let _e23 = storage_0_0_[_e20];
    let _e25 = (_e20 | 1u);
    let _e28 = storage_0_0_[_e25];
    let _e31 = storage_0_1_[global_invocation_id.x];
    let _e35 = select(_e31, -(_e31), (_e31 < 0f));
    if (_e35 < _e12) {
        _45_u002e_sink = _e23;
        next_pen_u002e_sroa_u002e_0_u002e_1_u002e_sink = _e28;
        u002e_sink = 0f;
    } else {
        let _e42 = (_e28 + (_e9 * _e35));
        let _e44 = select(_e42, _e15, (_e42 < _e15));
        _45_u002e_sink = (_e23 + (_e28 * _e31));
        next_pen_u002e_sroa_u002e_0_u002e_1_u002e_sink = select(_e44, _e18, (_e44 > _e18));
        u002e_sink = 1f;
    }
    let _e54 = _45_u002e_sink;
    let _e56 = next_pen_u002e_sroa_u002e_0_u002e_1_u002e_sink;
    let _e58 = u002e_sink;
    storage_0_2_[_e20] = _e54;
    storage_0_2_[_e25] = _e56;
    storage_0_3_[global_invocation_id.x] = _e58;
    return;
}
