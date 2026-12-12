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
    let _e13 = (_e10 + -1f);
    let _e15 = u32(min((uv.x * _e10), _e13));
    let _e16 = f32(_e7.y);
    let _e19 = (_e16 + -1f);
    let _e21 = u32(min((uv.y * _e16), _e19));
    let _e26 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e21)), 0i);
    let _e31 = select(0f, 1f, (_e26 < 1f));
    let _e35 = ((uv.x * 2f) + -1f);
    let _e39 = (1f - (uv.y * 2f));
    let _e43 = uniform_struct_0_1_.f4_.w;
    let _e48 = uniform_struct_0_1_.f5_.w;
    let _e54 = uniform_struct_0_1_.f6_.w;
    let _e60 = uniform_struct_0_1_.f7_.w;
    let _e63 = max((_e60 + (((_e35 * _e43) + (_e39 * _e48)) + (_e26 * _e54))), 0.000001f);
    let _e67 = uniform_struct_0_1_.f4_.x;
    let _e72 = uniform_struct_0_1_.f5_.x;
    let _e78 = uniform_struct_0_1_.f6_.x;
    let _e84 = uniform_struct_0_1_.f7_.x;
    let _e86 = ((_e84 + (((_e35 * _e67) + (_e39 * _e72)) + (_e26 * _e78))) / _e63);
    let _e90 = uniform_struct_0_1_.f4_.y;
    let _e95 = uniform_struct_0_1_.f5_.y;
    let _e101 = uniform_struct_0_1_.f6_.y;
    let _e107 = uniform_struct_0_1_.f7_.y;
    let _e109 = ((_e107 + (((_e35 * _e90) + (_e39 * _e95)) + (_e26 * _e101))) / _e63);
    let _e113 = uniform_struct_0_1_.f4_.z;
    let _e118 = uniform_struct_0_1_.f5_.z;
    let _e124 = uniform_struct_0_1_.f6_.z;
    let _e130 = uniform_struct_0_1_.f7_.z;
    let _e132 = ((_e130 + (((_e35 * _e113) + (_e39 * _e118)) + (_e26 * _e124))) / _e63);
    let _e134 = (in1_ * 24u);
    let _e137 = storage_0_2_[_e134];
    let _e142 = storage_0_2_[(_e134 | 1u)];
    let _e147 = storage_0_2_[(_e134 | 2u)];
    let _e152 = storage_0_2_[(_e134 | 4u)];
    let _e157 = storage_0_2_[(_e134 | 5u)];
    let _e162 = storage_0_2_[(_e134 | 6u)];
    let _e167 = storage_0_2_[(_e134 + 8u)];
    let _e172 = storage_0_2_[(_e134 + 9u)];
    let _e177 = storage_0_2_[(_e134 + 10u)];
    let _e182 = storage_0_2_[(_e134 + 12u)];
    let _e187 = storage_0_2_[(_e134 + 13u)];
    let _e192 = storage_0_2_[(_e134 + 14u)];
    let _e215 = max(max(abs(((((_e86 * _e137) + (_e109 * _e152)) + (_e132 * _e167)) + _e182)), abs(((((_e86 * _e142) + (_e109 * _e157)) + (_e132 * _e172)) + _e187))), abs(((((_e86 * _e147) + (_e109 * _e162)) + (_e132 * _e177)) + _e192)));
    let _e221 = select(1f, 0f, !((_e215 <= 1f)));
    if ((_e31 * _e221) == 0f) {
        discard;
    } else {
        let _e225 = f32(_e15);
        let _e230 = u32(max((_e225 + -1f), 0f));
        let _e234 = u32(min((_e225 + 1f), _e13));
        let _e240 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e230), bitcast<i32>(_e21)), 0i);
        let _e245 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e234), bitcast<i32>(_e21)), 0i);
        let _e252 = (abs((_e240 - _e26)) < abs((_e245 - _e26)));
        if (_e240 < 1f) {
            if (_e245 < 1f) {
                depth_left_u002e_sroa_u002e_0_u002e_0_ = select(_e245, _e240, _e252);
                left_x_u002e_sroa_u002e_0_u002e_2_ = select(_e234, _e230, _e252);
            } else {
                depth_left_u002e_sroa_u002e_0_u002e_0_ = _e240;
                left_x_u002e_sroa_u002e_0_u002e_2_ = _e230;
            }
        } else {
            depth_left_u002e_sroa_u002e_0_u002e_0_ = _e245;
            left_x_u002e_sroa_u002e_0_u002e_2_ = _e234;
        }
        let _e264 = depth_left_u002e_sroa_u002e_0_u002e_0_;
        let _e266 = left_x_u002e_sroa_u002e_0_u002e_2_;
        let _e271 = select(0f, 1f, (_e264 < 1f));
        let _e272 = f32(_e21);
        let _e277 = u32(max((_e272 + -1f), 0f));
        let _e281 = u32(min((_e272 + 1f), _e19));
        let _e287 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e277)), 0i);
        let _e292 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e281)), 0i);
        let _e299 = (abs((_e287 - _e26)) < abs((_e292 - _e26)));
        if (_e287 < 1f) {
            if (_e292 < 1f) {
                depth_up_u002e_sroa_u002e_0_u002e_0_ = select(_e292, _e287, _e299);
                up_y_u002e_sroa_u002e_0_u002e_2_ = select(_e281, _e277, _e299);
            } else {
                depth_up_u002e_sroa_u002e_0_u002e_0_ = _e287;
                up_y_u002e_sroa_u002e_0_u002e_2_ = _e277;
            }
        } else {
            depth_up_u002e_sroa_u002e_0_u002e_0_ = _e292;
            up_y_u002e_sroa_u002e_0_u002e_2_ = _e281;
        }
        let _e311 = depth_up_u002e_sroa_u002e_0_u002e_0_;
        let _e313 = up_y_u002e_sroa_u002e_0_u002e_2_;
        let _e318 = select(0f, 1f, (_e311 < 1f));
        let _e326 = ((((f32(_e266) + 0.5f) / _e10) * 2f) + -1f);
        let _e330 = uniform_struct_0_1_.f4_.w;
        let _e335 = uniform_struct_0_1_.f5_.w;
        let _e341 = uniform_struct_0_1_.f6_.w;
        let _e347 = uniform_struct_0_1_.f7_.w;
        let _e350 = max((_e347 + (((_e326 * _e330) + (_e39 * _e335)) + (_e264 * _e341))), 0.000001f);
        let _e354 = uniform_struct_0_1_.f4_.x;
        let _e359 = uniform_struct_0_1_.f5_.x;
        let _e365 = uniform_struct_0_1_.f6_.x;
        let _e371 = uniform_struct_0_1_.f7_.x;
        let _e377 = uniform_struct_0_1_.f4_.y;
        let _e382 = uniform_struct_0_1_.f5_.y;
        let _e388 = uniform_struct_0_1_.f6_.y;
        let _e394 = uniform_struct_0_1_.f7_.y;
        let _e400 = uniform_struct_0_1_.f4_.z;
        let _e405 = uniform_struct_0_1_.f5_.z;
        let _e411 = uniform_struct_0_1_.f6_.z;
        let _e417 = uniform_struct_0_1_.f7_.z;
        let _e427 = (1f - (((f32(_e313) + 0.5f) / _e16) * 2f));
        let _e431 = uniform_struct_0_1_.f4_.w;
        let _e436 = uniform_struct_0_1_.f5_.w;
        let _e442 = uniform_struct_0_1_.f6_.w;
        let _e448 = uniform_struct_0_1_.f7_.w;
        let _e451 = max((_e448 + (((_e35 * _e431) + (_e427 * _e436)) + (_e311 * _e442))), 0.000001f);
        let _e455 = uniform_struct_0_1_.f4_.x;
        let _e460 = uniform_struct_0_1_.f5_.x;
        let _e466 = uniform_struct_0_1_.f6_.x;
        let _e472 = uniform_struct_0_1_.f7_.x;
        let _e478 = uniform_struct_0_1_.f4_.y;
        let _e483 = uniform_struct_0_1_.f5_.y;
        let _e489 = uniform_struct_0_1_.f6_.y;
        let _e495 = uniform_struct_0_1_.f7_.y;
        let _e501 = uniform_struct_0_1_.f4_.z;
        let _e506 = uniform_struct_0_1_.f5_.z;
        let _e512 = uniform_struct_0_1_.f6_.z;
        let _e518 = uniform_struct_0_1_.f7_.z;
        let _e522 = (_e271 * (((_e371 + (((_e326 * _e354) + (_e39 * _e359)) + (_e264 * _e365))) / _e350) - _e86));
        let _e524 = (_e271 * (((_e394 + (((_e326 * _e377) + (_e39 * _e382)) + (_e264 * _e388))) / _e350) - _e109));
        let _e526 = (_e271 * (((_e417 + (((_e326 * _e400) + (_e39 * _e405)) + (_e264 * _e411))) / _e350) - _e132));
        let _e528 = (_e318 * (((_e472 + (((_e35 * _e455) + (_e427 * _e460)) + (_e311 * _e466))) / _e451) - _e86));
        let _e530 = (_e318 * (((_e495 + (((_e35 * _e478) + (_e427 * _e483)) + (_e311 * _e489))) / _e451) - _e109));
        let _e532 = (_e318 * (((_e518 + (((_e35 * _e501) + (_e427 * _e506)) + (_e311 * _e512))) / _e451) - _e132));
        let _e549 = (((cross(vec3<f32>(_e522, _e524, _e526), vec3<f32>(_e528, _e530, _e532)).x * cross(vec3<f32>(_e522, _e524, _e526), vec3<f32>(_e528, _e530, _e532)).x) + (cross(vec3<f32>(_e522, _e524, _e526), vec3<f32>(_e528, _e530, _e532)).y * cross(vec3<f32>(_e522, _e524, _e526), vec3<f32>(_e528, _e530, _e532)).y)) + (cross(vec3<f32>(_e522, _e524, _e526), vec3<f32>(_e528, _e530, _e532)).z * cross(vec3<f32>(_e522, _e524, _e526), vec3<f32>(_e528, _e530, _e532)).z));
        let _e551 = (_e549 > 0.000000000000000000000000000001f);
        if _e551 {
            inverse_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e549));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e559 = inverse_u002e_sroa_u002e_0_u002e_0_;
        if _e551 {
            inverse_u002e_sroa_u002e_0_u002e_0_1 = (1f / sqrt(_e549));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        }
        let _e568 = inverse_u002e_sroa_u002e_0_u002e_0_1;
        if _e551 {
            inverse_u002e_sroa_u002e_0_u002e_0_2 = (1f / sqrt(_e549));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_2 = 0f;
        }
        let _e577 = inverse_u002e_sroa_u002e_0_u002e_0_2;
        let _e598 = storage_0_2_[(_e134 + 22u)];
        let _e615 = storage_0_2_[(_e134 + 19u)];
        let _e619 = (_e31 * ((_e221 * (smoothstep(0f, 0.15f, (1f - _e215)) * _e615)) * select(1f, 0f, !(((abs(((((cross(vec3<f32>(_e522, _e524, _e526), vec3<f32>(_e528, _e530, _e532)).x * _e559) * normalize(vec3<f32>(_e147, _e162, _e177)).x) + ((cross(vec3<f32>(_e522, _e524, _e526), vec3<f32>(_e528, _e530, _e532)).y * _e568) * normalize(vec3<f32>(_e147, _e162, _e177)).y)) + ((cross(vec3<f32>(_e522, _e524, _e526), vec3<f32>(_e528, _e530, _e532)).z * _e577) * normalize(vec3<f32>(_e147, _e162, _e177)).z))) + 0.0001f) >= _e598)))));
        if (_e619 == 0f) {
            discard;
        } else {
            let _e628 = storage_0_2_[(_e134 + 16u)];
            let _e633 = storage_0_2_[(_e134 + 17u)];
            let _e638 = storage_0_2_[(_e134 + 18u)];
            let _e641 = storage_0_2_[(_e134 + 20u)];
            let _e646 = storage_0_2_[(_e134 + 21u)];
            fragment_out.o0_ = vec4<f32>(_e628, _e633, _e638, _e619);
            fragment_out.o4_ = vec4<f32>(_e641, _e646, 0f, _e619);
        }
    }
    let _e655 = fragment_out;
    return _e655;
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
