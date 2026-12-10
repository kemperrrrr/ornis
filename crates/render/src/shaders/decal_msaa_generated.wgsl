struct FragmentOut {
    @location(0) o0_: vec4<f32>,
    @location(4) o4_: vec4<f32>,
}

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

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) o0_: vec2<f32>,
    @location(1) @interpolate(flat) o1_: u32,
}

@group(0) @binding(0)
var tex_0_0_: texture_depth_multisampled_2d;
@group(0) @binding(1)
var<uniform> uniform_struct_0_1_: UniformStruct0_;
@group(0) @binding(2)
var<storage> storage_0_2_: array<f32>;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) @interpolate(flat) in1_: u32) -> FragmentOut {
    var fragment_out: FragmentOut;

    let _e6 = textureDimensions(tex_0_0_);
    let _e9 = f32(_e6.x);
    let _e11 = u32((uv.x * _e9));
    let _e12 = f32(_e6.y);
    let _e14 = u32((uv.y * _e12));
    let _e19 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e14)), 0u);
    let _e28 = ((uv.x * 2f) + -1f);
    let _e32 = (1f - (uv.y * 2f));
    let _e36 = uniform_struct_0_1_.f4_.w;
    let _e41 = uniform_struct_0_1_.f5_.w;
    let _e47 = uniform_struct_0_1_.f6_.w;
    let _e53 = uniform_struct_0_1_.f7_.w;
    let _e56 = max((_e53 + (((_e28 * _e36) + (_e32 * _e41)) + (_e19 * _e47))), 0.000001f);
    let _e60 = uniform_struct_0_1_.f4_.x;
    let _e65 = uniform_struct_0_1_.f5_.x;
    let _e71 = uniform_struct_0_1_.f6_.x;
    let _e77 = uniform_struct_0_1_.f7_.x;
    let _e79 = ((_e77 + (((_e28 * _e60) + (_e32 * _e65)) + (_e19 * _e71))) / _e56);
    let _e83 = uniform_struct_0_1_.f4_.y;
    let _e88 = uniform_struct_0_1_.f5_.y;
    let _e94 = uniform_struct_0_1_.f6_.y;
    let _e100 = uniform_struct_0_1_.f7_.y;
    let _e102 = ((_e100 + (((_e28 * _e83) + (_e32 * _e88)) + (_e19 * _e94))) / _e56);
    let _e106 = uniform_struct_0_1_.f4_.z;
    let _e111 = uniform_struct_0_1_.f5_.z;
    let _e117 = uniform_struct_0_1_.f6_.z;
    let _e123 = uniform_struct_0_1_.f7_.z;
    let _e125 = ((_e123 + (((_e28 * _e106) + (_e32 * _e111)) + (_e19 * _e117))) / _e56);
    let _e127 = (_e11 + 1u);
    let _e131 = select((_e6.x + 4294967295u), _e127, (_e127 < _e6.x));
    let _e133 = (_e14 + 1u);
    let _e137 = select((_e6.y + 4294967295u), _e133, (_e133 < _e6.y));
    let _e146 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e131), bitcast<i32>(_e14)), 0u);
    let _e150 = ((((f32(_e131) + 0.5f) / _e9) * 2f) + -1f);
    let _e154 = uniform_struct_0_1_.f4_.w;
    let _e159 = uniform_struct_0_1_.f5_.w;
    let _e165 = uniform_struct_0_1_.f6_.w;
    let _e171 = uniform_struct_0_1_.f7_.w;
    let _e174 = max((_e171 + (((_e150 * _e154) + (_e32 * _e159)) + (_e146 * _e165))), 0.000001f);
    let _e178 = uniform_struct_0_1_.f4_.x;
    let _e183 = uniform_struct_0_1_.f5_.x;
    let _e189 = uniform_struct_0_1_.f6_.x;
    let _e195 = uniform_struct_0_1_.f7_.x;
    let _e201 = uniform_struct_0_1_.f4_.y;
    let _e206 = uniform_struct_0_1_.f5_.y;
    let _e212 = uniform_struct_0_1_.f6_.y;
    let _e218 = uniform_struct_0_1_.f7_.y;
    let _e224 = uniform_struct_0_1_.f4_.z;
    let _e229 = uniform_struct_0_1_.f5_.z;
    let _e235 = uniform_struct_0_1_.f6_.z;
    let _e241 = uniform_struct_0_1_.f7_.z;
    let _e252 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e11), bitcast<i32>(_e137)), 0u);
    let _e256 = (1f - (((f32(_e137) + 0.5f) / _e12) * 2f));
    let _e260 = uniform_struct_0_1_.f4_.w;
    let _e265 = uniform_struct_0_1_.f5_.w;
    let _e271 = uniform_struct_0_1_.f6_.w;
    let _e277 = uniform_struct_0_1_.f7_.w;
    let _e280 = max((_e277 + (((_e28 * _e260) + (_e256 * _e265)) + (_e252 * _e271))), 0.000001f);
    let _e284 = uniform_struct_0_1_.f4_.x;
    let _e289 = uniform_struct_0_1_.f5_.x;
    let _e295 = uniform_struct_0_1_.f6_.x;
    let _e301 = uniform_struct_0_1_.f7_.x;
    let _e307 = uniform_struct_0_1_.f4_.y;
    let _e312 = uniform_struct_0_1_.f5_.y;
    let _e318 = uniform_struct_0_1_.f6_.y;
    let _e324 = uniform_struct_0_1_.f7_.y;
    let _e330 = uniform_struct_0_1_.f4_.z;
    let _e335 = uniform_struct_0_1_.f5_.z;
    let _e341 = uniform_struct_0_1_.f6_.z;
    let _e347 = uniform_struct_0_1_.f7_.z;
    let _e350 = (((_e195 + (((_e150 * _e178) + (_e32 * _e183)) + (_e146 * _e189))) / _e174) - _e79);
    let _e351 = (((_e218 + (((_e150 * _e201) + (_e32 * _e206)) + (_e146 * _e212))) / _e174) - _e102);
    let _e352 = (((_e241 + (((_e150 * _e224) + (_e32 * _e229)) + (_e146 * _e235))) / _e174) - _e125);
    let _e353 = (((_e301 + (((_e28 * _e284) + (_e256 * _e289)) + (_e252 * _e295))) / _e280) - _e79);
    let _e354 = (((_e324 + (((_e28 * _e307) + (_e256 * _e312)) + (_e252 * _e318))) / _e280) - _e102);
    let _e355 = (((_e347 + (((_e28 * _e330) + (_e256 * _e335)) + (_e252 * _e341))) / _e280) - _e125);
    let _e369 = (cross(vec3<f32>(_e350, _e351, _e352), vec3<f32>(_e353, _e354, _e355)).z + 0.000001f);
    let _e380 = (in1_ * 24u);
    let _e383 = storage_0_2_[_e380];
    let _e388 = storage_0_2_[(_e380 | 1u)];
    let _e393 = storage_0_2_[(_e380 | 2u)];
    let _e398 = storage_0_2_[(_e380 | 4u)];
    let _e403 = storage_0_2_[(_e380 | 5u)];
    let _e408 = storage_0_2_[(_e380 | 6u)];
    let _e413 = storage_0_2_[(_e380 + 8u)];
    let _e418 = storage_0_2_[(_e380 + 9u)];
    let _e423 = storage_0_2_[(_e380 + 10u)];
    let _e428 = storage_0_2_[(_e380 + 12u)];
    let _e433 = storage_0_2_[(_e380 + 13u)];
    let _e438 = storage_0_2_[(_e380 + 14u)];
    let _e461 = max(max(abs(((((_e79 * _e383) + (_e102 * _e398)) + (_e125 * _e413)) + _e428)), abs(((((_e79 * _e388) + (_e102 * _e403)) + (_e125 * _e418)) + _e433))), abs(((((_e79 * _e393) + (_e102 * _e408)) + (_e125 * _e423)) + _e438)));
    let _e487 = storage_0_2_[(_e380 + 22u)];
    let _e502 = storage_0_2_[(_e380 + 19u)];
    let _e506 = (select(0f, 1f, (_e19 < 1f)) * ((select(1f, 0f, !((_e461 <= 1f))) * (smoothstep(0f, 0.15f, (1f - _e461)) * _e502)) * select(1f, 0f, !((abs((((normalize(vec3<f32>(cross(vec3<f32>(_e350, _e351, _e352), vec3<f32>(_e353, _e354, _e355)).x, cross(vec3<f32>(_e350, _e351, _e352), vec3<f32>(_e353, _e354, _e355)).y, _e369)).x * normalize(vec3<f32>(_e393, _e408, _e423)).x) + (normalize(vec3<f32>(cross(vec3<f32>(_e350, _e351, _e352), vec3<f32>(_e353, _e354, _e355)).x, cross(vec3<f32>(_e350, _e351, _e352), vec3<f32>(_e353, _e354, _e355)).y, _e369)).y * normalize(vec3<f32>(_e393, _e408, _e423)).y)) + (normalize(vec3<f32>(cross(vec3<f32>(_e350, _e351, _e352), vec3<f32>(_e353, _e354, _e355)).x, cross(vec3<f32>(_e350, _e351, _e352), vec3<f32>(_e353, _e354, _e355)).y, _e369)).z * normalize(vec3<f32>(_e393, _e408, _e423)).z))) >= _e487)))));
    let _e511 = storage_0_2_[(_e380 + 16u)];
    let _e516 = storage_0_2_[(_e380 + 17u)];
    let _e521 = storage_0_2_[(_e380 + 18u)];
    let _e526 = storage_0_2_[(_e380 + 20u)];
    let _e531 = storage_0_2_[(_e380 + 21u)];
    fragment_out.o0_ = vec4<f32>(_e511, _e516, _e521, _e506);
    fragment_out.o4_ = vec4<f32>(_e526, _e531, 0f, _e506);
    let _e540 = fragment_out;
    return _e540;
}

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32, @builtin(instance_index) instance_index: u32) -> VertexOut {
    var _10_u002e_sroa_u002e_0_u002e_2_: f32;
    var _11_u002e_sroa_u002e_0_u002e_0_: f32;
    var vertex_out: VertexOut;

    let _e7 = ((vertex_index & 2u) == 0u);
    if ((vertex_index & 1u) == 0u) {
        if _e7 {
            vertex_out.position = vec4<f32>(-1f, -1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 0f;
        } else {
            vertex_out.position = vec4<f32>(-1f, 1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 0f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 0f;
        }
    } else {
        if _e7 {
            vertex_out.position = vec4<f32>(1f, -1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 1f;
        } else {
            vertex_out.position = vec4<f32>(1f, 1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 0f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 1f;
        }
    }
    let _e55 = _11_u002e_sroa_u002e_0_u002e_0_;
    let _e57 = _10_u002e_sroa_u002e_0_u002e_2_;
    vertex_out.o0_ = vec2<f32>(_e57, _e55);
    vertex_out.o1_ = instance_index;
    let _e64 = vertex_out;
    return _e64;
}
