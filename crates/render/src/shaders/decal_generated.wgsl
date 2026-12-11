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
var tex_0_0_: texture_depth_2d;
@group(0) @binding(1)
var<uniform> uniform_struct_0_1_: UniformStruct0_;
@group(0) @binding(2)
var<storage> storage_0_2_: array<f32>;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) @interpolate(flat) in1_: u32) -> FragmentOut {
    var depth_left_u002e_sroa_u002e_0_u002e_0_: f32;
    var depth_up_u002e_sroa_u002e_0_u002e_0_: f32;
    var fragment_out: FragmentOut;
    var inverse_u002e_sroa_u002e_0_u002e_0_: f32;
    var inverse_u002e_sroa_u002e_0_u002e_0_1: f32;
    var inverse_u002e_sroa_u002e_0_u002e_0_2: f32;
    var left_x_u002e_sroa_u002e_0_u002e_2_: u32;
    var up_y_u002e_sroa_u002e_0_u002e_2_: u32;

    let _e7 = textureDimensions(tex_0_0_);
    let _e10 = f32(_e7.x);
    let _e12 = u32((uv.x * _e10));
    let _e13 = f32(_e7.y);
    let _e15 = u32((uv.y * _e13));
    let _e20 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e12), bitcast<i32>(_e15)), 0i);
    let _e25 = select(0f, 1f, (_e20 < 1f));
    let _e29 = ((uv.x * 2f) + -1f);
    let _e33 = (1f - (uv.y * 2f));
    let _e37 = uniform_struct_0_1_.f4_.w;
    let _e42 = uniform_struct_0_1_.f5_.w;
    let _e48 = uniform_struct_0_1_.f6_.w;
    let _e54 = uniform_struct_0_1_.f7_.w;
    let _e57 = max((_e54 + (((_e29 * _e37) + (_e33 * _e42)) + (_e20 * _e48))), 0.000001f);
    let _e61 = uniform_struct_0_1_.f4_.x;
    let _e66 = uniform_struct_0_1_.f5_.x;
    let _e72 = uniform_struct_0_1_.f6_.x;
    let _e78 = uniform_struct_0_1_.f7_.x;
    let _e80 = ((_e78 + (((_e29 * _e61) + (_e33 * _e66)) + (_e20 * _e72))) / _e57);
    let _e84 = uniform_struct_0_1_.f4_.y;
    let _e89 = uniform_struct_0_1_.f5_.y;
    let _e95 = uniform_struct_0_1_.f6_.y;
    let _e101 = uniform_struct_0_1_.f7_.y;
    let _e103 = ((_e101 + (((_e29 * _e84) + (_e33 * _e89)) + (_e20 * _e95))) / _e57);
    let _e107 = uniform_struct_0_1_.f4_.z;
    let _e112 = uniform_struct_0_1_.f5_.z;
    let _e118 = uniform_struct_0_1_.f6_.z;
    let _e124 = uniform_struct_0_1_.f7_.z;
    let _e126 = ((_e124 + (((_e29 * _e107) + (_e33 * _e112)) + (_e20 * _e118))) / _e57);
    let _e128 = (in1_ * 24u);
    let _e131 = storage_0_2_[_e128];
    let _e136 = storage_0_2_[(_e128 | 1u)];
    let _e141 = storage_0_2_[(_e128 | 2u)];
    let _e146 = storage_0_2_[(_e128 | 4u)];
    let _e151 = storage_0_2_[(_e128 | 5u)];
    let _e156 = storage_0_2_[(_e128 | 6u)];
    let _e161 = storage_0_2_[(_e128 + 8u)];
    let _e166 = storage_0_2_[(_e128 + 9u)];
    let _e171 = storage_0_2_[(_e128 + 10u)];
    let _e176 = storage_0_2_[(_e128 + 12u)];
    let _e181 = storage_0_2_[(_e128 + 13u)];
    let _e186 = storage_0_2_[(_e128 + 14u)];
    let _e209 = max(max(abs(((((_e80 * _e131) + (_e103 * _e146)) + (_e126 * _e161)) + _e176)), abs(((((_e80 * _e136) + (_e103 * _e151)) + (_e126 * _e166)) + _e181))), abs(((((_e80 * _e141) + (_e103 * _e156)) + (_e126 * _e171)) + _e186)));
    let _e215 = select(1f, 0f, !((_e209 <= 1f)));
    if ((_e25 * _e215) == 0f) {
        discard;
    } else {
        let _e219 = f32(_e12);
        let _e224 = u32(max((_e219 + -1f), 0f));
        let _e230 = u32(min((_e219 + 1f), (_e10 + -1f)));
        let _e236 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e224), bitcast<i32>(_e15)), 0i);
        let _e241 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e230), bitcast<i32>(_e15)), 0i);
        let _e248 = (abs((_e236 - _e20)) < abs((_e241 - _e20)));
        if (_e236 < 1f) {
            if (_e241 < 1f) {
                depth_left_u002e_sroa_u002e_0_u002e_0_ = select(_e241, _e236, _e248);
                left_x_u002e_sroa_u002e_0_u002e_2_ = select(_e230, _e224, _e248);
            } else {
                depth_left_u002e_sroa_u002e_0_u002e_0_ = _e236;
                left_x_u002e_sroa_u002e_0_u002e_2_ = _e224;
            }
        } else {
            depth_left_u002e_sroa_u002e_0_u002e_0_ = _e241;
            left_x_u002e_sroa_u002e_0_u002e_2_ = _e230;
        }
        let _e260 = depth_left_u002e_sroa_u002e_0_u002e_0_;
        let _e262 = left_x_u002e_sroa_u002e_0_u002e_2_;
        let _e267 = select(0f, 1f, (_e260 < 1f));
        let _e268 = f32(_e15);
        let _e273 = u32(max((_e268 + -1f), 0f));
        let _e279 = u32(min((_e268 + 1f), (_e13 + -1f)));
        let _e285 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e12), bitcast<i32>(_e273)), 0i);
        let _e290 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e12), bitcast<i32>(_e279)), 0i);
        let _e297 = (abs((_e285 - _e20)) < abs((_e290 - _e20)));
        if (_e285 < 1f) {
            if (_e290 < 1f) {
                depth_up_u002e_sroa_u002e_0_u002e_0_ = select(_e290, _e285, _e297);
                up_y_u002e_sroa_u002e_0_u002e_2_ = select(_e279, _e273, _e297);
            } else {
                depth_up_u002e_sroa_u002e_0_u002e_0_ = _e285;
                up_y_u002e_sroa_u002e_0_u002e_2_ = _e273;
            }
        } else {
            depth_up_u002e_sroa_u002e_0_u002e_0_ = _e290;
            up_y_u002e_sroa_u002e_0_u002e_2_ = _e279;
        }
        let _e309 = depth_up_u002e_sroa_u002e_0_u002e_0_;
        let _e311 = up_y_u002e_sroa_u002e_0_u002e_2_;
        let _e316 = select(0f, 1f, (_e309 < 1f));
        let _e324 = ((((f32(_e262) + 0.5f) / _e10) * 2f) + -1f);
        let _e328 = uniform_struct_0_1_.f4_.w;
        let _e333 = uniform_struct_0_1_.f5_.w;
        let _e339 = uniform_struct_0_1_.f6_.w;
        let _e345 = uniform_struct_0_1_.f7_.w;
        let _e348 = max((_e345 + (((_e324 * _e328) + (_e33 * _e333)) + (_e260 * _e339))), 0.000001f);
        let _e352 = uniform_struct_0_1_.f4_.x;
        let _e357 = uniform_struct_0_1_.f5_.x;
        let _e363 = uniform_struct_0_1_.f6_.x;
        let _e369 = uniform_struct_0_1_.f7_.x;
        let _e375 = uniform_struct_0_1_.f4_.y;
        let _e380 = uniform_struct_0_1_.f5_.y;
        let _e386 = uniform_struct_0_1_.f6_.y;
        let _e392 = uniform_struct_0_1_.f7_.y;
        let _e398 = uniform_struct_0_1_.f4_.z;
        let _e403 = uniform_struct_0_1_.f5_.z;
        let _e409 = uniform_struct_0_1_.f6_.z;
        let _e415 = uniform_struct_0_1_.f7_.z;
        let _e425 = (1f - (((f32(_e311) + 0.5f) / _e13) * 2f));
        let _e429 = uniform_struct_0_1_.f4_.w;
        let _e434 = uniform_struct_0_1_.f5_.w;
        let _e440 = uniform_struct_0_1_.f6_.w;
        let _e446 = uniform_struct_0_1_.f7_.w;
        let _e449 = max((_e446 + (((_e29 * _e429) + (_e425 * _e434)) + (_e309 * _e440))), 0.000001f);
        let _e453 = uniform_struct_0_1_.f4_.x;
        let _e458 = uniform_struct_0_1_.f5_.x;
        let _e464 = uniform_struct_0_1_.f6_.x;
        let _e470 = uniform_struct_0_1_.f7_.x;
        let _e476 = uniform_struct_0_1_.f4_.y;
        let _e481 = uniform_struct_0_1_.f5_.y;
        let _e487 = uniform_struct_0_1_.f6_.y;
        let _e493 = uniform_struct_0_1_.f7_.y;
        let _e499 = uniform_struct_0_1_.f4_.z;
        let _e504 = uniform_struct_0_1_.f5_.z;
        let _e510 = uniform_struct_0_1_.f6_.z;
        let _e516 = uniform_struct_0_1_.f7_.z;
        let _e520 = (_e267 * (((_e369 + (((_e324 * _e352) + (_e33 * _e357)) + (_e260 * _e363))) / _e348) - _e80));
        let _e522 = (_e267 * (((_e392 + (((_e324 * _e375) + (_e33 * _e380)) + (_e260 * _e386))) / _e348) - _e103));
        let _e524 = (_e267 * (((_e415 + (((_e324 * _e398) + (_e33 * _e403)) + (_e260 * _e409))) / _e348) - _e126));
        let _e526 = (_e316 * (((_e470 + (((_e29 * _e453) + (_e425 * _e458)) + (_e309 * _e464))) / _e449) - _e80));
        let _e528 = (_e316 * (((_e493 + (((_e29 * _e476) + (_e425 * _e481)) + (_e309 * _e487))) / _e449) - _e103));
        let _e530 = (_e316 * (((_e516 + (((_e29 * _e499) + (_e425 * _e504)) + (_e309 * _e510))) / _e449) - _e126));
        let _e547 = (((cross(vec3<f32>(_e520, _e522, _e524), vec3<f32>(_e526, _e528, _e530)).x * cross(vec3<f32>(_e520, _e522, _e524), vec3<f32>(_e526, _e528, _e530)).x) + (cross(vec3<f32>(_e520, _e522, _e524), vec3<f32>(_e526, _e528, _e530)).y * cross(vec3<f32>(_e520, _e522, _e524), vec3<f32>(_e526, _e528, _e530)).y)) + (cross(vec3<f32>(_e520, _e522, _e524), vec3<f32>(_e526, _e528, _e530)).z * cross(vec3<f32>(_e520, _e522, _e524), vec3<f32>(_e526, _e528, _e530)).z));
        let _e549 = (_e547 > 0.000000000000000000000000000001f);
        if _e549 {
            inverse_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e547));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e557 = inverse_u002e_sroa_u002e_0_u002e_0_;
        if _e549 {
            inverse_u002e_sroa_u002e_0_u002e_0_1 = (1f / sqrt(_e547));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        }
        let _e566 = inverse_u002e_sroa_u002e_0_u002e_0_1;
        if _e549 {
            inverse_u002e_sroa_u002e_0_u002e_0_2 = (1f / sqrt(_e547));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_2 = 0f;
        }
        let _e575 = inverse_u002e_sroa_u002e_0_u002e_0_2;
        let _e596 = storage_0_2_[(_e128 + 22u)];
        let _e613 = storage_0_2_[(_e128 + 19u)];
        let _e617 = (_e25 * ((_e215 * (smoothstep(0f, 0.15f, (1f - _e209)) * _e613)) * select(1f, 0f, !(((abs(((((cross(vec3<f32>(_e520, _e522, _e524), vec3<f32>(_e526, _e528, _e530)).x * _e557) * normalize(vec3<f32>(_e141, _e156, _e171)).x) + ((cross(vec3<f32>(_e520, _e522, _e524), vec3<f32>(_e526, _e528, _e530)).y * _e566) * normalize(vec3<f32>(_e141, _e156, _e171)).y)) + ((cross(vec3<f32>(_e520, _e522, _e524), vec3<f32>(_e526, _e528, _e530)).z * _e575) * normalize(vec3<f32>(_e141, _e156, _e171)).z))) + 0.0001f) >= _e596)))));
        if (_e617 == 0f) {
            discard;
        } else {
            let _e626 = storage_0_2_[(_e128 + 16u)];
            let _e631 = storage_0_2_[(_e128 + 17u)];
            let _e636 = storage_0_2_[(_e128 + 18u)];
            let _e639 = storage_0_2_[(_e128 + 20u)];
            let _e644 = storage_0_2_[(_e128 + 21u)];
            fragment_out.o0_ = vec4<f32>(_e626, _e631, _e636, _e617);
            fragment_out.o4_ = vec4<f32>(_e639, _e644, 0f, _e617);
        }
    }
    let _e653 = fragment_out;
    return _e653;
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
