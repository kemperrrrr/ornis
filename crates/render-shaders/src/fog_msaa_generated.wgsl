struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: vec4<f32>,
    f5_: vec4<f32>,
    f6_: vec4<f32>,
    f7_: vec4<f32>,
    f8_: vec4<f32>,
    f9_: vec4<f32>,
    f10_: vec4<f32>,
    f11_: vec4<f32>,
    f12_: vec4<f32>,
}

struct UniformStruct1_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
}

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) o0_: vec2<f32>,
}

@group(0) @binding(2)
var tex_0_2_: texture_depth_multisampled_2d;
@group(0) @binding(3)
var<uniform> uniform_struct_0_3_: UniformStruct0_;
@group(0) @binding(4)
var<uniform> uniform_struct_0_4_: UniformStruct1_;
@group(0) @binding(0)
var tex_0_0_: texture_2d<f32>;
@group(0) @binding(1)
var sampler_0_1_: sampler;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var fog_b_u002e_sroa_u002e_0_u002e_0_: f32;
    var fog_g_u002e_sroa_u002e_0_u002e_0_: f32;
    var fog_r_u002e_sroa_u002e_0_u002e_0_: f32;
    var fragment_out: vec4<f32>;
    var line_avg_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e5 = textureDimensions(tex_0_2_);
    let _e20 = textureLoad(tex_0_2_, vec2<i32>(bitcast<i32>(u32((uv.x * f32(bitcast<i32>(_e5.x))))), bitcast<i32>(u32((uv.y * f32(bitcast<i32>(_e5.y)))))), 0u);
    let _e24 = uniform_struct_0_3_.f8_.w;
    let _e31 = select(_e20, 0.0001f, ((_e20 <= 0f) & (_e24 < 0.5f)));
    let _e35 = ((uv.x * 2f) + -1f);
    let _e39 = (1f - (uv.y * 2f));
    let _e43 = uniform_struct_0_3_.f4_.w;
    let _e48 = uniform_struct_0_3_.f5_.w;
    let _e54 = uniform_struct_0_3_.f6_.w;
    let _e60 = uniform_struct_0_3_.f7_.w;
    let _e61 = (_e60 + (((_e35 * _e43) + (_e39 * _e48)) + (_e54 * _e31)));
    let _e65 = uniform_struct_0_3_.f4_.x;
    let _e70 = uniform_struct_0_3_.f5_.x;
    let _e76 = uniform_struct_0_3_.f6_.x;
    let _e82 = uniform_struct_0_3_.f7_.x;
    let _e88 = uniform_struct_0_3_.f4_.y;
    let _e93 = uniform_struct_0_3_.f5_.y;
    let _e99 = uniform_struct_0_3_.f6_.y;
    let _e105 = uniform_struct_0_3_.f7_.y;
    let _e107 = ((_e105 + (((_e35 * _e88) + (_e39 * _e93)) + (_e31 * _e99))) / _e61);
    let _e111 = uniform_struct_0_3_.f4_.z;
    let _e116 = uniform_struct_0_3_.f5_.z;
    let _e122 = uniform_struct_0_3_.f6_.z;
    let _e128 = uniform_struct_0_3_.f7_.z;
    let _e134 = uniform_struct_0_3_.f8_.x;
    let _e138 = uniform_struct_0_3_.f8_.y;
    let _e142 = uniform_struct_0_3_.f8_.z;
    let _e143 = (((_e82 + (((_e35 * _e65) + (_e39 * _e70)) + (_e31 * _e76))) / _e61) - _e134);
    let _e144 = (_e107 - _e138);
    let _e145 = (((_e128 + (((_e35 * _e111) + (_e39 * _e116)) + (_e31 * _e122))) / _e61) - _e142);
    let _e147 = length(vec3<f32>(_e143, _e144, _e145));
    let _e151 = uniform_struct_0_4_.f0_.w;
    let _e155 = uniform_struct_0_4_.f1_.x;
    let _e159 = uniform_struct_0_4_.f1_.y;
    if !((_e155 <= 0f)) {
        let _e163 = -(_e155);
        let _e165 = ((_e138 - _e159) * _e163);
        let _e167 = ((_e107 - _e159) * _e163);
        let _e169 = !((_e165 >= _e167));
        let _e172 = select((_e165 - _e167), (_e167 - _e165), _e169);
        if (_e172 < 0.0001f) {
            line_avg_u002e_sroa_u002e_0_u002e_0_ = ((1f - (_e172 * 0.5f)) + ((_e172 * _e172) * 0.16666667f));
        } else {
            line_avg_u002e_sroa_u002e_0_u002e_0_ = ((1f - exp((0f - _e172))) / _e172);
        }
        let _e196 = line_avg_u002e_sroa_u002e_0_u002e_0_;
        _0_u002e_sroa_u002e_0_u002e_0_ = clamp((_e196 * ((_e147 * _e151) * exp(clamp(select(_e165, _e167, _e169), -80f, 80f)))), 0f, 80f);
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_ = (_e147 * _e151);
    }
    let _e208 = _0_u002e_sroa_u002e_0_u002e_0_;
    let _e211 = exp((0f - _e208));
    let _e215 = uniform_struct_0_4_.f0_.x;
    let _e219 = uniform_struct_0_4_.f0_.y;
    let _e223 = uniform_struct_0_4_.f0_.z;
    let _e227 = uniform_struct_0_4_.f1_.z;
    if ((_e147 > 0.00001f) & (_e227 > 0f)) {
    } else {
        fog_g_u002e_sroa_u002e_0_u002e_0_ = _e219;
        fog_r_u002e_sroa_u002e_0_u002e_0_ = _e215;
        fog_b_u002e_sroa_u002e_0_u002e_0_ = _e223;
        let _e237 = fog_g_u002e_sroa_u002e_0_u002e_0_;
        let _e239 = fog_r_u002e_sroa_u002e_0_u002e_0_;
        let _e241 = fog_b_u002e_sroa_u002e_0_u002e_0_;
        let _e243 = (1f - _e211);
        let _e248 = textureSampleLevel(tex_0_0_, sampler_0_1_, vec2<f32>(uv.x, uv.y), 0f);
        let _e256 = (_e248.x + (_e243 * (_e239 - _e248.x)));
        let _e272 = (_e248.y + (_e243 * (_e237 - _e248.y)));
        let _e288 = (_e248.z + (_e243 * (_e241 - _e248.z)));
        fragment_out = vec4<f32>(((_e256 * ((_e256 * 2.51f) + 0.03f)) / ((_e256 * ((_e256 * 2.43f) + 0.59f)) + 0.14f)), ((_e272 * ((_e272 * 2.51f) + 0.03f)) / ((_e272 * ((_e272 * 2.43f) + 0.59f)) + 0.14f)), ((_e288 * ((_e288 * 2.51f) + 0.03f)) / ((_e288 * ((_e288 * 2.43f) + 0.59f)) + 0.14f)), 1f);
        let _e306 = fragment_out;
        return _e306;
    }
    let _e308 = (1f / _e147);
    let _e312 = uniform_struct_0_4_.f2_.x;
    let _e316 = uniform_struct_0_4_.f2_.y;
    let _e320 = uniform_struct_0_4_.f2_.z;
    let _e330 = uniform_struct_0_4_.f1_.w;
    let _e333 = clamp(_e330, -0.99f, 0.99f);
    let _e334 = (_e333 * _e333);
    let _e343 = ((_e334 + 1f) - ((_e333 * 2f) * clamp(dot(vec3<f32>((_e143 * _e308), (_e144 * _e308), (_e145 * _e308)), vec3<f32>(_e312, _e316, _e320)), -1f, 1f)));
    let _e351 = (_e227 * ((1f - _e334) / ((sqrt(_e343) * _e343) * 12.566371f)));
    let _e355 = uniform_struct_0_4_.f3_.x;
    let _e361 = uniform_struct_0_4_.f3_.y;
    let _e367 = uniform_struct_0_4_.f3_.z;
    fog_g_u002e_sroa_u002e_0_u002e_0_ = (_e219 + (_e361 * _e351));
    fog_r_u002e_sroa_u002e_0_u002e_0_ = (_e215 + (_e355 * _e351));
    fog_b_u002e_sroa_u002e_0_u002e_0_ = (_e223 + (_e367 * _e351));
    let _e374 = fog_g_u002e_sroa_u002e_0_u002e_0_;
    let _e376 = fog_r_u002e_sroa_u002e_0_u002e_0_;
    let _e378 = fog_b_u002e_sroa_u002e_0_u002e_0_;
    let _e380 = (1f - _e211);
    let _e385 = textureSampleLevel(tex_0_0_, sampler_0_1_, vec2<f32>(uv.x, uv.y), 0f);
    let _e393 = (_e385.x + (_e380 * (_e376 - _e385.x)));
    let _e409 = (_e385.y + (_e380 * (_e374 - _e385.y)));
    let _e425 = (_e385.z + (_e380 * (_e378 - _e385.z)));
    fragment_out = vec4<f32>(((_e393 * ((_e393 * 2.51f) + 0.03f)) / ((_e393 * ((_e393 * 2.43f) + 0.59f)) + 0.14f)), ((_e409 * ((_e409 * 2.51f) + 0.03f)) / ((_e409 * ((_e409 * 2.43f) + 0.59f)) + 0.14f)), ((_e425 * ((_e425 * 2.51f) + 0.03f)) / ((_e425 * ((_e425 * 2.43f) + 0.59f)) + 0.14f)), 1f);
    let _e443 = fragment_out;
    return _e443;
}

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> VertexOut {
    var _10_u002e_sroa_u002e_0_u002e_2_: f32;
    var _11_u002e_sroa_u002e_0_u002e_0_: f32;
    var vertex_out: VertexOut;

    let _e6 = ((vertex_index & 2u) == 0u);
    if ((vertex_index & 1u) == 0u) {
        if _e6 {
            vertex_out.position = vec4<f32>(-1f, -1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 0f;
        } else {
            vertex_out.position = vec4<f32>(-1f, 1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 0f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 0f;
        }
    } else {
        if _e6 {
            vertex_out.position = vec4<f32>(1f, -1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 1f;
        } else {
            vertex_out.position = vec4<f32>(1f, 1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 0f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 1f;
        }
    }
    let _e54 = _11_u002e_sroa_u002e_0_u002e_0_;
    let _e56 = _10_u002e_sroa_u002e_0_u002e_2_;
    vertex_out.o0_ = vec2<f32>(_e56, _e54);
    let _e61 = vertex_out;
    return _e61;
}
