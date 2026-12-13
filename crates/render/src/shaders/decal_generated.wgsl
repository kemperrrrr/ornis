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
    let _e26 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e21)), 0i);
    let _e31 = select(0f, 1f, (_e26 < 1f));
    let _e32 = f32(_e15);
    let _e36 = f32(_e21);
    let _e43 = ((((_e32 + 0.5f) / _e10) * 2f) + -1f);
    let _e47 = (1f - (((_e36 + 0.5f) / _e16) * 2f));
    let _e51 = uniform_struct_0_1_.f4_.w;
    let _e56 = uniform_struct_0_1_.f5_.w;
    let _e62 = uniform_struct_0_1_.f6_.w;
    let _e68 = uniform_struct_0_1_.f7_.w;
    let _e71 = max((_e68 + ((_e26 * _e62) + ((_e51 * _e43) + (_e56 * _e47)))), 0.000001f);
    let _e75 = uniform_struct_0_1_.f4_.x;
    let _e80 = uniform_struct_0_1_.f5_.x;
    let _e86 = uniform_struct_0_1_.f6_.x;
    let _e92 = uniform_struct_0_1_.f7_.x;
    let _e94 = ((_e92 + ((_e26 * _e86) + ((_e75 * _e43) + (_e80 * _e47)))) / _e71);
    let _e98 = uniform_struct_0_1_.f4_.y;
    let _e103 = uniform_struct_0_1_.f5_.y;
    let _e109 = uniform_struct_0_1_.f6_.y;
    let _e115 = uniform_struct_0_1_.f7_.y;
    let _e117 = ((_e115 + (((_e43 * _e98) + (_e47 * _e103)) + (_e26 * _e109))) / _e71);
    let _e121 = uniform_struct_0_1_.f4_.z;
    let _e126 = uniform_struct_0_1_.f5_.z;
    let _e132 = uniform_struct_0_1_.f6_.z;
    let _e138 = uniform_struct_0_1_.f7_.z;
    let _e140 = ((_e138 + (((_e43 * _e121) + (_e47 * _e126)) + (_e26 * _e132))) / _e71);
    let _e142 = (in1_ * 28u);
    let _e145 = storage_0_2_[_e142];
    let _e150 = storage_0_2_[(_e142 | 1u)];
    let _e155 = storage_0_2_[(_e142 | 2u)];
    let _e160 = storage_0_2_[(_e142 + 4u)];
    let _e165 = storage_0_2_[(_e142 + 5u)];
    let _e170 = storage_0_2_[(_e142 + 6u)];
    let _e175 = storage_0_2_[(_e142 + 8u)];
    let _e180 = storage_0_2_[(_e142 + 9u)];
    let _e185 = storage_0_2_[(_e142 + 10u)];
    let _e190 = storage_0_2_[(_e142 + 12u)];
    let _e195 = storage_0_2_[(_e142 + 13u)];
    let _e200 = storage_0_2_[(_e142 + 14u)];
    let _e206 = ((((_e94 * _e145) + (_e117 * _e160)) + (_e140 * _e175)) + _e190);
    let _e212 = ((((_e94 * _e150) + (_e117 * _e165)) + (_e140 * _e180)) + _e195);
    let _e223 = max(max(abs(_e206), abs(_e212)), abs(((((_e94 * _e155) + (_e117 * _e170)) + (_e140 * _e185)) + _e200)));
    let _e229 = select(1f, 0f, !((_e223 <= 1f)));
    if ((_e31 * _e229) == 0f) {
        discard;
    } else {
        let _e238 = textureLoad(tex_0_7_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e21)), 0i);
        let _e246 = storage_0_2_[(_e142 + 24u)];
        if (((1u << ((_e238.x >> 12u) & 31u)) & u32(_e246)) == 0u) {
            discard;
        } else {
            let _e259 = u32(max((_e32 + -1f), 0f));
            let _e263 = u32(min((_e32 + 1f), _e13));
            let _e269 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e259), bitcast<i32>(_e21)), 0i);
            let _e274 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e263), bitcast<i32>(_e21)), 0i);
            let _e281 = (abs((_e269 - _e26)) < abs((_e274 - _e26)));
            if (_e269 < 1f) {
                if (_e274 < 1f) {
                    depth_left_u002e_sroa_u002e_0_u002e_0_ = select(_e274, _e269, _e281);
                    left_x_u002e_sroa_u002e_0_u002e_2_ = select(_e263, _e259, _e281);
                } else {
                    depth_left_u002e_sroa_u002e_0_u002e_0_ = _e269;
                    left_x_u002e_sroa_u002e_0_u002e_2_ = _e259;
                }
            } else {
                depth_left_u002e_sroa_u002e_0_u002e_0_ = _e274;
                left_x_u002e_sroa_u002e_0_u002e_2_ = _e263;
            }
            let _e293 = depth_left_u002e_sroa_u002e_0_u002e_0_;
            let _e295 = left_x_u002e_sroa_u002e_0_u002e_2_;
            let _e300 = select(0f, 1f, (_e293 < 1f));
            let _e305 = u32(max((_e36 + -1f), 0f));
            let _e309 = u32(min((_e36 + 1f), _e19));
            let _e315 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e305)), 0i);
            let _e320 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e309)), 0i);
            let _e327 = (abs((_e315 - _e26)) < abs((_e320 - _e26)));
            if (_e315 < 1f) {
                if (_e320 < 1f) {
                    depth_up_u002e_sroa_u002e_0_u002e_0_ = select(_e320, _e315, _e327);
                    up_y_u002e_sroa_u002e_0_u002e_2_ = select(_e309, _e305, _e327);
                } else {
                    depth_up_u002e_sroa_u002e_0_u002e_0_ = _e315;
                    up_y_u002e_sroa_u002e_0_u002e_2_ = _e305;
                }
            } else {
                depth_up_u002e_sroa_u002e_0_u002e_0_ = _e320;
                up_y_u002e_sroa_u002e_0_u002e_2_ = _e309;
            }
            let _e339 = depth_up_u002e_sroa_u002e_0_u002e_0_;
            let _e341 = up_y_u002e_sroa_u002e_0_u002e_2_;
            let _e346 = select(0f, 1f, (_e339 < 1f));
            let _e354 = ((((f32(_e295) + 0.5f) / _e10) * 2f) + -1f);
            let _e358 = (1f - (uv.y * 2f));
            let _e362 = uniform_struct_0_1_.f4_.w;
            let _e367 = uniform_struct_0_1_.f5_.w;
            let _e373 = uniform_struct_0_1_.f6_.w;
            let _e379 = uniform_struct_0_1_.f7_.w;
            let _e382 = max((_e379 + (((_e354 * _e362) + (_e358 * _e367)) + (_e293 * _e373))), 0.000001f);
            let _e386 = uniform_struct_0_1_.f4_.x;
            let _e391 = uniform_struct_0_1_.f5_.x;
            let _e397 = uniform_struct_0_1_.f6_.x;
            let _e403 = uniform_struct_0_1_.f7_.x;
            let _e409 = uniform_struct_0_1_.f4_.y;
            let _e414 = uniform_struct_0_1_.f5_.y;
            let _e420 = uniform_struct_0_1_.f6_.y;
            let _e426 = uniform_struct_0_1_.f7_.y;
            let _e432 = uniform_struct_0_1_.f4_.z;
            let _e437 = uniform_struct_0_1_.f5_.z;
            let _e443 = uniform_struct_0_1_.f6_.z;
            let _e449 = uniform_struct_0_1_.f7_.z;
            let _e459 = ((uv.x * 2f) + -1f);
            let _e463 = (1f - (((f32(_e341) + 0.5f) / _e16) * 2f));
            let _e467 = uniform_struct_0_1_.f4_.w;
            let _e472 = uniform_struct_0_1_.f5_.w;
            let _e478 = uniform_struct_0_1_.f6_.w;
            let _e484 = uniform_struct_0_1_.f7_.w;
            let _e487 = max((_e484 + (((_e459 * _e467) + (_e463 * _e472)) + (_e339 * _e478))), 0.000001f);
            let _e491 = uniform_struct_0_1_.f4_.x;
            let _e496 = uniform_struct_0_1_.f5_.x;
            let _e502 = uniform_struct_0_1_.f6_.x;
            let _e508 = uniform_struct_0_1_.f7_.x;
            let _e514 = uniform_struct_0_1_.f4_.y;
            let _e519 = uniform_struct_0_1_.f5_.y;
            let _e525 = uniform_struct_0_1_.f6_.y;
            let _e531 = uniform_struct_0_1_.f7_.y;
            let _e537 = uniform_struct_0_1_.f4_.z;
            let _e542 = uniform_struct_0_1_.f5_.z;
            let _e548 = uniform_struct_0_1_.f6_.z;
            let _e554 = uniform_struct_0_1_.f7_.z;
            let _e558 = (_e300 * (((_e403 + (((_e354 * _e386) + (_e358 * _e391)) + (_e293 * _e397))) / _e382) - _e94));
            let _e560 = (_e300 * (((_e426 + (((_e354 * _e409) + (_e358 * _e414)) + (_e293 * _e420))) / _e382) - _e117));
            let _e562 = (_e300 * (((_e449 + (((_e354 * _e432) + (_e358 * _e437)) + (_e293 * _e443))) / _e382) - _e140));
            let _e564 = (_e346 * (((_e508 + (((_e459 * _e491) + (_e463 * _e496)) + (_e339 * _e502))) / _e487) - _e94));
            let _e566 = (_e346 * (((_e531 + (((_e459 * _e514) + (_e463 * _e519)) + (_e339 * _e525))) / _e487) - _e117));
            let _e568 = (_e346 * (((_e554 + (((_e459 * _e537) + (_e463 * _e542)) + (_e339 * _e548))) / _e487) - _e140));
            let _e585 = (((cross(vec3<f32>(_e558, _e560, _e562), vec3<f32>(_e564, _e566, _e568)).x * cross(vec3<f32>(_e558, _e560, _e562), vec3<f32>(_e564, _e566, _e568)).x) + (cross(vec3<f32>(_e558, _e560, _e562), vec3<f32>(_e564, _e566, _e568)).y * cross(vec3<f32>(_e558, _e560, _e562), vec3<f32>(_e564, _e566, _e568)).y)) + (cross(vec3<f32>(_e558, _e560, _e562), vec3<f32>(_e564, _e566, _e568)).z * cross(vec3<f32>(_e558, _e560, _e562), vec3<f32>(_e564, _e566, _e568)).z));
            let _e587 = (_e585 > 0.000000000000000000000000000001f);
            if _e587 {
                inverse_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e585));
            } else {
                inverse_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e595 = inverse_u002e_sroa_u002e_0_u002e_0_;
            let _e596 = (cross(vec3<f32>(_e558, _e560, _e562), vec3<f32>(_e564, _e566, _e568)).x * _e595);
            if _e587 {
                inverse_u002e_sroa_u002e_0_u002e_0_1 = (1f / sqrt(_e585));
            } else {
                inverse_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            }
            let _e604 = inverse_u002e_sroa_u002e_0_u002e_0_1;
            let _e605 = (cross(vec3<f32>(_e558, _e560, _e562), vec3<f32>(_e564, _e566, _e568)).y * _e604);
            if _e587 {
                inverse_u002e_sroa_u002e_0_u002e_0_2 = (1f / sqrt(_e585));
            } else {
                inverse_u002e_sroa_u002e_0_u002e_0_2 = 0f;
            }
            let _e613 = inverse_u002e_sroa_u002e_0_u002e_0_2;
            let _e614 = (cross(vec3<f32>(_e558, _e560, _e562), vec3<f32>(_e564, _e566, _e568)).z * _e613);
            let _e636 = storage_0_2_[(_e142 + 22u)];
            let _e653 = ((_e206 * 0.5f) + 0.5f);
            let _e657 = (0.5f - (_e212 * 0.5f));
            let _e662 = textureSampleLevel(tex_0_3_, sampler_0_6_, vec2<f32>(_e653, _e657), 0f);
            let _e670 = storage_0_2_[(_e142 + 19u)];
            let _e675 = (_e31 * ((_e229 * (smoothstep(0f, 0.15f, (1f - _e223)) * (_e662.w * _e670))) * select(1f, 0f, (_e587 & !(((abs((((_e596 * normalize(vec3<f32>(_e155, _e170, _e185)).x) + (_e605 * normalize(vec3<f32>(_e155, _e170, _e185)).y)) + (_e614 * normalize(vec3<f32>(_e155, _e170, _e185)).z))) + 0.0001f) >= _e636))))));
            let _e679 = select(_e675, 0f, (_e675 < 0f));
            let _e683 = select(_e679, 1f, (_e679 > 1f));
            if (_e683 == 0f) {
                discard;
            } else {
                let _e699 = (((_e596 * normalize(vec3<f32>(_e145, _e160, _e175)).x) + (_e605 * normalize(vec3<f32>(_e145, _e160, _e175)).y)) + (_e614 * normalize(vec3<f32>(_e145, _e160, _e175)).z));
                let _e701 = (normalize(vec3<f32>(_e145, _e160, _e175)).x - (_e596 * _e699));
                let _e703 = (normalize(vec3<f32>(_e145, _e160, _e175)).y - (_e605 * _e699));
                let _e705 = (normalize(vec3<f32>(_e145, _e160, _e175)).z - (_e614 * _e699));
                let _e710 = ((_e705 * _e705) + ((_e701 * _e701) + (_e703 * _e703)));
                if (_e710 > 0.000000000000000000000000000001f) {
                    t_inverse_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e710));
                } else {
                    t_inverse_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
                let _e720 = t_inverse_u002e_sroa_u002e_0_u002e_0_;
                let _e721 = (_e701 * _e720);
                let _e722 = (_e703 * _e720);
                let _e723 = (_e705 * _e720);
                let _e736 = vec2<f32>(_e653, _e657);
                let _e740 = textureSampleLevel(tex_0_5_, sampler_0_6_, _e736, 0f);
                let _e748 = storage_0_2_[(_e142 + 23u)];
                let _e753 = (((_e740.x * 2f) + -1f) * _e748);
                let _e758 = (_e748 * ((_e740.y * 2f) + -1f));
                let _e766 = sqrt(max(((1f - (_e753 * _e753)) - (_e758 * _e758)), 0f));
                let _e771 = ((_e596 * _e766) + ((_e721 * _e753) + (cross(vec3<f32>(_e596, _e605, _e614), vec3<f32>(_e721, _e722, _e723)).x * _e758)));
                let _e776 = ((_e605 * _e766) + ((_e722 * _e753) + (cross(vec3<f32>(_e596, _e605, _e614), vec3<f32>(_e721, _e722, _e723)).y * _e758)));
                let _e781 = ((_e614 * _e766) + ((_e723 * _e753) + (cross(vec3<f32>(_e596, _e605, _e614), vec3<f32>(_e721, _e722, _e723)).z * _e758)));
                let _e786 = ((abs(_e771) + abs(_e776)) + abs(_e781));
                let _e787 = (_e771 / _e786);
                let _e788 = (_e776 / _e786);
                let _e798 = (_e781 < 0f);
                let _e800 = (1f - abs(_e787));
                let _e804 = (1f - abs(_e788));
                let _e811 = textureSampleLevel(tex_0_3_, sampler_0_6_, _e736, 0f);
                let _e819 = textureSampleLevel(tex_0_4_, sampler_0_6_, _e736, 0f);
                let _e825 = storage_0_2_[(_e142 + 16u)];
                let _e831 = storage_0_2_[(_e142 + 17u)];
                let _e837 = storage_0_2_[(_e142 + 18u)];
                let _e841 = storage_0_2_[(_e142 + 20u)];
                let _e842 = (_e819.y * _e841);
                let _e846 = select(_e842, 0f, (_e842 < 0f));
                let _e855 = storage_0_2_[(_e142 + 21u)];
                let _e856 = (_e819.z * _e855);
                let _e860 = select(_e856, 0f, (_e856 < 0f));
                fragment_out.o0_ = vec4<f32>((_e811.x * _e825), (_e811.y * _e831), (_e811.z * _e837), _e683);
                fragment_out.o4_ = vec4<f32>(select(_e846, 1f, (_e846 > 1f)), select(_e860, 1f, (_e860 > 1f)), 0f, _e683);
                fragment_out.o1_ = vec4<f32>(select(_e787, select(_e804, -(_e804), !((_e787 >= 0f))), _e798), select(_e788, select(_e800, -(_e800), !((_e788 >= 0f))), _e798), 0f, select(0f, _e683, (_e748 > 0f)));
            }
        }
    }
    let _e881 = fragment_out;
    return _e881;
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
