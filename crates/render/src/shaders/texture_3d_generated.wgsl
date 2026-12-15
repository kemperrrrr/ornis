@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<f32>;
@group(0) @binding(0)
var tex_0_0_: texture_3d<f32>;
@group(0) @binding(1)
var sampler_0_1_: sampler;

@compute @workgroup_size(4, 1, 1)
fn cs_main_texture_3d(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    if (global_invocation_id.x < arrayLength((&storage_0_2_))) {
    } else {
        return;
    }
    let _e12 = textureSampleLevel(tex_0_0_, sampler_0_1_, vec3<f32>(0.5f, 0.5f, 0.5f), 0f);
    let _e21 = textureLoad(tex_0_0_, vec3<i32>(bitcast<i32>(global_invocation_id.x), bitcast<i32>(0u), bitcast<i32>(0u)), 0i);
    let _e23 = textureDimensions(tex_0_0_);
    storage_0_2_[global_invocation_id.x] = ((((_e12.x + _e21.x) + f32(bitcast<i32>(_e23.x))) + f32(bitcast<i32>(_e23.y))) + f32(bitcast<i32>(_e23.z)));
    return;
}
