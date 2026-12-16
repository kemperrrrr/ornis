struct UniformStruct0_ {
    f0_: f32,
    f1_: f32,
    f2_: u32,
    f3_: f32,
}

struct UniformStruct1_ {
    f0_: f32,
    f1_: f32,
    f2_: f32,
    f3_: f32,
}

struct UniformStruct2_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: vec4<f32>,
    f5_: vec4<f32>,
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
@group(0) @binding(5)
var<uniform> uniform_struct_0_5_: UniformStruct1_;
@group(0) @binding(0)
var tex_0_0_: texture_2d<f32>;
@group(0) @binding(3)
var tex_0_3_: texture_2d<f32>;
@group(0) @binding(6)
var<uniform> uniform_struct_0_6_: UniformStruct2_;
@group(0) @binding(7)
var tex_0_7_: texture_3d<f32>;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_2: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_3: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_4: f32;
    var deferred_weight_u002e_sroa_u002e_0_u002e_0_: f32;
    var forward_weight_u002e_sroa_u002e_0_u002e_0_: f32;
    var fragment_out: vec4<f32>;
    var graded_u002e_sroa_u002e_0_u002e_0_: f32;
    var graded_u002e_sroa_u002e_0_u002e_1_: f32;
    var graded_u002e_sroa_u002e_16_u002e_0_: f32;
    var graded_u002e_sroa_u002e_16_u002e_1_: f32;
    var graded_u002e_sroa_u002e_9_u002e_0_: f32;
    var graded_u002e_sroa_u002e_9_u002e_1_: f32;
    var master_b_u002e_sroa_u002e_0_u002e_0_: f32;
    var master_g_u002e_sroa_u002e_0_u002e_0_: f32;
    var master_r_u002e_sroa_u002e_0_u002e_0_: f32;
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
    let _e23 = vec2<f32>(uv.x, uv.y);
    let _e27 = textureSampleLevel(tex_0_1_, sampler_0_2_, _e23, 0f);
    let _e31 = uniform_struct_0_4_.f1_;
    let _e34 = uniform_struct_0_5_.f0_;
    let _e37 = textureSampleLevel(tex_0_0_, sampler_0_2_, _e23, 0f);
    let _e63 = textureSampleLevel(tex_0_3_, sampler_0_2_, _e23, 0f);
    let _e67 = (_e34 * (((_e22 * _e37.x) + (_e20 * (_e27.w * _e27.x))) + (_e31 * _e63.x)));
    let _e85 = (_e34 * (((_e22 * _e37.y) + (_e20 * (_e27.w * _e27.y))) + (_e31 * _e63.y)));
    let _e103 = (_e34 * (((_e22 * _e37.z) + (_e20 * (_e27.w * _e27.z))) + (_e31 * _e63.z)));
    let _e120 = uniform_struct_0_6_.f0_.x;
    if (_e120 < 0.5f) {
        master_b_u002e_sroa_u002e_0_u002e_0_ = ((_e103 * ((_e103 * 2.51f) + 0.03f)) / ((_e103 * ((_e103 * 2.43f) + 0.59f)) + 0.14f));
        master_g_u002e_sroa_u002e_0_u002e_0_ = ((_e85 * ((_e85 * 2.51f) + 0.03f)) / ((_e85 * ((_e85 * 2.43f) + 0.59f)) + 0.14f));
        master_r_u002e_sroa_u002e_0_u002e_0_ = ((_e67 * ((_e67 * 2.51f) + 0.03f)) / ((_e67 * ((_e67 * 2.43f) + 0.59f)) + 0.14f));
        let _e127 = master_b_u002e_sroa_u002e_0_u002e_0_;
        let _e129 = master_g_u002e_sroa_u002e_0_u002e_0_;
        let _e131 = master_r_u002e_sroa_u002e_0_u002e_0_;
        fragment_out = vec4<f32>(_e131, _e129, _e127, 1f);
        let _e136 = fragment_out;
        return _e136;
    }
    let _e140 = uniform_struct_0_6_.f5_.z;
    let _e142 = (uv.x + -0.5f);
    let _e143 = (_e142 * _e140);
    let _e145 = (uv.y + -0.5f);
    let _e146 = (_e145 * _e140);
    let _e151 = uniform_struct_0_4_.f1_;
    let _e154 = uniform_struct_0_5_.f0_;
    let _e155 = vec2<f32>((uv.x + _e143), (uv.y + _e146));
    let _e159 = textureSampleLevel(tex_0_0_, sampler_0_2_, _e155, 0f);
    let _e163 = textureSampleLevel(tex_0_1_, sampler_0_2_, _e155, 0f);
    let _e171 = textureSampleLevel(tex_0_3_, sampler_0_2_, _e155, 0f);
    let _e175 = (_e154 * ((_e151 * _e171.x) + ((_e22 * _e159.x) + (_e20 * (_e27.w * _e163.x)))));
    let _e178 = uniform_struct_0_4_.f1_;
    let _e181 = uniform_struct_0_5_.f0_;
    let _e182 = vec2<f32>(uv.x, uv.y);
    let _e184 = textureSampleLevel(tex_0_0_, sampler_0_2_, _e182, 0f);
    let _e187 = textureSampleLevel(tex_0_1_, sampler_0_2_, _e182, 0f);
    let _e194 = textureSampleLevel(tex_0_3_, sampler_0_2_, _e182, 0f);
    let _e198 = (_e181 * ((_e178 * _e194.y) + ((_e22 * _e184.y) + (_e20 * (_e27.w * _e187.y)))));
    let _e203 = uniform_struct_0_4_.f1_;
    let _e206 = uniform_struct_0_5_.f0_;
    let _e207 = vec2<f32>((uv.x - _e143), (uv.y - _e146));
    let _e209 = textureSampleLevel(tex_0_0_, sampler_0_2_, _e207, 0f);
    let _e212 = textureSampleLevel(tex_0_1_, sampler_0_2_, _e207, 0f);
    let _e219 = textureSampleLevel(tex_0_3_, sampler_0_2_, _e207, 0f);
    let _e223 = (_e206 * ((_e203 * _e219.z) + ((_e22 * _e209.z) + (_e20 * (_e27.w * _e212.z)))));
    let _e227 = uniform_struct_0_6_.f2_.x;
    let _e231 = uniform_struct_0_6_.f2_.y;
    let _e235 = uniform_struct_0_6_.f2_.z;
    let _e239 = uniform_struct_0_6_.f3_.w;
    let _e243 = uniform_struct_0_6_.f4_.x;
    let _e247 = uniform_struct_0_6_.f4_.y;
    let _e251 = uniform_struct_0_6_.f3_.x;
    let _e255 = uniform_struct_0_6_.f3_.y;
    let _e259 = uniform_struct_0_6_.f3_.z;
    let _e267 = uniform_struct_0_6_.f1_.x;
    let _e276 = uniform_struct_0_6_.f1_.y;
    let _e285 = uniform_struct_0_6_.f1_.z;
    let _e288 = (_e227 + (_e239 * (select(0f, _e175, (_e175 > 0f)) * _e267)));
    let _e292 = select(0f, _e288, (_e288 > 0f));
    let _e294 = (_e251 == floor(_e251));
    let _e301 = pow(abs(_e292), _e251);
    let _e303 = (_e292 < 0f);
    let _e318 = select(select(select(_e301, select(_e301, -(_e301), (fract((abs(_e251) * 0.5f)) == 0.5f)), (_e303 && _e294)), bitcast<f32>(2143289344u), (_e303 && !(_e294))), bitcast<f32>(2139095040u), ((_e292 == 0f) && (_e251 < 0f)));
    let _e320 = (_e231 + (_e243 * (select(0f, _e198, (_e198 > 0f)) * _e276)));
    let _e324 = select(0f, _e320, (_e320 > 0f));
    let _e326 = (_e255 == floor(_e255));
    let _e333 = pow(abs(_e324), _e255);
    let _e335 = (_e324 < 0f);
    let _e350 = select(select(select(_e333, select(_e333, -(_e333), (fract((abs(_e255) * 0.5f)) == 0.5f)), (_e335 && _e326)), bitcast<f32>(2143289344u), (_e335 && !(_e326))), bitcast<f32>(2139095040u), ((_e324 == 0f) && (_e255 < 0f)));
    let _e352 = (_e235 + (_e247 * (select(0f, _e223, (_e223 > 0f)) * _e285)));
    let _e356 = select(0f, _e352, (_e352 > 0f));
    let _e358 = (_e259 == floor(_e259));
    let _e365 = pow(abs(_e356), _e259);
    let _e367 = (_e356 < 0f);
    let _e382 = select(select(select(_e365, select(_e365, -(_e365), (fract((abs(_e259) * 0.5f)) == 0.5f)), (_e367 && _e358)), bitcast<f32>(2143289344u), (_e367 && !(_e358))), bitcast<f32>(2139095040u), ((_e356 == 0f) && (_e259 < 0f)));
    let _e386 = uniform_struct_0_6_.f0_.y;
    if (_e386 < 0.5f) {
        tonemapped_u002e_sroa_u002e_0_u002e_0_ = ((_e318 * ((_e318 * 2.51f) + 0.03f)) / ((_e318 * ((_e318 * 2.43f) + 0.59f)) + 0.14f));
        tonemapped_u002e_sroa_u002e_9_u002e_0_ = ((_e350 * ((_e350 * 2.51f) + 0.03f)) / ((_e350 * ((_e350 * 2.43f) + 0.59f)) + 0.14f));
        tonemapped_u002e_sroa_u002e_16_u002e_0_ = ((_e382 * ((_e382 * 2.51f) + 0.03f)) / ((_e382 * ((_e382 * 2.43f) + 0.59f)) + 0.14f));
    } else {
        if (_e386 < 1.5f) {
            let _e440 = (((_e318 * 0.85662717f) + (_e350 * 0.13731897f)) + (_e382 * 0.11189821f));
            let _e448 = (((_e318 * 0.09512124f) + (_e350 * 0.761242f)) + (_e382 * 0.07679942f));
            let _e456 = (((_e318 * 0.04825161f) + (_e350 * 0.10143904f)) + (_e382 * 0.81130236f));
            let _e486 = clamp(((log2(select(0.0000000001f, _e440, (_e440 > 0.0000000001f))) + 12.47393f) / 16.5f), 0f, 1f);
            let _e487 = (_e486 * _e486);
            let _e488 = (_e487 * _e487);
            let _e516 = clamp(((log2(select(0.0000000001f, _e448, (_e448 > 0.0000000001f))) + 12.47393f) / 16.5f), 0f, 1f);
            let _e517 = (_e516 * _e516);
            let _e518 = (_e517 * _e517);
            let _e546 = clamp(((log2(select(0.0000000001f, _e456, (_e456 > 0.0000000001f))) + 12.47393f) / 16.5f), 0f, 1f);
            let _e547 = (_e546 * _e546);
            let _e548 = (_e547 * _e547);
            let _e575 = pow(clamp((((_e486 * 0.1191f) + ((_e487 * 0.4298f) + (((_e488 * 31.96f) + ((_e487 * (_e488 * 15.5f)) - (_e486 * (_e488 * 40.14f)))) - (_e486 * (_e487 * 6.868f))))) + -0.00232f), 0f, 1f), 2.2f);
            let _e577 = pow(clamp((((_e516 * 0.1191f) + ((_e517 * 0.4298f) + (((_e518 * 31.96f) + ((_e517 * (_e518 * 15.5f)) - (_e516 * (_e518 * 40.14f)))) - (_e516 * (_e517 * 6.868f))))) + -0.00232f), 0f, 1f), 2.2f);
            let _e579 = pow(clamp((((_e546 * 0.1191f) + ((_e547 * 0.4298f) + (((_e548 * 31.96f) + ((_e547 * (_e548 * 15.5f)) - (_e546 * (_e548 * 40.14f)))) - (_e546 * (_e547 * 6.868f))))) + -0.00232f), 0f, 1f), 2.2f);
            let _e587 = (((_e575 * 1.1271006f) - (_e577 * 0.14132977f)) - (_e579 * 0.14132977f));
            let _e595 = (((_e577 * 1.1578237f) - (_e575 * 0.11060664f)) - (_e579 * 0.11060664f));
            let _e603 = (((_e575 * -0.01649394f) - (_e577 * 0.01649394f)) + (_e579 * 1.2519364f));
            tonemapped_u002e_sroa_u002e_0_u002e_0_ = select(0f, _e587, (_e587 > 0f));
            tonemapped_u002e_sroa_u002e_9_u002e_0_ = select(0f, _e595, (_e595 > 0f));
            tonemapped_u002e_sroa_u002e_16_u002e_0_ = select(0f, _e603, (_e603 > 0f));
        } else {
            if (_e386 < 2.5f) {
                let _e622 = select(_e382, _e350, (_e350 < _e382));
                let _e624 = select(_e622, _e318, (_e318 < _e622));
                let _e632 = select(0.04f, (_e624 - (_e624 * (_e624 * 6.25f))), (_e624 < 0.08f));
                let _e633 = (_e318 - _e632);
                let _e634 = (_e350 - _e632);
                let _e635 = (_e382 - _e632);
                let _e637 = select(_e635, _e634, (_e634 > _e635));
                let _e639 = select(_e637, _e633, (_e633 > _e637));
                if (_e639 < 0.76f) {
                    tonemapped_u002e_sroa_u002e_0_u002e_0_ = _e633;
                    tonemapped_u002e_sroa_u002e_9_u002e_0_ = _e634;
                    tonemapped_u002e_sroa_u002e_16_u002e_0_ = _e635;
                } else {
                    let _e652 = (1f - (0.057600003f / ((_e639 + 0.24000001f) + -0.76f)));
                    let _e653 = (_e652 / _e639);
                    let _e665 = (1f - (1f / (((_e639 - _e652) * 0.15f) + 1f)));
                    tonemapped_u002e_sroa_u002e_0_u002e_0_ = mix((_e633 * _e653), _e652, _e665);
                    tonemapped_u002e_sroa_u002e_9_u002e_0_ = mix((_e634 * _e653), _e652, _e665);
                    tonemapped_u002e_sroa_u002e_16_u002e_0_ = mix((_e635 * _e653), _e652, _e665);
                }
            } else {
                tonemapped_u002e_sroa_u002e_0_u002e_0_ = clamp(_e318, 0f, 1f);
                tonemapped_u002e_sroa_u002e_9_u002e_0_ = clamp(_e350, 0f, 1f);
                tonemapped_u002e_sroa_u002e_16_u002e_0_ = clamp(_e382, 0f, 1f);
            }
        }
    }
    let _e685 = tonemapped_u002e_sroa_u002e_0_u002e_0_;
    let _e687 = tonemapped_u002e_sroa_u002e_9_u002e_0_;
    let _e689 = tonemapped_u002e_sroa_u002e_16_u002e_0_;
    let _e693 = uniform_struct_0_6_.f1_.w;
    let _e698 = (((_e685 + -0.5f) * _e693) + 0.5f);
    let _e703 = (((_e687 + -0.5f) * _e693) + 0.5f);
    let _e708 = (((_e689 + -0.5f) * _e693) + 0.5f);
    let _e716 = ((_e708 * 0.0722f) + ((_e698 * 0.2126f) + (_e703 * 0.7152f)));
    let _e720 = uniform_struct_0_6_.f2_.w;
    let _e723 = (_e716 + (_e720 * (_e698 - _e716)));
    let _e726 = (_e716 + (_e720 * (_e703 - _e716)));
    let _e729 = (_e716 + (_e720 * (_e708 - _e716)));
    let _e733 = uniform_struct_0_6_.f0_.z;
    if (_e733 > 0.5f) {
        let _e739 = select(0f, _e723, (_e723 > 0f));
        if !((_e739 <= 0.0031308f)) {
            _0_u002e_sroa_u002e_0_u002e_0_4 = ((pow(_e739, 0.41666666f) * 1.055f) + -0.055f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_4 = (_e739 * 12.92f);
        }
        let _e754 = _0_u002e_sroa_u002e_0_u002e_0_4;
        let _e758 = select(0f, _e726, (_e726 > 0f));
        if !((_e758 <= 0.0031308f)) {
            _0_u002e_sroa_u002e_0_u002e_0_3 = ((pow(_e758, 0.41666666f) * 1.055f) + -0.055f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_3 = (_e758 * 12.92f);
        }
        let _e773 = _0_u002e_sroa_u002e_0_u002e_0_3;
        let _e777 = select(0f, _e729, (_e729 > 0f));
        if !((_e777 <= 0.0031308f)) {
            _0_u002e_sroa_u002e_0_u002e_0_2 = ((pow(_e777, 0.41666666f) * 1.055f) + -0.055f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_2 = (_e777 * 12.92f);
        }
        let _e792 = _0_u002e_sroa_u002e_0_u002e_0_2;
        let _e806 = textureSampleLevel(tex_0_7_, sampler_0_2_, vec3<f32>(clamp(_e754, 0f, 1f), clamp(_e773, 0f, 1f), clamp(_e792, 0f, 1f)), 0f);
        if !((_e806.x <= 0.04045f)) {
            _0_u002e_sroa_u002e_0_u002e_0_1 = pow(((_e806.x + 0.055f) / 1.055f), 2.4f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_1 = (_e806.x / 12.92f);
        }
        let _e826 = _0_u002e_sroa_u002e_0_u002e_0_1;
        if !((_e806.y <= 0.04045f)) {
            _0_u002e_sroa_u002e_0_u002e_0_ = pow(((_e806.y + 0.055f) / 1.055f), 2.4f);
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_ = (_e806.y / 12.92f);
        }
        let _e841 = _0_u002e_sroa_u002e_0_u002e_0_;
        if !((_e806.z <= 0.04045f)) {
            graded_u002e_sroa_u002e_16_u002e_0_ = pow(((_e806.z + 0.055f) / 1.055f), 2.4f);
            graded_u002e_sroa_u002e_9_u002e_0_ = _e841;
            graded_u002e_sroa_u002e_0_u002e_0_ = _e826;
        } else {
            graded_u002e_sroa_u002e_16_u002e_0_ = (_e806.z / 12.92f);
            graded_u002e_sroa_u002e_9_u002e_0_ = _e841;
            graded_u002e_sroa_u002e_0_u002e_0_ = _e826;
        }
    } else {
        graded_u002e_sroa_u002e_16_u002e_0_ = _e729;
        graded_u002e_sroa_u002e_9_u002e_0_ = _e726;
        graded_u002e_sroa_u002e_0_u002e_0_ = _e723;
    }
    let _e863 = graded_u002e_sroa_u002e_16_u002e_0_;
    let _e865 = graded_u002e_sroa_u002e_9_u002e_0_;
    let _e867 = graded_u002e_sroa_u002e_0_u002e_0_;
    let _e871 = uniform_struct_0_6_.f0_.w;
    if (_e871 > 0.5f) {
        let _e885 = uniform_struct_0_6_.f4_.z;
        let _e889 = uniform_struct_0_6_.f4_.w;
        let _e896 = (1f - (_e885 * smoothstep((1f - _e889), 1f, clamp((((_e142 * _e142) + (_e145 * _e145)) * 2f), 0f, 1f))));
        graded_u002e_sroa_u002e_16_u002e_1_ = (_e863 * _e896);
        graded_u002e_sroa_u002e_9_u002e_1_ = (_e865 * _e896);
        graded_u002e_sroa_u002e_0_u002e_1_ = (_e867 * _e896);
    } else {
        graded_u002e_sroa_u002e_16_u002e_1_ = _e863;
        graded_u002e_sroa_u002e_9_u002e_1_ = _e865;
        graded_u002e_sroa_u002e_0_u002e_1_ = _e867;
    }
    let _e907 = graded_u002e_sroa_u002e_16_u002e_1_;
    let _e909 = graded_u002e_sroa_u002e_9_u002e_1_;
    let _e911 = graded_u002e_sroa_u002e_0_u002e_1_;
    let _e915 = uniform_struct_0_6_.f5_.x;
    if (_e915 > 0f) {
    } else {
        master_b_u002e_sroa_u002e_0_u002e_0_ = _e907;
        master_g_u002e_sroa_u002e_0_u002e_0_ = _e909;
        master_r_u002e_sroa_u002e_0_u002e_0_ = _e911;
        let _e922 = master_b_u002e_sroa_u002e_0_u002e_0_;
        let _e924 = master_g_u002e_sroa_u002e_0_u002e_0_;
        let _e926 = master_r_u002e_sroa_u002e_0_u002e_0_;
        fragment_out = vec4<f32>(_e926, _e924, _e922, 1f);
        let _e931 = fragment_out;
        return _e931;
    }
    let _e935 = uniform_struct_0_6_.f5_.y;
    let _e945 = (sin((((uv.x + _e935) * 12.9898f) + ((uv.y + _e935) * 78.233f))) * 43758.547f);
    let _e950 = (_e915 * ((_e945 - floor(_e945)) + -0.5f));
    master_b_u002e_sroa_u002e_0_u002e_0_ = (_e907 + _e950);
    master_g_u002e_sroa_u002e_0_u002e_0_ = (_e909 + _e950);
    master_r_u002e_sroa_u002e_0_u002e_0_ = (_e911 + _e950);
    let _e958 = master_b_u002e_sroa_u002e_0_u002e_0_;
    let _e960 = master_g_u002e_sroa_u002e_0_u002e_0_;
    let _e962 = master_r_u002e_sroa_u002e_0_u002e_0_;
    fragment_out = vec4<f32>(_e962, _e960, _e958, 1f);
    let _e967 = fragment_out;
    return _e967;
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
