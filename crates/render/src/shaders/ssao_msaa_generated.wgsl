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
    f0_: f32,
    f1_: f32,
    f2_: f32,
    f3_: f32,
}

@group(0) @binding(0)
var tex_0_0_: texture_depth_multisampled_2d;
@group(0) @binding(2)
var<uniform> uniform_struct_0_2_: UniformStruct0_;
@group(0) @binding(1)
var tex_0_1_: texture_multisampled_2d<f32>;
@group(0) @binding(3)
var<uniform> uniform_struct_0_3_: UniformStruct1_;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var fragment_out: vec4<f32>;
    var index_u002e_sroa_u002e_0_: u32;
    var occluded_u002e_sroa_u002e_0_: f32;
    var out_u002e_8_: f32;

    let _e5 = textureDimensions(tex_0_0_);
    let _e8 = f32(bitcast<i32>(_e5.x));
    let _e11 = f32(bitcast<i32>(_e5.y));
    let _e13 = u32((uv.x * _e8));
    let _e15 = u32((uv.y * _e11));
    let _e20 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e13), bitcast<i32>(_e15)), 0u);
    let _e24 = uniform_struct_0_2_.f8_.w;
    if select((_e20 >= 1f), (_e20 <= 0f), (_e24 < 0.5f)) {
        fragment_out = vec4<f32>(1f, 1f, 1f, 1f);
    } else {
        let _e43 = textureLoad(tex_0_1_, vec2<i32>(bitcast<i32>(_e13), bitcast<i32>(_e15)), 0u);
        let _e49 = textureLoad(tex_0_1_, vec2<i32>(bitcast<i32>(_e13), bitcast<i32>(_e15)), 0u);
        let _e55 = ((1f - abs(_e43.x)) - abs(_e49.y));
        let _e58 = max(-(_e55), 0f);
        let _e62 = -(_e58);
        let _e64 = (_e43.x + select(_e62, _e58, !((_e43.x >= 0f))));
        let _e69 = (_e49.y + select(_e62, _e58, !((_e49.y >= 0f))));
        let _e82 = ((uv.x * 2f) + -1f);
        let _e86 = (1f - (uv.y * 2f));
        let _e90 = uniform_struct_0_2_.f4_.x;
        let _e95 = uniform_struct_0_2_.f5_.x;
        let _e101 = uniform_struct_0_2_.f6_.x;
        let _e107 = uniform_struct_0_2_.f7_.x;
        let _e112 = uniform_struct_0_2_.f4_.w;
        let _e117 = uniform_struct_0_2_.f5_.w;
        let _e123 = uniform_struct_0_2_.f6_.w;
        let _e129 = uniform_struct_0_2_.f7_.w;
        let _e135 = uniform_struct_0_2_.f4_.y;
        let _e140 = uniform_struct_0_2_.f5_.y;
        let _e146 = uniform_struct_0_2_.f6_.y;
        let _e152 = uniform_struct_0_2_.f7_.y;
        let _e157 = uniform_struct_0_2_.f4_.w;
        let _e162 = uniform_struct_0_2_.f5_.w;
        let _e168 = uniform_struct_0_2_.f6_.w;
        let _e174 = uniform_struct_0_2_.f7_.w;
        let _e180 = uniform_struct_0_2_.f4_.z;
        let _e185 = uniform_struct_0_2_.f5_.z;
        let _e191 = uniform_struct_0_2_.f6_.z;
        let _e197 = uniform_struct_0_2_.f7_.z;
        let _e202 = uniform_struct_0_2_.f4_.w;
        let _e207 = uniform_struct_0_2_.f5_.w;
        let _e213 = uniform_struct_0_2_.f6_.w;
        let _e219 = uniform_struct_0_2_.f7_.w;
        let _e244 = (cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).z + 0.000001f);
        let _e278 = (fract((fract(dot(vec2<f32>(f32(_e13), f32(_e15)), vec2<f32>(0.06711056f, 0.00583715f))) * 52.982918f)) * 6.2831855f);
        let _e279 = cos(_e278);
        let _e280 = sin(_e278);
        let _e283 = uniform_struct_0_3_.f0_;
        let _e286 = uniform_struct_0_3_.f1_;
        let _e289 = uniform_struct_0_3_.f2_;
        occluded_u002e_sroa_u002e_0_ = 0f;
        index_u002e_sroa_u002e_0_ = 0u;
        loop {
            let _e301 = occluded_u002e_sroa_u002e_0_;
            let _e303 = index_u002e_sroa_u002e_0_;
            let _e306 = (f32(_e303) + 0.5f);
            let _e308 = (_e306 * 0.125f);
            let _e310 = (_e306 * 2.399963f);
            let _e312 = (_e308 * cos(_e310));
            let _e314 = (_e308 * sin(_e310));
            let _e317 = ((_e279 * _e312) - (_e280 * _e314));
            let _e320 = ((_e280 * _e312) + (_e279 * _e314));
            let _e324 = ((normalize(vec3<f32>(_e64, _e69, _e55)).x * 0.75f) + ((normalize(vec3<f32>(cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).x, cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).y, _e244)).x * _e317) + (cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(normalize(vec3<f32>(cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).x, cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).y, _e244)).x, normalize(vec3<f32>(cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).x, cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).y, _e244)).y, normalize(vec3<f32>(cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).x, cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).y, _e244)).z)).x * _e320)));
            let _e328 = ((normalize(vec3<f32>(_e64, _e69, _e55)).y * 0.75f) + ((normalize(vec3<f32>(cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).x, cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).y, _e244)).y * _e317) + (cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(normalize(vec3<f32>(cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).x, cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).y, _e244)).x, normalize(vec3<f32>(cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).x, cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).y, _e244)).y, normalize(vec3<f32>(cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).x, cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).y, _e244)).z)).y * _e320)));
            let _e332 = ((normalize(vec3<f32>(_e64, _e69, _e55)).z * 0.75f) + ((normalize(vec3<f32>(cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).x, cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).y, _e244)).z * _e317) + (cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(normalize(vec3<f32>(cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).x, cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).y, _e244)).x, normalize(vec3<f32>(cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).x, cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).y, _e244)).y, normalize(vec3<f32>(cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).x, cross(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(0f, 1f, 0f)).y, _e244)).z)).z * _e320)));
            let _e343 = (((_e107 + (((_e82 * _e90) + (_e86 * _e95)) + (_e20 * _e101))) / (_e129 + (((_e82 * _e112) + (_e86 * _e117)) + (_e20 * _e123)))) + (_e283 * normalize(vec3<f32>(_e324, _e328, _e332)).x));
            let _e345 = (((_e152 + (((_e82 * _e135) + (_e86 * _e140)) + (_e20 * _e146))) / (_e174 + (((_e82 * _e157) + (_e86 * _e162)) + (_e20 * _e168)))) + (_e283 * normalize(vec3<f32>(_e324, _e328, _e332)).y));
            let _e347 = (((_e197 + (((_e82 * _e180) + (_e86 * _e185)) + (_e20 * _e191))) / (_e219 + (((_e82 * _e202) + (_e86 * _e207)) + (_e20 * _e213)))) + (_e283 * normalize(vec3<f32>(_e324, _e328, _e332)).z));
            let _e351 = uniform_struct_0_2_.f0_.w;
            let _e356 = uniform_struct_0_2_.f1_.w;
            let _e362 = uniform_struct_0_2_.f2_.w;
            let _e368 = uniform_struct_0_2_.f3_.w;
            let _e371 = max((_e368 + (((_e343 * _e351) + (_e345 * _e356)) + (_e347 * _e362))), 0.000001f);
            let _e375 = uniform_struct_0_2_.f0_.z;
            let _e380 = uniform_struct_0_2_.f1_.z;
            let _e386 = uniform_struct_0_2_.f2_.z;
            let _e392 = uniform_struct_0_2_.f3_.z;
            let _e394 = ((_e392 + (((_e343 * _e375) + (_e345 * _e380)) + (_e347 * _e386))) / _e371);
            let _e398 = uniform_struct_0_2_.f8_.w;
            if ((_e394 > 1f) | ((_e398 < 0.5f) & (_e394 < 0f))) {
                _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
            } else {
                let _e412 = uniform_struct_0_2_.f0_.x;
                let _e417 = uniform_struct_0_2_.f1_.x;
                let _e423 = uniform_struct_0_2_.f2_.x;
                let _e429 = uniform_struct_0_2_.f3_.x;
                let _e435 = ((((_e429 + (((_e343 * _e412) + (_e345 * _e417)) + (_e347 * _e423))) / _e371) * 0.5f) + 0.5f);
                let _e439 = uniform_struct_0_2_.f0_.y;
                let _e444 = uniform_struct_0_2_.f1_.y;
                let _e450 = uniform_struct_0_2_.f2_.y;
                let _e456 = uniform_struct_0_2_.f3_.y;
                let _e462 = (0.5f - (((_e456 + (((_e343 * _e439) + (_e345 * _e444)) + (_e347 * _e450))) / _e371) * 0.5f));
                if ((_e462 > 1f) | (((_e435 < 0f) | (_e435 > 1f)) | (_e462 < 0f))) {
                    _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                } else {
                    let _e485 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(u32((_e435 * _e8))), bitcast<i32>(u32((_e462 * _e11)))), 0u);
                    let _e489 = uniform_struct_0_2_.f8_.w;
                    if select((_e485 >= 1f), (_e485 <= 0f), (_e489 < 0.5f)) {
                        _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    } else {
                        let _e502 = ((_e435 * 2f) + -1f);
                        let _e506 = (1f - (_e462 * 2f));
                        let _e510 = uniform_struct_0_2_.f4_.x;
                        let _e515 = uniform_struct_0_2_.f5_.x;
                        let _e521 = uniform_struct_0_2_.f6_.x;
                        let _e527 = uniform_struct_0_2_.f7_.x;
                        let _e532 = uniform_struct_0_2_.f4_.w;
                        let _e537 = uniform_struct_0_2_.f5_.w;
                        let _e543 = uniform_struct_0_2_.f6_.w;
                        let _e549 = uniform_struct_0_2_.f7_.w;
                        let _e551 = ((_e527 + (((_e502 * _e510) + (_e506 * _e515)) + (_e485 * _e521))) / (_e549 + (((_e502 * _e532) + (_e506 * _e537)) + (_e485 * _e543))));
                        let _e555 = uniform_struct_0_2_.f4_.y;
                        let _e560 = uniform_struct_0_2_.f5_.y;
                        let _e566 = uniform_struct_0_2_.f6_.y;
                        let _e572 = uniform_struct_0_2_.f7_.y;
                        let _e577 = uniform_struct_0_2_.f4_.w;
                        let _e582 = uniform_struct_0_2_.f5_.w;
                        let _e588 = uniform_struct_0_2_.f6_.w;
                        let _e594 = uniform_struct_0_2_.f7_.w;
                        let _e596 = ((_e572 + (((_e502 * _e555) + (_e506 * _e560)) + (_e485 * _e566))) / (_e594 + (((_e502 * _e577) + (_e506 * _e582)) + (_e485 * _e588))));
                        let _e600 = uniform_struct_0_2_.f4_.z;
                        let _e605 = uniform_struct_0_2_.f5_.z;
                        let _e611 = uniform_struct_0_2_.f6_.z;
                        let _e617 = uniform_struct_0_2_.f7_.z;
                        let _e622 = uniform_struct_0_2_.f4_.w;
                        let _e627 = uniform_struct_0_2_.f5_.w;
                        let _e633 = uniform_struct_0_2_.f6_.w;
                        let _e639 = uniform_struct_0_2_.f7_.w;
                        let _e641 = ((_e617 + (((_e502 * _e600) + (_e506 * _e605)) + (_e485 * _e611))) / (_e639 + (((_e502 * _e622) + (_e506 * _e627)) + (_e485 * _e633))));
                        let _e646 = length(vec3<f32>((_e343 - _e551), (_e345 - _e596), (_e347 - _e641)));
                        if (_e646 < 0.000001f) {
                            _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        } else {
                            let _e654 = uniform_struct_0_2_.f8_.x;
                            let _e658 = uniform_struct_0_2_.f8_.y;
                            let _e662 = uniform_struct_0_2_.f8_.z;
                            if !((length(vec3<f32>((_e654 - _e551), (_e658 - _e596), (_e662 - _e641))) >= (length(vec3<f32>((_e654 - _e343), (_e658 - _e345), (_e662 - _e347))) - _e289))) {
                                _0_u002e_sroa_u002e_0_u002e_0_ = max((1f - (_e646 / _e283)), 0f);
                            } else {
                                _0_u002e_sroa_u002e_0_u002e_0_ = 0f;
                            }
                        }
                    }
                }
            }
            let _e685 = _0_u002e_sroa_u002e_0_u002e_0_;
            let _e686 = (_e301 + _e685);
            out_u002e_8_ = _e686;
            let _e689 = (_e303 + 1u);
            if (_e689 == 8u) {
                break;
            } else {
                occluded_u002e_sroa_u002e_0_ = _e686;
                index_u002e_sroa_u002e_0_ = _e689;
                continue;
            }
        }
        let _e695 = out_u002e_8_;
        let _e703 = clamp((1f - (_e286 * (_e695 * 0.125f))), 0f, 1f);
        fragment_out = vec4<f32>(_e703, _e703, _e703, 1f);
    }
    let _e708 = fragment_out;
    return _e708;
}
