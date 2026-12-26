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
var tex_0_0_: texture_depth_2d;
@group(0) @binding(1)
var<uniform> uniform_struct_0_1_: UniformStruct0_;
@group(0) @binding(2)
var<storage> storage_0_2_: array<f32>;
@group(0) @binding(7)
var tex_0_7_: texture_2d<u32>;
@group(0) @binding(3)
var tex_0_3_: texture_2d<f32>;
@group(0) @binding(6)
var sampler_0_6_: sampler;
@group(0) @binding(5)
var tex_0_5_: texture_2d<f32>;
@group(0) @binding(4)
var tex_0_4_: texture_2d<f32>;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) @interpolate(flat) in1_: u32) -> FragmentOut {
    var fragment_out: FragmentOut;
    var inverse_u002e_sroa_u002e_0_u002e_0_: f32;
    var inverse_u002e_sroa_u002e_0_u002e_0_1: f32;
    var inverse_u002e_sroa_u002e_0_u002e_0_2: f32;
    var t_inverse_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e7 = textureDimensions(tex_0_0_);
    let _e10 = f32(_e7.x);
    let _e13 = (_e10 + -1f);
    let _e15 = u32(min((uv.x * _e10), _e13));
    let _e16 = f32(_e7.y);
    let _e19 = (_e16 + -1f);
    let _e21 = u32(min((uv.y * _e16), _e19));
    let _e26 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e21)), 0i);
    let _e30 = uniform_struct_0_1_.f8_.w;
    let _e42 = select(0f, 1f, select(!((_e26 >= 1f)), !((_e26 <= 0f)), (_e30 < 0.5f)));
    let _e43 = f32(_e15);
    let _e47 = f32(_e21);
    let _e54 = ((((_e43 + 0.5f) / _e10) * 2f) + -1f);
    let _e58 = (1f - (((_e47 + 0.5f) / _e16) * 2f));
    let _e62 = uniform_struct_0_1_.f4_.w;
    let _e67 = uniform_struct_0_1_.f5_.w;
    let _e73 = uniform_struct_0_1_.f6_.w;
    let _e79 = uniform_struct_0_1_.f7_.w;
    let _e82 = max((_e79 + ((_e26 * _e73) + ((_e62 * _e54) + (_e67 * _e58)))), 0.000001f);
    let _e86 = uniform_struct_0_1_.f4_.x;
    let _e91 = uniform_struct_0_1_.f5_.x;
    let _e97 = uniform_struct_0_1_.f6_.x;
    let _e103 = uniform_struct_0_1_.f7_.x;
    let _e105 = ((_e103 + ((_e26 * _e97) + ((_e86 * _e54) + (_e91 * _e58)))) / _e82);
    let _e109 = uniform_struct_0_1_.f4_.y;
    let _e114 = uniform_struct_0_1_.f5_.y;
    let _e120 = uniform_struct_0_1_.f6_.y;
    let _e126 = uniform_struct_0_1_.f7_.y;
    let _e128 = ((_e126 + (((_e54 * _e109) + (_e58 * _e114)) + (_e26 * _e120))) / _e82);
    let _e132 = uniform_struct_0_1_.f4_.z;
    let _e137 = uniform_struct_0_1_.f5_.z;
    let _e143 = uniform_struct_0_1_.f6_.z;
    let _e149 = uniform_struct_0_1_.f7_.z;
    let _e151 = ((_e149 + (((_e54 * _e132) + (_e58 * _e137)) + (_e26 * _e143))) / _e82);
    let _e153 = (in1_ * 28u);
    let _e156 = storage_0_2_[_e153];
    let _e161 = storage_0_2_[(_e153 | 1u)];
    let _e166 = storage_0_2_[(_e153 | 2u)];
    let _e171 = storage_0_2_[(_e153 + 4u)];
    let _e176 = storage_0_2_[(_e153 + 5u)];
    let _e181 = storage_0_2_[(_e153 + 6u)];
    let _e186 = storage_0_2_[(_e153 + 8u)];
    let _e191 = storage_0_2_[(_e153 + 9u)];
    let _e196 = storage_0_2_[(_e153 + 10u)];
    let _e201 = storage_0_2_[(_e153 + 12u)];
    let _e206 = storage_0_2_[(_e153 + 13u)];
    let _e211 = storage_0_2_[(_e153 + 14u)];
    let _e217 = ((((_e105 * _e156) + (_e128 * _e171)) + (_e151 * _e186)) + _e201);
    let _e223 = ((((_e105 * _e161) + (_e128 * _e176)) + (_e151 * _e191)) + _e206);
    let _e234 = max(max(abs(_e217), abs(_e223)), abs(((((_e105 * _e166) + (_e128 * _e181)) + (_e151 * _e196)) + _e211)));
    let _e240 = select(1f, 0f, !((_e234 <= 1f)));
    if ((_e42 * _e240) == 0f) {
        discard;
    } else {
        let _e249 = textureLoad(tex_0_7_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e21)), 0i);
        let _e257 = storage_0_2_[(_e153 + 24u)];
        if (((1u << ((_e249.x >> 12u) & 31u)) & u32(_e257)) == 0u) {
            discard;
        } else {
            let _e270 = u32(max((_e43 + -1f), 0f));
            let _e274 = u32(min((_e43 + 1f), _e13));
            let _e280 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e270), bitcast<i32>(_e21)), 0i);
            let _e285 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e274), bitcast<i32>(_e21)), 0i);
            let _e289 = uniform_struct_0_1_.f8_.w;
            let _e296 = select((_e280 >= 1f), (_e280 <= 0f), (_e289 < 0.5f));
            let _e300 = uniform_struct_0_1_.f8_.w;
            let _e307 = select((_e285 >= 1f), (_e285 <= 0f), (_e300 < 0.5f));
            let _e312 = (abs((_e280 - _e26)) < abs((_e285 - _e26)));
            let _e315 = select(select(_e285, _e280, (_e312 | _e307)), _e285, _e296);
            let _e322 = uniform_struct_0_1_.f8_.w;
            let _e334 = select(0f, 1f, select(!((_e315 >= 1f)), !((_e315 <= 0f)), (_e322 < 0.5f)));
            let _e339 = u32(max((_e47 + -1f), 0f));
            let _e343 = u32(min((_e47 + 1f), _e19));
            let _e348 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e339)), 0i);
            let _e353 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e343)), 0i);
            let _e357 = uniform_struct_0_1_.f8_.w;
            let _e364 = select((_e348 >= 1f), (_e348 <= 0f), (_e357 < 0.5f));
            let _e368 = uniform_struct_0_1_.f8_.w;
            let _e375 = select((_e353 >= 1f), (_e353 <= 0f), (_e368 < 0.5f));
            let _e380 = (abs((_e348 - _e26)) < abs((_e353 - _e26)));
            let _e383 = select(select(_e353, _e348, (_e380 | _e375)), _e353, _e364);
            let _e390 = uniform_struct_0_1_.f8_.w;
            let _e402 = select(0f, 1f, select(!((_e383 >= 1f)), !((_e383 <= 0f)), (_e390 < 0.5f)));
            let _e410 = ((((f32(select(select(_e274, _e270, (_e312 | _e307)), _e274, _e296)) + 0.5f) / _e10) * 2f) + -1f);
            let _e414 = (1f - (uv.y * 2f));
            let _e418 = uniform_struct_0_1_.f4_.w;
            let _e423 = uniform_struct_0_1_.f5_.w;
            let _e429 = uniform_struct_0_1_.f6_.w;
            let _e435 = uniform_struct_0_1_.f7_.w;
            let _e438 = max((_e435 + ((_e315 * _e429) + ((_e414 * _e423) + (_e418 * _e410)))), 0.000001f);
            let _e442 = uniform_struct_0_1_.f4_.x;
            let _e447 = uniform_struct_0_1_.f5_.x;
            let _e453 = uniform_struct_0_1_.f6_.x;
            let _e459 = uniform_struct_0_1_.f7_.x;
            let _e465 = uniform_struct_0_1_.f4_.y;
            let _e470 = uniform_struct_0_1_.f5_.y;
            let _e476 = uniform_struct_0_1_.f6_.y;
            let _e482 = uniform_struct_0_1_.f7_.y;
            let _e488 = uniform_struct_0_1_.f4_.z;
            let _e493 = uniform_struct_0_1_.f5_.z;
            let _e499 = uniform_struct_0_1_.f6_.z;
            let _e505 = uniform_struct_0_1_.f7_.z;
            let _e515 = ((uv.x * 2f) + -1f);
            let _e519 = (1f - (((f32(select(select(_e343, _e339, (_e380 | _e375)), _e343, _e364)) + 0.5f) / _e16) * 2f));
            let _e523 = uniform_struct_0_1_.f4_.w;
            let _e528 = uniform_struct_0_1_.f5_.w;
            let _e534 = uniform_struct_0_1_.f6_.w;
            let _e540 = uniform_struct_0_1_.f7_.w;
            let _e543 = max((_e540 + (((_e515 * _e523) + (_e519 * _e528)) + (_e383 * _e534))), 0.000001f);
            let _e547 = uniform_struct_0_1_.f4_.x;
            let _e552 = uniform_struct_0_1_.f5_.x;
            let _e558 = uniform_struct_0_1_.f6_.x;
            let _e564 = uniform_struct_0_1_.f7_.x;
            let _e570 = uniform_struct_0_1_.f4_.y;
            let _e575 = uniform_struct_0_1_.f5_.y;
            let _e581 = uniform_struct_0_1_.f6_.y;
            let _e587 = uniform_struct_0_1_.f7_.y;
            let _e593 = uniform_struct_0_1_.f4_.z;
            let _e598 = uniform_struct_0_1_.f5_.z;
            let _e604 = uniform_struct_0_1_.f6_.z;
            let _e610 = uniform_struct_0_1_.f7_.z;
            let _e614 = (_e334 * (((_e459 + (((_e410 * _e442) + (_e414 * _e447)) + (_e315 * _e453))) / _e438) - _e105));
            let _e616 = (_e334 * (((_e482 + (((_e410 * _e465) + (_e414 * _e470)) + (_e315 * _e476))) / _e438) - _e128));
            let _e618 = (_e334 * (((_e505 + (((_e410 * _e488) + (_e414 * _e493)) + (_e315 * _e499))) / _e438) - _e151));
            let _e620 = (_e402 * (((_e564 + (((_e515 * _e547) + (_e519 * _e552)) + (_e383 * _e558))) / _e543) - _e105));
            let _e622 = (_e402 * (((_e587 + (((_e515 * _e570) + (_e519 * _e575)) + (_e383 * _e581))) / _e543) - _e128));
            let _e624 = (_e402 * (((_e610 + (((_e515 * _e593) + (_e519 * _e598)) + (_e383 * _e604))) / _e543) - _e151));
            let _e641 = (((cross(vec3<f32>(_e614, _e616, _e618), vec3<f32>(_e620, _e622, _e624)).x * cross(vec3<f32>(_e614, _e616, _e618), vec3<f32>(_e620, _e622, _e624)).x) + (cross(vec3<f32>(_e614, _e616, _e618), vec3<f32>(_e620, _e622, _e624)).y * cross(vec3<f32>(_e614, _e616, _e618), vec3<f32>(_e620, _e622, _e624)).y)) + (cross(vec3<f32>(_e614, _e616, _e618), vec3<f32>(_e620, _e622, _e624)).z * cross(vec3<f32>(_e614, _e616, _e618), vec3<f32>(_e620, _e622, _e624)).z));
            let _e643 = (_e641 > 0.000000000000000000000000000001f);
            if _e643 {
                inverse_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e641));
            } else {
                inverse_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e651 = inverse_u002e_sroa_u002e_0_u002e_0_;
            let _e652 = (cross(vec3<f32>(_e614, _e616, _e618), vec3<f32>(_e620, _e622, _e624)).x * _e651);
            if _e643 {
                inverse_u002e_sroa_u002e_0_u002e_0_1 = (1f / sqrt(_e641));
            } else {
                inverse_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            }
            let _e660 = inverse_u002e_sroa_u002e_0_u002e_0_1;
            let _e661 = (cross(vec3<f32>(_e614, _e616, _e618), vec3<f32>(_e620, _e622, _e624)).y * _e660);
            if _e643 {
                inverse_u002e_sroa_u002e_0_u002e_0_2 = (1f / sqrt(_e641));
            } else {
                inverse_u002e_sroa_u002e_0_u002e_0_2 = 0f;
            }
            let _e669 = inverse_u002e_sroa_u002e_0_u002e_0_2;
            let _e670 = (cross(vec3<f32>(_e614, _e616, _e618), vec3<f32>(_e620, _e622, _e624)).z * _e669);
            let _e692 = storage_0_2_[(_e153 + 22u)];
            let _e709 = ((_e217 * 0.5f) + 0.5f);
            let _e713 = (0.5f - (_e223 * 0.5f));
            let _e718 = textureSampleLevel(tex_0_3_, sampler_0_6_, vec2<f32>(_e709, _e713), 0f);
            let _e726 = storage_0_2_[(_e153 + 19u)];
            let _e731 = (_e42 * ((_e240 * (smoothstep(0f, 0.15f, (1f - _e234)) * (_e718.w * _e726))) * select(1f, 0f, (_e643 & !(((abs((((_e652 * normalize(vec3<f32>(_e166, _e181, _e196)).x) + (_e661 * normalize(vec3<f32>(_e166, _e181, _e196)).y)) + (_e670 * normalize(vec3<f32>(_e166, _e181, _e196)).z))) + 0.0001f) >= _e692))))));
            let _e735 = select(_e731, 0f, (_e731 < 0f));
            let _e739 = select(_e735, 1f, (_e735 > 1f));
            if (_e739 == 0f) {
                discard;
            } else {
                let _e755 = (((_e652 * normalize(vec3<f32>(_e156, _e171, _e186)).x) + (_e661 * normalize(vec3<f32>(_e156, _e171, _e186)).y)) + (_e670 * normalize(vec3<f32>(_e156, _e171, _e186)).z));
                let _e757 = (normalize(vec3<f32>(_e156, _e171, _e186)).x - (_e652 * _e755));
                let _e759 = (normalize(vec3<f32>(_e156, _e171, _e186)).y - (_e661 * _e755));
                let _e761 = (normalize(vec3<f32>(_e156, _e171, _e186)).z - (_e670 * _e755));
                let _e766 = ((_e761 * _e761) + ((_e757 * _e757) + (_e759 * _e759)));
                if (_e766 > 0.000000000000000000000000000001f) {
                    t_inverse_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e766));
                } else {
                    t_inverse_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
                let _e776 = t_inverse_u002e_sroa_u002e_0_u002e_0_;
                let _e777 = (_e757 * _e776);
                let _e778 = (_e759 * _e776);
                let _e779 = (_e761 * _e776);
                let _e792 = vec2<f32>(_e709, _e713);
                let _e796 = textureSampleLevel(tex_0_5_, sampler_0_6_, _e792, 0f);
                let _e804 = storage_0_2_[(_e153 + 23u)];
                let _e809 = (((_e796.x * 2f) + -1f) * _e804);
                let _e814 = (_e804 * ((_e796.y * 2f) + -1f));
                let _e822 = sqrt(max(((1f - (_e809 * _e809)) - (_e814 * _e814)), 0f));
                let _e827 = ((_e652 * _e822) + ((_e777 * _e809) + (cross(vec3<f32>(_e652, _e661, _e670), vec3<f32>(_e777, _e778, _e779)).x * _e814)));
                let _e832 = ((_e661 * _e822) + ((_e778 * _e809) + (cross(vec3<f32>(_e652, _e661, _e670), vec3<f32>(_e777, _e778, _e779)).y * _e814)));
                let _e837 = ((_e670 * _e822) + ((_e779 * _e809) + (cross(vec3<f32>(_e652, _e661, _e670), vec3<f32>(_e777, _e778, _e779)).z * _e814)));
                let _e842 = ((abs(_e827) + abs(_e832)) + abs(_e837));
                let _e843 = (_e827 / _e842);
                let _e844 = (_e832 / _e842);
                let _e854 = (_e837 < 0f);
                let _e856 = (1f - abs(_e843));
                let _e860 = (1f - abs(_e844));
                let _e867 = textureSampleLevel(tex_0_3_, sampler_0_6_, _e792, 0f);
                let _e875 = textureSampleLevel(tex_0_4_, sampler_0_6_, _e792, 0f);
                let _e881 = storage_0_2_[(_e153 + 16u)];
                let _e887 = storage_0_2_[(_e153 + 17u)];
                let _e893 = storage_0_2_[(_e153 + 18u)];
                let _e897 = storage_0_2_[(_e153 + 20u)];
                let _e898 = (_e875.y * _e897);
                let _e902 = select(_e898, 0f, (_e898 < 0f));
                let _e911 = storage_0_2_[(_e153 + 21u)];
                let _e912 = (_e875.z * _e911);
                let _e916 = select(_e912, 0f, (_e912 < 0f));
                fragment_out.o0_ = vec4<f32>((_e867.x * _e881), (_e867.y * _e887), (_e867.z * _e893), _e739);
                fragment_out.o4_ = vec4<f32>(select(_e902, 1f, (_e902 > 1f)), select(_e916, 1f, (_e916 > 1f)), 0f, _e739);
                fragment_out.o1_ = vec4<f32>(select(_e843, select(_e860, -(_e860), !((_e843 >= 0f))), _e854), select(_e844, select(_e856, -(_e856), !((_e844 >= 0f))), _e854), 0f, select(0f, _e739, (_e804 > 0f)));
            }
        }
    }
    let _e937 = fragment_out;
    return _e937;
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
