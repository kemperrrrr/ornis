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

struct UniformStruct2_ {
    f0_: f32,
    f1_: f32,
    f2_: u32,
    f3_: f32,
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
@group(0) @binding(7)
var<uniform> uniform_struct_0_7_: UniformStruct2_;
@group(0) @binding(5)
var tex_0_5_: texture_2d<f32>;
@group(0) @binding(6)
var tex_0_6_: texture_2d<f32>;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    var _8_u002e_sink: f32;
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
    let _e65 = uniform_struct_0_3_.f8_.x;
    let _e69 = uniform_struct_0_3_.f8_.y;
    let _e73 = uniform_struct_0_3_.f8_.z;
    let _e77 = uniform_struct_0_3_.f4_.y;
    let _e82 = uniform_struct_0_3_.f5_.y;
    let _e88 = uniform_struct_0_3_.f6_.y;
    let _e94 = uniform_struct_0_3_.f7_.y;
    let _e96 = ((_e94 + (((_e35 * _e77) + (_e39 * _e82)) + (_e31 * _e88))) / _e61);
    let _e100 = uniform_struct_0_3_.f4_.x;
    let _e105 = uniform_struct_0_3_.f5_.x;
    let _e111 = uniform_struct_0_3_.f6_.x;
    let _e117 = uniform_struct_0_3_.f7_.x;
    let _e120 = (((_e117 + (((_e35 * _e100) + (_e39 * _e105)) + (_e31 * _e111))) / _e61) - _e65);
    let _e121 = (_e96 - _e69);
    let _e125 = uniform_struct_0_3_.f4_.z;
    let _e130 = uniform_struct_0_3_.f5_.z;
    let _e136 = uniform_struct_0_3_.f6_.z;
    let _e142 = uniform_struct_0_3_.f7_.z;
    let _e145 = (((_e142 + (((_e35 * _e125) + (_e39 * _e130)) + (_e31 * _e136))) / _e61) - _e73);
    let _e147 = length(vec3<f32>(_e120, _e121, _e145));
    let _e151 = uniform_struct_0_4_.f0_.w;
    let _e155 = uniform_struct_0_4_.f1_.x;
    let _e159 = uniform_struct_0_4_.f1_.y;
    if !((_e155 <= 0f)) {
        let _e163 = -(_e155);
        let _e165 = ((_e69 - _e159) * _e163);
        let _e167 = ((_e96 - _e159) * _e163);
        let _e169 = !((_e165 >= _e167));
        let _e172 = select((_e165 - _e167), (_e167 - _e165), _e169);
        if (_e172 < 0.0001f) {
            line_avg_u002e_sroa_u002e_0_u002e_0_ = ((1f - (_e172 * 0.5f)) + ((_e172 * _e172) * 0.16666667f));
        } else {
            line_avg_u002e_sroa_u002e_0_u002e_0_ = ((1f - exp((0f - _e172))) / _e172);
        }
        let _e196 = line_avg_u002e_sroa_u002e_0_u002e_0_;
        _8_u002e_sink = (_e196 * ((_e147 * _e151) * exp(clamp(select(_e165, _e167, _e169), -80f, 80f))));
    } else {
        _8_u002e_sink = (_e147 * _e151);
    }
    let _e205 = _8_u002e_sink;
    let _e211 = exp((0f - clamp(_e205, 0f, 80f)));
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
    let _e315 = uniform_struct_0_4_.f2_.x;
    let _e319 = uniform_struct_0_4_.f2_.y;
    let _e323 = uniform_struct_0_4_.f2_.z;
    let _e330 = uniform_struct_0_4_.f1_.w;
    let _e333 = clamp(_e330, -0.99f, 0.99f);
    let _e334 = (_e333 * _e333);
    let _e343 = ((_e334 + 1f) - ((_e333 * 2f) * clamp(dot(vec3<f32>((_e120 * _e308), (_e121 * _e308), (_e308 * _e145)), vec3<f32>(_e315, _e319, _e323)), -1f, 1f)));
    let _e351 = (_e227 * ((1f - _e334) / (sqrt(_e343) * (_e343 * 12.566371f))));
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

@fragment
fn fs_main_hdr(@builtin(position) position_1: vec4<f32>, @location(0) uv_1: vec2<f32>) -> @location(0) vec4<f32> {
    var _8_u002e_sink_1: f32;
    var dw_u002e_sroa_u002e_0_u002e_1_: f32;
    var fog_b_u002e_sroa_u002e_0_u002e_0_1: f32;
    var fog_g_u002e_sroa_u002e_0_u002e_0_1: f32;
    var fog_r_u002e_sroa_u002e_0_u002e_0_1: f32;
    var fragment_out_1: vec4<f32>;
    var fw_u002e_sroa_u002e_0_u002e_0_: f32;
    var line_avg_u002e_sroa_u002e_0_u002e_0_1: f32;

    let _e6 = uniform_struct_0_7_.f2_;
    switch _e6 {
        case 1u: {
            fw_u002e_sroa_u002e_0_u002e_0_ = 1f;
            dw_u002e_sroa_u002e_0_u002e_1_ = 0f;
        }
        case 2u: {
            fw_u002e_sroa_u002e_0_u002e_0_ = 1f;
            dw_u002e_sroa_u002e_0_u002e_1_ = 1f;
        }
        default: {
            fw_u002e_sroa_u002e_0_u002e_0_ = 0f;
            dw_u002e_sroa_u002e_0_u002e_1_ = 1f;
        }
    }
    let _e20 = fw_u002e_sroa_u002e_0_u002e_0_;
    let _e22 = dw_u002e_sroa_u002e_0_u002e_1_;
    let _e23 = vec2<f32>(uv_1.x, uv_1.y);
    let _e27 = textureSampleLevel(tex_0_5_, sampler_0_1_, _e23, 0f);
    let _e31 = uniform_struct_0_7_.f1_;
    let _e34 = textureSampleLevel(tex_0_0_, sampler_0_1_, _e23, 0f);
    let _e40 = textureSampleLevel(tex_0_6_, sampler_0_1_, _e23, 0f);
    let _e55 = textureDimensions(tex_0_2_);
    let _e70 = textureLoad(tex_0_2_, vec2<i32>(bitcast<i32>(u32((uv_1.x * f32(bitcast<i32>(_e55.x))))), bitcast<i32>(u32((uv_1.y * f32(bitcast<i32>(_e55.y)))))), 0u);
    let _e74 = uniform_struct_0_3_.f8_.w;
    let _e81 = select(_e70, 0.0001f, ((_e70 <= 0f) & (_e74 < 0.5f)));
    let _e85 = ((uv_1.x * 2f) + -1f);
    let _e89 = (1f - (uv_1.y * 2f));
    let _e93 = uniform_struct_0_3_.f4_.w;
    let _e98 = uniform_struct_0_3_.f5_.w;
    let _e104 = uniform_struct_0_3_.f6_.w;
    let _e110 = uniform_struct_0_3_.f7_.w;
    let _e111 = (_e110 + (((_e85 * _e93) + (_e89 * _e98)) + (_e104 * _e81)));
    let _e115 = uniform_struct_0_3_.f8_.x;
    let _e119 = uniform_struct_0_3_.f8_.y;
    let _e123 = uniform_struct_0_3_.f8_.z;
    let _e127 = uniform_struct_0_3_.f4_.y;
    let _e132 = uniform_struct_0_3_.f5_.y;
    let _e138 = uniform_struct_0_3_.f6_.y;
    let _e144 = uniform_struct_0_3_.f7_.y;
    let _e146 = ((_e144 + (((_e85 * _e127) + (_e89 * _e132)) + (_e81 * _e138))) / _e111);
    let _e150 = uniform_struct_0_3_.f4_.x;
    let _e155 = uniform_struct_0_3_.f5_.x;
    let _e161 = uniform_struct_0_3_.f6_.x;
    let _e167 = uniform_struct_0_3_.f7_.x;
    let _e170 = (((_e167 + (((_e85 * _e150) + (_e89 * _e155)) + (_e81 * _e161))) / _e111) - _e115);
    let _e171 = (_e146 - _e119);
    let _e175 = uniform_struct_0_3_.f4_.z;
    let _e180 = uniform_struct_0_3_.f5_.z;
    let _e186 = uniform_struct_0_3_.f6_.z;
    let _e192 = uniform_struct_0_3_.f7_.z;
    let _e195 = (((_e192 + (((_e85 * _e175) + (_e89 * _e180)) + (_e81 * _e186))) / _e111) - _e123);
    let _e197 = length(vec3<f32>(_e170, _e171, _e195));
    let _e201 = uniform_struct_0_4_.f0_.w;
    let _e205 = uniform_struct_0_4_.f1_.x;
    let _e209 = uniform_struct_0_4_.f1_.y;
    if !((_e205 <= 0f)) {
        let _e213 = -(_e205);
        let _e215 = ((_e119 - _e209) * _e213);
        let _e217 = ((_e146 - _e209) * _e213);
        let _e219 = !((_e215 >= _e217));
        let _e222 = select((_e215 - _e217), (_e217 - _e215), _e219);
        if (_e222 < 0.0001f) {
            line_avg_u002e_sroa_u002e_0_u002e_0_1 = ((1f - (_e222 * 0.5f)) + ((_e222 * _e222) * 0.16666667f));
        } else {
            line_avg_u002e_sroa_u002e_0_u002e_0_1 = ((1f - exp((0f - _e222))) / _e222);
        }
        let _e246 = line_avg_u002e_sroa_u002e_0_u002e_0_1;
        _8_u002e_sink_1 = (_e246 * ((_e197 * _e201) * exp(clamp(select(_e215, _e217, _e219), -80f, 80f))));
    } else {
        _8_u002e_sink_1 = (_e197 * _e201);
    }
    let _e255 = _8_u002e_sink_1;
    let _e261 = exp((0f - clamp(_e255, 0f, 80f)));
    let _e265 = uniform_struct_0_4_.f0_.x;
    let _e269 = uniform_struct_0_4_.f0_.y;
    let _e273 = uniform_struct_0_4_.f0_.z;
    let _e277 = uniform_struct_0_4_.f1_.z;
    if ((_e197 > 0.00001f) & (_e277 > 0f)) {
    } else {
        fog_g_u002e_sroa_u002e_0_u002e_0_1 = _e269;
        fog_r_u002e_sroa_u002e_0_u002e_0_1 = _e265;
        fog_b_u002e_sroa_u002e_0_u002e_0_1 = _e273;
        let _e287 = fog_g_u002e_sroa_u002e_0_u002e_0_1;
        let _e289 = fog_r_u002e_sroa_u002e_0_u002e_0_1;
        let _e291 = fog_b_u002e_sroa_u002e_0_u002e_0_1;
        let _e293 = (_e20 * _e27.w);
        let _e297 = (((_e22 * _e34.z) + (_e293 * _e27.z)) + (_e31 * _e40.z));
        let _e302 = (((_e22 * _e34.y) + (_e293 * _e27.y)) + (_e31 * _e40.y));
        let _e307 = (((_e22 * _e34.x) + (_e293 * _e27.x)) + (_e31 * _e40.x));
        let _e309 = (1f - _e261);
        fragment_out_1 = vec4<f32>((_e307 + (_e309 * (_e289 - _e307))), (_e302 + (_e309 * (_e287 - _e302))), (_e297 + (_e309 * (_e291 - _e297))), 1f);
        let _e323 = fragment_out_1;
        return _e323;
    }
    let _e325 = (1f / _e197);
    let _e332 = uniform_struct_0_4_.f2_.x;
    let _e336 = uniform_struct_0_4_.f2_.y;
    let _e340 = uniform_struct_0_4_.f2_.z;
    let _e347 = uniform_struct_0_4_.f1_.w;
    let _e350 = clamp(_e347, -0.99f, 0.99f);
    let _e351 = (_e350 * _e350);
    let _e360 = ((_e351 + 1f) - ((_e350 * 2f) * clamp(dot(vec3<f32>((_e170 * _e325), (_e171 * _e325), (_e325 * _e195)), vec3<f32>(_e332, _e336, _e340)), -1f, 1f)));
    let _e368 = (_e277 * ((1f - _e351) / (sqrt(_e360) * (_e360 * 12.566371f))));
    let _e372 = uniform_struct_0_4_.f3_.x;
    let _e378 = uniform_struct_0_4_.f3_.y;
    let _e384 = uniform_struct_0_4_.f3_.z;
    fog_g_u002e_sroa_u002e_0_u002e_0_1 = (_e269 + (_e378 * _e368));
    fog_r_u002e_sroa_u002e_0_u002e_0_1 = (_e265 + (_e372 * _e368));
    fog_b_u002e_sroa_u002e_0_u002e_0_1 = (_e273 + (_e384 * _e368));
    let _e391 = fog_g_u002e_sroa_u002e_0_u002e_0_1;
    let _e393 = fog_r_u002e_sroa_u002e_0_u002e_0_1;
    let _e395 = fog_b_u002e_sroa_u002e_0_u002e_0_1;
    let _e397 = (_e20 * _e27.w);
    let _e401 = (((_e22 * _e34.z) + (_e397 * _e27.z)) + (_e31 * _e40.z));
    let _e406 = (((_e22 * _e34.y) + (_e397 * _e27.y)) + (_e31 * _e40.y));
    let _e411 = (((_e22 * _e34.x) + (_e397 * _e27.x)) + (_e31 * _e40.x));
    let _e413 = (1f - _e261);
    fragment_out_1 = vec4<f32>((_e411 + (_e413 * (_e393 - _e411))), (_e406 + (_e413 * (_e391 - _e406))), (_e401 + (_e413 * (_e395 - _e401))), 1f);
    let _e427 = fragment_out_1;
    return _e427;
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
