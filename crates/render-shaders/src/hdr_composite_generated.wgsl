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
    f8_: vec4<f32>,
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
var<private> opaque_zero: u32 = 0u;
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
    var faded_u002e_sroa_u002e_0_u002e_0_: f32;
    var faded_u002e_sroa_u002e_5_u002e_0_: f32;
    var faded_u002e_sroa_u002e_7_u002e_0_: f32;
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
        let _e303 = opaque_zero;
        let _e313 = opaque_zero;
        let _e317 = select(select(select(_e294, select(_e294, -(_e294), (fract((abs(_e244) * 0.5f)) == 0.5f)), (_e296 && _e287)), bitcast<f32>((_e303 ^ 2143289344u)), (_e296 && !(_e287))), bitcast<f32>((_e313 ^ 2139095040u)), ((_e285 == 0f) && (_e244 < 0f)));
        let _e319 = (_e224 + (_e236 * (select(0f, _e191, (_e191 > 0f)) * _e269)));
        let _e323 = select(0f, _e319, (_e319 > 0f));
        let _e325 = (_e248 == floor(_e248));
        let _e332 = pow(abs(_e323), _e248);
        let _e334 = (_e323 < 0f);
        let _e341 = opaque_zero;
        let _e351 = opaque_zero;
        let _e355 = select(select(select(_e332, select(_e332, -(_e332), (fract((abs(_e248) * 0.5f)) == 0.5f)), (_e334 && _e325)), bitcast<f32>((_e341 ^ 2143289344u)), (_e334 && !(_e325))), bitcast<f32>((_e351 ^ 2139095040u)), ((_e323 == 0f) && (_e248 < 0f)));
        let _e357 = (_e228 + (_e240 * (select(0f, _e216, (_e216 > 0f)) * _e278)));
        let _e361 = select(0f, _e357, (_e357 > 0f));
        let _e363 = (_e252 == floor(_e252));
        let _e370 = pow(abs(_e361), _e252);
        let _e372 = (_e361 < 0f);
        let _e379 = opaque_zero;
        let _e389 = opaque_zero;
        let _e393 = select(select(select(_e370, select(_e370, -(_e370), (fract((abs(_e252) * 0.5f)) == 0.5f)), (_e372 && _e363)), bitcast<f32>((_e379 ^ 2143289344u)), (_e372 && !(_e363))), bitcast<f32>((_e389 ^ 2139095040u)), ((_e361 == 0f) && (_e252 < 0f)));
        let _e397 = uniform_struct_0_6_.f0_.y;
        if (_e397 == 0f) {
            tonemapped_u002e_sroa_u002e_0_u002e_0_ = ((_e317 * ((_e317 * 2.51f) + 0.03f)) / ((_e317 * ((_e317 * 2.43f) + 0.59f)) + 0.14f));
            tonemapped_u002e_sroa_u002e_9_u002e_0_ = ((_e355 * ((_e355 * 2.51f) + 0.03f)) / ((_e355 * ((_e355 * 2.43f) + 0.59f)) + 0.14f));
            tonemapped_u002e_sroa_u002e_16_u002e_0_ = ((_e393 * ((_e393 * 2.51f) + 0.03f)) / ((_e393 * ((_e393 * 2.43f) + 0.59f)) + 0.14f));
        } else {
            if (_e397 == 1f) {
                let _e451 = (((_e317 * 0.85662717f) + (_e355 * 0.09512124f)) + (_e393 * 0.04825161f));
                let _e459 = (((_e317 * 0.13731897f) + (_e355 * 0.761242f)) + (_e393 * 0.10143904f));
                let _e467 = (((_e317 * 0.11189821f) + (_e355 * 0.07679942f)) + (_e393 * 0.81130236f));
                let _e497 = clamp(((log2(select(0.0000000001f, _e451, (_e451 > 0.0000000001f))) + 12.47393f) / 16.5f), 0f, 1f);
                let _e498 = (_e497 * _e497);
                let _e499 = (_e498 * _e498);
                let _e527 = clamp(((log2(select(0.0000000001f, _e459, (_e459 > 0.0000000001f))) + 12.47393f) / 16.5f), 0f, 1f);
                let _e528 = (_e527 * _e527);
                let _e529 = (_e528 * _e528);
                let _e557 = clamp(((log2(select(0.0000000001f, _e467, (_e467 > 0.0000000001f))) + 12.47393f) / 16.5f), 0f, 1f);
                let _e558 = (_e557 * _e557);
                let _e559 = (_e558 * _e558);
                let _e586 = pow(clamp((((_e497 * 0.1191f) + ((_e498 * 0.4298f) + (((_e499 * 31.96f) + ((_e498 * (_e499 * 15.5f)) - (_e497 * (_e499 * 40.14f)))) - (_e497 * (_e498 * 6.868f))))) + -0.00232f), 0f, 1f), 2.2f);
                let _e588 = pow(clamp((((_e527 * 0.1191f) + ((_e528 * 0.4298f) + (((_e529 * 31.96f) + ((_e528 * (_e529 * 15.5f)) - (_e527 * (_e529 * 40.14f)))) - (_e527 * (_e528 * 6.868f))))) + -0.00232f), 0f, 1f), 2.2f);
                let _e590 = pow(clamp((((_e557 * 0.1191f) + ((_e558 * 0.4298f) + (((_e559 * 31.96f) + ((_e558 * (_e559 * 15.5f)) - (_e557 * (_e559 * 40.14f)))) - (_e557 * (_e558 * 6.868f))))) + -0.00232f), 0f, 1f), 2.2f);
                let _e594 = (_e588 * -0.11060664f);
                let _e597 = (_e590 * -0.01649394f);
                let _e598 = (((_e586 * 1.1271006f) + _e594) + _e597);
                let _e600 = (_e586 * -0.14132977f);
                let _e604 = ((_e600 + (_e588 * 1.1578237f)) + _e597);
                let _e608 = ((_e600 + _e594) + (_e590 * 1.2519364f));
                tonemapped_u002e_sroa_u002e_0_u002e_0_ = select(0f, _e598, (_e598 > 0f));
                tonemapped_u002e_sroa_u002e_9_u002e_0_ = select(0f, _e604, (_e604 > 0f));
                tonemapped_u002e_sroa_u002e_16_u002e_0_ = select(0f, _e608, (_e608 > 0f));
            } else {
                if (_e397 == 2f) {
                    let _e627 = select(_e393, _e355, (_e355 < _e393));
                    let _e629 = select(_e627, _e317, (_e317 < _e627));
                    let _e637 = select(0.04f, (_e629 - (_e629 * (_e629 * 6.25f))), (_e629 < 0.08f));
                    let _e638 = (_e317 - _e637);
                    let _e639 = (_e355 - _e637);
                    let _e640 = (_e393 - _e637);
                    let _e642 = select(_e640, _e639, (_e639 > _e640));
                    let _e644 = select(_e642, _e638, (_e638 > _e642));
                    if (_e644 < 0.76f) {
                        tonemapped_u002e_sroa_u002e_0_u002e_0_ = _e638;
                        tonemapped_u002e_sroa_u002e_9_u002e_0_ = _e639;
                        tonemapped_u002e_sroa_u002e_16_u002e_0_ = _e640;
                    } else {
                        let _e657 = (1f - (0.057600003f / ((_e644 + 0.24000001f) + -0.76f)));
                        let _e658 = (_e657 / _e644);
                        let _e670 = (1f - (1f / (((_e644 - _e657) * 0.15f) + 1f)));
                        tonemapped_u002e_sroa_u002e_0_u002e_0_ = mix((_e638 * _e658), _e657, _e670);
                        tonemapped_u002e_sroa_u002e_9_u002e_0_ = mix((_e639 * _e658), _e657, _e670);
                        tonemapped_u002e_sroa_u002e_16_u002e_0_ = mix((_e640 * _e658), _e657, _e670);
                    }
                } else {
                    tonemapped_u002e_sroa_u002e_0_u002e_0_ = clamp(_e317, 0f, 1f);
                    tonemapped_u002e_sroa_u002e_9_u002e_0_ = clamp(_e355, 0f, 1f);
                    tonemapped_u002e_sroa_u002e_16_u002e_0_ = clamp(_e393, 0f, 1f);
                }
            }
        }
        let _e690 = tonemapped_u002e_sroa_u002e_0_u002e_0_;
        let _e692 = tonemapped_u002e_sroa_u002e_9_u002e_0_;
        let _e694 = tonemapped_u002e_sroa_u002e_16_u002e_0_;
        let _e698 = select(0f, _e690, (_e690 > 0f));
        if !((_e698 <= 0.0031308f)) {
            _0_u002e_sroa_u002e_0_u002e_0_7 = ((pow(_e698, 0.41666666f) * 1.055f) + -0.055f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_7 = (_e698 * 12.92f);
        }
        let _e713 = _0_u002e_sroa_u002e_0_u002e_0_7;
        let _e717 = select(0f, _e692, (_e692 > 0f));
        if !((_e717 <= 0.0031308f)) {
            _0_u002e_sroa_u002e_0_u002e_0_6 = ((pow(_e717, 0.41666666f) * 1.055f) + -0.055f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_6 = (_e717 * 12.92f);
        }
        let _e732 = _0_u002e_sroa_u002e_0_u002e_0_6;
        let _e736 = select(0f, _e694, (_e694 > 0f));
        if !((_e736 <= 0.0031308f)) {
            _0_u002e_sroa_u002e_0_u002e_0_5 = ((pow(_e736, 0.41666666f) * 1.055f) + -0.055f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_5 = (_e736 * 12.92f);
        }
        let _e751 = _0_u002e_sroa_u002e_0_u002e_0_5;
        let _e755 = uniform_struct_0_6_.f1_.w;
        let _e760 = (((_e713 + -0.5f) * _e755) + 0.5f);
        let _e765 = (((_e732 + -0.5f) * _e755) + 0.5f);
        let _e770 = (((_e751 + -0.5f) * _e755) + 0.5f);
        let _e778 = ((_e770 * 0.0722f) + ((_e760 * 0.2126f) + (_e765 * 0.7152f)));
        let _e782 = uniform_struct_0_6_.f2_.w;
        let _e785 = (_e778 + (_e782 * (_e760 - _e778)));
        let _e788 = (_e778 + (_e782 * (_e765 - _e778)));
        let _e791 = (_e778 + (_e782 * (_e770 - _e778)));
        if !((_e785 <= 0.04045f)) {
            _0_u002e_sroa_u002e_0_u002e_0_4 = pow(((_e785 + 0.055f) / 1.055f), 2.4f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_4 = (_e785 / 12.92f);
        }
        let _e806 = _0_u002e_sroa_u002e_0_u002e_0_4;
        if !((_e788 <= 0.04045f)) {
            _0_u002e_sroa_u002e_0_u002e_0_3 = pow(((_e788 + 0.055f) / 1.055f), 2.4f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_3 = (_e788 / 12.92f);
        }
        let _e821 = _0_u002e_sroa_u002e_0_u002e_0_3;
        if !((_e791 <= 0.04045f)) {
            _0_u002e_sroa_u002e_0_u002e_0_2 = pow(((_e791 + 0.055f) / 1.055f), 2.4f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_2 = (_e791 / 12.92f);
        }
        let _e836 = _0_u002e_sroa_u002e_0_u002e_0_2;
        let _e840 = uniform_struct_0_6_.f0_.z;
        if (_e840 > 0.5f) {
            let _e846 = uniform_struct_0_6_.f6_.w;
            let _e850 = uniform_struct_0_6_.f6_.x;
            let _e855 = uniform_struct_0_6_.f7_.x;
            let _e858 = (_e846 + -1f);
            let _e869 = uniform_struct_0_6_.f6_.y;
            let _e874 = uniform_struct_0_6_.f7_.y;
            let _e886 = uniform_struct_0_6_.f6_.z;
            let _e891 = uniform_struct_0_6_.f7_.z;
            let _e904 = textureSampleLevel(tex_0_7_, sampler_0_2_, vec3<f32>((((_e858 * clamp(((_e785 - _e850) * _e855), 0f, 1f)) + 0.5f) / _e846), (((_e858 * clamp(((_e788 - _e869) * _e874), 0f, 1f)) + 0.5f) / _e846), (((_e858 * clamp(((_e791 - _e886) * _e891), 0f, 1f)) + 0.5f) / _e846)), 0f);
            if !((_e904.x <= 0.04045f)) {
                _0_u002e_sroa_u002e_0_u002e_0_1 = pow(((_e904.x + 0.055f) / 1.055f), 2.4f);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_1 = (_e904.x / 12.92f);
            }
            let _e924 = _0_u002e_sroa_u002e_0_u002e_0_1;
            if !((_e904.y <= 0.04045f)) {
                _0_u002e_sroa_u002e_0_u002e_0_ = pow(((_e904.y + 0.055f) / 1.055f), 2.4f);
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = (_e904.y / 12.92f);
            }
            let _e939 = _0_u002e_sroa_u002e_0_u002e_0_;
            if !((_e904.z <= 0.04045f)) {
                graded_u002e_sroa_u002e_0_u002e_0_ = _e924;
                graded_u002e_sroa_u002e_9_u002e_0_ = _e939;
                graded_u002e_sroa_u002e_16_u002e_0_ = pow(((_e904.z + 0.055f) / 1.055f), 2.4f);
            } else {
                graded_u002e_sroa_u002e_0_u002e_0_ = _e924;
                graded_u002e_sroa_u002e_9_u002e_0_ = _e939;
                graded_u002e_sroa_u002e_16_u002e_0_ = (_e904.z / 12.92f);
            }
        } else {
            graded_u002e_sroa_u002e_0_u002e_0_ = _e806;
            graded_u002e_sroa_u002e_9_u002e_0_ = _e821;
            graded_u002e_sroa_u002e_16_u002e_0_ = _e836;
        }
        let _e961 = graded_u002e_sroa_u002e_0_u002e_0_;
        let _e963 = graded_u002e_sroa_u002e_9_u002e_0_;
        let _e965 = graded_u002e_sroa_u002e_16_u002e_0_;
        let _e969 = uniform_struct_0_6_.f0_.w;
        if (_e969 > 0.5f) {
            let _e983 = uniform_struct_0_6_.f4_.z;
            let _e987 = uniform_struct_0_6_.f4_.w;
            let _e994 = (1f - (_e983 * smoothstep((1f - _e987), 1f, clamp((((_e135 * _e135) + (_e138 * _e138)) * 2f), 0f, 1f))));
            graded_u002e_sroa_u002e_0_u002e_1_ = (_e961 * _e994);
            graded_u002e_sroa_u002e_9_u002e_1_ = (_e963 * _e994);
            graded_u002e_sroa_u002e_16_u002e_1_ = (_e965 * _e994);
        } else {
            graded_u002e_sroa_u002e_0_u002e_1_ = _e961;
            graded_u002e_sroa_u002e_9_u002e_1_ = _e963;
            graded_u002e_sroa_u002e_16_u002e_1_ = _e965;
        }
        let _e1005 = graded_u002e_sroa_u002e_0_u002e_1_;
        let _e1007 = graded_u002e_sroa_u002e_9_u002e_1_;
        let _e1009 = graded_u002e_sroa_u002e_16_u002e_1_;
        let _e1013 = uniform_struct_0_6_.f5_.x;
        if (_e1013 > 0f) {
            let _e1019 = uniform_struct_0_6_.f5_.y;
            let _e1029 = (sin((((uv.x + _e1019) * 12.9898f) + ((uv.y + _e1019) * 78.233f))) * 43758.547f);
            let _e1034 = (_e1013 * ((_e1029 - floor(_e1029)) + -0.5f));
            graded_u002e_sroa_u002e_0_u002e_2_ = (_e1005 + _e1034);
            graded_u002e_sroa_u002e_9_u002e_2_ = (_e1007 + _e1034);
            graded_u002e_sroa_u002e_16_u002e_2_ = (_e1009 + _e1034);
        } else {
            graded_u002e_sroa_u002e_0_u002e_2_ = _e1005;
            graded_u002e_sroa_u002e_9_u002e_2_ = _e1007;
            graded_u002e_sroa_u002e_16_u002e_2_ = _e1009;
        }
        let _e1045 = graded_u002e_sroa_u002e_0_u002e_2_;
        let _e1047 = graded_u002e_sroa_u002e_9_u002e_2_;
        let _e1049 = graded_u002e_sroa_u002e_16_u002e_2_;
        b_u002e_sroa_u002e_0_u002e_0_ = clamp(_e1049, 0f, 1f);
        g_u002e_sroa_u002e_0_u002e_0_ = clamp(_e1047, 0f, 1f);
        r_u002e_sroa_u002e_0_u002e_0_ = clamp(_e1045, 0f, 1f);
    }
    let _e1063 = b_u002e_sroa_u002e_0_u002e_0_;
    let _e1065 = g_u002e_sroa_u002e_0_u002e_0_;
    let _e1067 = r_u002e_sroa_u002e_0_u002e_0_;
    let _e1071 = uniform_struct_0_6_.f8_.w;
    if (_e1071 > 0f) {
    } else {
        faded_u002e_sroa_u002e_7_u002e_0_ = _e1063;
        faded_u002e_sroa_u002e_5_u002e_0_ = _e1065;
        faded_u002e_sroa_u002e_0_u002e_0_ = _e1067;
        let _e1078 = faded_u002e_sroa_u002e_7_u002e_0_;
        let _e1080 = faded_u002e_sroa_u002e_5_u002e_0_;
        let _e1082 = faded_u002e_sroa_u002e_0_u002e_0_;
        fragment_out = vec4<f32>(_e1082, _e1080, _e1078, 1f);
        let _e1087 = fragment_out;
        return _e1087;
    }
    let _e1089 = (1f - _e1071);
    let _e1094 = uniform_struct_0_6_.f8_.x;
    let _e1101 = uniform_struct_0_6_.f8_.y;
    let _e1108 = uniform_struct_0_6_.f8_.z;
    faded_u002e_sroa_u002e_7_u002e_0_ = ((_e1063 * _e1089) + (_e1071 * _e1108));
    faded_u002e_sroa_u002e_5_u002e_0_ = ((_e1065 * _e1089) + (_e1071 * _e1101));
    faded_u002e_sroa_u002e_0_u002e_0_ = ((_e1067 * _e1089) + (_e1071 * _e1094));
    let _e1115 = faded_u002e_sroa_u002e_7_u002e_0_;
    let _e1117 = faded_u002e_sroa_u002e_5_u002e_0_;
    let _e1119 = faded_u002e_sroa_u002e_0_u002e_0_;
    fragment_out = vec4<f32>(_e1119, _e1117, _e1115, 1f);
    let _e1124 = fragment_out;
    return _e1124;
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
