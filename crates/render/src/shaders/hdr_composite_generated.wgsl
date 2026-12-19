struct UniformStruct0_ {
    f0_: f32,
    f1_: f32,
    f2_: u32,
    f3_: f32,
}

struct UniformStruct2_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: vec4<f32>,
    f5_: vec4<f32>,
    f6_: vec4<f32>,
    f7_: vec4<f32>,
}

struct UniformStruct1_ {
    f0_: f32,
    f1_: f32,
    f2_: f32,
    f3_: f32,
}

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) o0_: vec2<f32>,
}

@group(0) @binding(4)
var<uniform> uniform_struct_0_4_: UniformStruct0_;
@group(0) @binding(1)
var tex_0_1_: texture_2d<f32>;
@group(0) @binding(2)
var sampler_0_2_: sampler;
@group(0) @binding(6)
var<uniform> uniform_struct_0_6_: UniformStruct2_;
@group(0) @binding(5)
var<uniform> uniform_struct_0_5_: UniformStruct1_;
@group(0) @binding(0)
var tex_0_0_: texture_2d<f32>;
@group(0) @binding(3)
var tex_0_3_: texture_2d<f32>;
@group(0) @binding(7)
var tex_0_7_: texture_3d<f32>;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_2: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_3: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_4: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_5: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_6: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_7: f32;
    var b_u002e_sroa_u002e_0_u002e_0_: f32;
    var deferred_weight_u002e_sroa_u002e_0_u002e_0_: f32;
    var forward_weight_u002e_sroa_u002e_0_u002e_0_: f32;
    var fragment_out: vec4<f32>;
    var g_u002e_sroa_u002e_0_u002e_0_: f32;
    var graded_u002e_sroa_u002e_0_u002e_0_: f32;
    var graded_u002e_sroa_u002e_0_u002e_1_: f32;
    var graded_u002e_sroa_u002e_0_u002e_2_: f32;
    var graded_u002e_sroa_u002e_16_u002e_0_: f32;
    var graded_u002e_sroa_u002e_16_u002e_1_: f32;
    var graded_u002e_sroa_u002e_16_u002e_2_: f32;
    var graded_u002e_sroa_u002e_9_u002e_0_: f32;
    var graded_u002e_sroa_u002e_9_u002e_1_: f32;
    var graded_u002e_sroa_u002e_9_u002e_2_: f32;
    var r_u002e_sroa_u002e_0_u002e_0_: f32;
    var tonemapped_u002e_sroa_u002e_0_u002e_0_: f32;
    var tonemapped_u002e_sroa_u002e_16_u002e_0_: f32;
    var tonemapped_u002e_sroa_u002e_9_u002e_0_: f32;

    let _e6 = uniform_struct_0_4_.f2_;
    switch _e6 {
        case 1u: {
            forward_weight_u002e_sroa_u002e_0_u002e_0_ = 1f;
            deferred_weight_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        case 2u: {
            forward_weight_u002e_sroa_u002e_0_u002e_0_ = 1f;
            deferred_weight_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
        default: {
            forward_weight_u002e_sroa_u002e_0_u002e_0_ = 0f;
            deferred_weight_u002e_sroa_u002e_0_u002e_0_ = 1f;
        }
    }
    let _e20 = forward_weight_u002e_sroa_u002e_0_u002e_0_;
    let _e22 = deferred_weight_u002e_sroa_u002e_0_u002e_0_;
    let _e27 = textureSampleLevel(tex_0_1_, sampler_0_2_, vec2<f32>(uv.x, uv.y), 0f);
    let _e32 = uniform_struct_0_6_.f0_.x;
    if (_e32 < 0.5f) {
        let _e37 = uniform_struct_0_4_.f1_;
        let _e40 = uniform_struct_0_5_.f0_;
        let _e41 = vec2<f32>(uv.x, uv.y);
        let _e45 = textureSampleLevel(tex_0_0_, sampler_0_2_, _e41, 0f);
        let _e49 = textureSampleLevel(tex_0_1_, sampler_0_2_, _e41, 0f);
        let _e73 = textureSampleLevel(tex_0_3_, sampler_0_2_, _e41, 0f);
        let _e77 = (_e40 * (((_e22 * _e45.x) + (_e20 * (_e27.w * _e49.x))) + (_e37 * _e73.x)));
        let _e95 = (_e40 * (((_e22 * _e45.y) + (_e20 * (_e27.w * _e49.y))) + (_e37 * _e73.y)));
        let _e113 = (_e40 * (((_e22 * _e45.z) + (_e20 * (_e27.w * _e49.z))) + (_e37 * _e73.z)));
        b_u002e_sroa_u002e_0_u002e_0_ = ((_e113 * ((_e113 * 2.51f) + 0.03f)) / ((_e113 * ((_e113 * 2.43f) + 0.59f)) + 0.14f));
        g_u002e_sroa_u002e_0_u002e_0_ = ((_e95 * ((_e95 * 2.51f) + 0.03f)) / ((_e95 * ((_e95 * 2.43f) + 0.59f)) + 0.14f));
        r_u002e_sroa_u002e_0_u002e_0_ = ((_e77 * ((_e77 * 2.51f) + 0.03f)) / ((_e77 * ((_e77 * 2.43f) + 0.59f)) + 0.14f));
    } else {
        let _e133 = uniform_struct_0_6_.f5_.z;
        let _e135 = (uv.x + -0.5f);
        let _e136 = (_e135 * _e133);
        let _e138 = (uv.y + -0.5f);
        let _e139 = (_e138 * _e133);
        let _e144 = uniform_struct_0_4_.f1_;
        let _e147 = uniform_struct_0_5_.f0_;
        let _e148 = vec2<f32>((uv.x + _e136), (uv.y + _e139));
        let _e152 = textureSampleLevel(tex_0_0_, sampler_0_2_, _e148, 0f);
        let _e156 = textureSampleLevel(tex_0_1_, sampler_0_2_, _e148, 0f);
        let _e164 = textureSampleLevel(tex_0_3_, sampler_0_2_, _e148, 0f);
        let _e168 = (_e147 * ((_e144 * _e164.x) + ((_e22 * _e152.x) + (_e20 * (_e27.w * _e156.x)))));
        let _e171 = uniform_struct_0_4_.f1_;
        let _e174 = uniform_struct_0_5_.f0_;
        let _e175 = vec2<f32>(uv.x, uv.y);
        let _e177 = textureSampleLevel(tex_0_0_, sampler_0_2_, _e175, 0f);
        let _e180 = textureSampleLevel(tex_0_1_, sampler_0_2_, _e175, 0f);
        let _e187 = textureSampleLevel(tex_0_3_, sampler_0_2_, _e175, 0f);
        let _e191 = (_e174 * ((_e171 * _e187.y) + ((_e22 * _e177.y) + (_e20 * (_e27.w * _e180.y)))));
        let _e196 = uniform_struct_0_4_.f1_;
        let _e199 = uniform_struct_0_5_.f0_;
        let _e200 = vec2<f32>((uv.x - _e136), (uv.y - _e139));
        let _e202 = textureSampleLevel(tex_0_0_, sampler_0_2_, _e200, 0f);
        let _e205 = textureSampleLevel(tex_0_1_, sampler_0_2_, _e200, 0f);
        let _e212 = textureSampleLevel(tex_0_3_, sampler_0_2_, _e200, 0f);
        let _e216 = (_e199 * ((_e196 * _e212.z) + ((_e22 * _e202.z) + (_e20 * (_e27.w * _e205.z)))));
        let _e220 = uniform_struct_0_6_.f2_.x;
        let _e224 = uniform_struct_0_6_.f2_.y;
        let _e228 = uniform_struct_0_6_.f2_.z;
        let _e232 = uniform_struct_0_6_.f3_.w;
        let _e236 = uniform_struct_0_6_.f4_.x;
        let _e240 = uniform_struct_0_6_.f4_.y;
        let _e244 = uniform_struct_0_6_.f3_.x;
        let _e248 = uniform_struct_0_6_.f3_.y;
        let _e252 = uniform_struct_0_6_.f3_.z;
        let _e260 = uniform_struct_0_6_.f1_.x;
        let _e269 = uniform_struct_0_6_.f1_.y;
        let _e278 = uniform_struct_0_6_.f1_.z;
        let _e281 = (_e220 + (_e232 * (select(0f, _e168, (_e168 > 0f)) * _e260)));
        let _e285 = select(0f, _e281, (_e281 > 0f));
        let _e287 = (_e244 == floor(_e244));
        let _e294 = pow(abs(_e285), _e244);
        let _e296 = (_e285 < 0f);
        let _e311 = select(select(select(_e294, select(_e294, -(_e294), (fract((abs(_e244) * 0.5f)) == 0.5f)), (_e296 && _e287)), bitcast<f32>(2143289344u), (_e296 && !(_e287))), bitcast<f32>(2139095040u), ((_e285 == 0f) && (_e244 < 0f)));
        let _e313 = (_e224 + (_e236 * (select(0f, _e191, (_e191 > 0f)) * _e269)));
        let _e317 = select(0f, _e313, (_e313 > 0f));
        let _e319 = (_e248 == floor(_e248));
        let _e326 = pow(abs(_e317), _e248);
        let _e328 = (_e317 < 0f);
        let _e343 = select(select(select(_e326, select(_e326, -(_e326), (fract((abs(_e248) * 0.5f)) == 0.5f)), (_e328 && _e319)), bitcast<f32>(2143289344u), (_e328 && !(_e319))), bitcast<f32>(2139095040u), ((_e317 == 0f) && (_e248 < 0f)));
        let _e345 = (_e228 + (_e240 * (select(0f, _e216, (_e216 > 0f)) * _e278)));
        let _e349 = select(0f, _e345, (_e345 > 0f));
        let _e351 = (_e252 == floor(_e252));
        let _e358 = pow(abs(_e349), _e252);
        let _e360 = (_e349 < 0f);
        let _e375 = select(select(select(_e358, select(_e358, -(_e358), (fract((abs(_e252) * 0.5f)) == 0.5f)), (_e360 && _e351)), bitcast<f32>(2143289344u), (_e360 && !(_e351))), bitcast<f32>(2139095040u), ((_e349 == 0f) && (_e252 < 0f)));
        let _e379 = uniform_struct_0_6_.f0_.y;
        if (_e379 == 0f) {
            tonemapped_u002e_sroa_u002e_0_u002e_0_ = ((_e311 * ((_e311 * 2.51f) + 0.03f)) / ((_e311 * ((_e311 * 2.43f) + 0.59f)) + 0.14f));
            tonemapped_u002e_sroa_u002e_9_u002e_0_ = ((_e343 * ((_e343 * 2.51f) + 0.03f)) / ((_e343 * ((_e343 * 2.43f) + 0.59f)) + 0.14f));
            tonemapped_u002e_sroa_u002e_16_u002e_0_ = ((_e375 * ((_e375 * 2.51f) + 0.03f)) / ((_e375 * ((_e375 * 2.43f) + 0.59f)) + 0.14f));
        } else {
            if (_e379 == 1f) {
                let _e433 = (((_e311 * 0.85662717f) + (_e343 * 0.09512124f)) + (_e375 * 0.04825161f));
                let _e441 = (((_e311 * 0.13731897f) + (_e343 * 0.761242f)) + (_e375 * 0.10143904f));
                let _e449 = (((_e311 * 0.11189821f) + (_e343 * 0.07679942f)) + (_e375 * 0.81130236f));
                let _e479 = clamp(((log2(select(0.0000000001f, _e433, (_e433 > 0.0000000001f))) + 12.47393f) / 16.5f), 0f, 1f);
                let _e480 = (_e479 * _e479);
                let _e481 = (_e480 * _e480);
                let _e509 = clamp(((log2(select(0.0000000001f, _e441, (_e441 > 0.0000000001f))) + 12.47393f) / 16.5f), 0f, 1f);
                let _e510 = (_e509 * _e509);
                let _e511 = (_e510 * _e510);
                let _e539 = clamp(((log2(select(0.0000000001f, _e449, (_e449 > 0.0000000001f))) + 12.47393f) / 16.5f), 0f, 1f);
                let _e540 = (_e539 * _e539);
                let _e541 = (_e540 * _e540);
                let _e568 = pow(clamp((((_e479 * 0.1191f) + ((_e480 * 0.4298f) + (((_e481 * 31.96f) + ((_e480 * (_e481 * 15.5f)) - (_e479 * (_e481 * 40.14f)))) - (_e479 * (_e480 * 6.868f))))) + -0.00232f), 0f, 1f), 2.2f);
                let _e570 = pow(clamp((((_e509 * 0.1191f) + ((_e510 * 0.4298f) + (((_e511 * 31.96f) + ((_e510 * (_e511 * 15.5f)) - (_e509 * (_e511 * 40.14f)))) - (_e509 * (_e510 * 6.868f))))) + -0.00232f), 0f, 1f), 2.2f);
                let _e572 = pow(clamp((((_e539 * 0.1191f) + ((_e540 * 0.4298f) + (((_e541 * 31.96f) + ((_e540 * (_e541 * 15.5f)) - (_e539 * (_e541 * 40.14f)))) - (_e539 * (_e540 * 6.868f))))) + -0.00232f), 0f, 1f), 2.2f);
                let _e576 = (_e570 * -0.11060664f);
                let _e579 = (_e572 * -0.01649394f);
                let _e580 = (((_e568 * 1.1271006f) + _e576) + _e579);
                let _e582 = (_e568 * -0.14132977f);
                let _e586 = ((_e582 + (_e570 * 1.1578237f)) + _e579);
                let _e590 = ((_e582 + _e576) + (_e572 * 1.2519364f));
                tonemapped_u002e_sroa_u002e_0_u002e_0_ = select(0f, _e580, (_e580 > 0f));
                tonemapped_u002e_sroa_u002e_9_u002e_0_ = select(0f, _e586, (_e586 > 0f));
                tonemapped_u002e_sroa_u002e_16_u002e_0_ = select(0f, _e590, (_e590 > 0f));
            } else {
                if (_e379 == 2f) {
                    let _e609 = select(_e375, _e343, (_e343 < _e375));
                    let _e611 = select(_e609, _e311, (_e311 < _e609));
                    let _e619 = select(0.04f, (_e611 - (_e611 * (_e611 * 6.25f))), (_e611 < 0.08f));
                    let _e620 = (_e311 - _e619);
                    let _e621 = (_e343 - _e619);
                    let _e622 = (_e375 - _e619);
                    let _e624 = select(_e622, _e621, (_e621 > _e622));
                    let _e626 = select(_e624, _e620, (_e620 > _e624));
                    if (_e626 < 0.76f) {
                        tonemapped_u002e_sroa_u002e_0_u002e_0_ = _e620;
                        tonemapped_u002e_sroa_u002e_9_u002e_0_ = _e621;
                        tonemapped_u002e_sroa_u002e_16_u002e_0_ = _e622;
                    } else {
                        let _e639 = (1f - (0.057600003f / ((_e626 + 0.24000001f) + -0.76f)));
                        let _e640 = (_e639 / _e626);
                        let _e652 = (1f - (1f / (((_e626 - _e639) * 0.15f) + 1f)));
                        tonemapped_u002e_sroa_u002e_0_u002e_0_ = mix((_e620 * _e640), _e639, _e652);
                        tonemapped_u002e_sroa_u002e_9_u002e_0_ = mix((_e621 * _e640), _e639, _e652);
                        tonemapped_u002e_sroa_u002e_16_u002e_0_ = mix((_e622 * _e640), _e639, _e652);
                    }
                } else {
                    tonemapped_u002e_sroa_u002e_0_u002e_0_ = clamp(_e311, 0f, 1f);
                    tonemapped_u002e_sroa_u002e_9_u002e_0_ = clamp(_e343, 0f, 1f);
                    tonemapped_u002e_sroa_u002e_16_u002e_0_ = clamp(_e375, 0f, 1f);
                }
            }
        }
        let _e672 = tonemapped_u002e_sroa_u002e_0_u002e_0_;
        let _e674 = tonemapped_u002e_sroa_u002e_9_u002e_0_;
        let _e676 = tonemapped_u002e_sroa_u002e_16_u002e_0_;
        let _e680 = select(0f, _e672, (_e672 > 0f));
        if !((_e680 <= 0.0031308f)) {
            _0_u002e_sroa_u002e_0_u002e_0_7 = ((pow(_e680, 0.41666666f) * 1.055f) + -0.055f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_7 = (_e680 * 12.92f);
        }
        let _e695 = _0_u002e_sroa_u002e_0_u002e_0_7;
        let _e699 = select(0f, _e674, (_e674 > 0f));
        if !((_e699 <= 0.0031308f)) {
            _0_u002e_sroa_u002e_0_u002e_0_6 = ((pow(_e699, 0.41666666f) * 1.055f) + -0.055f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_6 = (_e699 * 12.92f);
        }
        let _e714 = _0_u002e_sroa_u002e_0_u002e_0_6;
        let _e718 = select(0f, _e676, (_e676 > 0f));
        if !((_e718 <= 0.0031308f)) {
            _0_u002e_sroa_u002e_0_u002e_0_5 = ((pow(_e718, 0.41666666f) * 1.055f) + -0.055f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_5 = (_e718 * 12.92f);
        }
        let _e733 = _0_u002e_sroa_u002e_0_u002e_0_5;
        let _e737 = uniform_struct_0_6_.f1_.w;
        let _e742 = (((_e695 + -0.5f) * _e737) + 0.5f);
        let _e747 = (((_e714 + -0.5f) * _e737) + 0.5f);
        let _e752 = (((_e733 + -0.5f) * _e737) + 0.5f);
        let _e760 = ((_e752 * 0.0722f) + ((_e742 * 0.2126f) + (_e747 * 0.7152f)));
        let _e764 = uniform_struct_0_6_.f2_.w;
        let _e767 = (_e760 + (_e764 * (_e742 - _e760)));
        let _e770 = (_e760 + (_e764 * (_e747 - _e760)));
        let _e773 = (_e760 + (_e764 * (_e752 - _e760)));
        if !((_e767 <= 0.04045f)) {
            _0_u002e_sroa_u002e_0_u002e_0_4 = pow(((_e767 + 0.055f) / 1.055f), 2.4f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_4 = (_e767 / 12.92f);
        }
        let _e788 = _0_u002e_sroa_u002e_0_u002e_0_4;
        if !((_e770 <= 0.04045f)) {
            _0_u002e_sroa_u002e_0_u002e_0_3 = pow(((_e770 + 0.055f) / 1.055f), 2.4f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_3 = (_e770 / 12.92f);
        }
        let _e803 = _0_u002e_sroa_u002e_0_u002e_0_3;
        if !((_e773 <= 0.04045f)) {
            _0_u002e_sroa_u002e_0_u002e_0_2 = pow(((_e773 + 0.055f) / 1.055f), 2.4f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_2 = (_e773 / 12.92f);
        }
        let _e818 = _0_u002e_sroa_u002e_0_u002e_0_2;
        let _e822 = uniform_struct_0_6_.f0_.z;
        if (_e822 > 0.5f) {
            let _e828 = uniform_struct_0_6_.f6_.w;
            let _e832 = uniform_struct_0_6_.f6_.x;
            let _e837 = uniform_struct_0_6_.f7_.x;
            let _e840 = (_e828 + -1f);
            let _e851 = uniform_struct_0_6_.f6_.y;
            let _e856 = uniform_struct_0_6_.f7_.y;
            let _e868 = uniform_struct_0_6_.f6_.z;
            let _e873 = uniform_struct_0_6_.f7_.z;
            let _e886 = textureSampleLevel(tex_0_7_, sampler_0_2_, vec3<f32>((((_e840 * clamp(((_e767 - _e832) * _e837), 0f, 1f)) + 0.5f) / _e828), (((_e840 * clamp(((_e770 - _e851) * _e856), 0f, 1f)) + 0.5f) / _e828), (((_e840 * clamp(((_e773 - _e868) * _e873), 0f, 1f)) + 0.5f) / _e828)), 0f);
            if !((_e886.x <= 0.04045f)) {
                _0_u002e_sroa_u002e_0_u002e_0_1 = pow(((_e886.x + 0.055f) / 1.055f), 2.4f);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_1 = (_e886.x / 12.92f);
            }
            let _e906 = _0_u002e_sroa_u002e_0_u002e_0_1;
            if !((_e886.y <= 0.04045f)) {
                _0_u002e_sroa_u002e_0_u002e_0_ = pow(((_e886.y + 0.055f) / 1.055f), 2.4f);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = (_e886.y / 12.92f);
            }
            let _e921 = _0_u002e_sroa_u002e_0_u002e_0_;
            if !((_e886.z <= 0.04045f)) {
                graded_u002e_sroa_u002e_0_u002e_0_ = _e906;
                graded_u002e_sroa_u002e_9_u002e_0_ = _e921;
                graded_u002e_sroa_u002e_16_u002e_0_ = pow(((_e886.z + 0.055f) / 1.055f), 2.4f);
            } else {
                graded_u002e_sroa_u002e_0_u002e_0_ = _e906;
                graded_u002e_sroa_u002e_9_u002e_0_ = _e921;
                graded_u002e_sroa_u002e_16_u002e_0_ = (_e886.z / 12.92f);
            }
        } else {
            graded_u002e_sroa_u002e_0_u002e_0_ = _e788;
            graded_u002e_sroa_u002e_9_u002e_0_ = _e803;
            graded_u002e_sroa_u002e_16_u002e_0_ = _e818;
        }
        let _e943 = graded_u002e_sroa_u002e_0_u002e_0_;
        let _e945 = graded_u002e_sroa_u002e_9_u002e_0_;
        let _e947 = graded_u002e_sroa_u002e_16_u002e_0_;
        let _e951 = uniform_struct_0_6_.f0_.w;
        if (_e951 > 0.5f) {
            let _e965 = uniform_struct_0_6_.f4_.z;
            let _e969 = uniform_struct_0_6_.f4_.w;
            let _e976 = (1f - (_e965 * smoothstep((1f - _e969), 1f, clamp((((_e135 * _e135) + (_e138 * _e138)) * 2f), 0f, 1f))));
            graded_u002e_sroa_u002e_0_u002e_1_ = (_e943 * _e976);
            graded_u002e_sroa_u002e_9_u002e_1_ = (_e945 * _e976);
            graded_u002e_sroa_u002e_16_u002e_1_ = (_e947 * _e976);
        } else {
            graded_u002e_sroa_u002e_0_u002e_1_ = _e943;
            graded_u002e_sroa_u002e_9_u002e_1_ = _e945;
            graded_u002e_sroa_u002e_16_u002e_1_ = _e947;
        }
        let _e987 = graded_u002e_sroa_u002e_0_u002e_1_;
        let _e989 = graded_u002e_sroa_u002e_9_u002e_1_;
        let _e991 = graded_u002e_sroa_u002e_16_u002e_1_;
        let _e995 = uniform_struct_0_6_.f5_.x;
        if (_e995 > 0f) {
            let _e1001 = uniform_struct_0_6_.f5_.y;
            let _e1011 = (sin((((uv.x + _e1001) * 12.9898f) + ((uv.y + _e1001) * 78.233f))) * 43758.547f);
            let _e1016 = (_e995 * ((_e1011 - floor(_e1011)) + -0.5f));
            graded_u002e_sroa_u002e_0_u002e_2_ = (_e987 + _e1016);
            graded_u002e_sroa_u002e_9_u002e_2_ = (_e989 + _e1016);
            graded_u002e_sroa_u002e_16_u002e_2_ = (_e991 + _e1016);
        } else {
            graded_u002e_sroa_u002e_0_u002e_2_ = _e987;
            graded_u002e_sroa_u002e_9_u002e_2_ = _e989;
            graded_u002e_sroa_u002e_16_u002e_2_ = _e991;
        }
        let _e1027 = graded_u002e_sroa_u002e_0_u002e_2_;
        let _e1029 = graded_u002e_sroa_u002e_9_u002e_2_;
        let _e1031 = graded_u002e_sroa_u002e_16_u002e_2_;
        b_u002e_sroa_u002e_0_u002e_0_ = clamp(_e1031, 0f, 1f);
        g_u002e_sroa_u002e_0_u002e_0_ = clamp(_e1029, 0f, 1f);
        r_u002e_sroa_u002e_0_u002e_0_ = clamp(_e1027, 0f, 1f);
    }
    let _e1045 = b_u002e_sroa_u002e_0_u002e_0_;
    let _e1047 = g_u002e_sroa_u002e_0_u002e_0_;
    let _e1049 = r_u002e_sroa_u002e_0_u002e_0_;
    fragment_out = vec4<f32>(_e1049, _e1047, _e1045, 1f);
    let _e1054 = fragment_out;
    return _e1054;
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
