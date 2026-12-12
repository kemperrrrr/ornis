struct FragmentOut {
    @location(0) o0_: vec4<f32>,
    @location(1) o1_: vec4<f32>,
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
@group(0) @binding(3)
var tex_0_3_: texture_2d<f32>;
@group(0) @binding(6)
var sampler_0_6_: sampler;
@group(0) @binding(5)
var tex_0_5_: texture_2d<f32>;
@group(0) @binding(4)
var tex_0_4_: texture_2d<f32>;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @builtin(sample_index) sample_index: u32, @location(0) uv: vec2<f32>, @location(1) @interpolate(flat) in1_: u32) -> FragmentOut {
    var depth_left_u002e_sroa_u002e_0_u002e_0_: f32;
    var depth_up_u002e_sroa_u002e_0_u002e_0_: f32;
    var fragment_out: FragmentOut;
    var inverse_u002e_sroa_u002e_0_u002e_0_: f32;
    var inverse_u002e_sroa_u002e_0_u002e_0_1: f32;
    var inverse_u002e_sroa_u002e_0_u002e_0_2: f32;
    var left_x_u002e_sroa_u002e_0_u002e_2_: u32;
    var t_inverse_u002e_sroa_u002e_0_u002e_0_: f32;
    var up_y_u002e_sroa_u002e_0_u002e_2_: u32;

    let _e7 = textureDimensions(tex_0_0_);
    let _e10 = f32(_e7.x);
    let _e13 = (_e10 + -1f);
    let _e15 = u32(min((uv.x * _e10), _e13));
    let _e16 = f32(_e7.y);
    let _e19 = (_e16 + -1f);
    let _e21 = u32(min((uv.y * _e16), _e19));
    let _e25 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e21)), sample_index);
    let _e30 = select(0f, 1f, (_e25 < 1f));
    let _e31 = f32(_e15);
    let _e35 = f32(_e21);
    let _e42 = ((((_e31 + 0.5f) / _e10) * 2f) + -1f);
    let _e46 = (1f - (((_e35 + 0.5f) / _e16) * 2f));
    let _e50 = uniform_struct_0_1_.f4_.w;
    let _e55 = uniform_struct_0_1_.f5_.w;
    let _e61 = uniform_struct_0_1_.f6_.w;
    let _e67 = uniform_struct_0_1_.f7_.w;
    let _e70 = max((_e67 + ((_e25 * _e61) + ((_e50 * _e42) + (_e55 * _e46)))), 0.000001f);
    let _e74 = uniform_struct_0_1_.f4_.x;
    let _e79 = uniform_struct_0_1_.f5_.x;
    let _e85 = uniform_struct_0_1_.f6_.x;
    let _e91 = uniform_struct_0_1_.f7_.x;
    let _e93 = ((_e91 + ((_e25 * _e85) + ((_e74 * _e42) + (_e79 * _e46)))) / _e70);
    let _e97 = uniform_struct_0_1_.f4_.y;
    let _e102 = uniform_struct_0_1_.f5_.y;
    let _e108 = uniform_struct_0_1_.f6_.y;
    let _e114 = uniform_struct_0_1_.f7_.y;
    let _e116 = ((_e114 + (((_e42 * _e97) + (_e46 * _e102)) + (_e25 * _e108))) / _e70);
    let _e120 = uniform_struct_0_1_.f4_.z;
    let _e125 = uniform_struct_0_1_.f5_.z;
    let _e131 = uniform_struct_0_1_.f6_.z;
    let _e137 = uniform_struct_0_1_.f7_.z;
    let _e139 = ((_e137 + (((_e42 * _e120) + (_e46 * _e125)) + (_e25 * _e131))) / _e70);
    let _e141 = (in1_ * 24u);
    let _e144 = storage_0_2_[_e141];
    let _e149 = storage_0_2_[(_e141 | 1u)];
    let _e154 = storage_0_2_[(_e141 | 2u)];
    let _e159 = storage_0_2_[(_e141 | 4u)];
    let _e164 = storage_0_2_[(_e141 | 5u)];
    let _e169 = storage_0_2_[(_e141 | 6u)];
    let _e174 = storage_0_2_[(_e141 + 8u)];
    let _e179 = storage_0_2_[(_e141 + 9u)];
    let _e184 = storage_0_2_[(_e141 + 10u)];
    let _e189 = storage_0_2_[(_e141 + 12u)];
    let _e194 = storage_0_2_[(_e141 + 13u)];
    let _e199 = storage_0_2_[(_e141 + 14u)];
    let _e205 = ((((_e93 * _e144) + (_e116 * _e159)) + (_e139 * _e174)) + _e189);
    let _e211 = ((((_e93 * _e149) + (_e116 * _e164)) + (_e139 * _e179)) + _e194);
    let _e222 = max(max(abs(_e205), abs(_e211)), abs(((((_e93 * _e154) + (_e116 * _e169)) + (_e139 * _e184)) + _e199)));
    let _e228 = select(1f, 0f, !((_e222 <= 1f)));
    if ((_e30 * _e228) == 0f) {
        discard;
    } else {
        let _e236 = u32(max((_e31 + -1f), 0f));
        let _e240 = u32(min((_e31 + 1f), _e13));
        let _e245 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e236), bitcast<i32>(_e21)), sample_index);
        let _e249 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e240), bitcast<i32>(_e21)), sample_index);
        let _e256 = (abs((_e245 - _e25)) < abs((_e249 - _e25)));
        if (_e245 < 1f) {
            if (_e249 < 1f) {
                depth_left_u002e_sroa_u002e_0_u002e_0_ = select(_e249, _e245, _e256);
                left_x_u002e_sroa_u002e_0_u002e_2_ = select(_e240, _e236, _e256);
            } else {
                depth_left_u002e_sroa_u002e_0_u002e_0_ = _e245;
                left_x_u002e_sroa_u002e_0_u002e_2_ = _e236;
            }
        } else {
            depth_left_u002e_sroa_u002e_0_u002e_0_ = _e249;
            left_x_u002e_sroa_u002e_0_u002e_2_ = _e240;
        }
        let _e268 = depth_left_u002e_sroa_u002e_0_u002e_0_;
        let _e270 = left_x_u002e_sroa_u002e_0_u002e_2_;
        let _e275 = select(0f, 1f, (_e268 < 1f));
        let _e280 = u32(max((_e35 + -1f), 0f));
        let _e284 = u32(min((_e35 + 1f), _e19));
        let _e289 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e280)), sample_index);
        let _e293 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e284)), sample_index);
        let _e300 = (abs((_e289 - _e25)) < abs((_e293 - _e25)));
        if (_e289 < 1f) {
            if (_e293 < 1f) {
                depth_up_u002e_sroa_u002e_0_u002e_0_ = select(_e293, _e289, _e300);
                up_y_u002e_sroa_u002e_0_u002e_2_ = select(_e284, _e280, _e300);
            } else {
                depth_up_u002e_sroa_u002e_0_u002e_0_ = _e289;
                up_y_u002e_sroa_u002e_0_u002e_2_ = _e280;
            }
        } else {
            depth_up_u002e_sroa_u002e_0_u002e_0_ = _e293;
            up_y_u002e_sroa_u002e_0_u002e_2_ = _e284;
        }
        let _e312 = depth_up_u002e_sroa_u002e_0_u002e_0_;
        let _e314 = up_y_u002e_sroa_u002e_0_u002e_2_;
        let _e319 = select(0f, 1f, (_e312 < 1f));
        let _e327 = ((((f32(_e270) + 0.5f) / _e10) * 2f) + -1f);
        let _e331 = (1f - (uv.y * 2f));
        let _e335 = uniform_struct_0_1_.f4_.w;
        let _e340 = uniform_struct_0_1_.f5_.w;
        let _e346 = uniform_struct_0_1_.f6_.w;
        let _e352 = uniform_struct_0_1_.f7_.w;
        let _e355 = max((_e352 + (((_e327 * _e335) + (_e331 * _e340)) + (_e268 * _e346))), 0.000001f);
        let _e359 = uniform_struct_0_1_.f4_.x;
        let _e364 = uniform_struct_0_1_.f5_.x;
        let _e370 = uniform_struct_0_1_.f6_.x;
        let _e376 = uniform_struct_0_1_.f7_.x;
        let _e382 = uniform_struct_0_1_.f4_.y;
        let _e387 = uniform_struct_0_1_.f5_.y;
        let _e393 = uniform_struct_0_1_.f6_.y;
        let _e399 = uniform_struct_0_1_.f7_.y;
        let _e405 = uniform_struct_0_1_.f4_.z;
        let _e410 = uniform_struct_0_1_.f5_.z;
        let _e416 = uniform_struct_0_1_.f6_.z;
        let _e422 = uniform_struct_0_1_.f7_.z;
        let _e432 = ((uv.x * 2f) + -1f);
        let _e436 = (1f - (((f32(_e314) + 0.5f) / _e16) * 2f));
        let _e440 = uniform_struct_0_1_.f4_.w;
        let _e445 = uniform_struct_0_1_.f5_.w;
        let _e451 = uniform_struct_0_1_.f6_.w;
        let _e457 = uniform_struct_0_1_.f7_.w;
        let _e460 = max((_e457 + (((_e432 * _e440) + (_e436 * _e445)) + (_e312 * _e451))), 0.000001f);
        let _e464 = uniform_struct_0_1_.f4_.x;
        let _e469 = uniform_struct_0_1_.f5_.x;
        let _e475 = uniform_struct_0_1_.f6_.x;
        let _e481 = uniform_struct_0_1_.f7_.x;
        let _e487 = uniform_struct_0_1_.f4_.y;
        let _e492 = uniform_struct_0_1_.f5_.y;
        let _e498 = uniform_struct_0_1_.f6_.y;
        let _e504 = uniform_struct_0_1_.f7_.y;
        let _e510 = uniform_struct_0_1_.f4_.z;
        let _e515 = uniform_struct_0_1_.f5_.z;
        let _e521 = uniform_struct_0_1_.f6_.z;
        let _e527 = uniform_struct_0_1_.f7_.z;
        let _e531 = (_e275 * (((_e376 + (((_e327 * _e359) + (_e331 * _e364)) + (_e268 * _e370))) / _e355) - _e93));
        let _e533 = (_e275 * (((_e399 + (((_e327 * _e382) + (_e331 * _e387)) + (_e268 * _e393))) / _e355) - _e116));
        let _e535 = (_e275 * (((_e422 + (((_e327 * _e405) + (_e331 * _e410)) + (_e268 * _e416))) / _e355) - _e139));
        let _e537 = (_e319 * (((_e481 + (((_e432 * _e464) + (_e436 * _e469)) + (_e312 * _e475))) / _e460) - _e93));
        let _e539 = (_e319 * (((_e504 + (((_e432 * _e487) + (_e436 * _e492)) + (_e312 * _e498))) / _e460) - _e116));
        let _e541 = (_e319 * (((_e527 + (((_e432 * _e510) + (_e436 * _e515)) + (_e312 * _e521))) / _e460) - _e139));
        let _e558 = (((cross(vec3<f32>(_e531, _e533, _e535), vec3<f32>(_e537, _e539, _e541)).x * cross(vec3<f32>(_e531, _e533, _e535), vec3<f32>(_e537, _e539, _e541)).x) + (cross(vec3<f32>(_e531, _e533, _e535), vec3<f32>(_e537, _e539, _e541)).y * cross(vec3<f32>(_e531, _e533, _e535), vec3<f32>(_e537, _e539, _e541)).y)) + (cross(vec3<f32>(_e531, _e533, _e535), vec3<f32>(_e537, _e539, _e541)).z * cross(vec3<f32>(_e531, _e533, _e535), vec3<f32>(_e537, _e539, _e541)).z));
        let _e560 = (_e558 > 0.000000000000000000000000000001f);
        if _e560 {
            inverse_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e558));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e568 = inverse_u002e_sroa_u002e_0_u002e_0_;
        let _e569 = (cross(vec3<f32>(_e531, _e533, _e535), vec3<f32>(_e537, _e539, _e541)).x * _e568);
        if _e560 {
            inverse_u002e_sroa_u002e_0_u002e_0_1 = (1f / sqrt(_e558));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        }
        let _e577 = inverse_u002e_sroa_u002e_0_u002e_0_1;
        let _e578 = (cross(vec3<f32>(_e531, _e533, _e535), vec3<f32>(_e537, _e539, _e541)).y * _e577);
        if _e560 {
            inverse_u002e_sroa_u002e_0_u002e_0_2 = (1f / sqrt(_e558));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_2 = 0f;
        }
        let _e586 = inverse_u002e_sroa_u002e_0_u002e_0_2;
        let _e587 = (cross(vec3<f32>(_e531, _e533, _e535), vec3<f32>(_e537, _e539, _e541)).z * _e586);
        let _e609 = storage_0_2_[(_e141 + 22u)];
        let _e626 = ((_e205 * 0.5f) + 0.5f);
        let _e630 = (0.5f - (_e211 * 0.5f));
        let _e635 = textureSampleLevel(tex_0_3_, sampler_0_6_, vec2<f32>(_e626, _e630), 0f);
        let _e643 = storage_0_2_[(_e141 + 19u)];
        let _e648 = (_e30 * ((_e228 * (smoothstep(0f, 0.15f, (1f - _e222)) * (_e635.w * _e643))) * select(1f, 0f, (_e560 & !(((abs((((_e569 * normalize(vec3<f32>(_e154, _e169, _e184)).x) + (_e578 * normalize(vec3<f32>(_e154, _e169, _e184)).y)) + (_e587 * normalize(vec3<f32>(_e154, _e169, _e184)).z))) + 0.0001f) >= _e609))))));
        let _e652 = select(_e648, 0f, (_e648 < 0f));
        let _e656 = select(_e652, 1f, (_e652 > 1f));
        if (_e656 == 0f) {
            discard;
        } else {
            let _e672 = (((_e569 * normalize(vec3<f32>(_e144, _e159, _e174)).x) + (_e578 * normalize(vec3<f32>(_e144, _e159, _e174)).y)) + (_e587 * normalize(vec3<f32>(_e144, _e159, _e174)).z));
            let _e674 = (normalize(vec3<f32>(_e144, _e159, _e174)).x - (_e569 * _e672));
            let _e676 = (normalize(vec3<f32>(_e144, _e159, _e174)).y - (_e578 * _e672));
            let _e678 = (normalize(vec3<f32>(_e144, _e159, _e174)).z - (_e587 * _e672));
            let _e683 = ((_e678 * _e678) + ((_e674 * _e674) + (_e676 * _e676)));
            if (_e683 > 0.000000000000000000000000000001f) {
                t_inverse_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e683));
            } else {
                t_inverse_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e693 = t_inverse_u002e_sroa_u002e_0_u002e_0_;
            let _e694 = (_e674 * _e693);
            let _e695 = (_e676 * _e693);
            let _e696 = (_e678 * _e693);
            let _e709 = vec2<f32>(_e626, _e630);
            let _e713 = textureSampleLevel(tex_0_5_, sampler_0_6_, _e709, 0f);
            let _e721 = storage_0_2_[(_e141 + 23u)];
            let _e726 = (((_e713.x * 2f) + -1f) * _e721);
            let _e731 = (_e721 * ((_e713.y * 2f) + -1f));
            let _e739 = sqrt(max(((1f - (_e726 * _e726)) - (_e731 * _e731)), 0f));
            let _e744 = ((_e569 * _e739) + ((_e694 * _e726) + (cross(vec3<f32>(_e569, _e578, _e587), vec3<f32>(_e694, _e695, _e696)).x * _e731)));
            let _e749 = ((_e578 * _e739) + ((_e695 * _e726) + (cross(vec3<f32>(_e569, _e578, _e587), vec3<f32>(_e694, _e695, _e696)).y * _e731)));
            let _e754 = ((_e587 * _e739) + ((_e696 * _e726) + (cross(vec3<f32>(_e569, _e578, _e587), vec3<f32>(_e694, _e695, _e696)).z * _e731)));
            let _e759 = ((abs(_e744) + abs(_e749)) + abs(_e754));
            let _e760 = (_e744 / _e759);
            let _e761 = (_e749 / _e759);
            let _e771 = (_e754 < 0f);
            let _e773 = (1f - abs(_e760));
            let _e777 = (1f - abs(_e761));
            let _e784 = textureSampleLevel(tex_0_3_, sampler_0_6_, _e709, 0f);
            let _e792 = textureSampleLevel(tex_0_4_, sampler_0_6_, _e709, 0f);
            let _e798 = storage_0_2_[(_e141 + 16u)];
            let _e804 = storage_0_2_[(_e141 + 17u)];
            let _e810 = storage_0_2_[(_e141 + 18u)];
            let _e814 = storage_0_2_[(_e141 + 20u)];
            let _e815 = (_e792.y * _e814);
            let _e819 = select(_e815, 0f, (_e815 < 0f));
            let _e828 = storage_0_2_[(_e141 + 21u)];
            let _e829 = (_e792.z * _e828);
            let _e833 = select(_e829, 0f, (_e829 < 0f));
            fragment_out.o0_ = vec4<f32>((_e784.x * _e798), (_e784.y * _e804), (_e784.z * _e810), _e656);
            fragment_out.o4_ = vec4<f32>(select(_e819, 1f, (_e819 > 1f)), select(_e833, 1f, (_e833 > 1f)), 0f, _e656);
            fragment_out.o1_ = vec4<f32>(select(_e760, select(_e777, -(_e777), !((_e760 >= 0f))), _e771), select(_e761, select(_e773, -(_e773), !((_e761 >= 0f))), _e771), 0f, select(0f, _e656, (_e721 > 0f)));
        }
    }
    let _e854 = fragment_out;
    return _e854;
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
