@group(0) @binding(1)
var tex_0_1_: texture_2d<f32>;
@group(0) @binding(2)
var sampler_0_2_: sampler;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) in1_: vec4<f32>) -> @location(0) vec4<f32> {
    var fragment_out: vec4<f32>;

    let _e8 = textureSample(tex_0_1_, sampler_0_2_, vec2<f32>(uv.x, uv.y));
    fragment_out = vec4<f32>((_e8.x * in1_.x), (_e8.y * in1_.y), (_e8.z * in1_.z), (_e8.w * in1_.w));
    let _e24 = fragment_out;
    return _e24;
}
