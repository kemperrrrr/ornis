@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<f32>;
@group(0) @binding(0)
var tex_0_0_: texture_3d<f32>;
@group(0) @binding(1)
var sampler_0_1_: sampler;

@compute @workgroup_size(8, 1, 1)
fn cs_main_texture_3d(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    let _e3 = (global_invocation_id.x * 6u);
    if ((_e3 + 6u) > arrayLength((&storage_0_2_))) {
        return;
    }
    let _e10 = textureDimensions(tex_0_0_);
    if (_e10.x == 0u) {
        return;
    } else {
        let _e16 = (global_invocation_id.x / _e10.x);
        if (_e10.y == 0u) {
            return;
        } else {
            let _e22 = (_e10.y * _e10.x);
            if (_e22 == 0u) {
                return;
            } else {
                if (_e10.z == 0u) {
                    return;
                } else {
                    let _e36 = textureSampleLevel(tex_0_0_, sampler_0_1_, vec3<f32>(0.5f, 0.5f, 0.5f), 0f);
                    let _e43 = textureSampleLevel(tex_0_0_, sampler_0_1_, vec3<f32>(1.5f, 1.5f, 1.5f), 0f);
                    let _e50 = textureLoad(tex_0_0_, vec3<i32>(bitcast<i32>((global_invocation_id.x - (_e16 * _e10.x))), bitcast<i32>((_e16 % _e10.y)), bitcast<i32>(((global_invocation_id.x / _e22) % _e10.z))), 0i);
                    storage_0_2_[_e3] = _e36.x;
                    storage_0_2_[(_e3 | 1u)] = _e50.x;
                    storage_0_2_[(_e3 + 2u)] = f32(_e10.x);
                    storage_0_2_[(_e3 + 3u)] = f32(_e10.y);
                    storage_0_2_[(_e3 + 4u)] = f32(_e10.z);
                    storage_0_2_[(_e3 + 5u)] = _e43.x;
                    return;
                }
            }
        }
    }
}
