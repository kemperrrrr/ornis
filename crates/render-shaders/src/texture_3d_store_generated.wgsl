@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<f32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(0)
var tex_0_0_: texture_storage_3d<rgba16float,write>;

@compute @workgroup_size(8, 1, 1)
fn cs_main_texture_3d_store(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    let _e3 = (global_invocation_id.x << 2u);
    if ((_e3 + 4u) > arrayLength((&storage_0_2_))) {
        return;
    }
    let _e12 = storage_0_1_[0u];
    let _e13 = u32(_e12);
    let _e17 = storage_0_1_[1u];
    let _e18 = u32(_e17);
    let _e22 = storage_0_1_[2u];
    let _e23 = u32(_e22);
    if (((_e13 == 0u) | (_e18 == 0u)) | (_e23 == 0u)) {
        return;
    }
    let _e32 = (global_invocation_id.x / _e13);
    let _e34 = (global_invocation_id.x - (_e32 * _e13));
    let _e35 = (_e32 % _e18);
    let _e36 = (_e18 * _e13);
    if (_e36 == 0u) {
        return;
    } else {
        let _e39 = (global_invocation_id.x / _e36);
        if (_e39 < _e23) {
        } else {
            return;
        }
        let _e43 = (f32(_e34) * 0.0625f);
        let _e46 = (f32(_e35) * 0.0625f);
        let _e49 = (f32(_e39) * 0.0625f);
        textureStore(tex_0_0_, vec3<i32>(bitcast<i32>(_e34), bitcast<i32>(_e35), bitcast<i32>(_e39)), vec4<f32>(_e43, _e46, _e49, 1f));
        storage_0_2_[_e3] = _e43;
        storage_0_2_[(_e3 | 1u)] = _e46;
        storage_0_2_[(_e3 | 2u)] = _e49;
        storage_0_2_[(_e3 | 3u)] = 1f;
        return;
    }
}
