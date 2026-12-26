struct UniformStruct1_ {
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
var<uniform> uniform_struct_0_0_: UniformStruct1_;
@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<f32>;
@group(0) @binding(1)
var tex_0_1_: texture_depth_2d;

@compute @workgroup_size(8, 8, 1)
fn cs_main_pyramid(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var far_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e6 = uniform_struct_0_0_.f4_;
    if (global_invocation_id.x < _e6) {
    } else {
        return;
    }
    let _e10 = uniform_struct_0_0_.f5_;
    if (global_invocation_id.y < _e10) {
    } else {
        return;
    }
    let _e14 = uniform_struct_0_0_.f1_;
    let _e16 = (global_invocation_id.x << 1u);
    let _e18 = (global_invocation_id.y << 1u);
    let _e20 = (_e16 | 1u);
    let _e22 = select(_e16, _e20, (_e20 < _e14));
    let _e25 = uniform_struct_0_0_.f2_;
    let _e27 = (_e18 | 1u);
    let _e29 = select(_e18, _e27, (_e27 < _e25));
    let _e32 = uniform_struct_0_0_.f7_;
    let _e34 = (_e32 == 0u);
    let _e37 = uniform_struct_0_0_.f6_;
    if (_e37 == 0u) {
        let _e42 = uniform_struct_0_0_.f0_;
        let _e44 = (_e42 + (_e14 * _e18));
        let _e47 = uniform_struct_0_0_.f0_;
        let _e49 = (_e47 + (_e29 * _e14));
        let _e53 = storage_0_2_[(_e44 + _e16)];
        let _e57 = storage_0_2_[(_e44 + _e22)];
        let _e62 = select(select(_e53, _e57, (_e57 < _e53)), select(_e53, _e57, (_e57 > _e53)), _e34);
        let _e66 = storage_0_2_[(_e49 + _e16)];
        let _e70 = storage_0_2_[(_e49 + _e22)];
        let _e75 = select(select(_e66, _e70, (_e70 < _e66)), select(_e66, _e70, (_e70 > _e66)), _e34);
        far_u002e_sroa_u002e_0_u002e_0_ = select(select(_e62, _e75, (_e75 < _e62)), select(_e62, _e75, (_e75 > _e62)), _e34);
    } else {
        let _e87 = textureLoad(tex_0_1_, vec2<i32>(bitcast<i32>(_e16), bitcast<i32>(_e18)), 0i);
        let _e92 = textureLoad(tex_0_1_, vec2<i32>(bitcast<i32>(_e22), bitcast<i32>(_e18)), 0i);
        let _e97 = select(select(_e87, _e92, (_e92 < _e87)), select(_e87, _e92, (_e92 > _e87)), _e34);
        let _e102 = textureLoad(tex_0_1_, vec2<i32>(bitcast<i32>(_e16), bitcast<i32>(_e29)), 0i);
        let _e107 = textureLoad(tex_0_1_, vec2<i32>(bitcast<i32>(_e22), bitcast<i32>(_e29)), 0i);
        let _e112 = select(select(_e102, _e107, (_e107 < _e102)), select(_e102, _e107, (_e107 > _e102)), _e34);
        far_u002e_sroa_u002e_0_u002e_0_ = select(select(_e97, _e112, (_e112 < _e97)), select(_e97, _e112, (_e112 > _e97)), _e34);
    }
    let _e120 = far_u002e_sroa_u002e_0_u002e_0_;
    let _e123 = uniform_struct_0_0_.f3_;
    storage_0_2_[(((_e6 * global_invocation_id.y) + global_invocation_id.x) + _e123)] = _e120;
    return;
}
