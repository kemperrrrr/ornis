struct UniformStruct2_ {
    f0_: f32,
    f1_: f32,
    f2_: u32,
    f3_: f32,
}

struct UniformStruct7_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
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

struct UniformStruct1_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
}

@group(0) @binding(7)
var<uniform> uniform_struct_0_7_: UniformStruct2_;
@group(0) @binding(5)
var tex_0_5_: texture_2d<f32>;
@group(0) @binding(1)
var sampler_0_1_: sampler;
@group(0) @binding(0)
var tex_0_0_: texture_2d<f32>;
@group(0) @binding(6)
var tex_0_6_: texture_2d<f32>;
@group(0) @binding(9)
var<uniform> uniform_struct_0_9_: UniformStruct7_;
@group(0) @binding(2)
var tex_0_2_: texture_depth_multisampled_2d;
@group(0) @binding(3)
var<uniform> uniform_struct_0_3_: UniformStruct0_;
@group(0) @binding(8)
var tex_0_8_: texture_3d<f32>;
@group(0) @binding(4)
var<uniform> uniform_struct_0_4_: UniformStruct1_;

@fragment
fn fs_main_froxel_integrate(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_1: f32;
    var _0_u002e_sroa_u002e_0_u002e_0_2: f32;
    var _3_u002e_sroa_u002e_0_u002e_0_: f32;
    var _8_u002e_sink: f32;
    var _8_u002e_sink_1: f32;
    var beyond_u002e_sroa_u002e_0_u002e_0_: f32;
    var density_u002e_sroa_u002e_0_u002e_0_: f32;
    var dw_u002e_sroa_u002e_0_u002e_1_: f32;
    var fragment_out: vec4<f32>;
    var fw_u002e_sroa_u002e_0_u002e_0_: f32;
    var line_avg_u002e_sroa_u002e_0_u002e_0_: f32;
    var line_avg_u002e_sroa_u002e_0_u002e_0_1: f32;
    var out_u002e_19_: f32;
    var out_u002e_20_: f32;
    var out_u002e_sun_u002e_sroa_u002e_0_: f32;
    var out_u002e_tau_u002e_sroa_u002e_0_: f32;
    var slice_u002e_sroa_u002e_0_: u32;
    var sun_u002e_sroa_u002e_0_: f32;
    var sun_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var tau_u002e_sroa_u002e_0_: f32;
    var tau_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var visibility1_u002e_sroa_u002e_0_u002e_0_: f32;
    var visibility_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e6 = uniform_struct_0_7_.f2_;
    switch _e6 {
        case 1u: {
            fw_u002e_sroa_u002e_0_u002e_0_ = 1f;
            dw_u002e_sroa_u002e_0_u002e_1_ = 0f;
        }
        case 2u: {
            fw_u002e_sroa_u002e_0_u002e_0_ = 1f;
            dw_u002e_sroa_u002e_0_u002e_1_ = 1f;
        }
        default: {
            fw_u002e_sroa_u002e_0_u002e_0_ = 0f;
            dw_u002e_sroa_u002e_0_u002e_1_ = 1f;
        }
    }
    let _e20 = fw_u002e_sroa_u002e_0_u002e_0_;
    let _e22 = dw_u002e_sroa_u002e_0_u002e_1_;
    let _e23 = vec2<f32>(uv.x, uv.y);
    let _e27 = textureSampleLevel(tex_0_5_, sampler_0_1_, _e23, 0f);
    let _e29 = (_e20 * _e27.w);
    let _e32 = uniform_struct_0_7_.f1_;
    let _e35 = textureSampleLevel(tex_0_0_, sampler_0_1_, _e23, 0f);
    let _e44 = textureSampleLevel(tex_0_6_, sampler_0_1_, _e23, 0f);
    let _e47 = (((_e22 * _e35.x) + (_e29 * _e27.x)) + (_e32 * _e44.x));
    let _e58 = (((_e22 * _e35.y) + (_e29 * _e27.y)) + (_e32 * _e44.y));
    let _e69 = (((_e22 * _e35.z) + (_e29 * _e27.z)) + (_e32 * _e44.z));
    let _e72 = uniform_struct_0_9_.f0_;
    let _e75 = uniform_struct_0_9_.f1_;
    if ((_e72 == 0u) | (_e75 == 0u)) {
        fragment_out = vec4<f32>(_e47, _e58, _e69, 1f);
    } else {
        let _e85 = textureDimensions(tex_0_2_);
        let _e100 = textureLoad(tex_0_2_, vec2<i32>(bitcast<i32>(u32((uv.x * f32(bitcast<i32>(_e85.x))))), bitcast<i32>(u32((uv.y * f32(bitcast<i32>(_e85.y)))))), 0u);
        let _e104 = uniform_struct_0_3_.f8_.w;
        let _e111 = select(_e100, 0.0001f, ((_e100 <= 0f) & (_e104 < 0.5f)));
        let _e115 = ((uv.x * 2f) + -1f);
        let _e119 = (1f - (uv.y * 2f));
        let _e123 = uniform_struct_0_3_.f4_.w;
        let _e128 = uniform_struct_0_3_.f5_.w;
        let _e134 = uniform_struct_0_3_.f6_.w;
        let _e140 = uniform_struct_0_3_.f7_.w;
        let _e141 = (_e140 + (((_e115 * _e123) + (_e119 * _e128)) + (_e134 * _e111)));
        let _e145 = uniform_struct_0_3_.f4_.x;
        let _e150 = uniform_struct_0_3_.f5_.x;
        let _e156 = uniform_struct_0_3_.f6_.x;
        let _e162 = uniform_struct_0_3_.f7_.x;
        let _e164 = ((_e162 + (((_e115 * _e145) + (_e119 * _e150)) + (_e111 * _e156))) / _e141);
        let _e168 = uniform_struct_0_3_.f4_.y;
        let _e173 = uniform_struct_0_3_.f5_.y;
        let _e179 = uniform_struct_0_3_.f6_.y;
        let _e185 = uniform_struct_0_3_.f7_.y;
        let _e187 = ((_e185 + (((_e115 * _e168) + (_e119 * _e173)) + (_e111 * _e179))) / _e141);
        let _e191 = uniform_struct_0_3_.f4_.z;
        let _e196 = uniform_struct_0_3_.f5_.z;
        let _e202 = uniform_struct_0_3_.f6_.z;
        let _e208 = uniform_struct_0_3_.f7_.z;
        let _e210 = ((_e208 + (((_e115 * _e191) + (_e119 * _e196)) + (_e111 * _e202))) / _e141);
        let _e214 = uniform_struct_0_3_.f0_.w;
        let _e218 = uniform_struct_0_3_.f1_.w;
        let _e222 = uniform_struct_0_3_.f2_.w;
        let _e226 = uniform_struct_0_3_.f3_.w;
        let _e232 = (_e226 + (((_e164 * _e214) + (_e187 * _e218)) + (_e222 * _e210)));
        let _e236 = uniform_struct_0_3_.f8_.x;
        let _e240 = uniform_struct_0_3_.f8_.y;
        let _e244 = uniform_struct_0_3_.f8_.z;
        let _e245 = (_e164 - _e236);
        let _e246 = (_e187 - _e240);
        let _e247 = (_e210 - _e244);
        let _e249 = length(vec3<f32>(_e245, _e246, _e247));
        if (_e249 < 0.00001f) {
            fragment_out = vec4<f32>(_e47, _e58, _e69, 1f);
        } else {
            let _e258 = u32((uv.x * f32(_e72)));
            let _e261 = u32((uv.y * f32(_e75)));
            let _e265 = select((_e72 + 4294967295u), _e258, (_e258 < _e72));
            let _e269 = select((_e75 + 4294967295u), _e261, (_e261 < _e75));
            tau_u002e_sroa_u002e_0_ = 0f;
            sun_u002e_sroa_u002e_0_ = 0f;
            slice_u002e_sroa_u002e_0_ = 0u;
            loop {
                let _e277 = tau_u002e_sroa_u002e_0_;
                out_u002e_tau_u002e_sroa_u002e_0_ = _e277;
                let _e280 = sun_u002e_sroa_u002e_0_;
                out_u002e_sun_u002e_sroa_u002e_0_ = _e280;
                let _e283 = slice_u002e_sroa_u002e_0_;
                let _e285 = (_e283 == 0u);
                if _e285 {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                } else {
                    _0_u002e_sroa_u002e_0_u002e_0_2 = (exp(((f32((_e283 + 4294967295u)) / 63f) * 4.8520303f)) * 0.5f);
                }
                let _e300 = _0_u002e_sroa_u002e_0_u002e_0_2;
                if (_e300 < _e232) {
                    let _e306 = ((f32(_e283) / 63f) * 4.8520303f);
                    let _e309 = (exp(_e306) * 0.5f);
                    if _e285 {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                    } else {
                        _0_u002e_sroa_u002e_0_u002e_0_1 = (exp(((f32((_e283 + 4294967295u)) / 63f) * 4.8520303f)) * 0.5f);
                    }
                    let _e326 = _0_u002e_sroa_u002e_0_u002e_0_1;
                    let _e328 = ((select(_e232, _e309, (_e309 < _e232)) - _e326) / (_e232 / _e249));
                    let _e335 = textureLoad(tex_0_8_, vec3<i32>(bitcast<i32>(_e265), bitcast<i32>(_e269), bitcast<i32>(_e283)), 0i);
                    let _e342 = textureLoad(tex_0_8_, vec3<i32>(bitcast<i32>(_e265), bitcast<i32>(_e269), bitcast<i32>(_e283)), 0i);
                    let _e350 = clamp(((64f - _e309) * 0.0625f), 0f, 1f);
                    if (_e350 < 1f) {
                        if _e285 {
                            _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
                        } else {
                            _3_u002e_sroa_u002e_0_u002e_0_ = (exp(((f32((_e283 + 4294967295u)) / 63f) * 4.8520303f)) * 0.5f);
                        }
                        let _e367 = _3_u002e_sroa_u002e_0_u002e_0_;
                        let _e372 = uniform_struct_0_4_.f0_.w;
                        let _e376 = uniform_struct_0_4_.f1_.x;
                        let _e380 = uniform_struct_0_4_.f1_.y;
                        if !((_e376 <= 0f)) {
                            _0_u002e_sroa_u002e_0_u002e_0_ = (_e372 * exp(clamp((((_e240 + (_e246 * (((_e367 + (exp(_e306) * 0.5f)) * 0.5f) / _e232))) - _e380) * -(_e376)), -80f, 80f)));
                        } else {
                            _0_u002e_sroa_u002e_0_u002e_0_ = _e372;
                        }
                        let _e403 = _0_u002e_sroa_u002e_0_u002e_0_;
                        let _e406 = (1f - _e350);
                        visibility_u002e_sroa_u002e_0_u002e_0_ = ((_e342.y * _e350) + _e406);
                        density_u002e_sroa_u002e_0_u002e_0_ = ((_e335.x * _e350) + (_e406 * _e403));
                    } else {
                        visibility_u002e_sroa_u002e_0_u002e_0_ = _e342.y;
                        density_u002e_sroa_u002e_0_u002e_0_ = _e335.x;
                    }
                    let _e416 = visibility_u002e_sroa_u002e_0_u002e_0_;
                    let _e418 = density_u002e_sroa_u002e_0_u002e_0_;
                    let _e420 = (_e277 + (_e328 * _e418));
                    out_u002e_19_ = _e420;
                    let _e424 = (_e280 + (_e328 * (_e416 * _e418)));
                    out_u002e_20_ = _e424;
                    let _e427 = (_e283 + 1u);
                    if (_e427 == 64u) {
                        sun_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e424;
                        tau_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e420;
                        break;
                    } else {
                        tau_u002e_sroa_u002e_0_ = _e420;
                        sun_u002e_sroa_u002e_0_ = _e424;
                        slice_u002e_sroa_u002e_0_ = _e427;
                        continue;
                    }
                } else {
                    sun_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e280;
                    tau_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e277;
                    break;
                }
            }
            let _e446 = sun_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e448 = tau_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            if (_e232 > 64f) {
                let _e452 = (64f / _e232);
                let _e456 = uniform_struct_0_4_.f0_.w;
                let _e460 = uniform_struct_0_4_.f1_.x;
                let _e464 = uniform_struct_0_4_.f1_.y;
                if !((_e460 <= 0f)) {
                    let _e468 = -(_e460);
                    let _e470 = ((_e240 - _e464) * _e468);
                    let _e472 = ((_e187 - _e464) * _e468);
                    let _e474 = !((_e470 >= _e472));
                    let _e477 = select((_e470 - _e472), (_e472 - _e470), _e474);
                    if (_e477 < 0.0001f) {
                        line_avg_u002e_sroa_u002e_0_u002e_0_ = ((1f - (_e477 * 0.5f)) + ((_e477 * _e477) * 0.16666667f));
                    } else {
                        line_avg_u002e_sroa_u002e_0_u002e_0_ = ((1f - exp((0f - _e477))) / _e477);
                    }
                    let _e501 = line_avg_u002e_sroa_u002e_0_u002e_0_;
                    _8_u002e_sink = (_e501 * ((_e249 * _e456) * exp(clamp(select(_e470, _e472, _e474), -80f, 80f))));
                } else {
                    _8_u002e_sink = (_e249 * _e456);
                }
                let _e510 = _8_u002e_sink;
                let _e514 = (_e452 * _e249);
                let _e518 = uniform_struct_0_4_.f0_.w;
                let _e522 = uniform_struct_0_4_.f1_.x;
                let _e526 = uniform_struct_0_4_.f1_.y;
                if !((_e522 <= 0f)) {
                    let _e532 = -(_e522);
                    let _e534 = ((_e240 - _e526) * _e532);
                    let _e536 = (((_e240 + (_e246 * _e452)) - _e526) * _e532);
                    let _e538 = !((_e534 >= _e536));
                    let _e541 = select((_e534 - _e536), (_e536 - _e534), _e538);
                    if (_e541 < 0.0001f) {
                        line_avg_u002e_sroa_u002e_0_u002e_0_1 = ((1f - (_e541 * 0.5f)) + ((_e541 * _e541) * 0.16666667f));
                    } else {
                        line_avg_u002e_sroa_u002e_0_u002e_0_1 = ((1f - exp((0f - _e541))) / _e541);
                    }
                    let _e565 = line_avg_u002e_sroa_u002e_0_u002e_0_1;
                    _8_u002e_sink_1 = (_e565 * ((_e514 * _e518) * exp(clamp(select(_e534, _e536, _e538), -80f, 80f))));
                } else {
                    _8_u002e_sink_1 = (_e514 * _e518);
                }
                let _e574 = _8_u002e_sink_1;
                let _e578 = (clamp(_e510, 0f, 80f) - clamp(_e574, 0f, 80f));
                if (_e578 < 0f) {
                    beyond_u002e_sroa_u002e_0_u002e_0_ = 0f;
                } else {
                    beyond_u002e_sroa_u002e_0_u002e_0_ = _e578;
                }
            } else {
                beyond_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e587 = beyond_u002e_sroa_u002e_0_u002e_0_;
            let _e588 = (_e448 + _e587);
            let _e593 = (1f - exp((0f - _e588)));
            let _e595 = (1f / _e249);
            let _e602 = uniform_struct_0_4_.f2_.x;
            let _e606 = uniform_struct_0_4_.f2_.y;
            let _e610 = uniform_struct_0_4_.f2_.z;
            let _e617 = uniform_struct_0_4_.f1_.w;
            let _e620 = clamp(_e617, -0.99f, 0.99f);
            let _e621 = (_e620 * _e620);
            let _e630 = ((_e621 + 1f) - ((_e620 * 2f) * clamp(dot(vec3<f32>((_e245 * _e595), (_e246 * _e595), (_e247 * _e595)), vec3<f32>(_e602, _e606, _e610)), -1f, 1f)));
            let _e641 = uniform_struct_0_4_.f1_.z;
            if (_e588 > 0f) {
                visibility1_u002e_sroa_u002e_0_u002e_0_ = ((_e446 + _e587) / _e588);
            } else {
                visibility1_u002e_sroa_u002e_0_u002e_0_ = 1f;
            }
            let _e650 = visibility1_u002e_sroa_u002e_0_u002e_0_;
            let _e652 = ((_e641 * ((1f - _e621) / (sqrt(_e630) * (_e630 * 12.566371f)))) * _e650);
            let _e656 = uniform_struct_0_4_.f0_.x;
            let _e660 = uniform_struct_0_4_.f3_.x;
            let _e666 = uniform_struct_0_4_.f0_.y;
            let _e670 = uniform_struct_0_4_.f3_.y;
            let _e676 = uniform_struct_0_4_.f0_.z;
            let _e680 = uniform_struct_0_4_.f3_.z;
            fragment_out = vec4<f32>((_e47 + (_e593 * ((_e656 + (_e652 * _e660)) - _e47))), (_e58 + (_e593 * ((_e666 + (_e652 * _e670)) - _e58))), (_e69 + (_e593 * ((_e676 + (_e652 * _e680)) - _e69))), 1f);
        }
    }
    let _e696 = fragment_out;
    return _e696;
}
